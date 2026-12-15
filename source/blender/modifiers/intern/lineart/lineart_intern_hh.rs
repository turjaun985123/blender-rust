//! Internal line-art declarations: pool/list helpers, projection matrices,
//! the main pipeline stages, shadow registration and bounding-area marching.
//! C macros become functions/iterators; the stage declarations become a
//! trait so cpu/shadow/chain implementations share one contract.

pub const ORIGINAL_PATH: &str =
    "source/blender/modifiers/intern/lineart/lineart_intern.hh";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written";

/// Initial bounding-area row/column count.
pub const LRT_BA_ROWS: usize = 10;
pub const DBL_EDGE_LIM: f64 = 1e-9;

/// Bounds are `[l, r, u, b]`; true when the two areas overlap.
pub fn lrt_bound_area_crosses(b1: [f64; 4], b2: [f64; 4]) -> bool {
    b1[0] < b2[1] && b1[1] > b2[0] && b1[3] < b2[2] && b1[2] > b2[3]
}

/// Iterator over all pending line indices (the LRT_ITER_ALL_LINES macros).
pub struct IterAllLines {
    next: usize,
    count: usize,
}

impl IterAllLines {
    pub fn new(pending_next: usize) -> Self {
        Self { next: 0, count: pending_next }
    }
}

impl Iterator for IterAllLines {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.next < self.count {
            let i = self.next;
            self.next += 1;
            Some(i)
        } else {
            None
        }
    }
}

/// State for marching an edge across bounding-area tiles
/// (the LRT_EDGE_BA_MARCHING macros).
#[derive(Clone, Copy, Debug)]
pub struct EdgeBaMarching {
    pub x: f64,
    pub y: f64,
    pub slope_k: f64,
    pub positive_x: i32,
    pub positive_y: i32,
    pub current_area: Option<usize>,
}

impl EdgeBaMarching {
    pub fn begin(fb1: [f64; 2], fb2: [f64; 2], first_area: Option<usize>) -> Self {
        Self {
            x: fb1[0],
            y: fb1[1],
            slope_k: (fb2[1] - fb1[1]) / (fb2[0] - fb1[0] + 1e-30),
            positive_x: if fb2[0] - fb1[0] > 0.0 {
                1
            } else if fb2[0] == fb1[0] {
                0
            } else {
                -1
            },
            positive_y: if fb2[1] - fb1[1] > 0.0 {
                1
            } else if fb2[1] == fb1[1] {
                0
            } else {
                -1
            },
            current_area: first_area,
        }
    }

    /// Advance to the next tile; `next_area` resolves the neighbour and
    /// the entry point, mirroring `lineart_bounding_area_next`.
    pub fn advance<F>(&mut self, fb1: [f64; 2], fb2: [f64; 2], next_area: F) -> Option<usize>
    where
        F: FnOnce(usize, [f64; 2], [f64; 2], f64, f64, f64, i32, i32) -> Option<(usize, f64, f64)>,
    {
        let current = self.current_area?;
        let result = next_area(
            current,
            fb1,
            fb2,
            self.x,
            self.y,
            self.slope_k,
            self.positive_x,
            self.positive_y,
        );
        match result {
            Some((area, nx, ny)) => {
                self.current_area = Some(area);
                self.x = nx;
                self.y = ny;
                Some(area)
            }
            None => {
                self.current_area = None;
                None
            }
        }
    }
}

/// Opaque stand-ins for scene-graph types crossing this interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ObjectRef(pub usize);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneRef(pub usize);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DepsgraphRef(pub usize);

/// Modifier settings the shadow stages need from the DNA struct.
#[derive(Clone, Debug, Default)]
pub struct GreasePencilLineartModifierData {
    pub edge_types: u16,
    pub source_type: i8,
    pub level_start: i16,
    pub level_end: i16,
    pub overscan: f32,
    pub shadow_camera_fov: f32,
    pub shadow_camera_size: f32,
    pub shadow_camera_near: f32,
    pub shadow_camera_far: f32,
    pub crease_threshold: f32,
    pub chaining_image_threshold: f32,
    pub calculation_flags: i32,
    pub shadow_selection: u8,
    pub silhouette_selection: u8,
}

/// Legacy grease-pencil modifier settings, kept for the v2 entry point.
#[derive(Clone, Debug, Default)]
pub struct LineartGpencilModifierData {
    pub edge_types: i16,
    pub level_start: i16,
    pub level_end: i16,
    pub calculation_flags: i32,
}

/// Result bundle of a shadow generation attempt.
#[derive(Clone, Debug, Default)]
pub struct ShadowGenerationResult {
    pub vert_eln: Option<usize>,
    pub edge_eln: Option<usize>,
    pub calculated_edge_elns: Vec<usize>,
    /// Shadow render buffer kept only when reprojection is required.
    pub shadow_ld: Option<usize>,
}

/// The internal pipeline contract. Each method corresponds to one declared
/// `lineart_main_*` / helper function; implementors own the render buffer
/// type `Ld`.
pub trait LineartIntern {
    type Ld;
    type Edge;
    type Triangle;
    type BoundingArea;
    type ElementLinkNode;

    fn count_intersection_segment_count(&self, ld: &Self::Ld) -> i32;
    fn count_and_print_render_buffer_memory(&self, ld: &Self::Ld) -> String;

    fn main_occlusion_begin(&mut self, ld: &mut Self::Ld);
    /// Cut triangles at the near plane, or far plane when `clip_far`.
    fn main_cull_triangles(&mut self, ld: &mut Self::Ld, clip_far: bool);
    fn main_free_adjacent_data(&mut self, ld: &mut Self::Ld);
    fn main_perspective_division(&mut self, ld: &mut Self::Ld);
    fn main_discard_out_of_frame_edges(&mut self, ld: &mut Self::Ld);
    fn main_load_geometries(
        &mut self,
        depsgraph: DepsgraphRef,
        scene: SceneRef,
        camera: ObjectRef,
        ld: &mut Self::Ld,
        allow_duplicates: bool,
        do_shadow_casting: bool,
    );
    /// View vector points from the camera towards the far plane.
    fn main_get_view_vector(&mut self, ld: &mut Self::Ld);
    fn main_bounding_area_make_initial(&mut self, ld: &mut Self::Ld);
    fn main_bounding_areas_connect_post(&mut self, ld: &mut Self::Ld);
    fn main_clear_linked_edges(&mut self, ld: &mut Self::Ld);
    fn main_link_lines(&mut self, ld: &mut Self::Ld);
    fn main_add_triangles(&mut self, ld: &mut Self::Ld);

    fn main_try_generate_shadow(
        &mut self,
        depsgraph: DepsgraphRef,
        scene: SceneRef,
        original_ld: &Self::Ld,
        lmd_legacy: &LineartGpencilModifierData,
    ) -> Option<ShadowGenerationResult>;
    fn main_try_generate_shadow_v3(
        &mut self,
        depsgraph: DepsgraphRef,
        scene: SceneRef,
        original_ld: &Self::Ld,
        lmd: &GreasePencilLineartModifierData,
    ) -> Option<ShadowGenerationResult>;
    fn main_make_enclosed_shapes(&mut self, ld: &mut Self::Ld, shadow_ld: &Self::Ld);
    fn main_transform_and_add_shadow(
        &mut self,
        ld: &mut Self::Ld,
        veln: Option<usize>,
        eeln: Option<usize>,
    );

    fn find_matching_eln(&self, shadow_elns: &[Self::ElementLinkNode], obindex: i32)
        -> Option<usize>;
    fn find_matching_eln_obj(
        &self,
        elns: &[Self::ElementLinkNode],
        ob: ObjectRef,
    ) -> Option<usize>;
    fn find_matching_edge(
        &self,
        shadow_eln: &Self::ElementLinkNode,
        edge_identifier: u64,
    ) -> Option<usize>;
    fn register_shadow_cuts(&mut self, ld: &mut Self::Ld, edge: usize, shadow_edge: usize);
    fn register_intersection_shadow_cuts(
        &mut self,
        ld: &mut Self::Ld,
        shadow_elns: &[Self::ElementLinkNode],
    );

    fn edge_from_triangle(
        &self,
        tri: &Self::Triangle,
        edge: &Self::Edge,
        allow_overlapping_edges: bool,
    ) -> bool;
    fn edge_first_bounding_area(
        &self,
        ld: &Self::Ld,
        fbcoord1: [f64; 2],
        fbcoord2: [f64; 2],
    ) -> Option<usize>;
    fn bounding_area_next(
        &self,
        ld: &Self::Ld,
        area: usize,
        fbcoord1: [f64; 2],
        fbcoord2: [f64; 2],
        marching: &EdgeBaMarching,
    ) -> Option<(usize, f64, f64)>;
    fn edge_cut(
        &mut self,
        ld: &mut Self::Ld,
        edge: usize,
        start: f64,
        end: f64,
        material_mask_bits: u8,
        mat_occlusion: u8,
        shadow_bits: u32,
    );
    fn add_edge_to_array(&mut self, ld: &mut Self::Ld, edge: usize);
    fn finalize_object_edge_array_reserve(&mut self, ld: &mut Self::Ld, count: i32);
    fn destroy_render_data_keep_init(&mut self, ld: &mut Self::Ld);
}

/// Pool/list/matrix helper signatures, implemented in lineart_util.
pub mod util_api {
    pub type PoolHandle = (usize, usize);
    pub fn matrix_perspective_44d(fov_rad: f64, aspect: f64, z_min: f64, z_max: f64) -> [[f64; 4]; 4] {
        let (x_min, x_max, y_min, y_max);
        if aspect < 1.0 {
            y_max = z_min * (fov_rad * 0.5).tan();
            y_min = -y_max;
            x_min = y_min * aspect;
            x_max = -x_min;
        } else {
            x_max = z_min * (fov_rad * 0.5).tan();
            x_min = -x_max;
            y_min = x_min / aspect;
            y_max = -y_min;
        }
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        m[0][0] = 2.0 * z_min / (x_max - x_min);
        m[1][1] = 2.0 * z_min / (y_max - y_min);
        m[2][0] = (x_max + x_min) / (x_max - x_min);
        m[2][1] = (y_max + y_min) / (y_max - y_min);
        m[2][2] = -((z_max + z_min) / (z_max - z_min));
        m[2][3] = -1.0;
        m[3][2] = -(2.0 * z_max * z_min / (z_max - z_min));
        m[3][3] = 0.0;
        m
    }
    pub fn matrix_ortho_44d(
        x_min: f64,
        x_max: f64,
        y_min: f64,
        y_max: f64,
        z_min: f64,
        z_max: f64,
    ) -> [[f64; 4]; 4] {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        m[0][0] = 2.0 / (x_max - x_min);
        m[1][1] = 2.0 / (y_max - y_min);
        m[2][2] = -2.0 / (z_max - z_min);
        m[3][0] = -((x_max + x_min) / (x_max - x_min));
        m[3][1] = -((y_max + y_min) / (y_max - y_min));
        m[3][2] = -((z_max + z_min) / (z_max - z_min));
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bound_area_crosses() {
        assert!(lrt_bound_area_crosses([0.0, 1.0, 1.0, 0.0], [0.5, 2.0, 2.0, 0.5]));
        assert!(!lrt_bound_area_crosses([0.0, 1.0, 1.0, 0.0], [2.0, 3.0, 3.0, 2.0]));
    }

    #[test]
    fn iter_all_lines() {
        assert_eq!(IterAllLines::new(3).collect::<Vec<_>>(), vec![0, 1, 2]);
        assert_eq!(IterAllLines::new(0).count(), 0);
    }

    #[test]
    fn marching_directions() {
        let m = EdgeBaMarching::begin([0.0, 0.0], [1.0, -2.0], Some(0));
        assert_eq!(m.positive_x, 1);
        assert_eq!(m.positive_y, -1);
        assert!((m.slope_k + 2.0).abs() < 1e-9);
        let v = EdgeBaMarching::begin([0.5, 0.0], [0.5, 1.0], None);
        assert_eq!(v.positive_x, 0);
    }

    #[test]
    fn matrices() {
        let p = util_api::matrix_perspective_44d(1.0, 1.0, 0.1, 10.0);
        assert_eq!(p[2][3], -1.0);
        let o = util_api::matrix_ortho_44d(-2.0, 2.0, -1.0, 1.0, 0.0, 4.0);
        assert!((o[0][0] - 0.5).abs() < 1e-12);
        assert!((o[1][1] - 1.0).abs() < 1e-12);
    }
}

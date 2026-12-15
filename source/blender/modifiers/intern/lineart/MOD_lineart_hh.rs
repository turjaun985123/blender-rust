// Shared line-art data types and 2D segment intersection helpers.
// Pointer fields become indices into owning arenas (`usize`, with
// `usize::MAX` for null) so the types are self-contained and safe.
// Flag values verified against MOD_lineart.hh and DNA_lineart_types.h.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/lineart/MOD_lineart.hh";
pub const ORIGINAL_LINES: u32 = 979;
pub const STATUS: &str =
    "written-partial: pointer identity replaced by arena indices; compute/generate entry points declared as config/result types only (implemented in cpu/chain files)";

pub const NULL_INDEX: usize = usize::MAX;

// eLineartMainFlags (DNA_lineart_types.h)
pub const MOD_LINEART_INTERSECTION_AS_CONTOUR: i32 = 1 << 0;
pub const MOD_LINEART_EVERYTHING_AS_CONTOUR: i32 = 1 << 1;
pub const MOD_LINEART_ALLOW_DUPLI_OBJECTS: i32 = 1 << 2;
pub const MOD_LINEART_ALLOW_OVERLAPPING_EDGES: i32 = 1 << 3;
pub const MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES: i32 = 1 << 4;
pub const MOD_LINEART_LOOSE_AS_CONTOUR: i32 = 1 << 6;
pub const MOD_LINEART_INVERT_SOURCE_VGROUP: i32 = 1 << 7;
pub const MOD_LINEART_MATCH_OUTPUT_VGROUP: i32 = 1 << 8;
pub const MOD_LINEART_FILTER_FACE_MARK: i32 = 1 << 9;
pub const MOD_LINEART_FILTER_FACE_MARK_INVERT: i32 = 1 << 10;
pub const MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES: i32 = 1 << 11;
pub const MOD_LINEART_CHAIN_LOOSE_EDGES: i32 = 1 << 12;
pub const MOD_LINEART_CHAIN_GEOMETRY_SPACE: i32 = 1 << 13;
pub const MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES: i32 = 1 << 14;
pub const MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES: i32 = 1 << 15;
pub const MOD_LINEART_USE_CREASE_ON_SHARP_EDGES: i32 = 1 << 16;
pub const MOD_LINEART_USE_CUSTOM_CAMERA: i32 = 1 << 17;
pub const MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR: i32 = 1 << 18;
pub const MOD_LINEART_USE_BACK_FACE_CULLING: i32 = 1 << 19;
pub const MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING: i32 = 1 << 20;
pub const MOD_LINEART_CHAIN_PRESERVE_DETAILS: i32 = 1 << 22;
pub const MOD_LINEART_SHADOW_USE_SILHOUETTE: i32 = 1 << 24;

// eLineartEdgeFlag (DNA_lineart_types.h)
pub const MOD_LINEART_EDGE_FLAG_EDGE_MARK: u16 = 1 << 0;
pub const MOD_LINEART_EDGE_FLAG_CONTOUR: u16 = 1 << 1;
pub const MOD_LINEART_EDGE_FLAG_CREASE: u16 = 1 << 2;
pub const MOD_LINEART_EDGE_FLAG_MATERIAL: u16 = 1 << 3;
pub const MOD_LINEART_EDGE_FLAG_INTERSECTION: u16 = 1 << 4;
pub const MOD_LINEART_EDGE_FLAG_LOOSE: u16 = 1 << 5;
pub const MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR: u16 = 1 << 6;
pub const MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW: u16 = 1 << 8;
pub const MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT: u16 = 1 << 9;
pub const MOD_LINEART_EDGE_FLAG_CHAIN_PICKED: u16 = 1 << 10;
pub const MOD_LINEART_EDGE_FLAG_CLIPPED: u16 = 1 << 11;
pub const MOD_LINEART_EDGE_FLAG_CONTOUR_SECONDARY: u16 = 1 << 12;
pub const MOD_LINEART_EDGE_FLAG_INHIBIT: u16 = 1 << 14;
pub const MOD_LINEART_EDGE_FLAG_NEXT_IS_DUPLICATION: u16 = 1 << 15;
pub const MOD_LINEART_EDGE_FLAG_ALL_TYPE: u16 = 0x01ff;
pub const MOD_LINEART_EDGE_FLAG_INIT_TYPE: u16 = 0x37;
pub const MOD_LINEART_EDGE_FLAG_TYPE_MAX_BITS: u32 = 7;

// eLineArtElementNodeFlag
pub const LRT_ELEMENT_IS_ADDITIONAL: i32 = 1 << 0;
pub const LRT_ELEMENT_BORDER_ONLY: i32 = 1 << 1;
pub const LRT_ELEMENT_NO_INTERSECTION: i32 = 1 << 2;
pub const LRT_ELEMENT_INTERSECTION_DATA: i32 = 1 << 3;

// eLineartShadowSegmentFlag
pub const LRT_SHADOW_CASTED: i32 = 1;
pub const LRT_SHADOW_FACING_LIGHT: i32 = 2;

// eLineArtTileRecursiveLimit
pub const LRT_TILE_RECURSIVE_PERSPECTIVE: i32 = 16;
pub const LRT_TILE_RECURSIVE_ORTHO: i32 = 10;
pub const LRT_TILE_SPLITTING_TRIANGLE_LIMIT: u32 = 100;
pub const LRT_TILE_EDGE_COUNT_INITIAL: usize = 32;

// eLineartShadowCameraType
pub const LRT_SHADOW_CAMERA_DIRECTIONAL: i32 = 1;
pub const LRT_SHADOW_CAMERA_POINT: i32 = 2;

pub const DBL_TRIANGLE_LIM: f64 = 1e-8;
pub const DBL_EDGE_LIM: f64 = 1e-9;
pub const DBL_LOOSER: f64 = 1e-5;
pub const LRT_MEMORY_POOL_1MB: usize = 1 << 20;
pub const LRT_THREAD_EDGE_COUNT: usize = 1000;

// eLineartTriangleFlags
pub const LRT_CULL_DONT_CARE: u8 = 0;
pub const LRT_CULL_USED: u8 = 1 << 0;
pub const LRT_CULL_DISCARD: u8 = 1 << 1;
pub const LRT_CULL_GENERATED: u8 = 1 << 2;
pub const LRT_TRIANGLE_INTERSECTION_ONLY: u8 = 1 << 3;
pub const LRT_TRIANGLE_NO_INTERSECTION: u8 = 1 << 4;
pub const LRT_TRIANGLE_MAT_BACK_FACE_CULLING: u8 = 1 << 5;
pub const LRT_TRIANGLE_FORCE_INTERSECTION: u8 = 1 << 6;

// Shadow mask bits
pub const LRT_SHADOW_MASK_UNDEFINED: u32 = 0;
pub const LRT_SHADOW_MASK_ILLUMINATED: u32 = 1 << 0;
pub const LRT_SHADOW_MASK_SHADED: u32 = 1 << 1;
pub const LRT_SHADOW_MASK_ENCLOSED_SHAPE: u32 = 1 << 2;
pub const LRT_SHADOW_MASK_INHIBITED: u32 = 1 << 3;
pub const LRT_SHADOW_SILHOUETTE_ERASED_GROUP: u32 = 1 << 4;
pub const LRT_SHADOW_SILHOUETTE_ERASED_OBJECT: u32 = 1 << 5;
pub const LRT_SHADOW_MASK_ILLUMINATED_SHAPE: u32 = 1 << 6;
pub const LRT_SHADOW_TEST_SHAPE_BITS: u32 = LRT_SHADOW_MASK_ILLUMINATED
    | LRT_SHADOW_MASK_SHADED
    | LRT_SHADOW_MASK_INHIBITED
    | LRT_SHADOW_MASK_ILLUMINATED_SHAPE;

pub const LRT_OBINDEX_SHIFT: u32 = 20;
pub const LRT_OBINDEX_LOWER: u32 = 0x0f_ffff;
pub const LRT_OBINDEX_HIGHER: u32 = 0xfff0_0000;
pub const LRT_LIGHT_CONTOUR_TARGET: u32 = 0xffff_ffff;

/// Object index pre-shifted by `LRT_OBINDEX_SHIFT`, combined with the two
/// vertex indices (low 20 bits each) into a stable 64-bit edge identity.
pub fn lrt_edge_identifier(obindex: i32, v1_index: i32, v2_index: i32) -> u64 {
    let hi = (obindex as u32) | ((v1_index as u32) & LRT_OBINDEX_LOWER);
    let lo = (obindex as u32) | ((v2_index as u32) & LRT_OBINDEX_LOWER);
    ((hi as u64) << 32) | lo as u64
}

#[derive(Clone, Debug, Default)]
pub struct LineartModifierRuntime {
    pub object_dependencies: HashSet<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct LineartStaticMemPoolNode {
    pub size: usize,
    pub used_byte: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LineartStaticMemPool {
    pub pools: Vec<LineartStaticMemPoolNode>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineartTriangleAdjacent {
    pub e: [usize; 3],
}

#[derive(Clone, Debug, Default)]
pub struct LineartTriangle {
    pub v: [usize; 3],
    pub gn: [f64; 3],
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub mat_occlusion: u8,
    pub flags: u8,
    pub target_reference: u32,
    pub intersection_priority: u8,
    /// Adjacent-edge or intersecting-vertex indices, by stage.
    pub intersecting_verts: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct LineartTriangleThread {
    pub base: LineartTriangle,
    pub testing_e: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct LineartElementLinkNode {
    pub element_count: i32,
    pub object_ref: usize,
    pub flags: i32,
    pub obindex: i32,
    pub global_index_offset: i32,
    pub crease_threshold: f32,
    /// Arena offset of the first element this node describes.
    pub pointer_offset: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartEdgeSegment {
    /// 0 at v1, 1 at v2, in projected space; properties apply after it.
    pub ratio: f64,
    pub occlusion: u8,
    pub material_mask_bits: u8,
    pub shadow_mask_bits: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartShadowEdge {
    pub fbc1: [f64; 4],
    pub fbc2: [f64; 4],
    pub g1: [f64; 3],
    pub g2: [f64; 3],
    pub orig1: bool,
    pub orig2: bool,
    pub e_ref: usize,
    pub e_ref_light_contour: usize,
    pub es_ref: usize,
    pub shadow_segments: Vec<LineartShadowSegment>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartShadowSegment {
    pub flag: i32,
    pub ratio: f64,
    pub fbc1: [f64; 4],
    pub fbc2: [f64; 4],
    pub g1: [f64; 4],
    pub g2: [f64; 4],
    pub target_reference: u32,
    pub shadow_mask_bits: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartVert {
    pub gloc: [f64; 3],
    /// Frame-buffer coordinate: x, y in -1..1, z depth, w clip weight.
    pub fbcoord: [f64; 4],
    pub index: i32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartEdge {
    pub v1: usize,
    pub v2: usize,
    pub t1: usize,
    pub t2: usize,
    pub segments: Vec<LineartEdgeSegment>,
    pub min_occ: i8,
    pub flags: u16,
    pub intersection_mask: u8,
    pub edge_identifier: u64,
    pub target_reference: u64,
    pub object_ref: usize,
}

impl LineartEdge {
    pub fn type_flags(&self) -> u16 {
        self.flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE
    }
    pub fn other_vert(&self, vt: usize) -> Option<usize> {
        if vt == self.v1 {
            Some(self.v2)
        } else if vt == self.v2 {
            Some(self.v1)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LineartEdgeChain {
    pub chain: Vec<LineartEdgeChainItem>,
    pub length: f32,
    pub picked: u8,
    pub level: u8,
    pub chain_type: i32,
    pub loop_id: i32,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub shadow_mask_bits: u32,
    pub index_offset: u32,
    pub object_ref: usize,
    pub silhouette_backdrop: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartEdgeChainItem {
    pub pos: [f32; 4],
    pub gpos: [f32; 3],
    pub normal: [f32; 3],
    pub line_type: u16,
    pub occlusion: u8,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub shadow_mask_bits: u32,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineartChainRegisterEntry {
    pub ec: usize,
    pub eci: usize,
    pub picked: i8,
    pub is_left: i8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineartAdjacentEdge {
    pub v1: u32,
    pub v2: u32,
    pub e: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartPendingEdges {
    pub array: Vec<usize>,
    pub max: i32,
    pub next: i32,
}

impl LineartPendingEdges {
    pub fn push(&mut self, e: usize) {
        if (self.next as usize) < self.array.len() {
            self.array[self.next as usize] = e;
        } else {
            self.array.push(e);
        }
        self.next += 1;
        self.max = self.max.max(self.next);
    }
    pub fn active(&self) -> &[usize] {
        &self.array[..(self.next.max(0) as usize).min(self.array.len())]
    }
}

#[derive(Clone, Debug, Default)]
pub struct LineartQtree {
    pub count_x: i32,
    pub count_y: i32,
    pub tile_width: f64,
    pub tile_height: f64,
    pub recursive_level: i32,
    pub initials: Vec<usize>,
    pub initial_tile_count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartGeom {
    pub vertex_buffer_pointers: Vec<LineartElementLinkNode>,
    pub line_buffer_pointers: Vec<LineartElementLinkNode>,
    pub triangle_buffer_pointers: Vec<LineartElementLinkNode>,
    pub triangle_adjacent_pointers: Vec<usize>,
    pub intersecting_vertex_buffer: Vec<LineartElementLinkNode>,
}

#[derive(Clone, Debug)]
pub struct LineartConf {
    pub view_projection: [[f64; 4]; 4],
    pub view: [[f64; 4]; 4],
    pub overscan: f32,
    pub max_occlusion_level: i32,
    pub crease_angle: f64,
    pub crease_cos: f64,
    pub draw_material_preview: i32,
    pub material_transparency: f64,
    pub use_contour: bool,
    pub use_crease: bool,
    pub use_material: bool,
    pub use_edge_marks: bool,
    pub use_intersections: bool,
    pub use_loose: bool,
    pub use_light_contour: bool,
    pub use_shadow: bool,
    pub use_contour_secondary: bool,
    pub shadow_selection: i32,
    pub shadow_enclose_shapes: bool,
    pub shadow_use_silhouette: bool,
    pub fuzzy_intersections: bool,
    pub fuzzy_everything: bool,
    pub allow_boundaries: bool,
    pub allow_overlapping_edges: bool,
    pub allow_duplicated_types: bool,
    pub remove_doubles: bool,
    pub use_loose_as_contour: bool,
    pub use_loose_edge_chain: bool,
    pub use_geometry_space_chain: bool,
    pub use_image_boundary_trimming: bool,
    pub use_back_face_culling: bool,
    pub filter_face_mark: bool,
    pub filter_face_mark_invert: bool,
    pub filter_face_mark_boundaries: bool,
    pub filter_face_mark_keep_contour: bool,
    pub force_crease: bool,
    pub sharp_as_crease: bool,
    pub chain_preserve_details: bool,
    pub do_shadow_cast: bool,
    pub light_reference_available: bool,
    pub cam_is_persp: bool,
    pub cam_is_persp_secondary: bool,
    pub cam_obmat: [[f32; 4]; 4],
    pub cam_obmat_secondary: [[f32; 4]; 4],
    pub camera_pos: [f64; 3],
    pub camera_pos_secondary: [f64; 3],
    pub active_camera_pos: [f64; 3],
    pub near_clip: f64,
    pub far_clip: f64,
    pub shift_x: f32,
    pub shift_y: f32,
    pub crease_threshold: f32,
    pub chaining_image_threshold: f32,
    pub angle_splitting_threshold: f32,
    pub chain_smooth_tolerance: f32,
    pub view_vector: [f64; 3],
    pub view_vector_secondary: [f64; 3],
}

impl Default for LineartConf {
    fn default() -> Self {
        Self {
            view_projection: [[0.0; 4]; 4],
            view: [[0.0; 4]; 4],
            overscan: 0.1,
            max_occlusion_level: 2,
            crease_angle: 0.0,
            crease_cos: 0.0,
            draw_material_preview: 0,
            material_transparency: 0.0,
            use_contour: true,
            use_crease: true,
            use_material: false,
            use_edge_marks: true,
            use_intersections: true,
            use_loose: true,
            use_light_contour: false,
            use_shadow: false,
            use_contour_secondary: false,
            shadow_selection: 0,
            shadow_enclose_shapes: false,
            shadow_use_silhouette: false,
            fuzzy_intersections: false,
            fuzzy_everything: false,
            allow_boundaries: true,
            allow_overlapping_edges: false,
            allow_duplicated_types: false,
            remove_doubles: false,
            use_loose_as_contour: false,
            use_loose_edge_chain: false,
            use_geometry_space_chain: false,
            use_image_boundary_trimming: false,
            use_back_face_culling: false,
            filter_face_mark: false,
            filter_face_mark_invert: false,
            filter_face_mark_boundaries: false,
            filter_face_mark_keep_contour: true,
            force_crease: false,
            sharp_as_crease: true,
            chain_preserve_details: false,
            do_shadow_cast: false,
            light_reference_available: false,
            cam_is_persp: true,
            cam_is_persp_secondary: true,
            cam_obmat: [[0.0; 4]; 4],
            cam_obmat_secondary: [[0.0; 4]; 4],
            camera_pos: [0.0; 3],
            camera_pos_secondary: [0.0; 3],
            active_camera_pos: [0.0; 3],
            near_clip: 0.1,
            far_clip: 100.0,
            shift_x: 0.0,
            shift_y: 0.0,
            crease_threshold: 0.0,
            chaining_image_threshold: 0.001,
            angle_splitting_threshold: 0.0,
            chain_smooth_tolerance: 0.0,
            view_vector: [0.0, 0.0, -1.0],
            view_vector_secondary: [0.0, 0.0, -1.0],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LineartData {
    pub w: i32,
    pub h: i32,
    pub thread_count: i32,
    pub sizeof_triangle: i32,
    pub render_data_pool: LineartStaticMemPool,
    pub qtree: LineartQtree,
    pub geom: LineartGeom,
    pub conf: LineartConf,
    pub verts: Vec<LineartVert>,
    pub edges: Vec<LineartEdge>,
    pub triangles: Vec<LineartTriangle>,
    pub bounding_areas: Vec<LineartBoundingArea>,
    pub isect_scheduled_up_to: usize,
    pub isect_scheduled_up_to_index: i32,
    pub pending_edges: LineartPendingEdges,
    pub scheduled_count: i32,
    pub shadow_edges: Vec<LineartShadowEdge>,
    pub chains: Vec<LineartEdgeChain>,
    pub wasted_cuts: Vec<LineartEdgeSegment>,
    pub wasted_shadow_cuts: Vec<LineartShadowSegment>,
}

#[derive(Clone, Debug, Default)]
pub struct LineartCache {
    pub level_start: i32,
    pub level_end: i32,
    pub chain_data_pool: LineartStaticMemPool,
    pub shadow_data_pool: LineartStaticMemPool,
    pub chains: Vec<LineartEdgeChain>,
    pub shadow_elns: Vec<LineartElementLinkNode>,
    pub all_enabled_edge_types: u16,
}

#[derive(Clone, Debug, Default)]
pub struct LineartRenderTaskInfo {
    pub thread_id: i32,
    pub pending_edges: LineartPendingEdges,
}

#[derive(Clone, Debug, Default)]
pub struct LineartObjectInfo {
    pub original_ob: usize,
    pub original_ob_eval: usize,
    pub original_me: usize,
    pub model_view_proj: [[f64; 4]; 4],
    pub model_view: [[f64; 4]; 4],
    pub normal: [[f64; 4]; 4],
    pub v_eln: usize,
    pub usage: i32,
    pub override_intersection_mask: u8,
    pub intersection_priority: u8,
    pub global_i_offset: i32,
    pub obindex: i32,
    pub free_use_mesh: bool,
    pub pending_edges: LineartPendingEdges,
}

#[derive(Clone, Debug, Default)]
pub struct LineartObjectLoadTaskInfo {
    pub thread_id: i32,
    pub pending: Vec<usize>,
    pub total_faces: u64,
}

#[derive(Clone, Debug, Default)]
pub struct LineartBoundingArea {
    pub l: f64,
    pub r: f64,
    pub u: f64,
    pub b: f64,
    pub cx: f64,
    pub cy: f64,
    /// First of four quadrant children, or NULL_INDEX for a leaf.
    pub child: usize,
    pub lp: Vec<usize>,
    pub rp: Vec<usize>,
    pub up: Vec<usize>,
    pub bp: Vec<usize>,
    pub triangle_count: u32,
    pub max_triangle_count: u32,
    pub line_count: u32,
    pub max_line_count: u32,
    pub insider_triangle_count: u32,
    pub linked_triangles: Vec<usize>,
    pub linked_lines: Vec<usize>,
    pub linked_chains: Vec<LineartChainRegisterEntry>,
}

impl LineartBoundingArea {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.l && x <= self.r && y >= self.b && y <= self.u
    }
    pub fn is_leaf(&self) -> bool {
        self.child == NULL_INDEX
    }
}

pub fn lrt_tile(row: usize, col: usize, col_count: usize) -> usize {
    row * col_count + col
}
pub fn lrt_clamp(a: f64, min: f64, max: f64) -> f64 {
    if a < min {
        min
    } else if a > max {
        max
    } else {
        a
    }
}
pub fn lrt_max3_index(a: f64, b: f64, c: f64) -> usize {
    if a > b {
        if a > c {
            0
        } else if b > c {
            1
        } else {
            2
        }
    } else if b > c {
        1
    } else {
        2
    }
}
pub fn lrt_min3_index(a: f64, b: f64, c: f64) -> usize {
    if a < b {
        if a < c {
            0
        } else if b < c {
            1
        } else {
            2
        }
    } else if b < c {
        1
    } else {
        2
    }
}
pub fn double_close_looser(a: f64, b: f64) -> bool {
    a + DBL_LOOSER >= b && a - DBL_LOOSER <= b
}
pub fn double_close_enough(a: f64, b: f64) -> bool {
    a + DBL_EDGE_LIM >= b && a - DBL_EDGE_LIM <= b
}
pub fn double_close_enough_tri(a: f64, b: f64) -> bool {
    a + DBL_TRIANGLE_LIM >= b && a - DBL_TRIANGLE_LIM <= b
}
pub fn close_looser_v3(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| double_close_looser(a[i], b[i]))
}

fn ratiod(a: f64, b: f64, x: f64) -> f64 {
    if (b - a).abs() < f64::EPSILON {
        0.0
    } else {
        (x - a) / (b - a)
    }
}
fn interpolate(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Segment/segment intersection in image space (slope method, the active
/// upstream variant). Returns `(hit, ratio_on_a, aligned_shared_endpoint)`.
/// Ratio snaps to exactly 0 or 1 near the tips.
pub fn lineart_intersect_seg_seg(
    a1: [f64; 2],
    a2: [f64; 2],
    b1: [f64; 2],
    b2: [f64; 2],
) -> (bool, f64, bool) {
    let x_diff = a2[0] - a1[0];
    let x_diff2 = b2[0] - b1[0];
    let mut aligned = false;
    let mut ratio;
    let x;
    let shared = |p: [f64; 2], q: [f64; 2]| {
        double_close_enough(p[0], q[0]) && double_close_enough(p[1], q[1])
    };
    if double_close_enough(x_diff, 0.0) {
        if double_close_enough(x_diff2, 0.0) {
            if shared(a2, b1) || shared(a2, b2) {
                aligned = true;
                ratio = 1.0;
            } else if shared(a1, b1) || shared(a1, b2) {
                aligned = true;
                ratio = 0.0;
            } else {
                ratio = 0.0;
            }
            return (false, ratio, aligned);
        }
        let r2 = ratiod(b1[0], b2[0], a1[0]);
        x = interpolate(b1[0], b2[0], r2);
        let y = interpolate(b1[1], b2[1], r2);
        ratio = ratiod(a1[1], a2[1], y);
    } else if double_close_enough(x_diff2, 0.0) {
        ratio = ratiod(a1[0], a2[0], b1[0]);
        x = interpolate(a1[0], a2[0], ratio);
    } else {
        let k1 = (a2[1] - a1[1]) / x_diff;
        let k2 = (b2[1] - b1[1]) / x_diff2;
        if double_close_enough_tri(k2, k1) {
            if shared(a2, b1) || shared(a2, b2) {
                aligned = true;
                ratio = 1.0;
            } else if shared(a1, b1) || shared(a1, b2) {
                aligned = true;
                ratio = 0.0;
            } else {
                ratio = 0.0;
            }
            return (false, ratio, aligned);
        }
        x = (a1[1] - b1[1] - k1 * a1[0] + k2 * b1[0]) / (k2 - k1);
        ratio = (x - a1[0]) / x_diff;
    }
    if double_close_enough(b1[0], b2[0]) {
        let y = interpolate(a1[1], a2[1], ratio);
        if y > b1[1].max(b2[1]) || y < b1[1].min(b2[1]) {
            return (false, ratio, aligned);
        }
    } else if ratio <= 0.0
        || ratio > 1.0
        || (b1[0] > b2[0] && x > b1[0])
        || (b1[0] < b2[0] && x < b1[0])
        || (b2[0] > b1[0] && x > b2[0])
        || (b2[0] < b1[0] && x < b2[0])
    {
        return (false, ratio, aligned);
    }
    if double_close_enough_tri(ratio, 1.0) {
        ratio = 1.0;
    } else if double_close_enough_tri(ratio, 0.0) {
        ratio = 0.0;
    }
    (true, ratio, aligned)
}

/// Like above, but the hit only needs to fall within segment a; segment b
/// is treated as an infinite line (vector method, the active variant).
pub fn lineart_line_isec_2d_ignore_line2pos(
    a1: [f64; 2],
    a2: [f64; 2],
    b1: [f64; 2],
    b2: [f64; 2],
) -> (bool, f64) {
    let s10 = [a2[0] - a1[0], a2[1] - a1[1]];
    let s32 = [b2[0] - b1[0], b2[1] - b1[1]];
    let div = s10[0] * s32[1] - s10[1] * s32[0];
    if div == 0.0 {
        return (false, 0.0);
    }
    let u = a2[0] * a1[1] - a2[1] * a1[0];
    let v = b2[0] * b1[1] - b2[1] * b1[0];
    let rx = ((s32[0] * u) - (s10[0] * v)) / div;
    let ry = ((s32[1] * u) - (s10[1] * v)) / div;
    let ratio = if (a2[0] - a1[0]).abs() > (a2[1] - a1[1]).abs() {
        ratiod(a1[0], a2[0], rx)
    } else {
        ratiod(a1[1], a2[1], ry)
    };
    (
        ratio >= -DBL_EDGE_LIM && ratio <= 1.0 + DBL_EDGE_LIM,
        ratio,
    )
}

/// Parameters of the grease-pencil generation entry point, declared here
/// and consumed by the chain/cpu implementations.
#[derive(Clone, Debug, Default)]
pub struct GpencilGenerateParams {
    pub level_start: i32,
    pub level_end: i32,
    pub mat_nr: i32,
    pub edge_types: i16,
    pub mask_switches: u8,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub thickness: f32,
    pub opacity: f32,
    pub fill_strokes: bool,
    pub shadow_selection: u8,
    pub silhouette_mode: u8,
    pub source_vgname: String,
    pub vgname: String,
    pub modifier_flags: i32,
    pub modifier_calculation_flags: i32,
}

pub fn mod_lineart_chain_count(ec: &LineartEdgeChain) -> usize {
    ec.chain.len()
}

pub fn mod_lineart_chain_clear_picked_flag(lc: &mut LineartCache) {
    for chain in &mut lc.chains {
        chain.picked = 0;
    }
}

pub fn mod_lineart_chain_compute_length(ec: &mut LineartEdgeChain) -> f32 {
    let mut length = 0.0f32;
    for pair in ec.chain.windows(2) {
        let dx = pair[1].pos[0] - pair[0].pos[0];
        let dy = pair[1].pos[1] - pair[0].pos[1];
        length += (dx * dx + dy * dy).sqrt();
    }
    ec.length = length;
    length
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_values() {
        assert_eq!(MOD_LINEART_EDGE_FLAG_ALL_TYPE, 0x01ff);
        assert_eq!(MOD_LINEART_EDGE_FLAG_INIT_TYPE, 0x37);
        // Upstream MOD_lineart.hh: ILLUMINATED (1<<0) | SHADED (1<<1) |
        // INHIBITED (1<<3) | ILLUMINATED_SHAPE (1<<6) = 75.
        assert_eq!(LRT_SHADOW_TEST_SHAPE_BITS, 0b100_1011);
        assert_eq!(LRT_MEMORY_POOL_1MB, 1_048_576);
    }

    #[test]
    fn edge_identifier_packs() {
        let id = lrt_edge_identifier(3 << LRT_OBINDEX_SHIFT, 5, 9);
        assert_eq!((id >> 32) as u32, (3 << 20) | 5);
        assert_eq!(id as u32, (3 << 20) | 9);
    }

    #[test]
    fn crossing_segments() {
        let (hit, ratio, aligned) =
            lineart_intersect_seg_seg([0.0, 0.0], [1.0, 1.0], [0.0, 1.0], [1.0, 0.0]);
        assert!(hit && !aligned);
        assert!((ratio - 0.5).abs() < 1e-9);
    }

    #[test]
    fn shared_endpoint_is_aligned_not_hit() {
        let (hit, ratio, aligned) =
            lineart_intersect_seg_seg([0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [2.0, 0.0]);
        assert!(!hit && aligned && ratio == 1.0);
    }

    #[test]
    fn ignore_line2pos_extends_b() {
        let (hit, ratio) =
            lineart_line_isec_2d_ignore_line2pos([0.0, 0.0], [1.0, 0.0], [0.5, 1.0], [0.5, 2.0]);
        assert!(hit && (ratio - 0.5).abs() < 1e-9);
    }

    #[test]
    fn pending_edges_active_window() {
        let mut pe = LineartPendingEdges::default();
        pe.push(7);
        pe.push(8);
        assert_eq!(pe.active(), &[7, 8]);
    }
}

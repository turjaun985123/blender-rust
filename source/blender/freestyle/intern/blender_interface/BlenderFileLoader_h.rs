//! BlenderFileLoader.h: mesh import state and clipping interface.
pub const ORIGINAL_PATH: &str =
    "source/blender/freestyle/intern/blender_interface/BlenderFileLoader.h";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:BlenderFileLoader";
/// IndexedFaceSet::FaceEdgeMark bits.
pub mod face_edge_mark {
    pub const FACE_MARK: u32 = 1 << 0;
    pub const EDGE_MARK_V1V2: u32 = 1 << 1;
    pub const EDGE_MARK_V2V3: u32 = 1 << 2;
    pub const EDGE_MARK_V3V1: u32 = 1 << 3;
}
/// Clip classification per vertex (defines in BlenderFileLoader.cpp).
pub const CLIPPED_BY_NEAR: i32 = -1;
pub const NOT_CLIPPED: i32 = 0;
pub const CLIPPED_BY_FAR: i32 = 1;
/// LoaderState: write cursors into the vertex/normal/mark/index arrays
/// plus the running bbox. Owned vectors replace the raw pointers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoaderState {
    pub vertices: Vec<f32>,
    pub normals: Vec<f32>,
    pub marks: Vec<u32>,
    pub vertex_indices: Vec<u32>,
    pub normal_indices: Vec<u32>,
    pub material_indices: Vec<u32>,
    pub current_index: u32,
    pub current_material_index: u32,
    pub min_bbox: [f32; 3],
    pub max_bbox: [f32; 3],
}
impl LoaderState {
    /// addTriangle: append 3 verts/normals, grow bbox, record marks.
    /// Indices are float offsets (currentIndex, advancing by 3).
    pub fn add_triangle(&mut self, v: [[f32; 3]; 3], n: [[f32; 3]; 3],
                        face_mark: bool, edge_marks: [bool; 3]) {
        if self.current_index == 0 {
            self.min_bbox = v[0];
            self.max_bbox = v[0];
        }
        for i in 0..3 {
            self.vertices.extend_from_slice(&v[i]);
            self.normals.extend_from_slice(&n[i]);
            for j in 0..3 {
                if self.min_bbox[j] > v[i][j] { self.min_bbox[j] = v[i][j]; }
                if self.max_bbox[j] < v[i][j] { self.max_bbox[j] = v[i][j]; }
            }
            self.vertex_indices.push(self.current_index);
            self.normal_indices.push(self.current_index);
            self.material_indices.push(self.current_material_index);
            self.current_index += 3;
        }
        let mut marks = 0u32;
        if face_mark { marks |= face_edge_mark::FACE_MARK; }
        if edge_marks[0] { marks |= face_edge_mark::EDGE_MARK_V1V2; }
        if edge_marks[1] { marks |= face_edge_mark::EDGE_MARK_V2V3; }
        if edge_marks[2] { marks |= face_edge_mark::EDGE_MARK_V3V1; }
        self.marks.push(marks);
    }
}
/// Degenerate-triangle repair record (`detri_t` upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Detri {
    pub vi_a: u32,
    pub vi_b: u32,
    pub vi_p: u32,
    pub v: [f64; 3],
    pub n: u32,
}
/// Loader configuration/state declared by the header.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderFileLoader {
    pub num_faces_read: u32,
    pub smooth: bool,
    pub z_near: f32,
    pub z_far: f32,
    pub z_offset: f32,
    pub has_render_monitor: bool,
    pub has_scene: bool,
}
impl BlenderFileLoader {
    /// `smooth` comes from FREESTYLE_FACE_SMOOTHNESS_FLAG on the view layer.
    pub fn new(face_smoothness_flag: bool) -> Self {
        Self { smooth: face_smoothness_flag, ..Self::default() }
    }
    pub fn num_faces_read(&self) -> u32 { self.num_faces_read }
    pub fn set_render_monitor(&mut self, present: bool) {
        self.has_render_monitor = present;
    }
    /// Clip planes from the render clip range (Load() prologue).
    pub fn set_clip_range(&mut self, clip_start: f32, clip_end: f32) {
        if clip_start < 0.0 {
            self.z_near = -0.001;
            self.z_offset = clip_start + self.z_near;
            self.z_far = -clip_end + self.z_offset;
        } else {
            self.z_near = -clip_start;
            self.z_far = -clip_end;
            self.z_offset = 0.0;
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn clip_range() {
        let mut l = BlenderFileLoader::new(true);
        assert!(l.smooth);
        l.set_clip_range(0.1, 100.0);
        assert_eq!((l.z_near, l.z_far, l.z_offset), (-0.1, -100.0, 0.0));
        l.set_clip_range(-0.5, 100.0);
        assert_eq!(l.z_near, -0.001);
        assert!((l.z_offset - (-0.501)).abs() < 1e-7);
        assert!((l.z_far - (-100.501)).abs() < 1e-4); }
    #[test] fn add_triangle_state() {
        let mut ls = LoaderState::default();
        ls.current_material_index = 2;
        ls.add_triangle([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, -1.0]],
                        [[0.0, 0.0, 1.0]; 3], true, [true, false, true]);
        assert_eq!(ls.current_index, 9);
        assert_eq!(ls.vertex_indices, vec![0, 3, 6]);
        assert_eq!(ls.material_indices, vec![2, 2, 2]);
        assert_eq!(ls.min_bbox, [0.0, 0.0, -1.0]);
        assert_eq!(ls.max_bbox, [1.0, 1.0, 0.0]);
        assert_eq!(ls.marks[0], 1 | 2 | 8); } }

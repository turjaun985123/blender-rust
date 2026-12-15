//! Rust port of upstream Blender file `intern/cycles/subd/split.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/split.h";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: Patch/Mesh/Camera pointers replaced by indices and local stand-in types; method bodies in split.cpp port";

//! DiagSplit declarations: adaptive, crack-free patch splitting.
//! Full algorithm is in the split.cpp port; this header port carries the
//! parameter/result types and the public surface as a trait.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: [f32;4], pub y: [f32;4], pub z: [f32;4] }
impl Transform {
    pub const IDENTITY: Self = Self { x:[1.0,0.0,0.0,0.0], y:[0.0,1.0,0.0,0.0], z:[0.0,0.0,1.0,0.0] };
}
/// SubdParams (subd/dice.h): defaults verified against upstream.
#[derive(Clone, Debug)]
pub struct SubdParams {
    pub ptex: bool,
    pub test_steps: i32,
    pub split_threshold: i32,
    pub dicing_rate: f32,
    pub max_level: i32,
    pub has_camera: bool,
    pub objecttoworld: Transform,
}
impl Default for SubdParams {
    fn default() -> Self {
        Self { ptex: false, test_steps: 3, split_threshold: 1, dicing_rate: 1.0,
               max_level: 12, has_camera: false, objecttoworld: Transform::IDENTITY }
    }
}
/// Mesh::SubdFace stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubdFace { pub start_corner: i32, pub num_corners: i32, pub ptex_offset: i32 }
impl SubdFace { pub fn is_quad(&self) -> bool { self.num_corners == 4 } }
/// Patch stand-in: evaluation is supplied by the caller in the .cpp port.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PatchInfo { pub from_ngon: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubPatchShape { Triangle, #[default] Quad }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubEdgeRef {
    pub start_vert_index: i32, pub end_vert_index: i32, pub mid_vert_index: i32,
    pub t: i32, pub length: f32, pub second_vert_index: i32, pub depth: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubPatchEdgeRef {
    pub edge_index: usize, pub reversed: bool, pub own_vertex: bool, pub own_edge: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SubPatch {
    pub patch: usize, pub face_index: i32, pub corner: i32,
    pub shape: SubPatchShape, pub inner_grid_vert_offset: i32,
    pub triangles_offset: i32, pub uvs: [Float2; 4], pub edges: [SubPatchEdgeRef; 4],
}
/// Public DiagSplit surface.
pub trait DiagSplitApi {
    fn split_patches(&mut self);
    fn get_num_subpatches(&self) -> usize;
    fn get_subpatch(&self, i: usize) -> &SubPatch;
    fn get_num_verts(&self) -> i32;
    fn get_num_triangles(&self) -> i32;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let p = SubdParams::default();
        assert_eq!((p.test_steps, p.split_threshold, p.max_level), (3, 1, 12));
        assert_eq!(p.dicing_rate, 1.0);
        assert!(SubdFace { start_corner: 0, num_corners: 4, ptex_offset: 0 }.is_quad());
    }
}

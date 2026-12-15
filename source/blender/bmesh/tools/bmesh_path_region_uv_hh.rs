//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path_region_uv.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declarations for the UV-space region between two elements: like the
//! mesh path region, but walking loops and only crossing where UVs are
//! shared, so seams bound the region.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path_region_uv.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

/// A UV element used as a region endpoint. Vert/edge endpoints are
/// given as a loop (the loop's vertex, resp. the loop's edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvElem {
    Loop(usize),
    Face(usize),
}

/// UV region between two elements. Vert/edge results are loop indices
/// (upstream returns `BMLoop`s); face results are face indices.
/// `cd_loop_uv_offset` selects the UV layer in upstream custom data;
/// in this port loops carry their UVs directly and the offset is kept
/// only for signature parity (must be >= 0).
pub trait MeshCalcPathUvRegion {
    fn calc_path_uv_region_vert(
        &self,
        src: UvElem,
        dst: UvElem,
        cd_loop_uv_offset: i32,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_uv_region_edge(
        &self,
        src: UvElem,
        dst: UvElem,
        cd_loop_uv_offset: i32,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_uv_region_face(
        &self,
        src: UvElem,
        dst: UvElem,
        cd_loop_uv_offset: i32,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uv_elem_variants_are_distinct() {
        assert_ne!(UvElem::Loop(2), UvElem::Face(2));
    }
}

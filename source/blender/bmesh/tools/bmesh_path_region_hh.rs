//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path_region.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declarations for the region spanned by shortest paths between two
//! elements (unordered: every element on some shortest path).

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path_region.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

/// A mesh element used as a region endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elem {
    Vert(usize),
    Edge(usize),
    Face(usize),
}

/// Region between two elements, as vertices, edges or faces.
/// `filter_fn` returning false blocks an element from the walk.
pub trait MeshCalcPathRegion {
    fn calc_path_region_vert(
        &self,
        src: Elem,
        dst: Elem,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_region_edge(
        &self,
        src: Elem,
        dst: Elem,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_region_face(
        &self,
        src: Elem,
        dst: Elem,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elem_variants_are_distinct() {
        assert_ne!(Elem::Vert(1), Elem::Edge(1));
        assert_ne!(Elem::Edge(1), Elem::Face(1));
    }
}

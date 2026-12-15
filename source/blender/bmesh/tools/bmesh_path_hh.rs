//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declarations for shortest-path search between two mesh elements.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Options shared by the three path searches (`BMCalcPathParams`).
#[derive(Clone, Copy, Debug, Default)]
pub struct CalcPathParams {
    /// Cost is 1 per step instead of geometric length.
    pub use_topology_distance: bool,
    /// Also step across faces (vert-to-vert over a face, edge ring
    /// steps, face-to-face through a shared vertex).
    pub use_step_face: bool,
}

/// Dijkstra shortest paths over vertices, edges and faces.
/// Each returns the element indices from source to destination
/// inclusive, or an empty vec when unreachable. `filter_fn` returning
/// false marks an element as blocked (never entered).
pub trait MeshCalcPath {
    fn calc_path_vert(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_edge(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_face(
        &self,
        src: usize,
        dst: usize,
        params: &CalcPathParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_geometric_edge_steps() {
        let p = CalcPathParams::default();
        assert!(!p.use_topology_distance);
        assert!(!p.use_step_face);
    }
}

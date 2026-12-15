//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_path_uv.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Declarations for shortest-path search in UV space.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_path_uv.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Options shared by the UV path searches (`BMCalcPathUVParams`).
#[derive(Clone, Copy, Debug)]
pub struct CalcPathUvParams {
    /// Cost is 1 per step instead of UV distance.
    pub use_topology_distance: bool,
    /// Also step across faces.
    pub use_step_face: bool,
    /// UV layer selector in upstream custom data; loops in this port
    /// carry UVs directly, kept for signature parity.
    pub cd_loop_uv_offset: i32,
    /// V-axis aspect correction: UV y is divided by this before
    /// measuring. Must be non-zero.
    pub aspect_y: f32,
}

impl Default for CalcPathUvParams {
    fn default() -> Self {
        Self {
            use_topology_distance: false,
            use_step_face: false,
            cd_loop_uv_offset: 0,
            aspect_y: 1.0,
        }
    }
}

/// Dijkstra shortest paths over UV loops (vert/edge results are loop
/// indices) and faces. Empty vec when unreachable; `filter_fn`
/// returning false blocks an element.
pub trait MeshCalcPathUv {
    fn calc_path_uv_vert(
        &self,
        src_loop: usize,
        dst_loop: usize,
        params: &CalcPathUvParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_uv_edge(
        &self,
        src_loop: usize,
        dst_loop: usize,
        params: &CalcPathUvParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
    fn calc_path_uv_face(
        &self,
        src_face: usize,
        dst_face: usize,
        params: &CalcPathUvParams,
        filter_fn: &dyn Fn(usize) -> bool,
    ) -> Vec<usize>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_aspect_is_neutral() {
        assert_eq!(CalcPathUvParams::default().aspect_y, 1.0);
    }
}

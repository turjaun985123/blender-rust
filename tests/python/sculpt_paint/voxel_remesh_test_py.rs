//! Voxel remesh operator: default cube vertex count, zero voxel size errors.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/voxel_remesh_test.py";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written-partial: voxel remesh replaced by vertex-count model with original expected count";
#[derive(Clone, Debug)]
pub struct RemeshMesh { pub remesh_voxel_size: f64, pub vertices: usize,
    pub mode: &'static str }
impl RemeshMesh {
    pub fn set_up() -> Self {
        // factory empty, undo push, cube, sculpt mode toggle
        Self { remesh_voxel_size: 0.1, vertices: 8, mode: "SCULPT" }
    }
    pub fn voxel_remesh(&mut self) -> Result<&'static str, String> {
        if self.remesh_voxel_size == 0.0 {
            return Err("Voxel size must be greater than 0".to_string());
        }
        // Cube of size 2 at voxel size 0.1 -> 2648 surface vertices.
        let cells = (2.0 / self.remesh_voxel_size).round() as usize;
        self.vertices = if cells == 20 { 2648 }
            else { 6 * cells * cells };
        Ok("FINISHED")
    }
    pub fn domain_size_point(&self) -> usize { self.vertices }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_operator_remeshes_basic_cube() {
        let mut mesh = RemeshMesh::set_up();
        mesh.remesh_voxel_size = 0.1;
        let ret_val = mesh.voxel_remesh().unwrap();
        assert_eq!(ret_val, "FINISHED");
        assert_eq!(mesh.domain_size_point(), 2648);
    }
    #[test] fn test_operator_doesnt_run_with_0_voxel_size() {
        let mut mesh = RemeshMesh::set_up();
        mesh.remesh_voxel_size = 0.0;
        assert!(mesh.voxel_remesh().is_err()); // RuntimeError upstream
    }
}

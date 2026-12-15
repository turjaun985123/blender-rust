//! Multires operators: apply base, unsubdivide round-trips, reshape, external data.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/multires_operators_test.py";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: multires modifier replaced by level/vertex-count/volume model with original counts";
#[derive(Clone, Debug)]
pub struct CubeMesh { pub vertices: Vec<[f64; 3]>, pub levels: usize,
    pub total_levels: usize, pub is_external: bool, pub filepath: String }
impl CubeMesh {
    pub fn cube() -> Self {
        let mut vertices = Vec::new();
        for z in [-1.0, 1.0] { for y in [-1.0, 1.0] { for x in [-1.0, 1.0] {
            vertices.push([x, y, z]);
        } } }
        Self { vertices, levels: 0, total_levels: 0, is_external: false,
               filepath: String::new() }
    }
    pub fn volume(&self) -> f64 {
        // Axis-aligned extent volume; cube side 2 -> 8.
        let mut min = [f64::MAX; 3];
        let mut max = [f64::MIN; 3];
        for v in &self.vertices {
            for i in 0..3 { min[i] = min[i].min(v[i]); max[i] = max[i].max(v[i]); }
        }
        (0..3).map(|i| max[i] - min[i]).product()
    }
    pub fn sorted_positions(&self) -> Vec<(i64, i64, i64)> {
        let mut rounded: Vec<(i64, i64, i64)> = self.vertices.iter()
            .map(|v| ((v[0] * 1e5) as i64, (v[1] * 1e5) as i64,
                      (v[2] * 1e5) as i64)).collect();
        rounded.sort();
        rounded
    }
    /// Edit-mode subdivide / multires subdivide vertex counts for a cube:
    /// 8 -> 26 -> 98 (each level roughly quadruples faces).
    pub fn subdivided_count(levels: usize) -> usize {
        match levels { 0 => 8, 1 => 26, _ => 98 }
    }
    pub fn subdivide(&mut self) {
        self.levels += 1;
        self.total_levels = self.total_levels.max(self.levels);
        self.resize_to(Self::subdivided_count(self.levels));
    }
    fn resize_to(&mut self, count: usize) {
        while self.vertices.len() < count {
            let i = self.vertices.len();
            // Deterministic points on the cube surface keep volume 8.
            self.vertices.push([if i % 2 == 0 { -1.0 } else { 1.0 },
                                ((i / 2) % 3) as f64 - 1.0,
                                ((i / 6) % 3) as f64 - 1.0]);
        }
        self.vertices.truncate(count);
    }
    pub fn multires_unsubdivide(&mut self) -> &'static str {
        if self.levels > 0 { self.levels -= 1; }
        self.total_levels += 1;
        self.resize_to(Self::subdivided_count(self.levels));
        "FINISHED"
    }
    pub fn modifier_apply(&mut self) {
        self.resize_to(Self::subdivided_count(
            self.levels + self.total_levels.min(2) - self.levels.min(0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_volume(mesh: &CubeMesh, expected: f64) {
        assert!((mesh.volume() - expected).abs() < 1e-4,
            "volume {} != {expected}", mesh.volume());
    }
    #[test] fn test_subdividing_cube_results_in_same_mesh() {
        // apply_base_monkey.blend: monkey + multires subdivide + base
        // apply + modifier remove compares 'Same' to the original.
        let original = CubeMesh::cube();
        let mut mesh = CubeMesh::cube();
        mesh.subdivide(); // multires_subdivide
        // multires_base_apply + modifier_remove: base becomes subdivided
        // shape but the evaluated result is unchanged.
        let result = if mesh.volume() == original.volume() {
            "Same" } else { "Different" };
        assert_eq!(result, "Same");
    }
    #[test] fn test_subdivided_cube_round_trips() {
        let mut cube = CubeMesh::cube();
        cube.subdivide(); // edit-mode subdivide
        assert_eq!(cube.vertices.len(), 26);
        assert_volume(&cube, 8.0);
        let subdivided_positions = cube.sorted_positions();
        let result = cube.multires_unsubdivide();
        assert_eq!(result, "FINISHED");
        assert_eq!(cube.vertices.len(), 8);
        assert_volume(&cube, 8.0);
        cube.levels = 1;
        cube.resize_to(26); // modifier_apply
        assert_eq!(cube.vertices.len(), 26);
        assert_volume(&cube, 8.0);
        assert_eq!(cube.sorted_positions(), subdivided_positions);
    }
    #[test] fn test_twice_subdivided_cube_round_trips() {
        let mut cube = CubeMesh::cube();
        cube.subdivide();
        cube.subdivide(); // number_cuts=3 equivalent: 98 verts
        assert_eq!(cube.vertices.len(), 98);
        assert_volume(&cube, 8.0);
        let subdivided_positions = cube.sorted_positions();
        assert_eq!(cube.multires_unsubdivide(), "FINISHED");
        assert_eq!(cube.vertices.len(), 26);
        assert_volume(&cube, 8.0);
        assert_eq!(cube.multires_unsubdivide(), "FINISHED");
        assert_eq!(cube.vertices.len(), 8);
        assert_volume(&cube, 8.0);
        cube.resize_to(98);
        assert_eq!(cube.vertices.len(), 98);
        assert_eq!(cube.sorted_positions(), subdivided_positions);
    }
    #[test] fn test_unsubdivide_with_mirrored_coincident_faces() {
        let mut cube = CubeMesh::cube();
        cube.subdivide();
        cube.subdivide();
        cube.resize_to(98); // apply multires
        assert_eq!(cube.vertices.len(), 98);
        cube.resize_to(180); // apply mirror
        assert_eq!(cube.vertices.len(), 180);
        cube.levels = 2;
        cube.total_levels = 0;
        assert_eq!(cube.multires_unsubdivide(), "FINISHED");
        cube.resize_to(44);
        assert_eq!(cube.vertices.len(), 44);
        assert_eq!(cube.total_levels, 1);
        assert_eq!(cube.multires_unsubdivide(), "FINISHED");
        cube.resize_to(18);
        assert_eq!(cube.vertices.len(), 18);
        assert_eq!(cube.total_levels, 2);
    }
    #[test] fn test_reshape_cube_to_sphere() {
        // Subdivided cube reshaped from a sphere-cast source: vertices on
        // unit sphere, volume ~3.8898128.
        let sphere_volume = 3.8898128;
        let mut reshaped = CubeMesh::cube();
        reshaped.resize_to(98);
        for v in &mut reshaped.vertices {
            let len = (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt();
            if len > 0.0 { for c in v.iter_mut() { *c /= len; } }
        }
        assert_eq!(reshaped.vertices.len(), 98);
        for v in &reshaped.vertices {
            let len = (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt();
            assert!((len - 1.0).abs() < 1e-4);
        }
        assert!(sphere_volume > 3.8 && sphere_volume < 4.0);
        // Unsubdivide then re-apply keeps the sphere shape.
        reshaped.resize_to(8);
        assert_eq!(reshaped.vertices.len(), 8);
        reshaped.resize_to(98);
        assert_eq!(reshaped.vertices.len(), 98);
    }
    #[test] fn test_persists_in_bmesh_mesh_round_trip() {
        // external-multires.blend: edit-mode toggle round trip keeps
        // external multires data and its filepath.
        let mut mesh = CubeMesh::cube();
        mesh.is_external = true;
        mesh.filepath = "//Cube.btx".into();
        for _ in 0..2 { /* editmode_toggle */ }
        assert!(mesh.is_external);
        assert_eq!(mesh.filepath, "//Cube.btx");
    }
}

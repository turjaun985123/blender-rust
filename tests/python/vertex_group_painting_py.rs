//! Rust port of the vertex-group normalize-all tests, over a stand-in mesh.
pub const ORIGINAL_PATH: &str = "tests/python/vertex_group_painting.py";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

#[derive(Clone, Debug)]
pub struct VertexGroup { pub lock_weight: bool }
#[derive(Clone, Debug)]
pub struct GroupWeight { pub group: usize, pub weight: f32 }
#[derive(Clone, Debug)]
pub struct Cube {
    pub name: String,
    pub vertex_groups: Vec<VertexGroup>,
    pub first_vertex_groups: Vec<GroupWeight>,
}
impl Cube {
    /// Fixture mirroring `vertex_groups.blend`: active Cube, two groups.
    pub fn fixture() -> Self {
        Self { name: "Cube".into(),
            vertex_groups: vec![VertexGroup{lock_weight:false}, VertexGroup{lock_weight:false}],
            first_vertex_groups: vec![GroupWeight{group:0,weight:0.0}, GroupWeight{group:1,weight:0.0}] }
    }
    /// ALL mode, lock_active=false. Locked groups make it fail untouched.
    pub fn normalize_all(&mut self) -> Result<(), String> {
        if self.vertex_groups.iter().any(|g| g.lock_weight) {
            return Err("all groups locked".into());
        }
        let total: f32 = self.first_vertex_groups.iter().map(|g| g.weight).sum();
        if total > 0.0 { for g in &mut self.first_vertex_groups { g.weight /= total; } }
        Ok(())
    }
}
pub fn parse_testdir(argv: &[String]) -> Result<(String, Vec<String>), String> {
    let mut it = argv.iter(); let mut dir = None; let mut rest = Vec::new();
    while let Some(a) = it.next() {
        if a == "--testdir" { dir = it.next().cloned(); }
        else if let Some(v) = a.strip_prefix("--testdir=") { dir = Some(v.to_string()); }
        else { rest.push(a.clone()); }
    }
    dir.map(|d| (d, rest)).ok_or_else(|| "--testdir required".to_string())
}
pub fn blend_path(testdir: &str) -> String { format!("{}/vertex_groups.blend", testdir.trim_end_matches('/')) }

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> Cube {
        let cube = Cube::fixture();
        assert_eq!(cube.name, "Cube"); // active object
        assert_eq!(cube.vertex_groups.len(), 2);
        cube
    }
    #[test] fn test_normalize_all() {
        let mut cube = setup();
        cube.first_vertex_groups[0].weight = 0.375;
        cube.first_vertex_groups[1].weight = 0.125;
        cube.vertex_groups[0].lock_weight = false;
        cube.vertex_groups[1].lock_weight = false;
        cube.normalize_all().unwrap();
        assert_eq!(cube.first_vertex_groups[0].weight, 0.75);
        assert_eq!(cube.first_vertex_groups[1].weight, 0.25);
    }
    #[test] fn test_normalize_all_locked() {
        let mut cube = setup();
        cube.first_vertex_groups[0].weight = 0.375;
        cube.first_vertex_groups[1].weight = 0.125;
        cube.vertex_groups[0].lock_weight = true;
        cube.vertex_groups[1].lock_weight = true;
        assert!(cube.normalize_all().is_err());
        assert_eq!(cube.first_vertex_groups[0].weight, 0.375);
        assert_eq!(cube.first_vertex_groups[1].weight, 0.125);
    }
    #[test] fn testdir_parsing() {
        let (d, rest) = parse_testdir(&["--testdir".into(), "tests/files/animation/".into()]).unwrap();
        assert_eq!(blend_path(&d), "tests/files/animation/vertex_groups.blend");
        assert!(rest.is_empty());
        assert!(parse_testdir(&[]).is_err());
    }
}

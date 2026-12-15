//! Rust mirror of upstream `intern/cycles/scene/procedural.cpp`.
//! Manager update loop: generate each procedural in scene order,
//! honouring cancel; dirty flag clears only after a complete pass.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/procedural.cpp";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "procedural_base";
pub const NODE_TYPE_IS_ABSTRACT: bool = true;

#[derive(Clone, Debug, Default)]
pub struct Progress { pub cancelled: bool, pub status: Vec<String> }
impl Progress {
    pub fn set_status(&mut self, s: &str) { self.status.push(s.to_string()); }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProceduralRecord {
    pub name: String,
    pub generate_count: usize,
    pub creates: Vec<String>,
}
impl ProceduralRecord {
    pub fn new(name: &str, creates: &[&str]) -> Self {
        Self { name: name.to_string(), generate_count: 0,
            creates: creates.iter().map(|s| s.to_string()).collect() }
    }
    pub fn generate(&mut self, scene: &mut Scene) {
        self.generate_count += 1;
        for kind in &self.creates {
            scene.generated_nodes.push((self.name.clone(), kind.clone()));
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub procedurals: Vec<ProceduralRecord>,
    pub generated_nodes: Vec<(String, String)>,
    pub update_stats_entries: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProceduralManager { need_update: bool }
impl Default for ProceduralManager {
    fn default() -> Self { Self { need_update: true } }
}
impl ProceduralManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn update(&mut self, scene: &mut Scene, progress: &mut Progress) {
        if !self.need_update() { return; }
        progress.set_status("Updating Procedurals");
        let mut procedurals = std::mem::take(&mut scene.procedurals);
        for procedural in &mut procedurals {
            if progress.cancelled {
                scene.procedurals = procedurals;
                return;
            }
            procedural.generate(scene);
        }
        scene.procedurals = procedurals;
        if progress.cancelled { return; }
        scene.update_stats_entries.push("procedurals:update".to_string());
        self.need_update = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generates_in_order_and_clears() {
        let mut scene = Scene { procedurals: vec![
            ProceduralRecord::new("a", &["mesh"]),
            ProceduralRecord::new("b", &["object", "mesh"])], ..Default::default() };
        let mut mgr = ProceduralManager::new();
        let mut progress = Progress::default();
        mgr.update(&mut scene, &mut progress);
        assert!(!mgr.need_update());
        assert_eq!(scene.generated_nodes.len(), 3);
        mgr.update(&mut scene, &mut progress);
        assert_eq!(scene.procedurals[0].generate_count, 1);
        mgr.tag_update();
        mgr.update(&mut scene, &mut progress);
        assert_eq!(scene.procedurals[0].generate_count, 2);
    }
    #[test]
    fn cancel_keeps_dirty() {
        let mut scene = Scene { procedurals: vec![
            ProceduralRecord::new("a", &["mesh"])], ..Default::default() };
        let mut mgr = ProceduralManager::new();
        let mut progress = Progress { cancelled: true, status: Vec::new() };
        mgr.update(&mut scene, &mut progress);
        assert!(mgr.need_update());
        assert_eq!(scene.procedurals[0].generate_count, 0);
    }
}

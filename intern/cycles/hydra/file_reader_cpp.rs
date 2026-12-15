//! Rust port of `intern/cycles/hydra/file_reader.cpp`: opening a USD stage,
//! running it through the Hydra scene-index chain into a Cycles session,
//! then optionally adopting the first camera found.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/file_reader.cpp";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: USD stage, scene indices and render index are stand-ins recording the pipeline order";

pub const TASK_PATH: &str = "/_hdCycles/DummyHdTask";
pub const ROOT_PATH: &str = "/";
pub const RENDER_TAGS: &[&str] = &["geometry", "render"];

/// Dummy task whose only job is to publish render-tag tokens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DummyHdTask { pub id: String, pub tags: Vec<&'static str> }
impl DummyHdTask {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), tags: RENDER_TAGS.to_vec() }
    }
    pub fn sync(&mut self) {}
    pub fn prepare(&mut self) {}
    pub fn execute(&mut self) {}
    pub fn render_tags(&self) -> &[&'static str] { &self.tags }
}

/// Scene-index stages applied to the stage, in order.
pub const SCENE_INDEX_CHAIN: &[&str] = &[
    "stage", "ext_computation_primvar_pruning", "flattening",
    "material_bindings_resolving", "merging_with_task",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StageInfo {
    pub opened: bool,
    pub meters_per_unit: f64,
    pub camera_paths: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadOutcome {
    pub steps: Vec<&'static str>,
    pub error: Option<String>,
    pub stage_meters_per_unit: Option<f64>,
    pub keep_nodes: bool,
    pub camera_applied: Option<String>,
    pub committed: bool,
}

pub struct HdCyclesFileReader;
impl HdCyclesFileReader {
    /// Model `read(session, filepath, use_camera)`. The delegate is built
    /// with keep_nodes=true because the session outlives the reader.
    pub fn read(filepath: &str, use_camera: bool, stage: &StageInfo) -> ReadOutcome {
        let mut out = ReadOutcome { keep_nodes: true, ..Default::default() };
        out.steps.push("register_usd_plugins");
        if !stage.opened {
            out.error = Some(format!("USD failed to read {filepath}"));
            return out;
        }
        out.steps.push("open_stage");
        // Stage units travel through the render-settings map.
        out.stage_meters_per_unit = Some(stage.meters_per_unit);
        out.steps.push("create_delegate_keep_nodes");
        out.steps.push("create_render_index");
        for stage_name in SCENE_INDEX_CHAIN { out.steps.push(stage_name); }
        out.steps.push("insert_merging_scene_index");
        out.steps.push("apply_pending_updates");
        out.steps.push("enqueue_collection_to_sync");
        out.steps.push("sync_all_tasks");
        out.steps.push("commit_resources");
        out.committed = true;
        if use_camera {
            // First camera prim in traversal order wins.
            if let Some(cam) = stage.camera_paths.first() {
                out.camera_applied = Some(cam.clone());
                out.steps.push("apply_first_camera");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_stage_reports_error() {
        let out = HdCyclesFileReader::read("missing.usd", true, &StageInfo::default());
        assert!(out.error.is_some());
        assert!(!out.committed);
    }
    #[test]
    fn pipeline_order_and_first_camera() {
        let stage = StageInfo { opened: true, meters_per_unit: 0.01,
            camera_paths: vec!["/camA".into(), "/camB".into()] };
        let out = HdCyclesFileReader::read("scene.usd", true, &stage);
        assert!(out.committed && out.keep_nodes);
        assert_eq!(out.camera_applied.as_deref(), Some("/camA"));
        let sync = out.steps.iter().position(|s| *s == "sync_all_tasks").unwrap();
        let commit = out.steps.iter().position(|s| *s == "commit_resources").unwrap();
        assert!(sync < commit);
        let no_cam = HdCyclesFileReader::read("scene.usd", false, &stage);
        assert!(no_cam.camera_applied.is_none());
    }
}

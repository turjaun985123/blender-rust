//! Conversion of `source/blender/render/hydra/light_tasks_delegate.hh`:
//! SimpleLightTaskParams data source and the LightTasksDelegate class
//! layout (simple-light + skydome task prims).

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/light_tasks_delegate.hh";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str =
    "written-partial: pxr Hd data sources and task prims are stand-ins";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimpleLightTaskParams {
    pub camera_path: String,
    pub viewport: [f64; 4],
    pub enable_shadows: bool,
    pub enable_scene_lights: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderTaskParams {
    pub camera: String,
    pub viewport: [f64; 4],
    pub enable_lighting: bool,
    pub alpha_threshold: f32,
}

/// Typed sampled data source: constant value, no contributing sample
/// times (params do not animate).
#[derive(Clone, Debug, Default)]
pub struct SimpleLightTaskParamsDataSource {
    pub params: SimpleLightTaskParams,
}
impl SimpleLightTaskParamsDataSource {
    pub fn get_value(&self) -> SimpleLightTaskParams { self.params.clone() }
    pub fn get_typed_value(&self) -> SimpleLightTaskParams { self.params.clone() }
    pub fn contributing_sample_times(&self) -> Option<Vec<f64>> { None }
}

#[derive(Clone, Debug)]
pub struct LightTasksDelegateState {
    pub base_id: String,
    pub simple_task_id: String,
    pub skydome_task_id: String,
    pub simple_params: SimpleLightTaskParams,
    pub skydome_params: RenderTaskParams,
    pub published: Vec<String>,
    pub dirtied: Vec<String>,
}
impl LightTasksDelegateState {
    pub fn new(base_id: &str) -> Self {
        LightTasksDelegateState {
            base_id: base_id.into(),
            simple_task_id: format!("{base_id}/simpleTask"),
            skydome_task_id: format!("{base_id}/skydomeTask"),
            simple_params: SimpleLightTaskParams::default(),
            skydome_params: RenderTaskParams::default(),
            published: Vec::new(), dirtied: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn task_ids_and_datasource() {
        let s = LightTasksDelegateState::new("/lightTasks");
        assert_eq!(s.simple_task_id, "/lightTasks/simpleTask");
        assert_eq!(s.skydome_task_id, "/lightTasks/skydomeTask");
        let ds = SimpleLightTaskParamsDataSource::default();
        assert_eq!(ds.get_typed_value(), SimpleLightTaskParams::default());
        assert!(ds.contributing_sample_times().is_none());
    }
}

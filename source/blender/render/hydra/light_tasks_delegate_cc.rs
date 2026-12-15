//! Conversion of `source/blender/render/hydra/light_tasks_delegate.cc`:
//! publishing HdxSimpleLightTask and HdxSkydomeTask prims into the task
//! scene index, and keeping their camera/viewport params in sync with
//! dirty notifications only on change. pxr scene index is a stand-in
//! recording prims; publish/sync logic follows upstream.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/light_tasks_delegate.cc";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str =
    "written-partial: pxr retained scene index and Hdx tasks are stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct TaskPrim {
    pub id: String,
    pub prim_type: &'static str,
    pub factory: &'static str,
    pub collection: Option<(&'static str, &'static str)>, // (name, repr)
    pub render_tags: Vec<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SimpleLightParams { pub camera_path: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkydomeParams {
    pub camera: String,
    pub viewport: [f64; 4],
}

#[derive(Clone, Debug)]
pub struct LightTasksDelegate {
    pub simple_task_id: String,
    pub skydome_task_id: String,
    pub simple_params: SimpleLightParams,
    pub skydome_params: SkydomeParams,
    /// Prims added to the retained task scene index.
    pub prims: Vec<TaskPrim>,
    /// (prim id, locator) dirty notifications, in order.
    pub dirty_log: Vec<(String, &'static str)>,
    pub log: Vec<String>,
}
impl LightTasksDelegate {
    pub fn new(base_id: &str) -> Self {
        let mut d = LightTasksDelegate {
            simple_task_id: format!("{base_id}/simpleTask"),
            skydome_task_id: format!("{base_id}/skydomeTask"),
            simple_params: SimpleLightParams::default(),
            skydome_params: SkydomeParams::default(),
            prims: Vec::new(), dirty_log: Vec::new(), log: Vec::new(),
        };
        d.publish_simple_task();
        d.publish_skydome_task();
        d.log.push(d.simple_task_id.clone());
        d.log.push(d.skydome_task_id.clone());
        d
    }
    fn publish_simple_task(&mut self) {
        self.prims.push(TaskPrim {
            id: self.simple_task_id.clone(), prim_type: "task",
            factory: "HdxSimpleLightTask", collection: None,
            render_tags: Vec::new(),
        });
    }
    fn publish_skydome_task(&mut self) {
        self.prims.push(TaskPrim {
            id: self.skydome_task_id.clone(), prim_type: "task",
            factory: "HdxSkydomeTask",
            collection: Some(("geometry", "smoothHull")),
            render_tags: vec!["geometry"],
        });
    }
    /// Task lookup by id (render index GetTask upstream).
    pub fn simple_task(&self) -> Option<&TaskPrim> {
        self.prims.iter().find(|p| p.id == self.simple_task_id)
    }
    /// Skydome runs first so AOVs are cleared; it spawns no render pass.
    pub fn skydome_task(&self) -> Option<&TaskPrim> {
        self.prims.iter().find(|p| p.id == self.skydome_task_id)
    }
    pub fn set_camera(&mut self, camera_id: &str) {
        if self.simple_params.camera_path == camera_id
            && self.skydome_params.camera == camera_id {
            return;
        }
        self.simple_params.camera_path = camera_id.into();
        self.skydome_params.camera = camera_id.into();
        self.dirty_log.push((self.simple_task_id.clone(), "parameters"));
        self.dirty_log.push((self.skydome_task_id.clone(), "parameters"));
    }
    /// Only the skydome task has a viewport.
    pub fn set_viewport(&mut self, viewport: [f64; 4]) {
        if self.skydome_params.viewport == viewport { return; }
        self.skydome_params.viewport = viewport;
        self.dirty_log.push((self.skydome_task_id.clone(), "parameters"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publishes_both_tasks() {
        let d = LightTasksDelegate::new("/lightTasks");
        assert_eq!(d.prims.len(), 2);
        assert_eq!(d.simple_task().unwrap().factory, "HdxSimpleLightTask");
        let sky = d.skydome_task().unwrap();
        assert_eq!(sky.collection, Some(("geometry", "smoothHull")));
        assert_eq!(sky.render_tags, ["geometry"]);
    }
    #[test]
    fn camera_and_viewport_dirty_only_on_change() {
        let mut d = LightTasksDelegate::new("/lightTasks");
        d.set_camera("/freeCamera");
        assert_eq!(d.dirty_log.len(), 2);
        d.set_camera("/freeCamera");
        assert_eq!(d.dirty_log.len(), 2);
        d.set_viewport([0.0, 0.0, 800.0, 600.0]);
        assert_eq!(d.dirty_log.len(), 3);
        assert_eq!(d.dirty_log[2].0, "/lightTasks/skydomeTask");
        d.set_viewport([0.0, 0.0, 800.0, 600.0]);
        assert_eq!(d.dirty_log.len(), 3);
    }
}

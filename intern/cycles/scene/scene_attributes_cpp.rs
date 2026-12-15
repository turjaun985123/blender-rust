//! Rust mirror of upstream `intern/cycles/scene/scene_attributes.cpp`.
//! Device update copies time/frame to kernel scene-time only when
//! modified; device_free is a no-op; tag reacts only to UPDATE_ALL.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/scene_attributes.cpp";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "scene_attributes";
pub const SOCKETS: &[(&str, &str, f32)] = &[("time", "Time", 0.0), ("frame", "Frame", 1.0)];
pub const UPDATE_ALL: u32 = !0u32;
pub const UPDATE_NONE: u32 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelSceneTime { pub time: f32, pub frame: f32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneAttributes { pub time: f32, pub frame: f32, modified: bool }
impl Default for SceneAttributes {
    fn default() -> Self { Self { time: 0.0, frame: 1.0, modified: false } }
}
impl SceneAttributes {
    pub fn new() -> Self { Self::default() }
    pub fn set_time(&mut self, v: f32) {
        if self.time != v { self.time = v; self.modified = true; }
    }
    pub fn set_frame(&mut self, v: f32) {
        if self.frame != v { self.frame = v; self.modified = true; }
    }
    pub fn is_modified(&self) -> bool { self.modified }
    pub fn clear_modified(&mut self) { self.modified = false; }
    pub fn device_update(&mut self, scene_time: &mut KernelSceneTime) -> bool {
        if !self.is_modified() { return false; }
        scene_time.time = self.time;
        scene_time.frame = self.frame;
        self.clear_modified();
        true
    }
    pub fn device_free(&self, _force_free: bool) {}
    pub fn tag_update(&mut self, flag: u32) {
        if flag == UPDATE_ALL { self.modified = true; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_only_when_modified() {
        let mut a = SceneAttributes::new();
        let mut k = KernelSceneTime { time: 9.0, frame: 9.0 };
        assert!(!a.device_update(&mut k));
        a.set_time(0.5);
        a.set_frame(12.0);
        assert!(a.device_update(&mut k));
        assert_eq!(k, KernelSceneTime { time: 0.5, frame: 12.0 });
        assert!(!a.is_modified());
    }
    #[test]
    fn tag_only_all() {
        let mut a = SceneAttributes::new();
        a.tag_update(UPDATE_NONE);
        a.tag_update(1);
        assert!(!a.is_modified());
        a.tag_update(UPDATE_ALL);
        assert!(a.is_modified());
    }
}

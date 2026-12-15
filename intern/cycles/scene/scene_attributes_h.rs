//! Rust mirror of upstream `intern/cycles/scene/scene_attributes.h`.
//! Scene time/frame node: two float sockets, update flag constants.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/scene_attributes.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "scene_attributes";
pub const SOCKETS: &[(&str, &str, f32)] = &[("time", "Time", 0.0), ("frame", "Frame", 1.0)];
pub const UPDATE_ALL: u32 = !0u32;
pub const UPDATE_NONE: u32 = 0;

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
    pub fn tag_modified(&mut self) { self.modified = true; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_sockets() {
        let a = SceneAttributes::new();
        assert_eq!(a.time, SOCKETS[0].2);
        assert_eq!(a.frame, SOCKETS[1].2);
        assert_eq!(UPDATE_ALL, u32::MAX);
    }
    #[test]
    fn same_value_not_modified() {
        let mut a = SceneAttributes::new();
        a.set_time(0.0);
        assert!(!a.is_modified());
        a.set_frame(2.0);
        assert!(a.is_modified());
    }
}

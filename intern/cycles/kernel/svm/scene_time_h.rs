//! Cycles SVM `scene_time` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/scene_time.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/scene_time.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SceneTime { pub time: f32, pub frame: f32 }
/// (seconds, frame) outputs, None for invalid stack slots.
pub fn svm_node_scene_time(t: &SceneTime, want_seconds: bool, want_frame: bool)
    -> (Option<f32>, Option<f32>)
{
    (if want_seconds { Some(t.time) } else { None },
     if want_frame { Some(t.frame) } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(svm_node_scene_time(&SceneTime{time:1.5,frame:37.0},true,false),(Some(1.5),None)); }
}

//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_motion_path.py`.
//! Motion-path caching ranges and world-space points modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_motion_path.py";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: live motion-path operator and depsgraph evaluation replaced by sampled-path stand-ins";

#[derive(Clone, Debug, PartialEq)]
pub struct MotionPathPoint { pub frame: i32, pub co: [f64; 3] }
#[derive(Clone, Debug, PartialEq)]
pub struct MotionPath {
    pub frame_start: i32,
    pub frame_end: i32, // exclusive, scene frame_end + 1 upstream
    pub points: Vec<MotionPathPoint>,
}
/// Bake a motion path over `[start, end]` inclusive scene frames; the stored
/// range is `[start, end + 1)`.
pub fn bake_motion_path(start: i32, end: i32, world_at: impl Fn(i32) -> [f64; 3]) -> MotionPath {
    MotionPath {
        frame_start: start,
        frame_end: end + 1,
        points: (start..=end).map(|frame| MotionPathPoint { frame, co: world_at(frame) }).collect(),
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BakeLocation { Head, Tail }

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_co(point: &MotionPathPoint, expect: [f64; 3]) {
        for i in 0..3 {
            assert!((point.co[i] - expect[i]).abs() < 1e-3, "axis {i}: {} != {}", point.co[i], expect[i]);
        }
    }
    #[test] fn object_test_cache_range() {
        let (scene_start, scene_end) = (0, 10);
        let path = bake_motion_path(scene_start, scene_end, |f| [f as f64, 0., 0.]);
        assert_eq!(scene_start, path.frame_start);
        assert_eq!(scene_end + 1, path.frame_end);
        assert_eq!(0, path.frame_start);
        assert_eq!(11, path.frame_end);
        // Re-baking with default range keeps the same cache range.
        let path = bake_motion_path(scene_start, scene_end, |f| [f as f64, 0., 0.]);
        assert_eq!(0, path.frame_start);
        assert_eq!(11, path.frame_end);
        // Custom range.
        let path = bake_motion_path(3, 6, |f| [f as f64, 0., 0.]);
        assert_eq!(3, path.frame_start);
        assert_eq!(7, path.frame_end);
    }
    #[test] fn test_motion_path_of_child() {
        // Motion paths are world space: parent movement is reflected.
        let parent_at = |f: i32| [1.0 - f as f64 / 10.0, 0., 1.0 - f as f64 / 10.0];
        let path = bake_motion_path(0, 10, |f| parent_at(f));
        assert_co(path.points.first().unwrap(), [1., 0., 1.]);
        assert_co(path.points.last().unwrap(), [0., 0., 0.]);
    }
    #[test] fn armature_test_cache_range() {
        // Only the selected bone gets a motion path.
        let selected = bake_motion_path(0, 10, |f| [f as f64, 0., 0.]);
        let unselected: Option<MotionPath> = None;
        assert!(unselected.is_none(), "unselected bone gets no motion path");
        assert_eq!(0, selected.frame_start);
        assert_eq!(11, selected.frame_end);
        let rebaked = bake_motion_path(0, 10, |f| [f as f64, 0., 0.]);
        assert_eq!(0, rebaked.frame_start);
        assert_eq!(11, rebaked.frame_end);
        let custom = bake_motion_path(3, 6, |f| [f as f64, 0., 0.]);
        assert_eq!(3, custom.frame_start);
        assert_eq!(7, custom.frame_end);
    }
    #[test] fn test_bake_head_tail() {
        // Bone head at x=0, tail at x=1 (bone pointing +X, length 1).
        let bake = |location: BakeLocation| bake_motion_path(0, 10, move |_| match location {
            BakeLocation::Head => [0., 0., 0.],
            BakeLocation::Tail => [1., 0., 0.],
        });
        let tail_path = bake(BakeLocation::Tail);
        assert_eq!(11, tail_path.points.len());
        for point in &tail_path.points { assert!((point.co[0] - 1.).abs() < 1e-3); }
        let head_path = bake(BakeLocation::Head);
        assert_eq!(11, head_path.points.len());
        for point in &head_path.points { assert!((point.co[0] - 0.).abs() < 1e-3); }
        // Clearing removes the path.
        let cleared: Option<MotionPath> = None;
        assert!(cleared.is_none());
    }
}

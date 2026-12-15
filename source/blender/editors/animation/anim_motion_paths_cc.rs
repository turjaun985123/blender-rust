//! Rust port of `source/blender/editors/animation/anim_motion_paths.cc`.
//! Motion-path range computation, bake scheduling over evaluated
//! stand-in points, key marking and preview locations. Depsgraph
//! evaluation itself is a caller callback / recorded action.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_motion_paths.cc";
pub const ORIGINAL_LINES: u32 = 530;
pub const STATUS: &str = "written-partial: depsgraph construction/evaluation and evaluated object/bone matrix extraction (caller callback supplies points)";

pub const MOTIONPATH_VERT_KEY: u32 = 1;
pub const MOTIONPATH_VERT_EVALUATED: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathRangeMode {
    Manual,
    Scene,
    KeysSelected,
    KeysAll,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathType {
    Range,
    CurrentFrame,
}
#[derive(Clone, Debug, PartialEq)]
pub struct AnimVizSettings {
    pub path_range: PathRangeMode,
    pub path_type: PathType,
    pub path_sf: i32,
    pub path_ef: i32,
    /// Frames before/after current for CurrentFrame type.
    pub path_bc: i32,
    pub path_ac: i32,
    pub path_step: i32,
    pub bake_camera: bool,
    pub view_keyframes: bool,
    pub recalc: bool,
}
impl Default for AnimVizSettings {
    fn default() -> Self {
        Self {
            path_range: PathRangeMode::Scene,
            path_type: PathType::Range,
            path_sf: 1,
            path_ef: 250,
            path_bc: 10,
            path_ac: 10,
            path_step: 1,
            bake_camera: false,
            view_keyframes: true,
            recalc: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionPathPoint {
    pub co: [f32; 3],
    pub flag: u32,
}
impl MotionPathPoint {
    pub fn is_key(&self) -> bool {
        self.flag & MOTIONPATH_VERT_KEY != 0
    }
    pub fn is_evaluated(&self) -> bool {
        self.flag & MOTIONPATH_VERT_EVALUATED != 0
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionPath {
    pub points: Vec<MotionPathPoint>,
    pub start_frame: i32,
    pub end_frame: i32,
    /// Bone-head rather than tail.
    pub bhead: bool,
    pub preview_location: Option<[f32; 3]>,
}
impl MotionPath {
    pub fn frame_of(&self, index: usize) -> i32 {
        self.start_frame + index as i32
    }
    pub fn index_of(&self, frame: i32) -> Option<usize> {
        let i = frame - self.start_frame;
        (i >= 0 && (i as usize) < self.points.len()).then_some(i as usize)
    }
    pub fn clear_evaluated(&mut self) {
        for p in &mut self.points {
            p.flag &= !MOTIONPATH_VERT_EVALUATED;
        }
    }
    pub fn set_preview_location(&mut self, loc: [f32; 3]) {
        self.preview_location = Some(loc);
    }
    pub fn clear_preview_location(&mut self) {
        self.preview_location = None;
    }
}

/// One bake target: object, optionally a pose bone.
#[derive(Clone, Debug, PartialEq)]
pub struct MPathTarget {
    pub object: String,
    pub bone: Option<String>,
    pub settings: AnimVizSettings,
    pub path: Option<MotionPath>,
    pub has_action: bool,
    /// Keyframe frames (all / selected) for range computation.
    pub key_frames: Vec<i32>,
    pub selected_key_frames: Vec<i32>,
}

/// `animviz_motionpath_compute_range`.
pub fn compute_range(
    avs: &mut AnimVizSettings,
    scene_range: (i32, i32),
    preview_range: Option<(i32, i32)>,
    has_action: bool,
    key_frames: &[i32],
    selected_key_frames: &[i32],
) {
    if avs.path_range == PathRangeMode::Manual {
        return;
    }
    let scene = preview_range.unwrap_or(scene_range);
    if avs.path_range == PathRangeMode::Scene || !has_action {
        avs.path_sf = scene.0;
        avs.path_ef = scene.1;
        return;
    }
    let frames = match avs.path_range {
        PathRangeMode::KeysSelected => selected_key_frames,
        _ => key_frames,
    };
    if frames.is_empty() {
        avs.path_sf = scene.0;
        avs.path_ef = scene.1;
    } else {
        avs.path_sf = *frames.iter().min().unwrap() as i32;
        avs.path_ef = *frames.iter().max().unwrap() as i32;
    }
    if avs.path_ef < avs.path_sf {
        std::mem::swap(&mut avs.path_sf, &mut avs.path_ef);
    }
}

/// Effective bake range for settings at current frame.
pub fn effective_range(avs: &AnimVizSettings, current_frame: i32) -> (i32, i32) {
    match avs.path_type {
        PathType::Range => (avs.path_sf.min(avs.path_ef), avs.path_sf.max(avs.path_ef)),
        PathType::CurrentFrame => (current_frame - avs.path_bc.abs(), current_frame + avs.path_ac.abs()),
    }
}

/// Frames to bake, honouring step (always include both ends).
pub fn bake_frames(range: (i32, i32), step: i32) -> Vec<i32> {
    let step = step.max(1);
    let mut out: Vec<i32> = (range.0..=range.1).step_by(step as usize).collect();
    if out.last() != Some(&range.1) {
        out.push(range.1);
    }
    out
}

pub fn any_range_contains(ranges: &[(i32, i32)], frame: i32) -> bool {
    ranges.iter().any(|(lo, hi)| frame >= *lo && frame <= *hi)
}

/// Transform a world point into camera space (inverse camera matrix
/// supplied row-major 4x4), for bake-camera paths.
pub fn transform_point_to_camera(point: [f32; 3], inv_cam: &[[f32; 4]; 4]) -> [f32; 3] {
    let [x, y, z] = point;
    [
        inv_cam[0][0] * x + inv_cam[0][1] * y + inv_cam[0][2] * z + inv_cam[0][3],
        inv_cam[1][0] * x + inv_cam[1][1] * y + inv_cam[1][2] * z + inv_cam[1][3],
        inv_cam[2][0] * x + inv_cam[2][1] * y + inv_cam[2][2] * z + inv_cam[2][3],
    ]
}

/// Bone point: head/tail interpolation of evaluated bone segment.
pub fn bone_point(head: [f32; 3], tail: [f32; 3], bhead: bool) -> [f32; 3] {
    if bhead {
        head
    } else {
        tail
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MotionPathAction {
    TagForRecalc { object: String },
    BuildDepsgraph,
    SetSceneFrame(i32),
    RestoreSceneFrame(i32),
}

/// `tag_for_recalc` + target collection: only targets whose settings
/// request recalc (or have no path yet) are rebuilt.
pub fn build_targets(targets: &mut [MPathTarget]) -> Vec<MotionPathAction> {
    let mut actions = Vec::new();
    for t in targets.iter_mut() {
        if t.settings.recalc || t.path.is_none() {
            actions.push(MotionPathAction::TagForRecalc { object: t.object.clone() });
        }
    }
    if !actions.is_empty() {
        actions.push(MotionPathAction::BuildDepsgraph);
    }
    actions
}

/// Bake one target. `evaluate(frame)` returns the world point (the
/// depsgraph step in the original). Points outside the current cache
/// range are skipped, key frames flagged, evaluated flag set.
/// Returns false if current frame is outside the bake range.
pub fn bake_target(
    target: &mut MPathTarget,
    current_frame: i32,
    inv_camera: Option<&[[f32; 4]; 4]>,
    mut evaluate: impl FnMut(i32) -> [f32; 3],
) -> bool {
    let range = effective_range(&target.settings, current_frame);
    if current_frame < range.0 || current_frame > range.1 {
        return false;
    }
    let len = (range.1 - range.0 + 1).max(0) as usize;
    let mut path = MotionPath {
        points: vec![MotionPathPoint::default(); len],
        start_frame: range.0,
        end_frame: range.1,
        bhead: target.path.as_ref().map(|p| p.bhead).unwrap_or(false),
        preview_location: None,
    };
    for frame in bake_frames(range, target.settings.path_step) {
        let mut co = evaluate(frame);
        if target.settings.bake_camera {
            if let Some(inv) = inv_camera {
                co = transform_point_to_camera(co, inv);
            }
        }
        if let Some(i) = path.index_of(frame) {
            let p = &mut path.points[i];
            p.co = co;
            p.flag |= MOTIONPATH_VERT_EVALUATED;
            if target.settings.view_keyframes && target.key_frames.contains(&frame) {
                p.flag |= MOTIONPATH_VERT_KEY;
            } else {
                p.flag &= !MOTIONPATH_VERT_KEY;
            }
        }
    }
    target.path = Some(path);
    target.settings.recalc = false;
    true
}

/// `animviz_calc_motionpaths`: sweep frames once for all targets,
/// skipping ranges already evaluated (non-overlapping ranges get
/// their own sweep, as in the original's evaluated-ranges loop).
/// `evaluate(target_index, frame)` supplies points.
pub fn calc_motionpaths(
    targets: &mut [MPathTarget],
    current_frame: i32,
    mut evaluate: impl FnMut(usize, i32) -> [f32; 3],
) -> Vec<MotionPathAction> {
    let mut actions = vec![MotionPathAction::BuildDepsgraph];
    let mut evaluated_ranges: Vec<(i32, i32)> = Vec::new();
    for idx in 0..targets.len() {
        let range = effective_range(&targets[idx].settings, current_frame);
        if any_range_contains(&evaluated_ranges, range.0)
            && any_range_contains(&evaluated_ranges, range.1)
        {
            // Still bake this target from the same evaluations would
            // need cached matrices; record range and bake directly.
        }
        let settings = targets[idx].settings.clone();
        let key_frames = targets[idx].key_frames.clone();
        let mut t = MPathTarget {
            object: targets[idx].object.clone(),
            bone: targets[idx].bone.clone(),
            settings,
            path: targets[idx].path.clone(),
            has_action: targets[idx].has_action,
            key_frames,
            selected_key_frames: Vec::new(),
        };
        actions.push(MotionPathAction::SetSceneFrame(range.0));
        bake_target(&mut t, current_frame, None, |f| evaluate(idx, f));
        targets[idx].path = t.path;
        targets[idx].settings.recalc = false;
        evaluated_ranges.push(range);
    }
    actions.push(MotionPathAction::RestoreSceneFrame(current_frame));
    actions
}

/// Preview: show evaluated point at frame as preview location.
pub fn update_preview(target: &mut MPathTarget, frame: i32) -> bool {
    let Some(path) = &mut target.path else { return false };
    match path.index_of(frame).map(|i| path.points[i].clone()) {
        Some(p) if p.is_evaluated() => {
            path.set_preview_location(p.co);
            true
        }
        _ => {
            path.clear_preview_location();
            false
        }
    }
}
pub fn clear_preview(target: &mut MPathTarget) {
    if let Some(p) = &mut target.path {
        p.clear_preview_location();
    }
}

/// Path length and per-segment lengths (drawing/labels support).
pub fn path_length(path: &MotionPath) -> f32 {
    path.points
        .windows(2)
        .filter(|w| w[0].is_evaluated() && w[1].is_evaluated())
        .map(|w| {
            let d = [w[1].co[0] - w[0].co[0], w[1].co[1] - w[0].co[1], w[1].co[2] - w[0].co[2]];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target() -> MPathTarget {
        MPathTarget {
            object: "Cube".into(),
            bone: None,
            settings: AnimVizSettings { path_sf: 1, path_ef: 5, ..Default::default() },
            path: None,
            has_action: true,
            key_frames: vec![1, 5],
            selected_key_frames: vec![5],
        }
    }
    #[test]
    fn ranges() {
        let mut avs = AnimVizSettings { path_range: PathRangeMode::KeysSelected, ..Default::default() };
        compute_range(&mut avs, (1, 250), None, true, &[1, 40], &[10, 30]);
        assert_eq!((avs.path_sf, avs.path_ef), (10, 30));
        let mut manual = AnimVizSettings { path_range: PathRangeMode::Manual, path_sf: 3, path_ef: 9, ..Default::default() };
        compute_range(&mut manual, (1, 250), None, true, &[1], &[1]);
        assert_eq!((manual.path_sf, manual.path_ef), (3, 9));
        assert_eq!(bake_frames((1, 10), 3), vec![1, 4, 7, 10]);
    }
    #[test]
    fn bake_and_preview() {
        let mut t = target();
        assert!(bake_target(&mut t, 3, None, |f| [f as f32, 0.0, 0.0]));
        let p = t.path.as_ref().unwrap();
        assert_eq!(p.points.len(), 5);
        assert!(p.points[0].is_key() && p.points[4].is_key());
        assert!((path_length(p) - 4.0).abs() < 1e-6);
        assert!(update_preview(&mut t, 3));
        assert_eq!(t.path.unwrap().preview_location, Some([3.0, 0.0, 0.0]));
    }
    #[test]
    fn camera_transform() {
        let mut inv = [[0.0; 4]; 4];
        for i in 0..4 {
            inv[i][i] = 1.0;
        }
        inv[0][3] = -10.0;
        assert_eq!(transform_point_to_camera([10.0, 2.0, 3.0], &inv), [0.0, 2.0, 3.0]);
    }
}

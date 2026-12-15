//! Rust port of `source/blender/editors/animation/keyframes_edit.cc`.
//! Keyframe validation/selection/snap/mirror/handle/interpolation/
//! key-type/easing edit callbacks over BezTriple stand-ins, and the
//! channel loops that apply them. AnimData/action traversal in DNA
//! is modelled as nested stand-in channel lists.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/keyframes_edit.cc";
pub const ORIGINAL_LINES: u32 = 1729;
pub const STATUS: &str = "written-partial: DNA AnimData/layered-action traversal, dopesheet summary collection and FCurve handle recalculation in animrig (stand-in channels; recalc recorded)";

pub const KEYFRAME_OK_NONE: u16 = 0;
pub const KEYFRAME_OK_H1: u16 = 1;
pub const KEYFRAME_OK_KEY: u16 = 2;
pub const KEYFRAME_OK_H2: u16 = 4;
pub const KEYFRAME_OK_ALL: u16 = KEYFRAME_OK_H1 | KEYFRAME_OK_KEY | KEYFRAME_OK_H2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    Free,
    Auto,
    Vector,
    Aligned,
    AutoClamped,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Constant,
    Linear,
    Bezier,
    Back,
    Bounce,
    Circle,
    Cubic,
    Elastic,
    Expo,
    Quad,
    Quart,
    Quint,
    Sine,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType {
    Keyframe,
    Breakdown,
    Extreme,
    Jitter,
    MovingHold,
    Generated,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    Auto,
    EaseIn,
    EaseOut,
    EaseInOut,
}

/// BezTriple stand-in: [left handle, key, right handle] (x=frame, y=value).
#[derive(Clone, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3],
    pub selected: [bool; 3],
    pub handle_types: [HandleType; 2],
    pub interpolation: Interpolation,
    pub key_type: KeyType,
    pub easing: Easing,
    pub back: f32,
    pub amplitude: f32,
    pub period: f32,
}
impl BezTriple {
    pub fn new(frame: f32, value: f32) -> Self {
        Self {
            vec: [[frame - 1.0, value], [frame, value], [frame + 1.0, value]],
            selected: [false; 3],
            handle_types: [HandleType::AutoClamped; 2],
            interpolation: Interpolation::Bezier,
            key_type: KeyType::Keyframe,
            easing: Easing::Auto,
            back: 1.70158,
            amplitude: 0.8,
            period: 4.1,
        }
    }
    pub fn frame(&self) -> f32 {
        self.vec[1][0]
    }
    pub fn value(&self) -> f32 {
        self.vec[1][1]
    }
    pub fn any_selected(&self) -> bool {
        self.selected.iter().any(|s| *s)
    }
}

/// KeyframeEditData stand-in.
#[derive(Clone, Debug, Default)]
pub struct KeyframeEditData {
    pub curflags: u16,
    pub frame: f32,
    pub frame_range: (f32, f32),
    pub value: f32,
    pub value_range: (f32, f32),
    /// Region rect in frame/value space (x0,y0,x1,y1).
    pub region: [f32; 4],
    pub lasso: Vec<[f32; 2]>,
    pub circle_center: [f32; 2],
    pub circle_radius: f32,
    pub fps: f32,
    pub marker_frame: Option<f32>,
    /// Running average accumulators.
    pub average: [f32; 2],
    pub average_count: usize,
    pub cfra_elems: Vec<(f32, bool)>,
    pub selmap: Vec<bool>,
    pub recalc_needed: bool,
}

/// Handles count as visible/editable only for Bezier interpolation
/// with non-auto handles, unless forced.
pub fn handles_visible(bezt: &BezTriple, show_handles: bool) -> bool {
    show_handles
        && bezt.interpolation == Interpolation::Bezier
        && bezt.handle_types.iter().any(|h| *h != HandleType::Auto)
}

fn ok_checks<F: Fn(&KeyframeEditData, [f32; 2]) -> bool>(
    ked: &KeyframeEditData,
    bezt: &BezTriple,
    show_handles: bool,
    check: F,
) -> u16 {
    let mut flags = KEYFRAME_OK_NONE;
    if check(ked, bezt.vec[1]) {
        flags |= KEYFRAME_OK_KEY;
    }
    if handles_visible(bezt, show_handles) {
        if check(ked, bezt.vec[0]) {
            flags |= KEYFRAME_OK_H1;
        }
        if check(ked, bezt.vec[2]) {
            flags |= KEYFRAME_OK_H2;
        }
    }
    flags
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateMode {
    Frame,
    FrameRange,
    Selected,
    SelectedKey,
    Value,
    ValueRange,
    Region,
    RegionLasso,
    ChannelLasso,
    RegionCircle,
    ChannelCircle,
}
pub fn point_in_lasso(point: [f32; 2], lasso: &[[f32; 2]]) -> bool {
    if lasso.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = lasso.len() - 1;
    for i in 0..lasso.len() {
        let (xi, yi) = (lasso[i][0], lasso[i][1]);
        let (xj, yj) = (lasso[j][0], lasso[j][1]);
        if (yi > point[1]) != (yj > point[1])
            && point[0] < (xj - xi) * (point[1] - yi) / (yj - yi) + xi
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}
/// `ANIM_editkeyframes_ok` dispatch.
pub fn editkeyframes_ok(
    mode: ValidateMode,
    ked: &KeyframeEditData,
    bezt: &BezTriple,
    show_handles: bool,
) -> u16 {
    match mode {
        ValidateMode::Frame => {
            ok_checks(ked, bezt, show_handles, |k, p| p[0].round() == k.frame.round())
        }
        ValidateMode::FrameRange => ok_checks(ked, bezt, show_handles, |k, p| {
            p[0] >= k.frame_range.0 && p[0] <= k.frame_range.1
        }),
        ValidateMode::Selected => {
            let mut f = KEYFRAME_OK_NONE;
            if bezt.selected[1] {
                f |= KEYFRAME_OK_KEY;
            }
            if bezt.selected[0] {
                f |= KEYFRAME_OK_H1;
            }
            if bezt.selected[2] {
                f |= KEYFRAME_OK_H2;
            }
            f
        }
        ValidateMode::SelectedKey => {
            if bezt.selected[1] { KEYFRAME_OK_KEY } else { KEYFRAME_OK_NONE }
        }
        ValidateMode::Value => ok_checks(ked, bezt, show_handles, |k, p| p[1] == k.value),
        ValidateMode::ValueRange => ok_checks(ked, bezt, show_handles, |k, p| {
            p[1] >= k.value_range.0 && p[1] <= k.value_range.1
        }),
        ValidateMode::Region => ok_checks(ked, bezt, show_handles, |k, p| {
            p[0] >= k.region[0] && p[0] <= k.region[2] && p[1] >= k.region[1] && p[1] <= k.region[3]
        }),
        ValidateMode::RegionLasso => {
            ok_checks(ked, bezt, show_handles, |k, p| point_in_lasso(p, &k.lasso))
        }
        // Channel variants test frame only (y is the channel row).
        ValidateMode::ChannelLasso => {
            let xs: Vec<f32> = ked.lasso.iter().map(|p| p[0]).collect();
            let (lo, hi) = (
                xs.iter().copied().fold(f32::INFINITY, f32::min),
                xs.iter().copied().fold(f32::NEG_INFINITY, f32::max),
            );
            if bezt.frame() >= lo && bezt.frame() <= hi {
                KEYFRAME_OK_KEY
            } else {
                KEYFRAME_OK_NONE
            }
        }
        ValidateMode::RegionCircle => ok_checks(ked, bezt, show_handles, |k, p| {
            let d = [p[0] - k.circle_center[0], p[1] - k.circle_center[1]];
            d[0] * d[0] + d[1] * d[1] <= k.circle_radius * k.circle_radius
        }),
        ValidateMode::ChannelCircle => {
            if (bezt.frame() - ked.circle_center[0]).abs() <= ked.circle_radius {
                KEYFRAME_OK_KEY
            } else {
                KEYFRAME_OK_NONE
            }
        }
    }
}

/// Channel loops: apply `edit` to every key passing validation.
/// Returns number of keys edited. Models fcurve/group/action/
/// object/scene/summary loops as nested lists.
pub fn fcurve_keyframes_loop<F: FnMut(&mut KeyframeEditData, &mut BezTriple)>(
    ked: &mut KeyframeEditData,
    keys: &mut [BezTriple],
    mode: ValidateMode,
    show_handles: bool,
    mut edit: F,
) -> usize {
    let mut n = 0;
    for bezt in keys.iter_mut() {
        ked.curflags = editkeyframes_ok(mode, ked, bezt, show_handles);
        if ked.curflags != KEYFRAME_OK_NONE {
            edit(ked, bezt);
            n += 1;
        }
    }
    n
}
pub fn channels_keyframes_loop<F: FnMut(&mut KeyframeEditData, &mut BezTriple)>(
    ked: &mut KeyframeEditData,
    channels: &mut [Vec<BezTriple>],
    mode: ValidateMode,
    show_handles: bool,
    mut edit: F,
) -> usize {
    channels
        .iter_mut()
        .map(|keys| fcurve_keyframes_loop(ked, keys, mode, show_handles, &mut edit))
        .sum()
}
/// Summary loop deduplicates frames across channels for cfra list.
pub fn summary_cfra_list(channels: &[Vec<BezTriple>], only_selected: bool) -> Vec<(f32, bool)> {
    let mut out: Vec<(f32, bool)> = Vec::new();
    for keys in channels {
        for bezt in keys {
            if only_selected && !bezt.selected[1] {
                continue;
            }
            match out.iter_mut().find(|(f, _)| *f == bezt.frame()) {
                Some(e) => e.1 |= bezt.selected[1],
                None => out.push((bezt.frame(), bezt.selected[1])),
            }
        }
    }
    out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// `bezt_calc_average` / `bezt_to_cfraelem` callbacks.
pub fn calc_average(ked: &mut KeyframeEditData, bezt: &mut BezTriple) {
    ked.average[0] += bezt.frame();
    ked.average[1] += bezt.value();
    ked.average_count += 1;
}
pub fn average_result(ked: &KeyframeEditData) -> Option<[f32; 2]> {
    (ked.average_count > 0).then(|| {
        [
            ked.average[0] / ked.average_count as f32,
            ked.average[1] / ked.average_count as f32,
        ]
    })
}
/// Remap key times through old->new frame mapping (retiming).
pub fn remap_times(keys: &mut [BezTriple], map: impl Fn(f32) -> f32) {
    for bezt in keys.iter_mut() {
        for point in bezt.vec.iter_mut() {
            point[0] = map(point[0]);
        }
    }
    keys.sort_by(|a, b| a.frame().partial_cmp(&b.frame()).unwrap_or(std::cmp::Ordering::Equal));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMode {
    NearestFrame,
    NearestSecond,
    CurrentFrame,
    NearestMarker,
    Horizontal,
    Time,
    Value,
}
fn shift_key(bezt: &mut BezTriple, dx: f32, dy: f32) {
    for p in bezt.vec.iter_mut() {
        p[0] += dx;
        p[1] += dy;
    }
}
/// `ANIM_editkeyframes_snap` dispatch; handles follow the key.
pub fn snap_bezier(mode: SnapMode, ked: &KeyframeEditData, bezt: &mut BezTriple) {
    match mode {
        SnapMode::NearestFrame => shift_key(bezt, bezt.frame().round() - bezt.frame(), 0.0),
        SnapMode::NearestSecond => {
            let fps = if ked.fps > 0.0 { ked.fps } else { 24.0 };
            let target = (bezt.frame() / fps).round() * fps;
            shift_key(bezt, target - bezt.frame(), 0.0);
        }
        SnapMode::CurrentFrame => shift_key(bezt, ked.frame - bezt.frame(), 0.0),
        SnapMode::NearestMarker => {
            if let Some(m) = ked.marker_frame {
                shift_key(bezt, m - bezt.frame(), 0.0);
            }
        }
        SnapMode::Horizontal => {
            // Flatten handles to the key value.
            bezt.vec[0][1] = bezt.vec[1][1];
            bezt.vec[2][1] = bezt.vec[1][1];
        }
        SnapMode::Time => shift_key(bezt, ked.frame - bezt.frame(), 0.0),
        SnapMode::Value => shift_key(bezt, 0.0, ked.value - bezt.value()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirrorMode {
    CurrentFrame,
    YAxis,
    XAxis,
    Marker,
    Time,
    Value,
}
fn mirror_x(bezt: &mut BezTriple, center: f32) {
    for p in bezt.vec.iter_mut() {
        p[0] = 2.0 * center - p[0];
    }
    bezt.vec.swap(0, 2);
    bezt.selected.swap(0, 2);
    bezt.handle_types.swap(0, 1);
}
fn mirror_y(bezt: &mut BezTriple, center: f32) {
    for p in bezt.vec.iter_mut() {
        p[1] = 2.0 * center - p[1];
    }
}
pub fn mirror_bezier(mode: MirrorMode, ked: &KeyframeEditData, bezt: &mut BezTriple) {
    match mode {
        MirrorMode::CurrentFrame | MirrorMode::Time => mirror_x(bezt, ked.frame),
        MirrorMode::YAxis => mirror_x(bezt, 0.0),
        MirrorMode::XAxis => mirror_y(bezt, 0.0),
        MirrorMode::Marker => {
            if let Some(m) = ked.marker_frame {
                mirror_x(bezt, m);
            }
        }
        MirrorMode::Value => mirror_y(bezt, ked.value),
    }
}

/// Handle-type setters; returns whether the key changed.
pub fn set_handle_type(bezt: &mut BezTriple, handle: HandleType) -> bool {
    let changed = bezt.handle_types != [handle, handle];
    bezt.handle_types = [handle, handle];
    if handle == HandleType::Vector {
        // Vector handles point at neighbours; locally flatten value.
        bezt.vec[0][1] = bezt.vec[1][1];
        bezt.vec[2][1] = bezt.vec[1][1];
    }
    changed
}
pub fn bezier_is_free(bezt: &BezTriple) -> bool {
    bezt.handle_types.contains(&HandleType::Free)
}
/// Align handles: make left/right collinear with the key, keeping
/// lengths (`set_bezier_align` + handle flatten/length helpers).
pub fn align_handles(bezt: &mut BezTriple) {
    let key = bezt.vec[1];
    let dir = [bezt.vec[2][0] - bezt.vec[0][0], bezt.vec[2][1] - bezt.vec[0][1]];
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    if len == 0.0 {
        return;
    }
    let unit = [dir[0] / len, dir[1] / len];
    for (idx, sign) in [(0usize, -1.0f32), (2usize, 1.0f32)] {
        let d = [bezt.vec[idx][0] - key[0], bezt.vec[idx][1] - key[1]];
        let hlen = (d[0] * d[0] + d[1] * d[1]).sqrt();
        bezt.vec[idx] = [key[0] + sign * unit[0] * hlen, key[1] + sign * unit[1] * hlen];
    }
    bezt.handle_types = [HandleType::Aligned, HandleType::Aligned];
}
pub fn handle_set_length(bezt: &mut BezTriple, idx: usize, length: f32) {
    if idx == 1 {
        return;
    }
    let key = bezt.vec[1];
    let d = [bezt.vec[idx][0] - key[0], bezt.vec[idx][1] - key[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len > 0.0 {
        bezt.vec[idx] = [key[0] + d[0] / len * length, key[1] + d[1] / len * length];
    }
}

pub fn set_interpolation(bezt: &mut BezTriple, interp: Interpolation) {
    bezt.interpolation = interp;
    // Easing defaults reset for dynamic easing types.
    if matches!(
        interp,
        Interpolation::Back | Interpolation::Elastic | Interpolation::Bounce
    ) && bezt.easing == Easing::Auto
    {
        bezt.easing = Easing::EaseOut;
    }
}
pub fn set_key_type(bezt: &mut BezTriple, key_type: KeyType) {
    bezt.key_type = key_type;
}
pub fn set_easing(bezt: &mut BezTriple, easing: Easing) {
    bezt.easing = easing;
}

/// Equalize handles: both handles get the average length/direction
/// magnitude so the curve is symmetric around the key.
pub fn equalize_handles(bezt: &mut BezTriple) {
    let key = bezt.vec[1];
    let lengths: Vec<f32> = [0usize, 2]
        .iter()
        .map(|i| {
            let d = [bezt.vec[*i][0] - key[0], bezt.vec[*i][1] - key[1]];
            (d[0] * d[0] + d[1] * d[1]).sqrt()
        })
        .collect();
    let avg = (lengths[0] + lengths[1]) / 2.0;
    handle_set_length(bezt, 0, avg);
    handle_set_length(bezt, 2, avg);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Add,
    Subtract,
    Invert,
}
pub fn select_bezier(mode: SelectMode, ked: &KeyframeEditData, bezt: &mut BezTriple) {
    let flags = [KEYFRAME_OK_H1, KEYFRAME_OK_KEY, KEYFRAME_OK_H2];
    for i in 0..3 {
        match mode {
            SelectMode::Add => {
                if ked.curflags & flags[i] != 0 {
                    bezt.selected[i] = true;
                }
            }
            SelectMode::Subtract => {
                if ked.curflags & flags[i] != 0 {
                    bezt.selected[i] = false;
                }
            }
            SelectMode::Invert => bezt.selected[i] = !bezt.selected[i],
        }
    }
}
/// Select more/less: neighbours of selected keys (selmap build+flush).
pub fn select_more_less(keys: &mut [BezTriple], more: bool) -> usize {
    let before: Vec<bool> = keys.iter().map(|k| k.selected[1]).collect();
    let mut next = before.clone();
    for i in 0..keys.len() {
        if more {
            if before[i] {
                if i > 0 {
                    next[i - 1] = true;
                }
                if i + 1 < keys.len() {
                    next[i + 1] = true;
                }
            }
        } else if before[i] {
            let left = i == 0 || before[i - 1];
            let right = i + 1 >= keys.len() || before[i + 1];
            if !(left && right) {
                next[i] = false;
            }
        }
    }
    let mut changed = 0;
    for (k, sel) in keys.iter_mut().zip(next) {
        if k.selected[1] != sel {
            k.selected = [sel, sel, sel];
            changed += 1;
        }
    }
    changed
}

/// Refresh after edits: sort keys, clamp handle x to neighbours,
/// record recalc (`ANIM_editkeyframes_refresh`).
pub fn editkeyframes_refresh(ked: &mut KeyframeEditData, keys: &mut [BezTriple]) {
    keys.sort_by(|a, b| a.frame().partial_cmp(&b.frame()).unwrap_or(std::cmp::Ordering::Equal));
    for i in 0..keys.len() {
        let frame = keys[i].frame();
        if keys[i].vec[0][0] > frame {
            keys[i].vec[0][0] = frame;
        }
        if keys[i].vec[2][0] < frame {
            keys[i].vec[2][0] = frame;
        }
    }
    ked.recalc_needed = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_and_loop() {
        let mut ked = KeyframeEditData { frame_range: (0.0, 10.0), ..Default::default() };
        let mut keys = vec![BezTriple::new(5.0, 1.0), BezTriple::new(20.0, 2.0)];
        keys[0].selected[1] = true;
        let n = fcurve_keyframes_loop(&mut ked, &mut keys, ValidateMode::FrameRange, true, |_, b| {
            set_interpolation(b, Interpolation::Linear);
        });
        assert_eq!(n, 1);
        assert_eq!(keys[0].interpolation, Interpolation::Linear);
        assert_eq!(editkeyframes_ok(ValidateMode::SelectedKey, &ked, &keys[0], true), KEYFRAME_OK_KEY);
        assert!(point_in_lasso([5.0, 5.0], &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]));
        assert!(!point_in_lasso([15.0, 5.0], &[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]));
    }
    #[test]
    fn snap_mirror_average() {
        let ked = KeyframeEditData { frame: 10.0, fps: 24.0, marker_frame: Some(30.0), ..Default::default() };
        let mut b = BezTriple::new(13.4, 2.0);
        snap_bezier(SnapMode::NearestFrame, &ked, &mut b);
        assert_eq!(b.frame(), 13.0);
        mirror_bezier(MirrorMode::CurrentFrame, &ked, &mut b);
        assert_eq!(b.frame(), 7.0);
        snap_bezier(SnapMode::NearestMarker, &ked, &mut b);
        assert_eq!(b.frame(), 30.0);
        let mut ked2 = KeyframeEditData::default();
        calc_average(&mut ked2, &mut BezTriple::new(0.0, 0.0));
        calc_average(&mut ked2, &mut BezTriple::new(10.0, 4.0));
        assert_eq!(average_result(&ked2), Some([5.0, 2.0]));
    }
    #[test]
    fn select_more_less_and_handles() {
        let mut keys: Vec<_> = (0..5).map(|i| BezTriple::new(i as f32 * 10.0, 0.0)).collect();
        keys[2].selected = [true; 3];
        assert_eq!(select_more_less(&mut keys, true), 2);
        assert!(keys[1].selected[1] && keys[3].selected[1]);
        assert_eq!(select_more_less(&mut keys, false), 2);
        let mut b = BezTriple::new(10.0, 0.0);
        b.vec[0] = [8.0, 1.0];
        b.vec[2] = [13.0, -1.0];
        align_handles(&mut b);
        assert_eq!(b.handle_types, [HandleType::Aligned; 2]);
        equalize_handles(&mut b);
        let l = |p: [f32; 2]| ((p[0] - 10.0).powi(2) + p[1].powi(2)).sqrt();
        assert!((l(b.vec[0]) - l(b.vec[2])).abs() < 1e-5);
    }
}

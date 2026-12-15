// Rust port of upstream Blender file
// `source/blender/blenkernel/intern/fcurve.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// F-Curve data and operations: create/copy/find, keyframe binary
// search, bounds/range/keyed frames, active keyframe, status checks,
// sampling, cycle detection, handle recalculation, sorting, bezier
// correction/subdivision, key deletion/merging/deduplication, and
// evaluation (constant/linear/bezier/easing interpolation,
// extrapolation, sampled curves, modifier stack).
// Omissions: RNA path resolution and NLA/driver plumbing are plain
// strings/flags; modifier evaluation covers generator, function
// generator, cycles, limits, stepped and noise (envelope is a
// pass-through); auto handles use the standard clamped-slope rule
// rather than the full NURB handle solver; .blend I/O is a snapshot
// struct, not the binary format.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/fcurve.cc";
pub const ORIGINAL_LINES: u32 = 2754;
pub const STATUS: &str = "written-partial";

pub const BEZT_IPO_CONST: i8 = 0;
pub const BEZT_IPO_LIN: i8 = 1;
pub const BEZT_IPO_BEZ: i8 = 2;
pub const BEZT_IPO_BACK: i8 = 3;
pub const BEZT_IPO_BOUNCE: i8 = 4;
pub const BEZT_IPO_CIRC: i8 = 5;
pub const BEZT_IPO_CUBIC: i8 = 6;
pub const BEZT_IPO_ELASTIC: i8 = 7;
pub const BEZT_IPO_EXPO: i8 = 8;
pub const BEZT_IPO_QUAD: i8 = 9;
pub const BEZT_IPO_QUART: i8 = 10;
pub const BEZT_IPO_QUINT: i8 = 11;
pub const BEZT_IPO_SINE: i8 = 12;

pub const BEZT_IPO_EASE_AUTO: i8 = 0;
pub const BEZT_IPO_EASE_IN: i8 = 1;
pub const BEZT_IPO_EASE_OUT: i8 = 2;
pub const BEZT_IPO_EASE_IN_OUT: i8 = 3;

pub const HD_FREE: i8 = 0;
pub const HD_AUTO: i8 = 1;
pub const HD_VECT: i8 = 2;
pub const HD_ALIGN: i8 = 3;
pub const HD_AUTO_ANIM: i8 = 4;

pub const SELECT: u8 = 1;
pub const BEZT_FLAG_SELECT: u8 = SELECT;

pub const FCURVE_EXTRAPOLATE_CONSTANT: i8 = 0;
pub const FCURVE_EXTRAPOLATE_LINEAR: i8 = 1;

pub const FCURVE_PROTECTED: i32 = 1 << 4;
pub const FCURVE_DISCRETE_VALUES: i32 = 1 << 17;
pub const AGRP_PROTECTED: i32 = 1 << 5;

pub const FCURVE_ACTIVE_KEYFRAME_NONE: i32 = -1;
pub const BEZT_BINARYSEARCH_THRESH: f32 = 0.0001;

pub const FMODIFIER_TYPE_GENERATOR: i32 = 1;
pub const FMODIFIER_TYPE_FN_GENERATOR: i32 = 2;
pub const FMODIFIER_TYPE_CYCLES: i32 = 3;
pub const FMODIFIER_TYPE_NOISE: i32 = 4;
pub const FMODIFIER_TYPE_LIMITS: i32 = 5;
pub const FMODIFIER_TYPE_STEPPED: i32 = 6;
pub const FMODIFIER_TYPE_ENVELOPE: i32 = 7;

pub const FMODIFIER_FLAG_DISABLED: i32 = 1 << 0;
pub const FMODIFIER_FLAG_MUTED: i32 = 1 << 1;
pub const FMODIFIER_FLAG_RANGERESTRICT: i32 = 1 << 2;
pub const FMODIFIER_FLAG_USEINFLUENCE: i32 = 1 << 3;
pub const FCM_GENERATOR_ADDITIVE: i32 = 1 << 0;

pub const FCM_EXTRAPOLATE_NONE: i32 = 0;
pub const FCM_EXTRAPOLATE_CONSTANT: i32 = 1;
pub const FCM_EXTRAPOLATE_CYCLIC: i32 = 2;
pub const FCM_EXTRAPOLATE_CYCLIC_OFFSET: i32 = 3;
pub const FCM_EXTRAPOLATE_LINEAR: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    /// `[left handle, key, right handle]`, each `[time, value]`.
    pub vec: [[f32; 2]; 3],
    pub ipo: i8,
    pub easing: i8,
    pub back: f32,
    pub amplitude: f32,
    pub period: f32,
    pub h1: i8,
    pub h2: i8,
    /// Selection flags per control point (`f1`, `f2`, `f3`).
    pub f1: u8,
    pub f2: u8,
    pub f3: u8,
    pub keyframe_type: i8,
}

impl Default for BezTriple {
    fn default() -> Self {
        Self {
            vec: [[0.0; 2]; 3],
            ipo: BEZT_IPO_BEZ,
            easing: BEZT_IPO_EASE_AUTO,
            back: 1.70158,
            amplitude: 0.8,
            period: 4.1,
            h1: HD_AUTO_ANIM,
            h2: HD_AUTO_ANIM,
            f1: 0,
            f2: 0,
            f3: 0,
            keyframe_type: 0,
        }
    }
}

impl BezTriple {
    pub fn key(x: f32, y: f32) -> Self {
        let mut bezt = Self::default();
        bezt.vec = [[x - 1.0, y], [x, y], [x + 1.0, y]];
        bezt
    }
    pub fn time(&self) -> f32 {
        self.vec[1][0]
    }
    pub fn value(&self) -> f32 {
        self.vec[1][1]
    }
    fn is_auto_handle(&self) -> bool {
        matches!(self.h1, HD_AUTO | HD_AUTO_ANIM) || matches!(self.h2, HD_AUTO | HD_AUTO_ANIM)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FPoint {
    pub vec: [f32; 2],
    pub flag: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FModifier {
    pub name: String,
    pub type_: i32,
    pub flag: i32,
    pub influence: f32,
    pub active: bool,
    // Generator / function generator.
    pub coefficients: Vec<f32>,
    pub generator_flag: i32,
    pub fn_type: i32, // 0 sin, 1 cos, 2 tan, 3 sqrt, 4 ln, 5 sinc
    pub phase_multiplier: f32,
    pub phase_offset: f32,
    pub value_multiplier: f32,
    pub value_offset: f32,
    // Cycles.
    pub before_mode: i32,
    pub after_mode: i32,
    pub before_cycles: i32,
    pub after_cycles: i32,
    // Limits.
    pub rect: [f32; 4], // xmin, ymin, xmax, ymax
    pub limit_flag: i32,
    // Stepped.
    pub step_size: f32,
    pub step_offset: f32,
    pub step_start_frame: f32,
    pub step_end_frame: f32,
    pub step_use_start: bool,
    pub step_use_end: bool,
    // Noise.
    pub noise_scale: f32,
    pub noise_strength: f32,
    pub noise_offset: f32,
    pub noise_phase: f32,
    pub noise_depth: i32,
}

impl Default for FModifier {
    fn default() -> Self {
        Self {
            name: String::new(),
            type_: 0,
            flag: 0,
            influence: 1.0,
            active: false,
            coefficients: Vec::new(),
            generator_flag: 0,
            fn_type: 0,
            phase_multiplier: 1.0,
            phase_offset: 0.0,
            value_multiplier: 1.0,
            value_offset: 0.0,
            before_mode: FCM_EXTRAPOLATE_NONE,
            after_mode: FCM_EXTRAPOLATE_NONE,
            before_cycles: 0,
            after_cycles: 0,
            rect: [0.0; 4],
            limit_flag: 0,
            step_size: 2.0,
            step_offset: 0.0,
            step_start_frame: 0.0,
            step_end_frame: 0.0,
            step_use_start: false,
            step_use_end: false,
            noise_scale: 1.0,
            noise_strength: 1.0,
            noise_offset: 0.0,
            noise_phase: 0.0,
            noise_depth: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: Option<String>,
    pub array_index: i32,
    pub flag: i32,
    pub extend: i8,
    pub bezt: Vec<BezTriple>,
    /// Sampled points; mutually exclusive with keyframes upstream.
    pub fpt: Vec<FPoint>,
    pub modifiers: Vec<FModifier>,
    pub has_driver: bool,
    pub group_flag: i32,
    pub auto_smoothing: i8,
    active_keyframe: Option<usize>,
}

impl FCurve {
    pub fn totvert(&self) -> usize {
        self.bezt.len()
    }
    pub fn rna_path_set(&mut self, path: &str) {
        self.rna_path = Some(path.to_string());
    }
    pub fn rna_path(&self) -> Option<&str> {
        self.rna_path.as_deref()
    }
}

pub fn bke_fcurve_create() -> FCurve {
    FCurve {
        extend: FCURVE_EXTRAPOLATE_LINEAR,
        ..Default::default()
    }
}

/// Deep copy (upstream also copies driver/group references; here the
/// driver is a flag and the group its flags).
pub fn bke_fcurve_copy(fcu: &FCurve) -> FCurve {
    fcu.clone()
}

pub fn bke_fcurves_copy(src: &[FCurve]) -> Vec<FCurve> {
    src.iter().map(bke_fcurve_copy).collect()
}

/// Unique modifier name: appends `.001`, `.002`, ... on collision,
/// truncating the base so the total fits 64 chars.
pub fn bke_fmodifier_name_set(modifiers: &mut [FModifier], index: usize, name: &str) {
    let mut candidate = name.to_string();
    let mut suffix = 0;
    while modifiers
        .iter()
        .enumerate()
        .any(|(i, m)| i != index && m.name == candidate)
    {
        suffix += 1;
        candidate = format!("{name}.{suffix:03}");
    }
    if candidate.len() > 63 {
        candidate.truncate(63);
    }
    modifiers[index].name = candidate;
}

/// Exactly one modifier is active (the first flagged one, else the
/// first); clears the flag on the rest.
pub fn bke_fmodifier_ensure_flag(modifiers: &mut [FModifier]) {
    if modifiers.is_empty() {
        return;
    }
    let active = modifiers.iter().position(|m| m.active).unwrap_or(0);
    for (i, m) in modifiers.iter_mut().enumerate() {
        m.active = i == active;
    }
}

/// Find by RNA path + array index. A negative `array_index` matches
/// any index (upstream convention for whole-array lookup).
pub fn bke_fcurve_find<'a>(
    list: &'a [FCurve],
    rna_path: &str,
    array_index: i32,
) -> Option<&'a FCurve> {
    list.iter().find(|fcu| {
        fcu.rna_path.as_deref() == Some(rna_path)
            && (array_index < 0 || fcu.array_index == array_index)
    })
}

/// Next curve in the list with the same RNA path after `start`.
pub fn bke_fcurve_iter_step<'a>(
    list: &'a [FCurve],
    start: usize,
    rna_path: &str,
) -> Option<(usize, &'a FCurve)> {
    list.iter()
        .enumerate()
        .skip(start)
        .find(|(_, fcu)| fcu.rna_path.as_deref() == Some(rna_path))
}

/* ------------------------------------------------------------------ */
/* Binary search                                                       */

/// Index of the keyframe at/after `evaltime` semantics of upstream:
/// returns `(index, exact)` where index is the first key with
/// time > evaltime (or the exact key), clamped to the array.
pub fn bke_fcurve_bezt_binarysearch_index_ex(
    array: &[BezTriple],
    evaltime: f32,
    thresh: f32,
) -> (usize, bool) {
    if array.is_empty() {
        return (0, false);
    }
    // Exact (within threshold) match wins.
    for (i, bezt) in array.iter().enumerate() {
        if (bezt.time() - evaltime).abs() <= thresh {
            return (i, true);
        }
        if bezt.time() > evaltime {
            break;
        }
    }
    let mut lo = 0usize;
    let mut hi = array.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if array[mid].time() <= evaltime {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    (lo.min(array.len() - 1), false)
}

pub fn bke_fcurve_bezt_binarysearch_index(array: &[BezTriple], evaltime: f32) -> (usize, bool) {
    bke_fcurve_bezt_binarysearch_index_ex(array, evaltime, BEZT_BINARYSEARCH_THRESH)
}

fn bounding_bezt_indices(fcu: &FCurve, range: [f32; 2]) -> Option<(usize, usize)> {
    if fcu.bezt.is_empty() {
        return None;
    }
    let (first, _) = bke_fcurve_bezt_binarysearch_index(&fcu.bezt, range[0]);
    let (last, _) = bke_fcurve_bezt_binarysearch_index(&fcu.bezt, range[1]);
    Some((first.min(last), first.max(last)))
}

/* ------------------------------------------------------------------ */
/* Bounds / range / keyed frames                                       */

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

fn bezt_bounds(bezt: &[BezTriple], include_handles: bool) -> Option<Rect> {
    let first = bezt.first()?;
    let mut rect = Rect {
        xmin: first.time(),
        xmax: first.time(),
        ymin: first.value(),
        ymax: first.value(),
    };
    for key in bezt {
        let points: &[[f32; 2]] = if include_handles { &key.vec } else { &key.vec[1..2] };
        for p in points {
            rect.xmin = rect.xmin.min(p[0]);
            rect.xmax = rect.xmax.max(p[0]);
            rect.ymin = rect.ymin.min(p[1]);
            rect.ymax = rect.ymax.max(p[1]);
        }
    }
    Some(rect)
}

fn fpt_bounds(fpt: &[FPoint]) -> Option<Rect> {
    let first = fpt.first()?;
    let mut rect = Rect {
        xmin: first.vec[0],
        xmax: first.vec[0],
        ymin: first.vec[1],
        ymax: first.vec[1],
    };
    for point in fpt {
        rect.xmin = rect.xmin.min(point.vec[0]);
        rect.xmax = rect.xmax.max(point.vec[0]);
        rect.ymin = rect.ymin.min(point.vec[1]);
        rect.ymax = rect.ymax.max(point.vec[1]);
    }
    Some(rect)
}

/// Bounds of the curve, optionally restricted to a frame range and
/// including handle extents. `None` for an empty curve.
pub fn bke_fcurve_calc_bounds(
    fcu: &FCurve,
    frame_range: Option<[f32; 2]>,
    include_handles: bool,
) -> Option<Rect> {
    if !fcu.fpt.is_empty() {
        let mut rect = fpt_bounds(&fcu.fpt)?;
        if let Some(range) = frame_range {
            rect.xmin = rect.xmin.max(range[0]);
            rect.xmax = rect.xmax.min(range[1]);
        }
        return Some(rect);
    }
    let slice: &[BezTriple] = match frame_range {
        Some(range) => {
            let (first, last) = bounding_bezt_indices(fcu, range)?;
            &fcu.bezt[first..=last]
        }
        None => &fcu.bezt,
    };
    bezt_bounds(slice, include_handles)
}

/// `(min, max)` frame range; with `use_modifiers`, infinite cycles
/// widen the range to the full float span on that side.
pub fn bke_fcurve_calc_range(fcu: &FCurve, use_modifiers: bool) -> Option<(f32, f32)> {
    let (mut min, mut max) = if !fcu.fpt.is_empty() {
        (fcu.fpt.first()?.vec[0], fcu.fpt.last()?.vec[0])
    } else {
        (fcu.bezt.first()?.time(), fcu.bezt.last()?.time())
    };
    if use_modifiers {
        for fcm in &fcu.modifiers {
            if fcm.type_ == FMODIFIER_TYPE_CYCLES
                && fcm.flag & (FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED) == 0
            {
                if fcm.before_cycles == 0 && fcm.before_mode != FCM_EXTRAPOLATE_NONE {
                    min = f32::MIN;
                }
                if fcm.after_cycles == 0 && fcm.after_mode != FCM_EXTRAPOLATE_NONE {
                    max = f32::MAX;
                }
            }
        }
    }
    Some((min, max))
}

/// Sorted unique keyed frames across curves, snapped to `snap`
/// (1.0 = whole frames; <= 0 disables snapping).
pub fn bke_fcurves_calc_keyed_frames_ex(fcurves: &[&FCurve], snap: f32) -> Vec<f32> {
    let mut frames: Vec<f32> = Vec::new();
    for fcu in fcurves {
        for key in &fcu.bezt {
            let mut frame = key.time();
            if snap > 0.0 {
                frame = (frame / snap).round() * snap;
            }
            frames.push(frame);
        }
        for point in &fcu.fpt {
            frames.push(point.vec[0]);
        }
    }
    frames.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    frames.dedup_by(|a, b| (*a - *b).abs() <= BEZT_BINARYSEARCH_THRESH);
    frames
}

pub fn bke_fcurves_calc_keyed_frames(fcurves: &[&FCurve]) -> Vec<f32> {
    bke_fcurves_calc_keyed_frames_ex(fcurves, 1.0)
}

/* ------------------------------------------------------------------ */
/* Active keyframe / moving / status                                   */

pub fn bke_fcurve_active_keyframe_set(fcu: &mut FCurve, index: Option<usize>) {
    fcu.active_keyframe = index.filter(|&i| i < fcu.bezt.len());
}

pub fn bke_fcurve_active_keyframe_index(fcu: &FCurve) -> i32 {
    match fcu.active_keyframe {
        Some(i) if i < fcu.bezt.len() => i as i32,
        _ => FCURVE_ACTIVE_KEYFRAME_NONE,
    }
}

pub fn bke_fcurve_keyframe_move_time_with_handles(key: &mut BezTriple, new_time: f32) {
    let delta = new_time - key.vec[1][0];
    for point in &mut key.vec {
        point[0] += delta;
    }
}

pub fn bke_fcurve_keyframe_move_value_with_handles(key: &mut BezTriple, new_value: f32) {
    let delta = new_value - key.vec[1][1];
    for point in &mut key.vec {
        point[1] += delta;
    }
}

/// Keyframes are usable when there are no samples and no enabled
/// modifier drastically alters the curve.
pub fn bke_fcurve_are_keyframes_usable(fcu: &FCurve) -> bool {
    if !fcu.fpt.is_empty() {
        return false;
    }
    for fcm in fcu.modifiers.iter().rev() {
        if fcm.flag & (FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED) != 0 {
            continue;
        }
        match fcm.type_ {
            FMODIFIER_TYPE_CYCLES | FMODIFIER_TYPE_STEPPED | FMODIFIER_TYPE_NOISE => {}
            FMODIFIER_TYPE_GENERATOR | FMODIFIER_TYPE_FN_GENERATOR => {
                if fcm.generator_flag & FCM_GENERATOR_ADDITIVE == 0 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

pub fn bke_fcurve_is_protected(fcu: &FCurve) -> bool {
    fcu.flag & FCURVE_PROTECTED != 0 || fcu.group_flag & AGRP_PROTECTED != 0
}

pub fn bke_fcurve_has_selected_control_points(fcu: &FCurve) -> bool {
    fcu.bezt.iter().any(|key| key.f2 & SELECT != 0)
}

pub fn bke_fcurve_deselect_all_keys(fcu: &mut FCurve) {
    for key in &mut fcu.bezt {
        key.f1 &= !SELECT;
        key.f2 &= !SELECT;
        key.f3 &= !SELECT;
    }
}

pub fn bke_fcurve_is_keyframable(fcu: &FCurve) -> bool {
    bke_fcurve_are_keyframes_usable(fcu) && !bke_fcurve_is_protected(fcu)
}

pub fn bke_fcurve_is_empty(fcu: &FCurve) -> bool {
    fcu.bezt.is_empty() && fcu.fpt.is_empty()
}

/* ------------------------------------------------------------------ */
/* Sampling                                                            */

/// Sample the curve at integer frames `start..=end` through `cb`.
pub fn fcurve_store_samples(
    fcu: &FCurve,
    start: i32,
    end: i32,
    cb: impl Fn(&FCurve, f32) -> f32,
) -> Vec<FPoint> {
    (start..=end)
        .map(|frame| FPoint {
            vec: [frame as f32, cb(fcu, frame as f32)],
            flag: 0,
        })
        .collect()
}

/// Replace keyframes with sampled points evaluated from the curve.
pub fn fcurve_samples_to_keyframes(fcu: &mut FCurve, start: i32, end: i32) {
    let samples = fcurve_store_samples(fcu, start, end, |curve, t| {
        evaluate_fcurve_only_curve(curve, t)
    });
    fcu.bezt = samples
        .iter()
        .map(|point| {
            let mut key = BezTriple::key(point.vec[0], point.vec[1]);
            key.ipo = BEZT_IPO_LIN;
            key
        })
        .collect();
    fcu.fpt.clear();
    bke_fcurve_handles_recalc(fcu);
}

/* ------------------------------------------------------------------ */
/* Cycles / handles / sorting                                          */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleType {
    None,
    Perfect,
    Offset,
}

pub fn bke_fcurve_get_cycle_type(fcu: &FCurve) -> CycleType {
    let Some(fcm) = fcu.modifiers.first() else {
        return CycleType::None;
    };
    if fcm.type_ != FMODIFIER_TYPE_CYCLES
        || fcm.flag & (FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED) != 0
        || fcm.flag & (FMODIFIER_FLAG_RANGERESTRICT | FMODIFIER_FLAG_USEINFLUENCE) != 0
    {
        return CycleType::None;
    }
    if fcm.after_cycles == 0 && fcm.before_cycles == 0 {
        if fcm.before_mode == FCM_EXTRAPOLATE_CYCLIC && fcm.after_mode == FCM_EXTRAPOLATE_CYCLIC {
            return CycleType::Perfect;
        }
        let cyclic = |mode: i32| {
            mode == FCM_EXTRAPOLATE_CYCLIC || mode == FCM_EXTRAPOLATE_CYCLIC_OFFSET
        };
        if cyclic(fcm.before_mode) && cyclic(fcm.after_mode) {
            return CycleType::Offset;
        }
    }
    CycleType::None
}

pub fn bke_fcurve_is_cyclic(fcu: &FCurve) -> bool {
    bke_fcurve_get_cycle_type(fcu) != CycleType::None
}

/// Recalculate auto handles: slope from neighbours (clamped so
/// handles never overshoot adjacent keys in time, and horizontal at
/// local extremes for auto-clamped), vector handles point at the
/// neighbour key, aligned handles keep their direction.
pub fn bke_fcurve_handles_recalc_ex(fcu: &mut FCurve, _handle_sel_flag: u8) {
    let n = fcu.bezt.len();
    if n == 0 {
        return;
    }
    let cycle = bke_fcurve_is_cyclic(fcu)
        && fcu.bezt.first().map_or(false, |k| k.is_auto_handle())
        && fcu.bezt.last().map_or(false, |k| k.is_auto_handle());
    let keys = fcu.bezt.clone();
    let neighbour = |i: isize| -> Option<BezTriple> {
        if i < 0 {
            if cycle && n > 1 {
                let mut wrapped = keys[n - 1];
                let dx = keys[0].time() - keys[n - 1].time();
                let dy = keys[0].value() - keys[n - 1].value();
                for p in &mut wrapped.vec {
                    p[0] += dx;
                    p[1] += dy;
                }
                Some(wrapped)
            } else {
                None
            }
        } else if i as usize >= n {
            if cycle && n > 1 {
                let mut wrapped = keys[0];
                let dx = keys[n - 1].time() - keys[0].time();
                let dy = keys[n - 1].value() - keys[0].value();
                for p in &mut wrapped.vec {
                    p[0] += dx;
                    p[1] += dy;
                }
                Some(wrapped)
            } else {
                None
            }
        } else {
            Some(keys[i as usize])
        }
    };
    for i in 0..n {
        let key = keys[i];
        let prev = neighbour(i as isize - 1);
        let next = neighbour(i as isize + 1);
        let out = &mut fcu.bezt[i];
        // Left handle.
        match key.h1 {
            HD_VECT => {
                if let Some(prev) = prev {
                    out.vec[0] = [
                        (key.time() + prev.time()) / 3.0 + key.time() * 2.0 / 3.0,
                        (key.value() + prev.value()) / 3.0 + key.value() * 2.0 / 3.0,
                    ];
                }
            }
            HD_AUTO | HD_AUTO_ANIM => {
                out.vec[0] = auto_handle(&key, prev, next, true);
            }
            _ => {}
        }
        match key.h2 {
            HD_VECT => {
                if let Some(next) = next {
                    out.vec[2] = [
                        (key.time() + next.time()) / 3.0 + key.time() * 2.0 / 3.0,
                        (key.value() + next.value()) / 3.0 + key.value() * 2.0 / 3.0,
                    ];
                }
            }
            HD_AUTO | HD_AUTO_ANIM => {
                out.vec[2] = auto_handle(&key, prev, next, false);
            }
            _ => {}
        }
    }
}

fn auto_handle(
    key: &BezTriple,
    prev: Option<BezTriple>,
    next: Option<BezTriple>,
    left: bool,
) -> [f32; 2] {
    let (dx_neighbour, slope) = match (prev, next) {
        (Some(p), Some(n)) => {
            let dx = n.time() - p.time();
            let slope = if dx.abs() > f32::EPSILON {
                (n.value() - p.value()) / dx
            } else {
                0.0
            };
            // Auto-clamped: horizontal at local extremes.
            let extreme = (key.value() >= p.value() && key.value() >= n.value())
                || (key.value() <= p.value() && key.value() <= n.value());
            let slope = if key.h1 == HD_AUTO_ANIM || key.h2 == HD_AUTO_ANIM {
                if extreme { 0.0 } else { slope }
            } else {
                slope
            };
            (
                if left { key.time() - p.time() } else { n.time() - key.time() },
                slope,
            )
        }
        (Some(p), None) => (key.time() - p.time(), 0.0),
        (None, Some(n)) => (n.time() - key.time(), 0.0),
        (None, None) => (1.0, 0.0),
    };
    let handle_dx = (dx_neighbour.abs() / 3.0).max(0.0);
    if left {
        [key.time() - handle_dx, key.value() - slope * handle_dx]
    } else {
        [key.time() + handle_dx, key.value() + slope * handle_dx]
    }
}

pub fn bke_fcurve_handles_recalc(fcu: &mut FCurve) {
    bke_fcurve_handles_recalc_ex(fcu, BEZT_FLAG_SELECT);
}

/// Sort keyframes by time (stable). Returns whether order changed.
pub fn sort_time_fcurve(fcu: &mut FCurve) -> bool {
    let before: Vec<f32> = fcu.bezt.iter().map(|k| k.time()).collect();
    fcu.bezt
        .sort_by(|a, b| a.time().partial_cmp(&b.time()).unwrap_or(std::cmp::Ordering::Equal));
    fcu.bezt.iter().map(|k| k.time()).collect::<Vec<_>>() != before
}

/// Whether keyframes are already time-sorted.
pub fn test_time_fcurve(fcu: &FCurve) -> bool {
    fcu.bezt.windows(2).all(|w| w[0].time() <= w[1].time())
}

/* ------------------------------------------------------------------ */
/* Bezier correction / subdivision / deletion                          */

/// Keep handles inside the segment: `v2`/`v3` x clamped between the
/// endpoints, and handles pushed back when they cross.
pub fn bke_fcurve_correct_bezpart(v1: [f32; 2], v2: &mut [f32; 2], v3: &mut [f32; 2], v4: [f32; 2]) {
    v2[0] = v2[0].clamp(v1[0], v4[0]);
    v3[0] = v3[0].clamp(v1[0], v4[0]);
    if v2[0] > v3[0] {
        let mid = (v2[0] + v3[0]) / 2.0;
        v2[0] = mid;
        v3[0] = mid;
    }
}

fn cubic_point(p: [[f32; 2]; 4], t: f32) -> [f32; 2] {
    let mt = 1.0 - t;
    let w = [mt * mt * mt, 3.0 * mt * mt * t, 3.0 * mt * t * t, t * t * t];
    [
        w[0] * p[0][0] + w[1] * p[1][0] + w[2] * p[2][0] + w[3] * p[3][0],
        w[0] * p[0][1] + w[1] * p[1][1] + w[2] * p[2][1] + w[3] * p[3][1],
    ]
}

fn cubic_solve_t_for_x(p: [[f32; 2]; 4], x: f32) -> f32 {
    // Newton with bisection fallback; x(t) is monotonic after
    // correct_bezpart.
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let mut t = if p[3][0] > p[0][0] {
        ((x - p[0][0]) / (p[3][0] - p[0][0])).clamp(0.0, 1.0)
    } else {
        0.5
    };
    for _ in 0..32 {
        let point = cubic_point(p, t);
        let err = point[0] - x;
        if err.abs() < 1e-7 {
            break;
        }
        if err > 0.0 {
            hi = t;
        } else {
            lo = t;
        }
        t = (lo + hi) / 2.0;
    }
    t
}

/// Split the bezier segment `prev`..`next` at the new key's time
/// (de Casteljau): updates `prev`'s right handle, `next`'s left
/// handle and the new key's handles (offset so the key keeps its
/// coordinates). Returns the y-delta between the key and the curve,
/// or `None` when the key is outside the segment.
pub fn bke_fcurve_bezt_subdivide_handles(
    bezt: &mut BezTriple,
    prev: &mut BezTriple,
    next: &mut BezTriple,
) -> Option<f32> {
    let new_coords = bezt.vec[1];
    if new_coords[0] <= prev.vec[1][0] || new_coords[0] >= next.vec[1][0] {
        return None;
    }
    let mut p = [prev.vec[1], prev.vec[2], next.vec[0], next.vec[1]];
    // Destructure so the two handle borrows are provably disjoint
    // (indexed borrows into `p` cannot be split by the borrow checker).
    let [p0, mut p1, mut p2, p3] = p;
    bke_fcurve_correct_bezpart(p0, &mut p1, &mut p2, p3);
    p = [p0, p1, p2, p3];
    let t = cubic_solve_t_for_x(p, new_coords[0]);
    if t <= 0.0 || t >= 1.0 {
        return None;
    }
    let lerp = |a: [f32; 2], b: [f32; 2]| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let q0 = lerp(p[0], p[1]);
    let q1 = lerp(p[1], p[2]);
    let q2 = lerp(p[2], p[3]);
    let r0 = lerp(q0, q1);
    let r1 = lerp(q1, q2);
    let mid = lerp(r0, r1);
    prev.vec[2] = q0;
    next.vec[0] = q2;
    let diff = [new_coords[0] - mid[0], new_coords[1] - mid[1]];
    bezt.vec[0] = [r0[0] + diff[0], r0[1] + diff[1]];
    bezt.vec[2] = [r1[0] + diff[0], r1[1] + diff[1]];
    Some(diff[1])
}

pub fn bke_fcurve_bezt_resize(fcu: &mut FCurve, new_totvert: usize) {
    fcu.bezt.resize(new_totvert, BezTriple::default());
    if fcu.active_keyframe.map_or(false, |i| i >= new_totvert) {
        fcu.active_keyframe = None;
    }
}

pub fn bke_fcurve_delete_key(fcu: &mut FCurve, index: usize) {
    if index < fcu.bezt.len() {
        fcu.bezt.remove(index);
        match fcu.active_keyframe {
            Some(active) if active == index => fcu.active_keyframe = None,
            Some(active) if active > index => fcu.active_keyframe = Some(active - 1),
            _ => {}
        }
    }
}

pub fn bke_fcurve_delete_keys(fcu: &mut FCurve, range: std::ops::Range<usize>) {
    let start = range.start.min(fcu.bezt.len());
    let end = range.end.min(fcu.bezt.len());
    if start < end {
        fcu.bezt.drain(start..end);
        fcu.active_keyframe = None;
    }
}

/// Merge two sorted keyframe arrays; on equal times `b` wins.
pub fn bke_bezier_array_merge(a: &[BezTriple], b: &[BezTriple]) -> Vec<BezTriple> {
    let mut merged = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if (a[i].time() - b[j].time()).abs() <= BEZT_BINARYSEARCH_THRESH {
            merged.push(b[j]);
            i += 1;
            j += 1;
        } else if a[i].time() < b[j].time() {
            merged.push(a[i]);
            i += 1;
        } else {
            merged.push(b[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&a[i..]);
    merged.extend_from_slice(&b[j..]);
    merged
}

pub fn bke_fcurve_delete_keys_selected(fcu: &mut FCurve) -> bool {
    let before = fcu.bezt.len();
    fcu.bezt.retain(|key| key.f2 & SELECT == 0);
    if fcu.bezt.len() != before {
        fcu.active_keyframe = None;
        true
    } else {
        false
    }
}

pub fn bke_fcurve_delete_keys_all(fcu: &mut FCurve) {
    fcu.bezt.clear();
    fcu.active_keyframe = None;
}

/// Merge duplicate-time keys keeping selected ones (or the last).
pub fn bke_fcurve_merge_duplicate_keys(fcu: &mut FCurve, sel_flag: u8) {
    let mut result: Vec<BezTriple> = Vec::with_capacity(fcu.bezt.len());
    for key in fcu.bezt.drain(..) {
        match result.last_mut() {
            Some(prev) if (key.time() - prev.time()).abs() <= BEZT_BINARYSEARCH_THRESH => {
                let prev_selected = prev.f2 & sel_flag != 0;
                let key_selected = key.f2 & sel_flag != 0;
                if key_selected || !prev_selected {
                    *prev = key;
                }
            }
            _ => result.push(key),
        }
    }
    fcu.bezt = result;
    fcu.active_keyframe = None;
}

/// Deduplicate keys within the binary-search threshold: the last
/// key wins, anchored to the earlier x unless the winner sits
/// exactly on a whole frame.
pub fn bke_fcurve_deduplicate_keys(fcu: &mut FCurve) {
    if fcu.bezt.len() < 2 {
        return;
    }
    let mut result: Vec<BezTriple> = Vec::with_capacity(fcu.bezt.len());
    for key in fcu.bezt.drain(..) {
        match result.last_mut() {
            Some(prev) if key.time() - prev.time() <= BEZT_BINARYSEARCH_THRESH => {
                let prev_x = prev.time();
                *prev = key;
                if key.time().fract() != 0.0 {
                    bke_fcurve_keyframe_move_time_with_handles(prev, prev_x);
                }
            }
            _ => result.push(key),
        }
    }
    fcu.bezt = result;
    fcu.active_keyframe = None;
}

/* ------------------------------------------------------------------ */
/* Evaluation                                                          */

fn extrapolate(fcu: &FCurve, endpoint: &BezTriple, other: Option<&BezTriple>, evaltime: f32) -> f32 {
    if endpoint.ipo == BEZT_IPO_CONST || fcu.extend == FCURVE_EXTRAPOLATE_CONSTANT {
        return endpoint.value();
    }
    let dx = evaltime - endpoint.time();
    if dx == 0.0 {
        return endpoint.value();
    }
    if endpoint.ipo == BEZT_IPO_LIN {
        // Slope toward the next key; a lone key stays constant.
        return match other {
            Some(other) if (other.time() - endpoint.time()).abs() > f32::EPSILON => {
                let slope = (other.value() - endpoint.value()) / (other.time() - endpoint.time());
                endpoint.value() + slope * dx
            }
            _ => endpoint.value(),
        };
    }
    // Bezier/easing: slope of the endpoint handle.
    let handle = if dx < 0.0 { endpoint.vec[0] } else { endpoint.vec[2] };
    let handle_dx = handle[0] - endpoint.time();
    if handle_dx.abs() < f32::EPSILON {
        return endpoint.value();
    }
    let slope = (handle[1] - endpoint.value()) / handle_dx;
    endpoint.value() + slope * dx
}

fn easing_value(ipo: i8, easing: i8, t: f32, begin: f32, change: f32, key: &BezTriple) -> f32 {
    // Penner equations, normalized to t in [0, 1].
    let mode = if easing == BEZT_IPO_EASE_AUTO {
        BEZT_IPO_EASE_IN_OUT
    } else {
        easing
    };
    let apply = |f: &dyn Fn(f32) -> f32| -> f32 {
        let v = match mode {
            BEZT_IPO_EASE_IN => f(t),
            BEZT_IPO_EASE_OUT => 1.0 - f(1.0 - t),
            _ => {
                if t < 0.5 {
                    f(2.0 * t) / 2.0
                } else {
                    1.0 - f(2.0 * (1.0 - t)) / 2.0
                }
            }
        };
        begin + change * v
    };
    match ipo {
        BEZT_IPO_SINE => apply(&|t| 1.0 - (t * std::f32::consts::FRAC_PI_2).cos()),
        BEZT_IPO_QUAD => apply(&|t| t * t),
        BEZT_IPO_CUBIC => apply(&|t| t * t * t),
        BEZT_IPO_QUART => apply(&|t| t * t * t * t),
        BEZT_IPO_QUINT => apply(&|t| t * t * t * t * t),
        BEZT_IPO_EXPO => apply(&|t| if t == 0.0 { 0.0 } else { 2f32.powf(10.0 * (t - 1.0)) }),
        BEZT_IPO_CIRC => apply(&|t| 1.0 - (1.0 - t * t).max(0.0).sqrt()),
        BEZT_IPO_BACK => {
            let s = key.back;
            apply(&|t| t * t * ((s + 1.0) * t - s))
        }
        BEZT_IPO_BOUNCE => {
            // Bounce is defined ease-out; derive the others from it.
            let bounce_out = |mut t: f32| -> f32 {
                if t < 1.0 / 2.75 {
                    7.5625 * t * t
                } else if t < 2.0 / 2.75 {
                    t -= 1.5 / 2.75;
                    7.5625 * t * t + 0.75
                } else if t < 2.5 / 2.75 {
                    t -= 2.25 / 2.75;
                    7.5625 * t * t + 0.9375
                } else {
                    t -= 2.625 / 2.75;
                    7.5625 * t * t + 0.984375
                }
            };
            let v = match mode {
                BEZT_IPO_EASE_IN => 1.0 - bounce_out(1.0 - t),
                BEZT_IPO_EASE_OUT => bounce_out(t),
                _ => {
                    if t < 0.5 {
                        (1.0 - bounce_out(1.0 - 2.0 * t)) / 2.0
                    } else {
                        (1.0 + bounce_out(2.0 * t - 1.0)) / 2.0
                    }
                }
            };
            begin + change * v
        }
        BEZT_IPO_ELASTIC => {
            let amplitude = key.amplitude.max(0.001);
            let period = if key.period == 0.0 { 0.3 } else { key.period };
            apply(&|t| {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let s = period / (2.0 * std::f32::consts::PI) * (1.0 / amplitude).asin();
                    -(amplitude
                        * 2f32.powf(10.0 * (t - 1.0))
                        * ((t - 1.0 - s) * 2.0 * std::f32::consts::PI / period).sin())
                }
            })
        }
        _ => begin + change * t,
    }
}

fn eval_between(fcu: &FCurve, prev: &BezTriple, next: &BezTriple, evaltime: f32) -> f32 {
    if (next.time() - evaltime).abs() < BEZT_BINARYSEARCH_THRESH {
        return next.value();
    }
    let duration = next.time() - prev.time();
    if prev.ipo == BEZT_IPO_CONST || fcu.flag & FCURVE_DISCRETE_VALUES != 0 || duration == 0.0 {
        return prev.value();
    }
    let time = evaltime - prev.time();
    let begin = prev.value();
    let change = next.value() - prev.value();
    match prev.ipo {
        BEZT_IPO_LIN => begin + change * (time / duration),
        BEZT_IPO_BEZ => {
            let mut p = [prev.vec[1], prev.vec[2], next.vec[0], next.vec[1]];
            if (p[0][1] - p[3][1]).abs() < f32::EPSILON
                && (p[1][1] - p[2][1]).abs() < f32::EPSILON
            {
                return p[0][1];
            }
            // Destructure so the two handle borrows are provably disjoint
            // (indexed borrows into `p` cannot be split by the borrow checker).
            let [p0, mut p1, mut p2, p3] = p;
            bke_fcurve_correct_bezpart(p0, &mut p1, &mut p2, p3);
            p = [p0, p1, p2, p3];
            let t = cubic_solve_t_for_x(p, evaltime);
            cubic_point(p, t)[1]
        }
        ipo => easing_value(ipo, prev.easing, time / duration, begin, change, prev),
    }
}

fn eval_keyframes(fcu: &FCurve, evaltime: f32) -> f32 {
    let keys = &fcu.bezt;
    if keys.is_empty() {
        return 0.0;
    }
    if evaltime <= keys[0].time() {
        return extrapolate(fcu, &keys[0], keys.get(1), evaltime);
    }
    if keys[keys.len() - 1].time() <= evaltime {
        let last = &keys[keys.len() - 1];
        let other = if keys.len() > 1 { Some(&keys[keys.len() - 2]) } else { None };
        // Linear extrapolation uses the segment slope; handle-based
        // uses the right handle. Both handled in `extrapolate`,
        // except the linear slope sign comes from the last segment.
        if last.ipo == BEZT_IPO_LIN && fcu.extend != FCURVE_EXTRAPOLATE_CONSTANT {
            if let Some(prev) = other {
                let span = last.time() - prev.time();
                if span.abs() > f32::EPSILON {
                    let slope = (last.value() - prev.value()) / span;
                    return last.value() + slope * (evaltime - last.time());
                }
            }
            return last.value();
        }
        return extrapolate(fcu, last, other, evaltime);
    }
    let (index, exact) = bke_fcurve_bezt_binarysearch_index(keys, evaltime);
    if exact {
        return keys[index].value();
    }
    eval_between(fcu, &keys[index - 1], &keys[index], evaltime)
}

fn eval_samples(fcu: &FCurve, evaltime: f32) -> f32 {
    let points = &fcu.fpt;
    if points.is_empty() {
        return 0.0;
    }
    if evaltime <= points[0].vec[0] {
        return points[0].vec[1];
    }
    if evaltime >= points[points.len() - 1].vec[0] {
        return points[points.len() - 1].vec[1];
    }
    let index = points.partition_point(|p| p.vec[0] <= evaltime);
    let (a, b) = (points[index - 1], points[index]);
    let span = b.vec[0] - a.vec[0];
    if span <= 0.0 {
        return a.vec[1];
    }
    a.vec[1] + (b.vec[1] - a.vec[1]) * ((evaltime - a.vec[0]) / span)
}

/// Curve value without modifiers or driver.
pub fn evaluate_fcurve_only_curve(fcu: &FCurve, evaltime: f32) -> f32 {
    if !fcu.fpt.is_empty() {
        eval_samples(fcu, evaltime)
    } else {
        eval_keyframes(fcu, evaltime)
    }
}

/// Unmodified value (same as only-curve here; upstream also skips
/// the driver, which this port does not evaluate in this file).
pub fn evaluate_fcurve_unmodified(fcu: &FCurve, evaltime: f32) -> f32 {
    evaluate_fcurve_only_curve(fcu, evaltime)
}

fn apply_modifier(fcu: &FCurve, fcm: &FModifier, evaltime: f32, value: f32) -> f32 {
    if fcm.flag & (FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED) != 0 {
        return value;
    }
    let modified = match fcm.type_ {
        FMODIFIER_TYPE_GENERATOR => {
            let poly: f32 = fcm
                .coefficients
                .iter()
                .enumerate()
                .map(|(i, c)| c * evaltime.powi(i as i32))
                .sum();
            if fcm.generator_flag & FCM_GENERATOR_ADDITIVE != 0 {
                value + poly
            } else {
                poly
            }
        }
        FMODIFIER_TYPE_FN_GENERATOR => {
            let phase = evaltime * fcm.phase_multiplier + fcm.phase_offset;
            let func = match fcm.fn_type {
                1 => phase.cos(),
                2 => phase.tan(),
                3 => phase.max(0.0).sqrt(),
                4 => {
                    if phase > 0.0 {
                        phase.ln()
                    } else {
                        0.0
                    }
                }
                5 => {
                    if phase == 0.0 {
                        1.0
                    } else {
                        phase.sin() / phase
                    }
                }
                _ => phase.sin(),
            };
            let generated = func * fcm.value_multiplier + fcm.value_offset;
            if fcm.generator_flag & FCM_GENERATOR_ADDITIVE != 0 {
                value + generated
            } else {
                generated
            }
        }
        FMODIFIER_TYPE_CYCLES => {
            let Some((start, end)) = bke_fcurve_calc_range(fcu, false) else {
                return value;
            };
            let span = end - start;
            if span <= 0.0 || (evaltime >= start && evaltime <= end) {
                value
            } else if evaltime > end {
                cycle_value(fcu, evaltime, start, end, fcm.after_mode, fcm.after_cycles)
            } else {
                cycle_value(fcu, evaltime, start, end, fcm.before_mode, fcm.before_cycles)
            }
        }
        FMODIFIER_TYPE_LIMITS => {
            let mut v = value;
            // limit_flag bits: 1 xmin, 2 xmax, 4 ymin, 8 ymax.
            if fcm.limit_flag & 4 != 0 {
                v = v.max(fcm.rect[1]);
            }
            if fcm.limit_flag & 8 != 0 {
                v = v.min(fcm.rect[3]);
            }
            v
        }
        FMODIFIER_TYPE_STEPPED => {
            if fcm.step_size <= 0.0 {
                value
            } else {
                let mut frame = evaltime;
                if fcm.step_use_start && frame < fcm.step_start_frame {
                    frame = fcm.step_start_frame;
                }
                if fcm.step_use_end && frame > fcm.step_end_frame {
                    frame = fcm.step_end_frame;
                }
                let stepped =
                    ((frame - fcm.step_offset) / fcm.step_size).floor() * fcm.step_size
                        + fcm.step_offset;
                evaluate_fcurve_only_curve(fcu, stepped)
            }
        }
        FMODIFIER_TYPE_NOISE => {
            value + noise_1d(evaltime * fcm.noise_scale + fcm.noise_phase, fcm.noise_depth)
                * fcm.noise_strength
                + fcm.noise_offset
        }
        _ => value,
    };
    if fcm.flag & FMODIFIER_FLAG_USEINFLUENCE != 0 {
        value + (modified - value) * fcm.influence
    } else {
        modified
    }
}

fn cycle_value(
    fcu: &FCurve,
    evaltime: f32,
    start: f32,
    end: f32,
    mode: i32,
    cycles: i32,
) -> f32 {
    let span = end - start;
    match mode {
        FCM_EXTRAPOLATE_CONSTANT => {
            evaluate_fcurve_only_curve(fcu, if evaltime > end { end } else { start })
        }
        FCM_EXTRAPOLATE_CYCLIC | FCM_EXTRAPOLATE_CYCLIC_OFFSET => {
            let mut offset = (evaltime - start) / span;
            let mut cycle_index = offset.floor();
            if cycles > 0 {
                cycle_index = cycle_index.clamp(-(cycles as f32), cycles as f32);
                offset = cycle_index + (offset - offset.floor());
            }
            let wrapped = start + (offset - cycle_index) * span;
            let base = evaluate_fcurve_only_curve(fcu, wrapped);
            if mode == FCM_EXTRAPOLATE_CYCLIC_OFFSET {
                let delta = evaluate_fcurve_only_curve(fcu, end)
                    - evaluate_fcurve_only_curve(fcu, start);
                base + delta * cycle_index
            } else {
                base
            }
        }
        FCM_EXTRAPOLATE_LINEAR => evaluate_fcurve_only_curve(fcu, evaltime),
        _ => evaluate_fcurve_only_curve(fcu, evaltime),
    }
}

/// Deterministic value noise in [-1, 1] (stand-in for BLI noise).
fn noise_1d(x: f32, depth: i32) -> f32 {
    let hash = |n: i32| -> f32 {
        let mut h = (n as u32).wrapping_mul(0x9E37_79B1);
        h ^= h >> 15;
        h = h.wrapping_mul(0x85EB_CA6B);
        h ^= h >> 13;
        (h as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    let mut total = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    for _ in 0..=depth.max(0) {
        let scaled = x * frequency;
        let cell = scaled.floor();
        let frac = scaled - cell;
        let smooth = frac * frac * (3.0 - 2.0 * frac);
        total += amplitude * (hash(cell as i32) * (1.0 - smooth) + hash(cell as i32 + 1) * smooth);
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    total
}

/// Full evaluation: curve plus modifier stack. (Driver evaluation
/// lives in `fcurve_driver.cc`; a driver curve's value here is the
/// curve value, as upstream `evaluate_fcurve` without anim_rna.)
pub fn evaluate_fcurve(fcu: &FCurve, evaltime: f32) -> f32 {
    let mut value = evaluate_fcurve_only_curve(fcu, evaltime);
    for fcm in &fcu.modifiers {
        value = apply_modifier(fcu, fcm, evaltime, value);
    }
    value
}

/// `calculate_fcurve`: empty curves yield the current value.
pub fn calculate_fcurve(fcu: &FCurve, evaltime: f32, current_value: f32) -> f32 {
    if bke_fcurve_is_empty(fcu) {
        current_value
    } else {
        evaluate_fcurve(fcu, evaltime)
    }
}

/* ------------------------------------------------------------------ */
/* Blend snapshot (stand-in for .blend write/read)                     */

#[derive(Clone, Debug, PartialEq)]
pub struct FCurveSnapshot {
    pub rna_path: Option<String>,
    pub array_index: i32,
    pub flag: i32,
    pub extend: i8,
    pub bezt: Vec<BezTriple>,
    pub fpt: Vec<FPoint>,
    pub modifiers: Vec<FModifier>,
    pub has_driver: bool,
}

pub fn bke_fcurve_blend_write_data(fcu: &FCurve) -> FCurveSnapshot {
    FCurveSnapshot {
        rna_path: fcu.rna_path.clone(),
        array_index: fcu.array_index,
        flag: fcu.flag,
        extend: fcu.extend,
        bezt: fcu.bezt.clone(),
        fpt: fcu.fpt.clone(),
        modifiers: fcu.modifiers.clone(),
        has_driver: fcu.has_driver,
    }
}

pub fn bke_fcurve_blend_read_data(snapshot: FCurveSnapshot) -> FCurve {
    FCurve {
        rna_path: snapshot.rna_path,
        array_index: snapshot.array_index,
        flag: snapshot.flag,
        extend: snapshot.extend,
        bezt: snapshot.bezt,
        fpt: snapshot.fpt,
        modifiers: snapshot.modifiers,
        has_driver: snapshot.has_driver,
        group_flag: 0,
        auto_smoothing: 0,
        active_keyframe: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve(keys: &[(f32, f32)], ipo: i8) -> FCurve {
        let mut fcu = bke_fcurve_create();
        fcu.bezt = keys
            .iter()
            .map(|&(x, y)| {
                let mut key = BezTriple::key(x, y);
                key.ipo = ipo;
                key
            })
            .collect();
        fcu
    }

    #[test]
    fn linear_and_constant() {
        let fcu = curve(&[(0.0, 0.0), (10.0, 100.0)], BEZT_IPO_LIN);
        assert_eq!(evaluate_fcurve(&fcu, 5.0), 50.0);
        assert_eq!(evaluate_fcurve(&fcu, 20.0), 200.0);
        let fcu = curve(&[(0.0, 3.0), (10.0, 7.0)], BEZT_IPO_CONST);
        assert_eq!(evaluate_fcurve(&fcu, 5.0), 3.0);
        assert_eq!(evaluate_fcurve(&fcu, 10.0), 7.0);
    }

    #[test]
    fn bezier_midpoint() {
        let mut fcu = curve(&[(0.0, 0.0), (10.0, 10.0)], BEZT_IPO_BEZ);
        bke_fcurve_handles_recalc(&mut fcu);
        let mid = evaluate_fcurve(&fcu, 5.0);
        assert!((mid - 5.0).abs() < 0.5, "{mid}");
    }

    #[test]
    fn deduplicate_prefers_whole_frames() {
        let mut fcu = curve(&[(1.0, 0.0), (1.00005, 5.0), (2.0, 9.0)], BEZT_IPO_LIN);
        bke_fcurve_deduplicate_keys(&mut fcu);
        assert_eq!(fcu.bezt.len(), 2);
        // Winner's value, anchored at the earlier x.
        assert_eq!(fcu.bezt[0].value(), 5.0);
        assert_eq!(fcu.bezt[0].time(), 1.0);
    }

    #[test]
    fn bounds_and_keyed_frames() {
        let fcu = curve(&[(0.0, -1.0), (10.0, 4.0)], BEZT_IPO_LIN);
        let bounds = bke_fcurve_calc_bounds(&fcu, None, false).unwrap();
        assert_eq!((bounds.xmin, bounds.xmax, bounds.ymin, bounds.ymax), (0.0, 10.0, -1.0, 4.0));
        assert_eq!(bke_fcurves_calc_keyed_frames(&[&fcu]), vec![0.0, 10.0]);
    }
}

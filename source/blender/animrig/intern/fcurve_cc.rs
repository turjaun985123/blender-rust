//! Rust equivalent of upstream `fcurve.cc`: FCurve creation and keyframe
//! insertion/baking. Stand-ins: user preferences are a struct; curve
//! evaluation is linear/constant/bezier over local keys (no modifiers
//! except a cycles descriptor); handle recalculation is a local pass.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/fcurve.cc";
pub const ORIGINAL_LINES: u32 = 719;
pub const STATUS: &str = "written-partial: bezier handle recalculation/subdivision and easing evaluation are simplified local stand-ins; no F-Curve modifiers beyond cycles descriptor";

// eFCurve_Flags (DNA_anim_types.h), verified against header.
pub const FCURVE_VISIBLE: i16 = 1 << 0;
pub const FCURVE_SELECTED: i16 = 1 << 1;
pub const FCURVE_ACTIVE: i16 = 1 << 2;
pub const FCURVE_PROTECTED: i16 = 1 << 3;
pub const FCURVE_MUTED: i16 = 1 << 4;
pub const FCURVE_MOD_OFF: i16 = 1 << 6;
pub const FCURVE_INT_VALUES: i16 = 1 << 11;
pub const FCURVE_DISCRETE_VALUES: i16 = 1 << 12;
// eBezTriple_Handle / Interpolation / Easing / KeyframeType / Flag.
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
pub const HD_AUTO_ANIM: u8 = 4;
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;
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
pub const BEZT_FLAG_SELECT: u8 = 1 << 0;
pub const BEZT_KEYTYPE_KEYFRAME: i8 = 0;
pub const BEZT_KEYTYPE_BREAKDOWN: i8 = 2;
// eInsertKeyFlags (DNA_anim_types.h).
pub const INSERTKEY_NOFLAGS: i16 = 0;
pub const INSERTKEY_NEEDED: i16 = 1 << 0;
pub const INSERTKEY_MATRIX: i16 = 1 << 1;
pub const INSERTKEY_FAST: i16 = 1 << 2;
pub const INSERTKEY_REPLACE: i16 = 1 << 4;
pub const INSERTKEY_NO_USERPREF: i16 = 1 << 6;
pub const INSERTKEY_OVERWRITE_FULL: i16 = 1 << 7;
pub const INSERTKEY_CYCLE_AWARE: i16 = 1 << 9;
pub const INSERTKEY_AVAILABLE: i16 = 1 << 10;
// Color modes / smoothing (DNA_anim_types.h).
pub const FCURVE_COLOR_AUTO_RAINBOW: i16 = 0;
pub const FCURVE_COLOR_AUTO_RGB: i16 = 1;
pub const FCURVE_COLOR_AUTO_YRGB: i16 = 3;
pub const FCURVE_SMOOTH_NONE: i8 = 0;
pub const FCURVE_SMOOTH_CONT_ACCEL: i8 = 1;
pub const KEYING_FLAG_XYZ2RGB: i16 = 1 << 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SingleKeyingResult {
    Success = 0,
    UnknownFailure,
    CannotCreateFcurve,
    FcurveNotKeyframeable,
    NoKeyNeeded,
    UnableToInsertToNlaStack,
    IdNotEditable,
    IdNotAnimatable,
    NoValidLayer,
    NoValidStrip,
    NoValidSlot,
    CannotResolvePath,
}

#[derive(Clone, Copy, Debug)]
pub struct KeyframeSettings {
    pub keyframe_type: i8,
    pub handle: u8,
    pub interpolation: i8,
}

/// User-preference stand-in (upstream `U`).
#[derive(Clone, Copy, Debug)]
pub struct UserPrefs {
    pub ipo_new: i8,
    pub keyhandles_new: u8,
    pub auto_smoothing_new: i8,
    pub keying_flag: i16,
}
impl Default for UserPrefs {
    fn default() -> Self {
        Self {
            ipo_new: BEZT_IPO_BEZ,
            keyhandles_new: HD_AUTO_ANIM,
            auto_smoothing_new: FCURVE_SMOOTH_CONT_ACCEL,
            keying_flag: 0,
        }
    }
}

pub fn get_keyframe_settings(from_userprefs: bool, prefs: &UserPrefs) -> KeyframeSettings {
    let mut settings = KeyframeSettings {
        keyframe_type: BEZT_KEYTYPE_KEYFRAME,
        handle: HD_AUTO_ANIM,
        interpolation: BEZT_IPO_BEZ,
    };
    if from_userprefs {
        settings.interpolation = prefs.ipo_new;
        settings.handle = prefs.keyhandles_new;
    }
    settings
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BezTriple {
    /// [left handle, key, right handle] as (frame, value).
    pub vec: [[f32; 2]; 3],
    pub f1: u8,
    pub f2: u8,
    pub f3: u8,
    pub h1: u8,
    pub h2: u8,
    pub ipo: i8,
    pub keyframe_type: i8,
    pub back: f32,
    pub amplitude: f32,
    pub period: f32,
}
impl BezTriple {
    pub fn frame(&self) -> f32 { self.vec[1][0] }
    pub fn value(&self) -> f32 { self.vec[1][1] }
    pub fn is_selected(&self) -> bool {
        (self.f1 | self.f2 | self.f3) & BEZT_FLAG_SELECT != 0
    }
    fn is_auto_handle(&self) -> bool {
        matches!(self.h1, HD_AUTO | HD_AUTO_ANIM) || matches!(self.h2, HD_AUTO | HD_AUTO_ANIM)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CycleType { None = 0, Perfect = 1, Offset = 2 }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i16,
    pub color_mode: i16,
    pub auto_smoothing: i8,
    pub bezt: Vec<BezTriple>,
    /// Sampled points exist (blocks keyframe creation upstream).
    pub has_samples: bool,
    pub cycle_type: CycleType,
    /// Cycles modifier extrapolation modes (before, after) for offset cycles.
    pub cycle_offset_modes: (bool, bool),
    pub active_keyframe: Option<usize>,
    pub group_name: Option<String>,
    pub group_muted: bool,
    pub runtime_skip: bool,
}
impl Default for FCurve {
    fn default() -> Self {
        Self {
            rna_path: String::new(), array_index: 0, flag: 0,
            color_mode: FCURVE_COLOR_AUTO_RAINBOW,
            auto_smoothing: FCURVE_SMOOTH_CONT_ACCEL,
            bezt: Vec::new(), has_samples: false, cycle_type: CycleType::None,
            cycle_offset_modes: (false, false), active_keyframe: None,
            group_name: None, group_muted: false, runtime_skip: false,
        }
    }
}
impl FCurve {
    pub fn is_empty(&self) -> bool { self.bezt.is_empty() && !self.has_samples }
    pub fn is_protected(&self) -> bool { self.flag & FCURVE_PROTECTED != 0 }
    pub fn is_keyframable(&self) -> bool { !self.is_protected() && !self.has_samples }
    /// Binary search: (insertion index, exact-frame match exists).
    pub fn bezt_binarysearch_index(&self, frame: f32) -> (usize, bool) {
        match self.bezt.binary_search_by(|k| k.frame().partial_cmp(&frame).unwrap()) {
            Ok(i) => (i, true),
            Err(i) => (i, false),
        }
    }
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.bezt.is_empty() { return 0.0; }
        let (index, exact) = self.bezt_binarysearch_index(frame);
        if exact { return self.bezt[index].value(); }
        if index == 0 { return self.bezt[0].value(); }
        if index >= self.bezt.len() { return self.bezt[self.bezt.len() - 1].value(); }
        let (a, b) = (&self.bezt[index - 1], &self.bezt[index]);
        match a.ipo {
            BEZT_IPO_CONST => a.value(),
            BEZT_IPO_BEZ => {
                // Cubic bezier in (frame, value) with handle points; solve
                // the frame component by bisection, then read the value.
                let (p0, p1, p2, p3) = (a.vec[1], a.vec[2], b.vec[0], b.vec[1]);
                let bez = |t: f32, i: usize| {
                    let u = 1.0 - t;
                    u * u * u * p0[i] + 3.0 * u * u * t * p1[i]
                        + 3.0 * u * t * t * p2[i] + t * t * t * p3[i]
                };
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                for _ in 0..32 {
                    let mid = (lo + hi) / 2.0;
                    if bez(mid, 0) < frame { lo = mid; } else { hi = mid; }
                }
                bez((lo + hi) / 2.0, 1)
            }
            _ => {
                // Linear and easing modes share the linear stand-in here.
                let t = (frame - a.frame()) / (b.frame() - a.frame());
                a.value() + t * (b.value() - a.value())
            }
        }
    }
    /// Auto-handle recalculation stand-in: place auto handles at one third
    /// of the neighbouring key distance, aligned with the neighbour slope.
    pub fn handles_recalc(&mut self) {
        let keys = self.bezt.clone();
        for i in 0..keys.len() {
            let key = &keys[i];
            let prev = if i > 0 { Some(&keys[i - 1]) } else { None };
            let next = keys.get(i + 1);
            if matches!(key.h1, HD_AUTO | HD_AUTO_ANIM) {
                let dx = prev.map_or(1.0, |p| (key.frame() - p.frame()) / 3.0);
                let slope = match (prev, next) {
                    (Some(p), Some(n)) if n.frame() != p.frame() => {
                        (n.value() - p.value()) / (n.frame() - p.frame())
                    }
                    _ => 0.0,
                };
                self.bezt[i].vec[0] = [key.frame() - dx, key.value() - slope * dx];
            }
            if matches!(key.h2, HD_AUTO | HD_AUTO_ANIM) {
                let dx = next.map_or(1.0, |n| (n.frame() - key.frame()) / 3.0);
                let slope = match (prev, next) {
                    (Some(p), Some(n)) if n.frame() != p.frame() => {
                        (n.value() - p.value()) / (n.frame() - p.frame())
                    }
                    _ => 0.0,
                };
                self.bezt[i].vec[2] = [key.frame() + dx, key.value() + slope * dx];
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropertyType { Float, Int, Boolean, Enum, String, Pointer, Collection }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropertySubtype { None, Translation, Xyz, Euler, Color, Coords, Quaternion, Other }

#[derive(Clone, Debug)]
pub struct FCurveDescriptor {
    pub rna_path: String,
    pub array_index: i32,
    pub prop_type: Option<PropertyType>,
    pub prop_subtype: Option<PropertySubtype>,
}

pub fn fcurve_find<'a>(fcurves: &'a [FCurve], descriptor: &FCurveDescriptor) -> Option<&'a FCurve> {
    fcurves.iter().find(|f| {
        f.array_index == descriptor.array_index && f.rna_path == descriptor.rna_path
    })
}
pub fn fcurve_find_mut<'a>(
    fcurves: &'a mut [FCurve], descriptor: &FCurveDescriptor,
) -> Option<&'a mut FCurve> {
    fcurves.iter_mut().find(|f| {
        f.array_index == descriptor.array_index && f.rna_path == descriptor.rna_path
    })
}

pub fn fcurve_flags_for_property_type(prop_type: PropertyType) -> i16 {
    match prop_type {
        PropertyType::Float => 0,
        PropertyType::Int => FCURVE_INT_VALUES,
        _ => FCURVE_DISCRETE_VALUES | FCURVE_INT_VALUES,
    }
}

pub fn create_fcurve_for_channel(descriptor: &FCurveDescriptor, prefs: &UserPrefs) -> FCurve {
    let mut fcu = FCurve {
        rna_path: descriptor.rna_path.clone(),
        array_index: descriptor.array_index,
        flag: FCURVE_VISIBLE | FCURVE_SELECTED,
        auto_smoothing: prefs.auto_smoothing_new,
        ..FCurve::default()
    };
    if let Some(prop_type) = descriptor.prop_type {
        fcu.flag |= fcurve_flags_for_property_type(prop_type);
    }
    if prefs.keying_flag & KEYING_FLAG_XYZ2RGB != 0 {
        if let Some(subtype) = descriptor.prop_subtype {
            fcu.color_mode = match subtype {
                PropertySubtype::Translation | PropertySubtype::Xyz
                | PropertySubtype::Euler | PropertySubtype::Color
                | PropertySubtype::Coords => FCURVE_COLOR_AUTO_RGB,
                PropertySubtype::Quaternion => FCURVE_COLOR_AUTO_YRGB,
                _ => fcu.color_mode,
            };
        }
    }
    fcu
}

pub fn fcurve_delete_keyframe_at_time(fcurve: &mut FCurve, time: f32) -> bool {
    if fcurve.is_protected() { return false; }
    let (index, found) = fcurve.bezt_binarysearch_index(time);
    if !found { return false; }
    fcurve.bezt.remove(index);
    fcurve.handles_recalc();
    true
}

/// Legacy AnimData stand-in: owns its FCurves.
#[derive(Clone, Debug, Default)]
pub struct AnimDataLegacy { pub fcurves: Vec<FCurve> }

pub fn delete_keyframe_fcurve_legacy(
    adt: &mut AnimDataLegacy, fcurve_index: usize, cfra: f32,
) -> bool {
    if !fcurve_delete_keyframe_at_time(&mut adt.fcurves[fcurve_index], cfra) {
        return false;
    }
    if adt.fcurves[fcurve_index].is_empty() {
        adt.fcurves.remove(fcurve_index);
    }
    true
}

fn replace_bezt_keyframe_ypos(dst: &mut BezTriple, bezt: &BezTriple) {
    let dy = bezt.vec[1][1] - dst.vec[1][1];
    for point in &mut dst.vec { point[1] += dy; }
    dst.f1 = bezt.f1;
    dst.f2 = bezt.f2;
    dst.f3 = bezt.f3;
}

/// Insert/replace a key; returns its index or -1.
pub fn insert_bezt_fcurve(fcu: &mut FCurve, bezt: &BezTriple, flag: i16) -> i32 {
    if !fcu.bezt.is_empty() {
        let (i, replace) = fcu.bezt_binarysearch_index(bezt.frame());
        if replace {
            if flag & INSERTKEY_OVERWRITE_FULL != 0 {
                fcu.bezt[i] = *bezt;
            } else {
                replace_bezt_keyframe_ypos(&mut fcu.bezt[i], bezt);
            }
            if flag & INSERTKEY_CYCLE_AWARE != 0
                && (i == 0 || i == fcu.bezt.len() - 1)
                && fcu.cycle_type == CycleType::Perfect
                && fcu.bezt.len() > 1 {
                let other = if i == 0 { fcu.bezt.len() - 1 } else { 0 };
                replace_bezt_keyframe_ypos(&mut fcu.bezt[other], bezt);
            }
            return i as i32;
        }
        if flag & INSERTKEY_REPLACE == 0 {
            fcu.bezt.insert(i, *bezt);
            return i as i32;
        }
        return -1;
    }
    if flag & INSERTKEY_REPLACE == 0 && !fcu.has_samples {
        fcu.bezt.push(*bezt);
        return 0;
    }
    -1
}

fn subdivide_nonauto_handles(fcu: &FCurve, bezt: &mut BezTriple, prev: &BezTriple, next: &BezTriple) {
    if prev.ipo != BEZT_IPO_BEZ || bezt.ipo != BEZT_IPO_BEZ { return; }
    let bezt_auto = bezt.is_auto_handle() || (bezt.h1 == HD_VECT && bezt.h2 == HD_VECT);
    let prev_auto = prev.is_auto_handle() || prev.h2 == HD_VECT;
    let next_auto = next.is_auto_handle() || next.h1 == HD_VECT;
    if bezt_auto && prev_auto && next_auto { return; }
    if !bezt.is_auto_handle() { return; }
    if (prev_auto || next_auto) && fcu.auto_smoothing == FCURVE_SMOOTH_CONT_ACCEL {
        let hx = bezt.vec[1][0] - bezt.vec[0][0];
        let dx = bezt.vec[1][0] - prev.vec[1][0];
        if (hx - dx / 3.0).abs() < 0.001 { return; }
    }
    bezt.h1 = HD_ALIGN;
    bezt.h2 = HD_ALIGN;
}

pub fn initialize_bezt(
    position: (f32, f32), settings: &KeyframeSettings, fcu_flags: i16,
) -> BezTriple {
    let mut beztr = BezTriple {
        vec: [
            [position.0 - 1.0, position.1],
            [position.0, position.1],
            [position.0 + 1.0, position.1],
        ],
        f1: BEZT_FLAG_SELECT, f2: BEZT_FLAG_SELECT, f3: BEZT_FLAG_SELECT,
        h1: settings.handle, h2: settings.handle,
        ipo: settings.interpolation,
        keyframe_type: settings.keyframe_type,
        back: 1.70158, amplitude: 0.8, period: 4.1,
    };
    if fcu_flags & FCURVE_DISCRETE_VALUES != 0 {
        beztr.ipo = BEZT_IPO_CONST;
    } else if beztr.ipo == BEZT_IPO_BEZ && fcu_flags & FCURVE_INT_VALUES != 0 {
        beztr.ipo = BEZT_IPO_LIN;
    }
    beztr
}

fn new_key_needed(fcu: &FCurve, frame: f32, value: f32) -> bool {
    if fcu.bezt.is_empty() { return true; }
    let (index, replace) = fcu.bezt_binarysearch_index(frame);
    if replace {
        return fcu.bezt[index].value() != value;
    }
    let evaluated = fcu.evaluate(frame);
    // Relative comparison, ~32 ulp upstream.
    let tolerance = f32::EPSILON * evaluated.abs().max(value.abs()).max(1.0) * 32.0;
    (evaluated - value).abs() > tolerance
}

fn remap_cyclic_keyframe_location(
    fcu: &FCurve, cycle_type: CycleType, mut position: (f32, f32),
) -> (f32, f32) {
    if fcu.bezt.len() < 2 || cycle_type == CycleType::None {
        return position;
    }
    let first = &fcu.bezt[0];
    let last = &fcu.bezt[fcu.bezt.len() - 1];
    let (start, end) = (first.frame(), last.frame());
    if start >= end { return position; }
    if position.0 < start || position.0 > end {
        let period = end - start;
        let step = ((position.0 - start) / period).floor();
        position.0 -= step * period;
        if cycle_type == CycleType::Offset {
            let offset_mode = if step >= 0.0 {
                fcu.cycle_offset_modes.1
            } else {
                fcu.cycle_offset_modes.0
            };
            if offset_mode {
                position.1 -= step * (last.value() - first.value());
            }
        }
    }
    position
}

pub fn insert_vert_fcurve(
    fcu: &mut FCurve, position: (f32, f32), settings: &KeyframeSettings, mut flag: i16,
) -> SingleKeyingResult {
    let mut remapped = position;
    if flag & INSERTKEY_CYCLE_AWARE != 0 {
        let cycle_type = fcu.cycle_type;
        remapped = remap_cyclic_keyframe_location(fcu, cycle_type, position);
        if cycle_type != CycleType::Perfect {
            flag &= !INSERTKEY_CYCLE_AWARE;
        }
    }
    if flag & INSERTKEY_NEEDED != 0 && !new_key_needed(fcu, remapped.0, remapped.1) {
        return SingleKeyingResult::NoKeyNeeded;
    }
    let beztr = initialize_bezt(remapped, settings, fcu.flag);
    let old_count = fcu.bezt.len();
    let a = insert_bezt_fcurve(fcu, &beztr, flag);
    if a < 0 {
        return SingleKeyingResult::UnknownFailure;
    }
    let a = a as usize;
    fcu.active_keyframe = Some(a);
    if fcu.bezt.len() > 2 && flag & INSERTKEY_REPLACE == 0 && fcu.bezt.len() > old_count {
        if a > 0 {
            fcu.bezt[a].ipo = fcu.bezt[a - 1].ipo;
        } else if a + 1 < fcu.bezt.len() {
            fcu.bezt[a].ipo = fcu.bezt[a + 1].ipo;
        }
        if a > 0 && a + 1 < fcu.bezt.len() && flag & INSERTKEY_OVERWRITE_FULL == 0 {
            let (prev, next) = (fcu.bezt[a - 1], fcu.bezt[a + 1]);
            let mut key = fcu.bezt[a];
            subdivide_nonauto_handles(fcu, &mut key, &prev, &next);
            fcu.bezt[a] = key;
        }
    }
    if flag & INSERTKEY_FAST == 0 {
        fcu.handles_recalc();
    }
    SingleKeyingResult::Success
}

pub fn sample_fcurve_segment(
    fcu: &FCurve, start_frame: f32, sample_rate: f32, sample_count: usize,
) -> Vec<f32> {
    (0..sample_count)
        .map(|i| fcu.evaluate(start_frame + i as f32 / sample_rate))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BakeCurveRemove { None, All, OutRange, InRange }

fn remove_fcurve_key_range(fcu: &mut FCurve, range: (i32, i32), removal: BakeCurveRemove) {
    if fcu.bezt.is_empty() { return; }
    match removal {
        BakeCurveRemove::All => fcu.bezt.clear(),
        BakeCurveRemove::OutRange => {
            let (before, _) = fcu.bezt_binarysearch_index(range.0 as f32);
            fcu.bezt.drain(..before);
            let (mut after, replace) = fcu.bezt_binarysearch_index(range.1 as f32);
            if replace { after += 1; }
            if after < fcu.bezt.len() {
                fcu.bezt.drain(after..);
            }
        }
        BakeCurveRemove::InRange => {
            let (start, _) = fcu.bezt_binarysearch_index(range.0 as f32);
            let (mut end, replace) = fcu.bezt_binarysearch_index(range.1 as f32);
            if replace { end += 1; }
            if end > start {
                fcu.bezt.drain(start..end);
            }
        }
        BakeCurveRemove::None => {}
    }
}

pub fn bake_fcurve(
    fcu: &mut FCurve, range: (i32, i32), step: f32, remove_existing: BakeCurveRemove,
    prefs: &UserPrefs,
) {
    debug_assert!(step > 0.0);
    let sample_count = ((range.1 - range.0) as f32 / step) as usize + 1;
    let samples = sample_fcurve_segment(fcu, range.0 as f32, 1.0 / step, sample_count);
    if remove_existing != BakeCurveRemove::None {
        remove_fcurve_key_range(fcu, range, remove_existing);
    }
    let settings = get_keyframe_settings(true, prefs);
    let mut baked: Vec<BezTriple> = (0..sample_count)
        .map(|i| initialize_bezt(
            (range.0 as f32 + i as f32 * step, samples[i]), &settings, fcu.flag))
        .collect();
    // Merge baked keys with remaining keys, baked winning on equal frames.
    let mut merged = Vec::new();
    let existing = std::mem::take(&mut fcu.bezt);
    let mut existing_iter = existing.into_iter().peekable();
    for key in baked.drain(..) {
        while let Some(old) = existing_iter.peek() {
            if old.frame() < key.frame() {
                merged.push(existing_iter.next().unwrap());
            } else {
                break;
            }
        }
        if existing_iter.peek().map(|old| old.frame()) == Some(key.frame()) {
            existing_iter.next();
        }
        merged.push(key);
    }
    merged.extend(existing_iter);
    fcu.bezt = merged;
    fcu.handles_recalc();
}

/// Bake each selected segment: insert breakdown keys at integer frames
/// between pairs of selected keys, sampled from the original curve.
pub fn bake_fcurve_segments(fcu: &mut FCurve, prefs: &UserPrefs) {
    if fcu.bezt.is_empty() { return; }
    let mut settings = get_keyframe_settings(true, prefs);
    settings.keyframe_type = BEZT_KEYTYPE_BREAKDOWN;
    let selected: Vec<usize> = fcu.bezt.iter().enumerate()
        .filter(|(_, k)| k.is_selected()).map(|(i, _)| i).collect();
    // Islands of consecutive selected keys: bake between island ends.
    let mut segments: Vec<(f32, f32)> = Vec::new();
    let mut start: Option<usize> = None;
    for (n, &index) in selected.iter().enumerate() {
        match start {
            None => start = Some(index),
            Some(s) => {
                let next_selected = selected.get(n + 1).copied();
                if next_selected == Some(index + 1) {
                    continue;
                }
                segments.push((fcu.bezt[s].frame(), fcu.bezt[index].frame()));
                start = None;
            }
        }
    }
    for (seg_start, seg_end) in segments {
        let range = (seg_end - seg_start).ceil() as i32;
        let sfra = seg_start.floor() as i32;
        let cached: Vec<(f32, f32)> = (1..range)
            .map(|n| {
                let frame = (sfra + n) as f32;
                (frame, fcu.evaluate(frame))
            })
            .collect();
        for (frame, value) in cached {
            insert_vert_fcurve(fcu, (frame, value), &settings, INSERTKEY_NOFLAGS);
        }
    }
    fcu.handles_recalc();
}

pub fn fcurve_frame_has_keyframe(fcu: Option<&FCurve>, frame: f32) -> bool {
    let Some(fcu) = fcu else { return false };
    if fcu.flag & FCURVE_MUTED != 0 || fcu.bezt.is_empty() {
        return false;
    }
    let (index, replace) = fcu.bezt_binarysearch_index(frame);
    replace && index < fcu.bezt.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve_with_keys() -> FCurve {
        let prefs = UserPrefs::default();
        let mut fcu = create_fcurve_for_channel(&FCurveDescriptor {
            rna_path: "location".into(), array_index: 0,
            prop_type: Some(PropertyType::Float), prop_subtype: None,
        }, &prefs);
        let settings = get_keyframe_settings(false, &prefs);
        for (frame, value) in [(1.0, 0.0), (11.0, 10.0)] {
            assert_eq!(insert_vert_fcurve(&mut fcu, (frame, value), &settings, 0),
                       SingleKeyingResult::Success);
        }
        fcu
    }

    #[test]
    fn create_flags_and_color_mode() {
        let prefs = UserPrefs { keying_flag: KEYING_FLAG_XYZ2RGB, ..Default::default() };
        let fcu = create_fcurve_for_channel(&FCurveDescriptor {
            rna_path: "rotation_quaternion".into(), array_index: 0,
            prop_type: Some(PropertyType::Int),
            prop_subtype: Some(PropertySubtype::Quaternion),
        }, &prefs);
        assert_eq!(fcu.flag & FCURVE_INT_VALUES, FCURVE_INT_VALUES);
        assert_eq!(fcu.color_mode, FCURVE_COLOR_AUTO_YRGB);
        assert_eq!(fcurve_flags_for_property_type(PropertyType::Boolean),
                   FCURVE_DISCRETE_VALUES | FCURVE_INT_VALUES);
    }

    #[test]
    fn insert_replace_needed_and_delete() {
        let prefs = UserPrefs::default();
        let settings = get_keyframe_settings(false, &prefs);
        let mut fcu = curve_with_keys();
        assert!(fcurve_frame_has_keyframe(Some(&fcu), 1.0));
        // Only-needed: value already on the curve at frame 6 (linear-ish).
        fcu.bezt.iter_mut().for_each(|k| k.ipo = BEZT_IPO_LIN);
        assert_eq!(insert_vert_fcurve(&mut fcu, (6.0, 5.0), &settings, INSERTKEY_NEEDED),
                   SingleKeyingResult::NoKeyNeeded);
        // Replace-only refuses a new frame.
        assert_eq!(insert_vert_fcurve(&mut fcu, (6.0, 5.0), &settings, INSERTKEY_REPLACE),
                   SingleKeyingResult::UnknownFailure);
        assert!(fcurve_delete_keyframe_at_time(&mut fcu, 11.0));
        assert!(!fcurve_delete_keyframe_at_time(&mut fcu, 11.0));
    }

    #[test]
    fn initialize_bezt_constrains_interpolation() {
        let settings = KeyframeSettings {
            keyframe_type: 0, handle: HD_AUTO_ANIM, interpolation: BEZT_IPO_BEZ,
        };
        assert_eq!(initialize_bezt((5.0, 2.0), &settings, FCURVE_DISCRETE_VALUES).ipo,
                   BEZT_IPO_CONST);
        assert_eq!(initialize_bezt((5.0, 2.0), &settings, FCURVE_INT_VALUES).ipo,
                   BEZT_IPO_LIN);
        let key = initialize_bezt((5.0, 2.0), &settings, 0);
        assert_eq!(key.vec, [[4.0, 2.0], [5.0, 2.0], [6.0, 2.0]]);
        assert_eq!(key.back, 1.70158);
    }

    #[test]
    fn bake_replaces_range() {
        let prefs = UserPrefs::default();
        let mut fcu = curve_with_keys();
        fcu.bezt.iter_mut().for_each(|k| k.ipo = BEZT_IPO_LIN);
        bake_fcurve(&mut fcu, (1, 11), 5.0, BakeCurveRemove::InRange, &prefs);
        let frames: Vec<f32> = fcu.bezt.iter().map(|k| k.frame()).collect();
        assert_eq!(frames, [1.0, 6.0, 11.0]);
        assert_eq!(fcu.bezt[1].value(), 5.0);
    }

    #[test]
    fn cycle_aware_insert_remaps_into_cycle() {
        let prefs = UserPrefs::default();
        let settings = get_keyframe_settings(false, &prefs);
        let mut fcu = curve_with_keys();
        fcu.cycle_type = CycleType::Perfect;
        // Frame 21 remaps to frame 11 (period 10), replacing its value and,
        // for a perfect cycle, the first key's value too.
        assert_eq!(insert_vert_fcurve(&mut fcu, (21.0, 7.0), &settings, INSERTKEY_CYCLE_AWARE),
                   SingleKeyingResult::Success);
        assert_eq!(fcu.bezt.len(), 2);
        assert_eq!(fcu.bezt[1].value(), 7.0);
        assert_eq!(fcu.bezt[0].value(), 7.0);
    }

    #[test]
    fn find_by_descriptor() {
        let fcu = curve_with_keys();
        let curves = vec![fcu];
        let descriptor = FCurveDescriptor {
            rna_path: "location".into(), array_index: 0,
            prop_type: None, prop_subtype: None,
        };
        assert!(fcurve_find(&curves, &descriptor).is_some());
        let missing = FCurveDescriptor { array_index: 1, ..descriptor };
        assert!(fcurve_find(&curves, &missing).is_none());
    }
}

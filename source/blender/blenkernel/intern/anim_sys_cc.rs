//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/anim_sys.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! The animation system evaluator: keying sets, RNA-path read/write with
//! type coercion, F-Curve/driver/action evaluation, and the NLA stack —
//! strip selection by time (extend modes, muted, influence), strip-time
//! mapping (scale/repeat/reverse), channel snapshots with blend/combine
//! modes and their exact inverses (for keyframe remapping), transition and
//! meta strips, tweak/action-track synthesis, domain flushing back to
//! properties, overrides, and time markers.
//! Omissions: RNA/depsgraph are a local property store ([`AnimTarget`]);
//! F-Curve evaluation is linear between keys and driver values are supplied
//! pre-evaluated; F-Modifiers are value/time transforms from a small enum
//! instead of the full modifier stack; .blend I/O is snapshot structs.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anim_sys.cc";
pub const ORIGINAL_LINES: u32 = 4014;
pub const STATUS: &str = "written-partial";

pub const FCURVE_MUTED: i32 = 1 << 4;
pub const AGRP_MUTED: i32 = 1 << 4;

pub const ADT_NLA_SOLO_TRACK: i32 = 1 << 0;
pub const ADT_NLA_EVAL_OFF: i32 = 1 << 1;
pub const ADT_NLA_EDIT_ON: i32 = 1 << 2;
pub const ADT_NLA_EDIT_NOMAP: i32 = 1 << 3;
pub const ADT_NLA_EVAL_UPPER_TRACKS: i32 = 1 << 5;

pub const NLASTRIP_MODE_REPLACE: i32 = 0;
pub const NLASTRIP_MODE_ADD: i32 = 1;
pub const NLASTRIP_MODE_SUBTRACT: i32 = 2;
pub const NLASTRIP_MODE_MULTIPLY: i32 = 3;
pub const NLASTRIP_MODE_COMBINE: i32 = 4;

pub const NLASTRIP_EXTEND_HOLD: i32 = 0;
pub const NLASTRIP_EXTEND_HOLD_FORWARD: i32 = 1;
pub const NLASTRIP_EXTEND_NOTHING: i32 = 2;

pub const NLASTRIP_FLAG_USR_INFLUENCE: i32 = 1 << 5;
pub const NLASTRIP_FLAG_USR_TIME: i32 = 1 << 6;
pub const NLASTRIP_FLAG_USR_TIME_CYCLIC: i32 = 1 << 7;
pub const NLASTRIP_FLAG_SYNC_LENGTH: i32 = 1 << 9;
pub const NLASTRIP_FLAG_REVERSE: i32 = 1 << 11;
pub const NLASTRIP_FLAG_MUTED: i32 = 1 << 12;
pub const NLASTRIP_FLAG_NO_TIME_MAP: i32 = 1 << 29;
pub const NLASTRIP_FLAG_EDIT_TOUCHED: u32 = 1 << 31;

pub const NLASTRIP_TYPE_CLIP: i32 = 0;
pub const NLASTRIP_TYPE_TRANSITION: i32 = 1;
pub const NLASTRIP_TYPE_META: i32 = 2;
pub const NLASTRIP_TYPE_SOUND: i32 = 3;

pub const NLATRACK_MUTED: i32 = 1 << 2;
pub const NLATRACK_SOLO: i32 = 1 << 3;
pub const NLATRACK_DISABLED: i32 = 1 << 10;

pub const NES_TIME_BEFORE: i32 = -1;
pub const NES_TIME_WITHIN: i32 = 0;
pub const NES_TIME_AFTER: i32 = 1;
pub const NES_TIME_TRANSITION_START: i32 = 2;
pub const NES_TIME_TRANSITION_END: i32 = 3;

fn is_eqf(a: f32, b: f32) -> bool {
    (a - b).abs() <= f32::EPSILON
}

/* ------------------------------------------------------------------ */
/* Keying sets                                                         */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KsPath {
    pub id_name: Option<String>,
    pub id_type: i32,
    pub group: String,
    pub rna_path: Option<String>,
    pub array_index: i32,
    pub flag: i32,
    pub groupmode: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyingSet {
    pub idname: String,
    pub name: String,
    pub flag: i32,
    pub keyingflag: i32,
    pub keyingoverride: i32,
    pub paths: Vec<KsPath>,
}

/// `BKE_keyingset_find_path`. Group matching is unimplemented upstream too.
pub fn keyingset_find_path<'a>(
    ks: &'a KeyingSet,
    id_name: &str,
    rna_path: &str,
    array_index: i32,
) -> Option<&'a KsPath> {
    ks.paths.iter().find(|ksp| {
        ksp.id_name.as_deref() == Some(id_name)
            && ksp.rna_path.as_deref() == Some(rna_path)
            && ksp.array_index == array_index
    })
}

fn uniquename(existing: &[String], base: &str) -> String {
    if !existing.iter().any(|name| name == base) {
        return base.to_owned();
    }
    let mut counter = 1;
    loop {
        let candidate = format!("{base}.{counter:03}");
        if !existing.iter().any(|name| name == &candidate) {
            return candidate;
        }
        counter += 1;
    }
}

/// `BKE_keyingset_add`: idname/name fall back to each other, then defaults;
/// both are made unique in the list.
pub fn keyingset_add(
    list: &mut Vec<KeyingSet>,
    idname: Option<&str>,
    name: Option<&str>,
    flag: i32,
    keyingflag: i32,
) -> usize {
    let mut ks = KeyingSet {
        idname: idname.or(name).unwrap_or("KeyingSet").to_owned(),
        name: name.or(idname).unwrap_or("Keying Set").to_owned(),
        flag,
        keyingflag,
        keyingoverride: keyingflag,
        paths: Vec::new(),
    };
    ks.idname = uniquename(
        &list.iter().map(|other| other.idname.clone()).collect::<Vec<_>>(),
        &ks.idname.clone(),
    );
    ks.name = uniquename(
        &list.iter().map(|other| other.name.clone()).collect::<Vec<_>>(),
        &ks.name.clone(),
    );
    list.push(ks);
    list.len() - 1
}

/// `BKE_keyingset_add_path`: refuses duplicates and missing ID/path.
pub fn keyingset_add_path(
    ks: &mut KeyingSet,
    id_name: Option<&str>,
    id_type: i32,
    group_name: Option<&str>,
    rna_path: Option<&str>,
    array_index: i32,
    flag: i32,
    groupmode: i32,
) -> Option<usize> {
    let rna_path = rna_path?;
    let id_name = id_name?;
    if keyingset_find_path(ks, id_name, rna_path, array_index).is_some() {
        return None;
    }
    ks.paths.push(KsPath {
        id_name: Some(id_name.to_owned()),
        id_type,
        group: group_name.unwrap_or("").to_owned(),
        rna_path: Some(rna_path.to_owned()),
        array_index,
        flag,
        groupmode,
    });
    Some(ks.paths.len() - 1)
}

pub fn keyingset_free_path(ks: &mut KeyingSet, index: usize) {
    if index < ks.paths.len() {
        ks.paths.remove(index);
    }
}

pub fn keyingsets_copy(list: &[KeyingSet]) -> Vec<KeyingSet> {
    list.to_vec()
}

/// ID names referenced by keying-set paths (`BKE_keyingsets_foreach_id`).
pub fn keyingsets_foreach_id(list: &[KeyingSet]) -> Vec<String> {
    list.iter()
        .flat_map(|ks| ks.paths.iter().filter_map(|ksp| ksp.id_name.clone()))
        .collect()
}

pub fn keyingset_free_paths(ks: &mut KeyingSet) {
    ks.paths.clear();
}

pub fn keyingsets_free(list: &mut Vec<KeyingSet>) {
    list.clear();
}

/* ------------------------------------------------------------------ */
/* Property store (RNA stand-in)                                       */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropType {
    Boolean,
    Int,
    Float,
    Enum,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropSubtype {
    None,
    Quaternion,
    AxisAngle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    pub path: String,
    pub kind: PropType,
    pub subtype: PropSubtype,
    pub proportional: bool,
    pub animateable: bool,
    pub values: Vec<f32>,
    pub defaults: Vec<f32>,
    pub clamp_min: f32,
    pub clamp_max: f32,
}

impl Property {
    pub fn float(path: impl Into<String>, values: Vec<f32>) -> Self {
        let defaults = values.clone();
        Self {
            path: path.into(),
            kind: PropType::Float,
            subtype: PropSubtype::None,
            proportional: false,
            animateable: true,
            values,
            defaults,
            clamp_min: f32::NEG_INFINITY,
            clamp_max: f32::INFINITY,
        }
    }

    pub fn is_array(&self) -> bool {
        self.values.len() > 1
    }
}

/// The animated ID's properties, keyed by RNA path.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimTarget {
    pub id_name: String,
    pub properties: HashMap<String, Property>,
}

impl AnimTarget {
    pub fn new(id_name: impl Into<String>) -> Self {
        Self { id_name: id_name.into(), properties: HashMap::new() }
    }

    pub fn add(&mut self, property: Property) {
        self.properties.insert(property.path.clone(), property);
    }

    pub fn get(&self, path: &str, index: usize) -> Option<f32> {
        self.properties.get(path)?.values.get(index).copied()
    }
}

/// Resolved RNA path (`PathResolvedRNA`): property path + index (-1 scalar).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedPath {
    pub path: String,
    pub prop_index: i32,
}

/// `BKE_animsys_rna_path_resolve`: property must exist, be animateable, and
/// the array index must be in range.
pub fn rna_path_resolve(
    target: &AnimTarget,
    rna_path: &str,
    array_index: i32,
) -> Option<ResolvedPath> {
    let prop = target.properties.get(rna_path)?;
    if !prop.animateable {
        return None;
    }
    let array_len = if prop.is_array() { prop.values.len() as i32 } else { 0 };
    if array_len > 0 && array_index >= array_len {
        return None;
    }
    Some(ResolvedPath {
        path: rna_path.to_owned(),
        prop_index: if array_len > 0 { array_index } else { -1 },
    })
}

/// `BKE_animsys_read_from_rna_path`.
pub fn read_from_rna_path(target: &AnimTarget, resolved: &ResolvedPath) -> Option<f32> {
    let prop = target.properties.get(&resolved.path)?;
    let index = if resolved.prop_index >= 0 { resolved.prop_index as usize } else { 0 };
    let value = *prop.values.get(index)?;
    match prop.kind {
        PropType::Boolean => Some(if value != 0.0 { 1.0 } else { 0.0 }),
        PropType::Int | PropType::Enum => Some(value.trunc()),
        PropType::Float => Some(value),
        PropType::Other => None,
    }
}

/// `BKE_animsys_write_to_rna_path`: coercion per type (bool threshold is
/// `> 1 - eps`), clamping for int/float, no-op when unchanged unless forced.
pub fn write_to_rna_path(
    target: &mut AnimTarget,
    resolved: &ResolvedPath,
    value: f32,
    force_write: bool,
) -> bool {
    if !force_write {
        match read_from_rna_path(target, resolved) {
            Some(old) if old == value => return true,
            None => return false,
            _ => {}
        }
    }
    let Some(prop) = target.properties.get_mut(&resolved.path) else { return false };
    let index = if resolved.prop_index >= 0 { resolved.prop_index as usize } else { 0 };
    if index >= prop.values.len() {
        return false;
    }
    let coerced = match prop.kind {
        PropType::Boolean => {
            if value > 1.0 - f32::EPSILON {
                1.0
            } else {
                0.0
            }
        }
        PropType::Int => (value.trunc()).clamp(prop.clamp_min, prop.clamp_max),
        PropType::Float => value.clamp(prop.clamp_min, prop.clamp_max),
        PropType::Enum => value.trunc(),
        PropType::Other => return false,
    };
    prop.values[index] = coerced;
    true
}

/* ------------------------------------------------------------------ */
/* F-Curves, actions, drivers                                          */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelDriver {
    pub invalid: bool,
    /// Pre-evaluated driver result (expression evaluation is out of scope).
    pub value: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i32,
    pub group_flag: i32,
    pub keys: Vec<(f32, f32)>,
    pub driver: Option<ChannelDriver>,
}

impl FCurve {
    pub fn new(rna_path: impl Into<String>, array_index: i32, keys: Vec<(f32, f32)>) -> Self {
        Self {
            rna_path: rna_path.into(),
            array_index,
            flag: 0,
            group_flag: 0,
            keys,
            driver: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.driver.is_none()
    }

    pub fn evaluate(&self, frame: f32) -> f32 {
        if let Some(driver) = &self.driver {
            return driver.value;
        }
        let Some(&(first_frame, first_value)) = self.keys.first() else { return 0.0 };
        if frame <= first_frame {
            return first_value;
        }
        for pair in self.keys.windows(2) {
            let ((fa, va), (fb, vb)) = (pair[0], pair[1]);
            if frame <= fb {
                return if fb == fa { vb } else { va + (vb - va) * (frame - fa) / (fb - fa) };
            }
        }
        self.keys.last().map_or(0.0, |&(_, value)| value)
    }
}

/// `is_fcurve_evaluatable`.
pub fn is_fcurve_evaluatable(fcu: &FCurve) -> bool {
    fcu.flag & FCURVE_MUTED == 0 && fcu.group_flag & AGRP_MUTED == 0 && !fcu.is_empty()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub name: String,
    /// Slot handle -> curves.
    pub slots: HashMap<i32, Vec<FCurve>>,
}

impl Action {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), slots: HashMap::new() }
    }

    pub fn fcurves_for_slot(&self, handle: i32) -> &[FCurve] {
        self.slots.get(&handle).map_or(&[], Vec::as_slice)
    }

    pub fn frame_range_of_keys(&self) -> (f32, f32) {
        let mut range: Option<(f32, f32)> = None;
        for curves in self.slots.values() {
            for fcu in curves {
                for &(frame, _) in &fcu.keys {
                    range = Some(match range {
                        None => (frame, frame),
                        Some((lo, hi)) => (lo.min(frame), hi.max(frame)),
                    });
                }
            }
        }
        range.unwrap_or((0.0, 0.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationEvalContext {
    pub eval_time: f32,
    pub depsgraph_active: bool,
}

impl AnimationEvalContext {
    pub fn construct(eval_time: f32) -> Self {
        Self { eval_time, depsgraph_active: false }
    }

    pub fn construct_at(&self, eval_time: f32) -> Self {
        Self { eval_time, depsgraph_active: self.depsgraph_active }
    }
}

/// `animsys_evaluate_fcurves`.
pub fn evaluate_fcurves(target: &mut AnimTarget, fcurves: &[FCurve], eval_time: f32) {
    for fcu in fcurves {
        if !is_fcurve_evaluatable(fcu) {
            continue;
        }
        if let Some(resolved) = rna_path_resolve(target, &fcu.rna_path, fcu.array_index) {
            let value = fcu.evaluate(eval_time);
            write_to_rna_path(target, &resolved, value, false);
        }
    }
}

/// `animsys_evaluate_action` / `_group` (group = pre-filtered curves).
pub fn evaluate_action(
    target: &mut AnimTarget,
    action: &Action,
    slot_handle: i32,
    eval_time: f32,
) {
    evaluate_fcurves(target, action.fcurves_for_slot(slot_handle), eval_time);
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimOverride {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NlaStrip {
    pub name: String,
    pub strip_type: i32,
    pub blendmode: i32,
    pub extendmode: i32,
    pub flag: u32,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub repeat: f32,
    pub scale: f32,
    pub influence: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub strip_time: f32,
    pub action: Option<Action>,
    pub action_slot_handle: i32,
    /// Meta sub-strips, or transition neighbours are by list position.
    pub strips: Vec<NlaStrip>,
    /// Control F-Curves for `influence` / `strip_time` user control.
    pub fcurves: Vec<FCurve>,
    pub modifiers: Vec<FModifier>,
}

impl Default for NlaStrip {
    fn default() -> Self {
        Self {
            name: String::new(),
            strip_type: NLASTRIP_TYPE_CLIP,
            blendmode: NLASTRIP_MODE_REPLACE,
            extendmode: NLASTRIP_EXTEND_HOLD,
            flag: 0,
            start: 0.0,
            end: 0.0,
            actstart: 0.0,
            actend: 0.0,
            repeat: 1.0,
            scale: 1.0,
            influence: 1.0,
            blendin: 0.0,
            blendout: 0.0,
            strip_time: 0.0,
            action: None,
            action_slot_handle: 0,
            strips: Vec::new(),
            fcurves: Vec::new(),
            modifiers: Vec::new(),
        }
    }
}

impl NlaStrip {
    pub fn clip(name: impl Into<String>, start: f32, end: f32, action: Action) -> Self {
        let (actstart, actend) = action.frame_range_of_keys();
        let action_slot_handle = action.slots.keys().next().copied().unwrap_or(0);
        Self {
            name: name.into(),
            start,
            end,
            actstart,
            actend,
            action: Some(action),
            action_slot_handle,
            ..Self::default()
        }
    }

    fn clip_length_nonzero(&self) -> f32 {
        let length = self.actend - self.actstart;
        if is_eqf(length, 0.0) {
            1.0
        } else {
            length
        }
    }
}

/// Small stand-in for the F-Modifier stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FModifier {
    /// Add a constant to values.
    AddValue(f32),
    /// Multiply values.
    ScaleValue(f32),
    /// Shift evaluation time.
    ShiftTime(f32),
}

fn modifiers_time(modifiers: &[FModifier], eval_time: f32) -> f32 {
    modifiers.iter().fold(eval_time, |time, modifier| match modifier {
        FModifier::ShiftTime(shift) => time + shift,
        _ => time,
    })
}

fn modifiers_value(modifiers: &[FModifier], mut value: f32) -> f32 {
    for modifier in modifiers {
        match modifier {
            FModifier::AddValue(add) => value += add,
            FModifier::ScaleValue(scale) => value *= scale,
            FModifier::ShiftTime(_) => {}
        }
    }
    value
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NlaTrack {
    pub name: String,
    pub flag: i32,
    pub index: i32,
    pub strips: Vec<NlaStrip>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnimData {
    pub action: Option<Action>,
    pub slot_handle: i32,
    pub tmpact: Option<Action>,
    pub tmp_slot_handle: i32,
    pub drivers: Vec<FCurve>,
    pub driver_array_built: bool,
    pub nla_tracks: Vec<NlaTrack>,
    pub overrides: Vec<AnimOverride>,
    pub flag: i32,
    pub act_influence: f32,
    pub act_blendmode: i32,
    pub act_extendmode: i32,
    /// Tweaked track/strip indices when in NLA edit mode.
    pub act_track_index: Option<usize>,
    pub actstrip_index: Option<usize>,
}

impl Default for AnimData {
    fn default() -> Self {
        Self {
            action: None,
            slot_handle: 0,
            tmpact: None,
            tmp_slot_handle: 0,
            drivers: Vec::new(),
            driver_array_built: false,
            nla_tracks: Vec::new(),
            overrides: Vec::new(),
            flag: 0,
            act_influence: 1.0,
            act_blendmode: NLASTRIP_MODE_REPLACE,
            act_extendmode: NLASTRIP_EXTEND_HOLD,
            act_track_index: None,
            actstrip_index: None,
        }
    }
}

/// `animsys_evaluate_drivers`: muted/invalid drivers skipped; a driver whose
/// path no longer resolves is marked invalid.
pub fn evaluate_drivers(target: &mut AnimTarget, adt: &mut AnimData, eval_time: f32) {
    for fcu in &mut adt.drivers {
        if fcu.flag & FCURVE_MUTED != 0 {
            continue;
        }
        let Some(driver) = &fcu.driver else { continue };
        if driver.invalid {
            continue;
        }
        let ok = match rna_path_resolve(target, &fcu.rna_path, fcu.array_index) {
            Some(resolved) => {
                let value = fcu.evaluate(eval_time);
                write_to_rna_path(target, &resolved, value, false)
            }
            None => false,
        };
        if !ok {
            if let Some(driver) = &mut fcu.driver {
                driver.invalid = true;
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Strip time and influence                                            */
/* ------------------------------------------------------------------ */

/// `nlastrip_get_influence` (blendin/out normalized to positive in place).
pub fn nlastrip_get_influence(strip: &mut NlaStrip, cframe: f32) -> f32 {
    strip.blendin = strip.blendin.abs();
    strip.blendout = strip.blendout.abs();
    if !is_eqf(strip.blendin, 0.0) && cframe <= strip.start + strip.blendin {
        return (cframe - strip.start).abs() / strip.blendin;
    }
    if !is_eqf(strip.blendout, 0.0) && cframe >= strip.end - strip.blendout {
        return (strip.end - cframe).abs() / strip.blendout;
    }
    1.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NlaTimeConvert {
    Eval,
    Map,
    Unmap,
}

/// `nlastrip_get_frame` (action-clip and transition/meta mapping).
pub fn nlastrip_get_frame(strip: &mut NlaStrip, cframe: f32, mode: NlaTimeConvert) -> f32 {
    match strip.strip_type {
        NLASTRIP_TYPE_META | NLASTRIP_TYPE_TRANSITION => {
            let length = strip.end - strip.start;
            if strip.flag & NLASTRIP_FLAG_REVERSE as u32 != 0 {
                if mode == NlaTimeConvert::Map {
                    strip.end - length * cframe
                } else {
                    (strip.end - cframe) / length
                }
            } else if mode == NlaTimeConvert::Map {
                length * cframe + strip.start
            } else {
                (cframe - strip.start) / length
            }
        }
        _ => {
            if is_eqf(strip.repeat, 0.0) {
                strip.repeat = 1.0;
            }
            if is_eqf(strip.scale, 0.0) {
                strip.scale = 1.0;
            }
            let scale = strip.scale.abs();
            let actlength = strip.clip_length_nonzero();
            if strip.flag & NLASTRIP_FLAG_REVERSE as u32 != 0 {
                match mode {
                    NlaTimeConvert::Map => strip.end - scale * (cframe - strip.actstart),
                    NlaTimeConvert::Unmap => {
                        (strip.end + (strip.actstart * scale - cframe)) / scale
                    }
                    NlaTimeConvert::Eval => {
                        if is_eqf(cframe, strip.end)
                            && is_eqf(strip.repeat, strip.repeat.floor())
                        {
                            return strip.actstart;
                        }
                        strip.actend
                            - ((cframe - strip.start) % (actlength * scale)) / scale
                    }
                }
            } else {
                match mode {
                    NlaTimeConvert::Map => strip.start + scale * (cframe - strip.actstart),
                    NlaTimeConvert::Unmap => strip.actstart + (cframe - strip.start) / scale,
                    NlaTimeConvert::Eval => {
                        if is_eqf(cframe, strip.end)
                            && is_eqf(strip.repeat, strip.repeat.floor())
                        {
                            return strip.actend;
                        }
                        strip.actstart
                            + ((cframe - strip.start) % (actlength * scale)) / scale
                    }
                }
            }
        }
    }
}

/// `nlastrip_evaluate_controls`: control F-Curves first, then analytic
/// influence/time unless user-controlled; cyclic user time wraps.
pub fn nlastrip_evaluate_controls(strip: &mut NlaStrip, eval_time: f32) {
    if !strip.fcurves.is_empty() {
        let mut control_target = AnimTarget::new("");
        control_target.add(Property::float("influence", vec![strip.influence]));
        control_target.add(Property::float("strip_time", vec![strip.strip_time]));
        let fcurves = strip.fcurves.clone();
        evaluate_fcurves(&mut control_target, &fcurves, eval_time);
        strip.influence = control_target.get("influence", 0).unwrap_or(strip.influence);
        strip.strip_time = control_target.get("strip_time", 0).unwrap_or(strip.strip_time);
    }
    if strip.flag & NLASTRIP_FLAG_USR_INFLUENCE as u32 == 0 {
        strip.influence = nlastrip_get_influence(strip, eval_time);
    }
    if strip.flag & NLASTRIP_FLAG_NO_TIME_MAP as u32 != 0 {
        strip.strip_time = eval_time;
        return;
    }
    if strip.flag & NLASTRIP_FLAG_USR_TIME as u32 == 0 {
        strip.strip_time = nlastrip_get_frame(strip, eval_time, NlaTimeConvert::Eval);
    }
    if strip.flag & NLASTRIP_FLAG_USR_TIME as u32 != 0
        && strip.flag & NLASTRIP_FLAG_USR_TIME_CYCLIC as u32 != 0
    {
        strip.strip_time =
            (strip.strip_time - strip.actstart) % (strip.actend - strip.actstart);
    }
}

/* ------------------------------------------------------------------ */
/* Channel snapshots and blending                                      */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixMode {
    Add,
    Multiply,
    Quaternion,
    AxisAngle,
}

/// `nlaevalchan_detect_mix_mode`.
pub fn detect_mix_mode(prop: &Property) -> MixMode {
    if prop.subtype == PropSubtype::Quaternion && prop.values.len() == 4 {
        MixMode::Quaternion
    } else if prop.subtype == PropSubtype::AxisAngle && prop.values.len() == 4 {
        MixMode::AxisAngle
    } else if prop.proportional {
        MixMode::Multiply
    } else {
        MixMode::Add
    }
}

/// Default/base values for a channel (`nlaevalchan_get_default_values`):
/// unit quaternion, zero axis-angle, property defaults otherwise, with
/// multiplicative zeros promoted to 1.
pub fn channel_default_values(prop: &Property, mix_mode: MixMode) -> Vec<f32> {
    let mut values = match mix_mode {
        MixMode::Quaternion => vec![1.0, 0.0, 0.0, 0.0],
        MixMode::AxisAngle => vec![0.0; 4],
        _ => prop.defaults.clone(),
    };
    if mix_mode == MixMode::Multiply {
        for value in &mut values {
            if *value == 0.0 {
                *value = 1.0;
            }
        }
    }
    values
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelSnapshot {
    pub values: Vec<f32>,
    pub base_values: Vec<f32>,
    pub blend_domain: Vec<bool>,
    pub remap_domain: Vec<bool>,
    pub mix_mode: MixMode,
}

impl ChannelSnapshot {
    fn from_property(prop: &Property) -> Self {
        let mix_mode = detect_mix_mode(prop);
        let base_values = channel_default_values(prop, mix_mode);
        let length = base_values.len();
        Self {
            values: base_values.clone(),
            base_values,
            blend_domain: vec![false; length],
            remap_domain: vec![true; length],
            mix_mode,
        }
    }
}

/// Snapshot of all channels touched during NLA evaluation, keyed by path.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub channels: HashMap<String, ChannelSnapshot>,
    /// Paths in the NLA domain (reset to base when untouched by strips).
    pub domain: HashSet<String>,
}

impl Snapshot {
    fn ensure_channel(&mut self, target: &AnimTarget, path: &str) -> Option<&mut ChannelSnapshot> {
        if !self.channels.contains_key(path) {
            let prop = target.properties.get(path)?;
            self.channels.insert(path.to_owned(), ChannelSnapshot::from_property(prop));
        }
        self.channels.get_mut(path)
    }
}

/// `nla_blend_value`.
pub fn nla_blend_value(blendmode: i32, lower: f32, strip: f32, influence: f32) -> f32 {
    if is_eqf(influence, 0.0) {
        return lower;
    }
    match blendmode {
        NLASTRIP_MODE_ADD => lower + strip * influence,
        NLASTRIP_MODE_SUBTRACT => lower - strip * influence,
        NLASTRIP_MODE_MULTIPLY => influence * (lower * strip) + (1.0 - influence) * lower,
        // Combine falls through to replace upstream (asserted in debug).
        _ => lower * (1.0 - influence) + strip * influence,
    }
}

/// `nla_combine_value`.
pub fn nla_combine_value(
    mix_mode: MixMode,
    base: f32,
    lower: f32,
    strip: f32,
    influence: f32,
) -> f32 {
    if is_eqf(influence, 0.0) {
        return lower;
    }
    match mix_mode {
        MixMode::Add | MixMode::AxisAngle => lower + (strip - base) * influence,
        MixMode::Multiply => {
            let base = if is_eqf(base, 0.0) { 1.0 } else { base };
            lower * (strip / base).powf(influence)
        }
        MixMode::Quaternion => lower,
    }
}

/// `nla_blend_get_inverted_lower_value`.
pub fn nla_blend_get_inverted_lower_value(
    blendmode: i32,
    strip: f32,
    blended: f32,
    influence: f32,
) -> Option<f32> {
    if is_eqf(influence, 0.0) {
        return Some(blended);
    }
    match blendmode {
        NLASTRIP_MODE_ADD => Some(blended - strip * influence),
        NLASTRIP_MODE_SUBTRACT => Some(blended + strip * influence),
        NLASTRIP_MODE_MULTIPLY => {
            let denominator = influence * strip + (1.0 - influence);
            if is_eqf(denominator, 0.0) {
                if is_eqf(blended, 0.0) {
                    Some(1.0)
                } else {
                    None
                }
            } else {
                Some(blended / denominator)
            }
        }
        NLASTRIP_MODE_COMBINE => None,
        _ => {
            if is_eqf(influence, 1.0) {
                None
            } else {
                Some((blended - strip * influence) / (1.0 - influence))
            }
        }
    }
}

/// `nla_combine_get_inverted_lower_value`.
pub fn nla_combine_get_inverted_lower_value(
    mix_mode: MixMode,
    base: f32,
    strip: f32,
    blended: f32,
    influence: f32,
) -> Option<f32> {
    if is_eqf(influence, 0.0) {
        return Some(blended);
    }
    match mix_mode {
        MixMode::Add | MixMode::AxisAngle => Some(blended - (strip - base) * influence),
        MixMode::Multiply => {
            if is_eqf(strip, 0.0) {
                if is_eqf(blended, 0.0) {
                    Some(1.0)
                } else {
                    None
                }
            } else {
                let base = if is_eqf(base, 0.0) { 1.0 } else { base };
                Some(blended / (strip / base).powf(influence))
            }
        }
        MixMode::Quaternion => None,
    }
}

/// `nla_blend_get_inverted_strip_value`.
pub fn nla_blend_get_inverted_strip_value(
    blendmode: i32,
    lower: f32,
    blended: f32,
    influence: f32,
) -> Option<f32> {
    if is_eqf(influence, 0.0) {
        return None;
    }
    match blendmode {
        NLASTRIP_MODE_ADD => Some((blended - lower) / influence),
        NLASTRIP_MODE_SUBTRACT => Some((lower - blended) / influence),
        NLASTRIP_MODE_MULTIPLY => {
            if is_eqf(lower, 0.0) {
                if is_eqf(blended, 0.0) {
                    Some(1.0)
                } else {
                    None
                }
            } else {
                Some((blended - lower + influence * lower) / (influence * lower))
            }
        }
        _ => Some((blended - lower * (1.0 - influence)) / influence),
    }
}

/// `nla_combine_get_inverted_strip_value`.
pub fn nla_combine_get_inverted_strip_value(
    mix_mode: MixMode,
    base: f32,
    lower: f32,
    blended: f32,
    influence: f32,
) -> Option<f32> {
    if is_eqf(influence, 0.0) {
        return None;
    }
    match mix_mode {
        MixMode::Add | MixMode::AxisAngle => Some(base + (blended - lower) / influence),
        MixMode::Multiply => {
            let base = if is_eqf(base, 0.0) { 1.0 } else { base };
            if is_eqf(lower, 0.0) {
                if is_eqf(blended, 0.0) {
                    Some(base)
                } else {
                    None
                }
            } else {
                Some(base * (blended / lower).powf(1.0 / influence))
            }
        }
        MixMode::Quaternion => None,
    }
}

fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    }
}

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

fn quat_pow(q: [f32; 4], exponent: f32) -> [f32; 4] {
    let q = quat_normalize(q);
    let angle = 2.0 * q[0].clamp(-1.0, 1.0).acos();
    let half_sin = (angle / 2.0).sin();
    if half_sin.abs() < 1e-8 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let new_half = angle * exponent / 2.0;
    let scale = new_half.sin() / half_sin;
    quat_normalize([new_half.cos(), q[1] * scale, q[2] * scale, q[3] * scale])
}

fn quat_invert_normalized(q: [f32; 4]) -> [f32; 4] {
    let q = quat_normalize(q);
    [q[0], -q[1], -q[2], -q[3]]
}

/// `nla_combine_quaternion`: `lower @ strip^influence`.
pub fn nla_combine_quaternion(lower: [f32; 4], strip: [f32; 4], influence: f32) -> [f32; 4] {
    quat_mul(quat_normalize(lower), quat_pow(strip, influence))
}

pub fn nla_combine_quaternion_inverted_lower(
    strip: [f32; 4],
    blended: [f32; 4],
    influence: f32,
) -> [f32; 4] {
    if is_eqf(influence, 0.0) {
        return quat_normalize(blended);
    }
    quat_mul(
        quat_normalize(blended),
        quat_invert_normalized(quat_pow(strip, influence)),
    )
}

pub fn nla_combine_quaternion_inverted_strip(
    lower: [f32; 4],
    blended: [f32; 4],
    influence: f32,
) -> Option<[f32; 4]> {
    if is_eqf(influence, 0.0) {
        return None;
    }
    let relative = quat_mul(quat_invert_normalized(lower), quat_normalize(blended));
    Some(quat_pow(relative, 1.0 / influence))
}

/// Blend `upper` into `lower` in place (`nlasnapshot_blend`), honouring the
/// upper snapshot's blend domain; combine mode uses per-channel mix modes.
pub fn snapshot_blend(
    lower: &mut Snapshot,
    upper: &Snapshot,
    blendmode: i32,
    influence: f32,
    target: &AnimTarget,
) {
    for (path, upper_channel) in &upper.channels {
        let Some(lower_channel) = lower.ensure_channel(target, path) else { continue };
        if blendmode == NLASTRIP_MODE_COMBINE
            && upper_channel.mix_mode == MixMode::Quaternion
            && upper_channel.values.len() == 4
            && upper_channel.blend_domain.iter().any(|&on| on)
        {
            let lower_q: [f32; 4] = lower_channel.values.clone().try_into().unwrap_or([1.0, 0.0, 0.0, 0.0]);
            let upper_q: [f32; 4] = upper_channel.values.clone().try_into().unwrap_or([1.0, 0.0, 0.0, 0.0]);
            lower_channel.values = nla_combine_quaternion(lower_q, upper_q, influence).to_vec();
            lower_channel.blend_domain = vec![true; 4];
            continue;
        }
        for index in 0..upper_channel.values.len() {
            if !upper_channel.blend_domain.get(index).copied().unwrap_or(false) {
                continue;
            }
            if index >= lower_channel.values.len() {
                continue;
            }
            lower_channel.values[index] = if blendmode == NLASTRIP_MODE_COMBINE {
                nla_combine_value(
                    upper_channel.mix_mode,
                    upper_channel.base_values[index],
                    lower_channel.values[index],
                    upper_channel.values[index],
                    influence,
                )
            } else {
                nla_blend_value(
                    blendmode,
                    lower_channel.values[index],
                    upper_channel.values[index],
                    influence,
                )
            };
            lower_channel.blend_domain[index] = true;
        }
    }
}

/// Invert a blend: given the blended snapshot and the upper strip's, recover
/// the lower values (`nlasnapshot_blend_get_inverted_lower_snapshot`).
/// Non-remappable values clear their remap-domain bit.
pub fn snapshot_blend_inverted_lower(
    blended: &mut Snapshot,
    upper: &Snapshot,
    blendmode: i32,
    influence: f32,
    target: &AnimTarget,
) {
    for (path, upper_channel) in &upper.channels {
        let Some(channel) = blended.ensure_channel(target, path) else { continue };
        if blendmode == NLASTRIP_MODE_COMBINE
            && upper_channel.mix_mode == MixMode::Quaternion
            && upper_channel.values.len() == 4
            && upper_channel.blend_domain.iter().any(|&on| on)
        {
            let blended_q: [f32; 4] = channel.values.clone().try_into().unwrap_or([1.0, 0.0, 0.0, 0.0]);
            let upper_q: [f32; 4] = upper_channel.values.clone().try_into().unwrap_or([1.0, 0.0, 0.0, 0.0]);
            channel.values =
                nla_combine_quaternion_inverted_lower(upper_q, blended_q, influence).to_vec();
            continue;
        }
        for index in 0..upper_channel.values.len() {
            if !upper_channel.blend_domain.get(index).copied().unwrap_or(false)
                || index >= channel.values.len()
            {
                continue;
            }
            let inverted = if blendmode == NLASTRIP_MODE_COMBINE {
                nla_combine_get_inverted_lower_value(
                    upper_channel.mix_mode,
                    upper_channel.base_values[index],
                    upper_channel.values[index],
                    channel.values[index],
                    influence,
                )
            } else {
                nla_blend_get_inverted_lower_value(
                    blendmode,
                    upper_channel.values[index],
                    channel.values[index],
                    influence,
                )
            };
            match inverted {
                Some(value) => channel.values[index] = value,
                None => channel.remap_domain[index] = false,
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Strip selection and evaluation                                      */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, PartialEq)]
pub struct EvalStrip {
    pub strip_index: usize,
    pub strip_mode: i32,
    pub track_index: i32,
    pub strip_time: f32,
}

/// `nlastrips_ctime_get_strip`: pick the strip active at `ctime` honouring
/// extend modes, evaluate its controls, and reject muted/zero-influence/
/// action-less clips and neighbour-less transitions. Mutates the chosen
/// strip's influence/strip_time like upstream.
pub fn nlastrips_ctime_get_strip(
    strips: &mut [NlaStrip],
    track_index: i32,
    ctime: f32,
) -> Option<EvalStrip> {
    let mut chosen: Option<usize> = None;
    let mut side = NES_TIME_WITHIN;
    for index in 0..strips.len() {
        let strip = &strips[index];
        let mut in_range = ctime >= strip.start && ctime <= strip.end;
        if strip.flag & NLASTRIP_FLAG_NO_TIME_MAP as u32 != 0 {
            in_range = match strip.extendmode {
                NLASTRIP_EXTEND_HOLD => true,
                NLASTRIP_EXTEND_HOLD_FORWARD => ctime >= strip.start,
                _ => in_range,
            };
        }
        if in_range {
            chosen = Some(index);
            side = NES_TIME_WITHIN;
            break;
        }
        if ctime < strip.start {
            if index == 0 {
                if strip.extendmode == NLASTRIP_EXTEND_HOLD {
                    chosen = Some(index);
                }
                side = NES_TIME_BEFORE;
            } else {
                if strips[index - 1].extendmode != NLASTRIP_EXTEND_NOTHING {
                    chosen = Some(index - 1);
                }
                side = NES_TIME_AFTER;
            }
            break;
        }
        if ctime > strip.end && index == strips.len() - 1 {
            if strip.extendmode != NLASTRIP_EXTEND_NOTHING {
                chosen = Some(index);
            }
            side = NES_TIME_AFTER;
            break;
        }
    }
    let index = chosen?;
    if strips[index].flag & NLASTRIP_FLAG_MUTED as u32 != 0 {
        return None;
    }
    let clamped_time = match side {
        NES_TIME_BEFORE => strips[index].start,
        NES_TIME_AFTER => strips[index].end,
        _ => ctime,
    };
    nlastrip_evaluate_controls(&mut strips[index], clamped_time);
    if strips[index].influence <= 0.0 {
        return None;
    }
    match strips[index].strip_type {
        NLASTRIP_TYPE_CLIP => {
            if strips[index].action.is_none() {
                return None;
            }
        }
        NLASTRIP_TYPE_TRANSITION => {
            if index == 0 || index + 1 >= strips.len() {
                return None;
            }
            let (start, end) = (strips[index].start, strips[index].end);
            nlastrip_evaluate_controls(&mut strips[index - 1], start);
            nlastrip_evaluate_controls(&mut strips[index + 1], end);
        }
        _ => {}
    }
    Some(EvalStrip {
        strip_index: index,
        strip_mode: side,
        track_index,
        strip_time: strips[index].strip_time,
    })
}

/// `nlasnapshot_from_action`: evaluate an action's curves into a snapshot.
pub fn snapshot_from_action(
    target: &AnimTarget,
    action: &Action,
    slot_handle: i32,
    modifiers: &[FModifier],
    eval_time: f32,
    snapshot: &mut Snapshot,
) {
    let modified_time = modifiers_time(modifiers, eval_time);
    for fcu in action.fcurves_for_slot(slot_handle) {
        if !is_fcurve_evaluatable(fcu) {
            continue;
        }
        let Some(prop) = target.properties.get(&fcu.rna_path) else { continue };
        if !prop.animateable {
            continue;
        }
        let length = prop.values.len();
        let index = if prop.is_array() {
            if fcu.array_index < 0 || fcu.array_index as usize >= length {
                continue;
            }
            fcu.array_index as usize
        } else {
            0
        };
        let Some(channel) = snapshot.ensure_channel(target, &fcu.rna_path) else { continue };
        let value = modifiers_value(modifiers, fcu.evaluate(modified_time));
        if index < channel.values.len() {
            channel.values[index] = value;
        }
        if channel.mix_mode == MixMode::Quaternion {
            channel.blend_domain = vec![true; channel.values.len()];
        } else if index < channel.blend_domain.len() {
            channel.blend_domain[index] = true;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripEvalMode {
    Blend,
    BlendInvertedLower,
    NoBlend,
}

/// `nlastrip_evaluate` for one strip in a track list (neighbours by index),
/// with the recursion guard flag.
pub fn nlastrip_evaluate(
    mode: StripEvalMode,
    target: &AnimTarget,
    strips: &mut [NlaStrip],
    eval_strip: &EvalStrip,
    parent_modifiers: &[FModifier],
    snapshot: &mut Snapshot,
    eval_time: f32,
) {
    let index = eval_strip.strip_index;
    if index >= strips.len() {
        return;
    }
    if strips[index].flag & NLASTRIP_FLAG_EDIT_TOUCHED != 0 {
        return;
    }
    strips[index].flag |= NLASTRIP_FLAG_EDIT_TOUCHED;
    let strip = strips[index].clone();
    let mut modifiers = strip.modifiers.clone();
    modifiers.extend_from_slice(parent_modifiers);

    match strip.strip_type {
        NLASTRIP_TYPE_CLIP => {
            if let Some(action) = &strip.action {
                match mode {
                    StripEvalMode::Blend => {
                        let mut strip_snapshot = Snapshot::default();
                        snapshot_from_action(
                            target,
                            action,
                            strip.action_slot_handle,
                            &modifiers,
                            strip.strip_time,
                            &mut strip_snapshot,
                        );
                        snapshot_blend(
                            snapshot,
                            &strip_snapshot,
                            strip.blendmode,
                            strip.influence,
                            target,
                        );
                    }
                    StripEvalMode::BlendInvertedLower => {
                        let mut strip_snapshot = Snapshot::default();
                        snapshot_from_action(
                            target,
                            action,
                            strip.action_slot_handle,
                            &modifiers,
                            strip.strip_time,
                            &mut strip_snapshot,
                        );
                        snapshot_blend_inverted_lower(
                            snapshot,
                            &strip_snapshot,
                            strip.blendmode,
                            strip.influence,
                            target,
                        );
                    }
                    StripEvalMode::NoBlend => {
                        snapshot_from_action(
                            target,
                            action,
                            strip.action_slot_handle,
                            &modifiers,
                            strip.strip_time,
                            snapshot,
                        );
                    }
                }
            }
        }
        NLASTRIP_TYPE_TRANSITION => {
            if index > 0 && index + 1 < strips.len() {
                let (first, second) = if strip.flag & NLASTRIP_FLAG_REVERSE as u32 != 0 {
                    (index + 1, index - 1)
                } else {
                    (index - 1, index + 1)
                };
                match mode {
                    StripEvalMode::Blend => {
                        let mut snapshot1 = snapshot.clone();
                        let first_eval = EvalStrip {
                            strip_index: first,
                            strip_mode: NES_TIME_TRANSITION_START,
                            track_index: eval_strip.track_index,
                            strip_time: strips[first].strip_time,
                        };
                        nlastrip_evaluate(
                            mode,
                            target,
                            strips,
                            &first_eval,
                            &modifiers,
                            &mut snapshot1,
                            eval_time,
                        );
                        let mut snapshot2 = snapshot.clone();
                        let second_eval = EvalStrip {
                            strip_index: second,
                            strip_mode: NES_TIME_TRANSITION_END,
                            track_index: eval_strip.track_index,
                            strip_time: strips[second].strip_time,
                        };
                        nlastrip_evaluate(
                            mode,
                            target,
                            strips,
                            &second_eval,
                            &modifiers,
                            &mut snapshot2,
                            eval_time,
                        );
                        // All channels of the second snapshot blend.
                        for channel in snapshot2.channels.values_mut() {
                            channel.blend_domain = vec![true; channel.values.len()];
                        }
                        *snapshot = snapshot1;
                        snapshot_blend(
                            snapshot,
                            &snapshot2,
                            NLASTRIP_MODE_REPLACE,
                            strip.strip_time,
                            target,
                        );
                    }
                    StripEvalMode::BlendInvertedLower => {
                        // Remapping through a transition is unsupported: mark
                        // affected values non-remappable.
                        for neighbour in [first, second] {
                            let mut neighbour_snapshot = Snapshot::default();
                            let neighbour_eval = EvalStrip {
                                strip_index: neighbour,
                                strip_mode: NES_TIME_WITHIN,
                                track_index: eval_strip.track_index,
                                strip_time: strips[neighbour].strip_time,
                            };
                            nlastrip_evaluate(
                                StripEvalMode::NoBlend,
                                target,
                                strips,
                                &neighbour_eval,
                                &modifiers,
                                &mut neighbour_snapshot,
                                eval_time,
                            );
                            for (path, channel) in &neighbour_snapshot.channels {
                                if let Some(output) = snapshot.ensure_channel(target, path) {
                                    for i in 0..channel.values.len() {
                                        if channel.blend_domain.get(i).copied().unwrap_or(false)
                                            && i < output.remap_domain.len()
                                        {
                                            output.remap_domain[i] = false;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    StripEvalMode::NoBlend => {
                        debug_assert!(false, "transitions do not reference transitions");
                    }
                }
            }
        }
        NLASTRIP_TYPE_META => {
            let child_time = strip.strip_time * (strip.end - strip.start) + strip.start;
            let mut children = strip.strips.clone();
            if let Some(child_eval) = nlastrips_ctime_get_strip(&mut children, -1, child_time) {
                nlastrip_evaluate(
                    mode,
                    target,
                    &mut children,
                    &child_eval,
                    &modifiers,
                    snapshot,
                    child_time,
                );
            }
        }
        _ => {}
    }
    strips[index].flag &= !NLASTRIP_FLAG_EDIT_TOUCHED;
}

/// Collect the NLA domain: every channel any enabled strip/action touches
/// (`animsys_evaluate_nla_domain`).
fn nla_domain(target: &AnimTarget, adt: &AnimData, snapshot: &mut Snapshot) {
    fn domain_action(
        target: &AnimTarget,
        action: &Action,
        slot: i32,
        snapshot: &mut Snapshot,
        touched: &mut HashSet<(String, i32)>,
    ) {
        if !touched.insert((action.name.clone(), slot)) {
            return;
        }
        for fcu in action.fcurves_for_slot(slot) {
            if is_fcurve_evaluatable(fcu) && target.properties.contains_key(&fcu.rna_path) {
                snapshot.domain.insert(fcu.rna_path.clone());
                snapshot.ensure_channel(target, &fcu.rna_path);
            }
        }
    }
    fn domain_strips(
        target: &AnimTarget,
        strips: &[NlaStrip],
        snapshot: &mut Snapshot,
        touched: &mut HashSet<(String, i32)>,
    ) {
        for strip in strips {
            if let Some(action) = &strip.action {
                domain_action(target, action, strip.action_slot_handle, snapshot, touched);
            }
            domain_strips(target, &strip.strips, snapshot, touched);
        }
    }
    let mut touched = HashSet::new();
    if adt.flag & ADT_NLA_EDIT_ON == 0 {
        if let Some(action) = &adt.action {
            domain_action(target, action, adt.slot_handle, snapshot, &mut touched);
        }
    } else if adt.flag & ADT_NLA_EVAL_UPPER_TRACKS != 0 {
        if let Some(tmpact) = &adt.tmpact {
            domain_action(target, tmpact, adt.tmp_slot_handle, snapshot, &mut touched);
        }
    }
    for track in &adt.nla_tracks {
        if nlatrack_is_enabled(adt, track) {
            domain_strips(target, &track.strips, snapshot, &mut touched);
        }
    }
}

pub fn nlatrack_is_enabled(adt: &AnimData, track: &NlaTrack) -> bool {
    if adt.flag & ADT_NLA_SOLO_TRACK != 0 {
        track.flag & NLATRACK_SOLO != 0
    } else {
        track.flag & NLATRACK_MUTED == 0
    }
}

fn is_nlatrack_evaluatable(adt: &AnimData, track: &NlaTrack) -> bool {
    let contains_tweak = adt.flag & ADT_NLA_EDIT_ON != 0
        && adt.act_track_index.is_some_and(|index| {
            adt.nla_tracks.get(index).is_some_and(|t| t.index == track.index)
        });
    if track.flag & NLATRACK_DISABLED != 0 && !contains_tweak {
        return false;
    }
    nlatrack_is_enabled(adt, track)
}

/// `animsys_create_tweak_strip`.
pub fn create_tweak_strip(adt: &AnimData, keyframing_to_strip: bool) -> Option<NlaStrip> {
    let track = adt.nla_tracks.get(adt.act_track_index?)?;
    let mut strip = track.strips.get(adt.actstrip_index?)?.clone();
    let is_inplace = adt.flag & ADT_NLA_EDIT_NOMAP == 0
        && strip.flag & NLASTRIP_FLAG_USR_TIME as u32 == 0;
    if !is_inplace {
        strip.extendmode = NLASTRIP_EXTEND_HOLD;
        strip.flag |= NLASTRIP_FLAG_NO_TIME_MAP as u32;
    }
    if keyframing_to_strip {
        strip.extendmode = NLASTRIP_EXTEND_HOLD;
    }
    Some(strip)
}

/// `animsys_create_action_track_strip`.
pub fn create_action_track_strip(adt: &AnimData, keyframing_to_strip: bool) -> NlaStrip {
    let (action, slot_handle) = if adt.flag & ADT_NLA_EDIT_ON != 0 {
        (adt.tmpact.clone(), adt.tmp_slot_handle)
    } else {
        (adt.action.clone(), adt.slot_handle)
    };
    let (mut actstart, mut actend) =
        action.as_ref().map_or((0.0, 0.0), Action::frame_range_of_keys);
    if is_eqf(actend - actstart, 0.0) {
        actend = actstart + 1.0;
    }
    let _ = &mut actstart;
    let mut strip = NlaStrip {
        actstart,
        actend,
        start: actstart,
        end: actend,
        blendmode: adt.act_blendmode,
        extendmode: adt.act_extendmode,
        influence: adt.act_influence,
        action,
        action_slot_handle: slot_handle,
        ..NlaStrip::default()
    };
    strip.flag |= NLASTRIP_FLAG_USR_INFLUENCE as u32 | NLASTRIP_FLAG_NO_TIME_MAP as u32;
    let tweaking = adt.flag & ADT_NLA_EDIT_ON != 0;
    let soloing = adt.flag & ADT_NLA_SOLO_TRACK != 0;
    let eval_upper = !tweaking || adt.flag & ADT_NLA_EVAL_UPPER_TRACKS != 0;
    if strip.action.is_none() || soloing || !eval_upper {
        strip.flag |= NLASTRIP_FLAG_MUTED as u32;
    }
    if keyframing_to_strip {
        strip.extendmode = NLASTRIP_EXTEND_HOLD;
    }
    strip
}

fn is_action_track_evaluated_without_nla(adt: &AnimData, any_strip_evaluated: bool) -> bool {
    adt.action.is_some()
        && !any_strip_evaluated
        && adt.flag & (ADT_NLA_SOLO_TRACK | ADT_NLA_EDIT_ON) == 0
}

/// `animsys_calculate_nla`: evaluate the stack into a snapshot and flush.
/// Returns false when the action should be evaluated directly instead.
pub fn calculate_nla(target: &mut AnimTarget, adt: &mut AnimData, eval_time: f32) -> bool {
    let mut snapshot = Snapshot::default();
    let mut has_strips = false;
    // (track index or -1 for synthetic, eval strip) in evaluation order.
    let mut eval_order: Vec<(Vec<NlaStrip>, EvalStrip)> = Vec::new();
    let tweaked_track = adt
        .nla_tracks
        .iter()
        .position(|track| track.flag & NLATRACK_DISABLED != 0);

    for track_index in 0..adt.nla_tracks.len() {
        if !is_nlatrack_evaluatable(adt, &adt.nla_tracks[track_index]) {
            continue;
        }
        if !adt.nla_tracks[track_index].strips.is_empty() {
            has_strips = true;
        }
        if Some(track_index) == tweaked_track {
            if let Some(tweak_strip) = create_tweak_strip(adt, false) {
                let mut single = vec![tweak_strip];
                if let Some(eval) = nlastrips_ctime_get_strip(&mut single, -1, eval_time) {
                    eval_order.push((single, eval));
                }
            }
        } else if let Some(eval) = nlastrips_ctime_get_strip(
            &mut adt.nla_tracks[track_index].strips,
            track_index as i32,
            eval_time,
        ) {
            eval_order.push((adt.nla_tracks[track_index].strips.clone(), eval));
        }
    }

    if is_action_track_evaluated_without_nla(adt, has_strips) {
        return false;
    }

    let mut action_strip = vec![create_action_track_strip(adt, false)];
    let action_eval = nlastrips_ctime_get_strip(&mut action_strip, -1, eval_time);

    for (strips, eval) in &mut eval_order {
        nlastrip_evaluate(
            StripEvalMode::Blend,
            target,
            strips,
            eval,
            &[],
            &mut snapshot,
            eval_time,
        );
    }
    if let Some(eval) = &action_eval {
        nlastrip_evaluate(
            StripEvalMode::Blend,
            target,
            &mut action_strip,
            eval,
            &[],
            &mut snapshot,
            eval_time,
        );
    }

    nla_domain(target, adt, &mut snapshot);
    flush_channels(target, &snapshot);
    true
}

/// `nladata_flush_channels`: domain channels write their snapshot value, or
/// their base/default when no strip touched them.
pub fn flush_channels(target: &mut AnimTarget, snapshot: &Snapshot) {
    let paths: Vec<String> = snapshot.domain.iter().cloned().collect();
    for path in paths {
        let Some(channel) = snapshot.channels.get(&path) else { continue };
        for index in 0..channel.values.len() {
            let resolved = ResolvedPath {
                path: path.clone(),
                prop_index: if channel.values.len() > 1 { index as i32 } else { -1 },
            };
            write_to_rna_path(target, &resolved, channel.values[index], false);
        }
    }
}

/// `BKE_animsys_evaluate_action_nla`.
pub fn evaluate_action_nla(target: &mut AnimTarget, adt: &mut AnimData, eval_time: f32) {
    let mut did_nla = false;
    if !adt.nla_tracks.is_empty() && adt.flag & ADT_NLA_EVAL_OFF == 0 {
        did_nla = calculate_nla(target, adt, eval_time);
    }
    if !did_nla {
        if let Some(action) = adt.action.clone() {
            evaluate_action(target, &action, adt.slot_handle, eval_time);
        }
    }
}

pub const ADT_RECALC_ANIM: i32 = 1 << 0;
pub const ADT_RECALC_DRIVERS: i32 = 1 << 1;

/// `BKE_animsys_evaluate_animdata`: action/NLA, drivers, then overrides.
pub fn evaluate_animdata(
    target: &mut AnimTarget,
    adt: &mut AnimData,
    eval_time: f32,
    recalc: i32,
) {
    if recalc & ADT_RECALC_ANIM != 0 {
        evaluate_action_nla(target, adt, eval_time);
    }
    if recalc & ADT_RECALC_DRIVERS != 0 {
        evaluate_drivers(target, adt, eval_time);
    }
    for aor in adt.overrides.clone() {
        if let Some(resolved) = rna_path_resolve(target, &aor.rna_path, aor.array_index) {
            write_to_rna_path(target, &resolved, aor.value, false);
        }
    }
}

/// `BKE_animsys_update_driver_array`.
pub fn update_driver_array(adt: &mut AnimData) {
    if !adt.drivers.is_empty() {
        debug_assert!(!adt.driver_array_built);
        adt.driver_array_built = true;
    }
}

/// `BKE_animsys_eval_driver` for one driver by index.
pub fn eval_driver(target: &mut AnimTarget, adt: &mut AnimData, driver_index: usize, eval_time: f32) {
    let Some(fcu) = adt.drivers.get_mut(driver_index) else { return };
    if fcu.flag & FCURVE_MUTED != 0 {
        return;
    }
    let Some(driver) = &fcu.driver else { return };
    if driver.invalid {
        return;
    }
    let ok = match rna_path_resolve(target, &fcu.rna_path, fcu.array_index) {
        Some(resolved) => {
            let value = fcu.evaluate(eval_time);
            write_to_rna_path(target, &resolved, value, false)
        }
        None => false,
    };
    if !ok {
        if let Some(driver) = &mut fcu.driver {
            driver.invalid = true;
        }
    }
}

/* ------------------------------------------------------------------ */
/* Keyframe remapping through NLA                                      */
/* ------------------------------------------------------------------ */

/// `NlaKeyframingContext` reduced to what remapping needs.
#[derive(Clone, Debug, PartialEq)]
pub struct NlaKeyframingContext {
    pub strip: NlaStrip,
    pub has_eval_strip: bool,
    pub lower_snapshot: Snapshot,
    pub upper_strips: Vec<NlaStrip>,
}

/// `BKE_animsys_get_nla_keyframing_context` eligibility plus lower-stack
/// evaluation. `None` when remapping cannot/need not happen.
pub fn get_nla_keyframing_context(
    target: &AnimTarget,
    adt: &mut AnimData,
    eval_time: f32,
) -> Option<NlaKeyframingContext> {
    if adt.action.is_none()
        || adt.nla_tracks.is_empty()
        || adt.flag & ADT_NLA_EVAL_OFF != 0
    {
        return None;
    }
    if adt.flag & ADT_NLA_EDIT_ON == 0
        && adt.act_blendmode == NLASTRIP_MODE_REPLACE
        && adt.act_influence == 1.0
        && adt.flag & ADT_NLA_EVAL_UPPER_TRACKS == 0
    {
        return None;
    }
    if adt.flag & ADT_NLA_SOLO_TRACK != 0 {
        let solo_is_act = adt
            .act_track_index
            .and_then(|index| adt.nla_tracks.get(index))
            .is_some_and(|track| track.flag & NLATRACK_SOLO != 0);
        if !solo_is_act {
            return Some(NlaKeyframingContext {
                strip: NlaStrip::default(),
                has_eval_strip: false,
                lower_snapshot: Snapshot::default(),
                upper_strips: Vec::new(),
            });
        }
    }

    let tweaked_track = adt
        .nla_tracks
        .iter()
        .position(|track| track.flag & NLATRACK_DISABLED != 0);
    let mut lower_snapshot = Snapshot::default();
    let mut upper_strips = Vec::new();
    let mut has_strips = false;

    for track_index in 0..adt.nla_tracks.len() {
        if !is_nlatrack_evaluatable(adt, &adt.nla_tracks[track_index]) {
            continue;
        }
        if !adt.nla_tracks[track_index].strips.is_empty() {
            has_strips = true;
        }
        let is_lower = tweaked_track.is_none_or(|tweaked| track_index < tweaked);
        if Some(track_index) == tweaked_track {
            continue;
        }
        if let Some(eval) = nlastrips_ctime_get_strip(
            &mut adt.nla_tracks[track_index].strips,
            track_index as i32,
            eval_time,
        ) {
            if is_lower {
                let mut strips = adt.nla_tracks[track_index].strips.clone();
                nlastrip_evaluate(
                    StripEvalMode::Blend,
                    target,
                    &mut strips,
                    &eval,
                    &[],
                    &mut lower_snapshot,
                    eval_time,
                );
            } else {
                upper_strips.push(adt.nla_tracks[track_index].strips[eval.strip_index].clone());
            }
        }
    }
    if is_action_track_evaluated_without_nla(adt, has_strips) {
        return None;
    }

    let (mut strip, has_eval_strip) = if adt.flag & ADT_NLA_EDIT_ON != 0 {
        let mut action_strip = create_action_track_strip(adt, false);
        let mut single = vec![action_strip.clone()];
        if nlastrips_ctime_get_strip(&mut single, -1, eval_time).is_some() {
            action_strip = single.into_iter().next().expect("single");
            upper_strips.push(action_strip);
        }
        match create_tweak_strip(adt, true) {
            Some(mut tweak) => {
                let mut single = vec![tweak.clone()];
                let has = nlastrips_ctime_get_strip(&mut single, -1, eval_time).is_some();
                if has {
                    tweak = single.into_iter().next().expect("single");
                }
                (tweak, has)
            }
            None => (NlaStrip::default(), false),
        }
    } else {
        let mut action_strip = create_action_track_strip(adt, true);
        let mut single = vec![action_strip.clone()];
        let has = nlastrips_ctime_get_strip(&mut single, -1, eval_time).is_some();
        if has {
            action_strip = single.into_iter().next().expect("single");
        }
        (action_strip, has)
    };

    if strip.blendmode == NLASTRIP_MODE_REPLACE && is_eqf(strip.influence, 1.0) && has_eval_strip {
        // Lower stack cannot affect the result; upstream skips evaluating it.
        lower_snapshot = Snapshot::default();
    }
    let _ = &mut strip;
    Some(NlaKeyframingContext { strip, has_eval_strip, lower_snapshot, upper_strips })
}

/// `BKE_animsys_nla_remap_keyframe_values`: turn desired final values into
/// the values to keyframe on the edited strip. Returns the per-value mask
/// of values that could be remapped.
pub fn nla_remap_keyframe_values(
    context: Option<&NlaKeyframingContext>,
    target: &AnimTarget,
    path: &str,
    values: &mut [f32],
    index: i32,
    eval_time: f32,
) -> Vec<bool> {
    let count = values.len();
    let mut remap_domain: Vec<bool> =
        (0..count).map(|i| index == i as i32 || index == -1).collect();
    let Some(context) = context else {
        return remap_domain;
    };
    if context.strip.action.is_none() {
        return remap_domain;
    }
    if !context.has_eval_strip {
        return vec![false; count];
    }
    let blend_mode = context.strip.blendmode;
    let influence = context.strip.influence;
    if blend_mode == NLASTRIP_MODE_REPLACE
        && influence == 1.0
        && context.upper_strips.is_empty()
    {
        return remap_domain;
    }
    if influence <= 0.0 {
        return vec![false; count];
    }
    let Some(prop) = target.properties.get(path) else {
        return vec![false; count];
    };
    let mix_mode = detect_mix_mode(prop);
    if mix_mode == MixMode::Quaternion
        && matches!(blend_mode, NLASTRIP_MODE_COMBINE | NLASTRIP_MODE_REPLACE)
    {
        remap_domain = vec![true; count];
    }

    // Start from the desired blended values, invert upper strips top-down,
    // then invert the edited strip against the lower snapshot.
    let mut blended = Snapshot::default();
    {
        let channel = blended.ensure_channel(target, path).expect("property exists");
        channel.values = values.to_vec();
        channel.remap_domain = remap_domain.clone();
        channel.blend_domain = vec![true; count];
    }
    for upper in context.upper_strips.iter().rev() {
        let mut single = vec![upper.clone()];
        let eval = EvalStrip {
            strip_index: 0,
            strip_mode: NES_TIME_WITHIN,
            track_index: -1,
            strip_time: upper.strip_time,
        };
        nlastrip_evaluate(
            StripEvalMode::BlendInvertedLower,
            target,
            &mut single,
            &eval,
            &[],
            &mut blended,
            eval_time,
        );
    }

    let lower_channel = context.lower_snapshot.channels.get(path);
    let channel = blended.channels.get_mut(path).expect("channel");
    if blend_mode == NLASTRIP_MODE_COMBINE && mix_mode == MixMode::Quaternion && count == 4 {
        let lower_q: [f32; 4] = lower_channel
            .map(|c| c.values.clone())
            .unwrap_or_else(|| vec![1.0, 0.0, 0.0, 0.0])
            .try_into()
            .unwrap_or([1.0, 0.0, 0.0, 0.0]);
        let blended_q: [f32; 4] =
            channel.values.clone().try_into().unwrap_or([1.0, 0.0, 0.0, 0.0]);
        match nla_combine_quaternion_inverted_strip(lower_q, blended_q, influence) {
            Some(strip_q) => channel.values = strip_q.to_vec(),
            None => channel.remap_domain = vec![false; count],
        }
    } else {
        for i in 0..count {
            if !channel.remap_domain[i] {
                continue;
            }
            let lower = lower_channel
                .and_then(|c| c.values.get(i).copied())
                .unwrap_or(channel.base_values[i]);
            let inverted = if blend_mode == NLASTRIP_MODE_COMBINE {
                nla_combine_get_inverted_strip_value(
                    mix_mode,
                    channel.base_values[i],
                    lower,
                    channel.values[i],
                    influence,
                )
            } else {
                nla_blend_get_inverted_strip_value(
                    blend_mode,
                    lower,
                    channel.values[i],
                    influence,
                )
            };
            match inverted {
                Some(value) => channel.values[i] = value,
                None => channel.remap_domain[i] = false,
            }
        }
    }

    let mask = channel.remap_domain.clone();
    for i in 0..count {
        if mask[i] {
            values[i] = channel.values[i];
        }
    }
    mask
}

/* ------------------------------------------------------------------ */
/* Time markers                                                        */
/* ------------------------------------------------------------------ */

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimeMarker {
    pub name: String,
    pub frame: i32,
    pub camera: Option<String>,
    pub flag: i32,
}

/// `BKE_copy_time_marker` / `BKE_copy_time_markers`.
pub fn copy_time_markers(markers: &[TimeMarker]) -> Vec<TimeMarker> {
    markers.to_vec()
}

pub fn free_time_markers(markers: &mut Vec<TimeMarker>) {
    markers.clear();
}

/// Marker .blend snapshot write/read (identity in this model).
pub fn time_markers_blend_write(markers: &[TimeMarker]) -> Vec<TimeMarker> {
    markers.to_vec()
}

pub fn time_markers_blend_read(data: Vec<TimeMarker>) -> Vec<TimeMarker> {
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target_with_location() -> AnimTarget {
        let mut target = AnimTarget::new("OBCube");
        target.add(Property::float("location", vec![0.0, 0.0, 0.0]));
        target.add(Property::float("scale", vec![1.0, 1.0, 1.0]));
        target
    }

    fn action_with(path: &str, index: i32, keys: Vec<(f32, f32)>) -> Action {
        let mut action = Action::new("AC");
        action.slots.insert(1, vec![FCurve::new(path, index, keys)]);
        action
    }

    #[test]
    fn keyingset_add_and_dedupe() {
        let mut list = Vec::new();
        let first = keyingset_add(&mut list, None, Some("Loc"), 0, 0);
        let second = keyingset_add(&mut list, None, Some("Loc"), 0, 0);
        assert_ne!(list[first].idname, list[second].idname);
        let ks = &mut list[first];
        assert!(keyingset_add_path(ks, Some("OBCube"), 1, None, Some("location"), -1, 0, 0).is_some());
        assert!(keyingset_add_path(ks, Some("OBCube"), 1, None, Some("location"), -1, 0, 0).is_none());
        assert!(keyingset_add_path(ks, None, 1, None, Some("location"), 0, 0, 0).is_none());
    }

    #[test]
    fn rna_write_coercion() {
        let mut target = AnimTarget::new("OB");
        let mut flag = Property::float("hide", vec![0.0]);
        flag.kind = PropType::Boolean;
        target.add(flag);
        let mut count = Property::float("count", vec![0.0]);
        count.kind = PropType::Int;
        count.clamp_max = 10.0;
        target.add(count);
        let hide = rna_path_resolve(&target, "hide", 0).expect("resolve");
        assert!(write_to_rna_path(&mut target, &hide, 0.5, false));
        assert_eq!(target.get("hide", 0), Some(0.0)); // Bool needs > 1-eps.
        assert!(write_to_rna_path(&mut target, &hide, 1.0, false));
        assert_eq!(target.get("hide", 0), Some(1.0));
        let count = rna_path_resolve(&target, "count", 0).expect("resolve");
        assert!(write_to_rna_path(&mut target, &count, 42.7, false));
        assert_eq!(target.get("count", 0), Some(10.0));
        assert!(rna_path_resolve(&target, "missing", 0).is_none());
    }

    #[test]
    fn blend_and_inverse_roundtrip() {
        for mode in [
            NLASTRIP_MODE_REPLACE,
            NLASTRIP_MODE_ADD,
            NLASTRIP_MODE_SUBTRACT,
            NLASTRIP_MODE_MULTIPLY,
        ] {
            let blended = nla_blend_value(mode, 2.0, 5.0, 0.25);
            let lower = nla_blend_get_inverted_lower_value(mode, 5.0, blended, 0.25)
                .expect("invertible");
            assert!((lower - 2.0).abs() < 1e-5, "mode {mode}");
            let strip = nla_blend_get_inverted_strip_value(mode, 2.0, blended, 0.25)
                .expect("invertible");
            assert!((strip - 5.0).abs() < 1e-5, "mode {mode}");
        }
        // Replace at full influence has no lower solution.
        assert!(nla_blend_get_inverted_lower_value(NLASTRIP_MODE_REPLACE, 5.0, 5.0, 1.0).is_none());
        let blended = nla_combine_value(MixMode::Multiply, 1.0, 2.0, 4.0, 0.5);
        let strip =
            nla_combine_get_inverted_strip_value(MixMode::Multiply, 1.0, 2.0, blended, 0.5)
                .expect("invertible");
        assert!((strip - 4.0).abs() < 1e-5);
    }

    #[test]
    fn strip_time_mapping_and_influence() {
        let mut strip = NlaStrip {
            start: 10.0,
            end: 30.0,
            actstart: 1.0,
            actend: 11.0,
            scale: 2.0,
            blendin: 10.0,
            ..NlaStrip::default()
        };
        assert_eq!(nlastrip_get_influence(&mut strip, 15.0), 0.5);
        assert_eq!(nlastrip_get_frame(&mut strip, 10.0, NlaTimeConvert::Eval), 1.0);
        assert_eq!(nlastrip_get_frame(&mut strip, 20.0, NlaTimeConvert::Eval), 6.0);
        // Whole repeats at the end snap to actend, not back to actstart.
        strip.repeat = 1.0;
        assert_eq!(nlastrip_get_frame(&mut strip, 30.0, NlaTimeConvert::Eval), 11.0);
    }

    #[test]
    fn nla_stack_blends_and_flushes_domain() {
        let mut target = target_with_location();
        let lower = NlaStrip::clip(
            "Lower",
            1.0,
            10.0,
            action_with("location", 0, vec![(1.0, 2.0), (10.0, 2.0)]),
        );
        let mut upper = NlaStrip::clip(
            "Upper",
            1.0,
            10.0,
            action_with("location", 0, vec![(1.0, 4.0), (10.0, 4.0)]),
        );
        upper.blendmode = NLASTRIP_MODE_ADD;
        upper.influence = 0.5;
        upper.flag |= NLASTRIP_FLAG_USR_INFLUENCE as u32;
        let mut adt = AnimData {
            nla_tracks: vec![
                NlaTrack { name: "T1".to_owned(), index: 0, strips: vec![lower], ..Default::default() },
                NlaTrack { name: "T2".to_owned(), index: 1, strips: vec![upper], ..Default::default() },
            ],
            ..AnimData::default()
        };
        evaluate_animdata(&mut target, &mut adt, 5.0, ADT_RECALC_ANIM);
        // Replace 2, then add 4 * 0.5.
        assert_eq!(target.get("location", 0), Some(4.0));
        // Untouched domain components reset to base (0), scale untouched.
        assert_eq!(target.get("location", 1), Some(0.0));
        assert_eq!(target.get("scale", 0), Some(1.0));
    }

    #[test]
    fn action_only_and_drivers_and_overrides() {
        let mut target = target_with_location();
        let mut driver_curve = FCurve::new("scale", 0, Vec::new());
        driver_curve.driver = Some(ChannelDriver { invalid: false, value: 3.0 });
        let mut adt = AnimData {
            action: Some(action_with("location", 0, vec![(1.0, 0.0), (11.0, 10.0)])),
            slot_handle: 1,
            drivers: vec![driver_curve],
            overrides: vec![AnimOverride {
                rna_path: "location".to_owned(),
                array_index: 1,
                value: 7.0,
            }],
            ..AnimData::default()
        };
        evaluate_animdata(&mut target, &mut adt, 6.0, ADT_RECALC_ANIM | ADT_RECALC_DRIVERS);
        assert_eq!(target.get("location", 0), Some(5.0));
        assert_eq!(target.get("scale", 0), Some(3.0));
        assert_eq!(target.get("location", 1), Some(7.0));
    }

    #[test]
    fn remap_keyframe_values_through_add_strip() {
        let target = target_with_location();
        let mut strip = NlaStrip::clip(
            "Edited",
            1.0,
            10.0,
            action_with("location", 0, vec![(1.0, 0.0)]),
        );
        strip.blendmode = NLASTRIP_MODE_ADD;
        strip.influence = 0.5;
        let mut lower_snapshot = Snapshot::default();
        lower_snapshot.ensure_channel(&target, "location").expect("channel").values =
            vec![2.0, 0.0, 0.0];
        let context = NlaKeyframingContext {
            strip,
            has_eval_strip: true,
            lower_snapshot,
            upper_strips: Vec::new(),
        };
        // Desired final 4 = lower 2 + keyframed * 0.5  =>  keyframe 4.
        let mut values = vec![4.0, 0.0, 0.0];
        let mask = nla_remap_keyframe_values(
            Some(&context),
            &target,
            "location",
            &mut values,
            0,
            5.0,
        );
        assert_eq!(mask, [true, false, false]);
        assert_eq!(values[0], 4.0);
    }
}

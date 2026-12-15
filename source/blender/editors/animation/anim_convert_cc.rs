//! Converting animated rotation between quaternion, Euler and
//! axis-angle representations.
//!
//! Original: `source/blender/editors/animation/anim_convert.cc`.
//! F-curves are stand-ins with linear evaluation (upstream evaluates the
//! full Bezier curve); depsgraph tagging / notifiers from
//! `convert_to_rotation_mode` are recorded as [`ConvertAction`]s.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_convert.cc";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str = "written-partial: F-curve evaluation is linear between keys instead of Bezier; RNA/depsgraph/notifier effects recorded as actions";

use std::collections::BTreeMap;

/// `eRotationModes` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum RotationMode {
    AxisAngle = -1, Quat = 0, Xyz = 1, Xzy = 2, Yxz = 3, Yzx = 4,
    Zxy = 5, Zyx = 6,
}
impl RotationMode {
    pub fn from_value(v: f32) -> Self {
        match v.round() as i16 {
            -1 => Self::AxisAngle, 2 => Self::Xzy, 3 => Self::Yxz,
            4 => Self::Yzx, 5 => Self::Zxy, 6 => Self::Zyx,
            1 => Self::Xyz, _ => Self::Quat,
        }
    }
    pub fn value(self) -> i16 { self as i16 }
    pub fn is_euler(self) -> bool { (self as i16) >= 1 }
    /// Number of F-curves the representation needs (upstream:
    /// `mode > ROT_MODE_QUAT ? 3 : 4`, axis-angle also uses 4).
    pub fn component_count(self) -> usize {
        if self.is_euler() { 3 } else { 4 }
    }
    pub fn rna_suffix(self) -> &'static str {
        match self {
            Self::Quat => "rotation_quaternion",
            Self::AxisAngle => "rotation_axis_angle",
            _ => "rotation_euler",
        }
    }
    fn euler_axes(self) -> [usize; 3] {
        match self {
            Self::Xyz => [0, 1, 2], Self::Xzy => [0, 2, 1],
            Self::Yxz => [1, 0, 2], Self::Yzx => [1, 2, 0],
            Self::Zxy => [2, 0, 1], Self::Zyx => [2, 1, 0],
            _ => [0, 1, 2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    pub frame: f32,
    pub value: f32,
    pub handle: i16,
    pub interpolation: i16,
    pub key_type: i16,
}
impl Keyframe {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { frame, value, handle: 0, interpolation: 1, key_type: 0 }
    }
}

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<Keyframe>,
    pub group: Option<String>,
}
impl FCurve {
    pub fn new(rna_path: &str, array_index: i32) -> Self {
        Self { rna_path: rna_path.to_string(), array_index,
               keys: Vec::new(), group: None }
    }
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if frame <= self.keys[0].frame { return self.keys[0].value; }
        for w in self.keys.windows(2) {
            if frame <= w[1].frame {
                let span = (w[1].frame - w[0].frame).max(f32::EPSILON);
                let t = (frame - w[0].frame) / span;
                return w[0].value + (w[1].value - w[0].value) * t;
            }
        }
        self.keys[self.keys.len() - 1].value
    }
    /// Insert keeping keys sorted; replaces a key at the same frame.
    pub fn insert_key(&mut self, key: Keyframe) {
        match self.keys.binary_search_by(|k| k.frame.partial_cmp(&key.frame)
            .unwrap_or(std::cmp::Ordering::Equal)) {
            Ok(i) => self.keys[i] = key,
            Err(i) => self.keys.insert(i, key),
        }
    }
}

/// `SortedFCurveBuffer`: F-curves of one RNA path sorted by array index.
/// Stores indices into a channelbag so ownership stays with the bag.
#[derive(Clone, Debug, Default)]
pub struct SortedFCurveBuffer {
    pub indices: Vec<(i32, usize)>, // (array_index, position in bag)
}
impl SortedFCurveBuffer {
    pub fn insert_fcurve(&mut self, array_index: i32, position: usize) {
        assert!(!self.indices.iter().any(|(a, _)| *a == array_index),
                "an F-curve with that index was already inserted");
        let at = self.indices.iter().position(|(a, _)| *a > array_index)
            .unwrap_or(self.indices.len());
        self.indices.insert(at, (array_index, position));
    }
    pub fn clear(&mut self) { self.indices.clear(); }
    pub fn get_by_array_index(&self, array_index: i32) -> Option<usize> {
        self.indices.iter().find(|(a, _)| *a == array_index).map(|(_, p)| *p)
    }
    pub fn is_empty(&self) -> bool { self.indices.is_empty() }
}

/// RNA path -> sorted buffer, for one channelbag.
pub type RnaFCurveMap = BTreeMap<String, SortedFCurveBuffer>;

#[derive(Clone, Debug, Default)]
pub struct Channelbag {
    pub fcurves: Vec<FCurve>,
}
impl Channelbag {
    pub fn fcurve_append(&mut self, fcurve: FCurve) { self.fcurves.push(fcurve); }
    pub fn fcurve_remove_at(&mut self, positions: &[usize]) {
        let mut sorted = positions.to_vec();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        for p in sorted {
            if p < self.fcurves.len() { self.fcurves.remove(p); }
        }
    }
}

/// Rotation values in one representation: quat `[w,x,y,z]`, Euler
/// `[x,y,z,0]`, axis-angle `[angle,x,y,z]`.
#[derive(Clone, Copy, Debug)]
pub struct Rotation {
    pub mode: RotationMode,
    pub values: [f32; 4],
}
impl Rotation {
    pub fn identity(mode: RotationMode) -> Self {
        let values = match mode {
            RotationMode::Quat => [1.0, 0.0, 0.0, 0.0],
            RotationMode::AxisAngle => [0.0, 0.0, 1.0, 0.0],
            _ => [0.0; 4],
        };
        Self { mode, values }
    }
    pub fn to_quat(self) -> [f32; 4] {
        match self.mode {
            RotationMode::Quat => normalize_quat(self.values),
            RotationMode::AxisAngle => {
                let (angle, axis) = (self.values[0],
                    [self.values[1], self.values[2], self.values[3]]);
                let len = (axis[0]*axis[0] + axis[1]*axis[1] + axis[2]*axis[2]).sqrt();
                if len < f32::EPSILON || angle == 0.0 { return [1.0, 0.0, 0.0, 0.0]; }
                let s = (angle * 0.5).sin() / len;
                normalize_quat([(angle * 0.5).cos(),
                                axis[0] * s, axis[1] * s, axis[2] * s])
            }
            euler => {
                let axes = euler.euler_axes();
                let mut q = [1.0, 0.0, 0.0, 0.0];
                for &axis in &axes {
                    q = quat_mul(q, axis_quat(axis, self.values[axis]));
                }
                normalize_quat(q)
            }
        }
    }
    pub fn from_quat(mode: RotationMode, quat: [f32; 4],
                     previous: Option<&Rotation>) -> Self {
        let mut q = normalize_quat(quat);
        // Keep continuity with the previous conversion (sign flip).
        if let Some(prev) = previous {
            let pq = prev.to_quat();
            if q.iter().zip(pq).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
                q = q.map(|v| -v);
            }
        }
        let values = match mode {
            RotationMode::Quat => q,
            RotationMode::AxisAngle => {
                let w = q[0].clamp(-1.0, 1.0);
                let angle = 2.0 * w.acos();
                let s = (1.0 - w * w).sqrt();
                if s < 1e-6 { [0.0, 0.0, 1.0, 0.0] }
                else { [angle, q[1] / s, q[2] / s, q[3] / s] }
            }
            euler => {
                let e = quat_to_euler(q, euler);
                let mut v = [e[0], e[1], e[2], 0.0];
                // Unwrap near the previous Euler to avoid 2pi jumps.
                if let Some(prev) = previous.filter(|p| p.mode == mode) {
                    for i in 0..3 {
                        while v[i] - prev.values[i] > std::f32::consts::PI {
                            v[i] -= 2.0 * std::f32::consts::PI;
                        }
                        while v[i] - prev.values[i] < -std::f32::consts::PI {
                            v[i] += 2.0 * std::f32::consts::PI;
                        }
                    }
                }
                v
            }
        };
        Self { mode, values }
    }
    pub fn converted_to_mode(self, mode: RotationMode,
                             previous: Option<&Rotation>) -> Self {
        if self.mode == mode { return self; }
        Self::from_quat(mode, self.to_quat(), previous)
    }
}

fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let len = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len < f32::EPSILON { [1.0, 0.0, 0.0, 0.0] } else { q.map(|v| v / len) }
}
fn axis_quat(axis: usize, angle: f32) -> [f32; 4] {
    let mut q = [ (angle * 0.5).cos(), 0.0, 0.0, 0.0 ];
    q[1 + axis] = (angle * 0.5).sin();
    q
}
fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0]*b[0] - a[1]*b[1] - a[2]*b[2] - a[3]*b[3],
     a[0]*b[1] + a[1]*b[0] + a[2]*b[3] - a[3]*b[2],
     a[0]*b[2] - a[1]*b[3] + a[2]*b[0] + a[3]*b[1],
     a[0]*b[3] + a[1]*b[2] - a[2]*b[1] + a[3]*b[0]]
}
fn quat_to_matrix(q: [f32; 4]) -> [[f32; 3]; 3] {
    let [w, x, y, z] = normalize_quat(q);
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w),     2.0*(x*z+y*w)],
     [2.0*(x*y+z*w),     1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
     [2.0*(x*z-y*w),     2.0*(y*z+x*w),     1.0-2.0*(x*x+y*y)]]
}
fn quat_to_euler(q: [f32; 4], mode: RotationMode) -> [f32; 3] {
    let m = quat_to_matrix(q);
    let [a, b, c] = mode.euler_axes();
    // Parity sign of the axis permutation.
    let sign = if (b as i32 - a as i32 + 3) % 3 == 1 { 1.0 } else { -1.0 };
    let middle = (sign * m[a][c]).clamp(-1.0, 1.0).asin();
    let mut e = [0.0; 3];
    e[b] = middle;
    if middle.cos().abs() > 1e-6 {
        e[a] = (-sign * m[b][c]).atan2(m[c][c]);
        e[c] = (-sign * m[a][b]).atan2(m[a][a]);
    } else {
        // Gimbal lock: fold the last rotation into the first.
        e[a] = (sign * m[c][b]).atan2(m[b][b]);
        e[c] = 0.0;
    }
    e
}

/// Ranges of constant rotation mode from the `rotation_mode` F-curve
/// (`get_rotation_mode_ranges`): first range starts at frame 0.
pub fn get_rotation_mode_ranges(fcurve: &FCurve) -> Vec<(f32, RotationMode)> {
    let mut changes: Vec<(f32, RotationMode)> = Vec::new();
    for key in &fcurve.keys {
        let mode = RotationMode::from_value(key.value);
        match changes.last() {
            None => changes.push((0.0, mode)),
            Some((_, last)) if *last == mode => {}
            Some(_) => changes.push((key.frame, mode)),
        }
    }
    changes
}

/// Merged keyframe iterator over several F-curves in a frame range.
pub struct KeyframeIterator<'a> {
    curves: Vec<&'a FCurve>,
    indices: Vec<usize>,
    range: (f32, f32),
}
impl<'a> KeyframeIterator<'a> {
    pub fn new(curves: &[Option<&'a FCurve>], range: (f32, f32)) -> Self {
        let curves: Vec<&FCurve> = curves.iter().flatten().copied()
            .filter(|c| !c.keys.is_empty()).collect();
        let indices = curves.iter().map(|c| {
            c.keys.iter().position(|k| k.frame >= range.0)
                .unwrap_or(c.keys.len())
        }).collect();
        Self { curves, indices, range }
    }
    fn next_frame(&self) -> Option<f32> {
        self.curves.iter().zip(&self.indices)
            .filter_map(|(c, &i)| c.keys.get(i))
            .map(|k| k.frame)
            .filter(|f| *f < self.range.1)
            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }
    pub fn can_advance(&self) -> bool { self.next_frame().is_some() }
    pub fn get_frame(&self) -> f32 { self.next_frame().unwrap_or(0.0) }
    pub fn advance(&mut self) {
        if let Some(next) = self.next_frame() {
            for (c, i) in self.curves.iter().zip(self.indices.iter_mut()) {
                if c.keys.get(*i).map(|k| k.frame <= next).unwrap_or(false) {
                    *i += 1;
                }
            }
        }
    }
    /// Settings of the earliest upcoming key (defaults when none).
    pub fn get_keyframe_settings(&self) -> (i16, i16, i16) {
        let mut best: Option<&Keyframe> = None;
        for (c, &i) in self.curves.iter().zip(&self.indices) {
            if let Some(k) = c.keys.get(i) {
                if best.map(|b| k.frame < b.frame).unwrap_or(true) { best = Some(k); }
            }
        }
        best.map(|k| (k.key_type, k.handle, k.interpolation))
            .unwrap_or((0, 0, 1))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConvertAction {
    TagActionUpdate { action: String },
    TagOwnerGeometry,
    NotifierKeyframeAdded,
    SetRotationMode { mode: RotationMode },
    SetRotation { values: [f32; 4] },
}

/// Stand-in for `ed::AnimTransformable` (object or pose bone).
#[derive(Clone, Debug)]
pub struct Transformable {
    pub owner_name: String,
    pub path_prefix: String, // e.g. `pose.bones["Bone"].` or ""
    pub rotation: Rotation,
    pub group_name: Option<String>,
    pub editable: bool,
}
impl Transformable {
    pub fn rna_path_to_rotation(&self, mode: RotationMode) -> String {
        format!("{}{}", self.path_prefix, mode.rna_suffix())
    }
    pub fn rna_path_to_rotation_mode(&self) -> String {
        format!("{}rotation_mode", self.path_prefix)
    }
    pub fn get_rotation_for_mode(&self, mode: RotationMode) -> Rotation {
        self.rotation.converted_to_mode(mode, None)
    }
}

pub fn is_rotation_mode_path(rna_path: &str) -> bool {
    rna_path.rsplit('.').next() == Some("rotation_mode")
}
pub fn is_rotation_path(rna_path: &str) -> bool {
    let last = rna_path.rsplit('.').next().unwrap_or("");
    matches!(last, "rotation_quaternion" | "rotation_euler" | "rotation_axis_angle")
}

/// `build_rotation_fcurve_map` for one channelbag.
pub fn build_rotation_fcurve_map(bag: &Channelbag) -> RnaFCurveMap {
    let mut map = RnaFCurveMap::new();
    for (pos, fcurve) in bag.fcurves.iter().enumerate() {
        if !is_rotation_path(&fcurve.rna_path)
            && !is_rotation_mode_path(&fcurve.rna_path) {
            continue;
        }
        map.entry(fcurve.rna_path.clone()).or_default()
            .insert_fcurve(fcurve.array_index, pos);
    }
    map
}

fn convert_range(bag: &Channelbag, evaluation: &[Option<usize>],
                 insertion: &mut [FCurve], from: RotationMode,
                 to: RotationMode, range: (f32, f32),
                 transformable: &Transformable, ensure_start_key: bool) {
    let eval_curves: Vec<Option<&FCurve>> = evaluation.iter()
        .map(|p| p.map(|i| &bag.fcurves[i])).collect();
    let mut rotation = transformable.get_rotation_for_mode(from);
    for (idx, curve) in eval_curves.iter().enumerate() {
        if let Some(c) = curve { rotation.values[idx] = c.evaluate(range.0); }
    }
    let mut previous = rotation.converted_to_mode(to, None);
    let mut iter = KeyframeIterator::new(&eval_curves, range);
    let insert = |insertion: &mut [FCurve], frame: f32, rot: &Rotation,
                  settings: (i16, i16, i16)| {
        for (i, fcurve) in insertion.iter_mut().enumerate() {
            let mut key = Keyframe::new(frame, rot.values[i]);
            key.key_type = settings.0;
            key.handle = settings.1;
            key.interpolation = settings.2;
            fcurve.insert_key(key);
        }
    };
    if ensure_start_key && iter.get_frame() > range.0 {
        insert(insertion, range.0, &previous, iter.get_keyframe_settings());
    }
    while iter.can_advance() {
        let frame = iter.get_frame();
        let settings = iter.get_keyframe_settings();
        iter.advance();
        for (idx, curve) in eval_curves.iter().enumerate() {
            if let Some(c) = curve { rotation.values[idx] = c.evaluate(frame); }
        }
        let converted = rotation.converted_to_mode(to, Some(&previous));
        insert(insertion, frame, &converted, settings);
        previous = converted;
    }
}

/// Convert one channelbag's rotation keys (`convert_rotation_mode_channelbag`
/// + `convert_rotation_keys` for a single bag). Returns true if modified.
pub fn convert_rotation_keys_bag(bag: &mut Channelbag,
                                 transformable: &Transformable,
                                 to_mode: RotationMode) -> bool {
    let map = build_rotation_fcurve_map(bag);
    let mode_path = transformable.rna_path_to_rotation_mode();
    let (ranges, mode_curve_pos) = match map.get(&mode_path)
        .and_then(|b| b.indices.first().map(|(_, p)| *p)) {
        Some(pos) => (get_rotation_mode_ranges(&bag.fcurves[pos]), Some(pos)),
        None => (vec![(0.0, transformable.rotation.mode)], None),
    };
    let mut insertion: Vec<FCurve> = (0..to_mode.component_count() as i32)
        .map(|i| {
            let mut f = FCurve::new(&transformable.rna_path_to_rotation(to_mode), i);
            f.group = transformable.group_name.clone();
            f
        }).collect();
    let mut modified = false;
    for (i, &(start, from_mode)) in ranges.iter().enumerate() {
        let from_path = transformable.rna_path_to_rotation(from_mode);
        let Some(buffer) = map.get(&from_path) else { continue };
        let evaluation: Vec<Option<usize>> = (0..from_mode.component_count() as i32)
            .map(|idx| buffer.get_by_array_index(idx)).collect();
        let end = ranges.get(i + 1).map(|r| r.0).unwrap_or(f32::MAX);
        convert_range(bag, &evaluation, &mut insertion, from_mode, to_mode,
                      (start, end), transformable, i > 0);
        modified = true;
    }
    if !modified { return false; }
    // Remove old rotation curves of every representation, append new ones.
    let mut remove: Vec<usize> = Vec::new();
    for mode in [RotationMode::Quat, RotationMode::Xyz, RotationMode::AxisAngle] {
        if let Some(buffer) = map.get(&transformable.rna_path_to_rotation(mode)) {
            remove.extend(buffer.indices.iter().map(|(_, p)| *p));
        }
    }
    // The rotation_mode curve survives with its values rewritten.
    let mode_curve = mode_curve_pos.map(|p| {
        let mut c = bag.fcurves[p].clone();
        for k in c.keys.iter_mut() { k.value = to_mode.value() as f32; }
        c
    });
    bag.fcurve_remove_at(&remove);
    if let Some(mc) = mode_curve {
        bag.fcurves.retain(|c| c.rna_path != mode_path);
        bag.fcurves.push(mc);
    }
    for fcurve in insertion { bag.fcurve_append(fcurve); }
    true
}

/// Bake rotation F-curves to one key per frame (`bake_rotation_fcurves`).
pub fn bake_rotation_fcurves(bag: &mut Channelbag, transformable: &Transformable) {
    for mode in [RotationMode::Xyz, RotationMode::Quat, RotationMode::AxisAngle] {
        let path = transformable.rna_path_to_rotation(mode);
        for fcurve in bag.fcurves.iter_mut().filter(|f| f.rna_path == path) {
            if fcurve.keys.is_empty() { continue; }
            let start = fcurve.keys[0].frame as i32;
            let end = fcurve.keys[fcurve.keys.len() - 1].frame as i32;
            let old = fcurve.clone();
            fcurve.keys = (start..=end)
                .map(|f| Keyframe::new(f as f32, old.evaluate(f as f32)))
                .collect();
        }
    }
}

/// `convert_to_rotation_mode` over all channelbags of the owner.
pub fn convert_to_rotation_mode(bags: &mut [(&str, &mut Channelbag)],
                                transformable: &mut Transformable,
                                to_mode: RotationMode, bake: bool)
    -> Vec<ConvertAction> {
    if !transformable.editable { return Vec::new(); }
    let mut actions = Vec::new();
    let mut converted = false;
    for (action_name, bag) in bags.iter_mut() {
        if bake { bake_rotation_fcurves(bag, transformable); }
        converted |= convert_rotation_keys_bag(bag, transformable, to_mode);
        actions.push(ConvertAction::TagActionUpdate {
            action: action_name.to_string() });
    }
    if converted {
        transformable.rotation.mode = to_mode;
        actions.push(ConvertAction::SetRotationMode { mode: to_mode });
        actions.push(ConvertAction::TagOwnerGeometry);
        actions.push(ConvertAction::NotifierKeyframeAdded);
    } else {
        let rotation = transformable.rotation.converted_to_mode(to_mode, None);
        transformable.rotation = rotation;
        actions.push(ConvertAction::SetRotationMode { mode: to_mode });
        actions.push(ConvertAction::SetRotation { values: rotation.values });
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn euler_quat_roundtrip_all_orders() {
        for mode in [RotationMode::Xyz, RotationMode::Xzy, RotationMode::Yxz,
                     RotationMode::Yzx, RotationMode::Zxy, RotationMode::Zyx] {
            let r = Rotation { mode, values: [0.3, -0.5, 0.9, 0.0] };
            let back = r.converted_to_mode(RotationMode::Quat, None)
                .converted_to_mode(mode, None);
            for i in 0..3 {
                assert!((back.values[i] - r.values[i]).abs() < 1e-5,
                        "{mode:?} axis {i}: {} vs {}", back.values[i], r.values[i]);
            }
        }
    }
    #[test]
    fn axis_angle_roundtrip() {
        let r = Rotation { mode: RotationMode::AxisAngle,
                           values: [1.2, 0.0, 1.0, 0.0] };
        let back = r.converted_to_mode(RotationMode::Quat, None)
            .converted_to_mode(RotationMode::AxisAngle, None);
        assert!((back.values[0] - 1.2).abs() < 1e-5);
        assert!((back.values[2] - 1.0).abs() < 1e-5);
    }
    #[test]
    fn convert_bag_euler_to_quat() {
        let mut bag = Channelbag::default();
        for i in 0..3 {
            let mut f = FCurve::new("rotation_euler", i);
            f.keys = vec![Keyframe::new(1.0, 0.0),
                          Keyframe::new(11.0, if i == 2 { 1.0 } else { 0.0 })];
            bag.fcurve_append(f);
        }
        let t = Transformable { owner_name: "Cube".into(), path_prefix: String::new(),
            rotation: Rotation::identity(RotationMode::Xyz),
            group_name: None, editable: true };
        assert!(convert_rotation_keys_bag(&mut bag, &t, RotationMode::Quat));
        assert_eq!(bag.fcurves.len(), 4);
        assert!(bag.fcurves.iter().all(|f| f.rna_path == "rotation_quaternion"));
        assert_eq!(bag.fcurves[0].keys.len(), 2);
    }
    #[test]
    fn mode_ranges_dedupe() {
        let mut f = FCurve::new("rotation_mode", 0);
        f.keys = vec![Keyframe::new(5.0, 1.0), Keyframe::new(9.0, 1.0),
                      Keyframe::new(20.0, 0.0)];
        assert_eq!(get_rotation_mode_ranges(&f),
                   vec![(0.0, RotationMode::Xyz), (20.0, RotationMode::Quat)]);
    }
}

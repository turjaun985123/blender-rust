//! Pose-slide subjects: snapshot/restore of bone/object transforms for breakdown-style sliding.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/armature/pose_utils.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/pose_utils.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 537;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: RNA property access, depsgraph refresh and autokey keyframe insertion recorded as actions, not executed";
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransformFlags(pub u32);
impl TransformFlags {
    pub const LOCATION: Self = Self(1 << 0);
    pub const ROTATION: Self = Self(1 << 1);
    pub const SCALE: Self = Self(1 << 2);
    pub const BBONE: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn insert(&mut self, o: Self) { self.0 |= o.0; }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
pub const BBONE_PROPERTIES: [&str; 10] = ["bbone_rollin","bbone_rollout","bbone_curveinx",
 "bbone_curveoutx","bbone_curveinz","bbone_curveoutz","bbone_easein","bbone_easeout",
 "bbone_scalein","bbone_scaleout"];
/// Classify an RNA data-path tail the way the fcurve scan does: plain names are
/// transform channels, `["name"]` is a custom property, dotted tails are ignored
/// unless they name a transform channel.
pub fn classify_property_path(path: &str) -> Option<TransformFlags> {
    let tail = path.rsplit('.').next().unwrap_or(path);
    match tail {
        "location" => Some(TransformFlags::LOCATION),
        "scale" => Some(TransformFlags::SCALE),
        "rotation_euler" | "rotation_quaternion" | "rotation_axis_angle" =>
            Some(TransformFlags::ROTATION),
        _ if tail.starts_with("bbone_") => Some(TransformFlags::BBONE),
        _ => None,
    }
}
pub fn is_custom_property_path(path: &str) -> bool {
    // Custom properties have no dot separator and use bracket syntax.
    !path.contains('.') && path.starts_with("[\"") && path.ends_with("\"]")
}
pub fn custom_property_path(name: &str) -> String {
    format!("[\"{}\"]", name.replace('\\', "\\\\").replace('"', "\\\""))
}
#[derive(Clone, Debug, PartialEq)]
pub struct FCurveRef { pub data_path: String, pub array_index: i32 }
pub fn flags_and_fcurves(curves: &[FCurveRef], has_action: bool)
    -> (TransformFlags, Vec<FCurveRef>) {
    if !has_action { return (TransformFlags::default(), Vec::new()); }
    let mut flags = TransformFlags::default();
    let mut kept = Vec::new();
    for c in curves {
        if let Some(f) = classify_property_path(&c.data_path) {
            flags.insert(f); kept.push(c.clone());
        } else if is_custom_property_path(&c.data_path) {
            kept.push(c.clone());
        }
    }
    (flags, kept)
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform { pub location: [f32; 3], pub rotation: [f32; 4], pub scale: [f32; 3] }
#[derive(Clone, Debug, PartialEq)]
pub struct PropertySnapshot { pub name: String, pub values: Vec<f64> }
#[derive(Clone, Debug, PartialEq)]
pub enum SubjectKind { PoseBone { object: String, bone: String }, Object { object: String } }
#[derive(Clone, Debug, PartialEq)]
pub struct SlideSubject {
    pub kind: SubjectKind, pub flags: TransformFlags, pub fcurves: Vec<FCurveRef>,
    pub old_transform: Transform, pub properties: Vec<PropertySnapshot>,
    pub system_properties: Vec<PropertySnapshot>,
}
impl SlideSubject {
    pub fn new(kind: SubjectKind, flags: TransformFlags, current: Transform) -> Self {
        Self { kind, flags, fcurves: Vec::new(), old_transform: current,
               properties: Vec::new(), system_properties: Vec::new() }
    }
    pub fn store_bbone_snapshots(&mut self, values: &BTreeMap<String, Vec<f64>>) {
        if !self.flags.contains(TransformFlags::BBONE) { return; }
        for name in BBONE_PROPERTIES {
            if let Some(v) = values.get(name) {
                self.system_properties.push(PropertySnapshot { name: name.into(), values: v.clone() });
            }
        }
    }
    /// Paths autokey should key, given which channels are animated.
    pub fn autokey_paths(&self, rotation_mode_path: &str) -> Vec<String> {
        let mut p = Vec::new();
        if self.flags.contains(TransformFlags::LOCATION) { p.push("location".into()); }
        if self.flags.contains(TransformFlags::ROTATION) { p.push(rotation_mode_path.into()); }
        if self.flags.contains(TransformFlags::SCALE) { p.push("scale".into()); }
        for s in &self.properties { p.push(custom_property_path(&s.name)); }
        for s in &self.system_properties { p.push(s.name.clone()); }
        p
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum SlideAction {
    RestoreTransform { subject: usize, transform: Transform },
    RestoreProperty { subject: usize, name: String, values: Vec<f64> },
    DepsgraphRefresh { object: String },
    Autokey { subject: usize, paths: Vec<String> },
}
pub fn slide_subjects_reset(subjects: &[SlideSubject]) -> Vec<SlideAction> {
    let mut out = Vec::new();
    for (i, s) in subjects.iter().enumerate() {
        out.push(SlideAction::RestoreTransform { subject: i, transform: s.old_transform });
        for p in s.properties.iter().chain(&s.system_properties) {
            out.push(SlideAction::RestoreProperty { subject: i, name: p.name.clone(), values: p.values.clone() });
        }
    }
    out
}
pub fn slide_subjects_refresh(s: &SlideSubject) -> Vec<SlideAction> {
    let object = match &s.kind {
        SubjectKind::PoseBone { object, .. } | SubjectKind::Object { object } => object.clone(),
    };
    vec![SlideAction::DepsgraphRefresh { object }]
}
pub fn slide_subjects_autokey(subjects: &[SlideSubject], rotation_mode_path: &str) -> Vec<SlideAction> {
    subjects.iter().enumerate().filter(|(_, s)| !s.flags.is_empty() || !s.properties.is_empty())
        .map(|(i, s)| SlideAction::Autokey { subject: i, paths: s.autokey_paths(rotation_mode_path) })
        .collect()
}
/// Animated armature lookup: pose armature of the object, else the object itself
/// when it is an armature; `None` when neither applies.
pub fn animated_armature_ob_get<'a>(object: &'a str, pose_armature: Option<&'a str>,
                                    is_armature: bool) -> Option<&'a str> {
    pose_armature.or(if is_armature { Some(object) } else { None })
}
pub fn slide_subjects_get(bones: Vec<SlideSubject>, objects: Vec<SlideSubject>) -> Vec<SlideSubject> {
    // Pose bones take precedence; objects are only added when no bones selected.
    if bones.is_empty() { objects } else { bones }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn classify() {
        assert_eq!(classify_property_path("pose.bones[\"x\"].location"), Some(TransformFlags::LOCATION));
        assert_eq!(classify_property_path("bbone_rollin"), Some(TransformFlags::BBONE));
        assert_eq!(classify_property_path("hide_viewport"), None);
        assert!(is_custom_property_path("[\"strength\"]"));
        assert_eq!(custom_property_path("a\"b"), "[\"a\\\"b\"]");
    }
    #[test] fn reset_restores() {
        let mut s = SlideSubject::new(SubjectKind::Object { object: "Cube".into() },
            TransformFlags::LOCATION, Transform::default());
        s.properties.push(PropertySnapshot { name: "k".into(), values: vec![1.0] });
        assert_eq!(slide_subjects_reset(&[s]).len(), 2);
    }
}

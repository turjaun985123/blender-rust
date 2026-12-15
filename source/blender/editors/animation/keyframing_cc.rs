//! Keyframe insert/delete/clear operators: the `ANIM_OT_keyframe_*`
//! definition table plus insert/delete/clear logic over stand-in
//! F-Curves and keying sets. RNA path construction from context,
//! menus and notifiers are recorded as [`KeyframingAction`]s.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/keyframing.cc";
pub const ORIGINAL_LINES: u32 = 1732;
pub const STATUS: &str = "written-partial: RNA path construction from context, insert menu invocation and sequencer strip cache invalidation recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorFlag { Register, Undo, Internal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollKind {
    /// `modify_key_op_poll`: editable animation data in context.
    ModifyKey,
    AreaActive,
    SequencerSceneEditable,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: PollKind,
    pub flags: &'static [OperatorFlag],
}
use OperatorFlag::{Internal, Register, Undo};
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Insert Keyframe", idname: "ANIM_OT_keyframe_insert",
        description: "Insert keyframes on the current frame using either the active keying set, or the user preferences",
        poll: PollKind::ModifyKey, flags: &[Register, Undo] },
    OperatorDef { name: "Insert Keyframe (by name)", idname: "ANIM_OT_keyframe_insert_by_name",
        description: "Alternate access to 'Insert Keyframe' for keymaps to use",
        poll: PollKind::ModifyKey, flags: &[Register, Undo] },
    OperatorDef { name: "Insert Keyframe Menu", idname: "ANIM_OT_keyframe_insert_menu",
        description: "Insert Keyframes for specified Keying Set, with menu of available Keying Sets if undefined",
        poll: PollKind::AreaActive, flags: &[Register, Undo] },
    OperatorDef { name: "Delete Keying-Set Keyframe", idname: "ANIM_OT_keyframe_delete",
        description: "Delete keyframes on the current frame for all properties in the specified Keying Set",
        poll: PollKind::ModifyKey, flags: &[Register, Undo] },
    OperatorDef { name: "Delete Keying-Set Keyframe (by name)", idname: "ANIM_OT_keyframe_delete_by_name",
        description: "Alternate access to 'Delete Keyframe' for keymaps to use",
        poll: PollKind::ModifyKey, flags: &[Register, Undo] },
    OperatorDef { name: "Remove Animation", idname: "ANIM_OT_keyframe_clear_v3d",
        description: "Remove all keyframe animation for selected objects",
        poll: PollKind::AreaActive, flags: &[Register, Undo] },
    OperatorDef { name: "Remove Animation", idname: "ANIM_OT_keyframe_clear_vse",
        description: "Remove all keyframe animation for selected strips",
        poll: PollKind::SequencerSceneEditable, flags: &[Register, Undo] },
    OperatorDef { name: "Delete Keyframe", idname: "ANIM_OT_keyframe_delete_vse",
        description: "Remove keyframes on current frame for selected strips",
        poll: PollKind::SequencerSceneEditable, flags: &[Register, Undo] },
    OperatorDef { name: "Delete Keyframe", idname: "ANIM_OT_keyframe_delete_v3d",
        description: "Remove keyframes on current frame for selected objects and bones",
        poll: PollKind::AreaActive, flags: &[Register, Undo] },
    OperatorDef { name: "Insert Keyframe (Buttons)", idname: "ANIM_OT_keyframe_insert_button",
        description: "Insert a keyframe for current UI-active property",
        poll: PollKind::ModifyKey, flags: &[Undo, Internal] },
    OperatorDef { name: "Delete Keyframe (Buttons)", idname: "ANIM_OT_keyframe_delete_button",
        description: "Delete current keyframe of current UI-active property",
        poll: PollKind::ModifyKey, flags: &[Undo, Internal] },
    OperatorDef { name: "Clear Keyframe (Buttons)", idname: "ANIM_OT_keyframe_clear_button",
        description: "Clear all keyframes on the currently active property",
        poll: PollKind::ModifyKey, flags: &[Undo, Internal] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyframingAction {
    NotifyKeyframesChanged,
    TagDepsgraph { owner: String },
    InvalidateStripCaches { strip: String },
    ShowInsertMenu,
    Report { message: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Constant, Linear, Bezier }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Aligned, Vector, Auto, AutoClamped }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub frame: f32,
    pub value: f32,
    pub interpolation: Interpolation,
    pub handle_type: HandleType,
    pub selected: bool,
}
impl Key {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { frame, value, interpolation: Interpolation::Bezier,
               handle_type: HandleType::AutoClamped, selected: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FCurve {
    pub owner: String,
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<Key>,
    pub locked: bool,
    /// Strip name if this curve belongs to a sequencer strip.
    pub strip: Option<String>,
}
impl FCurve {
    pub fn new(owner: &str, rna_path: &str, array_index: i32) -> Self {
        Self { owner: owner.into(), rna_path: rna_path.into(), array_index,
               keys: Vec::new(), locked: false, strip: None }
    }
    pub fn sort_keys(&mut self) {
        self.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame)
            .unwrap_or(std::cmp::Ordering::Equal));
    }
    pub fn key_at(&self, frame: f32) -> Option<&Key> {
        self.keys.iter().find(|k| (k.frame - frame).abs() <= 0.01)
    }
    pub fn evaluate(&self, frame: f32) -> Option<f32> {
        if self.keys.is_empty() { return None; }
        if frame <= self.keys[0].frame { return Some(self.keys[0].value); }
        let last = self.keys[self.keys.len() - 1];
        if frame >= last.frame { return Some(last.value); }
        let i = self.keys.windows(2)
            .position(|w| frame >= w[0].frame && frame <= w[1].frame)?;
        let (a, b) = (self.keys[i], self.keys[i + 1]);
        Some(match a.interpolation {
            Interpolation::Constant => a.value,
            _ => {
                let span = b.frame - a.frame;
                if span.abs() < f32::EPSILON { b.value }
                else { a.value + (b.value - a.value) * (frame - a.frame) / span }
            }
        })
    }
}

/// Auto-handle flags: a curve whose keys are all auto-clamped keeps
/// auto handles on insert; mixed handle types downgrade to free.
pub fn update_autoflags_fcurve(fcurve: &FCurve) -> HandleType {
    if fcurve.keys.iter().all(|k| k.handle_type == HandleType::AutoClamped) {
        HandleType::AutoClamped
    } else if fcurve.keys.iter().all(|k| k.handle_type == HandleType::Auto) {
        HandleType::Auto
    } else {
        HandleType::Free
    }
}

/// Insert (or replace) a key at `frame`; returns true if changed.
/// `only_if_changed` implements the "only insert needed" preference:
/// no key is added when the curve already evaluates to `value`.
pub fn insert_key(fcurve: &mut FCurve, frame: f32, value: f32,
                  only_if_changed: bool) -> bool {
    if fcurve.locked { return false; }
    if only_if_changed {
        if let Some(current) = fcurve.evaluate(frame) {
            if (current - value).abs() <= 1e-6 && fcurve.key_at(frame).is_none() {
                return false;
            }
        }
    }
    if let Some(existing) = fcurve.keys.iter_mut().find(|k| (k.frame - frame).abs() <= 0.01) {
        if (existing.value - value).abs() <= 1e-9 {
            return false;
        }
        existing.value = value;
        return true;
    }
    let mut key = Key::new(frame, value);
    key.handle_type = update_autoflags_fcurve(fcurve);
    if let Some(prev) = fcurve.keys.iter().filter(|k| k.frame < frame).last() {
        key.interpolation = prev.interpolation;
    }
    fcurve.keys.push(key);
    fcurve.sort_keys();
    true
}

/// `ED_keyframes_add`: insert keys for (path, index, value) triples,
/// creating curves as needed. Returns number of keys inserted.
pub fn ed_keyframes_add(curves: &mut Vec<FCurve>, owner: &str, frame: f32,
                        values: &[(&str, i32, f32)], only_if_changed: bool) -> usize {
    let mut inserted = 0;
    for (path, index, value) in values {
        let pos = curves.iter().position(|c| {
            c.owner == owner && c.rna_path == *path && c.array_index == *index
        });
        let curve = match pos {
            Some(i) => &mut curves[i],
            None => {
                curves.push(FCurve::new(owner, path, *index));
                curves.last_mut().expect("just pushed")
            }
        };
        if insert_key(curve, frame, *value, only_if_changed) {
            inserted += 1;
        }
    }
    inserted
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSetPath {
    pub rna_path: String,
    pub array_index: i32, // -1 = all components
    pub group: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSet {
    pub name: String,
    pub idname: String,
    pub paths: Vec<KeyingSetPath>,
}

/// Current property values keyed by (rna_path, array_index), standing
/// in for RNA reads at insert time.
pub type PropertyValues = Vec<(String, i32, f32)>;

pub fn insert_key_with_keyingset(curves: &mut Vec<FCurve>, owner: &str,
                                 keying_set: &KeyingSet, values: &PropertyValues,
                                 frame: f32, only_if_changed: bool)
    -> (usize, Vec<KeyframingAction>) {
    let mut triples: Vec<(&str, i32, f32)> = Vec::new();
    for path in &keying_set.paths {
        for (value_path, index, value) in values {
            if value_path == &path.rna_path
                && (path.array_index < 0 || path.array_index == *index) {
                triples.push((&path.rna_path, *index, *value));
            }
        }
    }
    let inserted = ed_keyframes_add(curves, owner, frame, &triples, only_if_changed);
    let mut actions = Vec::new();
    if inserted > 0 {
        actions.push(KeyframingAction::TagDepsgraph { owner: owner.to_string() });
        actions.push(KeyframingAction::NotifyKeyframesChanged);
    } else {
        actions.push(KeyframingAction::Report {
            message: format!("No keyframes inserted for keying set {}", keying_set.name),
        });
    }
    (inserted, actions)
}

pub fn can_delete_fcurve(fcurve: &FCurve) -> bool { !fcurve.locked }
pub fn can_delete_key(fcurve: &FCurve, frame: f32) -> bool {
    can_delete_fcurve(fcurve) && fcurve.key_at(frame).is_some()
}

/// Delete the key at `frame` from matching curves; empty curves are
/// removed when `remove_empty` (delete-keying-set behaviour).
pub fn delete_key(curves: &mut Vec<FCurve>, frame: f32,
                  paths: Option<&[(&str, i32)]>, remove_empty: bool)
    -> (usize, Vec<KeyframingAction>) {
    let mut deleted = 0;
    let mut actions = Vec::new();
    for curve in curves.iter_mut() {
        let matches = paths.map(|ps| ps.iter().any(|(p, i)| {
            curve.rna_path == *p && (*i < 0 || curve.array_index == *i)
        })).unwrap_or(true);
        if !matches || !can_delete_key(curve, frame) { continue; }
        curve.keys.retain(|k| (k.frame - frame).abs() > 0.01);
        deleted += 1;
        if let Some(strip) = &curve.strip {
            actions.push(KeyframingAction::InvalidateStripCaches { strip: strip.clone() });
        }
    }
    if remove_empty {
        curves.retain(|c| !c.keys.is_empty() || c.locked);
    }
    if deleted > 0 {
        actions.push(KeyframingAction::NotifyKeyframesChanged);
    }
    (deleted, actions)
}

pub fn delete_key_using_keying_set(curves: &mut Vec<FCurve>, keying_set: &KeyingSet,
                                   frame: f32) -> (usize, Vec<KeyframingAction>) {
    let paths: Vec<(&str, i32)> = keying_set.paths.iter()
        .map(|p| (p.rna_path.as_str(), p.array_index)).collect();
    delete_key(curves, frame, Some(&paths), true)
}

/// Clear all animation for the given owners (v3d) or strips (vse).
pub fn clear_animation(curves: &mut Vec<FCurve>, owners: &[&str], strips: &[&str])
    -> (usize, Vec<KeyframingAction>) {
    let before = curves.len();
    let mut actions = Vec::new();
    curves.retain(|c| {
        let owner_match = owners.contains(&c.owner.as_str());
        let strip_match = c.strip.as_deref()
            .map(|s| strips.contains(&s)).unwrap_or(false);
        if (owner_match || strip_match) && !c.locked {
            if let Some(strip) = &c.strip {
                actions.push(KeyframingAction::InvalidateStripCaches {
                    strip: strip.clone(),
                });
            }
            false
        } else {
            true
        }
    });
    let removed = before - curves.len();
    if removed > 0 {
        actions.push(KeyframingAction::NotifyKeyframesChanged);
    }
    (removed, actions)
}

pub fn fcurve_belongs_to_strip(fcurve: &FCurve, strip: &str) -> bool {
    fcurve.strip.as_deref() == Some(strip)
}
pub fn fcurve_is_changed(fcurve: &FCurve, frame: f32, value: f32) -> bool {
    match fcurve.evaluate(frame) {
        Some(current) => (current - value).abs() > 1e-6,
        None => true,
    }
}

/// Context stand-in for poll checks.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyframingContext {
    pub has_editable_animation: bool,
    pub area_active: bool,
    pub sequencer_scene_editable: bool,
    pub has_active_keying_set: bool,
}
pub fn modify_key_op_poll(ctx: &KeyframingContext) -> bool {
    ctx.has_editable_animation
}
pub fn operator_poll(op: &OperatorDef, ctx: &KeyframingContext) -> bool {
    match op.poll {
        PollKind::ModifyKey => modify_key_op_poll(ctx),
        PollKind::AreaActive => ctx.area_active,
        PollKind::SequencerSceneEditable => ctx.sequencer_scene_editable,
    }
}
/// Insert invoke: without an active keying set (and no by-name type),
/// the menu is shown instead of executing directly.
pub fn insert_key_invoke(ctx: &KeyframingContext, keying_set_named: bool)
    -> Vec<KeyframingAction> {
    if !ctx.has_active_keying_set && !keying_set_named {
        vec![KeyframingAction::ShowInsertMenu]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_table_complete() {
        assert_eq!(OPERATORS.len(), 12);
        for idname in ["ANIM_OT_keyframe_insert", "ANIM_OT_keyframe_delete_v3d",
                       "ANIM_OT_keyframe_clear_button"] {
            assert!(operator_by_idname(idname).is_some(), "{idname}");
        }
        let button = operator_by_idname("ANIM_OT_keyframe_insert_button").unwrap();
        assert!(button.flags.contains(&OperatorFlag::Internal));
    }
    #[test]
    fn insert_replace_and_only_if_changed() {
        let mut curve = FCurve::new("Cube", "location", 0);
        assert!(insert_key(&mut curve, 1.0, 0.0, false));
        assert!(insert_key(&mut curve, 11.0, 10.0, false));
        assert!(!insert_key(&mut curve, 6.0, 5.0, true)); // on the line
        assert!(insert_key(&mut curve, 6.0, 7.0, true));
        assert!(insert_key(&mut curve, 6.0, 8.0, false)); // replace
        assert_eq!(curve.keys.len(), 3);
        assert_eq!(curve.key_at(6.0).unwrap().value, 8.0);
        curve.locked = true;
        assert!(!insert_key(&mut curve, 20.0, 0.0, false));
    }
    #[test]
    fn keyingset_insert_and_delete() {
        let ks = KeyingSet {
            name: "LocRot".into(),
            idname: "LocRot".into(),
            paths: vec![
                KeyingSetPath { rna_path: "location".into(), array_index: -1, group: String::new() },
                KeyingSetPath { rna_path: "rotation_euler".into(), array_index: 2, group: String::new() },
            ],
        };
        let values: PropertyValues = vec![
            ("location".into(), 0, 1.0), ("location".into(), 1, 2.0),
            ("location".into(), 2, 3.0), ("rotation_euler".into(), 0, 0.0),
            ("rotation_euler".into(), 2, 1.5),
        ];
        let mut curves = Vec::new();
        let (inserted, actions) =
            insert_key_with_keyingset(&mut curves, "Cube", &ks, &values, 1.0, false);
        assert_eq!(inserted, 4);
        assert_eq!(curves.len(), 4);
        assert!(!actions.is_empty());
        let (deleted, _) = delete_key_using_keying_set(&mut curves, &ks, 1.0);
        assert_eq!(deleted, 4);
        assert!(curves.is_empty());
    }
    #[test]
    fn clear_by_owner_and_strip() {
        let mut curves = vec![
            FCurve::new("Cube", "location", 0),
            FCurve::new("Sphere", "location", 0),
        ];
        let mut strip_curve = FCurve::new("Scene", "strips[\"a\"].alpha", 0);
        strip_curve.strip = Some("a".into());
        curves.push(strip_curve);
        let (removed, actions) = clear_animation(&mut curves, &["Cube"], &["a"]);
        assert_eq!(removed, 2);
        assert_eq!(curves.len(), 1);
        assert!(actions.iter().any(|a| matches!(a,
            KeyframingAction::InvalidateStripCaches { .. })));
    }
    #[test]
    fn poll_and_invoke() {
        let ctx = KeyframingContext {
            has_editable_animation: true, area_active: false,
            sequencer_scene_editable: false, has_active_keying_set: false,
        };
        let insert = operator_by_idname("ANIM_OT_keyframe_insert").unwrap();
        assert!(operator_poll(insert, &ctx));
        let clear = operator_by_idname("ANIM_OT_keyframe_clear_v3d").unwrap();
        assert!(!operator_poll(clear, &ctx));
        assert_eq!(insert_key_invoke(&ctx, false),
                   vec![KeyframingAction::ShowInsertMenu]);
        assert!(insert_key_invoke(&ctx, true).is_empty());
    }
}

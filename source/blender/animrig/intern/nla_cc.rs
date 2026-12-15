//! Rust equivalent of upstream `nla.cc`: NLA strip action/slot assignment
//! and direct keyframe insertion with NLA value remapping.
//! Stand-ins: generic action assignment is modelled locally; RNA/NLA
//! remapping inputs are plain data.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/nla.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: generic slot auto-assignment, RNA resolution and NLA value remapping are simplified local stand-ins";

pub type SlotHandle = i32;
pub const SLOT_UNASSIGNED: SlotHandle = 0;
pub const INSERTKEY_MATRIX: i16 = 1 << 1;
pub const INSERTKEY_NO_USERPREF: i16 = 1 << 6;
pub const FCURVE_PROTECTED: i16 = 1 << 3;

// ActionSlotAssignmentResult (DNA_action_types.h), verified against header.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionSlotAssignmentResult {
    Ok = 0,
    SlotNotFromAction = 1,
    SlotNotSuitable = 2,
    MissingAction = 3,
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub handle: SlotHandle,
    pub identifier: String,
    /// Two-letter ID type this slot suits; empty suits any.
    pub idtype: String,
}
impl Slot {
    pub fn is_suitable_for(&self, animated_id_type: &str) -> bool {
        self.idtype.is_empty() || self.idtype == animated_id_type
    }
}

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub slots: Vec<Slot>,
}
impl Action {
    pub fn slot_for_handle(&self, handle: SlotHandle) -> Option<&Slot> {
        self.slots.iter().find(|s| s.handle == handle)
    }
}

#[derive(Clone, Debug, Default)]
pub struct NlaStrip {
    pub action: Option<Action>,
    pub action_slot_handle: SlotHandle,
    pub last_slot_identifier: String,
}

#[derive(Clone, Debug)]
pub struct AnimatedId {
    pub name: String,
    pub idtype: String,
}

/// Generic assignment stand-in: set/clear the strip's action, trying to
/// auto-pick a slot by last-used identifier, then a virgin suitable slot.
fn generic_assign_action(
    animated_id: &AnimatedId,
    action: Option<Action>,
    strip: &mut NlaStrip,
) -> bool {
    match action {
        None => {
            strip.action = None;
            strip.action_slot_handle = SLOT_UNASSIGNED;
            true
        }
        Some(action) => {
            strip.action_slot_handle = SLOT_UNASSIGNED;
            let by_identifier = action.slots.iter()
                .find(|s| s.identifier == strip.last_slot_identifier
                    && s.is_suitable_for(&animated_id.idtype))
                .map(|s| s.handle);
            // A single never-used ("virgin", XX-prefixed) suitable slot is
            // auto-picked and renamed for the ID type.
            let mut action = action;
            let virgin = action.slots.iter()
                .position(|s| s.identifier.starts_with("XX")
                    && s.is_suitable_for(&animated_id.idtype));
            strip.action_slot_handle = by_identifier.unwrap_or(SLOT_UNASSIGNED);
            if strip.action_slot_handle == SLOT_UNASSIGNED {
                if let Some(index) = virgin {
                    let suffix = action.slots[index].identifier[2..].to_string();
                    action.slots[index].identifier =
                        format!("{}{}", animated_id.idtype, suffix);
                    action.slots[index].idtype = animated_id.idtype.clone();
                    strip.action_slot_handle = action.slots[index].handle;
                }
            }
            if strip.action_slot_handle != SLOT_UNASSIGNED {
                if let Some(slot) = action.slot_for_handle(strip.action_slot_handle) {
                    strip.last_slot_identifier = slot.identifier.clone();
                }
            }
            strip.action = Some(action);
            true
        }
    }
}

fn generic_assign_action_slot(
    slot_handle: Option<SlotHandle>,
    animated_id: &AnimatedId,
    strip: &mut NlaStrip,
) -> ActionSlotAssignmentResult {
    let Some(action) = &strip.action else {
        return ActionSlotAssignmentResult::MissingAction;
    };
    let Some(handle) = slot_handle else {
        strip.action_slot_handle = SLOT_UNASSIGNED;
        return ActionSlotAssignmentResult::Ok;
    };
    let Some(slot) = action.slot_for_handle(handle) else {
        return ActionSlotAssignmentResult::SlotNotFromAction;
    };
    if !slot.is_suitable_for(&animated_id.idtype) {
        return ActionSlotAssignmentResult::SlotNotSuitable;
    }
    strip.action_slot_handle = handle;
    strip.last_slot_identifier = slot.identifier.clone();
    ActionSlotAssignmentResult::Ok
}

/// Assign an action to a strip, with the NLA-specific fallback: if no slot
/// was auto-picked and the action has exactly one suitable slot, use it.
pub fn assign_action(strip: &mut NlaStrip, action: Action, animated_id: &AnimatedId) -> bool {
    if !generic_assign_action(animated_id, Some(action), strip) {
        return false;
    }
    if strip.action_slot_handle == SLOT_UNASSIGNED {
        let single_suitable = strip.action.as_ref().and_then(|action| {
            if action.slots.len() == 1 && action.slots[0].is_suitable_for(&animated_id.idtype) {
                Some(action.slots[0].handle)
            } else {
                None
            }
        });
        if let Some(handle) = single_suitable {
            let result = assign_action_slot(strip, Some(handle), animated_id);
            debug_assert_eq!(result, ActionSlotAssignmentResult::Ok);
        }
    }
    true
}

pub fn unassign_action(strip: &mut NlaStrip, animated_id: &AnimatedId) {
    let ok = generic_assign_action(animated_id, None, strip);
    debug_assert!(ok, "un-assigning an action from an NLA strip should work");
}

pub fn assign_action_slot(
    strip: &mut NlaStrip, slot_handle: Option<SlotHandle>, animated_id: &AnimatedId,
) -> ActionSlotAssignmentResult {
    debug_assert!(strip.action.is_some());
    generic_assign_action_slot(slot_handle, animated_id, strip)
}

pub fn assign_action_slot_handle(
    strip: &mut NlaStrip, slot_handle: SlotHandle, animated_id: &AnimatedId,
) -> ActionSlotAssignmentResult {
    debug_assert!(strip.action.is_some());
    let exists = strip.action.as_ref()
        .map(|a| a.slot_for_handle(slot_handle).is_some()).unwrap_or(false);
    assign_action_slot(strip, if exists { Some(slot_handle) } else { None }, animated_id)
        .max_if_missing(exists)
}

trait MaxIfMissing {
    fn max_if_missing(self, exists: bool) -> Self;
}
impl MaxIfMissing for ActionSlotAssignmentResult {
    fn max_if_missing(self, exists: bool) -> Self {
        if exists { self } else { ActionSlotAssignmentResult::SlotNotFromAction }
    }
}

// ---- Direct keyframe insertion with NLA remapping ----

#[derive(Clone, Debug, Default)]
pub struct ReportList {
    pub reports: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i16,
    pub has_samples: bool,
    pub keys: Vec<(f32, f32)>,
}
impl FCurve {
    pub fn is_keyframable(&self) -> bool {
        self.flag & FCURVE_PROTECTED == 0 && !self.has_samples
    }
}

/// Report indices that were meant to be remapped but failed.
pub fn get_keyframe_values_create_reports(
    reports: &mut ReportList,
    owner_id_name: &str,
    prop_ui_name: &str,
    index: i32,
    count: usize,
    force_all: bool,
    successful_remaps: &[bool],
) {
    let mut failed: Vec<usize> = Vec::new();
    for i in 0..count {
        let intended = index == i as i32 || index == -1 || force_all;
        if !intended || successful_remaps.get(i).copied().unwrap_or(false) {
            continue;
        }
        failed.push(i);
    }
    if failed.is_empty() {
        return;
    }
    let indices: Vec<String> = failed.iter().map(|i| format!("{i}, ")).collect();
    reports.reports.push(format!(
        "Could not insert {} keyframe(s) due to zero NLA influence, base value, or value \
         remapping failed: {}.{} for indices [{}]",
        failed.len(), owner_id_name, prop_ui_name, indices.concat()));
}

/// Remap values through the NLA stack (caller closure) and report failures.
pub fn nla_map_keyframe_values_and_generate_reports(
    values: &mut [f32],
    index: i32,
    owner_id_name: &str,
    prop_ui_name: &str,
    reports: &mut ReportList,
    remap: &mut dyn FnMut(&mut [f32], i32) -> Vec<bool>,
) -> Vec<bool> {
    let successful = remap(values, index);
    get_keyframe_values_create_reports(
        reports, owner_id_name, prop_ui_name, index, values.len(), false, &successful);
    successful
}

pub struct InsertDirectContext<'a> {
    pub owner_id_name: &'a str,
    /// Resolved property values; `None` = RNA path invalid.
    pub property_values: Option<Vec<f32>>,
    pub prop_ui_name: &'a str,
    pub eval_time: f32,
    pub keytype: i8,
    pub flag: i16,
}

/// Insert a keyframe directly, remapping the value through the NLA stack.
/// `remap` stands in for the NLA keyframing context evaluation.
pub fn insert_keyframe_direct(
    reports: &mut ReportList,
    fcu: Option<&mut FCurve>,
    context: &InsertDirectContext,
    remap: &mut dyn FnMut(&mut [f32], i32) -> Vec<bool>,
) -> bool {
    let Some(fcu) = fcu else {
        reports.reports.push("No F-Curve to add keyframes to".into());
        return false;
    };
    if !fcu.is_keyframable() {
        reports.reports.push("FCurve is not keyable. Cannot insert keyframes".into());
        return false;
    }
    let Some(mut values) = context.property_values.clone() else {
        reports.reports.push(format!(
            "Could not insert keyframe, as RNA path is invalid for the given ID \
             (ID = {}, path = {})",
            context.owner_id_name, fcu.rna_path));
        return false;
    };
    let index = fcu.array_index;
    let successful = nla_map_keyframe_values_and_generate_reports(
        &mut values, index, context.owner_id_name, context.prop_ui_name, reports, remap);
    let current_value = if index >= 0 && (index as usize) < values.len() {
        values[index as usize]
    } else {
        0.0
    };
    if !successful.get(index as usize).copied().unwrap_or(false) {
        return false;
    }
    match fcu.keys.iter_mut().find(|(frame, _)| *frame == context.eval_time) {
        Some(key) => key.1 = current_value,
        None => {
            let pos = fcu.keys.iter().position(|(frame, _)| *frame > context.eval_time)
                .unwrap_or(fcu.keys.len());
            fcu.keys.insert(pos, (context.eval_time, current_value));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action_with_slots(slots: Vec<Slot>) -> Action {
        Action { name: "Action".into(), slots }
    }
    fn slot(handle: SlotHandle, identifier: &str, idtype: &str) -> Slot {
        Slot { handle, identifier: identifier.into(), idtype: idtype.into() }
    }
    fn object() -> AnimatedId {
        AnimatedId { name: "OBCube".into(), idtype: "OB".into() }
    }

    #[test]
    fn assign_virgin_slot_renamed() {
        let mut strip = NlaStrip::default();
        let action = action_with_slots(vec![slot(1, "XXSlot", "")]);
        assert!(assign_action(&mut strip, action, &object()));
        assert_eq!(strip.action_slot_handle, 1);
        assert_eq!(strip.last_slot_identifier, "OBSlot");
    }

    #[test]
    fn assign_single_suitable_slot_fallback() {
        // Second strip: slot already renamed, generic code would not pick
        // it, but the NLA fallback picks the single suitable slot.
        let mut strip = NlaStrip::default();
        let action = action_with_slots(vec![slot(1, "OBSlot", "OB")]);
        assert!(assign_action(&mut strip, action, &object()));
        assert_eq!(strip.action_slot_handle, 1);
    }

    #[test]
    fn assign_slot_errors_and_unassign() {
        let mut strip = NlaStrip::default();
        assign_action(&mut strip,
                      action_with_slots(vec![slot(1, "MASlot", "MA"), slot(2, "OBSlot", "OB")]),
                      &object());
        assert_eq!(assign_action_slot(&mut strip, Some(1), &object()),
                   ActionSlotAssignmentResult::SlotNotSuitable);
        assert_eq!(assign_action_slot_handle(&mut strip, 99, &object()),
                   ActionSlotAssignmentResult::SlotNotFromAction);
        assert_eq!(assign_action_slot_handle(&mut strip, 2, &object()),
                   ActionSlotAssignmentResult::Ok);
        unassign_action(&mut strip, &object());
        assert!(strip.action.is_none());
        assert_eq!(strip.action_slot_handle, SLOT_UNASSIGNED);
    }

    #[test]
    fn insert_direct_with_remap_failure() {
        let mut reports = ReportList::default();
        let mut fcu = FCurve {
            rna_path: "location".into(), array_index: 0, flag: 0,
            has_samples: false, keys: Vec::new(),
        };
        let context = InsertDirectContext {
            owner_id_name: "OBCube", property_values: Some(vec![1.0, 2.0, 3.0]),
            prop_ui_name: "Location", eval_time: 5.0, keytype: 0, flag: 0,
        };
        // Remap succeeds and doubles values.
        let ok = insert_keyframe_direct(
            &mut reports, Some(&mut fcu), &context,
            &mut |values, _| {
                for v in values.iter_mut() { *v *= 2.0; }
                vec![true; values.len()]
            });
        assert!(ok);
        assert_eq!(fcu.keys, [(5.0, 2.0)]);
        // Remap fails: no key, warning reported.
        let ok = insert_keyframe_direct(
            &mut reports, Some(&mut fcu), &context,
            &mut |values, _| vec![false; values.len()]);
        assert!(!ok);
        assert!(reports.reports.iter().any(|r| r.contains("zero NLA influence")));
        // Missing FCurve / invalid path.
        assert!(!insert_keyframe_direct(
            &mut reports, None, &context, &mut |v, _| vec![true; v.len()]));
        let invalid = InsertDirectContext { property_values: None, ..context };
        assert!(!insert_keyframe_direct(
            &mut reports, Some(&mut fcu), &invalid, &mut |v, _| vec![true; v.len()]));
    }
}

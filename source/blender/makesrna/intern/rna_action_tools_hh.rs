//! Shared Action Slot access declarations (bodies in rna_animation.cc).
//! Modelled here as working slot assignment over stand-in Action/AnimData:
//! lookup by handle, assignment by slot or handle with validation and
//! slot-name bookkeeping, suitable-slot iteration, and the library-override
//! diff rule for slot handles.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_action_tools.hh";
pub const ORIGINAL_LINES: usize = 81;
pub const STATUS: &str = "written";

pub type SlotHandle = i32;
/// animrig Slot::unassigned handle.
pub const SLOT_UNASSIGNED: SlotHandle = 0;

#[derive(Clone, Debug, PartialEq)]
pub struct ActionSlot {
    pub handle: SlotHandle,
    pub identifier: String,
    pub target_id_type: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub name: String,
    pub slots: Vec<ActionSlot>,
}
impl Action {
    pub fn slot_by_handle(&self, handle: SlotHandle) -> Option<&ActionSlot> {
        self.slots.iter().find(|s| s.handle == handle)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList {
    pub errors: Vec<String>,
}

/// The animated ID plus its action/slot assignment fields.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimatedId {
    pub name: String,
    pub id_type: i32,
    pub action: Option<Action>,
    pub slot_handle: SlotHandle,
    pub slot_name: String,
    pub last_slot_identifier: String,
}

/// Resolve a handle to a slot of the given action; unassigned or unknown
/// handles resolve to None.
pub fn rna_generic_action_slot_get(action: Option<&Action>, handle: SlotHandle) -> Option<&ActionSlot> {
    if handle == SLOT_UNASSIGNED { return None; }
    action.and_then(|a| a.slot_by_handle(handle))
}

/// Assign by slot object. The slot must belong to the already-assigned
/// action; on failure a report is emitted and nothing changes. Passing
/// None clears the assignment.
pub fn rna_generic_action_slot_set(
    slot_to_assign: Option<&ActionSlot>,
    id: &mut AnimatedId,
    reports: &mut ReportList,
) {
    match slot_to_assign {
        None => {
            id.slot_handle = SLOT_UNASSIGNED;
            id.slot_name.clear();
        }
        Some(slot) => {
            let belongs = id.action.as_ref()
                .map(|a| a.slot_by_handle(slot.handle).map(|s| &s.identifier) == Some(&slot.identifier))
                .unwrap_or(false);
            if !belongs {
                reports.errors.push(format!(
                    "Slot '{}' does not belong to the assigned Action", slot.identifier));
                return;
            }
            id.slot_handle = slot.handle;
            id.slot_name = slot.identifier.clone();
            id.last_slot_identifier = slot.identifier.clone();
        }
    }
}

/// Assign by handle. Unassigned always works; any other handle requires an
/// assigned action containing that handle, otherwise the assignment is
/// cleared (auto-selection failure behaviour).
pub fn rna_generic_action_slot_handle_set(handle: SlotHandle, id: &mut AnimatedId) {
    if handle == SLOT_UNASSIGNED {
        id.slot_handle = SLOT_UNASSIGNED;
        id.slot_name.clear();
        return;
    }
    match rna_generic_action_slot_get(id.action.as_ref(), handle) {
        Some(slot) => {
            let identifier = slot.identifier.clone();
            id.slot_handle = handle;
            id.slot_name = identifier.clone();
            id.last_slot_identifier = identifier;
        }
        None => {
            id.slot_handle = SLOT_UNASSIGNED;
            id.slot_name.clear();
        }
    }
}

/// Slots of the assigned action suitable for this ID: target type matches
/// the ID type, or the slot has no specific target type (0).
pub fn rna_iterator_generic_action_suitable_slots(id: &AnimatedId) -> Vec<&ActionSlot> {
    match &id.action {
        None => Vec::new(),
        Some(action) => action.slots.iter()
            .filter(|s| s.target_id_type == 0 || s.target_id_type == id.id_type)
            .collect(),
    }
}

/// Override diff rule: emit a slot-handle override operation when the
/// assigned Action itself differs between reference and local, even if the
/// numeric handle is identical, because the handle then names a different
/// slot. Returns true when an operation should be emitted.
pub fn rna_generic_action_slot_handle_override_diff(
    action_reference: Option<&str>,
    action_local: Option<&str>,
    handle_reference: SlotHandle,
    handle_local: SlotHandle,
) -> bool {
    action_reference != action_local || handle_reference != handle_local
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id_with_action() -> AnimatedId {
        AnimatedId {
            name: "Cube".into(), id_type: 1, slot_handle: SLOT_UNASSIGNED,
            slot_name: String::new(), last_slot_identifier: String::new(),
            action: Some(Action { name: "Walk".into(), slots: vec![
                ActionSlot { handle: 1, identifier: "OBCube".into(), target_id_type: 1 },
                ActionSlot { handle: 2, identifier: "MESh".into(), target_id_type: 2 },
                ActionSlot { handle: 3, identifier: "XXAny".into(), target_id_type: 0 },
            ]}),
        }
    }
    #[test]
    fn get_and_handle_set() {
        let mut id = id_with_action();
        assert_eq!(rna_generic_action_slot_get(id.action.as_ref(), 1).unwrap().identifier, "OBCube");
        assert!(rna_generic_action_slot_get(id.action.as_ref(), SLOT_UNASSIGNED).is_none());
        rna_generic_action_slot_handle_set(1, &mut id);
        assert_eq!(id.slot_name, "OBCube");
        assert_eq!(id.last_slot_identifier, "OBCube");
        rna_generic_action_slot_handle_set(99, &mut id);
        assert_eq!(id.slot_handle, SLOT_UNASSIGNED);
        rna_generic_action_slot_handle_set(3, &mut id);
        rna_generic_action_slot_handle_set(SLOT_UNASSIGNED, &mut id);
        assert!(id.slot_name.is_empty());
    }
    #[test]
    fn slot_set_validates_ownership() {
        let mut id = id_with_action();
        let mut rep = ReportList::default();
        let foreign = ActionSlot { handle: 1, identifier: "OBOther".into(), target_id_type: 1 };
        rna_generic_action_slot_set(Some(&foreign), &mut id, &mut rep);
        assert_eq!(rep.errors.len(), 1);
        assert_eq!(id.slot_handle, SLOT_UNASSIGNED);
        let own = id.action.as_ref().unwrap().slots[0].clone();
        rna_generic_action_slot_set(Some(&own), &mut id, &mut rep);
        assert_eq!(id.slot_handle, 1);
        rna_generic_action_slot_set(None, &mut id, &mut rep);
        assert_eq!(id.slot_handle, SLOT_UNASSIGNED);
    }
    #[test]
    fn suitable_and_override_diff() {
        let id = id_with_action();
        let suitable: Vec<_> = rna_iterator_generic_action_suitable_slots(&id)
            .iter().map(|s| s.handle).collect();
        assert_eq!(suitable, vec![1, 3]);
        assert!(rna_generic_action_slot_handle_override_diff(Some("A"), Some("B"), 1, 1));
        assert!(!rna_generic_action_slot_handle_override_diff(Some("A"), Some("A"), 1, 1));
        assert!(rna_generic_action_slot_handle_override_diff(Some("A"), Some("A"), 1, 2));
    }
}

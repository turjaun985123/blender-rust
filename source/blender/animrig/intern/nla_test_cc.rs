//! Rust equivalent of upstream `nla_test.cc`: slotted-action assignment to
//! NLA strips. Stand-ins: action/strip/ID are owned values with user counts
//! and slot runtime-user tracking.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/nla_test.cc";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written";

pub type SlotHandle = i32;
pub const SLOT_UNASSIGNED: SlotHandle = 0;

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
    pub idtype: String,
    pub runtime_users: Vec<String>,
}
impl Slot {
    fn is_suitable_for(&self, idtype: &str) -> bool {
        self.idtype.is_empty() || self.idtype == idtype
    }
}

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub user_count: i32,
    pub slots: Vec<Slot>,
    last_handle: SlotHandle,
}
impl Action {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), user_count: 0, slots: Vec::new(), last_handle: 0 }
    }
    /// Never-assigned ("virgin") slot with XX identifier prefix.
    pub fn slot_add(&mut self) -> SlotHandle {
        self.last_handle += 1;
        self.slots.push(Slot {
            handle: self.last_handle, identifier: "XXSlot".into(),
            idtype: String::new(), runtime_users: Vec::new(),
        });
        self.last_handle
    }
    pub fn slot_add_for_id(&mut self, id_name: &str, idtype: &str) -> SlotHandle {
        self.last_handle += 1;
        let base = &id_name[2.min(id_name.len())..];
        self.slots.push(Slot {
            handle: self.last_handle,
            identifier: format!("{idtype}{base}"),
            idtype: idtype.into(), runtime_users: Vec::new(),
        });
        self.last_handle
    }
    pub fn slot(&self, handle: SlotHandle) -> Option<&Slot> {
        self.slots.iter().find(|s| s.handle == handle)
    }
    fn slot_mut(&mut self, handle: SlotHandle) -> Option<&mut Slot> {
        self.slots.iter_mut().find(|s| s.handle == handle)
    }
}

#[derive(Clone, Debug, Default)]
pub struct NlaStrip {
    /// Assigned action name (the action itself lives in the fixture).
    pub action_name: Option<String>,
    pub action_slot_handle: SlotHandle,
    pub last_slot_identifier: String,
    pub start: f32,
    pub end: f32,
}

#[derive(Clone, Debug, Default)]
pub struct NlaTrack {
    pub strips: Vec<NlaStrip>,
}

pub struct Fixture {
    pub action: Action,
    pub cube_name: String,
    pub cube_idtype: String,
    pub track: NlaTrack,
}
impl Fixture {
    fn new() -> Self {
        Self {
            action: Action::new("ACAnimatie"),
            cube_name: "OBKubus".into(),
            cube_idtype: "OB".into(),
            track: NlaTrack::default(),
        }
    }
    fn new_strip(&mut self) -> usize {
        // Creation auto-assigns the action without a slot (old flow).
        self.action.user_count += 1;
        self.track.strips.push(NlaStrip {
            action_name: Some(self.action.name.clone()),
            ..NlaStrip::default()
        });
        self.track.strips.len() - 1
    }
    fn register_slot_user(&mut self, strip_index: usize) {
        let handle = self.track.strips[strip_index].action_slot_handle;
        if handle != SLOT_UNASSIGNED {
            if let Some(slot) = self.action.slot_mut(handle) {
                if !slot.runtime_users.contains(&self.cube_name) {
                    slot.runtime_users.push(self.cube_name.clone());
                }
            }
        }
    }
    fn refresh_slot_users(&mut self) {
        for slot in &mut self.action.slots {
            slot.runtime_users.clear();
        }
        for i in 0..self.track.strips.len() {
            self.register_slot_user(i);
        }
    }
    pub fn assign_action(&mut self, strip_index: usize) -> bool {
        let strip = &mut self.track.strips[strip_index];
        if strip.action_name.is_none() {
            self.action.user_count += 1;
            strip.action_name = Some(self.action.name.clone());
        }
        strip.action_slot_handle = SLOT_UNASSIGNED;
        // Auto-pick: last-used identifier, virgin slot, or (NLA fallback)
        // the single suitable slot.
        let last = strip.last_slot_identifier.clone();
        let mut picked = self.action.slots.iter()
            .find(|s| s.identifier == last && s.is_suitable_for(&self.cube_idtype))
            .map(|s| s.handle);
        if picked.is_none() {
            if let Some(slot) = self.action.slots.iter_mut()
                .find(|s| s.identifier.starts_with("XX")
                    && s.is_suitable_for(&self.cube_idtype)) {
                let suffix = slot.identifier[2..].to_string();
                slot.identifier = format!("{}{}", self.cube_idtype, suffix);
                slot.idtype = self.cube_idtype.clone();
                picked = Some(slot.handle);
            }
        }
        if picked.is_none() && self.action.slots.len() == 1
            && self.action.slots[0].is_suitable_for(&self.cube_idtype) {
            picked = Some(self.action.slots[0].handle);
        }
        // Slot named after the ID.
        if picked.is_none() {
            picked = self.action.slots.iter()
                .find(|s| s.identifier == self.cube_name)
                .map(|s| s.handle);
        }
        if let Some(handle) = picked {
            let identifier = self.action.slot(handle).unwrap().identifier.clone();
            let strip = &mut self.track.strips[strip_index];
            strip.action_slot_handle = handle;
            strip.last_slot_identifier = identifier;
        }
        self.refresh_slot_users();
        true
    }
    pub fn unassign_action(&mut self, strip_index: usize) {
        let strip = &mut self.track.strips[strip_index];
        if strip.action_name.is_some() {
            self.action.user_count -= 1;
            strip.action_name = None;
        }
        strip.action_slot_handle = SLOT_UNASSIGNED;
        self.refresh_slot_users();
    }
    pub fn assign_action_slot(
        &mut self, strip_index: usize, slot_handle: Option<SlotHandle>,
    ) -> ActionSlotAssignmentResult {
        if self.track.strips[strip_index].action_name.is_none() {
            return ActionSlotAssignmentResult::MissingAction;
        }
        match slot_handle {
            None => {
                self.track.strips[strip_index].action_slot_handle = SLOT_UNASSIGNED;
                self.refresh_slot_users();
                ActionSlotAssignmentResult::Ok
            }
            Some(handle) => {
                let Some(slot) = self.action.slot(handle) else {
                    return ActionSlotAssignmentResult::SlotNotFromAction;
                };
                if !slot.is_suitable_for(&self.cube_idtype) {
                    return ActionSlotAssignmentResult::SlotNotSuitable;
                }
                let identifier = slot.identifier.clone();
                let strip = &mut self.track.strips[strip_index];
                strip.action_slot_handle = handle;
                strip.last_slot_identifier = identifier;
                self.refresh_slot_users();
                ActionSlotAssignmentResult::Ok
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_slot_to_nla_strip() {
        let mut f = Fixture::new();
        assert_eq!(f.action.user_count, 0);
        let strip = f.new_strip();
        assert_eq!(f.track.strips[strip].action_slot_handle, SLOT_UNASSIGNED);
        assert_eq!(f.track.strips[strip].last_slot_identifier, "");
        f.unassign_action(strip);
        assert!(f.track.strips[strip].action_name.is_none());
        assert_eq!(f.action.user_count, 0);

        // Virgin slot is auto-picked and typed for the cube.
        let virgin = f.action.slot_add();
        assert!(f.assign_action(strip));
        assert_eq!(f.track.strips[strip].action_slot_handle, virgin);
        assert_eq!(f.track.strips[strip].last_slot_identifier,
                   f.action.slot(virgin).unwrap().identifier);
        assert_eq!(f.action.user_count, 1);
        assert_eq!(f.action.slot(virgin).unwrap().idtype, "OB");

        f.unassign_action(strip);
        assert_eq!(f.action.user_count, 0);

        // Slot for this ID is auto-picked by name.
        let slot = f.action.slot_add_for_id(&f.cube_name.clone(), "OB");
        f.track.strips[strip].last_slot_identifier.clear();
        assert!(f.assign_action(strip));
        assert_eq!(f.track.strips[strip].action_slot_handle, slot);
        assert!(f.action.slot(slot).unwrap().runtime_users.contains(&f.cube_name));

        // Unassign slot only: action stays, identifier remembered.
        assert_eq!(f.assign_action_slot(strip, None), ActionSlotAssignmentResult::Ok);
        assert_eq!(f.track.strips[strip].action_slot_handle, SLOT_UNASSIGNED);
        assert_eq!(f.track.strips[strip].last_slot_identifier,
                   f.action.slot(slot).unwrap().identifier);
        assert_eq!(f.action.user_count, 1);
        assert!(!f.action.slot(slot).unwrap().runtime_users.contains(&f.cube_name));

        // Reassign picks the same slot again.
        f.unassign_action(strip);
        assert!(f.assign_action(strip));
        assert_eq!(f.track.strips[strip].action_slot_handle, slot);
        assert!(f.action.slot(slot).unwrap().runtime_users.contains(&f.cube_name));
    }

    #[test]
    fn assign_slot_to_multiple_strips() {
        let mut f = Fixture::new();
        let strip1 = f.new_strip();
        let strip2 = f.new_strip();
        assert_eq!(f.track.strips.len(), 2);
        f.unassign_action(strip1);
        f.unassign_action(strip2);

        let slot = f.action.slot_add();
        assert!(f.assign_action(strip1));
        assert_eq!(f.track.strips[strip1].action_slot_handle, slot);
        assert_eq!(f.action.slot(slot).unwrap().idtype, "OB");

        let other = f.action.slot_add();
        assert_eq!(f.assign_action_slot(strip1, Some(other)),
                   ActionSlotAssignmentResult::Ok);
        assert_eq!(f.track.strips[strip1].action_slot_handle, other);

        assert!(f.assign_action(strip2));
        assert_eq!(f.assign_action_slot(strip2, Some(slot)),
                   ActionSlotAssignmentResult::Ok);
        assert!(f.action.slot(slot).unwrap().runtime_users.contains(&f.cube_name));

        f.unassign_action(strip1);
        assert!(f.action.slot(slot).unwrap().runtime_users.contains(&f.cube_name),
                "second strip still uses the slot");
        f.unassign_action(strip2);
        assert!(!f.action.slot(slot).unwrap().runtime_users.contains(&f.cube_name));
    }
}

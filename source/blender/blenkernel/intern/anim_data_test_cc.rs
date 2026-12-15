//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/anim_data_test.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! The single upstream test, `AnimDataTest.BKE_fcurves_id_cb_test`: one
//! slotted action assigned to two objects, two F-Curves per slot, and
//! `BKE_fcurves_id_cb` must report exactly the curves of the queried ID's
//! slot — including for the second slot, which legacy code paths could miss.
//! The gtest fixture, `Main`, and animrig assignment are a local model with
//! the same shape; the scenario is runnable outside `cfg(test)` via
//! [`run_fcurves_id_cb_scenario`] and asserted in the test module.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anim_data_test.cc";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    /// Slot this curve belongs to (channelbag owner upstream).
    pub slot_handle: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    pub handle: i32,
    /// Identifier derived from the animated ID, e.g. `OBCube`.
    pub identifier: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    pub slots: Vec<Slot>,
    pub fcurves: Vec<FCurve>,
    next_slot_handle: i32,
}

impl Action {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), slots: Vec::new(), fcurves: Vec::new(), next_slot_handle: 1 }
    }

    /// `animrig::assign_action`: find or create the slot for `id_name` and
    /// return its handle. Assigning the same ID twice reuses its slot.
    pub fn assign_to(&mut self, id_name: &str) -> i32 {
        if let Some(slot) = self.slots.iter().find(|slot| slot.identifier == id_name) {
            return slot.handle;
        }
        let handle = self.next_slot_handle;
        self.next_slot_handle += 1;
        self.slots.push(Slot { handle, identifier: id_name.to_owned() });
        handle
    }

    /// `animrig::action_fcurve_ensure`: existing curve for
    /// (slot, path, index) or a newly created one; returns its index.
    pub fn fcurve_ensure(&mut self, slot_handle: i32, rna_path: &str, array_index: i32) -> usize {
        if let Some(index) = self.fcurves.iter().position(|fcu| {
            fcu.slot_handle == slot_handle
                && fcu.rna_path == rna_path
                && fcu.array_index == array_index
        }) {
            return index;
        }
        self.fcurves.push(FCurve {
            rna_path: rna_path.to_owned(),
            array_index,
            slot_handle,
        });
        self.fcurves.len() - 1
    }

    pub fn fcurves_for_slot(&self, slot_handle: i32) -> Vec<&FCurve> {
        self.fcurves.iter().filter(|fcu| fcu.slot_handle == slot_handle).collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnimData {
    pub action_name: Option<String>,
    pub slot_handle: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub name: String,
    pub adt: Option<AnimData>,
}

impl Object {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), adt: None }
    }
}

/// `Main` reduced to the action and objects this test creates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main {
    pub actions: Vec<Action>,
    pub objects: Vec<Object>,
}

impl Main {
    pub fn action_add(&mut self, name: &str) -> usize {
        self.actions.push(Action::new(name));
        self.actions.len() - 1
    }

    pub fn object_add_empty(&mut self, name: &str) -> usize {
        self.objects.push(Object::new(name));
        self.objects.len() - 1
    }

    /// Assign `actions[action]` to `objects[object]`; false when either
    /// index is invalid (upstream `assign_action` failure).
    pub fn assign_action(&mut self, action: usize, object: usize) -> bool {
        if action >= self.actions.len() || object >= self.objects.len() {
            return false;
        }
        let id_name = self.objects[object].name.clone();
        let action_name = self.actions[action].name.clone();
        let handle = self.actions[action].assign_to(&id_name);
        self.objects[object].adt =
            Some(AnimData { action_name: Some(action_name), slot_handle: handle });
        true
    }

    pub fn action_fcurve_ensure(
        &mut self,
        action: usize,
        object: usize,
        rna_path: &str,
        array_index: i32,
    ) -> Option<usize> {
        let handle = self.objects.get(object)?.adt.as_ref()?.slot_handle;
        Some(self.actions.get_mut(action)?.fcurve_ensure(handle, rna_path, array_index))
    }
}

/// `BKE_fcurves_id_cb`: report `(id_name, fcurve)` for every F-Curve meant
/// for this ID — its action slot's curves, in creation order.
pub fn fcurves_id_cb<'a, F: FnMut(&str, &'a FCurve)>(
    bmain: &'a Main,
    object: &Object,
    mut func: F,
) {
    let Some(adt) = &object.adt else { return };
    let Some(action_name) = &adt.action_name else { return };
    let Some(action) = bmain.actions.iter().find(|action| &action.name == action_name) else {
        return;
    };
    for fcu in action.fcurves_for_slot(adt.slot_handle) {
        func(&object.name, fcu);
    }
}

/// Outcome of the upstream scenario, for assertion outside the test harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioReport {
    pub cube_reported_ids: HashSet<String>,
    pub cube_curves: Vec<(String, i32)>,
    pub suzanne_reported_ids: HashSet<String>,
    pub suzanne_curves: Vec<(String, i32)>,
}

/// The upstream test body, with its exact names (unicode included) and
/// curve layout: Cube gets location[1] + scale[2], Suzanne location[0] +
/// scale[1], both in the same action but different slots.
pub fn run_fcurves_id_cb_scenario() -> ScenarioReport {
    let mut bmain = Main::default();
    let action = bmain.action_add("ACÄnimåtië");
    let cube = bmain.object_add_empty("Küüübus");
    let suzanne = bmain.object_add_empty("OBSuzanne");

    assert!(bmain.assign_action(action, cube));
    bmain.action_fcurve_ensure(action, cube, "location", 1).expect("cube loc");
    bmain.action_fcurve_ensure(action, cube, "scale", 2).expect("cube scale");

    assert!(bmain.assign_action(action, suzanne));
    bmain.action_fcurve_ensure(action, suzanne, "location", 0).expect("suzanne loc");
    bmain.action_fcurve_ensure(action, suzanne, "scale", 1).expect("suzanne scale");

    let collect = |bmain: &Main, object: &Object| {
        let mut ids = HashSet::new();
        let mut curves = Vec::new();
        fcurves_id_cb(bmain, object, |id_name, fcu| {
            ids.insert(id_name.to_owned());
            curves.push((fcu.rna_path.clone(), fcu.array_index));
        });
        (ids, curves)
    };
    let (cube_ids, cube_curves) = collect(&bmain, &bmain.objects[cube]);
    let (suzanne_ids, suzanne_curves) = collect(&bmain, &bmain.objects[suzanne]);

    ScenarioReport {
        cube_reported_ids: cube_ids,
        cube_curves,
        suzanne_reported_ids: suzanne_ids,
        suzanne_curves,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fcurves_id_cb_reports_only_own_slot() {
        let report = run_fcurves_id_cb_scenario();
        assert_eq!(report.cube_reported_ids.len(), 1);
        assert!(report.cube_reported_ids.contains("Küüübus"));
        assert_eq!(
            report.cube_curves,
            [("location".to_owned(), 1), ("scale".to_owned(), 2)]
        );
        // Second slot: the case legacy-compatible code could have missed.
        assert_eq!(report.suzanne_reported_ids.len(), 1);
        assert!(report.suzanne_reported_ids.contains("OBSuzanne"));
        assert_eq!(
            report.suzanne_curves,
            [("location".to_owned(), 0), ("scale".to_owned(), 1)]
        );
    }

    #[test]
    fn ensure_is_idempotent_and_unassigned_reports_nothing() {
        let mut bmain = Main::default();
        let action = bmain.action_add("AC");
        let cube = bmain.object_add_empty("OBCube");
        assert!(bmain.assign_action(action, cube));
        let first = bmain.action_fcurve_ensure(action, cube, "location", 0);
        let again = bmain.action_fcurve_ensure(action, cube, "location", 0);
        assert_eq!(first, again);
        assert_eq!(bmain.actions[action].fcurves.len(), 1);

        let lonely = Object::new("OBLonely");
        let mut count = 0;
        fcurves_id_cb(&bmain, &lonely, |_, _| count += 1);
        assert_eq!(count, 0);
    }
}

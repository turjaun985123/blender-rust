//! Rust equivalent of upstream `versioning.cc`: legacy (pre-layered) action
//! conversion and FCurve iteration over IDs.
//! Stand-ins: actions/IDs are owned values; RNA slot assignment is modelled
//! by identifier matching; reports are collected strings.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/versioning.cc";
pub const ORIGINAL_LINES: u32 = 406;
pub const STATUS: &str = "written-partial: RNA slot assignment and readfile runtime tags are local stand-ins";

pub const DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE: i32 = 0x3762_7bf5;
pub const DEFAULT_LEGACY_SLOT_NAME: &str = "Legacy Slot";
pub const DEFAULT_LEGACY_LAYER_NAME: &str = "Legacy Layer";
pub const SLOT_IDENTIFIER_LENGTH_MAX: usize = 64;

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    /// Index into the action's legacy groups, if grouped.
    pub group_index: Option<usize>,
}
impl FCurve {
    pub fn new(rna_path: &str) -> Self {
        Self { rna_path: rna_path.into(), array_index: 0, group_index: None }
    }
}

#[derive(Clone, Debug)]
pub struct ActionGroup {
    pub name: String,
    pub fcurve_range_start: usize,
    pub fcurve_range_length: usize,
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub handle: i32,
    pub identifier: String,
    /// Two-letter ID type, e.g. "OB".
    pub idtype: String,
}
#[derive(Clone, Debug, Default)]
pub struct Channelbag {
    pub fcurves: Vec<FCurve>,
    pub groups: Vec<ActionGroup>,
}
#[derive(Clone, Debug)]
pub struct Strip {
    pub channelbags: HashMap<i32, Channelbag>,
}
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub strips: Vec<Strip>,
}

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    /// Legacy ID root type (two letters); zeroed by conversion.
    pub idroot: String,
    pub last_slot_handle: i32,
    pub layers: Vec<Layer>,
    pub slots: Vec<Slot>,
    /// Legacy (animato) data.
    pub curves: Vec<FCurve>,
    pub groups: Vec<ActionGroup>,
}
impl Action {
    pub fn new_legacy(name: &str, idroot: &str) -> Self {
        Self {
            name: name.into(), idroot: idroot.into(), last_slot_handle: 0,
            layers: Vec::new(), slots: Vec::new(),
            curves: Vec::new(), groups: Vec::new(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty() && self.slots.is_empty()
            && self.curves.is_empty() && self.groups.is_empty()
    }
    fn slot_add(&mut self) -> usize {
        self.last_slot_handle += 1;
        self.slots.push(Slot {
            handle: self.last_slot_handle,
            identifier: String::new(),
            idtype: String::new(),
        });
        self.slots.len() - 1
    }
}

/// Layered if it has layered data, or no legacy data at all. `idroot` is
/// deliberately not consulted (forward-compatibility).
pub fn action_is_layered(action: &Action) -> bool {
    let has_layered_data = !action.layers.is_empty() || !action.slots.is_empty();
    let has_animato_data = !(action.curves.is_empty() && action.groups.is_empty());
    has_layered_data || !has_animato_data
}

pub fn convert_legacy_animato_actions(actions: &mut [Action]) {
    for action in actions.iter_mut() {
        if action_is_layered(action) && !action.is_empty() {
            continue;
        }
        convert_legacy_animato_action(action);
    }
}

pub fn convert_legacy_animato_action(action: &mut Action) {
    debug_assert!(action.layers.is_empty() && action.slots.is_empty());
    let idtype = std::mem::take(&mut action.idroot);
    action.last_slot_handle = DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE;
    let slot_index = action.slot_add();
    let slot_handle = action.slots[slot_index].handle;
    action.slots[slot_index].idtype = idtype.clone();
    action.slots[slot_index].identifier =
        format!("{idtype}{DEFAULT_LEGACY_SLOT_NAME}");

    let legacy_curves = std::mem::take(&mut action.curves);
    let legacy_groups = std::mem::take(&mut action.groups);
    let mut bag = Channelbag::default();
    // Grouped curves first (group order), then ungrouped.
    for (group_index, group) in legacy_groups.iter().enumerate() {
        let start = bag.fcurves.len();
        for fcu in &legacy_curves {
            if fcu.group_index == Some(group_index) {
                bag.fcurves.push(fcu.clone());
            }
        }
        bag.groups.push(ActionGroup {
            name: group.name.clone(),
            fcurve_range_start: start,
            fcurve_range_length: bag.fcurves.len() - start,
        });
    }
    for fcu in &legacy_curves {
        if fcu.group_index.is_none() {
            bag.fcurves.push(fcu.clone());
        }
    }
    debug_assert_eq!(bag.fcurves.len(), legacy_curves.len());
    let mut channelbags = HashMap::new();
    channelbags.insert(slot_handle, bag);
    action.layers.push(Layer {
        name: DEFAULT_LEGACY_LAYER_NAME.into(),
        strips: vec![Strip { channelbags }],
    });
}

/// An action use: direct AnimData assignment or an NLA strip, identified by
/// index into the ID's uses.
#[derive(Clone, Debug)]
pub struct ActionUse {
    /// Index into Main::actions.
    pub action_index: Option<usize>,
    pub slot_handle: i32,
    pub last_slot_identifier: String,
    pub is_nla_strip: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AnimData {
    pub uses: Vec<ActionUse>,
    /// Driver FCurves.
    pub drivers: Vec<FCurve>,
    /// NLA strip action curves (legacy), recursively flattened stand-in.
    pub nla_strip_curves: Vec<FCurve>,
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub idtype: String,
    pub adt: Option<AnimData>,
    /// Embedded node tree ID (index into Main::ids), if any.
    pub nodetree: Option<usize>,
    pub action_assignment_needs_slot: bool,
}
impl Id {
    pub fn new(name: &str, idtype: &str) -> Self {
        Self {
            name: name.into(), idtype: idtype.into(), adt: None,
            nodetree: None, action_assignment_needs_slot: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub actions: Vec<Action>,
}

pub fn tag_action_user_for_slotted_actions_conversion(id: &mut Id) {
    id.action_assignment_needs_slot = true;
}

pub fn tag_action_users_for_slotted_actions_conversion(main: &mut Main) {
    for i in 0..main.ids.len() {
        let uses_action = main.ids[i].adt.as_ref()
            .map(|adt| adt.uses.iter().any(|u| u.action_index.is_some()))
            .unwrap_or(false);
        if uses_action {
            tag_action_user_for_slotted_actions_conversion(&mut main.ids[i]);
        }
        if let Some(tree) = main.ids[i].nodetree {
            let tree_uses = main.ids[tree].adt.as_ref()
                .map(|adt| adt.uses.iter().any(|u| u.action_index.is_some()))
                .unwrap_or(false);
            if tree_uses {
                tag_action_user_for_slotted_actions_conversion(&mut main.ids[tree]);
            }
        }
    }
}

fn generic_slot_for_autoassign<'a>(
    idtype: &str, action: &'a Action, last_used_identifier: &str,
) -> Option<&'a Slot> {
    action.slots.iter()
        .find(|s| s.identifier == last_used_identifier)
        .or_else(|| action.slots.iter().find(|s| {
            s.identifier == format!("{idtype}{DEFAULT_LEGACY_SLOT_NAME}")
        }))
}

/// Assign legacy slots to tagged IDs. Safe to call repeatedly; the tag is
/// intentionally not cleared. Warnings collected in `reports`.
pub fn convert_legacy_action_assignments(main: &mut Main, reports: &mut Vec<String>) {
    for id_index in 0..main.ids.len() {
        let targets: Vec<usize> = {
            let mut targets = Vec::new();
            if main.ids[id_index].action_assignment_needs_slot {
                targets.push(id_index);
            }
            if let Some(tree) = main.ids[id_index].nodetree {
                if main.ids[tree].action_assignment_needs_slot {
                    targets.push(tree);
                }
            }
            targets
        };
        for target in targets {
            let use_count = main.ids[target].adt.as_ref()
                .map(|adt| adt.uses.len()).unwrap_or(0);
            for use_index in 0..use_count {
                let (action_index, slot_handle) = {
                    let use_ = &main.ids[target].adt.as_ref().unwrap().uses[use_index];
                    (use_.action_index, use_.slot_handle)
                };
                let Some(action_index) = action_index else { continue };
                let action = &main.actions[action_index];
                if action.slots.is_empty() {
                    continue;
                }
                if slot_handle != 0
                    && action.slots.iter().any(|s| s.handle == slot_handle) {
                    continue;
                }
                let idtype = main.ids[target].idtype.clone();
                let last_identifier =
                    format!("{idtype}{DEFAULT_LEGACY_SLOT_NAME}");
                let slot = generic_slot_for_autoassign(&idtype, action, &last_identifier)
                    .map(|s| (s.handle, s.identifier.clone()));
                match slot {
                    Some((handle, identifier)) => {
                        let use_ = &mut main.ids[target]
                            .adt.as_mut().unwrap().uses[use_index];
                        use_.slot_handle = handle;
                        use_.last_slot_identifier = identifier;
                    }
                    None => {
                        reports.push(format!(
                            "\"{}\" is using Action \"{}\", which does not have a slot \
                             with identifier \"{}\" or \"{}\". Manually assign the right \
                             action slot to \"{}\".",
                            main.ids[target].name,
                            main.actions[action_index].name,
                            last_identifier,
                            main.ids[target].name,
                            main.ids[target].name));
                    }
                }
            }
        }
    }
}

/// Reorder legacy curves so grouped curves come first (by group), then
/// ungrouped; group channel ranges are rebuilt.
pub fn action_groups_reconstruct(action: &mut Action) {
    debug_assert!(action.layers.is_empty() && action.slots.is_empty());
    let curves = std::mem::take(&mut action.curves);
    let mut ordered = Vec::new();
    for (group_index, group) in action.groups.iter_mut().enumerate() {
        group.fcurve_range_start = ordered.len();
        for fcu in &curves {
            if fcu.group_index == Some(group_index) {
                ordered.push(fcu.clone());
            }
        }
        group.fcurve_range_length = ordered.len() - group.fcurve_range_start;
    }
    for fcu in &curves {
        if fcu.group_index.is_none() {
            ordered.push(fcu.clone());
        }
    }
    action.curves = ordered;
}

/// Visit every legacy FCurve reachable from an ID: assigned/tmp actions,
/// drivers, and NLA strip actions. Callback returning false stops.
pub fn fcurves_id_cb<F: FnMut(&str, &FCurve) -> bool>(
    main: &Main, id_index: usize, callback: &mut F,
) {
    let id = &main.ids[id_index];
    let Some(adt) = &id.adt else { return };
    for use_ in &adt.uses {
        if let Some(action_index) = use_.action_index {
            for fcu in &main.actions[action_index].curves {
                if !callback(&id.name, fcu) { return; }
            }
        }
    }
    for fcu in &adt.drivers {
        if !callback(&id.name, fcu) { return; }
    }
    for fcu in &adt.nla_strip_curves {
        if !callback(&id.name, fcu) { return; }
    }
}

pub fn fcurves_main_cb<F: FnMut(&str, &FCurve)>(main: &Main, callback: &mut F) {
    for i in 0..main.ids.len() {
        fcurves_id_cb(main, i, &mut |name, fcu| {
            callback(name, fcu);
            true
        });
    }
}

pub fn fcurves_for_legacy_action(action: Option<&Action>) -> Vec<FCurve> {
    match action {
        Some(action) => action.curves.clone(),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_action() -> Action {
        let mut action = Action::new_legacy("Walk", "OB");
        action.groups = vec![ActionGroup {
            name: "Legs".into(), fcurve_range_start: 0, fcurve_range_length: 0,
        }];
        let mut grouped = FCurve::new("pose.bones[\"Leg\"].location");
        grouped.group_index = Some(0);
        action.curves = vec![FCurve::new("location"), grouped];
        action
    }

    #[test]
    fn action_is_layered_cases() {
        assert!(!action_is_layered(&legacy_action()));
        assert!(action_is_layered(&Action::new_legacy("Empty", "OB")));
        let mut layered = legacy_action();
        layered.layers.push(Layer { name: "L".into(), strips: Vec::new() });
        assert!(action_is_layered(&layered));
    }

    #[test]
    fn convert_legacy_action() {
        let mut action = legacy_action();
        convert_legacy_animato_action(&mut action);
        assert!(action.curves.is_empty() && action.groups.is_empty());
        assert_eq!(action.idroot, "");
        assert_eq!(action.slots.len(), 1);
        assert_eq!(action.slots[0].identifier, "OBLegacy Slot");
        assert_eq!(action.layers[0].name, "Legacy Layer");
        let bag = &action.layers[0].strips[0]
            .channelbags[&action.slots[0].handle];
        // Grouped curve first.
        assert_eq!(bag.fcurves[0].rna_path, "pose.bones[\"Leg\"].location");
        assert_eq!(bag.groups[0].fcurve_range_length, 1);
        assert!(action_is_layered(&action));
    }

    #[test]
    fn convert_assignments_and_tagging() {
        let mut main = Main::default();
        let mut action = legacy_action();
        convert_legacy_animato_action(&mut action);
        main.actions.push(action);
        let mut id = Id::new("OBCube", "OB");
        id.adt = Some(AnimData {
            uses: vec![ActionUse {
                action_index: Some(0), slot_handle: 0,
                last_slot_identifier: String::new(), is_nla_strip: false,
            }],
            ..AnimData::default()
        });
        main.ids.push(id);
        tag_action_users_for_slotted_actions_conversion(&mut main);
        assert!(main.ids[0].action_assignment_needs_slot);
        let mut reports = Vec::new();
        convert_legacy_action_assignments(&mut main, &mut reports);
        assert!(reports.is_empty());
        assert_eq!(main.ids[0].adt.as_ref().unwrap().uses[0].slot_handle,
                   main.actions[0].slots[0].handle);
        // Idempotent.
        convert_legacy_action_assignments(&mut main, &mut reports);
        assert!(reports.is_empty());
    }

    #[test]
    fn groups_reconstruct_orders_curves() {
        let mut action = legacy_action();
        action_groups_reconstruct(&mut action);
        assert_eq!(action.curves[0].rna_path, "pose.bones[\"Leg\"].location");
        assert_eq!(action.groups[0].fcurve_range_start, 0);
        assert_eq!(action.groups[0].fcurve_range_length, 1);
    }

    #[test]
    fn fcurve_iteration() {
        let mut main = Main::default();
        main.actions.push(legacy_action());
        let mut id = Id::new("OBCube", "OB");
        id.adt = Some(AnimData {
            uses: vec![ActionUse {
                action_index: Some(0), slot_handle: 0,
                last_slot_identifier: String::new(), is_nla_strip: false,
            }],
            drivers: vec![FCurve::new("scale")],
            ..AnimData::default()
        });
        main.ids.push(id);
        let mut paths = Vec::new();
        fcurves_main_cb(&main, &mut |_, fcu| paths.push(fcu.rna_path.clone()));
        assert_eq!(paths.len(), 3);
        assert_eq!(fcurves_for_legacy_action(None).len(), 0);
    }
}

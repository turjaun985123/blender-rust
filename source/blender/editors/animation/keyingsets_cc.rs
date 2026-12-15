//! Keying-set operators: add/remove keying sets and their paths,
//! add/remove the UI-active property (button operators), set-active
//! enum, and keying-set search visiting. RNA property resolution for
//! the button operators is recorded as [`KeyingSetAction`]s; the
//! scene keying-set list logic is substantive.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/keyingsets.cc";
pub const ORIGINAL_LINES: u32 = 741;
pub const STATUS: &str = "written-partial: RNA resolution of UI-active property and enum RNA registration recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollKind {
    /// Scene exists and keying sets are editable.
    DefaultAdd,
    /// Active keying set exists and is editable (not built-in).
    ActiveEdit,
    /// Active keying set has an active path.
    ActivePathEdit,
    /// Context has an active property (button operators).
    Button,
    AreaActive,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: PollKind,
    pub register: bool,
    pub undo: bool,
}
const fn op(name: &'static str, idname: &'static str, description: &'static str,
            poll: PollKind) -> OperatorDef {
    OperatorDef { name, idname, description, poll, register: true, undo: true }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("Add Empty Keying Set", "ANIM_OT_keying_set_add",
       "Add a new (empty) keying set to the active Scene", PollKind::DefaultAdd),
    op("Remove Active Keying Set", "ANIM_OT_keying_set_remove",
       "Remove the active keying set", PollKind::ActiveEdit),
    op("Add Empty Keying Set Path", "ANIM_OT_keying_set_path_add",
       "Add empty path to active keying set", PollKind::ActiveEdit),
    op("Remove Active Keying Set Path", "ANIM_OT_keying_set_path_remove",
       "Remove active Path from active keying set", PollKind::ActivePathEdit),
    op("Add to Keying Set", "ANIM_OT_keyingset_button_add",
       "Add current UI-active property to current keying set", PollKind::Button),
    op("Remove from Keying Set", "ANIM_OT_keyingset_button_remove",
       "Remove current UI-active property from current keying set", PollKind::Button),
    op("Set Active Keying Set", "ANIM_OT_keying_set_active_set",
       "Set a new active keying set", PollKind::AreaActive),
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeyingSetAction {
    NotifyKeyingSetsChanged,
    ResolveActiveProperty { rna_path: String, array_index: i32 },
    Report { message: String },
}

pub mod ks_path_flag {
    pub const WHOLE_ARRAY: u32 = 1 << 0;
}
pub mod ks_flag {
    pub const ABSOLUTE: u32 = 1 << 0;
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSetPath {
    pub id_name: String,
    pub group: String,
    pub rna_path: String,
    pub array_index: i32,
    pub flag: u32,
}
impl KeyingSetPath {
    pub fn empty() -> Self {
        Self { id_name: String::new(), group: String::new(), rna_path: String::new(),
               array_index: 0, flag: 0 }
    }
    pub fn is_empty(&self) -> bool { self.rna_path.is_empty() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSet {
    pub name: String,
    pub idname: String,
    pub description: String,
    pub flag: u32,
    pub paths: Vec<KeyingSetPath>,
    pub active_path_index: i32,
    /// Built-in keying sets (Loc, Rot, ...) cannot be edited/removed.
    pub builtin: bool,
}
impl KeyingSet {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), idname: name.to_string(),
               description: String::new(), flag: 0, paths: Vec::new(),
               active_path_index: 0, builtin: false }
    }
    pub fn active_path(&self) -> Option<&KeyingSetPath> {
        usize::try_from(self.active_path_index).ok()
            .and_then(|i| self.paths.get(i))
    }
    pub fn find_path(&self, rna_path: &str, array_index: i32) -> Option<usize> {
        self.paths.iter().position(|p| {
            p.rna_path == rna_path
                && (p.flag & ks_path_flag::WHOLE_ARRAY != 0
                    || p.array_index == array_index)
        })
    }
}

/// Scene stand-in: keying sets plus active index (-1 = none / built-in
/// selected through the enum only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub keying_sets: Vec<KeyingSet>,
    pub active_keying_set: i32,
}
impl Scene {
    pub fn active(&self) -> Option<&KeyingSet> {
        usize::try_from(self.active_keying_set).ok()
            .and_then(|i| self.keying_sets.get(i))
    }
    pub fn active_mut(&mut self) -> Option<&mut KeyingSet> {
        let i = usize::try_from(self.active_keying_set).ok()?;
        self.keying_sets.get_mut(i)
    }
    /// `ANIM_scene_get_keyingset_index`: index by idname, -1 if absent.
    pub fn keyingset_index(&self, idname: &str) -> i32 {
        self.keying_sets.iter().position(|ks| ks.idname == idname)
            .map(|i| i as i32).unwrap_or(-1)
    }
    pub fn keyingset_from_idname(&self, idname: &str) -> Option<&KeyingSet> {
        self.keying_sets.iter().find(|ks| ks.idname == idname)
    }
}

/// Built-in keying sets offered in the enum before scene-defined ones.
pub fn builtin_keying_sets() -> Vec<KeyingSet> {
    let make = |name: &str, paths: &[&str]| {
        let mut ks = KeyingSet::new(name);
        ks.builtin = true;
        ks.paths = paths.iter().map(|p| KeyingSetPath {
            id_name: String::new(), group: String::new(), rna_path: p.to_string(),
            array_index: 0, flag: ks_path_flag::WHOLE_ARRAY,
        }).collect();
        ks
    };
    vec![
        make("Location", &["location"]),
        make("Rotation", &["rotation_euler", "rotation_quaternion", "rotation_axis_angle"]),
        make("Scaling", &["scale"]),
        make("LocRot", &["location", "rotation_euler", "rotation_quaternion",
                         "rotation_axis_angle"]),
        make("LocRotScale", &["location", "rotation_euler", "rotation_quaternion",
                              "rotation_axis_angle", "scale"]),
        make("DeltaLocation", &["delta_location"]),
        make("DeltaRotation", &["delta_rotation_euler", "delta_rotation_quaternion"]),
        make("DeltaScaling", &["delta_scale"]),
        make("VisualLocation", &["location"]),
        make("VisualRotation", &["rotation_euler", "rotation_quaternion"]),
        make("VisualScaling", &["scale"]),
        make("VisualLocRot", &["location", "rotation_euler", "rotation_quaternion"]),
        make("VisualLocRotScale", &["location", "rotation_euler",
                                    "rotation_quaternion", "scale"]),
        make("Available", &[]),
        make("WholeCharacter", &["location", "rotation_euler", "rotation_quaternion",
                                 "scale"]),
        make("WholeCharacterSelected", &["location", "rotation_euler",
                                         "rotation_quaternion", "scale"]),
    ]
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KeyingSetContext {
    pub has_scene: bool,
    pub scene_editable: bool,
    pub has_active_property: bool,
    pub area_active: bool,
}
pub fn keyingset_poll_default_add(ctx: &KeyingSetContext) -> bool {
    ctx.has_scene && ctx.scene_editable
}
pub fn keyingset_poll_active_edit(ctx: &KeyingSetContext, scene: &Scene) -> bool {
    keyingset_poll_default_add(ctx)
        && scene.active().map(|ks| !ks.builtin).unwrap_or(false)
}
pub fn keyingset_poll_active_path_edit(ctx: &KeyingSetContext, scene: &Scene) -> bool {
    keyingset_poll_active_edit(ctx, scene)
        && scene.active().map(|ks| ks.active_path().is_some()).unwrap_or(false)
}
pub fn operator_poll(op: &OperatorDef, ctx: &KeyingSetContext, scene: &Scene) -> bool {
    match op.poll {
        PollKind::DefaultAdd => keyingset_poll_default_add(ctx),
        PollKind::ActiveEdit => keyingset_poll_active_edit(ctx, scene),
        PollKind::ActivePathEdit => keyingset_poll_active_path_edit(ctx, scene),
        PollKind::Button => ctx.has_active_property && ctx.scene_editable,
        PollKind::AreaActive => ctx.area_active,
    }
}

/// Unique "Keying Set", "Keying Set.001", ... name.
fn unique_name(scene: &Scene, base: &str) -> String {
    if scene.keyingset_index(base) < 0 {
        return base.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if scene.keyingset_index(&candidate) < 0 {
            return candidate;
        }
    }
    base.to_string()
}

/// `add_default_keyingset_exec`.
pub fn add_default_keyingset(scene: &mut Scene) -> Vec<KeyingSetAction> {
    let name = unique_name(scene, "Keying Set");
    scene.keying_sets.push(KeyingSet::new(&name));
    scene.active_keying_set = scene.keying_sets.len() as i32 - 1;
    vec![KeyingSetAction::NotifyKeyingSetsChanged]
}
/// `remove_active_keyingset_exec`; active index clamps to neighbours.
pub fn remove_active_keyingset(scene: &mut Scene) -> Vec<KeyingSetAction> {
    let Some(active) = scene.active() else {
        return vec![KeyingSetAction::Report {
            message: "No active keying set to remove".into(),
        }];
    };
    if active.builtin {
        return vec![KeyingSetAction::Report {
            message: "Built-in keying sets cannot be removed".into(),
        }];
    }
    let index = scene.active_keying_set as usize;
    scene.keying_sets.remove(index);
    if scene.keying_sets.is_empty() {
        scene.active_keying_set = -1;
    } else if scene.active_keying_set >= scene.keying_sets.len() as i32 {
        scene.active_keying_set = scene.keying_sets.len() as i32 - 1;
    }
    vec![KeyingSetAction::NotifyKeyingSetsChanged]
}
/// `add_empty_ks_path_exec`.
pub fn add_empty_ks_path(scene: &mut Scene) -> Vec<KeyingSetAction> {
    match scene.active_mut() {
        Some(ks) if !ks.builtin => {
            ks.paths.push(KeyingSetPath::empty());
            ks.active_path_index = ks.paths.len() as i32 - 1;
            vec![KeyingSetAction::NotifyKeyingSetsChanged]
        }
        _ => vec![KeyingSetAction::Report {
            message: "No editable active keying set".into(),
        }],
    }
}
/// `remove_active_ks_path_exec`.
pub fn remove_active_ks_path(scene: &mut Scene) -> Vec<KeyingSetAction> {
    match scene.active_mut() {
        Some(ks) if !ks.builtin && ks.active_path().is_some() => {
            let index = ks.active_path_index as usize;
            ks.paths.remove(index);
            if ks.paths.is_empty() {
                ks.active_path_index = 0;
            } else if ks.active_path_index >= ks.paths.len() as i32 {
                ks.active_path_index = ks.paths.len() as i32 - 1;
            }
            vec![KeyingSetAction::NotifyKeyingSetsChanged]
        }
        _ => vec![KeyingSetAction::Report {
            message: "No active keying set path to remove".into(),
        }],
    }
}

/// Button add: add the UI-active property to the active keying set,
/// creating a default keying set first if none is active. Duplicate
/// paths are not added twice.
pub fn add_keyingset_button(scene: &mut Scene, rna_path: &str, array_index: i32,
                            whole_array: bool) -> Vec<KeyingSetAction> {
    let mut actions = vec![KeyingSetAction::ResolveActiveProperty {
        rna_path: rna_path.to_string(), array_index,
    }];
    if scene.active().map(|ks| ks.builtin).unwrap_or(true) {
        actions.extend(add_default_keyingset(scene));
    }
    if let Some(ks) = scene.active_mut() {
        if ks.find_path(rna_path, array_index).is_none() {
            ks.paths.push(KeyingSetPath {
                id_name: String::new(),
                group: String::new(),
                rna_path: rna_path.to_string(),
                array_index,
                flag: if whole_array { ks_path_flag::WHOLE_ARRAY } else { 0 },
            });
            ks.active_path_index = ks.paths.len() as i32 - 1;
        }
    }
    actions.push(KeyingSetAction::NotifyKeyingSetsChanged);
    actions
}
/// Button remove: drop the UI-active property from the active set.
pub fn remove_keyingset_button(scene: &mut Scene, rna_path: &str, array_index: i32)
    -> Vec<KeyingSetAction> {
    let mut actions = vec![KeyingSetAction::ResolveActiveProperty {
        rna_path: rna_path.to_string(), array_index,
    }];
    let mut removed = false;
    if let Some(ks) = scene.active_mut() {
        if !ks.builtin {
            if let Some(index) = ks.find_path(rna_path, array_index) {
                ks.paths.remove(index);
                removed = true;
                if ks.active_path_index >= ks.paths.len() as i32 && !ks.paths.is_empty() {
                    ks.active_path_index = ks.paths.len() as i32 - 1;
                }
            }
        }
    }
    if removed {
        actions.push(KeyingSetAction::NotifyKeyingSetsChanged);
    } else {
        actions.push(KeyingSetAction::Report {
            message: format!("Property {rna_path} not in active keying set"),
        });
    }
    actions
}

/// Enum items for set-active: built-ins first, then scene sets.
/// Values are indices into the combined list.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSetEnumItem {
    pub value: i32,
    pub identifier: String,
    pub name: String,
    pub builtin: bool,
}
pub fn build_keyingset_enum(scene: &Scene) -> Vec<KeyingSetEnumItem> {
    let mut items = Vec::new();
    for (i, ks) in builtin_keying_sets().iter().enumerate() {
        items.push(KeyingSetEnumItem {
            value: i as i32, identifier: ks.idname.clone(),
            name: ks.name.clone(), builtin: true,
        });
    }
    let offset = items.len() as i32;
    for (i, ks) in scene.keying_sets.iter().enumerate() {
        items.push(KeyingSetEnumItem {
            value: offset + i as i32, identifier: ks.idname.clone(),
            name: ks.name.clone(), builtin: false,
        });
    }
    items
}
/// `ANIM_keyingset_get_from_enum_type` / set-active exec: selecting a
/// built-in clears the scene active index; a scene set activates it.
pub fn set_active_from_enum(scene: &mut Scene, enum_value: i32) -> Vec<KeyingSetAction> {
    let items = build_keyingset_enum(scene);
    match items.iter().find(|item| item.value == enum_value) {
        Some(item) if item.builtin => {
            scene.active_keying_set = -1;
            vec![KeyingSetAction::NotifyKeyingSetsChanged]
        }
        Some(item) => {
            scene.active_keying_set = scene.keyingset_index(&item.identifier);
            vec![KeyingSetAction::NotifyKeyingSetsChanged]
        }
        None => vec![KeyingSetAction::Report {
            message: format!("Unknown keying set enum value {enum_value}"),
        }],
    }
}

/// Search visiting: every keying set (built-in + scene) whose name or
/// idname contains the query, case-insensitively.
pub fn keyingset_visit_for_search(scene: &Scene, query: &str) -> Vec<KeyingSetEnumItem> {
    let query = query.to_lowercase();
    build_keyingset_enum(scene)
        .into_iter()
        .filter(|item| query.is_empty()
            || item.name.to_lowercase().contains(&query)
            || item.identifier.to_lowercase().contains(&query))
        .collect()
}
pub fn keyingset_context_ok_poll(ctx: &KeyingSetContext) -> bool {
    ctx.has_scene && ctx.area_active
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> KeyingSetContext {
        KeyingSetContext { has_scene: true, scene_editable: true,
                           has_active_property: true, area_active: true }
    }
    #[test]
    fn operator_table_and_polls() {
        assert_eq!(OPERATORS.len(), 7);
        let scene = Scene::default();
        let add = operator_by_idname("ANIM_OT_keying_set_add").unwrap();
        assert!(operator_poll(add, &ctx(), &scene));
        let remove = operator_by_idname("ANIM_OT_keying_set_remove").unwrap();
        assert!(!operator_poll(remove, &ctx(), &scene)); // no active set
    }
    #[test]
    fn add_remove_keying_sets() {
        let mut scene = Scene::default();
        add_default_keyingset(&mut scene);
        add_default_keyingset(&mut scene);
        assert_eq!(scene.keying_sets[0].name, "Keying Set");
        assert_eq!(scene.keying_sets[1].name, "Keying Set.001");
        assert_eq!(scene.active_keying_set, 1);
        remove_active_keyingset(&mut scene);
        assert_eq!(scene.keying_sets.len(), 1);
        assert_eq!(scene.active_keying_set, 0);
        remove_active_keyingset(&mut scene);
        assert_eq!(scene.active_keying_set, -1);
        assert!(matches!(remove_active_keyingset(&mut scene)[0],
                         KeyingSetAction::Report { .. }));
    }
    #[test]
    fn paths_and_button_ops() {
        let mut scene = Scene::default();
        // Button add with no active set creates one.
        add_keyingset_button(&mut scene, "location", 0, true);
        assert_eq!(scene.keying_sets.len(), 1);
        assert_eq!(scene.active().unwrap().paths.len(), 1);
        // Duplicate not added.
        add_keyingset_button(&mut scene, "location", 1, true);
        assert_eq!(scene.active().unwrap().paths.len(), 1);
        add_empty_ks_path(&mut scene);
        assert_eq!(scene.active().unwrap().paths.len(), 2);
        remove_active_ks_path(&mut scene);
        assert_eq!(scene.active().unwrap().paths.len(), 1);
        remove_keyingset_button(&mut scene, "location", 2);
        assert!(scene.active().unwrap().paths.is_empty());
    }
    #[test]
    fn enum_and_search() {
        let mut scene = Scene::default();
        add_default_keyingset(&mut scene);
        let items = build_keyingset_enum(&scene);
        assert_eq!(items.len(), builtin_keying_sets().len() + 1);
        assert!(items[0].builtin);
        let scene_value = items.last().unwrap().value;
        set_active_from_enum(&mut scene, 0); // built-in
        assert_eq!(scene.active_keying_set, -1);
        set_active_from_enum(&mut scene, scene_value);
        assert_eq!(scene.active_keying_set, 0);
        let found = keyingset_visit_for_search(&scene, "locrot");
        assert!(found.iter().any(|i| i.identifier == "LocRot"));
        assert!(keyingset_visit_for_search(&scene, "nope").is_empty());
    }
    #[test]
    fn builtin_not_editable() {
        let mut scene = Scene::default();
        scene.keying_sets.push(builtin_keying_sets()[0].clone());
        scene.active_keying_set = 0;
        assert!(!keyingset_poll_active_edit(&ctx(), &scene));
        assert!(matches!(remove_active_keyingset(&mut scene)[0],
                         KeyingSetAction::Report { .. }));
        assert_eq!(scene.keying_sets.len(), 1);
    }
}

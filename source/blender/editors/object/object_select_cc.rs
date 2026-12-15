//! Object selection: base select/activate API and select operators.
//! Mirrors `object_select.cc`: `base_select` modes, deselect-all with
//! toggle/invert and viewport type exclusion, jump-to-object priority,
//! and the by-type / linked / grouped / all / same-collection / mirror /
//! more / less / random operators over a stand-in view layer.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_select.cc";
pub const ORIGINAL_LINES: u32 = 1476;
pub const STATUS: &str =
    "written-partial: depsgraph/view-layer sync, message-bus publishing, edit-mode exit and outliner reveal omitted; selection logic and operator guards written over stand-ins";

pub const BASE_SELECTED: u32 = 1 << 0;
pub const BASE_SELECTABLE: u32 = 1 << 1;
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: u32 = 1 << 2;
pub const BASE_VISIBLE: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh, Curve, Surface, Meta, Font, Armature, Lattice, Empty,
    Light, Camera, Speaker, LightProbe, GreasePencil, Volume, PointCloud, Curves,
}
impl ObjectType {
    pub fn bit(self) -> u32 { 1 << (self as u32) }
}

#[derive(Clone, Debug)]
pub struct Base {
    pub name: String,
    pub ob_type: ObjectType,
    pub flag: u32,
    /// Object-data identity (shared data => same id).
    pub data_id: u64,
    pub material_ids: Vec<u64>,
    pub instance_collection: Option<u64>,
    pub particle_system: Option<u64>,
    pub library: Option<u64>,
    pub data_library: Option<u64>,
    pub parent: Option<usize>,
    pub collections: Vec<u64>,
    pub hook_targets: Vec<usize>,
    pub pass_index: i32,
    pub color: [f32; 4],
    pub light_type: Option<&'static str>,
    pub in_edit_mode: bool,
    pub flag_synced: bool,
}
impl Base {
    pub fn new(name: &str, ob_type: ObjectType) -> Self {
        Self { name: name.into(), ob_type,
               flag: BASE_SELECTABLE | BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT | BASE_VISIBLE,
               data_id: 0, material_ids: Vec::new(), instance_collection: None,
               particle_system: None, library: None, data_library: None, parent: None,
               collections: Vec::new(), hook_targets: Vec::new(), pass_index: 0,
               color: [1.0, 1.0, 1.0, 1.0], light_type: None, in_edit_mode: false,
               flag_synced: false }
    }
    pub fn selected(&self) -> bool { self.flag & BASE_SELECTED != 0 }
    pub fn selectable(&self) -> bool { self.flag & BASE_SELECTABLE != 0 }
    pub fn visible(&self) -> bool { self.flag & BASE_VISIBLE != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { Select, Deselect, Invert }

pub fn base_select(base: &mut Base, mode: SelectMode) {
    let mode = match mode {
        SelectMode::Invert => if base.selected() { SelectMode::Deselect } else { SelectMode::Select },
        m => m,
    };
    match mode {
        SelectMode::Select => { if base.selectable() { base.flag |= BASE_SELECTED; } }
        SelectMode::Deselect => { base.flag &= !BASE_SELECTED; }
        SelectMode::Invert => unreachable!(),
    }
    base.flag_synced = true; // BKE_scene_object_base_flag_sync_from_base
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub bases: Vec<Base>,
    pub active: Option<usize>,
    pub active_notified: bool,
    pub select_recalc_tagged: bool,
    pub selection_notified: bool,
}
impl ViewLayer {
    pub fn base_active_refresh(&mut self) {
        self.active_notified = true;
        self.select_recalc_tagged = true;
    }
    pub fn base_activate(&mut self, index: usize) {
        self.active = Some(index);
        self.base_active_refresh();
    }
    /// Activating an object that cannot share the current edit mode
    /// (not in edit mode, or different type than the edit object)
    /// exits edit mode first.
    pub fn base_activate_with_mode_exit_if_needed(&mut self, index: usize) -> bool {
        let edit = self.bases.iter().position(|b| b.in_edit_mode);
        let mut exited = false;
        if let Some(e) = edit {
            let target = &self.bases[index];
            if !target.in_edit_mode || self.bases[e].ob_type != target.ob_type {
                for b in &mut self.bases { b.in_edit_mode = false; }
                exited = true;
            }
        }
        self.base_activate(index);
        exited
    }
    pub fn selected_indices(&self) -> Vec<usize> {
        self.bases.iter().enumerate().filter(|(_, b)| b.selected()).map(|(i, _)| i).collect()
    }
    fn children_of(&self, parent: usize) -> Vec<usize> {
        self.bases.iter().enumerate()
            .filter(|(_, b)| b.parent == Some(parent)).map(|(i, _)| i).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Select, Deselect, Invert, Toggle }

/// `base_deselect_all_ex`: visible bases only, honouring the viewport's
/// excluded object types. Toggle becomes deselect if anything is
/// selected, else select. Returns (changed, any_visible).
pub fn base_deselect_all_ex(
    vl: &mut ViewLayer, action: SelectAction, type_exclude_mask: u32,
) -> (bool, bool) {
    let excluded = |b: &Base| type_exclude_mask & b.ob_type.bit() != 0;
    let action = if action == SelectAction::Toggle {
        if vl.bases.iter().any(|b| b.visible() && !excluded(b) && b.selected()) {
            SelectAction::Deselect
        } else { SelectAction::Select }
    } else { action };
    let (mut changed, mut any_visible) = (false, false);
    for base in &mut vl.bases {
        if !base.visible() || excluded(base) { continue; }
        any_visible = true;
        match action {
            SelectAction::Select if !base.selected() => {
                base_select(base, SelectMode::Select); changed = true;
            }
            SelectAction::Deselect if base.selected() => {
                base_select(base, SelectMode::Deselect); changed = true;
            }
            SelectAction::Invert => {
                base_select(base, SelectMode::Invert); changed = true;
            }
            _ => {}
        }
    }
    (changed, any_visible)
}

pub fn get_base_select_priority(base: &Base) -> i32 {
    if base.flag & BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT != 0 {
        if base.selectable() { 3 } else { 2 }
    } else { 1 }
}

/// `find_first_by_data_id`: active object first, then any selected,
/// then the highest-priority base using that data.
pub fn find_first_by_data_id(vl: &ViewLayer, data_id: u64) -> Option<usize> {
    if let Some(a) = vl.active {
        if vl.bases.get(a).map(|b| b.data_id) == Some(data_id) { return Some(a); }
    }
    let (mut best, mut best_priority) = (None, 0);
    for (i, base) in vl.bases.iter().enumerate() {
        if base.data_id != data_id { continue; }
        if base.selected() { return Some(i); }
        let p = get_base_select_priority(base);
        if p > best_priority { best_priority = p; best = Some(i); }
    }
    best
}

/// `jump_to_object`: select + activate, deselecting the rest unless the
/// object is already the sole selection. False if not in the layer.
pub fn jump_to_object(vl: &mut ViewLayer, index: usize) -> bool {
    if index >= vl.bases.len() { return false; }
    if vl.selected_indices() != vec![index] {
        base_deselect_all_ex(vl, SelectAction::Deselect, 0);
        base_select(&mut vl.bases[index], SelectMode::Select);
    }
    vl.base_activate(index);
    vl.selection_notified = true;
    true
}

/// `jump_to_bone`: like jump-to-object, plus the bone must exist.
pub fn jump_to_bone(vl: &mut ViewLayer, index: usize, bone_name: &str, bones: &[&str]) -> bool {
    if !bones.contains(&bone_name) { return false; }
    jump_to_object(vl, index)
}

pub fn objects_selectable_poll(vl: &ViewLayer) -> bool {
    vl.bases.iter().any(|b| b.visible() && b.selectable())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

fn finish(vl: &mut ViewLayer, changed: bool) -> OperatorStatus {
    if changed { vl.selection_notified = true; }
    OperatorStatus::Finished
}

pub fn select_by_type_exec(
    vl: &mut ViewLayer, ob_type: ObjectType, extend: bool,
) -> OperatorStatus {
    if !extend { base_deselect_all_ex(vl, SelectAction::Deselect, 0); }
    let mut changed = false;
    for base in &mut vl.bases {
        if base.visible() && base.ob_type == ob_type && !base.selected() {
            base_select(base, SelectMode::Select);
            changed = true;
        }
    }
    finish(vl, changed || !extend)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkedType {
    ObjectIpo, ObjectData, Material, InstancedCollection,
    ParticleSystem, Library, LibraryObjectData,
}
impl LinkedType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[
            ("IPO", "Object IPO"), ("OBDATA", "Object Data"), ("MATERIAL", "Material"),
            ("DUPGROUP", "Instanced Collection"), ("PARTICLE", "Particle System"),
            ("LIBRARY", "Library"), ("LIBRARY_OBDATA", "Library (Object Data)"),
        ]
    }
}

/// Select every visible base linked to the active one by `kind`.
/// Returns false when the active object lacks the linked data.
pub fn select_linked_by(vl: &mut ViewLayer, kind: LinkedType) -> bool {
    let Some(active) = vl.active else { return false };
    let src = vl.bases[active].clone();
    let matches = |b: &Base| -> bool {
        match kind {
            LinkedType::ObjectData => src.data_id != 0 && b.data_id == src.data_id,
            LinkedType::Material => b.material_ids.iter().any(|m| src.material_ids.contains(m)),
            LinkedType::InstancedCollection =>
                src.instance_collection.is_some() && b.instance_collection == src.instance_collection,
            LinkedType::ParticleSystem =>
                src.particle_system.is_some() && b.particle_system == src.particle_system,
            LinkedType::Library => src.library.is_some() && b.library == src.library,
            LinkedType::LibraryObjectData =>
                src.data_library.is_some() && b.data_library == src.data_library,
            LinkedType::ObjectIpo => false, // legacy animation data, no stand-in
        }
    };
    let mut any = false;
    for base in &mut vl.bases {
        if base.visible() && matches(base) {
            base_select(base, SelectMode::Select);
            any = true;
        }
    }
    any
}

pub fn select_linked_exec(vl: &mut ViewLayer, kind: LinkedType, extend: bool) -> OperatorStatus {
    if vl.active.is_none() { return OperatorStatus::Cancelled; }
    if !extend { base_deselect_all_ex(vl, SelectAction::Deselect, 0); }
    let changed = select_linked_by(vl, kind);
    finish(vl, changed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupedType {
    ChildrenRecursive, ImmediateChildren, Parent, Siblings, Type,
    Collection, Hook, Pass, Color, KeyingSet, LightType,
}
impl GroupedType {
    pub fn items() -> &'static [(&'static str, &'static str)] {
        &[
            ("CHILDREN_RECURSIVE", "Children"), ("CHILDREN", "Immediate Children"),
            ("PARENT", "Parent"), ("SIBLINGS", "Siblings"), ("TYPE", "Type"),
            ("COLLECTION", "Collection"), ("HOOK", "Hook"), ("PASS", "Pass"),
            ("COLOR", "Color"), ("KEYINGSET", "Keying Set"), ("LIGHT_TYPE", "Light Type"),
        ]
    }
}

pub fn select_grouped_exec(
    vl: &mut ViewLayer, kind: GroupedType, extend: bool, reports: &mut Vec<String>,
) -> OperatorStatus {
    let Some(active) = vl.active else { return OperatorStatus::Cancelled };
    if !extend { base_deselect_all_ex(vl, SelectAction::Deselect, 0); }
    let src = vl.bases[active].clone();
    let mut targets: Vec<usize> = Vec::new();
    match kind {
        GroupedType::ImmediateChildren => targets = vl.children_of(active),
        GroupedType::ChildrenRecursive => {
            let mut stack = vl.children_of(active);
            while let Some(i) = stack.pop() {
                targets.push(i);
                stack.extend(vl.children_of(i));
            }
        }
        GroupedType::Parent => { if let Some(p) = src.parent { targets.push(p); } }
        GroupedType::Siblings => {
            if let Some(p) = src.parent {
                targets = vl.children_of(p).into_iter().filter(|&i| i != active).collect();
            }
        }
        GroupedType::Type => targets = vl.bases.iter().enumerate()
            .filter(|(_, b)| b.ob_type == src.ob_type).map(|(i, _)| i).collect(),
        GroupedType::Collection => {
            if src.collections.is_empty() {
                reports.push("Active object is not in any collection".into());
                return OperatorStatus::Cancelled;
            }
            targets = vl.bases.iter().enumerate()
                .filter(|(_, b)| b.collections.iter().any(|c| src.collections.contains(c)))
                .map(|(i, _)| i).collect();
        }
        GroupedType::Hook => targets = src.hook_targets.clone(),
        GroupedType::Pass => targets = vl.bases.iter().enumerate()
            .filter(|(_, b)| b.pass_index == src.pass_index).map(|(i, _)| i).collect(),
        GroupedType::Color => targets = vl.bases.iter().enumerate()
            .filter(|(_, b)| b.color == src.color).map(|(i, _)| i).collect(),
        GroupedType::LightType => targets = vl.bases.iter().enumerate()
            .filter(|(_, b)| b.ob_type == ObjectType::Light && b.light_type == src.light_type)
            .map(|(i, _)| i).collect(),
        GroupedType::KeyingSet => {
            reports.push("No active keying set".into());
            return OperatorStatus::Cancelled;
        }
    }
    let mut changed = false;
    for i in targets {
        if vl.bases[i].visible() && !vl.bases[i].selected() {
            base_select(&mut vl.bases[i], SelectMode::Select);
            changed = true;
        }
    }
    finish(vl, changed)
}

pub fn select_all_exec(
    vl: &mut ViewLayer, action: SelectAction, type_exclude_mask: u32,
) -> OperatorStatus {
    let (changed, any_visible) = base_deselect_all_ex(vl, action, type_exclude_mask);
    if !any_visible { return OperatorStatus::Cancelled; }
    finish(vl, changed)
}

pub fn select_same_collection_exec(vl: &mut ViewLayer, collection: u64) -> OperatorStatus {
    let mut changed = false;
    for base in &mut vl.bases {
        if base.visible() && base.collections.contains(&collection) && !base.selected() {
            base_select(base, SelectMode::Select);
            changed = true;
        }
    }
    if changed { finish(vl, true) } else { OperatorStatus::Cancelled }
}

/// Mirror name: swap L/R (also `.L`/`.R`, `_L`/`_R`, `left`/`right`)
/// affixes, as in "L.sword" <-> "R.sword".
pub fn mirror_name(name: &str) -> Option<String> {
    for (a, b) in [("L.", "R."), ("R.", "L."), (".L", ".R"), (".R", ".L"),
                   ("_L", "_R"), ("_R", "_L"), ("left", "right"), ("right", "left"),
                   ("Left", "Right"), ("Right", "Left")] {
        if let Some(pos) = name.find(a) {
            // Single-letter affixes must sit at a word boundary.
            let boundary = a.len() > 2
                || pos == 0 || pos + a.len() == name.len()
                || !name.as_bytes()[pos + a.len() - 1].is_ascii_alphanumeric();
            if boundary {
                return Some(format!("{}{}{}", &name[..pos], b, &name[pos + a.len()..]));
            }
        }
    }
    None
}

pub fn select_mirror_exec(vl: &mut ViewLayer, extend: bool) -> OperatorStatus {
    let selected = vl.selected_indices();
    if !extend { base_deselect_all_ex(vl, SelectAction::Deselect, 0); }
    let mut changed = false;
    for i in selected {
        if let Some(mirror) = mirror_name(&vl.bases[i].name.clone()) {
            if let Some(j) = vl.bases.iter().position(|b| b.name == mirror) {
                if vl.bases[j].visible() && !vl.bases[j].selected() {
                    base_select(&mut vl.bases[j], SelectMode::Select);
                    changed = true;
                }
            }
        }
    }
    finish(vl, changed)
}

/// Select More: add parents and children of the current selection.
/// Select Less: drop selected objects at the boundary (no selected
/// parent or no selected child in the chain).
pub fn select_more_less(vl: &mut ViewLayer, select: bool) -> bool {
    let selected: Vec<usize> = vl.selected_indices();
    if selected.is_empty() { return false; }
    let mut changed = false;
    if select {
        let mut add: Vec<usize> = Vec::new();
        for &i in &selected {
            if let Some(p) = vl.bases[i].parent { add.push(p); }
            add.extend(vl.children_of(i));
        }
        for i in add {
            if vl.bases[i].visible() && !vl.bases[i].selected() {
                base_select(&mut vl.bases[i], SelectMode::Select);
                changed = true;
            }
        }
    } else {
        let is_sel = |vl: &ViewLayer, i: usize| vl.bases[i].selected();
        let mut remove: Vec<usize> = Vec::new();
        for &i in &selected {
            let has_sel_parent = vl.bases[i].parent.map(|p| is_sel(vl, p)).unwrap_or(false);
            let has_sel_child = vl.children_of(i).iter().any(|&c| is_sel(vl, c));
            if !has_sel_parent || !has_sel_child { remove.push(i); }
        }
        // Keep at least the interior; a lone selected object is removed.
        for i in remove {
            base_select(&mut vl.bases[i], SelectMode::Deselect);
            changed = true;
        }
    }
    changed
}

pub fn select_more_exec(vl: &mut ViewLayer) -> OperatorStatus {
    let changed = select_more_less(vl, true);
    finish(vl, changed)
}
pub fn select_less_exec(vl: &mut ViewLayer) -> OperatorStatus {
    let changed = select_more_less(vl, false);
    finish(vl, changed)
}

/// Select Random: shuffle visible bases with `seed`, apply `action`
/// (select/deselect) to the first `ratio` fraction.
pub fn select_random_exec(
    vl: &mut ViewLayer, action: SelectAction, ratio: f32, seed: u32,
) -> OperatorStatus {
    let mut indices: Vec<usize> = vl.bases.iter().enumerate()
        .filter(|(_, b)| b.visible()).map(|(i, _)| i).collect();
    if indices.is_empty() { return OperatorStatus::Cancelled; }
    // Fisher-Yates with xorshift, mirroring BLI_array_randomize.
    let mut state = if seed == 0 { 0x9e37_79b9 } else { seed };
    let mut next = move || { state ^= state << 13; state ^= state >> 17; state ^= state << 5; state };
    for i in (1..indices.len()).rev() {
        let j = (next() as usize) % (i + 1);
        indices.swap(i, j);
    }
    let count = ((indices.len() as f32) * ratio.clamp(0.0, 1.0)).round() as usize;
    let mode = if action == SelectAction::Select { SelectMode::Select } else { SelectMode::Deselect };
    for &i in &indices[..count.min(indices.len())] {
        base_select(&mut vl.bases[i], mode);
    }
    finish(vl, count > 0)
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub props: &'static [&'static str],
}
/// All `OPTYPE_REGISTER | OPTYPE_UNDO`, poll `objects_selectable_poll`
/// (select-all/grouped/linked/by-type also offer a menu invoke).
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_select_by_type", name: "Select by Type",
        description: "Select all visible objects that are of a type", props: &["extend", "type"] },
    OperatorDef { idname: "OBJECT_OT_select_linked", name: "Select Linked",
        description: "Select all visible objects that are linked", props: &["extend", "type"] },
    OperatorDef { idname: "OBJECT_OT_select_grouped", name: "Select Grouped",
        description: "Select all visible objects grouped by various properties",
        props: &["extend", "type"] },
    OperatorDef { idname: "OBJECT_OT_select_all", name: "(De)select All",
        description: "Change selection of all visible objects in scene", props: &["action"] },
    OperatorDef { idname: "OBJECT_OT_select_same_collection", name: "Select Same Collection",
        description: "Select object in the same collection", props: &["collection"] },
    OperatorDef { idname: "OBJECT_OT_select_mirror", name: "Select Mirror",
        description: "Select the mirror objects of the selected object e.g. \"L.sword\" and \"R.sword\"",
        props: &["extend"] },
    OperatorDef { idname: "OBJECT_OT_select_more", name: "Select More",
        description: "Select connected parent/child objects", props: &[] },
    OperatorDef { idname: "OBJECT_OT_select_less", name: "Select Less",
        description: "Deselect objects at the boundaries of parent/child relationships", props: &[] },
    OperatorDef { idname: "OBJECT_OT_select_random", name: "Select Random",
        description: "Select or deselect random visible objects", props: &["action", "ratio", "seed"] },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn vl() -> ViewLayer {
        let mut v = ViewLayer::default();
        v.bases = vec![
            Base::new("L.sword", ObjectType::Mesh),
            Base::new("R.sword", ObjectType::Mesh),
            Base::new("Lamp", ObjectType::Light),
        ];
        v.bases[0].data_id = 7; v.bases[1].data_id = 7;
        v.bases[2].data_id = 9;
        v.active = Some(0);
        v
    }
    #[test]
    fn select_modes_and_toggle() {
        let mut v = vl();
        base_select(&mut v.bases[0], SelectMode::Invert);
        assert!(v.bases[0].selected());
        let (changed, any) = base_deselect_all_ex(&mut v, SelectAction::Toggle, 0);
        assert!(changed && any && v.selected_indices().is_empty());
        base_deselect_all_ex(&mut v, SelectAction::Toggle, ObjectType::Light.bit());
        assert_eq!(v.selected_indices(), vec![0, 1]); // lamp excluded
        v.bases[0].flag &= !BASE_SELECTABLE;
        base_select(&mut v.bases[0], SelectMode::Deselect);
        base_select(&mut v.bases[0], SelectMode::Select);
        assert!(!v.bases[0].selected()); // unselectable
    }
    #[test]
    fn linked_mirror_and_priority() {
        let mut v = vl();
        select_linked_exec(&mut v, LinkedType::ObjectData, false);
        assert_eq!(v.selected_indices(), vec![0, 1]);
        assert_eq!(find_first_by_data_id(&v, 7), Some(0));
        let mut v = vl();
        base_select(&mut v.bases[0], SelectMode::Select);
        select_mirror_exec(&mut v, false);
        assert_eq!(v.selected_indices(), vec![1]);
        assert_eq!(mirror_name("Arm.L").as_deref(), Some("Arm.R"));
    }
    #[test]
    fn more_less_and_random() {
        let mut v = vl();
        v.bases[1].parent = Some(0);
        v.bases[2].parent = Some(1);
        base_select(&mut v.bases[1], SelectMode::Select);
        select_more_exec(&mut v);
        assert_eq!(v.selected_indices(), vec![0, 1, 2]);
        select_less_exec(&mut v);
        assert_eq!(v.selected_indices(), vec![1]);
        let mut v = vl();
        select_random_exec(&mut v, SelectAction::Select, 1.0, 3);
        assert_eq!(v.selected_indices().len(), 3);
        select_random_exec(&mut v, SelectAction::Deselect, 0.0, 3);
        assert_eq!(v.selected_indices().len(), 3);
    }
    #[test]
    fn grouped_children_recursive() {
        let mut v = vl();
        v.bases[1].parent = Some(0);
        v.bases[2].parent = Some(1);
        let mut reports = Vec::new();
        select_grouped_exec(&mut v, GroupedType::ChildrenRecursive, false, &mut reports);
        assert_eq!(v.selected_indices(), vec![1, 2]);
    }
}

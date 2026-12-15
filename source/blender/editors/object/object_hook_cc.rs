//! Rust conversion of `source/blender/editors/object/object_hook.cc`
//! (upstream commit 7d892b4e): Hook modifier operators — add to selected /
//! new object, remove, reset, recenter, assign, select.
//! Operator definitions are data tables; logic runs over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_hook.cc";
pub const ORIGINAL_LINES: u32 = 985;
pub const STATUS: &str =
    "written-partial: BMesh/edit-curve/lattice access, RNA enum callbacks and depsgraph omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub flags: u32, pub properties: &'static [&'static str],
}
const fn op(name: &'static str, idname: &'static str, description: &'static str, flags: u32, properties: &'static [&'static str]) -> OperatorDef {
    OperatorDef { name, idname, description, flags, properties }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("Hook to Selected Object", "OBJECT_OT_hook_add_selob", "Hook selected vertices to the first selected object", RU, &["use_bone"]),
    op("Hook to New Object", "OBJECT_OT_hook_add_newob", "Hook selected vertices to a newly created object", RU, &[]),
    // Upstream remove/assign are undo-only (register flag commented out).
    op("Remove Hook", "OBJECT_OT_hook_remove", "Remove a hook from the active object", OPTYPE_UNDO, &["modifier"]),
    op("Reset Hook", "OBJECT_OT_hook_reset", "Recalculate and clear offset transformation", RU, &["modifier"]),
    op("Recenter Hook", "OBJECT_OT_hook_recenter", "Set hook center to cursor position", RU, &["modifier"]),
    op("Assign to Hook", "OBJECT_OT_hook_assign", "Assign the selected vertices to a hook", OPTYPE_UNDO, &["modifier"]),
    op("Select Hook", "OBJECT_OT_hook_select", "Select affected vertices on mesh", RU, &["modifier"]),
];

/// eObject_Hook_Add_Mode (declared in object_intern.hh).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookAddMode { NewObject = 1, SelectedObject = 2, SelectedObjectBone = 3 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookDataKind { Mesh, Lattice, Curve, Surface }
impl HookDataKind {
    pub fn supports_hooks(self) -> bool { true }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HookModifier {
    pub name: String,
    pub object: Option<String>,
    pub subtarget: String,
    /// Vertex indices driven by the hook (index array upstream).
    pub index_array: Vec<u32>,
    /// Vertex-group name fallback when no index array (mesh only).
    pub vertex_group: String,
    pub center: [f32; 3],
    pub force: f32,
    pub falloff_type: String,
    pub falloff_radius: f32,
}
impl HookModifier {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), object: None, subtarget: String::new(),
               index_array: Vec::new(), vertex_group: String::new(),
               center: [0.0; 3], force: 1.0, falloff_type: "NONE".to_string(),
               falloff_radius: 0.0 }
    }
    pub fn totindex(&self) -> usize { self.index_array.len() }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HookObject {
    pub name: String,
    pub kind: Option<HookDataKind>,
    pub in_edit_mode: bool,
    pub hooks: Vec<HookModifier>,
    /// Currently selected element indices in edit mode.
    pub selected_indices: Vec<u32>,
    pub vertex_groups: Vec<String>,
}
impl HookObject {
    pub fn new(name: &str, kind: HookDataKind) -> Self {
        Self { name: name.to_string(), kind: Some(kind), ..Default::default() }
    }
    fn unique_hook_name(&self) -> String {
        if !self.hooks.iter().any(|h| h.name == "Hook") { return "Hook".to_string(); }
        let mut n = 1;
        loop {
            let candidate = format!("Hook.{n:03}");
            if !self.hooks.iter().any(|h| h.name == candidate) { return candidate; }
            n += 1;
        }
    }
}

/// return_editmesh_indexar / return_editlattice_indexar /
/// return_editcurve_indexar: selected element indices, sorted & deduped.
pub fn object_hook_index_array(object: &HookObject) -> Vec<u32> {
    let mut indices = object.selected_indices.clone();
    indices.sort_unstable();
    indices.dedup();
    indices
}
/// return_editmesh_vgroup: name of the vertex group holding the selection,
/// when the caller prefers group-based hooking.
pub fn return_editmesh_vgroup(object: &HookObject, active_group: Option<&str>) -> Option<String> {
    let group = active_group?;
    object.vertex_groups.iter().find(|g| g.as_str() == group).cloned()
}

/// hook_op_edit_poll: active object in edit mode with hookable data.
pub fn hook_op_edit_poll(object: Option<&HookObject>) -> bool {
    object.is_some_and(|o| o.in_edit_mode && o.kind.is_some_and(|k| k.supports_hooks()))
}
/// object_hook_from_context: find a hook modifier by name (the `modifier`
/// enum property), defaulting to the first hook.
pub fn object_hook_from_context<'a>(object: &'a HookObject, modifier_name: &str) -> Option<&'a HookModifier> {
    if modifier_name.is_empty() { return object.hooks.first(); }
    object.hooks.iter().find(|h| h.name == modifier_name)
}
fn hook_index(object: &HookObject, modifier_name: &str) -> Option<usize> {
    if modifier_name.is_empty() {
        if object.hooks.is_empty() { None } else { Some(0) }
    } else {
        object.hooks.iter().position(|h| h.name == modifier_name)
    }
}

/// add_hook_object: create the modifier, bind target, capture indices and
/// set the hook center to the selection centroid.
pub fn add_hook_object(
    object: &mut HookObject,
    target: Option<String>,
    subtarget: &str,
    selection_center: [f32; 3],
) -> Option<usize> {
    if object.selected_indices.is_empty() { return None; }
    let mut hook = HookModifier::new(&object.unique_hook_name());
    hook.object = target;
    hook.subtarget = subtarget.to_string();
    hook.index_array = object_hook_index_array(object);
    hook.center = selection_center;
    object.hooks.push(hook);
    Some(object.hooks.len() - 1)
}

/// object_add_hook_selob_exec: target is the first selected object that is
/// not the edited object (or its bone when use_bone).
pub fn object_add_hook_selob_exec(
    object: &mut HookObject,
    selected_objects: &[String],
    use_bone: bool,
    active_bone: Option<&str>,
    selection_center: [f32; 3],
) -> Option<usize> {
    let target = selected_objects.iter().find(|n| n.as_str() != object.name)?.clone();
    let subtarget = if use_bone { active_bone.unwrap_or("") } else { "" };
    add_hook_object(object, Some(target), subtarget, selection_center)
}
/// object_add_hook_newob_exec: creates an Empty named after the hook;
/// returns (hook index, new object name).
pub fn object_add_hook_newob_exec(
    object: &mut HookObject, selection_center: [f32; 3],
) -> Option<(usize, String)> {
    let empty_name = format!("{} Hook Empty", object.name);
    let idx = add_hook_object(object, Some(empty_name.clone()), "", selection_center)?;
    Some((idx, empty_name))
}

pub fn object_hook_remove_exec(object: &mut HookObject, modifier_name: &str) -> bool {
    match hook_index(object, modifier_name) {
        Some(idx) => { object.hooks.remove(idx); true }
        None => false,
    }
}
/// Reset: recalculate offset — center returns to the selection centroid
/// and force/falloff are left untouched upstream.
pub fn object_hook_reset_exec(
    object: &mut HookObject, modifier_name: &str, selection_center: [f32; 3],
) -> bool {
    match hook_index(object, modifier_name) {
        Some(idx) => { object.hooks[idx].center = selection_center; true }
        None => false,
    }
}
/// Recenter: hook center moves to the 3D cursor.
pub fn object_hook_recenter_exec(
    object: &mut HookObject, modifier_name: &str, cursor: [f32; 3],
) -> bool {
    match hook_index(object, modifier_name) {
        Some(idx) => { object.hooks[idx].center = cursor; true }
        None => false,
    }
}
/// Assign: replace the hook's index array with the current selection.
pub fn object_hook_assign_exec(object: &mut HookObject, modifier_name: &str) -> bool {
    let indices = object_hook_index_array(object);
    if indices.is_empty() { return false; }
    match hook_index(object, modifier_name) {
        Some(idx) => { object.hooks[idx].index_array = indices; true }
        None => false,
    }
}
/// object_hook_select / select_editbmesh_hook etc.: selection becomes the
/// hook's affected indices (vertex-group hooks resolve via the group).
pub fn object_hook_select(
    object: &mut HookObject, modifier_name: &str, group_members: &[u32],
) -> Option<usize> {
    let idx = hook_index(object, modifier_name)?;
    let hook = &object.hooks[idx];
    let selection = if !hook.index_array.is_empty() {
        hook.index_array.clone()
    } else if !hook.vertex_group.is_empty() {
        group_members.to_vec()
    } else {
        Vec::new()
    };
    let count = selection.len();
    object.selected_indices = selection;
    Some(count)
}
pub fn object_hook_select_exec(
    object: &mut HookObject, modifier_name: &str, group_members: &[u32],
) -> bool {
    object_hook_select(object, modifier_name, group_members).is_some_and(|n| n > 0)
}

/// hook_mod_itemf: enum items are the object's hook modifiers.
pub fn hook_mod_items(object: &HookObject) -> Vec<(i32, &str)> {
    object.hooks.iter().enumerate().map(|(i, h)| (i as i32, h.name.as_str())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> HookObject {
        let mut o = HookObject::new("Cube", HookDataKind::Mesh);
        o.in_edit_mode = true;
        o.selected_indices = vec![3, 1, 3, 2];
        o
    }
    #[test]
    fn add_selob_captures_sorted_indices() {
        let mut o = mesh();
        let idx = object_add_hook_selob_exec(&mut o, &["Cube".into(), "Empty".into()], false, None, [0.0; 3]).unwrap();
        assert_eq!(o.hooks[idx].index_array, vec![1, 2, 3]);
        assert_eq!(o.hooks[idx].object.as_deref(), Some("Empty"));
    }
    #[test]
    fn assign_select_remove() {
        let mut o = mesh();
        object_add_hook_newob_exec(&mut o, [1.0, 0.0, 0.0]).unwrap();
        o.selected_indices = vec![7];
        assert!(object_hook_assign_exec(&mut o, "Hook"));
        o.selected_indices.clear();
        assert!(object_hook_select_exec(&mut o, "Hook", &[]));
        assert_eq!(o.selected_indices, vec![7]);
        assert!(object_hook_remove_exec(&mut o, "Hook"));
        assert!(o.hooks.is_empty());
    }
    #[test]
    fn poll_and_recenter() {
        let mut o = mesh();
        assert!(hook_op_edit_poll(Some(&o)));
        object_add_hook_newob_exec(&mut o, [0.0; 3]).unwrap();
        assert!(object_hook_recenter_exec(&mut o, "", [5.0, 0.0, 0.0]));
        assert_eq!(o.hooks[0].center, [5.0, 0.0, 0.0]);
    }
}

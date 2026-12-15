//! Rust conversion of Blender `outliner_dragdrop.cc`: Outliner drag & drop —
//! parent set/clear, scene/material drops, data-stack (modifier/constraint)
//! reorder/copy/link, collection move, and the item drag operator.
//! Tree/object graph modelled over stand-ins; WM drag events and undo
//! omitted.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_dragdrop.cc";
pub const ORIGINAL_LINES: u32 = 1941;
pub const STATUS: &str = "written-partial: WM drag/drop event handling, transform-keeping parent math and undo omitted; operator/dropbox tables, drop polls and graph mutations modelled";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 3;
// TreeElementInsertType (outliner_intern.hh)
pub const TE_INSERT_BEFORE: i32 = 0;
pub const TE_INSERT_AFTER: i32 = 1;
pub const TE_INSERT_INTO: i32 = 2;
// DNA_outliner_types.h element types used here
pub const TSE_SOME_ID: i16 = 0;
pub const TSE_POSE_CHANNEL: i16 = 14;
pub const TSE_LAYER_COLLECTION: i16 = 38;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataStackDropAction { Reorder, Copy, Link }
impl DataStackDropAction {
    pub fn value(self) -> i32 { match self { Self::Reorder => 0, Self::Copy => 1, Self::Link => 2 } } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub invoke: &'static str,
    pub flags: u32 }
const fn op(name: &'static str, idname: &'static str, desc: &'static str,
            poll: &'static str, invoke: &'static str) -> OperatorDef {
    OperatorDef { name, idname, description: desc, poll, invoke,
        flags: OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_INTERNAL } }
pub const OPERATORS: &[OperatorDef] = &[
    op("Drop to Set Parent (hold Alt to not keep transforms)", "OUTLINER_OT_parent_drop",
       "Drag to parent in Outliner", "ED_operator_region_outliner_active", "parent_drop_invoke"),
    op("Drop to Clear Parent (hold Alt to not keep transforms)", "OUTLINER_OT_parent_clear",
       "Drag to clear parent in Outliner", "ED_operator_outliner_active", "parent_clear_invoke"),
    op("Drop Object to Scene", "OUTLINER_OT_scene_drop", "Drag object to scene in Outliner",
       "ED_operator_region_outliner_active", "scene_drop_invoke"),
    op("Drop Material on Object", "OUTLINER_OT_material_drop", "Drag material to object in Outliner",
       "ED_operator_region_outliner_active", "material_drop_invoke"),
    op("Data Stack Drop", "OUTLINER_OT_datastack_drop",
       "Copy or reorder modifiers, constraints, and effects",
       "ED_operator_outliner_active", "datastack_drop_invoke"),
    op("Move to Collection", "OUTLINER_OT_collection_drop", "Drag to move to collection in Outliner",
       "ED_operator_outliner_active", "collection_drop_invoke"),
    OperatorDef { flags: 0, ..op("Drag and Drop", "OUTLINER_OT_item_drag_drop",
       "Drag and drop element to another place", "ED_operator_outliner_active",
       "outliner_item_drag_drop_invoke") },
];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropboxDef { pub operator: &'static str, pub poll: &'static str,
    pub tooltip: Option<&'static str> }
pub const DROPBOXES: &[DropboxDef] = &[
    DropboxDef { operator: "OUTLINER_OT_parent_drop", poll: "parent_drop_poll", tooltip: None },
    DropboxDef { operator: "OUTLINER_OT_parent_clear", poll: "parent_clear_poll", tooltip: None },
    DropboxDef { operator: "OUTLINER_OT_scene_drop", poll: "scene_drop_poll", tooltip: None },
    DropboxDef { operator: "OUTLINER_OT_material_drop", poll: "material_drop_poll", tooltip: None },
    DropboxDef { operator: "OUTLINER_OT_datastack_drop", poll: "datastack_drop_poll",
        tooltip: Some("datastack_drop_tooltip") },
    DropboxDef { operator: "OUTLINER_OT_collection_drop", poll: "collection_drop_poll",
        tooltip: Some("collection_drop_tooltip") },
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind { Object, Collection, Scene, Material, Bone, Other }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeElement { pub elem_type: i16, pub id_kind: Option<IdKind>,
    pub id: Option<usize>, pub parent: Option<usize>, pub name: String }
impl TreeElement {
    pub fn new(name: &str, elem_type: i16, id_kind: Option<IdKind>, id: Option<usize>) -> Self {
        Self { elem_type, id_kind, id, parent: None, name: name.into() } } }
pub fn is_collection_element(elem: &TreeElement) -> bool {
    elem.elem_type == TSE_LAYER_COLLECTION
        || (elem.elem_type == TSE_SOME_ID && elem.id_kind == Some(IdKind::Collection)) }
pub fn is_object_element(elem: &TreeElement) -> bool {
    elem.elem_type == TSE_SOME_ID && elem.id_kind == Some(IdKind::Object) }
pub fn is_pchan_element(elem: &TreeElement) -> bool { elem.elem_type == TSE_POSE_CHANNEL }
/// Collection dragged into itself or one of its descendants is rejected.
pub fn outliner_is_collection_dragged_into_itself(elements: &[TreeElement],
                                                  dragged: usize, target: usize) -> bool {
    let mut current = Some(target);
    while let Some(index) = current {
        if index == dragged { return true; }
        current = elements[index].parent;
    }
    false }
/// Insert index for a drop relative to `target` among `siblings`.
pub fn outliner_get_insert_index(siblings: &[usize], target: usize, insert_type: i32) -> usize {
    let pos = siblings.iter().position(|&s| s == target).unwrap_or(siblings.len());
    match insert_type {
        TE_INSERT_BEFORE => pos,
        TE_INSERT_AFTER => (pos + 1).min(siblings.len()),
        _ => siblings.len(), // into: append
    } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object { pub name: String, pub parent: Option<usize>,
    pub parent_bone: Option<String>, pub materials: Vec<Option<usize>>,
    pub modifiers: Vec<String>, pub constraints: Vec<String> }
impl Object {
    pub fn new(name: &str) -> Self { Self { name: name.into(), parent: None,
        parent_bone: None, materials: Vec::new(), modifiers: Vec::new(),
        constraints: Vec::new() } } }
pub fn drag_ids_are_all_objects(kinds: &[IdKind]) -> bool {
    !kinds.is_empty() && kinds.iter().all(|k| *k == IdKind::Object) }
/// Parenting allowed unless it would create a cycle or parent to self.
pub fn parent_drop_allowed(objects: &[Object], dragged: usize, target: usize) -> bool {
    if dragged == target { return false; }
    let mut current = Some(target);
    while let Some(index) = current {
        if index == dragged { return false; }
        current = objects[index].parent;
    }
    true }
pub fn allow_parenting_without_modifier_key(dragged_kinds: &[IdKind], target_is_bone: bool) -> bool {
    drag_ids_are_all_objects(dragged_kinds) && !target_is_bone }
pub fn parent_drop_poll(dragged_kinds: &[IdKind], target: Option<&TreeElement>,
                        modifier_held: bool) -> bool {
    let Some(target) = target else { return false };
    if !drag_ids_are_all_objects(dragged_kinds) { return false; }
    if is_object_element(target) { return true; }
    if is_pchan_element(target) { return modifier_held; }
    false }
pub fn parent_drop_set_parents(objects: &mut [Object], dragged: &[usize], target: usize,
                               bone: Option<String>, keep_transforms: bool) -> bool {
    let mut changed = false;
    for &index in dragged {
        if parent_drop_allowed(objects, index, target) {
            objects[index].parent = Some(target);
            objects[index].parent_bone = bone.clone();
            let _ = keep_transforms; // matrix compensation omitted
            changed = true; } }
    changed }
pub fn parent_clear_poll(dragged_kinds: &[IdKind]) -> bool { drag_ids_are_all_objects(dragged_kinds) }
pub fn parent_clear_invoke(objects: &mut [Object], dragged: &[usize]) -> bool {
    let mut changed = false;
    for &index in dragged {
        if objects[index].parent.is_some() {
            objects[index].parent = None;
            objects[index].parent_bone = None;
            changed = true; } }
    changed }
pub fn scene_drop_poll(dragged_kinds: &[IdKind], target: Option<&TreeElement>) -> bool {
    drag_ids_are_all_objects(dragged_kinds)
        && target.map(|t| t.id_kind == Some(IdKind::Scene)).unwrap_or(false) }
pub fn scene_drop_invoke(scene_objects: &mut Vec<usize>, dragged: &[usize]) -> bool {
    let mut changed = false;
    for &index in dragged {
        if !scene_objects.contains(&index) { scene_objects.push(index); changed = true; } }
    changed }
pub fn material_drop_poll(dragged_kinds: &[IdKind], target: Option<&TreeElement>) -> bool {
    dragged_kinds == [IdKind::Material]
        && target.map(is_object_element).unwrap_or(false) }
pub fn material_drop_invoke(object: &mut Object, material: usize) {
    if let Some(slot) = object.materials.iter_mut().find(|s| s.is_none()) {
        *slot = Some(material);
    } else {
        object.materials.push(Some(material));
    } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackDropData { pub object_parent: Option<usize>, pub pchan_parent: bool,
    pub drag_index: i32, pub drop_action: DataStackDropAction,
    pub insert_type: i32, pub stack_kind: StackKind }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackKind { Modifier, Constraint, Effect }
pub fn datastack_drop_are_types_valid(drag: StackKind, target: StackKind) -> bool { drag == target }
pub fn datastack_drop_poll(drag: Option<StackKind>, target: Option<StackKind>) -> bool {
    match (drag, target) { (Some(d), Some(t)) => datastack_drop_are_types_valid(d, t), _ => false } }
pub fn datastack_drop_tooltip(action: DataStackDropAction, kind: StackKind) -> String {
    let verb = match action { DataStackDropAction::Reorder => "Reorder",
        DataStackDropAction::Copy => "Copy", DataStackDropAction::Link => "Link" };
    let noun = match kind { StackKind::Modifier => "modifier",
        StackKind::Constraint => "constraint", StackKind::Effect => "effect" };
    format!("{verb} {noun}") }
fn stack_mut<'a>(object: &'a mut Object, kind: StackKind) -> &'a mut Vec<String> {
    match kind { StackKind::Modifier => &mut object.modifiers,
        StackKind::Constraint | StackKind::Effect => &mut object.constraints } }
pub fn datastack_drop_reorder(object: &mut Object, kind: StackKind,
                              from: usize, to: usize) -> bool {
    let stack = stack_mut(object, kind);
    if from >= stack.len() || to >= stack.len() || from == to { return false; }
    let item = stack.remove(from);
    stack.insert(to, item);
    true }
pub fn datastack_drop_copy(source: &Object, target: &mut Object, kind: StackKind,
                           index: usize, insert_at: usize) -> bool {
    let stack = match kind { StackKind::Modifier => &source.modifiers,
        _ => &source.constraints };
    let Some(item) = stack.get(index) else { return false };
    let item = item.clone();
    let target_stack = stack_mut(target, kind);
    let at = insert_at.min(target_stack.len());
    target_stack.insert(at, item);
    true }
/// Link shares the stack entry name reference (modelled as copy with the
/// same name; upstream links the data-block).
pub fn datastack_drop_link(source: &Object, target: &mut Object, kind: StackKind,
                           index: usize, insert_at: usize) -> bool {
    datastack_drop_copy(source, target, kind, index, insert_at) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionDrop { pub target_collection: usize, pub insert_type: i32 }
pub fn collection_drop_poll(dragged_kinds: &[IdKind], target: Option<&TreeElement>,
                            elements: &[TreeElement], dragged_element: Option<usize>) -> bool {
    let Some(target) = target else { return false };
    if !is_collection_element(target) { return false; }
    if dragged_kinds.is_empty()
        || !dragged_kinds.iter().all(|k| matches!(k, IdKind::Object | IdKind::Collection)) {
        return false; }
    if let (Some(dragged), Some(target_id)) = (dragged_element, target.id) {
        let _ = target_id;
        // Reject dropping a collection into itself/descendant by element walk.
        let target_index = elements.iter().position(|e| std::ptr::eq(e, target));
        if let Some(target_index) = target_index {
            if outliner_is_collection_dragged_into_itself(elements, dragged, target_index) {
                return false; } }
    }
    true }
pub fn collection_drop_tooltip(insert_type: i32, collection_name: &str) -> String {
    match insert_type {
        TE_INSERT_BEFORE => format!("Move before {collection_name}"),
        TE_INSERT_AFTER => format!("Move after {collection_name}"),
        _ => format!("Move to {collection_name}"),
    } }
/// Move objects/collections between collection child/object lists.
pub fn collection_drop_invoke(collections_children: &mut [Vec<usize>],
                              collections_objects: &mut [Vec<usize>],
                              dragged_objects: &[usize], dragged_collections: &[usize],
                              target: usize) -> bool {
    let mut changed = false;
    for children in collections_children.iter_mut() {
        let before = children.len();
        children.retain(|c| !dragged_collections.contains(c));
        changed |= children.len() != before; }
    for objects in collections_objects.iter_mut() {
        let before = objects.len();
        objects.retain(|o| !dragged_objects.contains(o));
        changed |= objects.len() != before; }
    for &c in dragged_collections {
        if c != target && !collections_children[target].contains(&c) {
            collections_children[target].push(c); changed = true; } }
    for &o in dragged_objects {
        if !collections_objects[target].contains(&o) {
            collections_objects[target].push(o); changed = true; } }
    changed }
pub fn find_child_objects_recursive(collections_children: &[Vec<usize>],
                                    collections_objects: &[Vec<usize>],
                                    root: usize) -> Vec<usize> {
    let mut out = Vec::new();
    fn walk(children: &[Vec<usize>], objects: &[Vec<usize>], root: usize,
            out: &mut Vec<usize>, seen: &mut Vec<usize>) {
        if seen.contains(&root) { return; }
        seen.push(root);
        for &o in &objects[root] { if !out.contains(&o) { out.push(o); } }
        for &c in &children[root] { walk(children, objects, c, out, seen); } }
    walk(collections_children, collections_objects, root, &mut out, &mut Vec::new());
    out }
pub fn outliner_dropboxes() -> &'static [DropboxDef] { DROPBOXES }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tables() {
        assert_eq!(OPERATORS.len(), 7);
        assert_eq!(DROPBOXES.len(), 6);
        assert_eq!(DataStackDropAction::Link.value(), 2);
    }
    #[test] fn parenting_rules() {
        let mut objects = vec![Object::new("A"), Object::new("B"), Object::new("C")];
        assert!(parent_drop_set_parents(&mut objects, &[1], 0, None, true));
        assert!(!parent_drop_allowed(&objects, 0, 1)); // cycle
        assert!(!parent_drop_allowed(&objects, 0, 0));
        assert!(parent_clear_invoke(&mut objects, &[1]));
        assert!(objects[1].parent.is_none());
    }
    #[test] fn polls() {
        let obj_elem = TreeElement::new("Cube", TSE_SOME_ID, Some(IdKind::Object), Some(0));
        assert!(parent_drop_poll(&[IdKind::Object], Some(&obj_elem), false));
        assert!(!parent_drop_poll(&[IdKind::Material], Some(&obj_elem), false));
        assert!(material_drop_poll(&[IdKind::Material], Some(&obj_elem)));
        let bone = TreeElement::new("Bone", TSE_POSE_CHANNEL, Some(IdKind::Bone), None);
        assert!(!parent_drop_poll(&[IdKind::Object], Some(&bone), false));
        assert!(parent_drop_poll(&[IdKind::Object], Some(&bone), true));
    }
    #[test] fn collection_self_drop() {
        let mut parent = TreeElement::new("P", TSE_LAYER_COLLECTION, Some(IdKind::Collection), Some(0));
        parent.parent = None;
        let mut child = TreeElement::new("C", TSE_LAYER_COLLECTION, Some(IdKind::Collection), Some(1));
        child.parent = Some(0);
        let elements = vec![parent, child];
        assert!(outliner_is_collection_dragged_into_itself(&elements, 0, 1));
        assert!(!outliner_is_collection_dragged_into_itself(&elements, 1, 0));
    }
    #[test] fn datastack() {
        let mut object = Object::new("Cube");
        object.modifiers = vec!["Subdiv".into(), "Mirror".into(), "Bevel".into()];
        assert!(datastack_drop_reorder(&mut object, StackKind::Modifier, 0, 2));
        assert_eq!(object.modifiers, vec!["Mirror", "Bevel", "Subdiv"]);
        assert!(datastack_drop_poll(Some(StackKind::Modifier), Some(StackKind::Modifier)));
        assert!(!datastack_drop_poll(Some(StackKind::Modifier), Some(StackKind::Constraint)));
        assert_eq!(datastack_drop_tooltip(DataStackDropAction::Copy, StackKind::Modifier),
                   "Copy modifier");
    }
    #[test] fn collection_move() {
        let mut children = vec![vec![1], vec![]];
        let mut objects = vec![vec![], vec![5]];
        assert!(collection_drop_invoke(&mut children, &mut objects, &[5], &[], 0));
        assert_eq!(objects[0], vec![5]);
        assert!(objects[1].is_empty());
        assert_eq!(find_child_objects_recursive(&children, &objects, 0), vec![5]);
        assert_eq!(outliner_get_insert_index(&[1, 2, 3], 2, TE_INSERT_AFTER), 2);
    }
    #[test] fn material_and_scene_drop() {
        let mut object = Object::new("Cube");
        object.materials = vec![None];
        material_drop_invoke(&mut object, 7);
        assert_eq!(object.materials, vec![Some(7)]);
        let mut scene_objects = vec![1];
        assert!(scene_drop_invoke(&mut scene_objects, &[1, 2]));
        assert_eq!(scene_objects, vec![1, 2]);
    }
}

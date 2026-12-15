//! Rust conversion of Blender `outliner_collections.cc`: collection
//! operators in the Outliner (new, delete hierarchy, duplicate, link,
//! instance, view-layer flags, visibility, hide/unhide, color tag).
//! Scene/collection graph modelled over stand-ins; ID creation, undo and
//! depsgraph tagging omitted.
use std::collections::HashSet;
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_collections.cc";
pub const ORIGINAL_LINES: u32 = 1766;
pub const STATUS: &str = "written-partial: ID allocation/duplication internals, undo push and depsgraph tagging omitted; operator tables, polls and collection graph logic modelled";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
// DNA_collection_types.h
pub const COLLECTION_HIDE_VIEWPORT: i32 = 1 << 0;
pub const COLLECTION_HIDE_SELECT: i32 = 1 << 1;
pub const COLLECTION_HIDE_RENDER: i32 = 1 << 3;
pub const COLLECTION_COLOR_NONE: i32 = -1;
// DNA_layer_types.h eLayerCollection_Flag
pub const LAYER_COLLECTION_EXCLUDE: i32 = 1 << 4;
pub const LAYER_COLLECTION_HOLDOUT: i32 = 1 << 5;
pub const LAYER_COLLECTION_INDIRECT_ONLY: i32 = 1 << 6;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub name: &'static str }
pub const RNA_ENUM_COLLECTION_COLOR_ITEMS: &[EnumItem] = &[
    EnumItem { value: -1, identifier: "NONE", name: "None" },
    EnumItem { value: 0, identifier: "COLOR_01", name: "Color 01" },
    EnumItem { value: 1, identifier: "COLOR_02", name: "Color 02" },
    EnumItem { value: 2, identifier: "COLOR_03", name: "Color 03" },
    EnumItem { value: 3, identifier: "COLOR_04", name: "Color 04" },
    EnumItem { value: 4, identifier: "COLOR_05", name: "Color 05" },
    EnumItem { value: 5, identifier: "COLOR_06", name: "Color 06" },
    EnumItem { value: 6, identifier: "COLOR_07", name: "Color 07" },
    EnumItem { value: 7, identifier: "COLOR_08", name: "Color 08" },
];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub label: &'static str,
    pub kind: &'static str, pub default_value: &'static str, pub skip_save: bool }
const fn prop(id: &'static str, label: &'static str, kind: &'static str,
              default: &'static str, skip: bool) -> PropertyDef {
    PropertyDef { identifier: id, label, kind, default_value: default, skip_save: skip } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub exec: &'static str,
    pub invoke: Option<&'static str>, pub flags: u32, pub properties: &'static [PropertyDef] }
const fn op(name: &'static str, idname: &'static str, desc: &'static str,
            poll: &'static str, exec: &'static str) -> OperatorDef {
    OperatorDef { name, idname, description: desc, poll, exec, invoke: None,
        flags: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] } }
const COLL_POLL: &str = "ED_outliner_collections_editor_poll";
const SCENE_POLL: &str = "collection_edit_in_active_scene_poll";
const VL_POLL: &str = "outliner_view_layer_collections_editor_poll";
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { properties: &[prop("nested", "Nested", "bool", "true", true),
                                prop("rename", "Rename", "bool", "true", true)],
        ..op("New Collection", "OUTLINER_OT_collection_new",
             "Add a new collection as a child of the active collection",
             "collection_new_poll", "collection_new_exec") },
    op("Delete Hierarchy", "OUTLINER_OT_collection_hierarchy_delete",
       "Delete selected collection hierarchies", SCENE_POLL, "collection_hierarchy_delete_exec"),
    op("Select Objects", "OUTLINER_OT_collection_objects_select",
       "Select objects in collection", COLL_POLL, "collection_objects_select_exec"),
    op("Deselect Objects", "OUTLINER_OT_collection_objects_deselect",
       "Deselect objects in collection", COLL_POLL, "collection_objects_select_exec"),
    op("Duplicate Linked Collection", "OUTLINER_OT_collection_duplicate_linked",
       "Recursively duplicate the collection, all its children and objects, with linked object data",
       COLL_POLL, "collection_duplicate_exec"),
    op("Duplicate Collection", "OUTLINER_OT_collection_duplicate",
       "Recursively duplicate the collection, all its children, objects and object data",
       COLL_POLL, "collection_duplicate_exec"),
    op("Link Collection", "OUTLINER_OT_collection_link",
       "Link selected collections to active scene", SCENE_POLL, "collection_link_exec"),
    op("Instance Collection", "OUTLINER_OT_collection_instance",
       "Instance selected collections to active scene", SCENE_POLL, "collection_instance_exec"),
    op("Disable from View Layer", "OUTLINER_OT_collection_exclude_set",
       "Exclude collection from the active view layer",
       "collections_exclude_set_poll", "collection_view_layer_exec"),
    op("Enable in View Layer", "OUTLINER_OT_collection_exclude_clear",
       "Include collection in the active view layer",
       "collections_exclude_clear_poll", "collection_view_layer_exec"),
    op("Set Holdout", "OUTLINER_OT_collection_holdout_set",
       "Mask collection in the active view layer",
       "collections_holdout_set_poll", "collection_view_layer_exec"),
    op("Clear Holdout", "OUTLINER_OT_collection_holdout_clear",
       "Clear masking of collection in the active view layer",
       "collections_holdout_clear_poll", "collection_view_layer_exec"),
    op("Set Indirect Only", "OUTLINER_OT_collection_indirect_only_set",
       "Set indirect only in the view layer",
       "collections_indirect_only_set_poll", "collection_view_layer_exec"),
    op("Clear Indirect Only", "OUTLINER_OT_collection_indirect_only_clear",
       "Clear collection contributing only indirectly in the view layer",
       "collections_indirect_only_clear_poll", "collection_view_layer_exec"),
    OperatorDef { invoke: Some("collection_isolate_invoke"),
        properties: &[prop("extend", "Extend", "bool", "false", true)],
        ..op("Isolate Collection", "OUTLINER_OT_collection_isolate",
             "Hide all but this collection and its parents", COLL_POLL, "collection_isolate_exec") },
    op("Show Collection", "OUTLINER_OT_collection_show",
       "Show the collection in this view layer", "collection_show_poll", "collection_visibility_exec"),
    op("Hide Collection", "OUTLINER_OT_collection_hide",
       "Hide the collection in this view layer", "collection_hide_poll", "collection_visibility_exec"),
    op("Show Inside Collection", "OUTLINER_OT_collection_show_inside",
       "Show all the objects and collections inside the collection",
       "collection_inside_poll", "collection_visibility_exec"),
    op("Hide Inside Collection", "OUTLINER_OT_collection_hide_inside",
       "Hide all the objects and collections inside the collection",
       "collection_inside_poll", "collection_visibility_exec"),
    op("Enable Collection", "OUTLINER_OT_collection_enable",
       "Enable viewport display in the view layers", "collection_enable_poll", "collection_flag_exec"),
    op("Disable Collection", "OUTLINER_OT_collection_disable",
       "Disable viewport display in the view layers", "collection_disable_poll", "collection_flag_exec"),
    op("Enable Collection in Render", "OUTLINER_OT_collection_enable_render",
       "Render the collection", "collection_enable_render_poll", "collection_flag_exec"),
    op("Disable Collection in Render", "OUTLINER_OT_collection_disable_render",
       "Do not render this collection", "collection_disable_render_poll", "collection_flag_exec"),
    OperatorDef { properties: &[prop("unselected", "Unselected", "bool", "false", true)],
        ..op("Hide", "OUTLINER_OT_hide", "Hide selected objects and collections",
             VL_POLL, "outliner_hide_exec") },
    op("Unhide All", "OUTLINER_OT_unhide_all", "Unhide all objects and collections",
       VL_POLL, "outliner_unhide_all_exec"),
    OperatorDef { properties: &[prop("color", "Color Tag", "enum", "COLLECTION_COLOR_NONE", false)],
        ..op("Set Color Tag", "OUTLINER_OT_collection_color_tag_set",
             "Set a color tag for the selected collections", COLL_POLL,
             "outliner_color_tag_set_exec") },
];
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection { pub name: String, pub flag: i32, pub color_tag: i32,
    pub children: Vec<usize>, pub objects: Vec<usize>, pub hide_viewport: bool }
impl Collection {
    pub fn new(name: &str) -> Self { Self { name: name.into(), flag: 0,
        color_tag: COLLECTION_COLOR_NONE, children: Vec::new(), objects: Vec::new(),
        hide_viewport: false } } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerCollection { pub collection: usize, pub flag: i32,
    pub hide_viewport: bool, pub children: Vec<LayerCollection> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object { pub name: String, pub selected: bool, pub hide_viewport: bool,
    pub instance_collection: Option<usize> }
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scene { pub collections: Vec<Collection>, pub objects: Vec<Object>,
    pub scene_collection: usize, pub active_collection: Option<usize>,
    pub layer_root: Option<LayerCollection> }
pub fn collect_recursive(scene: &Scene, root: usize, out: &mut Vec<usize>) {
    if out.contains(&root) { return; }
    out.push(root);
    for &child in &scene.collections[root].children { collect_recursive(scene, child, out); }
}
pub fn outliner_collect_selected_collections(scene: &Scene, selected: &[usize]) -> Vec<usize> {
    let mut out = Vec::new();
    for &c in selected { if !out.contains(&c) { out.push(c); } }
    out }
pub fn outliner_collect_selected_objects(scene: &Scene, selected: &[usize]) -> Vec<usize> {
    let mut collections = Vec::new();
    for &c in selected { collect_recursive(scene, c, &mut collections); }
    let mut objects = Vec::new();
    for c in collections {
        for &o in &scene.collections[c].objects {
            if !objects.contains(&o) { objects.push(o); } } }
    objects }
pub fn ed_outliner_selected_objects_get(scene: &Scene, selected: &[usize]) -> Vec<usize> {
    outliner_collect_selected_objects(scene, selected) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
pub fn collection_new_exec(scene: &mut Scene, nested: bool) -> OperatorStatus {
    let parent = if nested { scene.active_collection.unwrap_or(scene.scene_collection) }
        else { scene.scene_collection };
    scene.collections.push(Collection::new("Collection"));
    let index = scene.collections.len() - 1;
    scene.collections[parent].children.push(index);
    scene.active_collection = Some(index);
    OperatorStatus::Finished }
pub fn collection_new_get_description(nested: bool) -> &'static str {
    if nested { "Add a new collection as a child of the active collection" }
    else { "Add a new collection to the scene" } }
/// Delete selected hierarchies: remove collections (and unlink objects that
/// only lived there) from the graph.
pub fn collection_hierarchy_delete_exec(scene: &mut Scene, selected: &[usize]) -> OperatorStatus {
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    let mut doomed = Vec::new();
    for &c in selected { collect_recursive(scene, c, &mut doomed); }
    let doomed_set: HashSet<usize> = doomed.iter().copied().collect();
    for collection in &mut scene.collections {
        collection.children.retain(|c| !doomed_set.contains(c));
    }
    // Mark deleted by clearing; indices stay stable for stand-in callers.
    for c in doomed {
        scene.collections[c].children.clear();
        scene.collections[c].objects.clear();
        scene.collections[c].name = String::new();
    }
    OperatorStatus::Finished }
pub fn collection_objects_select_exec(scene: &mut Scene, selected: &[usize],
                                      select: bool) -> OperatorStatus {
    let objects = outliner_collect_selected_objects(scene, selected);
    if objects.is_empty() { return OperatorStatus::Cancelled; }
    for o in objects { scene.objects[o].selected = select; }
    OperatorStatus::Finished }
/// Duplicate a collection hierarchy; `linked` shares object data (same
/// object indices), otherwise objects are copied too.
pub fn collection_duplicate_exec(scene: &mut Scene, root: usize, linked: bool) -> Option<usize> {
    fn dup(scene: &mut Scene, root: usize, linked: bool) -> usize {
        let mut copy = scene.collections[root].clone();
        copy.name = format!("{}.001", copy.name);
        if !linked {
            copy.objects = copy.objects.iter().map(|&o| {
                let mut object = scene.objects[o].clone();
                object.name = format!("{}.001", object.name);
                scene.objects.push(object);
                scene.objects.len() - 1 }).collect();
        }
        let children = copy.children.clone();
        copy.children = Vec::new();
        scene.collections.push(copy);
        let index = scene.collections.len() - 1;
        let new_children: Vec<usize> = children.iter().map(|&c| dup(scene, c, linked)).collect();
        scene.collections[index].children = new_children;
        index }
    Some(dup(scene, root, linked)) }
pub fn collection_link_exec(scene: &mut Scene, selected: &[usize]) -> OperatorStatus {
    let mut changed = false;
    for &c in selected {
        if !scene.collections[scene.scene_collection].children.contains(&c) {
            let root = scene.scene_collection;
            scene.collections[root].children.push(c);
            changed = true; } }
    if changed { OperatorStatus::Finished } else { OperatorStatus::Cancelled } }
pub fn collection_instance_exec(scene: &mut Scene, selected: &[usize]) -> OperatorStatus {
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    for &c in selected {
        let name = scene.collections[c].name.clone();
        scene.objects.push(Object { name, selected: true, hide_viewport: false,
            instance_collection: Some(c) });
        let index = scene.objects.len() - 1;
        let root = scene.scene_collection;
        scene.collections[root].objects.push(index);
    }
    OperatorStatus::Finished }
fn layer_walk_mut(layer: &mut LayerCollection, collection: usize,
                  f: &mut dyn FnMut(&mut LayerCollection)) -> bool {
    if layer.collection == collection { f(layer); return true; }
    layer.children.iter_mut().any(|child| layer_walk_mut(child, collection, f)) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewLayerFlagOp { ExcludeSet, ExcludeClear, HoldoutSet, HoldoutClear,
    IndirectOnlySet, IndirectOnlyClear }
pub fn collection_view_layer_exec(scene: &mut Scene, selected: &[usize],
                                  operation: ViewLayerFlagOp) -> OperatorStatus {
    let (flag, set) = match operation {
        ViewLayerFlagOp::ExcludeSet => (LAYER_COLLECTION_EXCLUDE, true),
        ViewLayerFlagOp::ExcludeClear => (LAYER_COLLECTION_EXCLUDE, false),
        ViewLayerFlagOp::HoldoutSet => (LAYER_COLLECTION_HOLDOUT, true),
        ViewLayerFlagOp::HoldoutClear => (LAYER_COLLECTION_HOLDOUT, false),
        ViewLayerFlagOp::IndirectOnlySet => (LAYER_COLLECTION_INDIRECT_ONLY, true),
        ViewLayerFlagOp::IndirectOnlyClear => (LAYER_COLLECTION_INDIRECT_ONLY, false),
    };
    let Some(root) = &mut scene.layer_root else { return OperatorStatus::Cancelled };
    let mut changed = false;
    for &c in selected {
        changed |= layer_walk_mut(root, c, &mut |layer| {
            if set { layer.flag |= flag; } else { layer.flag &= !flag; } });
    }
    if changed { OperatorStatus::Finished } else { OperatorStatus::Cancelled } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisibilityOp { Show, Hide, ShowInside, HideInside }
pub fn collection_visibility_exec(scene: &mut Scene, selected: &[usize],
                                  operation: VisibilityOp) -> OperatorStatus {
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    let hide = matches!(operation, VisibilityOp::Hide | VisibilityOp::HideInside);
    let inside = matches!(operation, VisibilityOp::ShowInside | VisibilityOp::HideInside);
    for &c in selected {
        let mut targets = vec![c];
        if inside { targets.clear(); collect_recursive(scene, c, &mut targets); }
        for target in targets {
            scene.collections[target].hide_viewport = hide;
            for &o in &scene.collections[target].objects.clone() {
                scene.objects[o].hide_viewport = hide; }
        }
    }
    OperatorStatus::Finished }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionFlagOp { Enable, Disable, EnableRender, DisableRender }
pub fn collection_flag_exec(scene: &mut Scene, selected: &[usize],
                            operation: CollectionFlagOp) -> OperatorStatus {
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    let (flag, set) = match operation {
        CollectionFlagOp::Enable => (COLLECTION_HIDE_VIEWPORT, false),
        CollectionFlagOp::Disable => (COLLECTION_HIDE_VIEWPORT, true),
        CollectionFlagOp::EnableRender => (COLLECTION_HIDE_RENDER, false),
        CollectionFlagOp::DisableRender => (COLLECTION_HIDE_RENDER, true),
    };
    for &c in selected {
        if set { scene.collections[c].flag |= flag; }
        else { scene.collections[c].flag &= !flag; } }
    OperatorStatus::Finished }
/// Isolate: hide every collection except selected ones and their parents.
pub fn collection_isolate_exec(scene: &mut Scene, selected: &[usize], extend: bool) -> OperatorStatus {
    if selected.is_empty() { return OperatorStatus::Cancelled; }
    let mut keep: HashSet<usize> = selected.iter().copied().collect();
    // Parents of selected collections stay visible.
    for (index, collection) in scene.collections.iter().enumerate() {
        if collection.children.iter().any(|c| keep.contains(c)) { keep.insert(index); } }
    for (index, collection) in scene.collections.iter_mut().enumerate() {
        if keep.contains(&index) { collection.hide_viewport = false; }
        else if !extend { collection.hide_viewport = true; } }
    OperatorStatus::Finished }
pub fn outliner_hide_exec(scene: &mut Scene, selected_collections: &[usize],
                          unselected: bool) -> OperatorStatus {
    if unselected {
        for object in &mut scene.objects {
            if !object.selected { object.hide_viewport = true; } }
    } else {
        for &c in selected_collections {
            scene.collections[c].hide_viewport = true;
            for &o in &scene.collections[c].objects.clone() {
                scene.objects[o].hide_viewport = true; } }
        for object in &mut scene.objects {
            if object.selected { object.hide_viewport = true; } }
    }
    OperatorStatus::Finished }
pub fn outliner_unhide_all_exec(scene: &mut Scene) -> OperatorStatus {
    for collection in &mut scene.collections { collection.hide_viewport = false; }
    for object in &mut scene.objects { object.hide_viewport = false; }
    OperatorStatus::Finished }
pub fn outliner_color_tag_set_exec(scene: &mut Scene, selected: &[usize],
                                   color: i32) -> OperatorStatus {
    if selected.is_empty() || !RNA_ENUM_COLLECTION_COLOR_ITEMS.iter().any(|i| i.value == color) {
        return OperatorStatus::Cancelled; }
    for &c in selected { scene.collections[c].color_tag = color; }
    OperatorStatus::Finished }
pub fn outliner_collection_color_tag_set_get_name(color: i32) -> String {
    RNA_ENUM_COLLECTION_COLOR_ITEMS.iter().find(|i| i.value == color)
        .map(|i| format!("Set Color Tag: {}", i.name))
        .unwrap_or_else(|| "Set Color Tag".into()) }
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        let mut root = Collection::new("Scene Collection");
        root.children = vec![1]; root.objects = vec![];
        let mut child = Collection::new("Child");
        child.objects = vec![0, 1];
        Scene { collections: vec![root, child],
            objects: vec![Object { name: "Cube".into(), selected: false, hide_viewport: false, instance_collection: None },
                          Object { name: "Lamp".into(), selected: false, hide_viewport: false, instance_collection: None }],
            scene_collection: 0, active_collection: Some(1),
            layer_root: Some(LayerCollection { collection: 0, flag: 0, hide_viewport: false,
                children: vec![LayerCollection { collection: 1, flag: 0, hide_viewport: false, children: vec![] }] }) } }
    #[test] fn operator_table() {
        assert_eq!(OPERATORS.len(), 26);
        assert!(OPERATORS.iter().any(|o| o.idname == "OUTLINER_OT_collection_color_tag_set"));
        assert_eq!(RNA_ENUM_COLLECTION_COLOR_ITEMS.len(), 9);
    }
    #[test] fn new_and_select_objects() {
        let mut s = scene();
        assert_eq!(collection_new_exec(&mut s, true), OperatorStatus::Finished);
        assert_eq!(s.collections[1].children.len(), 1);
        assert_eq!(collection_objects_select_exec(&mut s, &[1], true), OperatorStatus::Finished);
        assert!(s.objects.iter().all(|o| o.selected));
    }
    #[test] fn duplicate_linked_vs_full() {
        let mut s = scene();
        let linked = collection_duplicate_exec(&mut s, 1, true).unwrap();
        assert_eq!(s.collections[linked].objects, vec![0, 1]);
        let full = collection_duplicate_exec(&mut s, 1, false).unwrap();
        assert_ne!(s.collections[full].objects, vec![0, 1]);
    }
    #[test] fn view_layer_and_visibility() {
        let mut s = scene();
        assert_eq!(collection_view_layer_exec(&mut s, &[1], ViewLayerFlagOp::ExcludeSet),
                   OperatorStatus::Finished);
        assert!(s.layer_root.as_ref().unwrap().children[0].flag & LAYER_COLLECTION_EXCLUDE != 0);
        collection_visibility_exec(&mut s, &[1], VisibilityOp::HideInside);
        assert!(s.objects[0].hide_viewport);
        outliner_unhide_all_exec(&mut s);
        assert!(!s.objects[0].hide_viewport);
    }
    #[test] fn isolate_and_color_tag() {
        let mut s = scene();
        collection_isolate_exec(&mut s, &[1], false);
        assert!(!s.collections[1].hide_viewport);
        assert_eq!(outliner_color_tag_set_exec(&mut s, &[1], 3), OperatorStatus::Finished);
        assert_eq!(s.collections[1].color_tag, 3);
        assert_eq!(outliner_color_tag_set_exec(&mut s, &[1], 99), OperatorStatus::Cancelled);
    }
    #[test] fn delete_hierarchy() {
        let mut s = scene();
        assert_eq!(collection_hierarchy_delete_exec(&mut s, &[1]), OperatorStatus::Finished);
        assert!(s.collections[0].children.is_empty());
    }
}

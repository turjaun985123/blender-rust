//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_layer.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! View layers and layer collections: sync, visibility/selection, iterators-as-collectors, AOVs and light groups.
//! Omissions: DNA Scene/ViewLayer/Collection and depsgraph; collections are a local tree, objects are records with flags/mode.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_layer.hh";
pub const ORIGINAL_LINES: u32 = 737;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewLayerCopyMethod { New, Copy, SameCollection, SameObject }
pub const BASE_SELECTED: i32 = 1 << 0;
pub const BASE_VISIBLE: i32 = 1 << 1;
pub const LAYER_COLLECTION_EXCLUDE: i32 = 1 << 0;
pub const LAYER_COLLECTION_HIDE_VIEWPORT: i32 = 1 << 1;
pub const LAYER_COLLECTION_HOLDOUT: i32 = 1 << 2;
pub const LAYER_COLLECTION_INDIRECT_ONLY: i32 = 1 << 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object {
    pub name: String,
    pub object_type: String,
    pub mode: i32,
    pub has_uvs: bool,
    pub has_edges: bool,
    pub data_name: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Base {
    pub object_name: String,
    pub flag: i32,
}
impl Base {
    pub fn is_selected(&self) -> bool { self.flag & BASE_SELECTED != 0 }
    pub fn is_visible(&self) -> bool { self.flag & BASE_VISIBLE != 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collection {
    pub name: String,
    pub object_names: Vec<String>,
    pub children: Vec<Collection>,
}
impl Collection {
    pub fn contains_object(&self, name: &str) -> bool {
        self.object_names.iter().any(|n| n == name)
            || self.children.iter().any(|c| c.contains_object(name))
    }
    pub fn all_object_names(&self) -> Vec<String> {
        let mut names = self.object_names.clone();
        for child in &self.children { names.extend(child.all_object_names()); }
        names
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerCollection {
    pub collection_name: String,
    pub flag: i32,
    pub children: Vec<LayerCollection>,
    pub is_active: bool,
}
impl LayerCollection {
    pub fn is_excluded(&self) -> bool { self.flag & LAYER_COLLECTION_EXCLUDE != 0 }
    pub fn is_visible(&self) -> bool {
        !self.is_excluded() && self.flag & LAYER_COLLECTION_HIDE_VIEWPORT == 0
    }
    pub fn count(&self) -> i32 {
        1 + self.children.iter().map(|c| c.count()).sum::<i32>()
    }
    pub fn find(&self, name: &str) -> Option<&LayerCollection> {
        if self.collection_name == name { return Some(self); }
        self.children.iter().find_map(|c| c.find(name))
    }
    pub fn find_mut(&mut self, name: &str) -> Option<&mut LayerCollection> {
        if self.collection_name == name { return Some(self); }
        self.children.iter_mut().find_map(|c| c.find_mut(name))
    }
    pub fn flatten(&self) -> Vec<&LayerCollection> {
        let mut out = vec![self];
        for child in &self.children { out.extend(child.flatten()); }
        out
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewLayerAov { pub name: String, pub aov_type: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewLayerLightgroup { pub name: String }
#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub name: String,
    pub layer_collection: LayerCollection,
    pub bases: Vec<Base>,
    pub active_object_name: Option<String>,
    pub camera_name: Option<String>,
    pub synced: bool,
    pub aovs: Vec<ViewLayerAov>,
    pub active_aov_index: Option<usize>,
    pub lightgroups: Vec<ViewLayerLightgroup>,
    pub active_lightgroup_index: Option<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub master_collection: Collection,
    pub view_layers: Vec<ViewLayer>,
    pub active_view_layer_index: usize,
    pub camera_name: Option<String>,
    pub objects: Vec<Object>,
}
impl Scene {
    pub fn object(&self, name: &str) -> Option<&Object> {
        self.objects.iter().find(|o| o.name == name)
    }
}

pub fn bke_view_layer_default_view(scene: &Scene) -> Option<&ViewLayer> {
    scene.view_layers.get(scene.active_view_layer_index)
}
pub fn bke_view_layer_default_render(scene: &Scene) -> Option<&ViewLayer> {
    scene.view_layers.first()
}
pub fn bke_view_layer_find<'a>(scene: &'a Scene, layer_name: &str) -> Option<&'a ViewLayer> {
    scene.view_layers.iter().find(|v| v.name == layer_name)
}
pub fn bke_view_layer_add(scene: &mut Scene, name: &str, method: ViewLayerCopyMethod) -> usize {
    let mut layer = match method {
        ViewLayerCopyMethod::New => ViewLayer::default(),
        _ => scene.view_layers.get(scene.active_view_layer_index).cloned().unwrap_or_default(),
    };
    layer.name = name.to_string();
    layer.synced = false;
    scene.view_layers.push(layer);
    scene.view_layers.len() - 1
}
pub fn bke_view_layer_free(scene: &mut Scene, name: &str) -> bool {
    if scene.view_layers.len() <= 1 { return false; }
    let before = scene.view_layers.len();
    scene.view_layers.retain(|v| v.name != name);
    scene.active_view_layer_index = scene.active_view_layer_index
        .min(scene.view_layers.len().saturating_sub(1));
    scene.view_layers.len() != before
}
pub fn bke_view_layer_rename(scene: &mut Scene, old_name: &str, new_name: &str) -> bool {
    if scene.view_layers.iter().any(|v| v.name == new_name) { return false; }
    match scene.view_layers.iter_mut().find(|v| v.name == old_name) {
        Some(layer) => { layer.name = new_name.to_string(); true }
        None => false,
    }
}
pub fn bke_view_layer_camera_find<'a>(scene: &'a Scene, view_layer: &'a ViewLayer)
    -> Option<&'a str>
{
    view_layer.camera_name.as_deref().or(scene.camera_name.as_deref())
}
pub fn bke_view_layer_base_find<'a>(view_layer: &'a ViewLayer, object_name: &str)
    -> Option<&'a Base>
{
    view_layer.bases.iter().find(|b| b.object_name == object_name)
}
pub fn bke_view_layer_base_deselect_all(view_layer: &mut ViewLayer) {
    for base in &mut view_layer.bases { base.flag &= !BASE_SELECTED; }
}
pub fn bke_view_layer_base_select_and_set_active(view_layer: &mut ViewLayer, object_name: &str) {
    for base in &mut view_layer.bases {
        if base.object_name == object_name { base.flag |= BASE_SELECTED; }
    }
    view_layer.active_object_name = Some(object_name.to_string());
}
pub fn bke_layer_collection_get_active(view_layer: &ViewLayer) -> Option<&LayerCollection> {
    view_layer.layer_collection.flatten().into_iter().find(|lc| lc.is_active)
}
pub fn bke_layer_collection_activate(view_layer: &mut ViewLayer, name: &str) -> bool {
    fn clear(lc: &mut LayerCollection) {
        lc.is_active = false;
        for child in &mut lc.children { clear(child); }
    }
    clear(&mut view_layer.layer_collection);
    match view_layer.layer_collection.find_mut(name) {
        Some(lc) => { lc.is_active = true; true }
        None => false,
    }
}
pub fn bke_layer_collection_count(view_layer: &ViewLayer) -> i32 {
    view_layer.layer_collection.count()
}
pub fn bke_layer_collection_from_index(view_layer: &ViewLayer, index: usize)
    -> Option<&LayerCollection>
{
    view_layer.layer_collection.flatten().get(index).copied()
}
pub fn bke_layer_collection_findindex(view_layer: &ViewLayer, name: &str) -> i32 {
    view_layer.layer_collection.flatten().iter()
        .position(|lc| lc.collection_name == name).map(|i| i as i32).unwrap_or(-1)
}
pub fn bke_view_layer_has_collection(view_layer: &ViewLayer, collection_name: &str) -> bool {
    view_layer.layer_collection.find(collection_name).is_some()
}
pub fn bke_scene_has_object(scene: &Scene, object_name: &str) -> bool {
    scene.master_collection.contains_object(object_name)
}
/// Sync bases from the scene collection tree, honouring exclusion.
pub fn bke_layer_collection_sync(scene: &Scene, view_layer: &mut ViewLayer) -> bool {
    let excluded: Vec<String> = view_layer.layer_collection.flatten().iter()
        .filter(|lc| lc.is_excluded()).map(|lc| lc.collection_name.clone()).collect();
    let mut names = scene.master_collection.all_object_names();
    if excluded.contains(&scene.master_collection.name) { names.clear(); }
    names.sort(); names.dedup();
    let selected: Vec<String> = view_layer.bases.iter()
        .filter(|b| b.is_selected()).map(|b| b.object_name.clone()).collect();
    view_layer.bases = names.into_iter().map(|name| Base {
        flag: BASE_VISIBLE | if selected.contains(&name) { BASE_SELECTED } else { 0 },
        object_name: name,
    }).collect();
    view_layer.synced = true;
    true
}
pub fn bke_view_layer_need_resync_tag(view_layer: &mut ViewLayer) { view_layer.synced = false; }
pub fn bke_view_layer_is_synced(view_layer: &ViewLayer) -> bool { view_layer.synced }
pub fn bke_view_layer_synced_ensure(scene: &Scene, view_layer: &mut ViewLayer) -> bool {
    if view_layer.synced { return true; }
    bke_layer_collection_sync(scene, view_layer)
}
pub fn bke_base_is_visible(base: &Base) -> bool { base.is_visible() }
pub fn bke_object_is_visible_in_viewport(view_layer: &ViewLayer, object_name: &str) -> bool {
    bke_view_layer_base_find(view_layer, object_name).map(|b| b.is_visible()).unwrap_or(false)
}
pub fn bke_layer_collection_set_flag(lc: &mut LayerCollection, flag: i32, value: bool) {
    if value { lc.flag |= flag; } else { lc.flag &= !flag; }
}
pub fn bke_layer_collection_set_visible(view_layer: &mut ViewLayer, name: &str, visible: bool) {
    if let Some(lc) = view_layer.layer_collection.find_mut(name) {
        bke_layer_collection_set_flag(lc, LAYER_COLLECTION_HIDE_VIEWPORT, !visible);
    }
}
/// Isolate: hide every layer collection except the named one (and parents).
pub fn bke_layer_collection_isolate_local(view_layer: &mut ViewLayer, name: &str) {
    fn apply(lc: &mut LayerCollection, name: &str) -> bool {
        let mut keep = lc.collection_name == name;
        for child in &mut lc.children {
            if apply(child, name) { keep = true; }
        }
        if keep { lc.flag &= !LAYER_COLLECTION_HIDE_VIEWPORT; }
        else { lc.flag |= LAYER_COLLECTION_HIDE_VIEWPORT; }
        keep
    }
    apply(&mut view_layer.layer_collection, name);
}

// Iterator analogues: collect matching bases/objects.
pub fn bke_view_layer_selected_bases(view_layer: &ViewLayer) -> Vec<&Base> {
    view_layer.bases.iter().filter(|b| b.is_selected()).collect()
}
pub fn bke_view_layer_visible_bases(view_layer: &ViewLayer) -> Vec<&Base> {
    view_layer.bases.iter().filter(|b| b.is_visible()).collect()
}
pub fn bke_view_layer_selected_objects<'a>(scene: &'a Scene, view_layer: &ViewLayer)
    -> Vec<&'a Object>
{
    bke_view_layer_selected_bases(view_layer).iter()
        .filter_map(|b| scene.object(&b.object_name)).collect()
}
pub fn bke_view_layer_visible_objects<'a>(scene: &'a Scene, view_layer: &ViewLayer)
    -> Vec<&'a Object>
{
    bke_view_layer_visible_bases(view_layer).iter()
        .filter_map(|b| scene.object(&b.object_name)).collect()
}
pub fn bke_view_layer_bases_in_mode<'a>(scene: &'a Scene, view_layer: &'a ViewLayer, mode: i32)
    -> Vec<&'a Base>
{
    view_layer.bases.iter()
        .filter(|b| scene.object(&b.object_name).map(|o| o.mode == mode).unwrap_or(false))
        .collect()
}
pub fn bke_view_layer_array_from_objects_in_mode_unique_data<'a>(
    scene: &'a Scene, view_layer: &ViewLayer, mode: i32,
) -> Vec<&'a Object> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for base in bke_view_layer_bases_in_mode(scene, view_layer, mode) {
        if let Some(object) = scene.object(&base.object_name) {
            if !seen.contains(&object.data_name) {
                seen.push(object.data_name.clone());
                out.push(object);
            }
        }
    }
    out
}
pub fn bke_view_layer_filter_edit_mesh_has_uvs(object: &Object) -> bool { object.has_uvs }
pub fn bke_view_layer_filter_edit_mesh_has_edges(object: &Object) -> bool { object.has_edges }
pub fn bke_view_layer_active_object_get(view_layer: &ViewLayer) -> Option<&str> {
    view_layer.active_object_name.as_deref()
}
pub fn bke_view_layer_non_active_selected_object<'a>(scene: &'a Scene, view_layer: &ViewLayer)
    -> Option<&'a Object>
{
    bke_view_layer_selected_objects(scene, view_layer).into_iter()
        .find(|o| Some(o.name.as_str()) != view_layer.active_object_name.as_deref())
}

// AOVs and light groups.
pub fn bke_view_layer_add_aov(view_layer: &mut ViewLayer, name: &str) -> usize {
    view_layer.aovs.push(ViewLayerAov { name: name.to_string(), aov_type: 0 });
    view_layer.aovs.len() - 1
}
pub fn bke_view_layer_remove_aov(view_layer: &mut ViewLayer, index: usize) {
    if index < view_layer.aovs.len() {
        view_layer.aovs.remove(index);
        view_layer.active_aov_index = None;
    }
}
pub fn bke_view_layer_set_active_aov(view_layer: &mut ViewLayer, index: Option<usize>) {
    view_layer.active_aov_index = index.filter(|i| *i < view_layer.aovs.len());
}
pub fn bke_view_layer_has_valid_aov(view_layer: &ViewLayer) -> bool {
    view_layer.aovs.iter().all(|aov| !aov.name.is_empty())
}
pub fn bke_view_layer_add_lightgroup(view_layer: &mut ViewLayer, name: &str) -> usize {
    view_layer.lightgroups.push(ViewLayerLightgroup { name: name.to_string() });
    view_layer.lightgroups.len() - 1
}
pub fn bke_view_layer_remove_lightgroup(view_layer: &mut ViewLayer, index: usize) {
    if index < view_layer.lightgroups.len() {
        view_layer.lightgroups.remove(index);
        view_layer.active_lightgroup_index = None;
    }
}
pub fn bke_view_layer_rename_lightgroup(view_layer: &mut ViewLayer, index: usize, new_name: &str) {
    if let Some(group) = view_layer.lightgroups.get_mut(index) {
        group.name = new_name.to_string();
    }
}
/// Lightgroup membership is a comma-separated name list in this port.
pub fn bke_lightgroup_membership_length(membership: &str) -> i32 {
    if membership.is_empty() { 0 } else { membership.split(',').count() as i32 }
}
pub fn bke_lightgroup_membership_set(membership: &mut String, name: &str) {
    *membership = name.to_string();
}
pub fn bke_lightgroup_membership_get(membership: &str, index: usize) -> Option<&str> {
    membership.split(',').nth(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_select_isolate() {
        let mut scene = Scene { name: "Scene".into(), ..Scene::default() };
        scene.master_collection = Collection { name: "Scene Collection".into(),
            object_names: vec!["Cube".into(), "Lamp".into()], children: Vec::new() };
        scene.objects = vec![
            Object { name: "Cube".into(), data_name: "CubeMesh".into(), ..Object::default() },
            Object { name: "Lamp".into(), data_name: "LampData".into(), ..Object::default() },
        ];
        scene.view_layers.push(ViewLayer { name: "ViewLayer".into(),
            layer_collection: LayerCollection { collection_name: "Scene Collection".into(),
                ..LayerCollection::default() }, ..ViewLayer::default() });
        let mut layer = scene.view_layers[0].clone();
        assert!(bke_layer_collection_sync(&scene, &mut layer));
        assert_eq!(layer.bases.len(), 2);
        bke_view_layer_base_select_and_set_active(&mut layer, "Cube");
        assert_eq!(bke_view_layer_selected_objects(&scene, &layer).len(), 1);
        assert!(bke_object_is_visible_in_viewport(&layer, "Lamp"));
    }
}

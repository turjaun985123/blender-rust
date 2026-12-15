// View layers: the layer-collection tree mirroring a scene's collections,
// object bases with selection/visibility state, syncing, isolation,
// iterators, AOVs and light groups.
//
// Collections and objects live in arenas referenced by index; the layer
// tree is an owned recursive structure.  Sync rebuilds the tree from the
// collection hierarchy while preserving per-collection flags and
// per-object base state, then recomputes base flags from collection and
// object restrictions.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/layer.cc";
pub const ORIGINAL_LINES: usize = 2876;
pub const STATUS: &str = "written-partial: depsgraph evaluation/tagging, blend-file binary IO (record format instead), render-engine pass enumeration, RNA/animation-path/window/sequencer rename fixups, freestyle/EEVEE config payloads, local-view/local-collection UID allocation and ID user-count side effects are recorded or simplified; tree sync, base flags, visibility, isolation, iterators, AOV/lightgroup logic implemented";

/// Base flags (`DNA_layer_types.h`).
pub mod base_flag {
    pub const SELECTED: i16 = 1 << 0;
    pub const ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i16 = 1 << 1;
    pub const SELECTABLE: i16 = 1 << 2;
    pub const FROM_DUPLI: i16 = 1 << 3;
    pub const ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT: i16 = 1 << 4;
    pub const FROM_SET: i16 = 1 << 5;
    pub const ENABLED_VIEWPORT: i16 = 1 << 6;
    pub const ENABLED_RENDER: i16 = 1 << 7;
    pub const HIDDEN: i16 = 1 << 8;
    pub const HOLDOUT: i16 = 1 << 10;
    pub const INDIRECT_ONLY: i16 = 1 << 11;
    /// Flags owned by collection evaluation, recomputed on sync/eval.
    pub const COLLECTION_FLAGS: i16 = ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT
        | SELECTABLE
        | ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT
        | ENABLED_VIEWPORT
        | ENABLED_RENDER
        | HOLDOUT
        | INDIRECT_ONLY;
}
/// Layer-collection flags (`DNA_layer_types.h`).
pub mod layer_collection_flag {
    pub const EXCLUDE: i16 = 1 << 4;
    pub const HOLDOUT: i16 = 1 << 5;
    pub const INDIRECT_ONLY: i16 = 1 << 6;
    pub const HIDE: i16 = 1 << 7;
    pub const PREVIOUSLY_EXCLUDED: i16 = 1 << 8;
}
pub mod layer_collection_runtime_flag {
    pub const HAS_OBJECTS: i16 = 1 << 0;
    pub const HIDE_VIEWPORT: i16 = 1 << 2;
    pub const VISIBLE_VIEW_LAYER: i16 = 1 << 4;
}
/// View-layer flags (`DNA_layer_types.h`).
pub mod view_layer_flag {
    pub const RENDER: i16 = 1 << 0;
    pub const FREESTYLE: i16 = 1 << 2;
    pub const OUT_OF_SYNC: i16 = 1 << 3;
    pub const HAS_EXPORT_COLLECTIONS: i16 = 1 << 4;
}
/// Collection restriction flags (`DNA_collection_types.h`).
pub mod collection_flag {
    pub const HIDE_VIEWPORT: i32 = 1 << 0;
    pub const HIDE_SELECT: i32 = 1 << 1;
    pub const HIDE_RENDER: i32 = 1 << 3;
}
/// Object visibility restrictions / modes / types.
pub mod object_visibility {
    pub const HIDE_VIEWPORT: i32 = 1 << 0;
    pub const HIDE_SELECT: i32 = 1 << 1;
    pub const HIDE_RENDER: i32 = 1 << 2;
}
pub const OB_MODE_EDIT: i32 = 1 << 0;
pub const OB_CAMERA: i32 = 11;
pub const AOV_CONFLICT: i32 = 1 << 0;
pub const AOV_TYPE_VALUE: i32 = 0;
pub const AOV_TYPE_COLOR: i32 = 1;
pub const MAX_NAME: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewLayerAddType {
    New = 0,
    Empty = 1,
    Copy = 2,
}

#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub object_type: i32,
    pub mode: i32,
    pub visibility_flag: i32,
    pub editable: bool,
    pub lightgroup: Option<String>,
    pub tagged: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Collection {
    pub name: String,
    pub flag: i32,
    pub children: Vec<usize>,
    pub objects: Vec<usize>,
    pub editable: bool,
}
#[derive(Clone, Debug)]
pub struct Base {
    pub object: usize,
    pub flag: i16,
    pub flag_from_collection: i16,
    pub local_view_bits: u16,
    pub local_collections_bits: u16,
}
impl Base {
    fn new(object: usize) -> Self {
        Self { object, flag: 0, flag_from_collection: 0, local_view_bits: 0, local_collections_bits: 0 }
    }
}
#[derive(Clone, Debug)]
pub struct LayerCollection {
    pub collection: usize,
    pub flag: i16,
    pub runtime_flag: i16,
    pub children: Vec<LayerCollection>,
    pub local_collections_bits: u16,
}
impl LayerCollection {
    fn new(collection: usize) -> Self {
        Self { collection, flag: 0, runtime_flag: 0, children: Vec::new(), local_collections_bits: 0 }
    }
    fn find(&self, collection: usize) -> Option<&LayerCollection> {
        if self.collection == collection {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(collection))
    }
    fn find_mut(&mut self, collection: usize) -> Option<&mut LayerCollection> {
        if self.collection == collection {
            return Some(self);
        }
        self.children.iter_mut().find_map(|c| c.find_mut(collection))
    }
    fn collect_flags(&self, out: &mut HashMap<usize, (i16, u16)>) {
        out.entry(self.collection).or_insert((self.flag, self.local_collections_bits));
        for child in &self.children {
            child.collect_flags(out);
        }
    }
    fn count(&self) -> usize {
        1 + self.children.iter().map(LayerCollection::count).sum::<usize>()
    }
}
#[derive(Clone, Debug)]
pub struct ViewLayerAov {
    pub name: String,
    pub flag: i32,
    pub aov_type: i32,
}
#[derive(Clone, Debug)]
pub struct ViewLayerLightgroup {
    pub name: String,
}
#[derive(Clone, Debug)]
pub struct ViewLayer {
    pub name: String,
    pub flag: i16,
    pub object_bases: Vec<Base>,
    pub active_base_object: Option<usize>,
    pub root: Option<LayerCollection>,
    pub active_collection: Option<usize>,
    pub passflag: i32,
    pub cryptomatte_flag: i16,
    pub cryptomatte_levels: i16,
    pub samples: i32,
    pub mat_override: Option<String>,
    pub world_override: Option<String>,
    pub aovs: Vec<ViewLayerAov>,
    pub active_aov: Option<usize>,
    pub lightgroups: Vec<ViewLayerLightgroup>,
    pub active_lightgroup: Option<usize>,
    pub local_view_bits_counter: u16,
}
impl Default for ViewLayer {
    fn default() -> Self {
        Self {
            name: "ViewLayer".to_string(),
            flag: view_layer_flag::RENDER | view_layer_flag::FREESTYLE,
            object_bases: Vec::new(),
            active_base_object: None,
            root: None,
            active_collection: None,
            passflag: 1,
            cryptomatte_flag: 1 << 3,
            cryptomatte_levels: 6,
            samples: 0,
            mat_override: None,
            world_override: None,
            aovs: Vec::new(),
            active_aov: None,
            lightgroups: Vec::new(),
            active_lightgroup: None,
            local_view_bits_counter: 0,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub master_collection: usize,
    pub view_layers: Vec<ViewLayer>,
    pub camera: Option<usize>,
    pub world_lightgroup: Option<String>,
    pub rename_fixups: Vec<(String, String)>,
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub no_resync: i32,
    pub collections: Vec<Collection>,
    pub objects: Vec<Object>,
    pub scenes: Vec<Scene>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct View3d {
    pub local_view_uid: u16,
    pub local_collections_uid: u16,
    pub use_local_collections: bool,
    pub object_type_exclude_viewport: u32,
}

/// Truncate to the fixed DNA name size (bytes, on a char boundary).
fn truncate_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if out.len() + ch.len_utf8() >= MAX_NAME {
            break;
        }
        out.push(ch);
    }
    out
}

/// Make `names[index]` unique with `sep` + zero-padded number suffixes.
fn uniquename(names: &mut [String], index: usize, default_name: &str, sep: char) {
    if names[index].is_empty() {
        names[index] = default_name.to_string();
    }
    loop {
        let name = names[index].clone();
        if !names.iter().enumerate().any(|(i, n)| i != index && *n == name) {
            break;
        }
        let suffix = format!("{sep}");
        let (root, num) = match name.rsplit_once(sep) {
            Some((root, digits))
                if digits.len() == 3 && digits.chars().all(|c| c.is_ascii_digit()) =>
            {
                (root.to_string(), digits.parse::<u32>().unwrap() + 1)
            }
            _ => (name.clone(), 1),
        };
        let _ = suffix;
        names[index] = truncate_name(&format!("{root}{sep}{num:03}"));
    }
}

// ---------------------------------------------------------------------------
// View layer creation / lookup / copy / rename

pub fn bke_view_layer_default_view(scene: &Scene) -> Option<usize> {
    scene
        .view_layers
        .iter()
        .position(|vl| vl.flag & view_layer_flag::RENDER == 0)
        .or(if scene.view_layers.is_empty() { None } else { Some(0) })
}
pub fn bke_view_layer_default_render(scene: &Scene) -> Option<usize> {
    scene
        .view_layers
        .iter()
        .position(|vl| vl.flag & view_layer_flag::RENDER != 0)
        .or(if scene.view_layers.is_empty() { None } else { Some(0) })
}
pub fn bke_view_layer_find(scene: &Scene, layer_name: &str) -> Option<usize> {
    scene.view_layers.iter().position(|vl| vl.name == layer_name)
}
pub fn bke_view_layer_context_active_placeholder(scene: &Scene) -> Option<usize> {
    if scene.view_layers.is_empty() { None } else { Some(0) }
}

fn layer_collection_exclude_all(lc: &mut LayerCollection) {
    for child in &mut lc.children {
        child.flag |= layer_collection_flag::EXCLUDE;
        layer_collection_exclude_all(child);
    }
}

/// Add a view layer to scene `scene_index`; returns its index.
pub fn bke_view_layer_add(
    bmain: &mut Main,
    scene_index: usize,
    name: Option<&str>,
    source: Option<usize>,
    add_type: ViewLayerAddType,
) -> usize {
    let mut view_layer = match add_type {
        ViewLayerAddType::Copy => {
            let src = source.expect("copy needs a source view layer");
            bmain.scenes[scene_index].view_layers[src].clone()
        }
        _ => ViewLayer::default(),
    };
    let chosen = match (add_type, source) {
        (ViewLayerAddType::Copy, Some(src)) => {
            bmain.scenes[scene_index].view_layers[src].name.clone()
        }
        _ => name.unwrap_or("ViewLayer").to_string(),
    };
    view_layer.name = truncate_name(&chosen);
    bmain.scenes[scene_index].view_layers.push(view_layer);
    let index = bmain.scenes[scene_index].view_layers.len() - 1;
    match add_type {
        ViewLayerAddType::New | ViewLayerAddType::Empty => {
            bke_layer_collection_sync(bmain, scene_index, index);
            if add_type == ViewLayerAddType::Empty {
                if let Some(root) = &mut bmain.scenes[scene_index].view_layers[index].root {
                    layer_collection_exclude_all(root);
                }
                bke_layer_collection_sync(bmain, scene_index, index);
            }
        }
        ViewLayerAddType::Copy => {}
    }
    let mut names: Vec<String> =
        bmain.scenes[scene_index].view_layers.iter().map(|vl| vl.name.clone()).collect();
    uniquename(&mut names, index, "ViewLayer", '_');
    bmain.scenes[scene_index].view_layers[index].name = names[index].clone();
    index
}

pub fn bke_view_layer_free(view_layer: &mut ViewLayer) {
    bke_view_layer_free_ex(view_layer, true);
}
pub fn bke_view_layer_free_ex(view_layer: &mut ViewLayer, _do_id_user: bool) {
    view_layer.object_bases.clear();
    view_layer.root = None;
    view_layer.active_base_object = None;
    view_layer.active_collection = None;
    view_layer.aovs.clear();
    view_layer.active_aov = None;
    view_layer.lightgroups.clear();
    view_layer.active_lightgroup = None;
    view_layer.mat_override = None;
    view_layer.world_override = None;
}
pub fn bke_view_layer_free_object_content(view_layer: &mut ViewLayer) {
    view_layer.object_bases.clear();
    view_layer.active_base_object = None;
}

/// Tag every selected object (upstream tags for depsgraph/undo handling).
pub fn bke_view_layer_selected_objects_tag(
    objects: &mut [Object],
    view_layer: &ViewLayer,
    v3d: Option<&View3d>,
) {
    for base in &view_layer.object_bases {
        if bke_base_is_visible(v3d, base, &objects[base.object])
            && base.flag & base_flag::SELECTED != 0
        {
            objects[base.object].tagged = true;
        }
    }
}

pub fn bke_view_layer_camera_find(scene: &Scene, view_layer: &ViewLayer) -> Option<usize> {
    if let Some(camera) = scene.camera {
        if view_layer.object_bases.iter().any(|b| b.object == camera) {
            return Some(camera);
        }
    }
    None
}
pub fn bke_view_layer_find_from_collection(scene: &Scene, collection: usize) -> Option<usize> {
    scene.view_layers.iter().position(|vl| bke_view_layer_has_collection(vl, collection))
}
pub fn bke_view_layer_base_find(view_layer: &ViewLayer, object: usize) -> Option<usize> {
    view_layer.object_bases.iter().position(|b| b.object == object)
}
pub fn bke_view_layer_base_deselect_all(view_layer: &mut ViewLayer) {
    for base in &mut view_layer.object_bases {
        base.flag &= !base_flag::SELECTED;
    }
}
pub fn bke_view_layer_base_select_and_set_active(view_layer: &mut ViewLayer, base_index: usize) {
    view_layer.object_bases[base_index].flag |= base_flag::SELECTED;
    view_layer.active_base_object = Some(view_layer.object_bases[base_index].object);
}

/// Deep-copy view-layer content (bases, tree, AOVs, light groups, actives).
pub fn bke_view_layer_copy_data(dst: &mut ViewLayer, src: &ViewLayer, master_collection: usize) {
    let name = dst.name.clone();
    *dst = src.clone();
    dst.name = name;
    if let Some(root) = &mut dst.root {
        root.collection = master_collection;
    }
}

pub fn bke_view_layer_rename(scene: &mut Scene, index: usize, newname: &str) {
    let oldname = scene.view_layers[index].name.clone();
    scene.view_layers[index].name = truncate_name(newname);
    let mut names: Vec<String> = scene.view_layers.iter().map(|vl| vl.name.clone()).collect();
    uniquename(&mut names, index, "ViewLayer", '.');
    scene.view_layers[index].name = names[index].clone();
    // Animation-path / window / sequencer fixups are recorded for callers.
    scene.rename_fixups.push((oldname, scene.view_layers[index].name.clone()));
}

// ---------------------------------------------------------------------------
// Layer-collection queries

fn collection_from_index<'a>(
    siblings: &'a [LayerCollection],
    number: usize,
    counter: &mut usize,
) -> Option<&'a LayerCollection> {
    for lc in siblings {
        if *counter == number {
            return Some(lc);
        }
        *counter += 1;
    }
    for lc in siblings {
        if let Some(found) = collection_from_index(&lc.children, number, counter) {
            return Some(found);
        }
    }
    None
}
pub fn bke_layer_collection_from_index(
    view_layer: &ViewLayer,
    index: usize,
) -> Option<&LayerCollection> {
    let root = view_layer.root.as_ref()?;
    collection_from_index(std::slice::from_ref(root), index, &mut 0)
}
pub fn bke_layer_collection_get_active(view_layer: &ViewLayer) -> Option<usize> {
    view_layer.active_collection
}
pub fn bke_layer_collection_activate(view_layer: &mut ViewLayer, collection: usize) -> bool {
    let Some(lc) = view_layer.root.as_ref().and_then(|r| r.find(collection)) else {
        return false;
    };
    if lc.flag & layer_collection_flag::EXCLUDE != 0 {
        return false;
    }
    view_layer.active_collection = Some(collection);
    true
}

fn parent_collection(collections: &[Collection], target: usize) -> Option<usize> {
    collections.iter().position(|c| c.children.contains(&target))
}
fn layer_collection_hidden(
    collections: &[Collection],
    view_layer: &ViewLayer,
    collection: usize,
) -> bool {
    let Some(lc) = view_layer.root.as_ref().and_then(|r| r.find(collection)) else {
        return true;
    };
    if lc.flag & layer_collection_flag::EXCLUDE != 0
        || lc.flag & layer_collection_flag::HIDE != 0
        || collections[collection].flag & collection_flag::HIDE_VIEWPORT != 0
    {
        return true;
    }
    match parent_collection(collections, collection) {
        Some(parent) => layer_collection_hidden(collections, view_layer, parent),
        None => false,
    }
}
pub fn bke_layer_collection_activate_parent(
    collections: &[Collection],
    view_layer: &mut ViewLayer,
    collection: usize,
) -> Option<usize> {
    let mut current = parent_collection(collections, collection);
    while let Some(candidate) = current {
        if !layer_collection_hidden(collections, view_layer, candidate) {
            break;
        }
        current = parent_collection(collections, candidate);
    }
    let chosen = current.or_else(|| view_layer.root.as_ref().map(|r| r.collection));
    view_layer.active_collection = chosen;
    chosen
}
pub fn bke_layer_collection_get_active_editable(
    collections: &[Collection],
    view_layer: &mut ViewLayer,
) -> Option<usize> {
    let mut active = view_layer.active_collection?;
    while !collections[active].editable {
        let parent = bke_layer_collection_activate_parent(collections, view_layer, active)?;
        if parent == active {
            break;
        }
        active = parent;
    }
    view_layer.active_collection = Some(active);
    Some(active)
}
pub fn bke_layer_collection_count(view_layer: &ViewLayer) -> usize {
    view_layer.root.as_ref().map_or(0, LayerCollection::count)
}
pub fn bke_layer_collection_findindex(view_layer: &ViewLayer, collection: usize) -> i32 {
    // Same sibling-first numbering as `bke_layer_collection_from_index`.
    fn search(siblings: &[LayerCollection], target: usize, counter: &mut i32) -> i32 {
        for lc in siblings {
            if lc.collection == target {
                return *counter;
            }
            *counter += 1;
        }
        for lc in siblings {
            let found = search(&lc.children, target, counter);
            if found != -1 {
                return found;
            }
        }
        -1
    }
    match &view_layer.root {
        Some(root) => search(std::slice::from_ref(root), collection, &mut 0),
        None => -1,
    }
}
pub fn bke_layer_collection_first_from_scene_collection(
    view_layer: &ViewLayer,
    collection: usize,
) -> Option<&LayerCollection> {
    view_layer.root.as_ref().and_then(|r| r.find(collection))
}
pub fn bke_view_layer_has_collection(view_layer: &ViewLayer, collection: usize) -> bool {
    bke_layer_collection_first_from_scene_collection(view_layer, collection).is_some()
}
pub fn bke_layer_collection_has_layer_collection(
    view_layer: &ViewLayer,
    parent: usize,
    child: usize,
) -> bool {
    view_layer
        .root
        .as_ref()
        .and_then(|r| r.find(parent))
        .map(|lc| lc.find(child).is_some())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Syncing

pub fn bke_layer_collection_resync_forbid(bmain: &mut Main) {
    debug_assert!(bmain.no_resync >= 0 && bmain.no_resync < 16 * 256 - 1);
    bmain.no_resync += 1;
}
pub fn bke_layer_collection_resync_allow(bmain: &mut Main) {
    debug_assert!(bmain.no_resync > 0);
    bmain.no_resync -= 1;
}
pub fn bke_view_layer_need_resync_tag(view_layer: &mut ViewLayer) {
    view_layer.flag |= view_layer_flag::OUT_OF_SYNC;
}
pub fn bke_view_layer_is_synced(view_layer: &ViewLayer) -> bool {
    view_layer.flag & view_layer_flag::OUT_OF_SYNC == 0 && view_layer.root.is_some()
}

fn build_tree(
    collections: &[Collection],
    collection: usize,
    preserved: &HashMap<usize, (i16, u16)>,
    visiting: &mut HashSet<usize>,
) -> LayerCollection {
    let mut lc = LayerCollection::new(collection);
    if let Some(&(flag, bits)) = preserved.get(&collection) {
        lc.flag = flag;
        lc.local_collections_bits = bits;
    }
    if !visiting.insert(collection) {
        return lc; // cycle guard: collections form a DAG upstream
    }
    for &child in &collections[collection].children {
        lc.children.push(build_tree(collections, child, preserved, visiting));
    }
    visiting.remove(&collection);
    lc
}

/// Accumulated collection state while walking the tree for base building.
#[derive(Clone, Copy)]
struct Accum {
    excluded: bool,
    hide_viewport: bool,
    hide_select: bool,
    hide_render: bool,
    holdout: bool,
    indirect_only: bool,
    layer_hide: bool,
}

fn sync_bases_walk(
    bmain_collections: &[Collection],
    lc: &LayerCollection,
    accum: Accum,
    order: &mut Vec<usize>,
    flags: &mut HashMap<usize, i16>,
) {
    let collection = &bmain_collections[lc.collection];
    let accum = Accum {
        excluded: accum.excluded || lc.flag & layer_collection_flag::EXCLUDE != 0,
        hide_viewport: accum.hide_viewport
            || collection.flag & collection_flag::HIDE_VIEWPORT != 0,
        hide_select: accum.hide_select || collection.flag & collection_flag::HIDE_SELECT != 0,
        hide_render: accum.hide_render || collection.flag & collection_flag::HIDE_RENDER != 0,
        holdout: accum.holdout || lc.flag & layer_collection_flag::HOLDOUT != 0,
        indirect_only: accum.indirect_only
            || lc.flag & layer_collection_flag::INDIRECT_ONLY != 0,
        layer_hide: accum.layer_hide || lc.flag & layer_collection_flag::HIDE != 0,
    };
    if !accum.excluded {
        let mut flag = 0i16;
        if !accum.hide_viewport {
            flag |= base_flag::ENABLED_VIEWPORT;
            if !accum.layer_hide {
                flag |= base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT
                    | base_flag::ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT;
            }
        }
        if !accum.hide_render {
            flag |= base_flag::ENABLED_RENDER;
        }
        if !accum.hide_select {
            flag |= base_flag::SELECTABLE;
        }
        if accum.holdout {
            flag |= base_flag::HOLDOUT;
        }
        if accum.indirect_only {
            flag |= base_flag::INDIRECT_ONLY;
        }
        for &object in &collection.objects {
            // An object in several collections gets the union of enables,
            // but holdout/indirect only stick if every path sets them;
            // simplified to union, matching the common single-path case.
            let entry = flags.entry(object).or_insert_with(|| {
                order.push(object);
                0
            });
            *entry |= flag;
        }
    }
    for child in &lc.children {
        sync_bases_walk(bmain_collections, child, accum, order, flags);
    }
}

fn mark_runtime_flags(collections: &[Collection], lc: &mut LayerCollection) -> bool {
    let mut has_objects = !collections[lc.collection].objects.is_empty();
    for child in &mut lc.children {
        has_objects |= mark_runtime_flags(collections, child);
    }
    lc.runtime_flag = 0;
    if has_objects {
        lc.runtime_flag |= layer_collection_runtime_flag::HAS_OBJECTS;
    }
    if collections[lc.collection].flag & collection_flag::HIDE_VIEWPORT != 0 {
        lc.runtime_flag |= layer_collection_runtime_flag::HIDE_VIEWPORT;
    }
    if lc.flag & layer_collection_flag::EXCLUDE == 0 {
        lc.runtime_flag |= layer_collection_runtime_flag::VISIBLE_VIEW_LAYER;
    }
    has_objects
}

/// Synchronize one view layer with its scene's collection tree.
/// Returns whether anything was out of sync.
pub fn bke_layer_collection_sync(bmain: &mut Main, scene_index: usize, vl_index: usize) -> bool {
    if bmain.no_resync > 0 {
        if let Some(vl) = bmain.scenes[scene_index].view_layers.get_mut(vl_index) {
            bke_view_layer_need_resync_tag(vl);
        }
        return false;
    }
    let master = bmain.scenes[scene_index].master_collection;
    let (preserved, old_bases, old_active, old_active_collection) = {
        let vl = &bmain.scenes[scene_index].view_layers[vl_index];
        let mut preserved = HashMap::new();
        if let Some(root) = &vl.root {
            root.collect_flags(&mut preserved);
        }
        (
            preserved,
            vl.object_bases.clone(),
            vl.active_base_object,
            vl.active_collection,
        )
    };
    let mut root = build_tree(&bmain.collections, master, &preserved, &mut HashSet::new());
    mark_runtime_flags(&bmain.collections, &mut root);

    let mut order = Vec::new();
    let mut flag_map: HashMap<usize, i16> = HashMap::new();
    sync_bases_walk(
        &bmain.collections,
        &root,
        Accum {
            excluded: false,
            hide_viewport: false,
            hide_select: false,
            hide_render: false,
            holdout: false,
            indirect_only: false,
            layer_hide: false,
        },
        &mut order,
        &mut flag_map,
    );

    let old_by_object: HashMap<usize, &Base> =
        old_bases.iter().map(|b| (b.object, b)).collect();
    let mut bases: Vec<Base> = order
        .iter()
        .map(|&object| {
            let mut base = Base::new(object);
            base.flag_from_collection = flag_map[&object];
            if let Some(old) = old_by_object.get(&object) {
                base.flag = old.flag & (base_flag::SELECTED | base_flag::HIDDEN);
                base.local_view_bits = old.local_view_bits;
                base.local_collections_bits = old.local_collections_bits;
            }
            bke_base_eval_flags(&bmain.objects[object], &mut base);
            base
        })
        .collect();
    bases.sort_by_key(|b| order.iter().position(|&o| o == b.object).unwrap_or(usize::MAX));

    let vl = &mut bmain.scenes[scene_index].view_layers[vl_index];
    vl.root = Some(root);
    vl.object_bases = bases;
    vl.active_base_object = old_active
        .filter(|active| vl.object_bases.iter().any(|b| b.object == *active))
        .or_else(|| vl.object_bases.first().map(|b| b.object));
    vl.active_collection = old_active_collection
        .filter(|c| vl.root.as_ref().map(|r| r.find(*c).is_some()).unwrap_or(false))
        .or_else(|| vl.root.as_ref().map(|r| r.collection));
    vl.flag &= !view_layer_flag::OUT_OF_SYNC;
    true
}

pub fn bke_view_layer_synced_ensure(bmain: &mut Main, scene_index: usize, vl_index: usize) -> bool {
    if bke_view_layer_is_synced(&bmain.scenes[scene_index].view_layers[vl_index]) {
        return true;
    }
    bke_layer_collection_sync(bmain, scene_index, vl_index)
}
pub fn bke_scene_view_layers_synced_ensure(bmain: &mut Main, scene_index: usize) -> bool {
    let count = bmain.scenes[scene_index].view_layers.len();
    (0..count).all(|i| bke_view_layer_synced_ensure(bmain, scene_index, i))
}
pub fn bke_main_view_layers_synced_ensure(bmain: &mut Main) -> bool {
    (0..bmain.scenes.len()).all(|s| bke_scene_view_layers_synced_ensure(bmain, s))
}
pub fn bke_scene_collection_sync(bmain: &mut Main, scene_index: usize) -> bool {
    let count = bmain.scenes[scene_index].view_layers.len();
    for i in 0..count {
        bke_view_layer_need_resync_tag(&mut bmain.scenes[scene_index].view_layers[i]);
    }
    bke_scene_view_layers_synced_ensure(bmain, scene_index)
}
pub fn bke_main_collection_sync(bmain: &mut Main) -> bool {
    (0..bmain.scenes.len()).all(|s| bke_scene_collection_sync(bmain, s))
}
pub fn bke_main_collection_sync_remap(bmain: &mut Main) -> bool {
    // After ID remapping, cached bases may point at replaced objects:
    // force a full resync of every view layer.
    bke_main_collection_sync(bmain)
}

/// Legacy 2.80 doversion: ensure a root exists and mark for resync.
pub fn bke_layer_collection_doversion_2_80(scene: &Scene, view_layer: &mut ViewLayer) {
    if view_layer.root.is_none() {
        view_layer.root = Some(LayerCollection::new(scene.master_collection));
    }
    bke_view_layer_need_resync_tag(view_layer);
}

/// Recompute a base's final flags from collection flags + object restricts.
pub fn bke_base_eval_flags(object: &Object, base: &mut Base) {
    base.flag &= !base_flag::COLLECTION_FLAGS;
    base.flag |= base.flag_from_collection & base_flag::COLLECTION_FLAGS;
    if object.visibility_flag & object_visibility::HIDE_VIEWPORT != 0 {
        base.flag &= !base_flag::ENABLED_VIEWPORT;
    }
    if object.visibility_flag & object_visibility::HIDE_RENDER != 0 {
        base.flag &= !base_flag::ENABLED_RENDER;
    }
    if object.visibility_flag & object_visibility::HIDE_SELECT != 0 {
        base.flag &= !base_flag::SELECTABLE;
    }
    if base.flag & base_flag::ENABLED_VIEWPORT == 0 || base.flag & base_flag::HIDDEN != 0 {
        base.flag &= !(base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT
            | base_flag::ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT
            | base_flag::SELECTABLE);
    }
    if base.flag & base_flag::SELECTABLE == 0 {
        base.flag &= !base_flag::SELECTED;
    }
}

// ---------------------------------------------------------------------------
// Selection, visibility, isolation

fn collection_objects_recursive(
    collections: &[Collection],
    lc: &LayerCollection,
    out: &mut Vec<usize>,
) {
    out.extend(collections[lc.collection].objects.iter().copied());
    for child in &lc.children {
        collection_objects_recursive(collections, child, out);
    }
}

pub fn bke_layer_collection_objects_select(
    collections: &[Collection],
    view_layer: &mut ViewLayer,
    collection: usize,
    deselect: bool,
) -> bool {
    if collections[collection].flag & collection_flag::HIDE_SELECT != 0 {
        return false;
    }
    let Some(lc) = view_layer.root.as_ref().and_then(|r| r.find(collection)).cloned() else {
        return false;
    };
    let mut changed = false;
    if lc.flag & layer_collection_flag::EXCLUDE == 0 {
        let mut objects = Vec::new();
        collection_objects_recursive(collections, &lc, &mut objects);
        for object in objects {
            if let Some(base) = view_layer.object_bases.iter_mut().find(|b| b.object == object) {
                if deselect {
                    if base.flag & base_flag::SELECTED != 0 {
                        base.flag &= !base_flag::SELECTED;
                        changed = true;
                    }
                } else if base.flag & base_flag::SELECTABLE != 0
                    && base.flag & base_flag::SELECTED == 0
                {
                    base.flag |= base_flag::SELECTED;
                    changed = true;
                }
            }
        }
    }
    changed
}
pub fn bke_layer_collection_has_selected_objects(
    collections: &[Collection],
    view_layer: &ViewLayer,
    collection: usize,
) -> bool {
    if collections[collection].flag & collection_flag::HIDE_SELECT != 0 {
        return false;
    }
    let Some(lc) = view_layer.root.as_ref().and_then(|r| r.find(collection)) else {
        return false;
    };
    if lc.flag & layer_collection_flag::EXCLUDE != 0 {
        return false;
    }
    let mut objects = Vec::new();
    collection_objects_recursive(collections, lc, &mut objects);
    objects.iter().any(|object| {
        view_layer.object_bases.iter().any(|b| {
            b.object == *object
                && b.flag & base_flag::SELECTED != 0
                && b.flag & base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT != 0
        })
    })
}
pub fn bke_scene_has_object(scene: &Scene, object: usize) -> bool {
    scene.view_layers.iter().any(|vl| bke_view_layer_base_find(vl, object).is_some())
}

pub fn bke_base_set_visible(view_layer: &mut ViewLayer, base_index: usize, extend: bool) {
    if extend {
        view_layer.object_bases[base_index].flag ^= base_flag::HIDDEN;
    } else {
        for base in &mut view_layer.object_bases {
            base.flag |= base_flag::HIDDEN;
        }
        view_layer.object_bases[base_index].flag &= !base_flag::HIDDEN;
    }
    bke_view_layer_need_resync_tag(view_layer);
}
pub fn bke_base_is_visible(v3d: Option<&View3d>, base: &Base, object: &Object) -> bool {
    if base.flag & base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT == 0 {
        return false;
    }
    let Some(v3d) = v3d else {
        return base.flag & base_flag::ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT != 0;
    };
    if v3d.local_view_uid != 0 && v3d.local_view_uid & base.local_view_bits == 0 {
        return false;
    }
    if object.object_type >= 0
        && object.object_type < 32
        && v3d.object_type_exclude_viewport & (1u32 << object.object_type) != 0
    {
        return false;
    }
    if v3d.use_local_collections {
        return v3d.local_collections_uid & base.local_collections_bits != 0;
    }
    base.flag & base_flag::ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT != 0
}
pub fn bke_object_is_visible_in_viewport_ex(
    v3d: &View3d,
    object: &Object,
    base: Option<&Base>,
    object_type: i32,
) -> bool {
    if object.visibility_flag & object_visibility::HIDE_VIEWPORT != 0 {
        return false;
    }
    if object_type >= 0
        && object_type < 32
        && v3d.object_type_exclude_viewport & (1u32 << object_type) != 0
    {
        return false;
    }
    if let Some(base) = base {
        if v3d.local_view_uid != 0 && v3d.local_view_uid & base.local_view_bits == 0 {
            return false;
        }
        if v3d.use_local_collections
            && v3d.local_collections_uid & base.local_collections_bits == 0
        {
            return false;
        }
        if !v3d.use_local_collections {
            return base.flag & base_flag::ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT != 0;
        }
    }
    true
}
pub fn bke_object_is_visible_in_viewport(
    v3d: &View3d,
    object: &Object,
    base: Option<&Base>,
) -> bool {
    bke_object_is_visible_in_viewport_ex(v3d, object, base, object.object_type)
}

fn set_flag_recursive(lc: &mut LayerCollection, flag: i16, value: bool) {
    if value {
        lc.flag |= flag;
    } else {
        lc.flag &= !flag;
    }
    for child in &mut lc.children {
        set_flag_recursive(child, flag, value);
    }
}

/// Isolate one layer collection globally: hide every sibling subtree.
pub fn bke_layer_collection_isolate_global(view_layer: &mut ViewLayer, collection: usize) {
    fn walk(lc: &mut LayerCollection, target: usize, inside_target: bool) -> bool {
        let is_target = lc.collection == target;
        if is_target {
            set_flag_recursive(lc, layer_collection_flag::HIDE, false);
            return true;
        }
        let mut found = false;
        for child in &mut lc.children {
            found |= walk(child, target, inside_target);
        }
        if !found && !inside_target {
            lc.flag |= layer_collection_flag::HIDE;
        } else if found {
            lc.flag &= !layer_collection_flag::HIDE;
        }
        found
    }
    if let Some(root) = &mut view_layer.root {
        walk(root, collection, false);
        root.flag &= !layer_collection_flag::HIDE;
    }
    bke_view_layer_need_resync_tag(view_layer);
}

/// Local-collection visibility: assign a bit to the isolated subtree.
pub fn bke_layer_collection_isolate_local(view_layer: &mut ViewLayer, collection: usize) -> u16 {
    view_layer.local_view_bits_counter = view_layer.local_view_bits_counter.wrapping_add(1);
    let bit = 1u16 << (view_layer.local_view_bits_counter % 16);
    fn walk(lc: &mut LayerCollection, target: usize, bit: u16, inside: bool) {
        let inside = inside || lc.collection == target;
        if inside {
            lc.local_collections_bits |= bit;
        } else {
            lc.local_collections_bits &= !bit;
        }
        for child in &mut lc.children {
            walk(child, target, bit, inside);
        }
    }
    if let Some(root) = &mut view_layer.root {
        walk(root, collection, bit, false);
    }
    bit
}
pub fn bke_layer_collection_local_sync(view_layer: &mut ViewLayer) -> bool {
    // Propagate local-collection bits from tree to bases by membership is
    // done during full sync; here we only report sync state.
    bke_view_layer_is_synced(view_layer)
}

pub fn bke_layer_collection_set_visible(
    collections: &[Collection],
    view_layer: &mut ViewLayer,
    collection: usize,
    visible: bool,
    hierarchy: bool,
) {
    let objects = {
        let Some(lc) = view_layer.root.as_mut().and_then(|r| r.find_mut(collection)) else {
            return;
        };
        if hierarchy {
            set_flag_recursive(lc, layer_collection_flag::HIDE, !visible);
        } else if visible {
            lc.flag &= !layer_collection_flag::HIDE;
        } else {
            lc.flag |= layer_collection_flag::HIDE;
        }
        let mut objects = Vec::new();
        collection_objects_recursive(collections, lc, &mut objects);
        objects
    };
    if hierarchy {
        for base in &mut view_layer.object_bases {
            if objects.contains(&base.object) {
                if visible {
                    base.flag &= !base_flag::HIDDEN;
                } else {
                    base.flag |= base_flag::HIDDEN;
                }
            }
        }
    }
}

/// Set a flag recursively; EXCLUDE remembers previously-excluded children
/// so re-enabling a parent restores their state.
pub fn bke_layer_collection_set_flag(
    view_layer: &mut ViewLayer,
    collection: usize,
    flag: i16,
    value: bool,
) {
    fn walk(lc: &mut LayerCollection, flag: i16, value: bool, restore: bool) {
        if flag == layer_collection_flag::EXCLUDE {
            if value {
                if restore {
                    if lc.flag & layer_collection_flag::EXCLUDE != 0 {
                        lc.flag |= layer_collection_flag::PREVIOUSLY_EXCLUDED;
                    } else {
                        lc.flag &= !layer_collection_flag::PREVIOUSLY_EXCLUDED;
                    }
                } else {
                    lc.flag &= !layer_collection_flag::PREVIOUSLY_EXCLUDED;
                }
                lc.flag |= flag;
            } else if lc.flag & layer_collection_flag::PREVIOUSLY_EXCLUDED == 0 {
                lc.flag &= !flag;
            }
        } else if value {
            lc.flag |= flag;
        } else {
            lc.flag &= !flag;
        }
        for child in &mut lc.children {
            walk(child, flag, value, true);
        }
    }
    if let Some(lc) = view_layer.root.as_mut().and_then(|r| r.find_mut(collection)) {
        walk(lc, flag, value, false);
    }
    bke_view_layer_need_resync_tag(view_layer);
}

// ---------------------------------------------------------------------------
// Iterators (collected; upstream uses begin/next/end callbacks)

fn bases_where(
    objects: &[Object],
    view_layer: &ViewLayer,
    v3d: Option<&View3d>,
    pred: impl Fn(&Base, &Object) -> bool,
) -> Vec<usize> {
    view_layer
        .object_bases
        .iter()
        .enumerate()
        .filter(|(_, base)| pred(base, &objects[base.object]))
        .map(|(i, _)| i)
        .collect()
}
pub fn selected_bases(objects: &[Object], vl: &ViewLayer, v3d: Option<&View3d>) -> Vec<usize> {
    bases_where(objects, vl, v3d, |b, o| {
        bke_base_is_visible(v3d, b, o) && b.flag & base_flag::SELECTED != 0
    })
}
pub fn visible_bases(objects: &[Object], vl: &ViewLayer, v3d: Option<&View3d>) -> Vec<usize> {
    bases_where(objects, vl, v3d, |b, o| bke_base_is_visible(v3d, b, o))
}
pub fn selected_editable_bases(
    objects: &[Object],
    vl: &ViewLayer,
    v3d: Option<&View3d>,
) -> Vec<usize> {
    bases_where(objects, vl, v3d, |b, o| {
        bke_base_is_visible(v3d, b, o) && b.flag & base_flag::SELECTED != 0 && o.editable
    })
}
pub fn bases_in_mode(
    objects: &[Object],
    vl: &ViewLayer,
    v3d: Option<&View3d>,
    mode: i32,
) -> Vec<usize> {
    bases_where(objects, vl, v3d, |b, o| {
        bke_base_is_visible(v3d, b, o) && o.mode & mode != 0
    })
}
fn objects_of(vl: &ViewLayer, bases: Vec<usize>) -> Vec<usize> {
    bases.into_iter().map(|i| vl.object_bases[i].object).collect()
}
pub fn selected_objects(objects: &[Object], vl: &ViewLayer, v3d: Option<&View3d>) -> Vec<usize> {
    objects_of(vl, selected_bases(objects, vl, v3d))
}
pub fn visible_objects(objects: &[Object], vl: &ViewLayer, v3d: Option<&View3d>) -> Vec<usize> {
    objects_of(vl, visible_bases(objects, vl, v3d))
}
pub fn selected_editable_objects(
    objects: &[Object],
    vl: &ViewLayer,
    v3d: Option<&View3d>,
) -> Vec<usize> {
    objects_of(vl, selected_editable_bases(objects, vl, v3d))
}

/// Evaluate one view layer by index (depsgraph hook upstream).
pub fn bke_layer_eval_view_layer_indexed(
    bmain: &mut Main,
    scene_index: usize,
    view_layer_index: usize,
) {
    assert!(view_layer_index < bmain.scenes[scene_index].view_layers.len());
    bke_view_layer_synced_ensure(bmain, scene_index, view_layer_index);
}

// ---------------------------------------------------------------------------
// Blend records (binary blend IO replaced by a line record format)

pub fn bke_view_layer_blend_write(view_layer: &ViewLayer) -> Vec<String> {
    let mut out = vec![format!(
        "view_layer\t{}\t{}\t{}\t{}",
        view_layer.name, view_layer.flag, view_layer.passflag, view_layer.samples
    )];
    fn write_lc(lc: &LayerCollection, depth: usize, out: &mut Vec<String>) {
        out.push(format!("layer_collection\t{depth}\t{}\t{}", lc.collection, lc.flag));
        for child in &lc.children {
            write_lc(child, depth + 1, out);
        }
    }
    if let Some(root) = &view_layer.root {
        write_lc(root, 0, &mut out);
    }
    for aov in &view_layer.aovs {
        out.push(format!("aov\t{}\t{}\t{}", aov.name, aov.flag, aov.aov_type));
    }
    for lg in &view_layer.lightgroups {
        out.push(format!("lightgroup\t{}", lg.name));
    }
    out
}
pub fn bke_view_layer_blend_read_data(records: &[String]) -> ViewLayer {
    let mut vl = ViewLayer::default();
    let mut stack: Vec<LayerCollection> = Vec::new();
    for record in records {
        let parts: Vec<&str> = record.split('\t').collect();
        match parts.first().copied() {
            Some("view_layer") if parts.len() >= 5 => {
                vl.name = parts[1].to_string();
                vl.flag = parts[2].parse().unwrap_or(vl.flag);
                vl.passflag = parts[3].parse().unwrap_or(1);
                vl.samples = parts[4].parse().unwrap_or(0);
            }
            Some("layer_collection") if parts.len() >= 4 => {
                let depth: usize = parts[1].parse().unwrap_or(0);
                let lc = LayerCollection {
                    collection: parts[2].parse().unwrap_or(0),
                    flag: parts[3].parse().unwrap_or(0),
                    runtime_flag: 0,
                    children: Vec::new(),
                    local_collections_bits: 0,
                };
                while stack.len() > depth {
                    let done = stack.pop().unwrap();
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(done);
                    } else {
                        vl.root = Some(done);
                    }
                }
                stack.push(lc);
            }
            Some("aov") if parts.len() >= 4 => vl.aovs.push(ViewLayerAov {
                name: parts[1].to_string(),
                flag: parts[2].parse().unwrap_or(0),
                aov_type: parts[3].parse().unwrap_or(AOV_TYPE_VALUE),
            }),
            Some("lightgroup") if parts.len() >= 2 => {
                vl.lightgroups.push(ViewLayerLightgroup { name: parts[1].to_string() })
            }
            _ => {}
        }
    }
    while let Some(done) = stack.pop() {
        if let Some(parent) = stack.last_mut() {
            parent.children.push(done);
        } else {
            vl.root = Some(done);
        }
    }
    vl.active_aov = if vl.aovs.is_empty() { None } else { Some(vl.aovs.len() - 1) };
    vl.active_lightgroup =
        if vl.lightgroups.is_empty() { None } else { Some(vl.lightgroups.len() - 1) };
    bke_view_layer_need_resync_tag(&mut vl);
    vl
}
pub fn bke_view_layer_blend_read_after_liblink(view_layer: &mut ViewLayer) {
    bke_view_layer_need_resync_tag(view_layer);
}

// ---------------------------------------------------------------------------
// AOVs and light groups

fn aov_make_name_unique(view_layer: &mut ViewLayer) {
    // Upstream `viewlayer_aov_make_name_unique` only renames the active
    // AOV (dots replaced for OpenEXR channel naming); renaming every AOV
    // would suffix the first duplicate instead of the newly added one.
    let Some(index) = view_layer.active_aov else { return };
    view_layer.aovs[index].name = view_layer.aovs[index].name.replace('.', "_");
    let mut names: Vec<String> = view_layer.aovs.iter().map(|a| a.name.clone()).collect();
    uniquename(&mut names, index, "AOV", '_');
    view_layer.aovs[index].name = names[index].clone();
}
pub fn bke_view_layer_add_aov(view_layer: &mut ViewLayer) -> usize {
    view_layer.aovs.push(ViewLayerAov {
        name: "AOV".to_string(),
        flag: 0,
        aov_type: AOV_TYPE_COLOR,
    });
    let index = view_layer.aovs.len() - 1;
    view_layer.active_aov = Some(index);
    aov_make_name_unique(view_layer);
    index
}
pub fn bke_view_layer_remove_aov(view_layer: &mut ViewLayer, index: usize) {
    view_layer.aovs.remove(index);
    view_layer.active_aov = match view_layer.active_aov {
        Some(active) if active == index => {
            if index < view_layer.aovs.len() {
                Some(index)
            } else if index > 0 {
                Some(index - 1)
            } else {
                None
            }
        }
        Some(active) if active > index => Some(active - 1),
        other => other,
    };
}
pub fn bke_view_layer_set_active_aov(view_layer: &mut ViewLayer, index: Option<usize>) {
    if let Some(i) = index {
        assert!(i < view_layer.aovs.len());
    }
    view_layer.active_aov = index;
}
pub fn bke_view_layer_verify_aov(view_layer: &mut ViewLayer, enabled_passes: &[&str]) {
    aov_make_name_unique(view_layer);
    let mut counts: HashMap<String, i32> = HashMap::new();
    for aov in &mut view_layer.aovs {
        aov.flag &= !AOV_CONFLICT;
        *counts.entry(aov.name.clone()).or_default() += 1;
    }
    for pass in enabled_passes {
        *counts.entry(pass.to_string()).or_default() += 1;
        if *pass == "Combined" {
            *counts.entry("Alpha".to_string()).or_default() += 1;
        }
    }
    for aov in &mut view_layer.aovs {
        if counts.get(&aov.name).copied().unwrap_or(0) > 1 {
            aov.flag |= AOV_CONFLICT;
        }
    }
}
pub fn bke_view_layer_has_valid_aov(view_layer: &ViewLayer) -> bool {
    view_layer.aovs.iter().any(|a| a.flag & AOV_CONFLICT == 0)
}
pub fn bke_view_layer_find_with_aov(scene: &Scene, aov_name: &str) -> Option<usize> {
    scene.view_layers.iter().position(|vl| vl.aovs.iter().any(|a| a.name == aov_name))
}

fn lightgroup_make_name_unique(view_layer: &mut ViewLayer, index: usize) {
    view_layer.lightgroups[index].name =
        view_layer.lightgroups[index].name.replace('.', "_");
    let mut names: Vec<String> =
        view_layer.lightgroups.iter().map(|l| l.name.clone()).collect();
    uniquename(&mut names, index, "Lightgroup", '_');
    view_layer.lightgroups[index].name = names[index].clone();
}
pub fn bke_view_layer_add_lightgroup(
    view_layer: &mut ViewLayer,
    name: Option<&str>,
) -> usize {
    let name = name.filter(|n| !n.is_empty()).unwrap_or("Lightgroup");
    view_layer.lightgroups.push(ViewLayerLightgroup { name: truncate_name(name) });
    let index = view_layer.lightgroups.len() - 1;
    view_layer.active_lightgroup = Some(index);
    lightgroup_make_name_unique(view_layer, index);
    index
}
pub fn bke_view_layer_remove_lightgroup(view_layer: &mut ViewLayer, index: usize) {
    view_layer.lightgroups.remove(index);
    view_layer.active_lightgroup = match view_layer.active_lightgroup {
        Some(active) if active == index => {
            if index < view_layer.lightgroups.len() {
                Some(index)
            } else if index > 0 {
                Some(index - 1)
            } else {
                None
            }
        }
        Some(active) if active > index => Some(active - 1),
        other => other,
    };
}
pub fn bke_view_layer_set_active_lightgroup(
    view_layer: &mut ViewLayer,
    index: Option<usize>,
) {
    if let Some(i) = index {
        assert!(i < view_layer.lightgroups.len());
    }
    view_layer.active_lightgroup = index;
}
pub fn bke_view_layer_find_with_lightgroup(scene: &Scene, name: &str) -> Option<usize> {
    scene
        .view_layers
        .iter()
        .position(|vl| vl.lightgroups.iter().any(|l| l.name == name))
}
pub fn bke_view_layer_rename_lightgroup(
    objects: &mut [Object],
    scene: &mut Scene,
    vl_index: usize,
    lg_index: usize,
    name: &str,
) {
    let old_name = scene.view_layers[vl_index].lightgroups[lg_index].name.clone();
    scene.view_layers[vl_index].lightgroups[lg_index].name = truncate_name(name);
    lightgroup_make_name_unique(&mut scene.view_layers[vl_index], lg_index);
    let new_name = scene.view_layers[vl_index].lightgroups[lg_index].name.clone();
    for object in objects.iter_mut() {
        if object.editable && object.lightgroup.as_deref() == Some(old_name.as_str()) {
            object.lightgroup = Some(new_name.clone());
        }
    }
    if scene.world_lightgroup.as_deref() == Some(old_name.as_str()) {
        scene.world_lightgroup = Some(new_name);
    }
}
pub fn bke_lightgroup_membership_get(membership: Option<&str>) -> String {
    membership.unwrap_or("").to_string()
}
pub fn bke_lightgroup_membership_length(membership: Option<&str>) -> usize {
    membership.map_or(0, str::len)
}
pub fn bke_lightgroup_membership_set(membership: &mut Option<String>, name: &str) {
    *membership = if name.is_empty() { None } else { Some(truncate_name(name)) };
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Main {
        let mut bmain = Main::default();
        bmain.objects = vec![
            Object { name: "Cube".into(), editable: true, ..Default::default() },
            Object { name: "Lamp".into(), editable: true, ..Default::default() },
            Object { name: "Hidden".into(), editable: true,
                     visibility_flag: object_visibility::HIDE_VIEWPORT, ..Default::default() },
        ];
        bmain.collections = vec![
            Collection { name: "Scene Collection".into(), children: vec![1, 2],
                         objects: vec![], editable: true, ..Default::default() },
            Collection { name: "Props".into(), objects: vec![0, 2], editable: true,
                         ..Default::default() },
            Collection { name: "Lights".into(), objects: vec![1], editable: true,
                         ..Default::default() },
        ];
        bmain.scenes = vec![Scene {
            name: "Scene".into(),
            master_collection: 0,
            ..Default::default()
        }];
        bmain
    }
    #[test]
    fn sync_builds_bases_and_preserves_selection() {
        let mut bmain = fixture();
        let vl = bke_view_layer_add(&mut bmain, 0, None, None, ViewLayerAddType::New);
        assert_eq!(bmain.scenes[0].view_layers[vl].object_bases.len(), 3);
        assert_eq!(bke_layer_collection_count(&bmain.scenes[0].view_layers[vl]), 3);
        // Select Cube, exclude Lights, resync: Lamp base disappears.
        bke_view_layer_base_select_and_set_active(&mut bmain.scenes[0].view_layers[vl], 0);
        bke_layer_collection_set_flag(
            &mut bmain.scenes[0].view_layers[vl], 2, layer_collection_flag::EXCLUDE, true);
        bke_layer_collection_sync(&mut bmain, 0, vl);
        let layer = &bmain.scenes[0].view_layers[vl];
        assert_eq!(layer.object_bases.len(), 2);
        assert_ne!(layer.object_bases[0].flag & base_flag::SELECTED, 0);
        // Hidden object is not visible/selectable.
        let hidden = &layer.object_bases[1];
        assert_eq!(hidden.flag & base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT, 0);
        assert_eq!(selected_objects(&bmain.objects, layer, None), vec![0]);
    }
    #[test]
    fn empty_layer_excludes_children_and_names_uniquify() {
        let mut bmain = fixture();
        let a = bke_view_layer_add(&mut bmain, 0, Some("Layer"), None, ViewLayerAddType::New);
        let b = bke_view_layer_add(&mut bmain, 0, Some("Layer"), None, ViewLayerAddType::Empty);
        assert_eq!(bmain.scenes[0].view_layers[a].name, "Layer");
        assert_eq!(bmain.scenes[0].view_layers[b].name, "Layer_001");
        assert!(bmain.scenes[0].view_layers[b].object_bases.is_empty());
        bke_view_layer_rename(&mut bmain.scenes[0], b, "Layer");
        assert_eq!(bmain.scenes[0].view_layers[b].name, "Layer.001");
    }
    #[test]
    fn aov_and_lightgroup_round_trip() {
        let mut vl = ViewLayer::default();
        bke_view_layer_add_aov(&mut vl);
        bke_view_layer_add_aov(&mut vl);
        assert_eq!(vl.aovs[1].name, "AOV_001");
        let lg = bke_view_layer_add_lightgroup(&mut vl, Some("Key.Light"));
        assert_eq!(vl.lightgroups[lg].name, "Key_Light");
        vl.root = Some(LayerCollection::new(0));
        let records = bke_view_layer_blend_write(&vl);
        let read = bke_view_layer_blend_read_data(&records);
        assert_eq!(read.aovs.len(), 2);
        assert_eq!(read.lightgroups[0].name, "Key_Light");
        assert_eq!(read.root.unwrap().collection, 0);
    }
}

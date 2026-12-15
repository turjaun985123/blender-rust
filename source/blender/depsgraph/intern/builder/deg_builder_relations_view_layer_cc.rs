//! View-layer relation building: layer-collection hierarchy, bases,
//! camera, rigidbody, world, caches, masks, clips, overrides, freestyle,
//! compositor/parameters, sequencer, and set scenes.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations_view_layer.cc";
pub const ORIGINAL_LINES: usize = 166;
pub const STATUS: &str =
    "written-partial: view-layer sync and per-ID builders are trait calls over caller-supplied scene descriptors";

/// Flags verified in DNA_collection_types.h / DNA_layer_types.h.
pub const COLLECTION_HIDE_VIEWPORT: u32 = 1 << 0;
pub const COLLECTION_HIDE_RENDER: u32 = 1 << 3;
pub const LAYER_COLLECTION_EXCLUDE: u32 = 1 << 4;
pub const RELATION_CHECK_BEFORE_ADD: u32 = 1 << 5;
pub const DAG_EVAL_VIEWPORT: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LinkedState { Indirectly = 0, ViaSet = 1, Directly = 2 }

#[derive(Clone, Debug)]
pub struct LayerCollection {
    pub collection_id: u64,
    pub collection_flag: u32,
    pub flag: u32,
    pub children: Vec<LayerCollection>,
}

#[derive(Clone, Debug, Default)]
pub struct FreestyleLineSet { pub group: Option<u64>, pub linestyle: Option<u64> }

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub id: u64,
    pub bases: Vec<u64>,
    pub has_rigidbody_world: bool,
    pub has_animdata: bool,
    pub world: Option<u64>,
    pub cachefiles: Vec<u64>,
    pub masks: Vec<u64>,
    pub movieclips: Vec<u64>,
    pub set_scene: Option<Box<Scene>>,
    pub set_view_layer: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub layer_collections: Vec<LayerCollection>,
    pub mat_override: Option<u64>,
    pub world_override: Option<u64>,
    pub freestyle_linesets: Vec<FreestyleLineSet>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key { pub id: u64, pub component: &'static str,
                 pub operation: Option<&'static str> }
impl Key {
    pub fn component(id: u64, component: &'static str) -> Self {
        Self { id, component, operation: None }
    }
    pub fn operation(id: u64, component: &'static str, operation: &'static str) -> Self {
        Self { id, component, operation: Some(operation) }
    }
}

pub trait ViewLayerRelationBuilder {
    fn sync_view_layer(&mut self, scene: &Scene, view_layer: &ViewLayer);
    fn need_pull_base_into_graph(&mut self, object: u64) -> bool;
    fn build_object_from_view_layer_base(&mut self, object: u64);
    fn build_collection(&mut self, from_layer_collection: Option<u64>, collection: u64);
    fn build_scene_camera(&mut self, scene: &Scene);
    fn build_rigidbody(&mut self, scene: &Scene);
    fn build_animdata(&mut self, id: u64);
    fn build_world(&mut self, world: u64);
    fn build_cachefile(&mut self, cachefile: u64);
    fn build_mask(&mut self, mask: u64);
    fn build_movieclip(&mut self, clip: u64);
    fn build_material(&mut self, material: u64);
    fn build_freestyle_linestyle(&mut self, linestyle: u64);
    fn build_scene_compositor(&mut self, scene: &Scene);
    fn build_scene_parameters(&mut self, scene: &Scene);
    fn build_scene_audio(&mut self, scene: &Scene);
    fn build_scene_sequencer(&mut self, scene: &Scene);
    fn add_relation(&mut self, from: Key, to: Key, description: &str, flags: u32);
}

pub struct RelationBuilder<B> {
    pub inner: B,
    pub scene: Option<u64>,
    pub mode: i32,
}
impl<B: ViewLayerRelationBuilder> RelationBuilder<B> {
    pub fn new(inner: B, mode: i32) -> Self { Self { inner, scene: None, mode } }

    pub fn build_layer_collections(&mut self, layer_collection: &LayerCollection,
                                   parent_hierarchy_key: &Key) {
        let hide_flag = if self.mode == DAG_EVAL_VIEWPORT {
            COLLECTION_HIDE_VIEWPORT
        } else {
            COLLECTION_HIDE_RENDER
        };
        if layer_collection.collection_flag & hide_flag != 0 { return; }
        // Exclude is not inherited: children attach to the nearest
        // non-excluded ancestor.
        let mut child_hierarchy_key = parent_hierarchy_key.clone();
        if layer_collection.flag & LAYER_COLLECTION_EXCLUDE == 0 {
            self.inner.build_collection(Some(layer_collection.collection_id),
                                        layer_collection.collection_id);
            let collection_key = Key::component(layer_collection.collection_id, "HIERARCHY");
            self.inner.add_relation(parent_hierarchy_key.clone(), collection_key.clone(),
                                    "Collection hierarchy", RELATION_CHECK_BEFORE_ADD);
            child_hierarchy_key = collection_key;
        }
        for child in &layer_collection.children {
            self.build_layer_collections(child, &child_hierarchy_key);
        }
    }

    pub fn build_view_layer_collections(&mut self, scene_id: u64, view_layer: &ViewLayer) {
        let scene_key = Key::component(scene_id, "HIERARCHY");
        for layer_collection in &view_layer.layer_collections {
            self.build_layer_collections(layer_collection, &scene_key);
        }
    }

    pub fn build_freestyle_lineset(&mut self, fls: &FreestyleLineSet) {
        if let Some(group) = fls.group { self.inner.build_collection(None, group); }
        if let Some(linestyle) = fls.linestyle {
            self.inner.build_freestyle_linestyle(linestyle);
        }
    }

    pub fn build_view_layer(&mut self, scene: &Scene, view_layer: &ViewLayer,
                            linked_state: LinkedState) {
        self.scene = Some(scene.id);
        self.inner.sync_view_layer(scene, view_layer);
        for object in &scene.bases {
            if self.inner.need_pull_base_into_graph(*object) {
                self.inner.build_object_from_view_layer_base(*object);
            }
        }
        self.build_view_layer_collections(scene.id, view_layer);
        self.inner.build_scene_camera(scene);
        if scene.has_rigidbody_world { self.inner.build_rigidbody(scene); }
        if scene.has_animdata { self.inner.build_animdata(scene.id); }
        if let Some(world) = scene.world { self.inner.build_world(world); }
        for cachefile in &scene.cachefiles { self.inner.build_cachefile(*cachefile); }
        for mask in &scene.masks { self.inner.build_mask(*mask); }
        for clip in &scene.movieclips { self.inner.build_movieclip(*clip); }
        if let Some(mat) = view_layer.mat_override { self.inner.build_material(mat); }
        if let Some(world) = view_layer.world_override { self.inner.build_world(world); }
        for fls in &view_layer.freestyle_linesets { self.build_freestyle_lineset(fls); }
        self.inner.build_scene_compositor(scene);
        self.inner.build_scene_parameters(scene);
        self.inner.add_relation(
            Key::operation(scene.id, "LAYER_COLLECTIONS", "VIEW_LAYER_EVAL"),
            Key::component(scene.id, "SCENE"),
            "View Layer -> Scene Eval", 0);
        if linked_state == LinkedState::Directly {
            self.inner.build_scene_audio(scene);
            self.inner.build_scene_sequencer(scene);
        }
        if let Some(set_scene) = &scene.set_scene {
            let set_layer = ViewLayer::default();
            self.build_view_layer(set_scene, &set_layer, LinkedState::ViaSet);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Rec { calls: Vec<String>, relations: Vec<(u64, u64, u32)> }
    impl ViewLayerRelationBuilder for Rec {
        fn sync_view_layer(&mut self, _s: &Scene, _v: &ViewLayer) {}
        fn need_pull_base_into_graph(&mut self, o: u64) -> bool { o != 99 }
        fn build_object_from_view_layer_base(&mut self, o: u64) {
            self.calls.push(format!("base{o}"));
        }
        fn build_collection(&mut self, _f: Option<u64>, c: u64) {
            self.calls.push(format!("collection{c}"));
        }
        fn build_scene_camera(&mut self, _s: &Scene) { self.calls.push("camera".into()); }
        fn build_rigidbody(&mut self, _s: &Scene) {}
        fn build_animdata(&mut self, _id: u64) {}
        fn build_world(&mut self, w: u64) { self.calls.push(format!("world{w}")); }
        fn build_cachefile(&mut self, _c: u64) {}
        fn build_mask(&mut self, _m: u64) {}
        fn build_movieclip(&mut self, _c: u64) {}
        fn build_material(&mut self, _m: u64) {}
        fn build_freestyle_linestyle(&mut self, _l: u64) {}
        fn build_scene_compositor(&mut self, _s: &Scene) {}
        fn build_scene_parameters(&mut self, _s: &Scene) {}
        fn build_scene_audio(&mut self, _s: &Scene) { self.calls.push("audio".into()); }
        fn build_scene_sequencer(&mut self, _s: &Scene) { self.calls.push("seq".into()); }
        fn add_relation(&mut self, f: Key, t: Key, _d: &str, flags: u32) {
            self.relations.push((f.id, t.id, flags));
        }
    }
    fn lc(id: u64, flag: u32, collection_flag: u32, children: Vec<LayerCollection>)
        -> LayerCollection
    {
        LayerCollection { collection_id: id, collection_flag, flag, children }
    }
    #[test]
    fn excluded_parent_children_attach_to_scene_hidden_skipped() {
        let scene = Scene { id: 1, bases: vec![10, 99], ..Default::default() };
        let layer = ViewLayer {
            layer_collections: vec![
                lc(20, LAYER_COLLECTION_EXCLUDE, 0, vec![lc(21, 0, 0, vec![])]),
                lc(22, 0, COLLECTION_HIDE_VIEWPORT, vec![lc(23, 0, 0, vec![])]),
            ],
            ..Default::default()
        };
        let mut b = RelationBuilder::new(Rec::default(), DAG_EVAL_VIEWPORT);
        b.build_view_layer(&scene, &layer, LinkedState::Directly);
        assert!(b.inner.calls.contains(&"base10".to_string()));
        assert!(!b.inner.calls.contains(&"base99".to_string()));
        assert!(b.inner.calls.contains(&"collection21".to_string()));
        assert!(!b.inner.calls.contains(&"collection20".to_string()));
        assert!(!b.inner.calls.contains(&"collection23".to_string()));
        // Child of excluded collection relates directly from the scene.
        assert!(b.inner.relations.contains(&(1, 21, RELATION_CHECK_BEFORE_ADD)));
        assert!(b.inner.calls.contains(&"seq".to_string()));
    }
}

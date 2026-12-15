//! Scene relation building: render entry, camera (including marker
//! cameras), parameters, and compositor effects.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations_scene.cc";
pub const ORIGINAL_LINES: usize = 96;
pub const STATUS: &str =
    "written-partial: compositor add_depsgraph_relations callback is injected; ID-property/animdata/audio/sequencer builders are trait calls";

use std::collections::HashSet;

/// Scene render mode bits verified in DNA_scene_types.h.
pub const R_DOSEQ: u32 = 1 << 0;
pub const R_DOCOMP: u32 = 1 << 6;

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub id: u64,
    pub scemode: u32,
    pub camera: Option<u64>,
    pub marker_cameras: Vec<Option<u64>>,
    pub marker_properties: Vec<Option<u64>>,
    pub properties: Option<u64>,
    pub system_properties: Option<u64>,
    /// (node group ID, missing flag) per compositor effect.
    pub compositor_effects: Vec<(Option<u64>, bool)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub id: u64,
    pub component: &'static str,
    pub operation: Option<&'static str>,
}
impl Key {
    pub fn component(id: u64, component: &'static str) -> Self {
        Self { id, component, operation: None }
    }
    pub fn operation(id: u64, component: &'static str, operation: &'static str) -> Self {
        Self { id, component, operation: Some(operation) }
    }
}

pub trait SceneRelationBuilder {
    fn build_animdata(&mut self, id: u64);
    fn build_scene_audio(&mut self, scene: &Scene);
    fn build_scene_sequencer(&mut self, scene: &Scene);
    fn build_scene_speakers(&mut self, scene: &Scene, view_layer: u64);
    fn build_object(&mut self, object: u64);
    fn build_idproperties(&mut self, id_property: Option<u64>);
    fn build_parameters(&mut self, id: u64);
    fn build_nodetree(&mut self, node_tree: u64);
    fn add_relation(&mut self, from: Key, to: Key, description: &str);
    fn create_node_handle(&mut self, key: Key) -> u64;
    fn compositor_add_relations(&mut self, scene: &Scene, effect_index: usize, handle: u64);
}

/// Built-map tags for the once-only scene builders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuilderTag { Parameters, SceneCompositor }

#[derive(Default)]
pub struct RelationBuilder<B> {
    pub inner: B,
    pub scene: Option<u64>,
    built: HashSet<(u64, BuilderTag)>,
}
impl<B: SceneRelationBuilder> RelationBuilder<B> {
    pub fn new(inner: B) -> Self { Self { inner, scene: None, built: HashSet::new() } }
    fn check_is_built_and_tag(&mut self, id: u64, tag: BuilderTag) -> bool {
        !self.built.insert((id, tag))
    }

    pub fn build_scene_render(&mut self, scene: &Scene, view_layer: u64) {
        self.scene = Some(scene.id);
        let build_compositor = scene.scemode & R_DOCOMP != 0;
        let build_sequencer = scene.scemode & R_DOSEQ != 0;
        self.build_scene_parameters(scene);
        self.inner.build_animdata(scene.id);
        self.inner.build_scene_audio(scene);
        if build_compositor { self.build_scene_compositor(scene); }
        if build_sequencer {
            self.inner.build_scene_sequencer(scene);
            self.inner.build_scene_speakers(scene, view_layer);
        }
        self.build_scene_camera(scene);
    }

    pub fn build_scene_camera(&mut self, scene: &Scene) {
        if let Some(camera) = scene.camera { self.inner.build_object(camera); }
        for marker_camera in &scene.marker_cameras {
            if let Some(camera) = marker_camera {
                if Some(*camera) != scene.camera {
                    self.inner.build_object(*camera);
                }
            }
        }
    }

    pub fn build_scene_parameters(&mut self, scene: &Scene) {
        if self.check_is_built_and_tag(scene.id, BuilderTag::Parameters) { return; }
        self.inner.build_idproperties(scene.properties);
        self.inner.build_idproperties(scene.system_properties);
        self.inner.build_parameters(scene.id);
        self.inner.add_relation(
            Key::operation(scene.id, "PARAMETERS", "PARAMETERS_EXIT"),
            Key::component(scene.id, "SCENE"),
            "Parameters -> Scene Eval",
        );
        for prop in &scene.marker_properties {
            self.inner.build_idproperties(*prop);
        }
    }

    pub fn build_scene_compositor(&mut self, scene: &Scene) {
        if self.check_is_built_and_tag(scene.id, BuilderTag::SceneCompositor) { return; }
        let compositor_key = Key::component(scene.id, "COMPOSITOR");
        for (index, (node_group, missing)) in scene.compositor_effects.iter().enumerate() {
            let Some(node_group) = node_group else { continue };
            if *missing { continue; }
            let output_key = Key::operation(*node_group, "NTREE_OUTPUT", "NTREE_OUTPUT");
            self.inner.add_relation(output_key.clone(), compositor_key.clone(),
                                    "NTree Output -> Compositor");
            self.inner.build_nodetree(*node_group);
            let handle = self.inner.create_node_handle(output_key);
            self.inner.compositor_add_relations(scene, index, handle);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Rec { calls: Vec<String>, relations: Vec<String> }
    impl SceneRelationBuilder for Rec {
        fn build_animdata(&mut self, id: u64) { self.calls.push(format!("anim{id}")); }
        fn build_scene_audio(&mut self, _s: &Scene) { self.calls.push("audio".into()); }
        fn build_scene_sequencer(&mut self, _s: &Scene) { self.calls.push("seq".into()); }
        fn build_scene_speakers(&mut self, _s: &Scene, _v: u64) {
            self.calls.push("speakers".into());
        }
        fn build_object(&mut self, o: u64) { self.calls.push(format!("object{o}")); }
        fn build_idproperties(&mut self, _p: Option<u64>) {}
        fn build_parameters(&mut self, _id: u64) { self.calls.push("params".into()); }
        fn build_nodetree(&mut self, n: u64) { self.calls.push(format!("tree{n}")); }
        fn add_relation(&mut self, _f: Key, _t: Key, d: &str) {
            self.relations.push(d.into());
        }
        fn create_node_handle(&mut self, _k: Key) -> u64 { 42 }
        fn compositor_add_relations(&mut self, _s: &Scene, i: usize, h: u64) {
            self.calls.push(format!("comp{i}:{h}"));
        }
    }
    #[test]
    fn render_builds_by_scemode_and_marker_cameras_once() {
        let scene = Scene {
            id: 1, scemode: R_DOCOMP, camera: Some(10),
            marker_cameras: vec![Some(10), Some(11), None],
            compositor_effects: vec![(Some(20), false), (Some(21), true), (None, false)],
            ..Default::default()
        };
        let mut b = RelationBuilder::new(Rec::default());
        b.build_scene_render(&scene, 2);
        assert_eq!(b.inner.calls,
                   vec!["params", "anim1", "audio", "tree20", "comp0:42",
                        "object10", "object11"]);
        // Once-only: second parameters/compositor build is a no-op.
        let before = b.inner.calls.len();
        b.build_scene_parameters(&scene);
        b.build_scene_compositor(&scene);
        assert_eq!(b.inner.calls.len(), before);
    }
    #[test]
    fn sequencer_mode_adds_speakers() {
        let scene = Scene { id: 1, scemode: R_DOSEQ, ..Default::default() };
        let mut b = RelationBuilder::new(Rec::default());
        b.build_scene_render(&scene, 2);
        assert!(b.inner.calls.contains(&"seq".to_string()));
        assert!(b.inner.calls.contains(&"speakers".to_string()));
    }
}

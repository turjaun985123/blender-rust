//! View-layer node construction: bases, layer collections,
//! cameras, rigid body, world, cache files, masks, movie clips,
//! overrides, freestyle linesets, sequencer/audio and set scenes.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_nodes_view_layer.cc";
pub const ORIGINAL_LINES: usize = 170;
pub const STATUS: &str = "written-partial: DNA Scene/ViewLayer/Base modelled as descriptors; construction order, visibility/linked-state rules and set-scene recursion implemented";

pub const DEG_ID_LINKED_INDIRECTLY: i32 = 0;
pub const DEG_ID_LINKED_VIA_SET: i32 = 1;
pub const DEG_ID_LINKED_DIRECTLY: i32 = 2;

// Collection / layer-collection flags (verified in DNA headers).
pub const COLLECTION_HIDE_VIEWPORT: i32 = 1 << 0;
pub const COLLECTION_HIDE_RENDER: i32 = 1 << 3;
pub const LAYER_COLLECTION_EXCLUDE: i32 = 1 << 4;

#[derive(Clone, Debug, Default)]
pub struct LayerCollectionDesc {
    pub collection_id: u64,
    pub collection_flag: i32,
    pub flag: i32,
    pub children: Vec<LayerCollectionDesc>,
}

#[derive(Clone, Debug, Default)]
pub struct BaseDesc {
    pub object_id: u64,
    pub pull_into_graph: bool,
    pub visibility_animated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FreestyleLineSetDesc {
    pub group_collection: Option<u64>,
    pub linestyle_id: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayerDesc {
    pub id: u64,
    pub bases: Vec<BaseDesc>,
    pub layer_collections: Vec<LayerCollectionDesc>,
    pub material_override: Option<u64>,
    pub world_override: Option<u64>,
    pub freestyle_linesets: Vec<FreestyleLineSetDesc>,
}

#[derive(Clone, Debug, Default)]
pub struct SceneDesc {
    pub id: u64,
    pub camera_id: Option<u64>,
    pub has_rigidbody_world: bool,
    pub has_animdata: bool,
    pub world_id: Option<u64>,
    pub set_scene: Option<Box<SceneDesc>>,
    pub set_view_layer: Option<ViewLayerDesc>,
}

#[derive(Clone, Debug, Default)]
pub struct MainDesc {
    pub cachefile_ids: Vec<u64>,
    pub mask_ids: Vec<u64>,
    pub movieclip_ids: Vec<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationNode {
    pub owner_id: u64,
    pub component_type: String,
    pub opcode: String,
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayerBuilder {
    pub mode_is_render: bool,
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
    pub view_layer_index: i32,
    pub has_time_source: bool,
    pub has_animated_visibility: bool,
    pub scene_linked_state: i32,
    pub operations: Vec<OperationNode>,
    /// (base_index, object, linked_state, visible)
    pub built_objects: Vec<(i32, u64, i32, bool)>,
    pub built_collections: Vec<u64>,
    pub built_steps: Vec<String>,
}

impl ViewLayerBuilder {
    fn add_operation(&mut self, owner: u64, component: &str, opcode: &str) {
        self.operations.push(OperationNode {
            owner_id: owner,
            component_type: component.to_string(),
            opcode: opcode.to_string(),
        });
    }
    fn build_object(&mut self, base_index: i32, object: u64, linked_state: i32, visible: bool) {
        self.built_objects.push((base_index, object, linked_state, visible));
    }

    pub fn build_layer_collections(&mut self, layer_collections: &[LayerCollectionDesc]) {
        let visibility_flag = if self.mode_is_render {
            COLLECTION_HIDE_RENDER
        } else {
            COLLECTION_HIDE_VIEWPORT
        };
        for lc in layer_collections {
            if lc.collection_flag & visibility_flag != 0 {
                continue;
            }
            if lc.flag & LAYER_COLLECTION_EXCLUDE == 0 {
                self.built_collections.push(lc.collection_id);
            }
            self.build_layer_collections(&lc.children);
        }
    }

    pub fn build_freestyle_lineset(&mut self, lineset: &FreestyleLineSetDesc) {
        if let Some(group) = lineset.group_collection {
            self.built_collections.push(group);
        }
        if let Some(linestyle) = lineset.linestyle_id {
            self.built_steps.push(format!("build_freestyle_linestyle:{linestyle}"));
        }
    }

    pub fn build_view_layer(
        &mut self,
        main: &MainDesc,
        scene: &SceneDesc,
        view_layer: &ViewLayerDesc,
        linked_state: i32,
    ) {
        self.view_layer_index = 0;
        self.scene_linked_state = linked_state;
        self.add_operation(scene.id, "HIERARCHY", "HIERARCHY");
        self.has_time_source = true;
        self.scene = Some(scene.id);
        self.view_layer = Some(view_layer.id);

        let mut base_index = 0;
        for base in &view_layer.bases {
            if !base.pull_into_graph {
                continue;
            }
            // Visible for driver purposes even if restricted.
            self.build_object(base_index, base.object_id, linked_state, true);
            base_index += 1;
            if !self.has_animated_visibility && base.visibility_animated {
                self.has_animated_visibility = true;
            }
        }
        self.build_layer_collections(&view_layer.layer_collections);
        if let Some(camera) = scene.camera_id {
            self.build_object(-1, camera, DEG_ID_LINKED_INDIRECTLY, true);
        }
        if scene.has_rigidbody_world {
            self.built_steps.push("build_rigidbody".into());
        }
        if scene.has_animdata {
            self.built_steps.push("build_animdata".into());
        }
        if let Some(world) = scene.world_id {
            self.built_steps.push(format!("build_world:{world}"));
        }
        for &cachefile in &main.cachefile_ids {
            self.built_steps.push(format!("build_cachefile:{cachefile}"));
        }
        for &mask in &main.mask_ids {
            self.built_steps.push(format!("build_mask:{mask}"));
        }
        for &clip in &main.movieclip_ids {
            self.built_steps.push(format!("build_movieclip:{clip}"));
        }
        if let Some(material) = view_layer.material_override {
            self.built_steps.push(format!("build_material:{material}"));
        }
        if let Some(world) = view_layer.world_override {
            self.built_steps.push(format!("build_world:{world}"));
        }
        for lineset in &view_layer.freestyle_linesets {
            self.build_freestyle_lineset(lineset);
        }
        if linked_state == DEG_ID_LINKED_DIRECTLY {
            self.built_steps.push("build_scene_audio".into());
            self.built_steps.push("build_scene_sequencer".into());
        }
        self.add_operation(scene.id, "LAYER_COLLECTIONS", "VIEW_LAYER_EVAL");
        self.built_steps.push("build_scene_compositor".into());
        self.built_steps.push("build_scene_parameters".into());
        if let (Some(set_scene), Some(set_view_layer)) = (&scene.set_scene, &scene.set_view_layer) {
            self.build_view_layer(main, set_scene, set_view_layer, DEG_ID_LINKED_VIA_SET);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (MainDesc, SceneDesc, ViewLayerDesc) {
        let main = MainDesc {
            cachefile_ids: vec![50],
            mask_ids: vec![51],
            movieclip_ids: vec![52],
        };
        let scene = SceneDesc {
            id: 1,
            camera_id: Some(10),
            has_rigidbody_world: true,
            has_animdata: true,
            world_id: Some(60),
            set_scene: None,
            set_view_layer: None,
        };
        let view_layer = ViewLayerDesc {
            id: 2,
            bases: vec![
                BaseDesc { object_id: 10, pull_into_graph: true, visibility_animated: false },
                BaseDesc { object_id: 11, pull_into_graph: false, visibility_animated: true },
                BaseDesc { object_id: 12, pull_into_graph: true, visibility_animated: true },
            ],
            layer_collections: vec![
                LayerCollectionDesc {
                    collection_id: 20,
                    collection_flag: 0,
                    flag: 0,
                    children: vec![LayerCollectionDesc {
                        collection_id: 21,
                        collection_flag: COLLECTION_HIDE_VIEWPORT,
                        flag: 0,
                        children: vec![],
                    }],
                },
                LayerCollectionDesc {
                    collection_id: 22,
                    collection_flag: 0,
                    flag: LAYER_COLLECTION_EXCLUDE,
                    children: vec![LayerCollectionDesc {
                        collection_id: 23,
                        collection_flag: 0,
                        flag: 0,
                        children: vec![],
                    }],
                },
            ],
            material_override: Some(70),
            world_override: None,
            freestyle_linesets: vec![FreestyleLineSetDesc {
                group_collection: Some(24),
                linestyle_id: Some(80),
            }],
        };
        (main, scene, view_layer)
    }

    #[test]
    fn view_layer_build() {
        let (main, scene, view_layer) = sample();
        let mut b = ViewLayerBuilder::default();
        b.build_view_layer(&main, &scene, &view_layer, DEG_ID_LINKED_DIRECTLY);
        assert!(b.has_time_source);
        assert!(b.has_animated_visibility);
        // Bases 10 and 12 pulled (indices 0,1), camera indirect.
        assert_eq!(
            b.built_objects,
            vec![
                (0, 10, DEG_ID_LINKED_DIRECTLY, true),
                (1, 12, DEG_ID_LINKED_DIRECTLY, true),
                (-1, 10, DEG_ID_LINKED_INDIRECTLY, true),
            ]
        );
        // Hidden child 21 skipped; excluded 22 skipped but its
        // child 23 still visited; freestyle group 24 built.
        assert_eq!(b.built_collections, vec![20, 23, 24]);
        assert!(b.operations.iter().any(|op| op.opcode == "VIEW_LAYER_EVAL"));
        assert!(b.built_steps.contains(&"build_scene_sequencer".to_string()));
        assert!(b.built_steps.contains(&"build_cachefile:50".to_string()));
    }

    #[test]
    fn set_scene_recursion_skips_sequencer() {
        let (main, mut scene, view_layer) = sample();
        scene.set_scene = Some(Box::new(SceneDesc { id: 3, ..Default::default() }));
        scene.set_view_layer = Some(ViewLayerDesc { id: 4, ..Default::default() });
        let mut b = ViewLayerBuilder::default();
        b.build_view_layer(&main, &scene, &view_layer, DEG_ID_LINKED_DIRECTLY);
        // Sequencer built once (direct scene only, not the set).
        assert_eq!(
            b.built_steps.iter().filter(|s| *s == "build_scene_sequencer").count(),
            1
        );
        assert_eq!(b.scene, Some(3));
    }

    #[test]
    fn render_mode_uses_render_hide_flag() {
        let collections = vec![LayerCollectionDesc {
            collection_id: 20,
            collection_flag: COLLECTION_HIDE_VIEWPORT,
            flag: 0,
            children: vec![],
        }];
        let mut viewport = ViewLayerBuilder::default();
        viewport.build_layer_collections(&collections);
        assert!(viewport.built_collections.is_empty());
        let mut render = ViewLayerBuilder { mode_is_render: true, ..Default::default() };
        render.build_layer_collections(&collections);
        assert_eq!(render.built_collections, vec![20]);
    }
}

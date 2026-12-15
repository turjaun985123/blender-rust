//! Scene node construction for the render pipeline: scene ID,
//! time source, animation, parameters, audio, compositor,
//! sequencer, speakers and cameras (including marker cameras).

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_nodes_scene.cc";
pub const ORIGINAL_LINES: usize = 91;
pub const STATUS: &str = "written-partial: DNA Scene/ViewLayer modelled as descriptors; construction order, guards and marker-camera handling implemented";

// Render scene mode flags (DNA_scene_types.h).
pub const R_DOSEQ: i32 = 1 << 0;
pub const R_DOCOMP: i32 = 1 << 6;

pub const TAG_PARAMETERS: i32 = 1 << 1;
pub const TAG_SCENE_COMPOSITOR: i32 = 1 << 4;
pub const DEG_ID_LINKED_INDIRECTLY: i32 = 0;
pub const DEG_ID_LINKED_DIRECTLY: i32 = 2;

#[derive(Clone, Debug, Default)]
pub struct TimeMarkerDesc {
    pub camera_id: Option<u64>,
    pub has_properties: bool,
}

#[derive(Clone, Debug, Default)]
pub struct CompositorEffectDesc {
    pub node_group: Option<u64>,
    pub node_group_missing: bool,
    pub has_system_properties: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SceneDesc {
    pub id: u64,
    pub scene_mode: i32,
    pub camera_id: Option<u64>,
    pub markers: Vec<TimeMarkerDesc>,
    pub compositor_effects: Vec<CompositorEffectDesc>,
    pub has_id_properties: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationNode {
    pub owner_id: u64,
    pub component_type: String,
    pub opcode: String,
}

#[derive(Clone, Debug, Default)]
pub struct SceneBuilder {
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
    pub operations: Vec<OperationNode>,
    pub built_objects: Vec<(u64, i32, bool)>, // (object, linked_state, visible)
    pub built_steps: Vec<String>,
    pub has_time_source: bool,
    pub scene_linked_state: i32,
    built_tags: std::collections::HashMap<u64, i32>,
}

impl SceneBuilder {
    fn check_and_tag(&mut self, id: u64, tag: i32) -> bool {
        let entry = self.built_tags.entry(id).or_insert(0);
        let result = (*entry & tag) == tag;
        *entry |= tag;
        result
    }
    fn add_operation(&mut self, owner: u64, component: &str, opcode: &str) {
        if self
            .operations
            .iter()
            .any(|op| op.owner_id == owner && op.component_type == component && op.opcode == opcode)
        {
            return;
        }
        self.operations.push(OperationNode {
            owner_id: owner,
            component_type: component.to_string(),
            opcode: opcode.to_string(),
        });
    }
    fn build_object(&mut self, object: u64, linked_state: i32, visible: bool) {
        self.built_objects.push((object, linked_state, visible));
    }

    pub fn build_scene_render(&mut self, scene: &SceneDesc, view_layer: u64) {
        self.scene = Some(scene.id);
        self.view_layer = Some(view_layer);
        let build_compositor = scene.scene_mode & R_DOCOMP != 0;
        let build_sequencer = scene.scene_mode & R_DOSEQ != 0;
        self.scene_linked_state = DEG_ID_LINKED_DIRECTLY;
        self.has_time_source = true;
        self.built_steps.push("build_animdata".into());
        self.build_scene_parameters(scene);
        self.built_steps.push("build_scene_audio".into());
        if build_compositor {
            self.build_scene_compositor(scene);
        }
        if build_sequencer {
            self.built_steps.push("build_scene_sequencer".into());
            self.built_steps.push("build_scene_speakers".into());
        }
        self.build_scene_camera(scene);
    }

    pub fn build_scene_camera(&mut self, scene: &SceneDesc) {
        if let Some(camera) = scene.camera_id {
            self.build_object(camera, DEG_ID_LINKED_INDIRECTLY, true);
        }
        for marker in &scene.markers {
            if let Some(camera) = marker.camera_id {
                if Some(camera) != scene.camera_id {
                    self.build_object(camera, DEG_ID_LINKED_INDIRECTLY, true);
                }
            }
        }
    }

    pub fn build_scene_parameters(&mut self, scene: &SceneDesc) {
        if self.check_and_tag(scene.id, TAG_PARAMETERS) {
            return;
        }
        self.built_steps.push("build_parameters".into());
        if scene.has_id_properties {
            self.built_steps.push("build_idproperties".into());
        }
        self.add_operation(scene.id, "SCENE", "SCENE_EVAL");
        for marker in &scene.markers {
            if marker.has_properties {
                self.built_steps.push("build_marker_idproperties".into());
            }
        }
    }

    pub fn build_scene_compositor(&mut self, scene: &SceneDesc) {
        if self.check_and_tag(scene.id, TAG_SCENE_COMPOSITOR) {
            return;
        }
        // Empty-but-present operation so it is not a no-op.
        self.add_operation(scene.id, "COMPOSITOR", "COMPOSITOR_EVAL");
        for effect in &scene.compositor_effects {
            let Some(node_group) = effect.node_group else {
                continue;
            };
            if effect.node_group_missing {
                continue;
            }
            self.built_steps.push(format!("build_nodetree:{node_group}"));
            if effect.has_system_properties {
                self.built_steps.push("build_idproperties".into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> SceneDesc {
        SceneDesc {
            id: 1,
            scene_mode: R_DOCOMP | R_DOSEQ,
            camera_id: Some(10),
            markers: vec![
                TimeMarkerDesc { camera_id: Some(10), has_properties: true },
                TimeMarkerDesc { camera_id: Some(11), has_properties: false },
                TimeMarkerDesc { camera_id: None, has_properties: false },
            ],
            compositor_effects: vec![
                CompositorEffectDesc {
                    node_group: Some(20),
                    node_group_missing: false,
                    has_system_properties: true,
                },
                CompositorEffectDesc {
                    node_group: Some(21),
                    node_group_missing: true,
                    has_system_properties: false,
                },
                CompositorEffectDesc::default(),
            ],
            has_id_properties: true,
        }
    }

    #[test]
    fn render_build_order_and_cameras() {
        let mut b = SceneBuilder::default();
        b.build_scene_render(&scene(), 2);
        assert!(b.has_time_source);
        assert_eq!(b.scene_linked_state, DEG_ID_LINKED_DIRECTLY);
        // Scene camera once, marker camera once, no duplicates.
        assert_eq!(
            b.built_objects,
            vec![(10, DEG_ID_LINKED_INDIRECTLY, true), (11, DEG_ID_LINKED_INDIRECTLY, true)]
        );
        assert!(b.built_steps.contains(&"build_scene_sequencer".to_string()));
        assert!(b.operations.iter().any(|op| op.opcode == "SCENE_EVAL"));
        assert!(b.operations.iter().any(|op| op.opcode == "COMPOSITOR_EVAL"));
        assert!(b.built_steps.contains(&"build_nodetree:20".to_string()));
        assert!(!b.built_steps.contains(&"build_nodetree:21".to_string()));
    }

    #[test]
    fn mode_flags_gate_compositor_and_sequencer() {
        let mut s = scene();
        s.scene_mode = 0;
        let mut b = SceneBuilder::default();
        b.build_scene_render(&s, 2);
        assert!(!b.operations.iter().any(|op| op.opcode == "COMPOSITOR_EVAL"));
        assert!(!b.built_steps.contains(&"build_scene_sequencer".to_string()));
    }

    #[test]
    fn parameters_and_compositor_guarded() {
        let s = scene();
        let mut b = SceneBuilder::default();
        b.build_scene_parameters(&s);
        b.build_scene_parameters(&s);
        assert_eq!(b.operations.iter().filter(|op| op.opcode == "SCENE_EVAL").count(), 1);
        b.build_scene_compositor(&s);
        b.build_scene_compositor(&s);
        assert_eq!(
            b.built_steps.iter().filter(|s| *s == "build_nodetree:20").count(),
            1
        );
    }
}

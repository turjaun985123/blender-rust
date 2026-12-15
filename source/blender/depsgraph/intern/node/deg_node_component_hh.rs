//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_component.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_component.hh";
pub const ORIGINAL_LINES: usize = 265;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type OperationIndex = usize;
pub type IdNodeIndex = usize;

/// Operation identity inside a component: code plus optional name/tag to
/// tell same-code operations apart (e.g. per-property or per-modifier).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OperationIdKey {
    pub opcode: i32,
    pub name_tag: i32,
    pub name: String,
}
impl OperationIdKey {
    pub fn new(opcode: i32) -> Self {
        Self { opcode, name_tag: -1, name: String::new() }
    }
    pub fn named(opcode: i32, name: impl Into<String>, name_tag: i32) -> Self {
        Self { opcode, name_tag, name: name.into() }
    }
    pub fn identifier(&self) -> String {
        format!("OperationIDKey({}, {})", self.opcode, self.name)
    }
}

/// Concrete component kinds declared in this header. `tag_cow_on_update`
/// is false for the kinds declared with the no-COW-tag macro variant;
/// Parameters and Audio override the rule per-ID / per-tag instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentKind {
    Animation,
    BatchCache,
    Bone,
    Cache,
    CopyOnWrite,
    ImageAnimation,
    Geometry,
    LayerCollections,
    Parameters,
    Particles,
    ParticleSettings,
    PointCache,
    Pose,
    Sequencer,
    Compositor,
    Shading,
    Transform,
    ObjectFromLayer,
    Hierarchy,
    Instancing,
    Synchronization,
    Audio,
    Armature,
    GenericDatablock,
    Scene,
    Visibility,
    NTreeOutput,
    NTreeGeometryPreprocess,
    ParametersSpecial,
    AudioSpecial,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentKindInfo {
    pub kind: ComponentKind,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
    pub depends_on_cow: bool,
    pub tag_cow_on_update: bool,
}
pub const COMPONENT_KIND_INFOS: &[ComponentKindInfo] = &[
    ComponentKindInfo { kind: ComponentKind::Animation, type_name: "Animation Component", id_recalc_tag: 4, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::BatchCache, type_name: "BatchCache Component", id_recalc_tag: 128, depends_on_cow: true, tag_cow_on_update: false },
    ComponentKindInfo { kind: ComponentKind::Bone, type_name: "Bone Component", id_recalc_tag: 2, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Cache, type_name: "Cache Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::CopyOnWrite, type_name: "CopyOnWrite Component", id_recalc_tag: 8192, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::ImageAnimation, type_name: "ImageAnimation Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Geometry, type_name: "Geometry Component", id_recalc_tag: 2, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::LayerCollections, type_name: "LayerCollections Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Parameters, type_name: "Parameters Component", id_recalc_tag: 2097152, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Particles, type_name: "Particles Component", id_recalc_tag: 2, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::ParticleSettings, type_name: "ParticleSettings Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::PointCache, type_name: "PointCache Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Pose, type_name: "Pose Component", id_recalc_tag: 2, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Sequencer, type_name: "Sequencer Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Compositor, type_name: "Compositor Component", id_recalc_tag: 134217728, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Shading, type_name: "Shading Component", id_recalc_tag: 128, depends_on_cow: true, tag_cow_on_update: false },
    ComponentKindInfo { kind: ComponentKind::Transform, type_name: "Transform Component", id_recalc_tag: 1, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::ObjectFromLayer, type_name: "ObjectFromLayer Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: false },
    ComponentKindInfo { kind: ComponentKind::Hierarchy, type_name: "Hierarchy Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: false },
    ComponentKindInfo { kind: ComponentKind::Instancing, type_name: "Instancing Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Synchronization, type_name: "Synchronization Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Audio, type_name: "Audio Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Armature, type_name: "Armature Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::GenericDatablock, type_name: "GenericDatablock Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Scene, type_name: "Scene Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::Visibility, type_name: "Visibility Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: false },
    ComponentKindInfo { kind: ComponentKind::NTreeOutput, type_name: "NTreeOutput Component", id_recalc_tag: 33554432, depends_on_cow: true, tag_cow_on_update: true },
    ComponentKindInfo { kind: ComponentKind::NTreeGeometryPreprocess, type_name: "NTreeGeometryPreprocess Component", id_recalc_tag: 0, depends_on_cow: true, tag_cow_on_update: true },
];
pub fn component_kind_info(kind: ComponentKind) -> Option<&'static ComponentKindInfo> {
    COMPONENT_KIND_INFOS.iter().find(|i| i.kind == kind)
}

/// ID recalc flag values needed by the special-case components.
pub mod id_recalc {
    pub const FRAME_CHANGE: i32 = 1 << 15;
}

/// Whether tagging this component must first tag copy-on-eval.
/// `id_type_supports_params_without_cow` is the Parameters special case;
/// Audio skips COW tagging for pure frame changes.
pub fn need_tag_cow_before_update(
    kind: ComponentKind,
    tag: i32,
    id_type_supports_params_without_cow: bool,
) -> bool {
    match kind {
        ComponentKind::Parameters | ComponentKind::ParametersSpecial => {
            !id_type_supports_params_without_cow
        }
        ComponentKind::Audio | ComponentKind::AudioSpecial => {
            tag != id_recalc::FRAME_CHANGE
        }
        other => component_kind_info(other).map(|i| i.tag_cow_on_update).unwrap_or(true),
    }
}
pub fn depends_on_cow(kind: ComponentKind) -> bool {
    component_kind_info(kind).map(|i| i.depends_on_cow).unwrap_or(true)
}

/// Component node: owns operation nodes (indices into graph storage).
#[derive(Debug, Clone, Default)]
pub struct ComponentNode {
    pub kind: Option<ComponentKind>,
    pub name: String,
    pub owner: Option<IdNodeIndex>,
    /// Build-time lookup map; drained into `operations` at finalize.
    pub operations_map: Option<HashMap<OperationIdKey, OperationIndex>>,
    pub operations: Vec<OperationIndex>,
    pub entry_operation: Option<OperationIndex>,
    pub exit_operation: Option<OperationIndex>,
    pub possibly_affects_visible_id: bool,
    pub affects_visible_id: bool,
    pub is_user_modified: bool,
    /// Bone components only: pose channel (bone) name.
    pub bone_name: Option<String>,
}
impl ComponentNode {
    pub fn new(kind: ComponentKind, name: impl Into<String>) -> Self {
        Self {
            kind: Some(kind),
            name: name.into(),
            operations_map: Some(HashMap::new()),
            ..Self::default()
        }
    }
    pub fn identifier(&self) -> String {
        let type_name = self.kind
            .and_then(component_kind_info)
            .map(|i| i.type_name)
            .unwrap_or("Component");
        if self.name.is_empty() {
            type_name.to_string()
        } else {
            format!("{} '{}'", type_name, self.name)
        }
    }
    pub fn find_operation(&self, key: &OperationIdKey) -> Option<OperationIndex> {
        if let Some(map) = &self.operations_map {
            return map.get(key).copied();
        }
        None
    }
    pub fn has_operation(&self, key: &OperationIdKey) -> bool {
        self.find_operation(key).is_some()
    }
    pub fn set_entry_operation(&mut self, op: OperationIndex) {
        assert!(self.entry_operation.is_none());
        self.entry_operation = Some(op);
    }
    pub fn set_exit_operation(&mut self, op: OperationIndex) {
        assert!(self.exit_operation.is_none());
        self.exit_operation = Some(op);
    }
    pub fn entry(&self) -> Option<OperationIndex> {
        self.entry_operation.or_else(|| self.single_operation())
    }
    pub fn exit(&self) -> Option<OperationIndex> {
        self.exit_operation.or_else(|| self.single_operation())
    }
    fn single_operation(&self) -> Option<OperationIndex> {
        if let Some(map) = &self.operations_map {
            if map.len() == 1 { return map.values().next().copied(); }
            return None;
        }
        if self.operations.len() == 1 { Some(self.operations[0]) } else { None }
    }
    pub fn clear_operations(&mut self) {
        self.operations_map = None;
        self.operations.clear();
        self.entry_operation = None;
        self.exit_operation = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cow_tag_rules() {
        assert!(!need_tag_cow_before_update(ComponentKind::Shading, 0, false));
        assert!(need_tag_cow_before_update(ComponentKind::Geometry, 0, false));
        assert!(!need_tag_cow_before_update(
            ComponentKind::Audio, id_recalc::FRAME_CHANGE, false));
        assert!(need_tag_cow_before_update(ComponentKind::Audio, 1, false));
        assert!(!need_tag_cow_before_update(ComponentKind::Parameters, 0, true));
        assert!(need_tag_cow_before_update(ComponentKind::Parameters, 0, false));
    }
    #[test]
    fn identifier_and_single_op_entry() {
        let mut c = ComponentNode::new(ComponentKind::Bone, "Arm");
        assert_eq!(c.identifier(), "Bone Component 'Arm'");
        c.operations_map.as_mut().unwrap()
            .insert(OperationIdKey::new(3), 9);
        assert_eq!(c.entry(), Some(9));
        assert!(c.has_operation(&OperationIdKey::new(3)));
    }
}

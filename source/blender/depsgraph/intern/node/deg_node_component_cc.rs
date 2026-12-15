//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_component.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_component.cc";
pub const ORIGINAL_LINES: usize = 354;
pub const STATUS: &str = "written-partial: bone pose-channel lookup needs pose data; operation callbacks stored as presence flags, graph entry-tagging applied by caller";

use std::collections::HashMap;

pub type OperationIndex = usize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OperationIdKey {
    pub opcode: i32,
    pub name_tag: i32,
    pub name: String,
}
impl OperationIdKey {
    pub fn new(opcode: i32, name: impl Into<String>, name_tag: i32) -> Self {
        Self { opcode, name_tag, name: name.into() }
    }
    pub fn identifier(&self) -> String {
        format!("OperationIDKey({}, {})", self.opcode, self.name)
    }
}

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
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentKindInfo {
    pub kind: ComponentKind,
    pub type_name: &'static str,
    pub id_recalc_tag: i32,
    pub depends_on_cow: bool,
    pub tag_cow_on_update: bool,
}
/// Registration table, in upstream registration order, with the recalc
/// tag each component kind answers to.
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
pub fn deg_register_component_depsnodes() -> &'static [ComponentKindInfo] {
    COMPONENT_KIND_INFOS
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OperationRecord {
    pub opcode: i32,
    pub name: String,
    pub name_tag: i32,
    pub has_callback: bool,
    pub owner_component: Option<usize>,
    pub tagged: bool,
    pub user_modified: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ComponentNode {
    pub kind: Option<ComponentKind>,
    pub name: String,
    pub owner: Option<usize>,
    pub operations_map: Option<HashMap<OperationIdKey, OperationIndex>>,
    pub operations: Vec<OperationIndex>,
    pub entry_operation: Option<OperationIndex>,
    pub exit_operation: Option<OperationIndex>,
    pub possibly_affects_visible_id: bool,
    pub affects_visible_id: bool,
    pub is_user_modified: bool,
    pub bone_name: Option<String>,
}
impl ComponentNode {
    pub fn new(kind: ComponentKind) -> Self {
        Self {
            kind: Some(kind),
            operations_map: Some(HashMap::new()),
            ..Self::default()
        }
    }
    /// Bone components resolve their pose channel from the sub-data name.
    pub fn init_bone(&mut self, bone_name: &str, pose_bones: &[String]) -> bool {
        self.name = bone_name.to_string();
        if pose_bones.iter().any(|b| b == bone_name) {
            self.bone_name = Some(bone_name.to_string());
            true
        } else {
            self.bone_name = None;
            false
        }
    }
    pub fn identifier(&self) -> String {
        let type_name = self.kind
            .and_then(|k| COMPONENT_KIND_INFOS.iter().find(|i| i.kind == k))
            .map(|i| i.type_name)
            .unwrap_or("Component");
        if self.name.is_empty() {
            type_name.to_string()
        } else {
            format!("{} '{}'", type_name, self.name)
        }
    }
    pub fn find_operation(&self, key: &OperationIdKey) -> Option<OperationIndex> {
        self.operations_map.as_ref().and_then(|m| m.get(key).copied())
    }
    pub fn get_operation(&self, key: &OperationIdKey) -> OperationIndex {
        self.find_operation(key).expect("operation must exist")
    }
    pub fn has_operation(&self, key: &OperationIdKey) -> bool {
        self.find_operation(key).is_some()
    }

    /// Add an operation, reusing (and updating) an existing node with the
    /// same key when one was partially created earlier. `storage` is the
    /// graph-owned operation list. Returns the operation index.
    pub fn add_operation(
        &mut self,
        storage: &mut Vec<OperationRecord>,
        has_callback: bool,
        opcode: i32,
        name: &str,
        name_tag: i32,
    ) -> OperationIndex {
        let key = OperationIdKey::new(opcode, name, name_tag);
        if let Some(existing) = self.find_operation(&key) {
            storage[existing].has_callback = has_callback;
            return existing;
        }
        let index = storage.len();
        storage.push(OperationRecord {
            opcode,
            name: name.to_string(),
            name_tag,
            has_callback,
            owner_component: self.owner,
            tagged: false,
            user_modified: false,
        });
        if let Some(map) = self.operations_map.as_mut() {
            map.insert(key, index);
        } else {
            self.operations.push(index);
        }
        index
    }
    pub fn set_entry_operation(&mut self, op: OperationIndex) {
        assert!(self.entry_operation.is_none());
        self.entry_operation = Some(op);
    }
    pub fn set_exit_operation(&mut self, op: OperationIndex) {
        assert!(self.exit_operation.is_none());
        self.exit_operation = Some(op);
    }
    pub fn clear_operations(&mut self) {
        self.operations_map = None;
        self.operations.clear();
    }
    /// Tag every operation; returns indices the caller must entry-tag.
    pub fn tag_update(
        &self,
        storage: &mut [OperationRecord],
        from_user_edit: bool,
    ) -> Vec<OperationIndex> {
        let indices: Vec<OperationIndex> = match &self.operations_map {
            Some(map) => map.values().copied().collect(),
            None => self.operations.clone(),
        };
        for &i in &indices {
            storage[i].tagged = true;
            if from_user_edit { storage[i].user_modified = true; }
        }
        indices
    }
    pub fn entry_operation(&self) -> Option<OperationIndex> {
        self.entry_operation.or_else(|| self.single_operation())
    }
    pub fn exit_operation(&self) -> Option<OperationIndex> {
        self.exit_operation.or_else(|| self.single_operation())
    }
    fn single_operation(&self) -> Option<OperationIndex> {
        match &self.operations_map {
            Some(map) if map.len() == 1 => map.values().next().copied(),
            Some(_) => None,
            None if self.operations.len() == 1 => Some(self.operations[0]),
            None => None,
        }
    }
    /// Drain the build-time map into the flat operation list.
    pub fn finalize_build(&mut self) {
        if let Some(map) = self.operations_map.take() {
            self.operations.reserve(map.len());
            self.operations.extend(map.into_values());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_reuse_and_finalize() {
        let mut storage = Vec::new();
        let mut c = ComponentNode::new(ComponentKind::Geometry);
        let a = c.add_operation(&mut storage, false, 34, "Bevel", -1);
        let b = c.add_operation(&mut storage, true, 34, "Bevel", -1);
        assert_eq!(a, b);
        assert!(storage[a].has_callback);
        c.add_operation(&mut storage, true, 35, "", -1);
        assert_eq!(c.entry_operation(), None);
        let tagged = c.tag_update(&mut storage, true);
        assert_eq!(tagged.len(), 2);
        assert!(storage.iter().all(|o| o.tagged && o.user_modified));
        c.finalize_build();
        assert_eq!(c.operations.len(), 2);
        assert!(c.operations_map.is_none());
    }
    #[test]
    fn registration_table() {
        let infos = deg_register_component_depsnodes();
        assert_eq!(infos.len(), 28);
        let geo = infos.iter().find(|i| i.kind == ComponentKind::Geometry).unwrap();
        assert_eq!(geo.id_recalc_tag, 1 << 1);
    }
}

//! Template relation helpers: generic key resolution, node-handle
//! relations, transform dependency with the rigid-body geometry rule,
//! and same-bone / same-nodetree false-cycle checks.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/deg_builder_relations_impl.h";
pub const ORIGINAL_LINES: usize = 214;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub const RB_SHAPE_CONVEXH: i32 = 5;
pub const RB_SHAPE_TRIMESH: i32 = 6;
pub const RBO_MESH_BASE: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeType { Transform, Bone, Parameters, Geometry, CopyOnEval }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationCode {
    Operation, TransformEval, BoneLocal, BoneDone, ParametersEval,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComponentKey { pub id: u64, pub node_type: NodeType, pub subdata: String }
impl ComponentKey {
    pub fn new(id: u64, node_type: NodeType) -> Self {
        Self { id, node_type, subdata: String::new() }
    }
    pub fn identifier(&self) -> String {
        format!("{}:{:?}:{}", self.id, self.node_type, self.subdata)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationKey {
    pub id: u64, pub node_type: NodeType, pub subdata: String,
    pub operation_code: OperationCode,
}
impl OperationKey {
    pub fn new(id: u64, node_type: NodeType, operation_code: OperationCode) -> Self {
        Self { id, node_type, subdata: String::new(), operation_code }
    }
    pub fn identifier(&self) -> String {
        format!("{}:{:?}:{:?}", self.id, self.node_type, self.operation_code)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TimeSourceKey;
impl TimeSourceKey {
    pub fn identifier(&self) -> String { "TimeSource".into() }
}

/// Any key the builder can resolve to a node index.
pub trait BuilderKey {
    fn identifier(&self) -> String;
    fn resolve(&self, builder: &RelationBuilder) -> Option<usize>;
}
impl BuilderKey for ComponentKey {
    fn identifier(&self) -> String { ComponentKey::identifier(self) }
    fn resolve(&self, builder: &RelationBuilder) -> Option<usize> {
        builder.component_nodes.get(self).copied()
    }
}
impl BuilderKey for OperationKey {
    fn identifier(&self) -> String { OperationKey::identifier(self) }
    fn resolve(&self, builder: &RelationBuilder) -> Option<usize> {
        builder.operation_nodes.get(self).copied()
    }
}

#[derive(Clone, Debug)]
pub struct NodeInfo {
    pub entry_operation: usize,
    pub exit_operation: usize,
    pub owner_component: usize,
    pub owner_id_node: usize,
    pub owner_name: String,
    pub owner_id_code: String,
    pub operation_code: OperationCode,
}

#[derive(Clone, Debug)]
pub struct DepsNodeHandle { pub node: usize, pub default_name: String }

#[derive(Clone, Copy, Debug)]
pub struct RigidBodyObject { pub shape: i32, pub mesh_source: i32 }

pub fn rigidbody_object_depends_on_evaluated_geometry(
    rbo: Option<&RigidBodyObject>,
) -> bool {
    let Some(rbo) = rbo else { return false };
    if matches!(rbo.shape, RB_SHAPE_CONVEXH | RB_SHAPE_TRIMESH)
        && rbo.mesh_source != RBO_MESH_BASE
    {
        return true;
    }
    false
}

#[derive(Default)]
pub struct RelationBuilder {
    pub component_nodes: HashMap<ComponentKey, usize>,
    pub operation_nodes: HashMap<OperationKey, usize>,
    pub nodes: Vec<NodeInfo>,
    pub time_source: Option<usize>,
    pub relations: Vec<(usize, usize, String, u32)>,
    pub errors: Vec<String>,
    pub stack_entries: Vec<String>,
}
impl RelationBuilder {
    pub fn add_node(&mut self, info: NodeInfo) -> usize {
        self.nodes.push(info);
        self.nodes.len() - 1
    }
    fn exit_of(&self, node: usize) -> Option<usize> {
        self.nodes.get(node).map(|n| n.exit_operation)
    }
    fn entry_of(&self, node: usize) -> Option<usize> {
        self.nodes.get(node).map(|n| n.entry_operation)
    }
    pub fn find_operation_node<K: BuilderKey>(&self, key: &K) -> Option<usize> {
        key.resolve(self).and_then(|node| self.exit_of(node))
    }
    pub fn add_operation_relation(&mut self, from: usize, to: usize,
                                  description: &str, flags: u32) -> usize {
        self.relations.push((from, to, description.to_string(), flags));
        self.relations.len() - 1
    }

    pub fn add_relation<KFrom: BuilderKey, KTo: BuilderKey>(
        &mut self, key_from: &KFrom, key_to: &KTo, description: &str, flags: u32,
    ) -> Option<usize> {
        let op_from = key_from.resolve(self).and_then(|n| self.exit_of(n));
        let op_to = key_to.resolve(self).and_then(|n| self.entry_of(n));
        if let (Some(from), Some(to)) = (op_from, op_to) {
            return Some(self.add_operation_relation(from, to, description, flags));
        }
        let mut message = format!(
            "--------------------------------------------------------------------\n\
             Failed to add relation \"{description}\"\n");
        if op_from.is_none() {
            message.push_str(&format!("Could not find op_from: {}\n",
                                      key_from.identifier()));
        }
        if op_to.is_none() {
            message.push_str(&format!("Could not find op_to: {}\n",
                                      key_to.identifier()));
        }
        if !self.stack_entries.is_empty() {
            message.push_str(&format!("\nTrace:\n\n{}\n",
                                      self.stack_entries.join("\n")));
        }
        self.errors.push(message);
        None
    }

    pub fn add_time_relation<KTo: BuilderKey>(
        &mut self, _key_from: &TimeSourceKey, key_to: &KTo,
        description: &str, flags: u32,
    ) -> Option<usize> {
        let op_to = key_to.resolve(self).and_then(|n| self.entry_of(n));
        match (self.time_source, op_to) {
            (Some(from), Some(to)) => {
                Some(self.add_operation_relation(from, to, description, flags))
            }
            _ => None,
        }
    }

    pub fn add_node_handle_relation<KFrom: BuilderKey>(
        &mut self, key_from: &KFrom, handle: &DepsNodeHandle,
        description: &str, flags: u32,
    ) -> Option<usize> {
        let op_from = key_from.resolve(self).and_then(|n| self.exit_of(n));
        let op_to = self.entry_of(handle.node);
        match (op_from, op_to) {
            (Some(from), Some(to)) => {
                Some(self.add_operation_relation(from, to, description, flags))
            }
            _ => {
                if op_from.is_none() {
                    self.errors.push(format!(
                        "add_node_handle_relation({description}) - Could not \
                         find op_from ({})", key_from.identifier()));
                }
                if op_to.is_none() {
                    self.errors.push(format!(
                        "add_node_handle_relation({description}) - Could not \
                         find op_to ({})", key_from.identifier()));
                }
                None
            }
        }
    }

    /// Transform dependency: rigid bodies whose shape reads evaluated
    /// geometry depend on the transform evaluation operation itself;
    /// everything else on the transform component.
    pub fn add_depends_on_transform_relation<KTo: BuilderKey>(
        &mut self, id: u64, id_code: &str,
        rigidbody_object: Option<&RigidBodyObject>,
        key_to: &KTo, description: &str, flags: u32,
    ) -> Option<usize> {
        if id_code == "OB"
            && rigidbody_object_depends_on_evaluated_geometry(rigidbody_object)
        {
            let transform_key = OperationKey::new(id, NodeType::Transform,
                                                  OperationCode::TransformEval);
            return self.add_relation(&transform_key, key_to, description, flags);
        }
        let transform_key = ComponentKey::new(id, NodeType::Transform);
        self.add_relation(&transform_key, key_to, description, flags)
    }

    pub fn create_node_handle<K: BuilderKey>(&self, key: &K, default_name: &str)
        -> Option<DepsNodeHandle>
    {
        key.resolve(self).map(|node| DepsNodeHandle {
            node, default_name: default_name.to_string(),
        })
    }

    fn resolved_pair<KFrom: BuilderKey, KTo: BuilderKey>(
        &self, key_from: &KFrom, key_to: &KTo,
    ) -> Option<(usize, usize)> {
        let from = key_from.resolve(self).and_then(|n| self.exit_of(n))?;
        let to = key_to.resolve(self).and_then(|n| self.entry_of(n))?;
        Some((from, to))
    }

    /// BONE_DONE -> BONE_LOCAL within the same bone is a false cycle.
    pub fn is_same_bone_dependency<KFrom: BuilderKey, KTo: BuilderKey>(
        &self, key_from: &KFrom, key_to: &KTo,
    ) -> bool {
        let Some((from, to)) = self.resolved_pair(key_from, key_to) else {
            return false;
        };
        let (op_from, op_to) = (&self.nodes[from], &self.nodes[to]);
        if op_from.owner_id_node != op_to.owner_id_node { return false; }
        if !(op_from.operation_code == OperationCode::BoneDone
             && op_to.operation_code == OperationCode::BoneLocal)
        {
            return false;
        }
        op_from.owner_name == op_to.owner_name
    }

    /// PARAMETERS_EVAL -> PARAMETERS_EVAL inside one node tree.
    pub fn is_same_nodetree_node_dependency<KFrom: BuilderKey, KTo: BuilderKey>(
        &self, key_from: &KFrom, key_to: &KTo,
    ) -> bool {
        let Some((from, to)) = self.resolved_pair(key_from, key_to) else {
            return false;
        };
        let (op_from, op_to) = (&self.nodes[from], &self.nodes[to]);
        if op_from.owner_id_code != "NT" { return false; }
        if op_from.owner_id_node != op_to.owner_id_node { return false; }
        op_from.operation_code == OperationCode::ParametersEval
            && op_to.operation_code == OperationCode::ParametersEval
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn info(owner_id_node: usize, owner_name: &str, code: OperationCode,
            self_index: usize) -> NodeInfo {
        NodeInfo { entry_operation: self_index, exit_operation: self_index,
                   owner_component: 0, owner_id_node,
                   owner_name: owner_name.into(), owner_id_code: "OB".into(),
                   operation_code: code }
    }
    #[test]
    fn generic_relation_and_error_report() {
        let mut b = RelationBuilder::default();
        let from = b.add_node(info(1, "", OperationCode::Operation, 0));
        let to = b.add_node(info(1, "", OperationCode::Operation, 1));
        let from_key = ComponentKey::new(10, NodeType::Transform);
        let to_key = ComponentKey::new(11, NodeType::Geometry);
        b.component_nodes.insert(from_key.clone(), from);
        b.component_nodes.insert(to_key.clone(), to);
        assert_eq!(b.add_relation(&from_key, &to_key, "Link", 0), Some(0));
        let missing = ComponentKey::new(99, NodeType::Geometry);
        assert!(b.add_relation(&missing, &to_key, "Link", 0).is_none());
        assert!(b.errors[0].contains("Could not find op_from"));
    }
    #[test]
    fn rigidbody_geometry_rule() {
        assert!(!rigidbody_object_depends_on_evaluated_geometry(None));
        assert!(!rigidbody_object_depends_on_evaluated_geometry(
            Some(&RigidBodyObject { shape: RB_SHAPE_TRIMESH,
                                    mesh_source: RBO_MESH_BASE })));
        assert!(rigidbody_object_depends_on_evaluated_geometry(
            Some(&RigidBodyObject { shape: RB_SHAPE_CONVEXH, mesh_source: 1 })));
    }
    #[test]
    fn same_bone_and_nodetree_checks() {
        let mut b = RelationBuilder::default();
        let done = b.add_node(info(1, "root", OperationCode::BoneDone, 0));
        let local = b.add_node(info(1, "root", OperationCode::BoneLocal, 1));
        let done_key = OperationKey::new(10, NodeType::Bone, OperationCode::BoneDone);
        let local_key = OperationKey::new(10, NodeType::Bone, OperationCode::BoneLocal);
        b.operation_nodes.insert(done_key.clone(), done);
        b.operation_nodes.insert(local_key.clone(), local);
        assert!(b.is_same_bone_dependency(&done_key, &local_key));
        assert!(!b.is_same_bone_dependency(&local_key, &done_key));
        assert!(!b.is_same_nodetree_node_dependency(&done_key, &local_key));
    }
}

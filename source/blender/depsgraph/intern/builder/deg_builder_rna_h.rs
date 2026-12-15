//! RNA node query declarations: map an RNA pointer/property to the
//! depsgraph node responsible for it.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_rna.h";
pub const ORIGINAL_LINES: usize = 104;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Entry = operation feeding the property; Exit = operation where the
/// property is known evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaPointerSource { Entry, Exit }

/// Node/component types (subset with upstream ordering; see deg_node.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NodeType {
    Undefined = 0, Operation, TimeSource, IdRef, Parameters, Animation,
    Transform, Geometry, Sequencer, Compositor, LayerCollections,
    CopyOnEval, ObjectFromLayer, Hierarchy, Audio, Armature,
    GenericDatablock, Scene, Visibility, EvalPose, Bone, ParticleSystem,
    ParticleSettings, Shading, PointCache, ImageAnimation, Cache,
    BatchCache, Instancing, Synchronization, NtreeOutput,
    NtreeGeometryPreprocess,
}

/// Operation codes (subset; upstream order in deg_node_operation.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationCode {
    Operation, IdProperty, ParametersEntry, ParametersEval, ParametersExit,
    Visibility, Driver, AudioVolume, Dimensions, TransformLocal,
    ArmatureEval, BoneLocal, BoneDone, BoneSegments, BoneVisibility,
    CompositorEval, ImageAnimation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaNodeIdentifier {
    pub id: Option<u64>,
    pub node_type: NodeType,
    pub component_name: String,
    pub operation_code: OperationCode,
    pub operation_name: String,
    pub operation_name_tag: i32,
}
impl Default for RnaNodeIdentifier {
    fn default() -> Self {
        Self { id: None, node_type: NodeType::Undefined, component_name: String::new(),
               operation_code: OperationCode::Operation, operation_name: String::new(),
               operation_name_tag: -1 }
    }
}
impl RnaNodeIdentifier {
    pub fn is_valid(&self) -> bool {
        self.id.is_some() && self.node_type != NodeType::Undefined
    }
}

/// Facts about an RNA pointer/property the query needs. Struct identity
/// is by name ("PoseBone", "Object", ...) with an `is_a` ancestor list.
#[derive(Clone, Debug, Default)]
pub struct RnaPointer {
    pub owner_id: Option<u64>,
    pub owner_id_code: String,
    pub struct_name: Option<String>,
    pub ancestors: Vec<String>,
    /// Pose-channel / key-block name when the pointer carries one.
    pub subdata_name: Option<String>,
    /// Object data ID when the owner is an object (armature redirect).
    pub object_data_id: Option<u64>,
    pub constraint_owner_bone: Option<Option<String>>,
    pub has_compositor_effect_ancestor: bool,
}
impl RnaPointer {
    pub fn has_type(&self) -> bool { self.struct_name.is_some() }
    pub fn is_a(&self, name: &str) -> bool {
        self.struct_name.as_deref() == Some(name)
            || self.ancestors.iter().any(|a| a == name)
    }
    pub fn is_exactly(&self, name: &str) -> bool {
        self.struct_name.as_deref() == Some(name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct RnaProperty {
    pub identifier: String,
    pub is_idprop: bool,
    pub force_geometry_eval: bool,
}

/// Custom properties land on the parameters node, except geometry-nodes
/// modifier properties, which affect the modifier/geometry directly.
pub fn rna_prop_affects_parameters_node(ptr: &RnaPointer, prop: Option<&RnaProperty>) -> bool {
    prop.is_some_and(|p| p.is_idprop) && !ptr.is_a("NodesModifier")
}

/// Component-wise containment: "location" is contained in
/// `pose.bone["x"].location[0]` but not in `test_location` or inside a
/// quoted bone name. Only the first substring occurrence is examined,
/// matching upstream.
pub fn rna_path_contains(prop_identifier: &str, component: &str) -> bool {
    let Some(pos) = prop_identifier.find(component) else { return false };
    let start_ok = pos == 0 || prop_identifier.as_bytes()[pos - 1] == b'.';
    if !start_ok { return false; }
    match prop_identifier.as_bytes().get(pos + component.len()) {
        None => true,
        Some(b'.') | Some(b'[') => true,
        _ => false,
    }
}

/// Per-ID cached data: constraint index -> owning pose channel name.
#[derive(Clone, Debug, Default)]
pub struct RnaNodeQueryIdData {
    pub id: u64,
    constraint_to_pchan: Option<HashMap<u64, String>>,
}
impl RnaNodeQueryIdData {
    pub fn new(id: u64) -> Self { Self { id, constraint_to_pchan: None } }
    pub fn ensure_constraint_map(&mut self, pose: &[(String, Vec<u64>)]) {
        if self.constraint_to_pchan.is_some() { return; }
        let mut map = HashMap::new();
        for (pchan, constraints) in pose {
            for constraint in constraints { map.insert(*constraint, pchan.clone()); }
        }
        self.constraint_to_pchan = Some(map);
    }
    pub fn pchan_for_constraint(&self, constraint: u64) -> Option<&str> {
        self.constraint_to_pchan.as_ref()?.get(&constraint).map(String::as_str)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identifier_validity() {
        assert!(!RnaNodeIdentifier::default().is_valid());
        let id = RnaNodeIdentifier { id: Some(1), node_type: NodeType::Bone,
                                     ..Default::default() };
        assert!(id.is_valid());
    }
    #[test]
    fn contains_is_component_wise() {
        assert!(rna_path_contains("location", "location"));
        assert!(rna_path_contains("pose.bone[\"blork\"].location[0]", "location"));
        assert!(!rna_path_contains("test_location", "location"));
        assert!(!rna_path_contains("pose.bone[\"location\"].scale", "location"));
    }
    #[test]
    fn idprop_rule_excludes_nodes_modifier() {
        let prop = RnaProperty { identifier: "[\"x\"]".into(), is_idprop: true,
                                 force_geometry_eval: false };
        let mut ptr = RnaPointer::default();
        assert!(rna_prop_affects_parameters_node(&ptr, Some(&prop)));
        ptr.ancestors.push("NodesModifier".into());
        assert!(!rna_prop_affects_parameters_node(&ptr, Some(&prop)));
    }
}

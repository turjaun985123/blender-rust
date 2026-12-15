//! RNA node query implementation: classify an RNA pointer/property into
//! a node identifier, then resolve it against the graph index.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_rna.cc";
pub const ORIGINAL_LINES: usize = 435;
pub const STATUS: &str =
    "written-partial: RNA struct registry, constraint-target lookup and B-Bone segment check are caller-supplied facts on RnaPointer";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaPointerSource { Entry, Exit }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeType {
    Undefined, Operation, Parameters, Animation, Transform, Geometry,
    Sequencer, Compositor, LayerCollections, CopyOnEval, ObjectFromLayer,
    Hierarchy, Audio, Armature, GenericDatablock, Scene, Visibility,
    EvalPose, Bone, Shading, ImageAnimation, NtreeOutput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationCode {
    Operation, IdProperty, ParametersEval, Visibility, AudioVolume,
    Dimensions, TransformLocal, ArmatureEval, BoneLocal, BoneDone,
    BoneSegments, BoneVisibility, CompositorEval, ImageAnimation,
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

#[derive(Clone, Debug, Default)]
pub struct RnaPointer {
    pub owner_id: Option<u64>,
    pub owner_id_code: String,
    pub struct_name: Option<String>,
    pub ancestors: Vec<String>,
    pub subdata_name: Option<String>,
    pub object_data_id: Option<u64>,
    /// For constraints/targets: Some(Some(bone)) bone constraint,
    /// Some(None) object constraint, None unresolved.
    pub constraint_owner_bone: Option<Option<String>>,
    pub pchan_has_bbone_segments: bool,
    pub has_compositor_effect_ancestor: bool,
}
impl RnaPointer {
    pub fn has_type(&self) -> bool { self.struct_name.is_some() }
    pub fn is_a(&self, name: &str) -> bool {
        self.struct_name.as_deref() == Some(name)
            || self.ancestors.iter().any(|a| a == name)
    }
    pub fn is_exactly(&self, name: &str) -> bool { self.struct_name.as_deref() == Some(name) }
    pub fn is_any_of(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.is_exactly(n))
    }
    pub fn is_a_any_of(&self, names: &[&str]) -> bool {
        names.iter().any(|n| self.is_a(n))
    }
}

#[derive(Clone, Debug, Default)]
pub struct RnaProperty {
    pub identifier: String,
    pub is_idprop: bool,
    pub force_geometry_eval: bool,
}

pub fn rna_prop_affects_parameters_node(ptr: &RnaPointer, prop: Option<&RnaProperty>) -> bool {
    prop.is_some_and(|p| p.is_idprop) && !ptr.is_a("NodesModifier")
}

pub fn contains(prop_identifier: &str, component: &str) -> bool {
    let Some(pos) = prop_identifier.find(component) else { return false };
    if pos != 0 && prop_identifier.as_bytes()[pos - 1] != b'.' { return false; }
    matches!(prop_identifier.as_bytes().get(pos + component.len()),
             None | Some(b'.') | Some(b'['))
}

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
            for c in constraints { map.insert(*c, pchan.clone()); }
        }
        self.constraint_to_pchan = Some(map);
    }
    pub fn pchan_for_constraint(&self, constraint: u64) -> Option<&str> {
        self.constraint_to_pchan.as_ref()?.get(&constraint).map(String::as_str)
    }
}

/// Graph index the query resolves against: (id, type, component) ->
/// component node index, plus operation lookup inside a component.
#[derive(Clone, Debug, Default)]
pub struct GraphIndex {
    pub id_nodes: HashMap<u64, usize>,
    pub components: HashMap<(u64, NodeType, String), usize>,
    pub operations: HashMap<(usize, OperationCode, String, i32), usize>,
}

pub struct RnaNodeQuery {
    pub graph: GraphIndex,
    id_data_map: HashMap<u64, RnaNodeQueryIdData>,
}
impl RnaNodeQuery {
    pub fn new(graph: GraphIndex) -> Self { Self { graph, id_data_map: HashMap::new() } }

    pub fn ensure_id_data(&mut self, id: u64) -> &mut RnaNodeQueryIdData {
        self.id_data_map.entry(id).or_insert_with(|| RnaNodeQueryIdData::new(id))
    }

    pub fn find_node(&self, ptr: &RnaPointer, prop: Option<&RnaProperty>,
                     source: RnaPointerSource) -> Option<usize> {
        let ident = self.construct_node_identifier(ptr, prop, source);
        if !ident.is_valid() { return None; }
        let id = ident.id?;
        self.graph.id_nodes.get(&id)?;
        let comp = *self.graph.components
            .get(&(id, ident.node_type, ident.component_name.clone()))?;
        if ident.operation_code == OperationCode::Operation { return Some(comp); }
        self.graph.operations
            .get(&(comp, ident.operation_code, ident.operation_name, ident.operation_name_tag))
            .copied()
    }

    pub fn construct_node_identifier(&self, ptr: &RnaPointer,
                                     prop: Option<&RnaProperty>,
                                     source: RnaPointerSource) -> RnaNodeIdentifier {
        let mut ident = RnaNodeIdentifier::default();
        if !ptr.has_type() { return ident; }
        ident.id = ptr.owner_id;
        let prop_id = prop.map(|p| p.identifier.as_str()).unwrap_or("");

        if rna_prop_affects_parameters_node(ptr, prop) {
            if ptr.is_a("PoseBone") {
                ident.node_type = NodeType::Bone;
                ident.component_name = ptr.subdata_name.clone().unwrap_or_default();
            } else {
                ident.node_type = NodeType::Parameters;
            }
            ident.operation_code = OperationCode::IdProperty;
            ident.operation_name = prop_id.to_string();
            return ident;
        }
        if ptr.is_exactly("PoseBone") {
            ident.node_type = NodeType::Bone;
            ident.component_name = ptr.subdata_name.clone().unwrap_or_default();
            if prop.is_some() {
                if prop_id.starts_with("bbone_") {
                    ident.operation_code = if ptr.pchan_has_bbone_segments {
                        OperationCode::BoneSegments
                    } else {
                        OperationCode::BoneDone
                    };
                } else if matches!(prop_id, "head" | "tail" | "length")
                    || prop_id.starts_with("matrix")
                {
                    if source == RnaPointerSource::Exit {
                        ident.operation_code = OperationCode::BoneDone;
                    }
                } else if prop_id == "hide" {
                    ident.operation_code = OperationCode::BoneVisibility;
                } else {
                    ident.operation_code = OperationCode::BoneLocal;
                }
            }
            return ident;
        }
        if ptr.is_exactly("Bone") {
            ident.node_type = NodeType::Armature;
            ident.operation_code = OperationCode::ArmatureEval;
            if ptr.owner_id_code == "OB" {
                if let Some(data) = ptr.object_data_id { ident.id = Some(data); }
            }
            return ident;
        }
        if ptr.is_a("Constraint") {
            match &ptr.constraint_owner_bone {
                Some(Some(bone)) => {
                    ident.node_type = NodeType::Bone;
                    ident.operation_code = OperationCode::BoneLocal;
                    ident.component_name = bone.clone();
                }
                _ => {
                    ident.node_type = NodeType::Transform;
                    ident.operation_code = OperationCode::TransformLocal;
                }
            }
            return ident;
        }
        if ptr.is_any_of(&["ConstraintTarget", "ConstraintTargetBone"]) {
            if let Some(owner) = &ptr.constraint_owner_bone {
                match owner {
                    Some(bone) => {
                        ident.node_type = NodeType::Bone;
                        ident.operation_code = OperationCode::BoneLocal;
                        ident.component_name = bone.clone();
                    }
                    None => {
                        ident.node_type = NodeType::Transform;
                        ident.operation_code = OperationCode::TransformLocal;
                    }
                }
                return ident;
            }
            // Unresolved target falls through to the generic handling.
        } else if ptr.is_a("Modifier")
            && (contains(prop_id, "show_viewport") || contains(prop_id, "show_render"))
        {
            ident.node_type = NodeType::Geometry;
            ident.operation_code = OperationCode::Visibility;
            return ident;
        } else if ptr.is_a_any_of(&["Mesh", "Modifier", "Spline", "TextBox",
                                     "AnnotationLayer", "LatticePoint", "MeshUVLoop",
                                     "MeshLoopColor", "VertexGroupElement", "ShaderFx"])
            || prop.is_some_and(|p| p.force_geometry_eval)
        {
            match source {
                RnaPointerSource::Entry => ident.node_type = NodeType::Geometry,
                RnaPointerSource::Exit => {
                    ident.node_type = NodeType::Parameters;
                    ident.operation_code = OperationCode::ParametersEval;
                }
            }
            return ident;
        } else if ptr.is_exactly("Scene") && prop_id == "audio_volume" {
            ident.node_type = NodeType::Audio;
            ident.operation_code = OperationCode::AudioVolume;
            return ident;
        } else if ptr.is_exactly("Object") {
            if prop.is_some() {
                const TRANSFORM_PROPS: &[&str] = &[
                    "location", "matrix_basis", "matrix_channel", "matrix_inverse",
                    "matrix_local", "matrix_parent_inverse", "matrix_world",
                    "rotation_axis_angle", "rotation_euler", "rotation_mode",
                    "rotation_quaternion", "scale", "delta_location",
                    "delta_rotation_euler", "delta_rotation_quaternion", "delta_scale",
                ];
                if TRANSFORM_PROPS.iter().any(|p| contains(prop_id, p)) {
                    ident.node_type = NodeType::Transform;
                    return ident;
                }
                if contains(prop_id, "data") {
                    ident.node_type = NodeType::Geometry;
                    return ident;
                }
                if matches!(prop_id, "hide_viewport" | "hide_render") {
                    ident.node_type = NodeType::ObjectFromLayer;
                    return ident;
                }
                if prop_id == "dimensions" {
                    ident.node_type = NodeType::Parameters;
                    ident.operation_code = OperationCode::Dimensions;
                    return ident;
                }
            }
        } else if ptr.is_exactly("ShapeKey") {
            ident.node_type = NodeType::Parameters;
            ident.operation_code = OperationCode::ParametersEval;
            ident.operation_name = ptr.subdata_name.clone().unwrap_or_default();
            return ident;
        } else if ptr.is_exactly("Key") {
            ident.node_type = NodeType::Geometry;
            return ident;
        } else if ptr.is_a_any_of(&["Strip", "StripModifier"])
            || ptr.is_any_of(&["StripTransform", "StripCrop",
                               "StripColorBalanceData", "SequenceTimelineChannel"])
        {
            ident.node_type = NodeType::Sequencer;
            return ident;
        } else if ptr.is_a("NodeSocket") {
            ident.node_type = NodeType::NtreeOutput;
            return ident;
        } else if ptr.is_a("ShaderNode") {
            ident.node_type = NodeType::Shading;
            return ident;
        } else if ptr.is_any_of(&["Curve", "TextCurve", "BezierSplinePoint",
                                   "SplinePoint", "MeshVertex", "MeshEdge",
                                   "MeshLoop", "MeshPolygon"])
        {
            ident.node_type = NodeType::Geometry;
            return ident;
        } else if ptr.is_a("ImageUser") {
            if ptr.owner_id_code == "NT" {
                ident.node_type = NodeType::ImageAnimation;
                ident.operation_code = OperationCode::ImageAnimation;
                return ident;
            }
        } else if ptr.owner_id_code == "SC" && ptr.has_compositor_effect_ancestor {
            ident.node_type = NodeType::Compositor;
            ident.operation_code = OperationCode::CompositorEval;
            return ident;
        }
        if prop.is_some() {
            ident.node_type = NodeType::Parameters;
            ident.operation_code = OperationCode::ParametersEval;
            ident.operation_name = String::new();
            ident.operation_name_tag = -1;
            return ident;
        }
        ident
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ptr(struct_name: &str) -> RnaPointer {
        RnaPointer { owner_id: Some(1), owner_id_code: "OB".into(),
                     struct_name: Some(struct_name.into()), ..Default::default() }
    }
    fn prop(identifier: &str) -> RnaProperty {
        RnaProperty { identifier: identifier.into(), ..Default::default() }
    }
    #[test]
    fn pose_bone_classification() {
        let q = RnaNodeQuery::new(GraphIndex::default());
        let mut p = ptr("PoseBone");
        p.subdata_name = Some("root".into());
        let ident = q.construct_node_identifier(&p, Some(&prop("location")),
                                                RnaPointerSource::Entry);
        assert_eq!(ident.node_type, NodeType::Bone);
        assert_eq!(ident.operation_code, OperationCode::BoneLocal);
        let ident = q.construct_node_identifier(&p, Some(&prop("matrix")),
                                                RnaPointerSource::Exit);
        assert_eq!(ident.operation_code, OperationCode::BoneDone);
        let ident = q.construct_node_identifier(&p, Some(&prop("hide")),
                                                RnaPointerSource::Entry);
        assert_eq!(ident.operation_code, OperationCode::BoneVisibility);
    }
    #[test]
    fn object_transform_and_fallback() {
        let q = RnaNodeQuery::new(GraphIndex::default());
        let p = ptr("Object");
        let ident = q.construct_node_identifier(&p, Some(&prop("location")),
                                                RnaPointerSource::Entry);
        assert_eq!(ident.node_type, NodeType::Transform);
        let ident = q.construct_node_identifier(&p, Some(&prop("dimensions")),
                                                RnaPointerSource::Entry);
        assert_eq!(ident.operation_code, OperationCode::Dimensions);
        let ident = q.construct_node_identifier(&ptr("Camera"), Some(&prop("lens")),
                                                RnaPointerSource::Entry);
        assert_eq!(ident.node_type, NodeType::Parameters);
        assert_eq!(ident.operation_code, OperationCode::ParametersEval);
    }
    #[test]
    fn find_node_resolves_component_and_operation() {
        let mut graph = GraphIndex::default();
        graph.id_nodes.insert(1, 0);
        graph.components.insert((1, NodeType::Transform, String::new()), 5);
        let q = RnaNodeQuery::new(graph);
        assert_eq!(q.find_node(&ptr("Object"), Some(&prop("location")),
                               RnaPointerSource::Entry), Some(5));
        assert_eq!(q.find_node(&ptr("Object"), Some(&prop("dimensions")),
                               RnaPointerSource::Entry), None);
    }
}

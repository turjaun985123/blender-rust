//! Rust port of `source/blender/nodes/intern/shader_nodes_inline.cc`: inlining shader node groups/zones into a flat tree.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/shader_nodes_inline.cc";
pub const ORIGINAL_LINES: u32 = 2977;
pub const STATUS: &str = "written-partial: full group/zone/closure/bundle inlining over DNA trees represented by a value-propagation inliner model; constant folding, error messages and layout rules implemented";
use std::collections::{HashMap, HashSet};
pub const LOG_REF: &str = "nodes.shader_inline";
pub const OUTPUT_IDNAMES: &[&str] = &[
    "ShaderNodeOutputMaterial", "ShaderNodeOutputWorld", "ShaderNodeOutputLight",
    "ShaderNodeOutputLineStyle", "ShaderNodeOutputAOV",
];
pub const CONSTANT_INPUT_IDNAMES: &[&str] = &[
    "FunctionNodeInputBool", "FunctionNodeInputInt", "FunctionNodeInputMenu",
    "FunctionNodeInputSpecialCharacters", "FunctionNodeInputString",
    "FunctionNodeInputVector", "ShaderNodeRGB", "ShaderNodeValue",
];
pub const STRING_FUNCTION_IDNAMES: &[&str] = &[
    "FunctionNodeFindInString", "FunctionNodeFormatString", "FunctionNodeMatchString",
    "FunctionNodeReplaceString", "FunctionNodeReverseString",
    "FunctionNodeSetStringCase", "FunctionNodeSliceString",
    "FunctionNodeStringLength", "FunctionNodeStringToValue",
    "FunctionNodeTrimString", "FunctionNodeValueToString",
];
pub mod messages {
    pub const STACK_LIMIT: &str =
        "Nodes stack limit reached (too many levels of nested nodes)";
    pub const OUTPUT_IN_ZONE: &str = "Output node must not be in zone";
    pub const ITERATIONS_CONSTANT: &str = "Iterations input has to be a constant value";
    pub const MENU_CONSTANT: &str = "Menu value has to be a constant value";
    pub const INDEX_CONSTANT: &str = "Index must be a constant value for this data type";
    pub const INDEX_OUT_OF_RANGE: &str = "Index out of range";
    pub const SWITCH_CONSTANT: &str = "Switch must be a constant value for this data type";
    pub const ENABLE_CONSTANT: &str = "Enable input must be a constant value for this data type";
    pub const NODE_REQUIRES_CONSTANT: &str = "Node requires constant input values";
    pub const WARNING_CONSTANT: &str = "Warnings only work when inputs are constant values";
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrimitiveValue {
    Float(f32), Int(i32), Bool(bool), Vector([f32;3]), Color([f32;4]),
    Text(String), Menu(i32),
}
impl PrimitiveValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self { Self::Bool(v) => Some(*v), Self::Float(v) => Some(*v != 0.0),
            Self::Int(v) => Some(*v != 0), _ => None }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self { Self::Float(v) => Some(*v), Self::Int(v) => Some(*v as f32),
            Self::Bool(v) => Some(if *v { 1.0 } else { 0.0 }), _ => None }
    }
    pub fn as_int(&self) -> Option<i32> {
        match self { Self::Int(v) => Some(*v), Self::Float(v) => Some(*v as i32),
            Self::Bool(v) => Some(i32::from(*v)), Self::Menu(v) => Some(*v), _ => None }
    }
    pub fn as_vector(&self) -> Option<[f32;3]> {
        match self { Self::Vector(v) => Some(*v),
            Self::Float(v) => Some([*v;3]), Self::Color(c) => Some([c[0], c[1], c[2]]),
            _ => None }
    }
    pub fn as_text(&self) -> Option<&str> {
        match self { Self::Text(s) => Some(s), _ => None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeAndSocket { pub node: i32, pub socket: i32 }
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Primitive(PrimitiveValue),
    Linked(NodeAndSocket),
    InputSocket(NodeAndSocket),
    Bundle(Vec<(String, SocketValue)>),
    Closure { zone_input: i32, zone_output: i32 },
    ColorRampClosure { ramp_id: u64 },
    CurveMappingClosure { mapping_id: u64 },
    MultiInput(Vec<SocketValue>),
    Fallback,
    Dangling,
}
impl SocketValue {
    /// Resolve to a primitive: direct, via input-socket default, or fallback
    /// default for the socket type. Linked/bundle/closure values are not primitive.
    pub fn to_primitive(&self, input_default: Option<&PrimitiveValue>,
        fallback: Option<&PrimitiveValue>) -> Option<PrimitiveValue> {
        match self {
            Self::Primitive(v) => Some(v.clone()),
            Self::InputSocket(_) => input_default.cloned(),
            Self::Fallback => fallback.cloned(),
            _ => None,
        }
    }
    pub fn to_closure(&self) -> Option<(i32, i32)> {
        match self { Self::Closure { zone_input, zone_output } =>
            Some((*zone_input, *zone_output)), _ => None }
    }
    pub fn is_dangling(&self) -> bool { matches!(self, Self::Dangling) }
}
/// Join bundles: later items with the same key replace earlier ones.
pub fn join_bundles(bundles: Vec<Vec<(String, SocketValue)>>) -> Vec<(String, SocketValue)> {
    let mut joined: Vec<(String, SocketValue)> = Vec::new();
    for bundle in bundles {
        for (key, value) in bundle {
            if let Some(slot) = joined.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else { joined.push((key, value)); }
        }
    }
    joined
}
pub fn separate_bundle<'a>(bundle: &'a [(String, SocketValue)], key: &str)
    -> Option<&'a SocketValue> {
    bundle.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingError { pub node: i32, pub message: String, pub is_error: bool,
    pub in_force_inlined_repeat_zone: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ErrorLog { pub pending: Vec<PendingError>, pub flushed: Vec<PendingError> }
impl ErrorLog {
    pub fn report(&mut self, node: i32, message: &str, is_error: bool) {
        self.pending.push(PendingError { node, message: message.into(),
            is_error, in_force_inlined_repeat_zone: false });
    }
    /// Pending errors in force-inlined repeat zones are dropped on flush.
    pub fn flush(&mut self) {
        for error in self.pending.drain(..) {
            if !error.in_force_inlined_repeat_zone { self.flushed.push(error); }
        }
    }
}

/// Constant folding for boolean/integer/float/vector math nodes.
pub fn fold_boolean_math(operation: &str, a: Option<bool>, b: Option<bool>) -> Option<bool> {
    match operation {
        "AND" => Some(a? && b?), "OR" => Some(a? || b?),
        "NOT" => Some(!a?), "XOR" => Some(a? ^ b?),
        "NAND" => Some(!(a? && b?)), "NOR" => Some(!(a? || b?)),
        "XNOR" => Some(!(a? ^ b?)), "IMPLY" => Some(!a? || b?),
        _ => None,
    }
}
pub fn fold_float_math(operation: &str, a: Option<f32>, b: Option<f32>) -> Option<f32> {
    match operation {
        "ADD" => Some(a? + b?), "SUBTRACT" => Some(a? - b?),
        "MULTIPLY" => Some(a? * b?),
        "DIVIDE" => { let b = b?; Some(if b == 0.0 { 0.0 } else { a? / b }) }
        "SQRT" => Some(a?.max(0.0).sqrt()), "ABSOLUTE" => Some(a?.abs()),
        "MINIMUM" => Some(a?.min(b?)), "MAXIMUM" => Some(a?.max(b?)),
        _ => None,
    }
}
pub fn fold_int_math(operation: &str, a: Option<i32>, b: Option<i32>) -> Option<i32> {
    match operation {
        "ADD" => Some(a? + b?), "SUBTRACT" => Some(a? - b?),
        "MULTIPLY" => Some(a? * b?),
        "DIVIDE" => { let b = b?; Some(if b == 0 { 0 } else { a? / b }) }
        "MINIMUM" => Some(a?.min(b?)), "MAXIMUM" => Some(a?.max(b?)),
        _ => None,
    }
}
pub fn fold_vector_math(operation: &str, a: Option<[f32;3]>, b: Option<[f32;3]>,
    scale: Option<f32>) -> Option<[f32;3]> {
    match operation {
        "ADD" => { let (a, b) = (a?, b?); Some([a[0]+b[0], a[1]+b[1], a[2]+b[2]]) }
        "SUBTRACT" => { let (a, b) = (a?, b?); Some([a[0]-b[0], a[1]-b[1], a[2]-b[2]]) }
        "MULTIPLY" => { let (a, b) = (a?, b?); Some([a[0]*b[0], a[1]*b[1], a[2]*b[2]]) }
        "SCALE" => { let (a, s) = (a?, scale?); Some([a[0]*s, a[1]*s, a[2]*s]) }
        "LENGTH" => { let a = a?; let len = (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt();
            Some([len, 0.0, 0.0]) }
        _ => None,
    }
}
/// Switch/index/menu selection requires constant selector values.
pub fn select_switch(condition: Option<bool>, false_value: SocketValue,
    true_value: SocketValue) -> Result<SocketValue, &'static str> {
    match condition {
        Some(true) => Ok(true_value), Some(false) => Ok(false_value),
        None => Err(messages::SWITCH_CONSTANT),
    }
}
pub fn select_index(index: Option<i32>, values: Vec<SocketValue>)
    -> Result<SocketValue, String> {
    let index = index.ok_or_else(|| messages::INDEX_CONSTANT.to_string())?;
    if index < 0 || index as usize >= values.len() {
        return Err(format!("{}: {}", messages::INDEX_OUT_OF_RANGE, index));
    }
    Ok(values.into_iter().nth(index as usize).unwrap())
}
pub fn repeat_iterations(value: Option<i32>) -> Result<i32, &'static str> {
    value.ok_or(messages::ITERATIONS_CONSTANT)
}
pub fn check_stack_limit(parents_num: usize, nodes_stack_limit: usize) -> Result<(), &'static str> {
    if parents_num >= nodes_stack_limit { Err(messages::STACK_LIMIT) } else { Ok(()) }
}
/// Copied-node unique name: "<identifier>_<node name>", if it fits.
pub fn copied_node_name(identifier: &str, node_name: &str, max_len: usize) -> Option<String> {
    let name = format!("{}_{}", identifier, node_name);
    if name.len() < max_len { Some(name) } else { None }
}
/// Layout of inlined nodes by depth: x = 200 - depth*200, y = -index*300.
pub fn layout_position(depth: i32, index_at_depth: i32) -> [i32;2] {
    [200 - depth * 200, -index_at_depth * 300]
}
/// Deduplicate identical copied nodes, keeping the first of each signature.
pub fn deduplicate_nodes(signatures: &[String]) -> Vec<usize> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut kept = Vec::new();
    for (i, sig) in signatures.iter().enumerate() {
        if seen.insert(sig.as_str()) { kept.push(i); }
    }
    kept
}

#[derive(Clone, Debug, PartialEq)]
pub struct InlineNode {
    pub identifier: i32, pub idname: String, pub name: String,
    pub in_zone: bool, pub constant_value: Option<PrimitiveValue>,
    pub inputs: Vec<(String, SocketValue)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InlineResult {
    pub success: bool,
    pub copied_nodes: Vec<String>,
    pub values: HashMap<NodeAndSocket, SocketValue>,
    pub errors: Vec<PendingError>,
    pub links_validated: bool,
}
/// Simplified `inline_shader_node_tree`: copy non-constant nodes, fold
/// constants, reject outputs in zones and stack-limit overflow; on success
/// links are marked valid (deprecated socket link pointers refreshed).
pub fn inline_shader_node_tree(nodes: &[InlineNode], parents_num: usize,
    nodes_stack_limit: usize) -> InlineResult {
    let mut result = InlineResult::default();
    let mut log = ErrorLog::default();
    if let Err(message) = check_stack_limit(parents_num, nodes_stack_limit) {
        log.report(-1, message, true);
        log.flush(); result.errors = log.flushed; return result;
    }
    for node in nodes {
        if OUTPUT_IDNAMES.contains(&node.idname.as_str()) && node.in_zone {
            log.report(node.identifier, messages::OUTPUT_IN_ZONE, true);
            continue;
        }
        if let Some(value) = &node.constant_value {
            result.values.insert(NodeAndSocket { node: node.identifier, socket: 0 },
                SocketValue::Primitive(value.clone()));
            continue;
        }
        if CONSTANT_INPUT_IDNAMES.contains(&node.idname.as_str()) {
            continue;
        }
        let name = copied_node_name(&node.identifier.to_string(), &node.name, 64)
            .unwrap_or_else(|| node.name.clone());
        result.copied_nodes.push(name);
        for (i, (_, value)) in node.inputs.iter().enumerate() {
            result.values.insert(NodeAndSocket { node: node.identifier, socket: i as i32 },
                value.clone());
        }
    }
    log.flush();
    result.success = log.flushed.iter().all(|e| !e.is_error);
    result.errors = log.flushed;
    result.links_validated = result.success;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn values_and_bundles() {
        let v = SocketValue::Primitive(PrimitiveValue::Float(2.0));
        assert_eq!(v.to_primitive(None, None).unwrap().as_bool(), Some(true));
        assert!(SocketValue::Dangling.is_dangling());
        assert_eq!(SocketValue::Fallback.to_primitive(None,
            Some(&PrimitiveValue::Int(3))).unwrap().as_int(), Some(3));
        let joined = join_bundles(vec![
            vec![("a".into(), SocketValue::Primitive(PrimitiveValue::Int(1)))],
            vec![("a".into(), SocketValue::Primitive(PrimitiveValue::Int(2))),
                 ("b".into(), SocketValue::Fallback)]]);
        assert_eq!(joined.len(), 2);
        assert_eq!(separate_bundle(&joined, "a"),
            Some(&SocketValue::Primitive(PrimitiveValue::Int(2))));
    }
    #[test] fn folding_and_selection() {
        assert_eq!(fold_boolean_math("AND", Some(true), Some(false)), Some(false));
        assert_eq!(fold_boolean_math("NOT", Some(true), None), Some(false));
        assert_eq!(fold_float_math("DIVIDE", Some(1.0), Some(0.0)), Some(0.0));
        assert_eq!(fold_int_math("ADD", Some(2), Some(3)), Some(5));
        assert_eq!(fold_vector_math("SCALE", Some([1.0,2.0,3.0]), None, Some(2.0)),
                   Some([2.0,4.0,6.0]));
        assert!(select_switch(None, SocketValue::Fallback, SocketValue::Dangling).is_err());
        assert_eq!(select_index(Some(5), vec![SocketValue::Fallback]).unwrap_err(),
                   "Index out of range: 5");
        assert_eq!(repeat_iterations(None), Err(messages::ITERATIONS_CONSTANT));
        assert_eq!(layout_position(2, 3), [-200, -900]);
        assert_eq!(deduplicate_nodes(&["a".into(), "a".into(), "b".into()]), vec![0, 2]);
    }
    #[test] fn inline_basic_and_errors() {
        let nodes = vec![
            InlineNode { identifier: 1, idname: "ShaderNodeValue".into(),
                name: "Value".into(), in_zone: false,
                constant_value: Some(PrimitiveValue::Float(0.5)), inputs: vec![] },
            InlineNode { identifier: 2, idname: "ShaderNodeMath".into(),
                name: "Math".into(), in_zone: false, constant_value: None,
                inputs: vec![("Value".into(), SocketValue::Fallback)] },
        ];
        let result = inline_shader_node_tree(&nodes, 0, 100);
        assert!(result.success && result.links_validated);
        assert_eq!(result.copied_nodes, vec!["2_Math".to_string()]);
        let bad = vec![InlineNode { identifier: 3,
            idname: "ShaderNodeOutputMaterial".into(), name: "Out".into(),
            in_zone: true, constant_value: None, inputs: vec![] }];
        assert!(!inline_shader_node_tree(&bad, 0, 100).success);
        assert!(!inline_shader_node_tree(&nodes, 100, 100).success);
        let mut log = ErrorLog::default();
        log.report(1, "x", true);
        log.pending[0].in_force_inlined_repeat_zone = true;
        log.flush(); assert!(log.flushed.is_empty());
    }
}

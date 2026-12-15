// Rust port of `source/blender/nodes/intern/inverse_eval.cc` (upstream 7d892b4e).
// Inverse evaluation: propagate editable-element masks and new socket values
// upstream to editable targets (input sockets, value nodes, modifier inputs),
// then write them back through RNA paths with soft-range clamping.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/inverse_eval.cc";
pub const ORIGINAL_LINES: u32 = 816;
pub const STATUS: &str =
    "written-partial: real RNA/depsgraph/autokeyframe and partial-eval graph traversal omitted (stand-in models)";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType {
    Float,
    Int,
    Bool,
    Vector,
    Rotation,
    Matrix,
    Color,
    String,
    Geometry,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vector([f32; 3]),
    Rotation([f32; 4]), // quaternion w,x,y,z
    Matrix([f32; 16]),
    Color([f32; 4]),
    Str(String),
}

impl SocketValue {
    pub fn socket_type(&self) -> SocketType {
        match self {
            SocketValue::Float(_) => SocketType::Float,
            SocketValue::Int(_) => SocketType::Int,
            SocketValue::Bool(_) => SocketType::Bool,
            SocketValue::Vector(_) => SocketType::Vector,
            SocketValue::Rotation(_) => SocketType::Rotation,
            SocketValue::Matrix(_) => SocketType::Matrix,
            SocketValue::Color(_) => SocketType::Color,
            SocketValue::Str(_) => SocketType::String,
        }
    }
    pub fn as_float(&self) -> f32 {
        match self {
            SocketValue::Float(v) => *v,
            SocketValue::Int(v) => *v as f32,
            SocketValue::Bool(v) => if *v { 1.0 } else { 0.0 },
            SocketValue::Vector(v) => v[0],
            SocketValue::Color(v) => v[0],
            _ => 0.0,
        }
    }
}

/// Implicit conversions between base socket types (subset that matters here).
pub fn is_convertible(from: SocketType, to: SocketType) -> bool {
    if from == to {
        return true;
    }
    matches!(
        (from, to),
        (SocketType::Float, SocketType::Int)
            | (SocketType::Float, SocketType::Bool)
            | (SocketType::Float, SocketType::Vector)
            | (SocketType::Float, SocketType::Color)
            | (SocketType::Int, SocketType::Float)
            | (SocketType::Int, SocketType::Bool)
            | (SocketType::Int, SocketType::Vector)
            | (SocketType::Bool, SocketType::Float)
            | (SocketType::Bool, SocketType::Int)
            | (SocketType::Vector, SocketType::Float)
            | (SocketType::Vector, SocketType::Color)
            | (SocketType::Color, SocketType::Float)
            | (SocketType::Color, SocketType::Vector)
            | (SocketType::Rotation, SocketType::Matrix)
            | (SocketType::Vector, SocketType::Rotation)
    )
}

pub fn convert_value(value: &SocketValue, to: SocketType) -> Option<SocketValue> {
    if value.socket_type() == to {
        return Some(value.clone());
    }
    if !is_convertible(value.socket_type(), to) {
        return None;
    }
    let f = value.as_float();
    Some(match to {
        SocketType::Float => SocketValue::Float(f),
        SocketType::Int => SocketValue::Int(f as i32),
        SocketType::Bool => SocketValue::Bool(f != 0.0),
        SocketType::Vector => match value {
            SocketValue::Vector(v) => SocketValue::Vector(*v),
            SocketValue::Color(c) => SocketValue::Vector([c[0], c[1], c[2]]),
            _ => SocketValue::Vector([f, f, f]),
        },
        SocketType::Color => match value {
            SocketValue::Vector(v) => SocketValue::Color([v[0], v[1], v[2], 1.0]),
            _ => SocketValue::Color([f, f, f, 1.0]),
        },
        SocketType::Rotation => SocketValue::Rotation([1.0, 0.0, 0.0, 0.0]),
        SocketType::Matrix => {
            let mut m = [0.0; 16];
            m[0] = 1.0;
            m[5] = 1.0;
            m[10] = 1.0;
            m[15] = 1.0;
            SocketValue::Matrix(m)
        }
        _ => return None,
    })
}

/// `convert_single_socket_value`: same type passes through; missing base type
/// or non-convertible pair yields None.
pub fn convert_single_socket_value(
    old_type: SocketType,
    new_type: SocketType,
    old_value: &SocketValue,
    old_has_base_type: bool,
    new_has_base_type: bool,
) -> Option<SocketValue> {
    if old_type == new_type {
        return Some(old_value.clone());
    }
    if !old_has_base_type || !new_has_base_type {
        return None;
    }
    // Upstream: `old_value.get_if(*old_cpp_type)` — a value whose variant
    // does not match the old socket type yields nullopt, even if that
    // variant would itself be convertible to the new type (e.g. a Float
    // value claimed to come from a Geometry socket).
    if old_value.socket_type() != old_type {
        return None;
    }
    convert_value(old_value, new_type)
}

/// Editable-element mask (which components of a value may be edited).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElemMask {
    pub components: [bool; 4],
}

impl ElemMask {
    pub fn all() -> Self {
        Self { components: [true; 4] }
    }
    pub fn is_empty(&self) -> bool {
        !self.components.iter().any(|c| *c)
    }
    pub fn merge(&mut self, other: ElemMask) {
        for i in 0..4 {
            self.components[i] |= other.components[i];
        }
    }
    pub fn intersect(&mut self, other: ElemMask) {
        for i in 0..4 {
            self.components[i] &= other.components[i];
        }
    }
}

pub fn elem_for_socket_type(ty: SocketType) -> Option<ElemMask> {
    match ty {
        SocketType::Float | SocketType::Int | SocketType::Bool => {
            Some(ElemMask { components: [true, false, false, false] })
        }
        SocketType::Vector | SocketType::Rotation | SocketType::Color => Some(ElemMask::all()),
        SocketType::Matrix => Some(ElemMask::all()),
        _ => None,
    }
}

/// Socket identity in a compute context: (context hash, node, socket index).
pub type SocketInContext = (u64, String, usize);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocalInverseEvalTargets {
    pub input_sockets: Vec<(String, usize, ElemMask)>,
    pub value_nodes: Vec<(String, ElemMask)>,
    pub group_inputs: Vec<(usize, ElemMask)>,
}

/// Collect local targets from an upstream elem map: only top-level (context 0)
/// non-empty elems count; group inputs merge elems across group-input nodes.
pub fn collect_local_targets(
    elem_by_socket: &HashMap<SocketInContext, ElemMask>,
    upstream_sockets: &[SocketInContext],
    upstream_value_nodes: &[(u64, String)],
    group_input_types: &[SocketType],
    group_input_node_names: &[String],
) -> LocalInverseEvalTargets {
    let mut targets = LocalInverseEvalTargets::default();
    for (ctx, node, index) in upstream_sockets {
        if *ctx != 0 {
            continue;
        }
        if let Some(elem) = elem_by_socket.get(&(*ctx, node.clone(), *index)) {
            if !elem.is_empty() {
                targets.input_sockets.push((node.clone(), *index, *elem));
            }
        }
    }
    for (ctx, node) in upstream_value_nodes {
        if *ctx != 0 {
            continue;
        }
        if let Some(elem) = elem_by_socket.get(&(*ctx, node.clone(), 0)) {
            if !elem.is_empty() {
                targets.value_nodes.push((node.clone(), *elem));
            }
        }
    }
    for (index, ty) in group_input_types.iter().enumerate() {
        let Some(mut elem) = elem_for_socket_type(*ty) else { continue };
        elem = ElemMask::default();
        for node in group_input_node_names {
            if let Some(e) = elem_by_socket.get(&(0, node.clone(), index)) {
                elem.merge(*e);
            }
        }
        if !elem.is_empty() {
            targets.group_inputs.push((index, elem));
        }
    }
    targets
}

/// Propagate an elem across a link with conversion; merge into destination.
pub fn propagate_socket_elem(
    elem_by_socket: &mut HashMap<SocketInContext, ElemMask>,
    from: &SocketInContext,
    to: &SocketInContext,
    from_type: SocketType,
    to_type: SocketType,
) -> bool {
    let Some(from_elem) = elem_by_socket.get(from).copied() else {
        return false;
    };
    if !is_convertible(from_type, to_type) {
        return false;
    }
    let to_elem = if from_type == to_type {
        from_elem
    } else {
        match elem_for_socket_type(to_type) {
            Some(mut e) => {
                e.intersect(ElemMask::all());
                if from_elem.components[0] { e } else { ElemMask::default() }
            }
            None => return false,
        }
    };
    if to_elem.is_empty() {
        return false;
    }
    elem_by_socket.entry(to.clone()).or_default().merge(to_elem);
    true
}

/// RNA property write plan with soft-range clamping.
#[derive(Clone, Debug, PartialEq)]
pub enum RnaValue {
    Float(f32),
    Int(i32),
    Bool(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RnaWrite {
    pub path: String,
    pub value: RnaValue,
    pub autokeyframe: bool,
}

pub fn set_rna_property(
    editable: bool,
    path: &str,
    value: RnaValue,
    soft_range: Option<(f32, f32)>,
    array_len: usize,
    index: i32,
) -> Option<RnaWrite> {
    if !editable {
        return None;
    }
    if array_len > 0 && (index < 0 || index as usize >= array_len) {
        return None;
    }
    let value = match (value, soft_range) {
        (RnaValue::Float(v), Some((lo, hi))) => RnaValue::Float(v.clamp(lo, hi)),
        (RnaValue::Int(v), Some((lo, hi))) => {
            RnaValue::Int(v.clamp(lo as i32, hi as i32))
        }
        (v, _) => v,
    };
    Some(RnaWrite { path: path.into(), value, autokeyframe: true })
}

pub fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Writes for setting an input socket default value, by socket type.
/// Rotation is written as Euler XYZ (converted by caller stand-in here).
pub fn set_socket_value_writes(
    node_name: &str,
    socket_index: usize,
    socket_type: SocketType,
    value: &SocketValue,
    euler: [f32; 3],
) -> Vec<RnaWrite> {
    let base = format!(
        "nodes[\"{}\"].inputs[{}].default_value",
        escape_name(node_name),
        socket_index
    );
    value_writes(&base, socket_type, value, euler)
}

pub fn set_value_node_value_writes(
    node_name: &str,
    node_kind: &str,
    value: &SocketValue,
    euler: [f32; 3],
) -> Vec<RnaWrite> {
    let name = escape_name(node_name);
    match node_kind {
        "SH_NODE_VALUE" => vec![write(
            format!("nodes[\"{name}\"].outputs[0].default_value"),
            RnaValue::Float(value.as_float()),
        )],
        "FN_NODE_INPUT_INT" => vec![write(
            format!("nodes[\"{name}\"].integer"),
            RnaValue::Int(value.as_float() as i32),
        )],
        "FN_NODE_INPUT_BOOL" => vec![write(
            format!("nodes[\"{name}\"].boolean"),
            RnaValue::Bool(value.as_float() != 0.0),
        )],
        "FN_NODE_INPUT_VECTOR" => float3_writes(&format!("nodes[\"{name}\"].vector"), vec3(value)),
        "FN_NODE_INPUT_ROTATION" => {
            float3_writes(&format!("nodes[\"{name}\"].rotation_euler"), euler)
        }
        _ => Vec::new(),
    }
}

pub fn set_modifier_value_writes(
    modifier_name: &str,
    identifier: &str,
    socket_type: SocketType,
    value: &SocketValue,
    euler: [f32; 3],
) -> Vec<RnaWrite> {
    let base = format!(
        "modifiers[\"{}\"].properties.inputs.{}.value",
        escape_name(modifier_name),
        identifier
    );
    value_writes(&base, socket_type, value, euler)
}

fn write(path: String, value: RnaValue) -> RnaWrite {
    RnaWrite { path, value, autokeyframe: true }
}
fn vec3(value: &SocketValue) -> [f32; 3] {
    match value {
        SocketValue::Vector(v) => *v,
        _ => [value.as_float(); 3],
    }
}
fn float3_writes(base: &str, v: [f32; 3]) -> Vec<RnaWrite> {
    (0..3)
        .map(|i| write(format!("{base}[{i}]"), RnaValue::Float(v[i])))
        .collect()
}
fn value_writes(
    base: &str,
    socket_type: SocketType,
    value: &SocketValue,
    euler: [f32; 3],
) -> Vec<RnaWrite> {
    match socket_type {
        SocketType::Float => vec![write(base.into(), RnaValue::Float(value.as_float()))],
        SocketType::Int => vec![write(base.into(), RnaValue::Int(value.as_float() as i32))],
        SocketType::Bool => vec![write(base.into(), RnaValue::Bool(value.as_float() != 0.0))],
        SocketType::Vector => float3_writes(base, vec3(value)),
        SocketType::Rotation => float3_writes(base, euler),
        _ => Vec::new(),
    }
}

/// Logged socket values are only available for primitive socket types.
pub fn get_logged_socket_value(
    socket_type: SocketType,
    logged: Option<SocketValue>,
) -> Option<SocketValue> {
    match socket_type {
        SocketType::Float
        | SocketType::Int
        | SocketType::Bool
        | SocketType::Vector
        | SocketType::Rotation
        | SocketType::Matrix => logged,
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketToUpdate {
    pub context: u64,
    pub node: String,
    pub socket_index: usize,
    pub socket_type: SocketType,
    pub new_value: SocketValue,
    /// (from node, from index, from type) for multi-input links.
    pub multi_input_from: Option<(String, usize, SocketType)>,
}

/// Seed backpropagation values, converting through multi-input links;
/// unconvertible seeds are skipped. Empty seed set -> no backpropagation.
pub fn seed_backpropagation(
    sockets_to_update: &[SocketToUpdate],
) -> HashMap<SocketInContext, SocketValue> {
    let mut value_by_socket = HashMap::new();
    for s in sockets_to_update {
        if let Some((from_node, from_index, from_type)) = &s.multi_input_from {
            if let Some(converted) =
                convert_single_socket_value(s.socket_type, *from_type, &s.new_value, true, true)
            {
                value_by_socket.insert((s.context, from_node.clone(), *from_index), converted);
            }
        } else {
            value_by_socket
                .insert((s.context, s.node.clone(), s.socket_index), s.new_value.clone());
        }
    }
    value_by_socket
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversion_rules() {
        assert_eq!(
            convert_single_socket_value(
                SocketType::Float,
                SocketType::Vector,
                &SocketValue::Float(2.0),
                true,
                true
            ),
            Some(SocketValue::Vector([2.0, 2.0, 2.0]))
        );
        assert_eq!(
            convert_single_socket_value(
                SocketType::Geometry,
                SocketType::Float,
                &SocketValue::Float(1.0),
                true,
                true
            ),
            None
        );
        assert_eq!(
            convert_single_socket_value(
                SocketType::Float,
                SocketType::Int,
                &SocketValue::Float(1.0),
                false,
                true
            ),
            None
        );
    }
    #[test]
    fn rna_clamp_and_paths() {
        let w = set_rna_property(true, "x", RnaValue::Float(5.0), Some((0.0, 1.0)), 0, 0).unwrap();
        assert_eq!(w.value, RnaValue::Float(1.0));
        assert!(set_rna_property(false, "x", RnaValue::Float(0.0), None, 0, 0).is_none());
        assert!(set_rna_property(true, "x", RnaValue::Float(0.0), None, 3, 3).is_none());
        let writes = set_socket_value_writes(
            "Node \"A\"",
            2,
            SocketType::Vector,
            &SocketValue::Vector([1.0, 2.0, 3.0]),
            [0.0; 3],
        );
        assert_eq!(writes.len(), 3);
        assert_eq!(writes[1].path, "nodes[\"Node \\\"A\\\"\"].inputs[2].default_value[1]");
        assert!(set_modifier_value_writes("M", "S", SocketType::Geometry, &SocketValue::Float(0.0), [0.0; 3]).is_empty());
    }
    #[test]
    fn targets_and_seeding() {
        let mut map = HashMap::new();
        map.insert((0, "Group Input".to_string(), 0), ElemMask::all());
        map.insert((7, "Other".to_string(), 0), ElemMask::all());
        let targets = collect_local_targets(
            &map,
            &[(7, "Other".into(), 0)],
            &[],
            &[SocketType::Float],
            &["Group Input".into()],
        );
        assert!(targets.input_sockets.is_empty());
        assert_eq!(targets.group_inputs.len(), 1);
        let seeds = seed_backpropagation(&[SocketToUpdate {
            context: 1,
            node: "G".into(),
            socket_index: 0,
            socket_type: SocketType::Vector,
            new_value: SocketValue::Vector([1.0, 0.0, 0.0]),
            multi_input_from: Some(("V".into(), 0, SocketType::Float)),
        }]);
        assert_eq!(seeds.get(&(1, "V".to_string(), 0)), Some(&SocketValue::Float(1.0)));
    }
}

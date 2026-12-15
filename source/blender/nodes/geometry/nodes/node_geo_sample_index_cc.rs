//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_index.cc` (upstream 7d892b4e).
//! Sample Index: value field sampled at explicit element indices.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_index.cc";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Sample Index"];
pub const UI_DESCRIPTION: &str = "Retrieve values from specific geometry elements";
pub const IDNAMES: &[&str] = &["GeometryNodeSampleIndex", "GeometryNodeSampleIndex"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SAMPLE_INDEX"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,COLOR,ROTATION" },
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CORNER,CURVE,INSTANCE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to sample a value on" },
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Index", identifier: "Index", socket_type: "Int", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "Which element to retrieve a value from on the geometry" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

/// Indices wrap modulo the domain size when Clamp is off (negative counts
/// from the end); with Clamp they saturate to [0, size-1]. Empty domain
/// yields the default value.
pub fn resolve_index(index: i32, size: usize, clamp: bool) -> Option<usize> {
    if size == 0 { return None; }
    if clamp { Some(index.clamp(0, size as i32 - 1) as usize) }
    else { Some(index.rem_euclid(size as i32) as usize) }
}
pub fn execute<T: Clone>(values: &[T], indices: &[i32], clamp: bool, default: T) -> Vec<T> {
    indices.iter().map(|&i| resolve_index(i, values.len(), clamp)
        .map(|idx| values[idx].clone()).unwrap_or_else(|| default.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn wrap_and_clamp() { let v=vec![10,20,30];
        assert_eq!(execute(&v,&[0,3,-1],false,0),vec![10,10,30]);
        assert_eq!(execute(&v,&[99,-5],true,0),vec![30,10]);
        assert_eq!(execute::<i32>(&[],&[0],false,7),vec![7]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}

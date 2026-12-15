//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_string_join.cc` (upstream 7d892b4e).
//! Join Strings: delimiter joined over a multi-input list of strings.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_string_join.cc";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Join Strings"];
pub const UI_DESCRIPTION: &str = "Combine any number of input strings";
pub const IDNAMES: &[&str] = &["GeometryNodeStringJoin"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];
pub const DEFAULT_WIDTH: u32 = 0;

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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Delimiter", identifier: "Delimiter", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Strings", identifier: "Strings", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "hide_value,multi_input", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "String", identifier: "String", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

/// Strings are joined in link order with the delimiter between them;
/// no strings yields the empty string.
pub fn execute(delimiter: &str, strings: &[String]) -> String {
    strings.join(delimiter)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn join() {
        let s = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(execute(", ", &s), "a, b, c");
        assert_eq!(execute("-", &[]), "");
        assert_eq!(execute("-", &s[..1]), "a");
    }
}

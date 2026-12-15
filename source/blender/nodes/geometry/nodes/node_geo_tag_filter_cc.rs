//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tag_filter.cc` (upstream 7d892b4e).
//! Tag Filter: comma-separated filter matches any tag in the list; empty filter matches all.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tag_filter.cc";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Tag Filter"];
pub const UI_DESCRIPTION: &str = "Check if a filter string matches a list of tags";
pub const IDNAMES: &[&str] = &["GeometryNodeTagFilter"];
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
    SocketDef { name: "Tag Filter", identifier: "Tag Filter", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
    SocketDef { name: "Tags", identifier: "Tags", socket_type: "String", structure_type: "List", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Match", identifier: "Match", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

use std::collections::BTreeSet;
/// Filter is split on commas, each token trimmed; match if any token is
/// in the tag set. Empty filter matches everything.
pub fn tag_filter_matches(tag_filter: &str, tags: &BTreeSet<String>) -> bool {
    if tag_filter.is_empty() { return true; }
    tag_filter.split(',').any(|token| tags.contains(token.trim()))
}
pub fn execute(tag_filter: &str, tags: &[String]) -> bool {
    tag_filter_matches(tag_filter, &tags.iter().cloned().collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn matches() {
        let tags = vec!["hero".to_string(), "prop".to_string()];
        assert!(execute("", &tags));
        assert!(execute("villain, hero", &tags));
        assert!(!execute("villain,sidekick", &tags));
        assert!(!execute("hero", &[]));
    }
}

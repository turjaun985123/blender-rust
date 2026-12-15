//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_transfer_attributes.cc` (upstream 7d892b4e).
//! Transfer Attributes: copy attributes matching name patterns between geometries by ID mapping.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_transfer_attributes.cc";
pub const ORIGINAL_LINES: u32 = 553;
pub const STATUS: &str = "written-partial: per-component attribute transfer and layer handling omitted";

pub const UI_NAMES: &[&str] = &["Transfer Attributes"];
pub const UI_DESCRIPTION: &str = "Copy attributes from one geometry to another";
pub const IDNAMES: &[&str] = &["GeometryNodeTransferAttributes"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 160;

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
    SocketDef { name: "Target", identifier: "Target", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Target Point ID", identifier: "Target Point ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Target Edge ID", identifier: "Target Edge ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Target Face ID", identifier: "Target Face ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Target Corner ID", identifier: "Target Corner ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Target Curve ID", identifier: "Target Curve ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Target Instance ID", identifier: "Target Instance ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source", identifier: "Source", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source Point ID", identifier: "Source Point ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source Edge ID", identifier: "Source Edge ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source Face ID", identifier: "Source Face ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source Corner ID", identifier: "Source Corner ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source Curve ID", identifier: "Source Curve ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Source Instance ID", identifier: "Source Instance ID", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Pattern Mode", identifier: "Pattern Mode", socket_type: "Menu", structure_type: "Single", default_value: "StringPatternMode::Wildcard", min: "", max: "", flags: "optional_label,items=string_pattern_mode_items", description: "" },
    SocketDef { name: "Attribute Names", identifier: "Attribute Names", socket_type: "String", structure_type: "List", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
    SocketDef { name: "Exclude Names", identifier: "Exclude Names", socket_type: "Bool", structure_type: "Single", default_value: "false", min: "", max: "", flags: "", description: "Transfer all attributes except the ones matching any of the names" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Target", identifier: "Target", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
    SocketDef { name: "Transferred Names", identifier: "Transferred Names", socket_type: "String", structure_type: "List", default_value: "", min: "", max: "", flags: "", description: "Attribute names that have been transferred excluding internal attributes" },
];

use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternMode { Exact, Wildcard }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Edge, Face, Corner, Curve, Instance }
pub const DOMAINS: &[Domain] = &[Domain::Point, Domain::Edge, Domain::Face,
                                 Domain::Corner, Domain::Curve, Domain::Instance];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryStandIn {
    /// attribute name -> values (string stand-in), per single domain here.
    pub attributes: BTreeMap<String, Vec<String>>,
}
/// Wildcard match with '*' (any run) and '?' (single char), iterative.
pub fn wildcard_match(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let (mut pi, mut ni, mut star, mut mark) = (0usize, 0usize, None, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) { pi += 1; ni += 1; }
        else if pi < p.len() && p[pi] == '*' { star = Some(pi); mark = ni; pi += 1; }
        else if let Some(s) = star { pi = s + 1; mark += 1; ni = mark; }
        else { return false; }
    }
    while pi < p.len() && p[pi] == '*' { pi += 1; }
    pi == p.len()
}
pub fn should_transfer(name: &str, patterns: &[String], mode: PatternMode,
                       exclude_names: bool) -> bool {
    if name.starts_with('.') { return false; } // internal attributes excluded
    let matched = patterns.iter().any(|pat| match mode {
        PatternMode::Exact => pat == name,
        PatternMode::Wildcard => wildcard_match(pat, name),
    });
    matched != exclude_names
}
/// Values are gathered through the ID mapping: target element i reads
/// source element ids[i] (identity when both ID fields are the index);
/// out-of-range ids get the default. Returns transferred names list.
pub fn execute(mut target: GeometryStandIn, source: &GeometryStandIn,
               patterns: &[String], mode: PatternMode, exclude_names: bool,
               target_ids: &[i32], default: &str) -> (GeometryStandIn, Vec<String>) {
    let mut transferred = Vec::new();
    for (name, src_values) in &source.attributes {
        if !should_transfer(name, patterns, mode, exclude_names) { continue; }
        let values: Vec<String> = if target_ids.is_empty() {
            src_values.clone()
        } else {
            target_ids.iter().map(|&id| {
                usize::try_from(id).ok().and_then(|i| src_values.get(i).cloned())
                    .unwrap_or_else(|| default.to_string())
            }).collect()
        };
        target.attributes.insert(name.clone(), values);
        transferred.push(name.clone());
    }
    (target, transferred)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn patterns() {
        assert!(wildcard_match("col*", "color"));
        assert!(wildcard_match("c?lor", "color"));
        assert!(!wildcard_match("col", "color"));
        let pats = vec!["col*".to_string()];
        assert!(should_transfer("color", &pats, PatternMode::Wildcard, false));
        assert!(!should_transfer("color", &pats, PatternMode::Wildcard, true));
        assert!(!should_transfer(".hidden", &pats, PatternMode::Wildcard, true));
    }
    #[test] fn id_gather() {
        let mut src = GeometryStandIn::default();
        src.attributes.insert("heat".into(), vec!["a".into(), "b".into()]);
        let (dst, names) = execute(GeometryStandIn::default(), &src,
            &["heat".into()], PatternMode::Exact, false, &[1, 0, 9], "0");
        assert_eq!(dst.attributes["heat"], vec!["b", "a", "0"]);
        assert_eq!(names, vec!["heat".to_string()]);
    }
}

//! Rust port of `source/blender/nodes/shader/materialx/group_nodes.h`: group node parser declarations.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/group_nodes.h";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";

/// Upstream note: USD MaterialX reading does not perform node-graphs, so the
/// node-graph mode stays disabled until that is fixed.
pub const USE_MATERIALX_NODEGRAPH: bool = false;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupParserKind { Group, GroupOutput, GroupInput }
#[derive(Clone, Debug, PartialEq)]
pub struct GroupNodeParserDecl {
    pub kind: GroupParserKind,
    pub use_group_default: bool,
    pub overrides_compute: bool,
    pub overrides_compute_full: bool,
}
pub const DECLARATIONS: &[GroupNodeParserDecl] = &[
    GroupNodeParserDecl { kind: GroupParserKind::Group, use_group_default: false,
        overrides_compute: true, overrides_compute_full: true },
    GroupNodeParserDecl { kind: GroupParserKind::GroupOutput, use_group_default: false,
        overrides_compute: true, overrides_compute_full: true },
    GroupNodeParserDecl { kind: GroupParserKind::GroupInput, use_group_default: false,
        overrides_compute: true, overrides_compute_full: true },
];
/// Name helpers declared by the output/input parsers.
pub fn out_name(identifier: &str) -> String { format!("out_{identifier}") }
pub fn in_name(identifier: &str) -> String { format!("in_{identifier}") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn decl() {
        assert!(!USE_MATERIALX_NODEGRAPH);
        assert_eq!(out_name("Color"), "out_Color");
        assert_eq!(DECLARATIONS.len(), 3);
    }
}

//! Rust port of `source/blender/bmesh/bmesh_tools.hh` (commit 7d892b4e).
//! Umbrella header for direct-BMesh utility tools (modifiers + operators).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/bmesh_tools.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 27;
/// Conversion status of this file.
pub const STATUS: &str = "written";


pub const TOOL_INCLUDES: &[&str] = &[
    "tools/bmesh_beautify.hh", "tools/bmesh_bevel.hh", "tools/bmesh_bisect_plane.hh",
    "tools/bmesh_boolean.hh", "tools/bmesh_decimate.hh", "tools/bmesh_edgenet.hh",
    "tools/bmesh_edgesplit.hh", "tools/bmesh_path.hh", "tools/bmesh_path_region.hh",
    "tools/bmesh_path_region_uv.hh", "tools/bmesh_path_uv.hh",
    "tools/bmesh_region_match.hh", "tools/bmesh_separate.hh", "tools/bmesh_triangulate.hh",
];
pub fn tool_name(include: &str) -> Option<&str> {
    include.strip_prefix("tools/bmesh_")?.strip_suffix(".hh")
}
pub fn has_tool(name: &str) -> bool { TOOL_INCLUDES.iter().any(|i| tool_name(i) == Some(name)) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tools_listed() {
        assert_eq!(TOOL_INCLUDES.len(), 14);
        assert!(has_tool("bevel") && has_tool("boolean") && has_tool("triangulate"));
        assert!(!has_tool("wireframe"));
        assert_eq!(tool_name("tools/bmesh_path_uv.hh"), Some("path_uv"));
    }
}

//! Check operator descriptions for duplicates (run inside Blender; RNA data supplied by the caller).
//!
//! Converted from upstream Blender `tools/check_source/check_descriptions.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_descriptions.py";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written";

/// Known duplicate-description operator groups that do not warn.
pub const DUPLICATE_ACCEPT: &[&[&str]] = &[
    &["ACTION_OT_clean", "GRAPH_OT_clean"],
    &["ACTION_OT_clickselect", "GRAPH_OT_clickselect"],
    &["ACTION_OT_copy", "GRAPH_OT_copy"],
    &["ACTION_OT_delete", "GRAPH_OT_delete"],
    &["ACTION_OT_duplicate", "GRAPH_OT_duplicate"],
    &["ACTION_OT_duplicate_move", "GRAPH_OT_duplicate_move"],
    &["ACTION_OT_extrapolation_type", "GRAPH_OT_extrapolation_type"],
    &["ACTION_OT_handle_type", "GRAPH_OT_handle_type"],
    &["ACTION_OT_interpolation_type", "GRAPH_OT_interpolation_type"],
    &["ACTION_OT_keyframe_insert", "GRAPH_OT_keyframe_insert"],
    &["ACTION_OT_mirror", "GRAPH_OT_mirror"],
    &["ACTION_OT_paste", "GRAPH_OT_paste"],
    &["ACTION_OT_sample", "GRAPH_OT_sample"],
    &["ACTION_OT_select_all", "GRAPH_OT_select_all"],
    &["ACTION_OT_select_border", "GRAPH_OT_select_border"],
    &["ACTION_OT_select_column", "GRAPH_OT_select_column"],
    &["ACTION_OT_select_leftright", "GRAPH_OT_select_leftright"],
    &["ACTION_OT_select_less", "GRAPH_OT_select_less"],
    &["ACTION_OT_select_linked", "GRAPH_OT_select_linked"],
    &["ACTION_OT_select_more", "GRAPH_OT_select_more"],
    &["ACTION_OT_unlink", "NLA_OT_action_unlink"],
    &["ACTION_OT_view_all", "CLIP_OT_dopesheet_view_all", "GRAPH_OT_view_all"],
    &["ACTION_OT_view_frame", "GRAPH_OT_view_frame"],
    &["ANIM_OT_change_frame", "CLIP_OT_change_frame", "IMAGE_OT_change_frame"],
    &["ARMATURE_OT_autoside_names", "POSE_OT_autoside_names"],
    &["ARMATURE_OT_bone_layers", "POSE_OT_bone_layers"],
    &["ARMATURE_OT_extrude_forked", "ARMATURE_OT_extrude_move"],
    &["ARMATURE_OT_flip_names", "POSE_OT_flip_names"],
    &["ARMATURE_OT_select_all", "POSE_OT_select_all"],
    &["ARMATURE_OT_select_hierarchy", "POSE_OT_select_hierarchy"],
    &["ARMATURE_OT_select_linked", "POSE_OT_select_linked"],
    &["ARMATURE_OT_select_mirror", "POSE_OT_select_mirror"],
    &["CLIP_OT_cursor_set", "UV_OT_cursor_set"],
    &["CLIP_OT_disable_markers", "CLIP_OT_graph_disable_markers"],
    &["CLIP_OT_graph_select_border", "MASK_OT_select_border"],
    &["CLIP_OT_view_ndof", "IMAGE_OT_view_ndof", "VIEW2D_OT_ndof"],
    &["CLIP_OT_view_pan", "IMAGE_OT_view_pan", "VIEW2D_OT_pan", "VIEW3D_OT_view_pan"],
    &["CLIP_OT_view_zoom", "VIEW2D_OT_zoom"],
    &["CLIP_OT_view_zoom_in", "VIEW2D_OT_zoom_in"],
    &["CLIP_OT_view_zoom_out", "VIEW2D_OT_zoom_out"],
    &["CONSOLE_OT_copy", "FONT_OT_text_copy", "TEXT_OT_copy"],
    &["CONSOLE_OT_delete", "FONT_OT_delete", "TEXT_OT_delete"],
    &["CONSOLE_OT_insert", "FONT_OT_text_insert", "TEXT_OT_insert"],
    &["CONSOLE_OT_paste", "FONT_OT_text_paste", "TEXT_OT_paste"],
    &["CURVE_OT_handle_type_set", "MASK_OT_handle_type_set"],
    &["CURVE_OT_shortest_path_pick", "MESH_OT_shortest_path_pick"],
    &["CURVE_OT_switch_direction", "MASK_OT_switch_direction"],
    &["FONT_OT_line_break", "TEXT_OT_line_break"],
    &["FONT_OT_move", "TEXT_OT_move"],
    &["FONT_OT_move_select", "TEXT_OT_move_select"],
    &["FONT_OT_select_all", "TEXT_OT_select_all"],
    &["FONT_OT_text_cut", "TEXT_OT_cut"],
    &["GRAPH_OT_previewrange_set", "NLA_OT_previewrange_set"],
    &["GRAPH_OT_properties", "IMAGE_OT_properties", "LOGIC_OT_properties", "NLA_OT_properties"],
    &["IMAGE_OT_clear_render_border", "VIEW3D_OT_clear_render_border"],
    &["IMAGE_OT_render_border", "VIEW3D_OT_render_border"],
    &["IMAGE_OT_toolshelf", "NODE_OT_toolbar", "VIEW3D_OT_toolshelf"],
    &["LATTICE_OT_select_ungrouped", "MESH_OT_select_ungrouped", "PAINT_OT_vert_select_ungrouped"],
    &["MESH_OT_extrude_region_move", "MESH_OT_extrude_region_shrink_fatten"],
    &["NODE_OT_add_node", "NODE_OT_add_search"],
    &["NODE_OT_move_detach_links", "NODE_OT_move_detach_links_release"],
    &["NODE_OT_properties", "VIEW3D_OT_properties"],
    &["OBJECT_OT_bake", "OBJECT_OT_bake_image"],
    &["OBJECT_OT_duplicate_move", "OBJECT_OT_duplicate_move_linked"],
    &["WM_OT_context_cycle_enum", "WM_OT_context_toggle", "WM_OT_context_toggle_enum"],
    &["WM_OT_context_set_boolean", "WM_OT_context_set_enum", "WM_OT_context_set_float", "WM_OT_context_set_int", "WM_OT_context_set_string", "WM_OT_context_set_value"],
];

pub const DUPLICATE_IGNORE: &[&str] = &[""];

use std::collections::{BTreeMap, BTreeSet};

/// One operator as supplied by the caller's RNA dump: dotted id parts
/// (empty parts dropped, as upstream) and its description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorInfo {
    pub id_parts: Vec<String>,
    pub description: String,
}

impl OperatorInfo {
    pub fn id_str(&self) -> String {
        self.id_parts
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(".")
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct DuplicateReport {
    /// `(sorted operator ids, description)` for unaccepted duplicates.
    pub found: Vec<(Vec<String>, String)>,
    /// `DUPLICATE_IGNORE` entries never seen (stale table).
    pub invalid_ignore: Vec<String>,
    /// `DUPLICATE_ACCEPT` groups never seen (stale table).
    pub invalid_accept: Vec<Vec<String>>,
}

/// Group operators by description; groups larger than one warn unless
/// listed in `DUPLICATE_ACCEPT`. Also validates both tables for
/// staleness. Only operators are checked upstream (other RNA types
/// have too many false positives).
pub fn check_duplicates(ops: &[OperatorInfo]) -> DuplicateReport {
    let mut description_dict: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut ignore_found: BTreeSet<&str> = BTreeSet::new();
    for op in ops {
        if DUPLICATE_IGNORE.contains(&op.description.as_str()) {
            ignore_found.insert(op.description.as_str());
        } else {
            description_dict.entry(op.description.as_str()).or_default().push(op.id_str());
        }
    }
    let mut sort_ls: Vec<(Vec<String>, String)> = description_dict
        .into_iter()
        .map(|(desc, mut ids)| {
            ids.sort();
            (ids, desc.to_string())
        })
        .collect();
    sort_ls.sort();

    let accept_set: BTreeSet<Vec<String>> = DUPLICATE_ACCEPT
        .iter()
        .map(|g| g.iter().map(|s| s.to_string()).collect())
        .collect();
    let mut accept_found: BTreeSet<Vec<String>> = BTreeSet::new();
    let mut report = DuplicateReport::default();
    for (ids, desc) in sort_ls {
        if ids.len() > 1 {
            if accept_set.contains(&ids) {
                accept_found.insert(ids);
            } else {
                report.found.push((ids, desc));
            }
        }
    }
    report.invalid_ignore = DUPLICATE_IGNORE
        .iter()
        .filter(|d| !ignore_found.contains(*d))
        .map(|d| d.to_string())
        .collect();
    report.invalid_accept = accept_set.difference(&accept_found).cloned().collect();
    report
}

pub fn format_report(report: &DuplicateReport) -> Vec<String> {
    let mut lines = vec![String::new()];
    for (ids, desc) in &report.found {
        lines.push(format!("found {}: ({:?}), \"{desc}\"", ids.len(), ids));
    }
    if !report.invalid_ignore.is_empty() {
        lines.push(format!("Invalid 'DUPLICATE_IGNORE': {:?}", report.invalid_ignore));
    }
    if !report.invalid_accept.is_empty() {
        lines.push(format!("Invalid 'DUPLICATE_ACCEPT': {:?}", report.invalid_accept));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    fn op(id: &str, desc: &str) -> OperatorInfo {
        OperatorInfo { id_parts: vec![id.into()], description: desc.into() }
    }
    #[test]
    fn duplicates() {
        let ops = vec![
            op("ACTION_OT_clean", "Clean"),
            op("GRAPH_OT_clean", "Clean"),
            op("MESH_OT_thing", "Same"),
            op("UV_OT_thing", "Same"),
            op("WM_OT_x", ""),
        ];
        let report = check_duplicates(&ops);
        assert_eq!(report.found.len(), 1);
        assert_eq!(report.found[0].1, "Same");
        assert!(report.invalid_ignore.is_empty());
        assert!(!report.invalid_accept.is_empty());
    }
}

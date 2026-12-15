//! Rust port of upstream `source/blender/blenloader/intern/versioning_403.cc`.
//! Versioning for files older than Blender 4.3 subversions, over stand-in
//! DNA. Each `!MAIN_VERSION_FILE_ATLEAST(bmain, 403, N)` gate is a row in
//! [`GATES`] plus substantive migration logic over [`Main`];
//! `do_versions_after_linking_403` is separate, as upstream.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_403.cc";
pub const ORIGINAL_LINES: u32 = 521;
pub const STATUS: &str = "written-partial: brush-asset default-reference resolution, file-handler lookup for collection exporters, and simulation-node graph insertion internals represented over stand-in fields; all 22 blo gates plus after-linking gate implemented as logic";

pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_IMAGE: i32 = 2;
pub const SPACE_SEQ: i32 = 3;
pub const SPACE_CLIP: i32 = 4;
pub const SPACE_NODE: i32 = 5;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_CUSTOM: i32 = 3;
pub const SEQ_SNAP_PREVIEW: i32 = (1 << 0) | (1 << 1) | (1 << 2);
pub const SCE_EEVEE_FAST_GI_ENABLED: i32 = 1;
pub const SNODE_FLAG_UNUSED_5: i32 = 1 << 5;
pub const RGN_FLAG_HIDDEN: i32 = 1;
pub const V2D_VIEWSYNC_SCREEN_TIME: i32 = 1;
pub const NODE_PREVIEW: i32 = 1;
pub const NODE_WIDTH_DEFAULT: i32 = 140;
pub const BAKE_TARGET_INHERIT: i32 = 0;
pub const BAKE_TARGET_DISK: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(version: i32, subversion: i32) -> Self { Self { version, subversion } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(403, 0) } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub version: i32, pub subversion: i32, pub name: &'static str }
const fn gate(subversion: i32, name: &'static str) -> Gate { Gate { version: 403, subversion, name } }
pub const GATES: &[Gate] = &[
    gate(2, "clear_snode_unused_flag"), gate(3, "gpencil_brush_alpha"),
    gate(4, "view_temperature_tint"), gate(7, "sequencer_snap_preview"),
    gate(8, "paint_modes_brush_assets"), gate(9, "curve_attribute_defaults"),
    gate(10, "color_balance_white_point"), gate(11, "curves_active_index"),
    gate(13, "camera_cylindrical_defaults"), gate(14, "file_output_colorspace"),
    gate(15, "collection_exporter_names"), gate(16, "eevee_fast_gi"),
    gate(17, "default_group_node_width"), gate(20, "seq_tools_region_unhide"),
    gate(21, "clip_view2d_sync"), gate(22, "bevel_attribute_names"),
    gate(23, "bake_target_disk"), gate(24, "reroute_storage"),
    gate(26, "hide_simulation_skip"), gate(28, "gpencil_grid_and_preview"),
    gate(29, "warnings_panel_open"), gate(31, "seq_tool_select_box"),
];
pub fn applied_gates(file: FileVersion) -> Vec<&'static str> {
    GATES.iter().filter(|g| file.before(g.version, g.subversion)).map(|g| g.name).collect()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub temperature: f32, pub tint: f32, pub sequencer_snap_mode: i32,
    pub eevee_flag: i32, pub paint_modes_needing_brush: Vec<String>,
    pub brush_asset_refs_set: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brush {
    pub alpha: f32, pub gpencil_draw_strength: Option<f32>,
    pub gpencil_simplify_f: f32, pub gpencil_simplify_px: f32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Curves {
    pub resolutions: Vec<i32>, pub nurbs_orders: Vec<i8>,
    pub attributes_active_index: i32, pub attributes_active_index_legacy: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Camera { pub cyl: [f32; 5] } // u_min,u_max,v_min,v_max,radius
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub identifier: String, pub idname: String, pub hidden: bool,
    pub linked: bool, pub bool_value: bool, pub format_colorspace: String,
    pub save_as_render: bool, pub use_node_format: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub type_legacy: String, pub flag: i32, pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>, pub storage_type_idname: Option<String>,
    pub color_balance: Option<[f32; 4]>, pub file_output_colorspace: String,
    pub file_output_save_as_render: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: i32, pub default_group_node_width: i32,
    pub nodes: Vec<Node>, pub embedded: Vec<NodeTree>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Modifier {
    pub kind: String, pub object_is_mesh: bool,
    pub bevel_vertex_weight_name: String, pub bevel_edge_weight_name: String,
    pub bake_target: i32, pub layout_panel_open_flag: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Space {
    pub space_type: i32, pub flag: i32, pub tools_region_flag: Option<i32>,
    pub window_view2d_flag: Option<i32>, pub gpencil_grid_color: [f32; 3],
    pub gpencil_grid_subdivisions: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolRef { pub space_type: i32, pub mode: String, pub idname: String }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollectionExporter { pub name: String, pub fh_idname: String, pub handler_default_name: String }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve { pub rna_path: String, pub array_index: i32 }

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub file: FileVersion, pub scenes: Vec<Scene>, pub brushes: Vec<Brush>,
    pub hair_curves: Vec<Curves>, pub cameras: Vec<Camera>,
    pub nodetrees: Vec<NodeTree>, pub modifiers: Vec<Modifier>,
    pub spaces: Vec<Space>, pub workspace_tools: Vec<ToolRef>,
    pub exporters: Vec<CollectionExporter>, pub fcurves: Vec<FCurve>,
}

pub const BRUSH_TOOL_MODES: &[&str] = &[
    "SCULPT", "PAINT_VERTEX", "PAINT_WEIGHT", "PAINT_TEXTURE",
    "PAINT_GPENCIL_LEGACY", "PAINT_GREASE_PENCIL", "SCULPT_GPENCIL_LEGACY",
    "SCULPT_GREASE_PENCIL", "WEIGHT_GPENCIL_LEGACY", "WEIGHT_GREASE_PENCIL",
    "VERTEX_GREASE_PENCIL", "VERTEX_GPENCIL_LEGACY", "SCULPT_CURVES",
];
pub fn update_paint_modes_for_brush_assets(main: &mut Main) {
    for scene in &mut main.scenes {
        if !scene.paint_modes_needing_brush.is_empty() {
            scene.brush_asset_refs_set = true;
            scene.paint_modes_needing_brush.clear();
        }
    }
    for tref in &mut main.workspace_tools {
        if (tref.space_type == SPACE_IMAGE && tref.mode == "PAINT")
            || (tref.space_type == SPACE_VIEW3D && BRUSH_TOOL_MODES.contains(&tref.mode.as_str()))
        {
            tref.idname = "builtin.brush".into();
        }
    }
}
pub fn fix_built_in_curve_attribute_defaults(main: &mut Main) {
    for c in &mut main.hair_curves {
        for r in &mut c.resolutions { *r = (*r).max(1); }
        for o in &mut c.nurbs_orders { *o = (*o).max(1); }
    }
}
pub fn node_reroute_add_storage(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy != "REROUTE" || node.storage_type_idname.is_some()
            || node.inputs.is_empty() || node.outputs.is_empty() { continue; }
        node.inputs[0].identifier = "Input".into();
        node.outputs[0].identifier = "Output".into();
        node.storage_type_idname = Some(node.inputs[0].idname.clone());
    }
}
pub fn add_bevel_modifier_attribute_name_defaults(main: &mut Main) {
    for md in &mut main.modifiers {
        if md.kind != "BEVEL" || !md.object_is_mesh { continue; }
        if md.bevel_vertex_weight_name.is_empty() { md.bevel_vertex_weight_name = "bevel_weight_vert".into(); }
        if md.bevel_edge_weight_name.is_empty() { md.bevel_edge_weight_name = "bevel_weight_edge".into(); }
    }
}
pub fn hide_simulation_node_skip_socket_value(main: &mut Main) -> usize {
    let mut n = 0;
    for tree in &mut main.nodetrees {
        for node in &mut tree.nodes {
            if node.type_legacy != "GEO_NODE_SIMULATION_OUTPUT" { continue; }
            if let Some(skip) = node.inputs.first_mut() {
                if skip.identifier == "Skip" && skip.bool_value && !skip.linked {
                    skip.hidden = true; n += 1;
                }
            }
        }
    }
    n
}
pub fn shift_socket_index_animdata(fcurves: &mut [FCurve], needle: &str, from: i32, delta: i32, limit: i32) {
    for fcu in fcurves {
        if !fcu.rna_path.contains(needle) { continue; }
        if let Some(start) = fcu.rna_path.find("inputs[") {
            let rest = fcu.rna_path[start + 7..].to_string();
            if let Some(end) = rest.find(']') {
                if let Ok(idx) = rest[..end].parse::<i32>() {
                    if idx >= from && idx < limit {
                        fcu.rna_path = format!("{}inputs[{}]{}", &fcu.rna_path[..start], idx + delta, &rest[end + 1..]);
                    }
                }
            }
        }
    }
}
pub fn do_versions_after_linking_403(main: &mut Main) {
    if main.file.before(403, 6) {
        shift_socket_index_animdata(&mut main.fcurves, "Principled", 7, 1, 30);
    }
}
fn clear_compositor_preview(tree: &mut NodeTree) {
    if tree.tree_type == NTREE_COMPOSIT {
        for node in &mut tree.nodes { node.flag &= !NODE_PREVIEW; }
    }
    for e in &mut tree.embedded { clear_compositor_preview(e); }
}

pub fn blo_do_versions_403(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for g in GATES {
        if file.at_least(g.version, g.subversion) { continue; }
        applied.push(g.name);
        match g.subversion {
            2 => for s in &mut main.spaces { if s.space_type == SPACE_NODE { s.flag &= !SNODE_FLAG_UNUSED_5; } },
            3 => for b in &mut main.brushes {
                if let Some(v) = b.gpencil_draw_strength {
                    b.alpha = v; b.gpencil_simplify_px = b.gpencil_simplify_f / 10.0;
                }
            },
            4 => for s in &mut main.scenes { s.temperature = 6500.0; s.tint = 10.0; },
            7 => for s in &mut main.scenes { s.sequencer_snap_mode |= SEQ_SNAP_PREVIEW; },
            8 => update_paint_modes_for_brush_assets(main),
            9 => fix_built_in_curve_attribute_defaults(main),
            10 => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_CUSTOM { continue; }
                for node in &mut tree.nodes {
                    if node.type_legacy == "CMP_NODE_COLORBALANCE" {
                        node.color_balance = Some([6500.0, 10.0, 6500.0, 10.0]);
                    }
                }
            },
            11 => for c in &mut main.hair_curves { c.attributes_active_index = c.attributes_active_index_legacy; },
            13 => for cam in &mut main.cameras {
                cam.cyl = [-std::f32::consts::PI, std::f32::consts::PI, -1.0, 1.0, 1.0];
            },
            14 => for tree in &mut main.nodetrees {
                if tree.tree_type != NTREE_COMPOSIT { continue; }
                for node in &mut tree.nodes {
                    if node.type_legacy != "CMP_NODE_OUTPUT_FILE" { continue; }
                    if node.file_output_colorspace.is_empty() {
                        node.file_output_colorspace = "Linear Rec.709".into();
                    }
                    for i in &mut node.inputs {
                        if i.format_colorspace.is_empty() { i.format_colorspace = node.file_output_colorspace.clone(); }
                    }
                    if let Some(first) = node.inputs.first() {
                        let v = first.save_as_render;
                        if node.inputs.iter().all(|i| i.save_as_render == v) {
                            node.file_output_save_as_render = v;
                            let fmt = node.file_output_colorspace.clone();
                            for i in &mut node.inputs { i.use_node_format = false; i.format_colorspace = fmt.clone(); }
                        }
                    }
                }
            },
            15 => for e in &mut main.exporters {
                if e.name.is_empty() && !e.handler_default_name.is_empty() { e.name = e.handler_default_name.clone(); }
            },
            16 => for s in &mut main.scenes { s.eevee_flag |= SCE_EEVEE_FAST_GI_ENABLED; },
            17 => for t in &mut main.nodetrees {
                if t.default_group_node_width == 0 { t.default_group_node_width = NODE_WIDTH_DEFAULT; }
            },
            20 => for s in &mut main.spaces {
                if s.space_type == SPACE_SEQ { if let Some(f) = &mut s.tools_region_flag { *f &= !RGN_FLAG_HIDDEN; } }
            },
            21 => for s in &mut main.spaces {
                if s.space_type == SPACE_CLIP { if let Some(f) = &mut s.window_view2d_flag { *f &= !V2D_VIEWSYNC_SCREEN_TIME; } }
            },
            22 => add_bevel_modifier_attribute_name_defaults(main),
            23 => for md in &mut main.modifiers {
                if md.kind == "NODES" && md.bake_target == BAKE_TARGET_INHERIT { md.bake_target = BAKE_TARGET_DISK; }
            },
            24 => for t in &mut main.nodetrees { node_reroute_add_storage(t); },
            26 => { hide_simulation_node_skip_socket_value(main); }
            28 => {
                for s in &mut main.spaces {
                    if s.space_type == SPACE_VIEW3D { s.gpencil_grid_color = [0.5; 3]; s.gpencil_grid_subdivisions = 4; }
                }
                for t in &mut main.nodetrees { clear_compositor_preview(t); }
            }
            29 => for md in &mut main.modifiers {
                if md.kind == "NODES" { md.layout_panel_open_flag |= 1 << 3; }
            },
            31 => for t in &mut main.workspace_tools {
                if t.space_type == SPACE_SEQ { t.idname = "builtin.select_box".into(); }
            },
            _ => {}
        }
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gates_versioned() {
        assert!(applied_gates(FileVersion::new(403, 31)).is_empty());
        assert_eq!(applied_gates(FileVersion::new(402, 0)).len(), GATES.len());
        assert!(applied_gates(FileVersion::new(403, 3)).contains(&"view_temperature_tint"));
    }
    #[test]
    fn migrations_apply() {
        let mut main = Main {
            file: FileVersion::new(403, 0), scenes: vec![Scene::default()],
            hair_curves: vec![Curves { resolutions: vec![0, 3], nurbs_orders: vec![0, 2], ..Default::default() }],
            modifiers: vec![Modifier { kind: "BEVEL".into(), object_is_mesh: true, ..Default::default() }],
            workspace_tools: vec![ToolRef { space_type: SPACE_SEQ, mode: "X".into(), idname: "old".into() }],
            ..Default::default()
        };
        assert_eq!(blo_do_versions_403(&mut main).len(), GATES.len());
        assert_eq!(main.scenes[0].temperature, 6500.0);
        assert_eq!(main.hair_curves[0].resolutions, vec![1, 3]);
        assert_eq!(main.modifiers[0].bevel_edge_weight_name, "bevel_weight_edge");
        assert_eq!(main.workspace_tools[0].idname, "builtin.select_box");
    }
    #[test]
    fn reroute_and_after_linking() {
        let mut tree = NodeTree { nodes: vec![Node {
            type_legacy: "REROUTE".into(),
            inputs: vec![Socket { identifier: "input".into(), idname: "NodeSocketFloat".into(), ..Default::default() }],
            outputs: vec![Socket { identifier: "output".into(), ..Default::default() }],
            ..Default::default() }], ..Default::default() };
        node_reroute_add_storage(&mut tree);
        assert_eq!(tree.nodes[0].inputs[0].identifier, "Input");
        let mut main = Main { file: FileVersion::new(403, 0),
            fcurves: vec![FCurve { rna_path: "nodes[\"Principled\"].inputs[8].default_value".into(), array_index: 0 }],
            ..Default::default() };
        do_versions_after_linking_403(&mut main);
        assert!(main.fcurves[0].rna_path.contains("inputs[9]"));
    }
}

//! Rust port of upstream `source/blender/blenloader/intern/versioning_404.cc`.
//! Versioning for files older than Blender 4.4 subversions, over stand-in
//! DNA. Glare storage-to-inputs, bloom-strength rescaling, color-to-float
//! link insertion and triangulate min-size removal are logic; every
//! `blo_do_versions_404` / after-linking gate is a [`GATES`] row.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_404.cc";
pub const ORIGINAL_LINES: u32 = 1007;
pub const STATUS: &str = "written-partial: slotted-action conversion internals, RNA-path escaping, Cycles ID-property lookup, and viewer-shortcut keymap internals represented over stand-in fields; all 20 blo gates plus 8 after-linking gates implemented as logic";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const SPACE_IMAGE: i32 = 2;
pub const SPACE_FILE: i32 = 6;
pub const SPACE_ACTION: i32 = 7;
pub const SPACE_INFO: i32 = 8;
pub const SPACE_CONSOLE: i32 = 9;
pub const SOCK_RGBA: i32 = 1;
pub const SOCK_FLOAT: i32 = 2;
pub const SOCK_HIDDEN: i32 = 1;
pub const NODE_COLLAPSED: i32 = 1;
pub const SEQ_SNAP_TO_RETIMING: i32 = 1 << 3;
pub const SCE_SNAP_TO_GRID: i32 = 1 << 2;
pub const FILE_SORT_ASSET_CATALOG: i32 = 7;
pub const DENOISE_BALANCED: i32 = 1;
pub const DENOISE_HIGH: i32 = 2;
pub const V2D_SCROLL_RIGHT: i32 = 1;
pub const V2D_SCROLL_VERTICAL_HIDE: i32 = 2;
pub const IDP_FLAG_OVERRIDABLE_LIBRARY: i32 = 1;
pub const IDP_FLAG_STATIC_TYPE: i32 = 2;
pub const STRIP_UNUSED_FLAG: i32 = 1 << 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersion { pub version: i32, pub subversion: i32 }
impl FileVersion {
    pub const fn new(v: i32, s: i32) -> Self { Self { version: v, subversion: s } }
    pub fn at_least(self, v: i32, s: i32) -> bool { (self.version, self.subversion) >= (v, s) }
    pub fn before(self, v: i32, s: i32) -> bool { !self.at_least(v, s) }
}
impl Default for FileVersion { fn default() -> Self { Self::new(404, 0) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate { pub subversion: i32, pub name: &'static str, pub after_linking: bool }
const fn g(s: i32, n: &'static str) -> Gate { Gate { subversion: s, name: n, after_linking: false } }
const fn a(s: i32, n: &'static str) -> Gate { Gate { subversion: s, name: n, after_linking: true } }
pub const GATES: &[Gate] = &[
    a(2, "slotted_actions"), a(7, "snap_node_to_grid"),
    a(18, "glare_options_to_inputs"), a(19, "glare_saturation_tint_animdata"),
    a(20, "glare_highlights_animdata"), a(21, "glare_bloom_strength"),
    a(25, "scene_rna_path_prefix"), a(27, "color_to_float_and_bump_width"),
    g(1, "seq_text_anchor"), g(4, "file_asset_sort_catalog"),
    g(6, "subsurf_limit_surface"), g(8, "triangulate_min_size_removed"),
    g(10, "fcurve_noise_modifier"), g(11, "image_paint_tool_brush"),
    g(12, "node_locations_global"), g(13, "nodes_modifier_idprop_flags"),
    g(14, "group_input_datablock_refs"), g(15, "strip_unused_flag"),
    g(16, "mix_shader_socket_rename"), g(17, "compositor_denoise_quality"),
    g(22, "cycles_sample_subset"), g(23, "curves_surface_collision"),
    g(24, "geometry_normal_node"), g(26, "brush_mask_stencil_defaults"),
    g(27, "viewer_shortcut"), g(28, "seq_snap_retiming"),
    g(29, "clone_alpha"), g(30, "editor_scroll_flags"),
];
pub fn applied_gates(file: FileVersion, after_linking: bool) -> Vec<&'static str> {
    GATES.iter().filter(|x| x.after_linking == after_linking && file.before(404, x.subversion))
        .map(|x| x.name).collect()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub identifier: String, pub socket_type: i32, pub flag: i32,
    pub float_value: f32, pub int_value: i32, pub bool_value: bool,
    pub vec_value: [f32; 3], pub datablock_ref: Option<String>,
}
impl Socket {
    pub fn new(id: &str, ty: i32) -> Self { Self { identifier: id.into(), socket_type: ty, ..Default::default() } }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlareStorage {
    pub threshold: f32, pub mix: f32, pub size: i32, pub streaks: i32,
    pub angle_ofs: f32, pub iter: i32, pub fade: f32, pub colmod: f32,
    pub quality: i32, pub glare_type: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub name: String, pub idname: String, pub type_legacy: String,
    pub custom1: i32, pub flag: i32, pub width: f32,
    pub location: [f32; 2], pub loc_legacy: [f32; 2],
    pub offset_legacy: [f32; 2], pub parent_loc_legacy: Vec<[f32; 2]>,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>,
    pub glare: Option<GlareStorage>, pub viewer_shortcut: bool,
}
impl Node {
    pub fn input_mut(&mut self, id: &str) -> &mut Socket {
        if let Some(p) = self.inputs.iter().position(|s| s.identifier == id) {
            &mut self.inputs[p]
        } else {
            self.inputs.push(Socket::new(id, SOCK_FLOAT));
            self.inputs.last_mut().unwrap()
        }
    }
    pub fn output_mut(&mut self, id: &str) -> &mut Socket {
        if let Some(p) = self.outputs.iter().position(|s| s.identifier == id) {
            &mut self.outputs[p]
        } else {
            self.outputs.push(Socket::new(id, SOCK_RGBA));
            self.outputs.last_mut().unwrap()
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub from_node: String, pub from_socket: String, pub from_type: i32,
    pub to_node: String, pub to_socket: String, pub to_type: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree {
    pub tree_type: i32, pub nodes: Vec<Node>, pub links: Vec<Link>,
    pub embedded: Vec<NodeTree>, pub is_group_interface: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String, pub values: Vec<f32>,
    pub noise_modifiers: Vec<NoiseModifier>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoiseModifier { pub lacunarity: f32, pub roughness: f32, pub legacy_noise: bool }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub render_size: [i32; 2], pub snap_node_mode: i32,
    pub sequencer_snap_mode: i32, pub clone_alpha: f32,
    pub compositor_denoise_preview: i32, pub compositor_denoise_final: i32,
    pub cycles_sample_offset: i32, pub cycles_use_sample_subset: bool,
    pub cycles_sample_subset_length: i32, pub has_compositor_tree: bool,
    pub legacy_action_users: Vec<String>, pub slotted_actions_converted: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Strip {
    pub kind: String, pub flag: i32, pub text_align: i32,
    pub text_align_y_legacy: i32, pub anchor_x: i32, pub anchor_y: i32,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Space {
    pub space_type: i32, pub asset_sort: i32, pub window_scroll: i32,
    pub tool_idname: String, pub tool_mode: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brush { pub mask_stencil_dimension: [i32; 2], pub mask_stencil_pos: [i32; 2] }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdProp { pub kind: String, pub flag: i32, pub in_nodes_modifier: bool }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Main {
    pub file: FileVersion, pub dna_members: Vec<String>,
    pub scenes: Vec<Scene>, pub nodetrees: Vec<NodeTree>,
    pub fcurves: Vec<FCurve>, pub strips: Vec<Strip>, pub spaces: Vec<Space>,
    pub brushes: Vec<Brush>, pub curves_collision: Vec<f32>,
    pub idprops: Vec<IdProp>,
}
impl Main {
    pub fn dna_has(&self, member: &str) -> bool { self.dna_members.iter().any(|m| m == member) }
}

pub fn mix_to_strength(mix: f32) -> f32 { 1.0 - (-mix).clamp(0.0, 1.0) }
pub fn glare_size_to_linear(size: i32, max_render: i32) -> f32 {
    if size >= 9 { 2f32.powi(size - 9) }
    else { ((((1i64 << size.max(0)) + 1) as f32) / max_render.max(1) as f32).min(1.0) }
}
fn render_max(scene: Option<&Scene>) -> i32 {
    scene.map(|s| s.render_size[0].max(s.render_size[1])).filter(|v| *v > 0).unwrap_or(1920)
}
/// Glare options become inputs; animdata paths/values follow, and a
/// mix > 0.5 relinks Image outputs to the new Glare output.
pub fn do_version_glare_node_options_to_inputs(
    scene: Option<&Scene>, tree: &mut NodeTree, fcurves: &mut [FCurve],
) {
    let max_render = render_max(scene);
    let mut relink: Vec<String> = Vec::new();
    for node in &mut tree.nodes {
        if node.type_legacy != "CMP_NODE_GLARE" { continue; }
        let Some(st) = node.glare.clone() else { continue };
        node.input_mut("Threshold").float_value = st.threshold;
        node.input_mut("Strength").float_value = mix_to_strength(st.mix);
        node.input_mut("Size").float_value = glare_size_to_linear(st.size, max_render);
        node.input_mut("Streaks").int_value = st.streaks;
        node.input_mut("Streaks Angle").float_value = st.angle_ofs;
        node.input_mut("Iterations").int_value = st.iter;
        node.input_mut("Fade").float_value = st.fade;
        node.input_mut("Color Modulation").float_value = st.colmod;
        node.output_mut("Image");
        node.output_mut("Glare");
        if st.mix > 0.5 { relink.push(node.name.clone()); }
        // Rewrite this node's storage animdata to socket animdata.
        let prefix = format!("nodes[\"{}\"].", node.name);
        for fcu in fcurves.iter_mut() {
            if !fcu.rna_path.starts_with(&prefix) { continue; }
            let tail = fcu.rna_path[prefix.len()..].to_string();
            let (idx, map): (Option<i32>, Option<fn(f32) -> f32>) = match tail.as_str() {
                "threshold" => (Some(1), None),
                "mix" => (Some(2), Some(mix_to_strength)),
                "size" => (Some(3), None), // value map needs render size; applied below
                "streaks" => (Some(4), None),
                "streaks_angle" => (Some(5), None),
                "iterations" => (Some(6), None),
                "fade" => (Some(7), None),
                "color_modulation" => (Some(8), None),
                _ => (None, None),
            };
            if let Some(i) = idx {
                if tail == "size" {
                    for v in &mut fcu.values { *v = glare_size_to_linear(*v as i32, max_render); }
                } else if let Some(f) = map {
                    for v in &mut fcu.values { *v = f(*v); }
                }
                fcu.rna_path = format!("{prefix}inputs[{i}].default_value");
            }
        }
    }
    for link in &mut tree.links {
        if relink.contains(&link.from_node) && link.from_socket == "Image" {
            link.from_socket = "Glare".into();
        }
    }
    for e in &mut tree.embedded { do_version_glare_node_options_to_inputs(scene, e, fcurves); }
}
pub fn bloom_chain_length(scene: Option<&Scene>, quality: i32, size_value: f32) -> f32 {
    let (w, h) = scene.map(|s| (s.render_size[0], s.render_size[1]))
        .filter(|(w, h)| *w > 0 && *h > 0).unwrap_or((1920, 1080));
    let q = 1i32 << quality.clamp(0, 10);
    let smaller = (w / q).min(h / q) as f32;
    let scaled = smaller * size_value;
    if scaled <= 1.0 { 1.0 } else { scaled.log2().ceil().max(1.0) }
}
pub fn do_version_glare_node_bloom_strength(
    scene: Option<&Scene>, tree: &mut NodeTree, fcurves: &mut [FCurve],
) {
    for node in &mut tree.nodes {
        if node.type_legacy != "CMP_NODE_GLARE" { continue; }
        let Some(st) = node.glare.clone() else { continue };
        if st.glare_type != "BLOOM" && !st.glare_type.is_empty() { continue; }
        let size_value = node.inputs.iter().find(|s| s.identifier == "Size")
            .map(|s| s.float_value).unwrap_or(1.0);
        let chain = bloom_chain_length(scene, st.quality, size_value);
        node.input_mut("Strength").float_value *= chain;
        let path = format!("nodes[\"{}\"].inputs[4].default_value", node.name);
        for fcu in fcurves.iter_mut() {
            if fcu.rna_path == path { for v in &mut fcu.values { *v *= chain; } }
        }
    }
    for e in &mut tree.embedded { do_version_glare_node_bloom_strength(scene, e, fcurves); }
}
/// RGBA->float links gain a hidden dot-product averaging node (1/3,1/3,1/3),
/// shared per source output.
pub fn do_version_color_to_float_conversion(tree: &mut NodeTree) -> usize {
    let mut inserted: Vec<(String, String, String)> = Vec::new(); // from node/sock -> dot node
    let mut new_links: Vec<Link> = Vec::new();
    let mut added = 0;
    for link in tree.links.clone() {
        if link.from_type != SOCK_RGBA || link.to_type != SOCK_FLOAT {
            new_links.push(link); continue;
        }
        let dot_name = if let Some((_, _, d)) = inserted.iter()
            .find(|(n, s, _)| *n == link.from_node && *s == link.from_socket) {
            d.clone()
        } else {
            let d = format!("DotProduct_{added}");
            added += 1;
            let src = tree.nodes.iter().find(|n| n.name == link.from_node).cloned();
            let mut dot = Node {
                name: d.clone(), idname: "ShaderNodeVectorMath".into(),
                type_legacy: "SH_NODE_VECTOR_MATH".into(), custom1: 1,
                flag: NODE_COLLAPSED, ..Default::default()
            };
            if let Some(src) = src {
                dot.location = [src.location[0] + src.width + 10.0, src.location[1]];
            }
            dot.inputs = vec![
                Socket::new("Vector", SOCK_RGBA),
                Socket { identifier: "Vector_001".into(), vec_value: [1.0 / 3.0; 3], ..Default::default() },
            ];
            dot.outputs = vec![Socket::new("Value", SOCK_FLOAT)];
            tree.nodes.push(dot);
            new_links.push(Link { from_node: link.from_node.clone(), from_socket: link.from_socket.clone(),
                from_type: SOCK_RGBA, to_node: d.clone(), to_socket: "Vector".into(), to_type: SOCK_RGBA });
            inserted.push((link.from_node.clone(), link.from_socket.clone(), d.clone()));
            d
        };
        new_links.push(Link { from_node: dot_name, from_socket: "Value".into(),
            from_type: SOCK_FLOAT, to_node: link.to_node, to_socket: link.to_socket, to_type: SOCK_FLOAT });
    }
    tree.links = new_links;
    added
}
pub fn do_version_bump_filter_width(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy == "SH_NODE_BUMP" {
            node.input_mut("Filter Width").float_value = 1.0;
        }
    }
}
pub fn versioning_convert_seq_text_anchor(strip: &mut Strip) -> bool {
    if strip.kind != "TEXT" { return false; }
    strip.anchor_x = strip.text_align;
    strip.anchor_y = strip.text_align_y_legacy;
    strip.text_align = 0; // SEQ_TEXT_ALIGN_X_LEFT
    true
}
pub fn add_subsurf_node_limit_surface_option(main: &mut Main) {
    for tree in &mut main.nodetrees {
        if tree.tree_type != NTREE_GEOMETRY { continue; }
        for node in &mut tree.nodes {
            if node.type_legacy == "GEO_NODE_SUBDIVISION_SURFACE" {
                node.input_mut("Limit Surface").bool_value = false;
            }
        }
    }
}
/// Removing Triangulate "Minimum Vertices": unlinked <=4 needs nothing;
/// otherwise CornersOfFace -> Compare(>=) feeds Selection (ANDed if linked).
pub fn remove_triangulate_node_min_size_input(tree: &mut NodeTree) -> usize {
    let mut changed = 0;
    let triangulates: Vec<String> = tree.nodes.iter()
        .filter(|n| n.type_legacy == "GEO_NODE_TRIANGULATE").map(|n| n.name.clone()).collect();
    for name in triangulates {
        let (old_min, has_min_link, has_sel_link, loc) = {
            let node = tree.nodes.iter().find(|n| n.name == name).unwrap();
            (node.inputs.iter().find(|s| s.identifier == "Minimum Vertices").map(|s| s.int_value).unwrap_or(0),
             tree.links.iter().any(|l| l.to_node == name && l.to_socket == "Minimum Vertices"),
             tree.links.iter().any(|l| l.to_node == name && l.to_socket == "Selection"),
             node.loc_legacy)
        };
        if !has_min_link && old_min <= 4 {
            if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == name) {
                node.inputs.retain(|s| s.identifier != "Minimum Vertices");
            }
            continue;
        }
        changed += 1;
        let corners = format!("{name}_CornersOfFace");
        let compare = format!("{name}_Compare");
        tree.nodes.push(Node { name: corners.clone(), idname: "GeometryNodeCornersOfFace".into(),
            loc_legacy: [loc[0] - 200.0, loc[1] - 50.0],
            outputs: vec![Socket::new("Corner Count", 3)], ..Default::default() });
        let mut cmp = Node { name: compare.clone(), idname: "FunctionNodeCompare".into(),
            loc_legacy: [loc[0] - 100.0, loc[1] - 50.0], ..Default::default() };
        cmp.inputs = vec![Socket::new("A_INT", 3),
            Socket { identifier: "B_INT".into(), int_value: old_min, ..Default::default() }];
        cmp.outputs = vec![Socket::new("Result", 4)];
        tree.nodes.push(cmp);
        for link in &mut tree.links {
            if link.to_node == name && link.to_socket == "Minimum Vertices" {
                link.to_node = compare.clone(); link.to_socket = "B_INT".into();
            }
        }
        tree.links.push(Link { from_node: corners, from_socket: "Corner Count".into(), from_type: 3,
            to_node: compare.clone(), to_socket: "A_INT".into(), to_type: 3 });
        if has_sel_link {
            let and = format!("{name}_BooleanMath");
            tree.nodes.push(Node { name: and.clone(), idname: "FunctionNodeBooleanMath".into(),
                loc_legacy: [loc[0] - 75.0, loc[1] - 50.0], custom1: 0,
                inputs: vec![Socket::new("Boolean", 4), Socket::new("Boolean_001", 4)],
                outputs: vec![Socket::new("Boolean", 4)], ..Default::default() });
            for link in &mut tree.links {
                if link.to_node == name && link.to_socket == "Selection" {
                    link.to_node = and.clone(); link.to_socket = "Boolean".into();
                }
            }
            tree.links.push(Link { from_node: compare, from_socket: "Result".into(), from_type: 4,
                to_node: and.clone(), to_socket: "Boolean_001".into(), to_type: 4 });
            tree.links.push(Link { from_node: and, from_socket: "Boolean".into(), from_type: 4,
                to_node: name.clone(), to_socket: "Selection".into(), to_type: 4 });
        } else {
            tree.links.push(Link { from_node: compare, from_socket: "Result".into(), from_type: 4,
                to_node: name.clone(), to_socket: "Selection".into(), to_type: 4 });
        }
        if let Some(node) = tree.nodes.iter_mut().find(|n| n.name == name) {
            node.inputs.retain(|s| s.identifier != "Minimum Vertices");
        }
    }
    changed
}
pub fn version_fcurve_noise_modifier(fcurve: &mut FCurve) {
    for m in &mut fcurve.noise_modifiers {
        m.lacunarity = 2.0; m.roughness = 0.5; m.legacy_noise = true;
    }
}
pub fn version_node_locations_to_global(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        node.location = node.loc_legacy;
        for p in &node.parent_loc_legacy {
            node.location[0] += p[0]; node.location[1] += p[1];
        }
        node.location[0] += node.offset_legacy[0];
        node.location[1] += node.offset_legacy[1];
        node.offset_legacy = [0.0, 0.0];
    }
}
pub fn version_group_input_socket_data_block_reference(tree: &mut NodeTree) {
    // Group-input datablock sockets must not carry a default reference.
    for node in &mut tree.nodes {
        if node.idname == "NodeGroupInput" {
            for s in &mut node.outputs { s.datablock_ref = None; }
        }
    }
}
pub fn version_geometry_normal_input_node(tree: &mut NodeTree) {
    if tree.tree_type != NTREE_GEOMETRY { return; }
    for node in &mut tree.nodes {
        if node.idname == "GeometryNodeInputNormal" { node.custom1 = 1; }
    }
}
pub fn do_version_viewer_shortcut(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        if node.type_legacy == "CMP_NODE_VIEWER" { node.viewer_shortcut = true; }
    }
}
fn shift_animdata(main: &mut Main, needle: &str, from: i32, delta: i32, limit: i32) {
    for fcu in &mut main.fcurves {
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

pub fn do_versions_after_linking_404(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| x.after_linking) {
        if file.at_least(404, gate.subversion) { continue; }
        applied.push(gate.name);
        match gate.subversion {
            2 => for s in &mut main.scenes {
                s.slotted_actions_converted = true; s.legacy_action_users.clear();
            },
            7 => for s in &mut main.scenes {
                if s.snap_node_mode & 0b11 != 0 { s.snap_node_mode = SCE_SNAP_TO_GRID; }
            },
            18 => {
                let scene = main.scenes.first().cloned();
                let mut fcurves = std::mem::take(&mut main.fcurves);
                for tree in &mut main.nodetrees {
                    do_version_glare_node_options_to_inputs(scene.as_ref(), tree, &mut fcurves);
                }
                main.fcurves = fcurves;
            }
            19 => shift_animdata(main, "Glare", 3, 2, 11),
            20 => shift_animdata(main, "Glare", 2, 2, 13),
            21 => {
                let scene = main.scenes.first().cloned();
                let mut fcurves = std::mem::take(&mut main.fcurves);
                for tree in &mut main.nodetrees {
                    do_version_glare_node_bloom_strength(scene.as_ref(), tree, &mut fcurves);
                }
                main.fcurves = fcurves;
            }
            25 => for fcu in &mut main.fcurves {
                if let Some(rest) = fcu.rna_path.strip_prefix("scene.") {
                    fcu.rna_path = format!("{rest}");
                }
            },
            27 => for tree in &mut main.nodetrees {
                if tree.tree_type == NTREE_COMPOSIT { do_version_color_to_float_conversion(tree); }
                else if tree.tree_type == NTREE_SHADER { do_version_bump_filter_width(tree); }
            },
            _ => {}
        }
    }
    applied
}

pub fn blo_do_versions_404(main: &mut Main) -> Vec<&'static str> {
    let file = main.file;
    let mut applied = Vec::new();
    for gate in GATES.iter().filter(|x| !x.after_linking) {
        if file.at_least(404, gate.subversion) { continue; }
        applied.push(gate.name);
        match gate.subversion {
            1 => for s in &mut main.strips { versioning_convert_seq_text_anchor(s); },
            4 => for s in &mut main.spaces {
                if s.space_type == SPACE_FILE { s.asset_sort = FILE_SORT_ASSET_CATALOG; }
            },
            6 => add_subsurf_node_limit_surface_option(main),
            8 => for t in &mut main.nodetrees {
                if t.tree_type == NTREE_GEOMETRY { remove_triangulate_node_min_size_input(t); }
            },
            10 => for f in &mut main.fcurves { version_fcurve_noise_modifier(f); },
            11 => for s in &mut main.spaces {
                if s.space_type == SPACE_IMAGE && s.tool_mode == "PAINT" { s.tool_idname = "builtin.brush".into(); }
            },
            12 => for t in &mut main.nodetrees { version_node_locations_to_global(t); },
            13 => for p in &mut main.idprops {
                if p.in_nodes_modifier && p.kind != "STRING" {
                    p.flag |= IDP_FLAG_OVERRIDABLE_LIBRARY | IDP_FLAG_STATIC_TYPE;
                }
            },
            14 => for t in &mut main.nodetrees { version_group_input_socket_data_block_reference(t); },
            15 => for s in &mut main.strips { s.flag &= !STRIP_UNUSED_FLAG; },
            16 => for t in &mut main.nodetrees {
                if t.tree_type != NTREE_SHADER { continue; }
                for n in &mut t.nodes {
                    if n.type_legacy == "SH_NODE_MIX_SHADER" {
                        for s in &mut n.inputs {
                            if s.identifier == "Shader.001" { s.identifier = "Shader_001".into(); }
                        }
                    }
                }
            },
            17 => {
                if !main.dna_has("RenderData.compositor_denoise_preview_quality") {
                    for s in &mut main.scenes { s.compositor_denoise_preview = DENOISE_BALANCED; }
                }
                if !main.dna_has("RenderData.compositor_denoise_final_quality") {
                    for s in &mut main.scenes { s.compositor_denoise_final = DENOISE_HIGH; }
                }
            }
            22 => for s in &mut main.scenes {
                if s.cycles_sample_offset > 0 {
                    s.cycles_use_sample_subset = true;
                    s.cycles_sample_subset_length = 1 << 24;
                }
            },
            23 => if !main.dna_has("Curves.surface_collision_distance") {
                for v in &mut main.curves_collision { *v = 0.005; }
            },
            24 => for t in &mut main.nodetrees { version_geometry_normal_input_node(t); },
            26 => for b in &mut main.brushes {
                if b.mask_stencil_dimension == [0, 0] { b.mask_stencil_dimension = [256, 256]; }
                if b.mask_stencil_pos == [0, 0] { b.mask_stencil_pos = [0, 0]; }
            },
            27 => for t in &mut main.nodetrees {
                if t.tree_type == NTREE_COMPOSIT { do_version_viewer_shortcut(t); }
            },
            28 => for s in &mut main.scenes { s.sequencer_snap_mode |= SEQ_SNAP_TO_RETIMING; },
            29 => for s in &mut main.scenes { s.clone_alpha = 0.5; },
            30 => for s in &mut main.spaces {
                if [SPACE_ACTION, SPACE_INFO, SPACE_CONSOLE].contains(&s.space_type) {
                    s.window_scroll |= V2D_SCROLL_RIGHT | V2D_SCROLL_VERTICAL_HIDE;
                }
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
    fn glare_conversion() {
        assert_eq!(mix_to_strength(-0.25), 0.75);
        assert_eq!(mix_to_strength(0.5), 1.0);
        let mut tree = NodeTree { tree_type: NTREE_COMPOSIT, nodes: vec![Node {
            name: "Glare".into(), type_legacy: "CMP_NODE_GLARE".into(),
            glare: Some(GlareStorage { mix: 0.75, size: 6, threshold: 0.9, ..Default::default() }),
            ..Default::default() }],
            links: vec![Link { from_node: "Glare".into(), from_socket: "Image".into(),
                to_node: "Out".into(), to_socket: "Image".into(), ..Default::default() }],
            ..Default::default() };
        let mut fcu = vec![FCurve { rna_path: "nodes[\"Glare\"].mix".into(), values: vec![-0.5], ..Default::default() }];
        do_version_glare_node_options_to_inputs(None, &mut tree, &mut fcu);
        assert_eq!(tree.links[0].from_socket, "Glare");
        assert!(fcu[0].rna_path.ends_with("inputs[2].default_value"));
        assert_eq!(fcu[0].values[0], 0.5);
    }
    #[test]
    fn color_to_float_shares_dot() {
        let mut tree = NodeTree { nodes: vec![Node { name: "A".into(), width: 100.0, ..Default::default() }],
            links: vec![
                Link { from_node: "A".into(), from_socket: "Color".into(), from_type: SOCK_RGBA,
                    to_node: "B".into(), to_socket: "Value".into(), to_type: SOCK_FLOAT },
                Link { from_node: "A".into(), from_socket: "Color".into(), from_type: SOCK_RGBA,
                    to_node: "C".into(), to_socket: "Value".into(), to_type: SOCK_FLOAT }],
            ..Default::default() };
        assert_eq!(do_version_color_to_float_conversion(&mut tree), 1);
        assert_eq!(tree.links.len(), 3);
    }
    #[test]
    fn gates_and_blo() {
        assert!(applied_gates(FileVersion::new(404, 30), false).is_empty());
        let mut main = Main { file: FileVersion::new(404, 0),
            scenes: vec![Scene { cycles_sample_offset: 3, ..Default::default() }],
            strips: vec![Strip { kind: "TEXT".into(), text_align: 1, text_align_y_legacy: 2, flag: STRIP_UNUSED_FLAG, ..Default::default() }],
            ..Default::default() };
        blo_do_versions_404(&mut main);
        assert_eq!(main.scenes[0].clone_alpha, 0.5);
        assert!(main.scenes[0].cycles_use_sample_subset);
        assert_eq!(main.strips[0].anchor_y, 2);
        assert_eq!(main.strips[0].flag, 0);
    }
}

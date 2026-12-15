//! Rust port of upstream `source/blender/blenloader/intern/versioning_501.cc`.
//!
//! Versioning for files older than Blender 5.1 subversions, over stand-in
//! DNA: Mix-node alpha preservation graph rewrites, node-tool operator
//! idnames, render-pass renames, light "Use Nodes" removal, brush stroke
//! method conversion and assorted default/flag migrations.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_501.cc";
pub const ORIGINAL_LINES: u32 = 930;
pub const STATUS: &str =
    "written-partial: grease-pencil material stroke/fill attribute conversion and mesh customdata-to-storage internals omitted; represented as recorded operations/flags";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const SOCK_RGBA: i32 = 7;
pub const MA_RAMP_BLEND: i32 = 0;
pub const NODE_MUTED: i32 = 1 << 2;
pub const NODE_DO_OUTPUT: i32 = 1 << 3;
pub const NTREE_VIEWER_BORDER: i32 = 1 << 4;
pub const CMP_NODE_COMBSEP_COLOR_RGB: i32 = 0;
pub const NODE_COMBSEP_COLOR_RGB: i32 = 0;
pub const CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA: i32 = 0;
pub const GEO_NODE_REALIZE_TO_POINT_DOMAIN: i32 = 1 << 0;
pub const POSE_SELECTED_ROOT: i32 = 1 << 8;
pub const POSE_SELECTED_TIP: i32 = 1 << 9;
pub const GP_MATERIAL_STROKE_SHOW: i32 = 1 << 0;
pub const GP_MATERIAL_FILL_SHOW: i32 = 1 << 1;
pub const GP_BRUSH_USE_STROKE: i32 = 1 << 0;
pub const GP_BRUSH_USE_FILL: i32 = 1 << 1;
pub const SEQ_SNAP_TO_FRAME_RANGE_OLD: i32 = 1 << 8;
pub const SEQ_SNAP_TO_FRAME_RANGE: i32 = 1 << 9;
pub const SCE_SNAP_TO_GEOM: i32 = 1 << 6;
/// eBrushStrokeMethod values (order as used by the conversion).
pub const BRUSH_STROKE_DOTS: i32 = 0;
pub const BRUSH_STROKE_DRAG_DOT: i32 = 1;
pub const BRUSH_STROKE_SPACE: i32 = 2;
pub const BRUSH_STROKE_AIRBRUSH: i32 = 3;
pub const BRUSH_STROKE_ANCHORED: i32 = 4;
pub const BRUSH_STROKE_LINE: i32 = 5;
pub const BRUSH_STROKE_CURVE: i32 = 6;
pub const BRUSH_AIRBRUSH_OLD: i32 = 1 << 0;
pub const BRUSH_UNUSED_2: i32 = 1 << 1;
pub const BRUSH_UNUSED_3: i32 = 1 << 2;
pub const BRUSH_UNUSED_4: i32 = 1 << 3;
pub const BRUSH_UNUSED_5: i32 = 1 << 4;
pub const BRUSH_UNUSED_6: i32 = 1 << 5;

#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    Menu(i32),
    Color([f32; 4]),
    Font(Option<String>),
    None,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub value: SocketValue,
}
impl Default for SocketValue {
    fn default() -> Self {
        SocketValue::None
    }
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub name: String,
    pub idname: String,
    pub type_legacy: String,
    pub flag: i32,
    pub custom1: i32,
    pub parent: Option<String>,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub has_storage: bool,
    /// NodeShaderMix storage stand-in.
    pub mix_data_type: i32,
    pub mix_blend_type: i32,
    /// CombSepColor storage mode stand-in.
    pub storage_mode: i32,
    /// StringToCurves storage stand-in: overflow, align_x, align_y, pivot.
    pub string_storage: Option<[i32; 4]>,
    pub id_name: Option<String>,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeLink {
    pub from_node: usize,
    pub from_socket: String,
    pub to_node: usize,
    pub to_socket: String,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub name: String,
    pub tree_type: i32,
    pub flag: i32,
    pub nodes: Vec<BNode>,
    pub links: Vec<BNodeLink>,
    pub active_viewer_key: i32,
    pub has_geometry_traits: bool,
    pub node_tool_idname: Option<String>,
    pub has_asset_data: bool,
    pub asset_node_tool_idname: Option<String>,
    pub legacy_socket_storage_freed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub active_uv_layer: Option<String>,
    pub render_uv_layer: Option<String>,
    pub active_uv_map_attribute: Option<String>,
    pub default_uv_map_attribute: Option<String>,
    pub customdata_converted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub flag: i32,
    pub children: Vec<Strip>,
}
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub custom_constant_rate_factor: i32,
    pub strips: Vec<Strip>,
    pub has_toolsettings: bool,
    pub anim_mirror_object: Option<String>,
    pub anim_relative_object: Option<String>,
    pub anim_mirror_bone: String,
    pub sequencer_snap_mode: i32,
    pub eevee_direct_light_intensity: f32,
    pub eevee_indirect_light_intensity: f32,
    pub snap_mode_tools: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Brush {
    pub flag: i32,
    pub stroke_method: i32,
    pub has_gpencil_settings: bool,
    pub gp_flag2: i32,
    pub gp_material_index: Option<usize>,
}
#[derive(Debug, Clone, Default)]
pub struct GpMaterial {
    pub flag: i32,
    pub stroke_rgba: [f32; 4],
    pub fill_rgba: [f32; 4],
}
#[derive(Debug, Clone, Default)]
pub struct Light {
    pub use_nodes: bool,
    pub tree: Option<usize>,
}
#[derive(Debug, Clone, Default)]
pub struct PoseBone {
    pub flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Object {
    pub pose_bones: Vec<PoseBone>,
    pub has_pose: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Space {
    pub space_type: String,
    pub tree_index: Option<usize>,
    pub treepath_parent_key: Option<i32>,
    pub uv_opacity: f32,
    pub uv_edge_opacity: f32,
}
#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub spaces: Vec<Space>,
}

#[derive(Debug, Default)]
pub struct FileData {
    pub reports: Vec<String>,
    pub gp_attributes_converted: bool,
}
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub node_trees: Vec<BNodeTree>,
    pub meshes: Vec<Mesh>,
    pub scenes: Vec<Scene>,
    pub brushes: Vec<Brush>,
    pub gp_materials: Vec<GpMaterial>,
    pub lights: Vec<Light>,
    pub objects: Vec<Object>,
    pub screens: Vec<Screen>,
    pub xr_view_scale: Vec<f32>,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
}

fn socket(name: &str, socket_type: &str, value: SocketValue) -> BNodeSocket {
    BNodeSocket {
        name: name.into(),
        identifier: name.into(),
        socket_type: socket_type.into(),
        value,
    }
}

fn add_node(tree: &mut BNodeTree, node: BNode) -> usize {
    tree.nodes.push(node);
    tree.nodes.len() - 1
}

fn link(tree: &mut BNodeTree, from: usize, from_socket: &str, to: usize, to_socket: &str) {
    tree.links.push(BNodeLink {
        from_node: from,
        from_socket: from_socket.into(),
        to_node: to,
        to_socket: to_socket.into(),
    });
}

fn input_value(node: &BNode, identifier: &str) -> SocketValue {
    node.inputs
        .iter()
        .find(|s| s.identifier == identifier)
        .map(|s| s.value.clone())
        .unwrap_or_default()
}

/// Shared precondition of both Mix-mode rewrites.
fn mix_node_applies(node: &BNode) -> bool {
    node.has_storage && node.mix_data_type == SOCK_RGBA && node.mix_blend_type == MA_RAMP_BLEND
}

/// `do_version_mix_node_mix_mode_compositor`: preserve the first input's
/// alpha through Separate Color + Set Alpha nodes.
pub fn do_version_mix_node_mix_mode_compositor(tree: &mut BNodeTree, node_index: usize) {
    if !mix_node_applies(&tree.nodes[node_index]) {
        return;
    }
    let node = tree.nodes[node_index].clone();
    let first_link = tree
        .links
        .iter()
        .find(|l| l.to_node == node_index && l.to_socket == "A_Color")
        .cloned();
    let muted = node.flag & NODE_MUTED;
    let separate = add_node(
        tree,
        BNode {
            idname: "CompositorNodeSeparateColor".into(),
            flag: muted,
            parent: node.parent.clone(),
            location: [node.location[0] - 10.0, node.location[1]],
            has_storage: true,
            storage_mode: CMP_NODE_COMBSEP_COLOR_RGB,
            inputs: vec![socket(
                "Image",
                "NodeSocketColor",
                input_value(&node, "A_Color"),
            )],
            outputs: vec![socket("Alpha", "NodeSocketFloat", SocketValue::Float(0.0))],
            ..Default::default()
        },
    );
    if let Some(first) = &first_link {
        link(tree, first.from_node, &first.from_socket, separate, "Image");
    }
    let set_alpha = add_node(
        tree,
        BNode {
            idname: "CompositorNodeSetAlpha".into(),
            flag: muted,
            parent: node.parent.clone(),
            location: [node.location[0] - 10.0, node.location[1]],
            has_storage: true,
            inputs: vec![
                socket("Image", "NodeSocketColor", SocketValue::None),
                socket("Alpha", "NodeSocketFloat", SocketValue::Float(0.0)),
                socket(
                    "Type",
                    "NodeSocketMenu",
                    SocketValue::Menu(CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA),
                ),
            ],
            outputs: vec![socket("Image", "NodeSocketColor", SocketValue::None)],
            ..Default::default()
        },
    );
    link(tree, node_index, "Result_Color", set_alpha, "Image");
    link(tree, separate, "Alpha", set_alpha, "Alpha");
    // Reroute downstream links through the Set Alpha output.
    let mut rerouted = Vec::new();
    tree.links.retain(|l| {
        if l.from_node == node_index && l.from_socket == "Result_Color" && l.to_node != set_alpha {
            rerouted.push(l.clone());
            false
        } else {
            true
        }
    });
    for old in rerouted {
        link(tree, set_alpha, "Image", old.to_node, &old.to_socket);
    }
}

/// `do_version_mix_node_mix_mode_geometry`: same alpha preservation via
/// separate/combine color node pairs.
pub fn do_version_mix_node_mix_mode_geometry(tree: &mut BNodeTree, node_index: usize) {
    if !mix_node_applies(&tree.nodes[node_index]) {
        return;
    }
    let node = tree.nodes[node_index].clone();
    let first_link = tree
        .links
        .iter()
        .find(|l| l.to_node == node_index && l.to_socket == "A_Color")
        .cloned();
    let make = |idname: &str, inputs: Vec<BNodeSocket>, outputs: Vec<BNodeSocket>| BNode {
        idname: idname.into(),
        parent: node.parent.clone(),
        location: [node.location[0] - 10.0, node.location[1]],
        has_storage: true,
        storage_mode: NODE_COMBSEP_COLOR_RGB,
        inputs,
        outputs,
        ..Default::default()
    };
    let separate_alpha = add_node(
        tree,
        make(
            "FunctionNodeSeparateColor",
            vec![socket(
                "Color",
                "NodeSocketColor",
                input_value(&node, "A_Color"),
            )],
            vec![socket("Alpha", "NodeSocketFloat", SocketValue::Float(0.0))],
        ),
    );
    if let Some(first) = &first_link {
        link(
            tree,
            first.from_node,
            &first.from_socket,
            separate_alpha,
            "Color",
        );
    }
    let separate_color = add_node(
        tree,
        make(
            "FunctionNodeSeparateColor",
            vec![socket("Color", "NodeSocketColor", SocketValue::None)],
            vec![
                socket("Red", "NodeSocketFloat", SocketValue::Float(0.0)),
                socket("Green", "NodeSocketFloat", SocketValue::Float(0.0)),
                socket("Blue", "NodeSocketFloat", SocketValue::Float(0.0)),
            ],
        ),
    );
    link(tree, node_index, "Result_Color", separate_color, "Color");
    let combine = add_node(
        tree,
        make(
            "FunctionNodeCombineColor",
            vec![
                socket("Red", "NodeSocketFloat", SocketValue::Float(0.0)),
                socket("Green", "NodeSocketFloat", SocketValue::Float(0.0)),
                socket("Blue", "NodeSocketFloat", SocketValue::Float(0.0)),
                socket("Alpha", "NodeSocketFloat", SocketValue::Float(0.0)),
            ],
            vec![socket("Color", "NodeSocketColor", SocketValue::None)],
        ),
    );
    for channel in ["Red", "Green", "Blue"] {
        link(tree, separate_color, channel, combine, channel);
    }
    link(tree, separate_alpha, "Alpha", combine, "Alpha");
    let mut rerouted = Vec::new();
    tree.links.retain(|l| {
        if l.from_node == node_index
            && l.from_socket == "Result_Color"
            && l.to_node != separate_color
        {
            rerouted.push(l.clone());
            false
        } else {
            true
        }
    });
    for old in rerouted {
        link(tree, combine, "Color", old.to_node, &old.to_socket);
    }
}

/// `init_node_tool_operator_idnames`.
pub fn init_node_tool_operator_idnames(bmain: &mut Main) {
    for tree in bmain.node_trees.iter_mut() {
        if tree.tree_type != NTREE_GEOMETRY || !tree.has_geometry_traits {
            continue;
        }
        if tree.node_tool_idname.is_some() {
            continue;
        }
        let mut name = String::from("geometry.");
        for c in tree.name.chars() {
            let c = c.to_ascii_lowercase();
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' {
                name.push(c);
            } else if !name.ends_with('_') {
                name.push('_');
            }
        }
        if tree.has_asset_data {
            tree.asset_node_tool_idname = Some(name.clone());
        }
        tree.node_tool_idname = Some(name);
    }
}

pub fn version_realize_instances_to_curve_domain(bmain: &mut Main) {
    for tree in bmain.node_trees.iter_mut() {
        if tree.tree_type != NTREE_GEOMETRY {
            continue;
        }
        for node in tree.nodes.iter_mut() {
            if node.type_legacy == "GEO_NODE_REALIZE_INSTANCES" {
                node.custom1 |= GEO_NODE_REALIZE_TO_POINT_DOMAIN;
            }
        }
    }
}

pub fn version_mesh_uv_map_strings(bmain: &mut Main) {
    for mesh in bmain.meshes.iter_mut() {
        if mesh.active_uv_map_attribute.is_none() {
            mesh.active_uv_map_attribute = mesh.active_uv_layer.clone();
        }
        if mesh.default_uv_map_attribute.is_none() {
            mesh.default_uv_map_attribute = mesh.render_uv_layer.clone();
        }
    }
}

fn foreach_strip(strips: &mut [Strip], f: &mut dyn FnMut(&mut Strip)) {
    for strip in strips.iter_mut() {
        f(strip);
        foreach_strip(&mut strip.children, f);
    }
}

pub fn version_clear_unused_strip_flags(bmain: &mut Main) {
    let unused = (1 << 3) | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 16) | (1 << 20);
    for scene in bmain.scenes.iter_mut() {
        foreach_strip(&mut scene.strips, &mut |strip| strip.flag &= !unused);
    }
}

/// `version_string_to_curves_node_inputs`.
pub fn version_string_to_curves_node_inputs(node: &mut BNode) {
    let Some(storage) = node.string_storage else {
        return;
    };
    let mut add = |node: &mut BNode, name: &str, ty: &str, value: SocketValue| {
        if !node.inputs.iter().any(|s| s.name == name) {
            node.inputs.push(socket(name, ty, value));
        }
    };
    if !node.inputs.iter().any(|s| s.name == "Font") {
        let font = node.id_name.take();
        add(node, "Font", "NodeSocketFont", SocketValue::Font(font));
    }
    add(node, "Overflow", "NodeSocketMenu", SocketValue::Menu(storage[0]));
    add(node, "Align X", "NodeSocketMenu", SocketValue::Menu(storage[1]));
    add(node, "Align Y", "NodeSocketMenu", SocketValue::Menu(storage[2]));
    add(
        node,
        "Pivot Point",
        "NodeSocketMenu",
        SocketValue::Menu(storage[3]),
    );
}

/// `legacy_pass_name_to_new_name`.
pub fn legacy_pass_name_to_new_name(name: &str) -> &str {
    match name {
        "DiffDir" => "Diffuse Direct",
        "DiffInd" => "Diffuse Indirect",
        "DiffCol" => "Diffuse Color",
        "GlossDir" => "Glossy Direct",
        "GlossInd" => "Glossy Indirect",
        "GlossCol" => "Glossy Color",
        "TransDir" => "Transmission Direct",
        "TransInd" => "Transmission Indirect",
        "TransCol" => "Transmission Color",
        "VolumeDir" => "Volume Direct",
        "VolumeInd" => "Volume Indirect",
        "VolumeCol" => "Volume Color",
        "AO" => "Ambient Occlusion",
        "Env" => "Environment",
        "IndexMA" => "Material Index",
        "IndexOB" => "Object Index",
        "GreasePencil" => "Grease Pencil",
        "Emit" => "Emission",
        "Z" => "Depth",
        "Speed" => "Vector",
        other => other,
    }
}

/// `do_version_light_remove_use_nodes`: a disabled light tree gets a new
/// active output fed by a white emission node.
pub fn do_version_light_remove_use_nodes(bmain: &mut Main, light_index: usize) {
    if bmain.lights[light_index].use_nodes {
        return;
    }
    let tree_index = match bmain.lights[light_index].tree {
        Some(index) => index,
        None => {
            bmain.node_trees.push(BNodeTree {
                name: "Light Node Tree Versioning".into(),
                tree_type: NTREE_SHADER,
                ..Default::default()
            });
            let index = bmain.node_trees.len() - 1;
            bmain.lights[light_index].tree = Some(index);
            index
        }
    };
    let tree = &mut bmain.node_trees[tree_index];
    let mut old_output = None;
    for (i, node) in tree.nodes.iter_mut().enumerate() {
        if node.idname == "ShaderNodeOutputLight" && node.flag & NODE_DO_OUTPUT != 0 {
            node.flag &= !NODE_DO_OUTPUT;
            old_output = Some(i);
        }
    }
    let emission_location = match old_output {
        Some(i) => {
            let old = &tree.nodes[i];
            [old.location[0] + 1.5 * old.width, old.location[1]]
        }
        None => [-200.0, 100.0],
    };
    let emission = add_node(
        tree,
        BNode {
            idname: "ShaderNodeEmission".into(),
            location: emission_location,
            width: 140.0,
            inputs: vec![
                socket(
                    "Color",
                    "NodeSocketColor",
                    SocketValue::Color([1.0, 1.0, 1.0, 1.0]),
                ),
                socket("Strength", "NodeSocketFloat", SocketValue::Float(1.0)),
            ],
            outputs: vec![socket("Emission", "NodeSocketShader", SocketValue::None)],
            ..Default::default()
        },
    );
    let new_output = add_node(
        tree,
        BNode {
            idname: "ShaderNodeOutputLight".into(),
            flag: NODE_DO_OUTPUT,
            location: [emission_location[0] + 2.0 * 140.0, emission_location[1]],
            inputs: vec![socket("Surface", "NodeSocketShader", SocketValue::None)],
            ..Default::default()
        },
    );
    link(tree, emission, "Emission", new_output, "Surface");
}

/// `do_version_render_layers_node_albedo_normal_swap`.
pub fn do_version_render_layers_node_albedo_normal_swap(node: &mut BNode) {
    let normal = node
        .outputs
        .iter()
        .position(|s| s.identifier == "Denoising Normal");
    let albedo = node
        .outputs
        .iter()
        .position(|s| s.identifier == "Denoising Albedo");
    if let (Some(n), Some(a)) = (normal, albedo) {
        node.outputs.swap(n, a);
    }
}

/// `free_compositor_forward_compatibility_storage`.
pub fn free_compositor_forward_compatibility_storage(node: &mut BNode) {
    const TYPES: &[&str] = &[
        "CMP_NODE_BOKEHIMAGE",
        "CMP_NODE_MASK",
        "CMP_NODE_ANTIALIASING",
        "CMP_NODE_VECBLUR",
        "CMP_NODE_CHROMA_MATTE",
        "CMP_NODE_COLOR_MATTE",
        "CMP_NODE_DIFF_MATTE",
        "CMP_NODE_LUMA_MATTE",
        "CMP_NODE_COLORCORRECTION",
        "CMP_NODE_MASK_BOX",
        "CMP_NODE_MASK_ELLIPSE",
        "CMP_NODE_SUNBEAMS_DEPRECATED",
        "CMP_NODE_DBLUR",
        "CMP_NODE_BILATERALBLUR",
        "CMP_NODE_CROP",
        "CMP_NODE_COLORBALANCE",
    ];
    if node.has_storage && TYPES.contains(&node.type_legacy.as_str()) {
        node.has_storage = false;
    }
}

/// `convert_brush_flags_to_type`: first matching legacy flag wins.
pub fn convert_brush_flags_to_type(brush: &mut Brush) {
    let table = [
        (BRUSH_AIRBRUSH_OLD, BRUSH_STROKE_AIRBRUSH),
        (BRUSH_UNUSED_2, BRUSH_STROKE_ANCHORED),
        (BRUSH_UNUSED_3, BRUSH_STROKE_SPACE),
        (BRUSH_UNUSED_4, BRUSH_STROKE_DRAG_DOT),
        (BRUSH_UNUSED_5, BRUSH_STROKE_LINE),
        (BRUSH_UNUSED_6, BRUSH_STROKE_CURVE),
    ];
    for (flag, method) in table {
        if brush.flag & flag != 0 {
            brush.flag &= !flag;
            brush.stroke_method = method;
            return;
        }
    }
    brush.stroke_method = BRUSH_STROKE_DOTS;
}

pub fn do_versions_after_linking_501(fd: &mut FileData, bmain: &mut Main) {
    if bmain.older_than(501, 0) {
        for screen in bmain.screens.iter() {
            for space in &screen.spaces {
                if space.space_type == "SPACE_NODE" {
                    if let (Some(tree), Some(key)) = (space.tree_index, space.treepath_parent_key)
                    {
                        if let Some(tree) = bmain.node_trees.get_mut(tree) {
                            tree.active_viewer_key = key;
                        }
                    }
                }
            }
        }
        version_clear_unused_strip_flags(bmain);
    }
    if bmain.older_than(501, 24) {
        fd.gp_attributes_converted = true;
        for brush in bmain.brushes.iter_mut() {
            if !brush.has_gpencil_settings {
                continue;
            }
            match brush
                .gp_material_index
                .and_then(|i| bmain.gp_materials.get(i))
            {
                Some(material) => {
                    let flag = material.flag;
                    if flag & GP_MATERIAL_STROKE_SHOW != 0 {
                        brush.gp_flag2 |= GP_BRUSH_USE_STROKE;
                    } else {
                        brush.gp_flag2 &= !GP_BRUSH_USE_STROKE;
                    }
                    if flag & GP_MATERIAL_FILL_SHOW != 0 {
                        brush.gp_flag2 |= GP_BRUSH_USE_FILL;
                    } else {
                        brush.gp_flag2 &= !GP_BRUSH_USE_FILL;
                    }
                }
                None => {
                    brush.gp_flag2 |= GP_BRUSH_USE_STROKE;
                    brush.gp_flag2 &= !GP_BRUSH_USE_FILL;
                }
            }
        }
        for material in bmain.gp_materials.iter_mut() {
            if material.flag & GP_MATERIAL_STROKE_SHOW == 0 {
                material.stroke_rgba[3] = 0.0;
            }
            if material.flag & GP_MATERIAL_FILL_SHOW == 0 {
                material.fill_rgba[3] = 0.0;
            }
        }
    }
}

pub fn blo_do_versions_501(_fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    if bmain.older_than(501, 1) {
        for tree in bmain.node_trees.iter_mut() {
            let indices: Vec<usize> = tree
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.type_legacy == "SH_NODE_MIX")
                .map(|(i, _)| i)
                .collect();
            for index in indices {
                match tree.tree_type {
                    NTREE_COMPOSIT => do_version_mix_node_mix_mode_compositor(tree, index),
                    NTREE_GEOMETRY => do_version_mix_node_mix_mode_geometry(tree, index),
                    _ => {}
                }
            }
        }
    }
    if bmain.older_than(501, 5) {
        version_realize_instances_to_curve_domain(bmain);
    }
    if bmain.older_than(501, 7) {
        version_mesh_uv_map_strings(bmain);
    }
    if bmain.older_than(501, 8) {
        for object in bmain.objects.iter_mut() {
            if object.has_pose {
                for bone in object.pose_bones.iter_mut() {
                    bone.flag &= !(POSE_SELECTED_ROOT | POSE_SELECTED_TIP);
                }
            }
        }
    }
    if bmain.older_than(501, 9) {
        init_node_tool_operator_idnames(bmain);
        for scene in bmain.scenes.iter_mut() {
            scene.custom_constant_rate_factor = 23;
        }
    }
    if bmain.older_than(501, 10) {
        for scale in bmain.xr_view_scale.iter_mut() {
            *scale = 1.0;
        }
    }
    if bmain.older_than(501, 12) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "CMP_NODE_CRYPTOMATTE_LEGACY" {
                        for input in node.inputs.iter_mut() {
                            if input.identifier == "image" {
                                input.identifier = "Image".into();
                                input.name = "Image".into();
                            }
                        }
                    }
                }
            }
        }
    }
    if bmain.older_than(501, 13) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "CMP_NODE_R_LAYERS" {
                        for output in node.outputs.iter_mut() {
                            output.name = legacy_pass_name_to_new_name(&output.name).to_string();
                            output.identifier =
                                legacy_pass_name_to_new_name(&output.identifier).to_string();
                        }
                    }
                }
            }
        }
    }
    if bmain.older_than(501, 14) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_IMAGE" {
                    space.uv_edge_opacity = space.uv_opacity;
                }
            }
        }
    }
    if bmain.older_than(501, 16) {
        for scene in bmain.scenes.iter_mut() {
            if scene.has_toolsettings {
                scene.anim_mirror_object = None;
                scene.anim_relative_object = None;
                scene.anim_mirror_bone.clear();
            }
        }
    }
    // No version check: forward-compatibility socket storage is always freed.
    for tree in bmain.node_trees.iter_mut() {
        if tree.tree_type == NTREE_COMPOSIT {
            tree.legacy_socket_storage_freed = true;
        }
    }
    if bmain.older_than(501, 15) {
        for i in 0..bmain.lights.len() {
            do_version_light_remove_use_nodes(bmain, i);
        }
    }
    if bmain.older_than(501, 17) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "CMP_NODE_MOVIEDISTORTION" {
                        node.has_storage = false;
                    }
                }
            }
        }
    }
    if bmain.older_than(501, 18) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "GEO_NODE_STRING_TO_CURVES" {
                        version_string_to_curves_node_inputs(node);
                    }
                }
            }
        }
    }
    if bmain.older_than(501, 19) {
        for mesh in bmain.meshes.iter_mut() {
            mesh.customdata_converted = true;
        }
    }
    if bmain.older_than(501, 20) {
        for scene in bmain.scenes.iter_mut() {
            if scene.sequencer_snap_mode & SEQ_SNAP_TO_FRAME_RANGE_OLD != 0 {
                scene.sequencer_snap_mode &= !SEQ_SNAP_TO_FRAME_RANGE_OLD;
                scene.sequencer_snap_mode |= SEQ_SNAP_TO_FRAME_RANGE;
            }
        }
    }
    if bmain.older_than(501, 21) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "CMP_NODE_R_LAYERS" {
                        do_version_render_layers_node_albedo_normal_swap(node);
                    }
                }
            }
        }
    }
    if bmain.older_than(501, 22) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    free_compositor_forward_compatibility_storage(node);
                }
            }
        }
    }
    if bmain.older_than(501, 23) {
        for brush in bmain.brushes.iter_mut() {
            convert_brush_flags_to_type(brush);
        }
    }
    if bmain.older_than(501, 24) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                tree.flag &= !NTREE_VIEWER_BORDER;
            }
        }
    }
    if bmain.older_than(501, 25) {
        for scene in bmain.scenes.iter_mut() {
            scene.eevee_direct_light_intensity = 1.0;
            scene.eevee_indirect_light_intensity = 1.0;
        }
    }
    if bmain.older_than(501, 27) {
        // Old geometry snap mask (vertex|edge|face|midpoint|perpendicular) = 63.
        for scene in bmain.scenes.iter_mut() {
            if scene.has_toolsettings && scene.snap_mode_tools == 63 {
                scene.snap_mode_tools = SCE_SNAP_TO_GEOM;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix_tree() -> BNodeTree {
        BNodeTree {
            tree_type: NTREE_COMPOSIT,
            nodes: vec![
                BNode {
                    idname: "CompositorNodeMix".into(),
                    type_legacy: "SH_NODE_MIX".into(),
                    has_storage: true,
                    mix_data_type: SOCK_RGBA,
                    mix_blend_type: MA_RAMP_BLEND,
                    inputs: vec![socket(
                        "A_Color",
                        "NodeSocketColor",
                        SocketValue::Color([1.0, 0.0, 0.0, 0.5]),
                    )],
                    outputs: vec![socket("Result_Color", "NodeSocketColor", SocketValue::None)],
                    ..Default::default()
                },
                BNode {
                    idname: "CompositorNodeViewer".into(),
                    inputs: vec![socket("Image", "NodeSocketColor", SocketValue::None)],
                    ..Default::default()
                },
            ],
            links: vec![BNodeLink {
                from_node: 0,
                from_socket: "Result_Color".into(),
                to_node: 1,
                to_socket: "Image".into(),
            }],
            ..Default::default()
        }
    }

    #[test]
    fn mix_alpha_preserved_compositor_and_geometry() {
        let mut tree = mix_tree();
        do_version_mix_node_mix_mode_compositor(&mut tree, 0);
        assert!(tree.nodes.iter().any(|n| n.idname == "CompositorNodeSetAlpha"));
        let set_alpha = tree
            .nodes
            .iter()
            .position(|n| n.idname == "CompositorNodeSetAlpha")
            .unwrap();
        assert!(tree
            .links
            .iter()
            .any(|l| l.from_node == set_alpha && l.to_node == 1));
        assert!(!tree
            .links
            .iter()
            .any(|l| l.from_node == 0 && l.to_node == 1));

        let mut tree = mix_tree();
        tree.tree_type = NTREE_GEOMETRY;
        do_version_mix_node_mix_mode_geometry(&mut tree, 0);
        assert_eq!(
            tree.nodes
                .iter()
                .filter(|n| n.idname == "FunctionNodeSeparateColor")
                .count(),
            2
        );
        assert!(tree
            .nodes
            .iter()
            .any(|n| n.idname == "FunctionNodeCombineColor"));
    }

    #[test]
    fn tool_idname_pass_names_and_brush_method() {
        let mut main = Main::default();
        main.node_trees.push(BNodeTree {
            name: "My Cool Tool!".into(),
            tree_type: NTREE_GEOMETRY,
            has_geometry_traits: true,
            has_asset_data: true,
            ..Default::default()
        });
        init_node_tool_operator_idnames(&mut main);
        assert_eq!(
            main.node_trees[0].node_tool_idname.as_deref(),
            Some("geometry.my_cool_tool_")
        );
        assert_eq!(legacy_pass_name_to_new_name("DiffDir"), "Diffuse Direct");
        assert_eq!(legacy_pass_name_to_new_name("Z"), "Depth");
        assert_eq!(legacy_pass_name_to_new_name("Custom"), "Custom");
        let mut brush = Brush {
            flag: BRUSH_UNUSED_3 | BRUSH_UNUSED_5,
            ..Default::default()
        };
        convert_brush_flags_to_type(&mut brush);
        assert_eq!(brush.stroke_method, BRUSH_STROKE_SPACE);
        assert_eq!(brush.flag, BRUSH_UNUSED_5);
    }

    #[test]
    fn light_use_nodes_and_render_layers_swap() {
        let mut main = Main {
            versionfile: 500,
            ..Default::default()
        };
        main.lights.push(Light::default());
        blo_do_versions_501(&mut FileData::default(), None, &mut main);
        let tree = &main.node_trees[main.lights[0].tree.unwrap()];
        assert!(tree.nodes.iter().any(|n| n.idname == "ShaderNodeEmission"));
        assert!(tree
            .nodes
            .iter()
            .any(|n| n.idname == "ShaderNodeOutputLight" && n.flag & NODE_DO_OUTPUT != 0));

        let mut node = BNode {
            outputs: vec![
                socket("Denoising Albedo", "NodeSocketColor", SocketValue::None),
                socket("Denoising Normal", "NodeSocketColor", SocketValue::None),
            ],
            ..Default::default()
        };
        do_version_render_layers_node_albedo_normal_swap(&mut node);
        assert_eq!(node.outputs[0].identifier, "Denoising Normal");
    }
}

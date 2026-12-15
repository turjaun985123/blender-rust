//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Shader node-tree search/navigation: filters, backward search,
//! constant/factor extraction, colour/alpha info gathering,
//! alpha-clip and multiply detection, mapping-node texture
//! transform, attribute naming, iridescence/anisotropy pattern
//! checks. The graph is modelled as plain node/link records;
//! bpy node objects and group descend/ascend over real datablocks
//! are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/material/search_node_tree.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1163;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy node/group traversal omitted (filters, backward search, constant/alpha/colour logic, clip/multiply/mapping/attribute/pattern detection modelled over a plain graph)";

/// One input socket of a node record.
#[derive(Debug, Clone, PartialEq)]
pub struct InputSocket {
    pub name: String,
    pub identifier: String,
    /// Socket type: RGBA, VALUE, VECTOR, SHADER, ...
    pub socket_type: String,
    pub default_rgba: Option<[f32; 4]>,
    pub default_value: Option<f32>,
    pub default_vector: Option<[f32; 3]>,
    /// (node index, output socket identifier) feeding this input.
    pub link: Option<(usize, String)>,
    pub path_from_id: String,
}

/// One shader node record.
#[derive(Debug, Clone, PartialEq)]
pub struct ShaderNode {
    pub name: String,
    pub node_type: String,
    /// Python class name, for FilterByType.
    pub class_name: String,
    pub inputs: Vec<InputSocket>,
    pub outputs: Vec<(String, String)>, // (name, identifier)
    pub layer_name: Option<String>,
    pub attribute_type: Option<String>,
    pub attribute_name: Option<String>,
    pub blend_type: Option<String>,
    pub data_type: Option<String>,
    pub operation: Option<String>,
    pub vector_type: Option<String>,
    pub direction_type: Option<String>,
}

impl ShaderNode {
    pub fn input(&self, name: &str) -> Option<&InputSocket> {
        self.inputs.iter().find(|i| i.name == name || i.identifier == name)
    }
}

/// Node-tree filter (`Filter`, `FilterByName`, `FilterByType`).
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    Any,
    ByName(String),
    ByType(String),
}

impl Filter {
    pub fn matches(&self, node: &ShaderNode) -> bool {
        match self {
            Filter::Any => true,
            Filter::ByName(name) => &node.name == name,
            Filter::ByType(class) => &node.class_name == class,
        }
    }
    pub fn display_name(&self) -> String {
        match self {
            Filter::Any => "Filter".to_string(),
            Filter::ByName(name) => format!("FilterByName({name})"),
            Filter::ByType(class) => format!("FilterByType({class})"),
        }
    }
}

/// Backward search from a socket: depth-first through input links,
/// collecting nodes matching the filter (the original also
/// descends into groups; group nodes match as themselves here).
pub fn search_back(
    nodes: &[ShaderNode],
    start_node: usize,
    start_input: &str,
    filter: &Filter,
) -> Vec<usize> {
    let mut results = Vec::new();
    let mut visited: Vec<(usize, String)> = Vec::new();
    search_from_socket(nodes, start_node, start_input, filter, &mut visited, &mut results);
    results
}

fn search_from_socket(
    nodes: &[ShaderNode],
    node_idx: usize,
    input_name: &str,
    filter: &Filter,
    visited: &mut Vec<(usize, String)>,
    results: &mut Vec<usize>,
) {
    let key = (node_idx, input_name.to_string());
    if visited.contains(&key) {
        return;
    }
    visited.push(key);
    let Some(node) = nodes.get(node_idx) else { return };
    let Some(input) = node.input(input_name) else { return };
    let Some((prev_idx, _)) = &input.link else { return };
    let prev_idx = *prev_idx;
    let Some(prev) = nodes.get(prev_idx) else { return };
    if filter.matches(prev) {
        results.push(prev_idx);
    }
    // Reroute nodes are transparent in the original navigation.
    let prev_inputs: Vec<String> = prev.inputs.iter().map(|i| i.name.clone()).collect();
    for name in prev_inputs {
        search_from_socket(nodes, prev_idx, &name, filter, visited, results);
    }
}

/// Previous node feeding a socket, if any.
pub fn previous_node(nodes: &[ShaderNode], node_idx: usize, input: &str) -> Option<usize> {
    nodes.get(node_idx)?.input(input)?.link.as_ref().map(|(i, _)| *i)
}

/// Texture node search: first TEX_IMAGE upstream.
pub fn get_texture_node_from_socket(
    nodes: &[ShaderNode],
    node_idx: usize,
    input: &str,
) -> Option<usize> {
    search_back(nodes, node_idx, input, &Filter::ByType("ShaderNodeTexImage".into()))
        .into_iter()
        .next()
}

pub fn has_image_node_from_socket(nodes: &[ShaderNode], node_idx: usize, input: &str) -> bool {
    get_texture_node_from_socket(nodes, node_idx, input).is_some()
}

/// Constant from a socket's default value even when linked
/// (`get_const_from_default_value_socket`), with pointer path.
pub fn const_from_default_value_socket(
    socket: &InputSocket,
    kind: &str,
) -> (Option<Vec<f32>>, Option<String>) {
    let path = format!("node_tree.{}.default_value", socket.path_from_id);
    match kind {
        "RGB" => {
            if socket.socket_type != "RGBA" {
                return (None, None);
            }
            match socket.default_rgba {
                Some(c) => (Some(vec![c[0], c[1], c[2]]), Some(path)),
                None => (None, None),
            }
        }
        "VALUE" => {
            if socket.socket_type != "VALUE" {
                return (None, None);
            }
            (socket.default_value.map(|v| vec![v]), Some(path))
        }
        _ => (None, None),
    }
}

/// Unlinked-socket constant by socket type (`NodeNav.get_constant`
/// base case): RGBA/VALUE carry a pointer path, SHADER is black,
/// VECTOR has no path.
pub fn unlinked_constant(socket: &InputSocket) -> (Option<Vec<f32>>, Option<String>) {
    let path = format!("node_tree.{}.default_value", socket.path_from_id);
    match socket.socket_type.as_str() {
        "RGBA" => (socket.default_rgba.map(|c| c.to_vec()), Some(path)),
        "SHADER" => (Some(vec![0.0, 0.0, 0.0]), None),
        "VECTOR" => (socket.default_vector.map(|v| v.to_vec()), None),
        "VALUE" => (socket.default_value.map(|v| vec![v]), Some(path)),
        _ => (None, None),
    }
}

/// Colour attribute behind a socket: VERTEX_COLOR layer name or
/// GEOMETRY attribute name ("" means active colour).
pub fn get_color_attrib(nodes: &[ShaderNode], node_idx: usize, input: &str) -> Option<String> {
    let prev = nodes.get(previous_node(nodes, node_idx, input)?)?;
    match prev.node_type.as_str() {
        "VERTEX_COLOR" => prev.layer_name.clone(),
        "ATTRIBUTE" if prev.attribute_type.as_deref() == Some("GEOMETRY") => {
            prev.attribute_name.clone()
        }
        _ => None,
    }
}

pub fn attrib_type(name: &str) -> &'static str {
    if name.is_empty() {
        "active"
    } else {
        "name"
    }
}

/// Multiply node detection: Mix RGBA MULTIPLY with Factor 1, or
/// Math MULTIPLY for VALUE sockets. Returns the two factor inputs.
pub fn multiply_factors(
    nodes: &[ShaderNode],
    node_idx: usize,
    input: &str,
) -> Option<(&'static str, &'static str)> {
    let socket = nodes.get(node_idx)?.input(input)?;
    let prev = nodes.get(previous_node(nodes, node_idx, input)?)?;
    if socket.socket_type == "RGBA" {
        let factor_one = prev
            .input("Factor")
            .and_then(|f| f.default_value)
            .map(|v| v == 1.0)
            .unwrap_or(false);
        if prev.node_type == "MIX"
            && prev.data_type.as_deref() == Some("RGBA")
            && prev.blend_type.as_deref() == Some("MULTIPLY")
            && factor_one
        {
            return Some(("#A_Color", "#B_Color"));
        }
    } else if socket.socket_type == "VALUE"
        && prev.node_type == "MATH"
        && prev.operation.as_deref() == Some("MULTIPLY")
    {
        return Some(("0", "1"));
    }
    None
}

/// Alpha-clip patterns (`detect_alpha_clip`) over resolved facts.
#[derive(Debug, Clone, PartialEq)]
pub enum AlphaClipPattern {
    /// Math ROUND: cutoff 0.5, not animatable.
    Round,
    /// 1 - (x < cutoff) via SUBTRACT(1, LESS_THAN).
    SubtractLessThan { cutoff: f32, path: Option<String> },
    /// 1 - (cutoff > x) via SUBTRACT(1, GREATER_THAN).
    SubtractGreaterThan { cutoff: f32, path: Option<String> },
    /// x > cutoff.
    GreaterThan { cutoff: f32, path: Option<String> },
    /// cutoff < x.
    LessThan { cutoff: f32, path: Option<String> },
    None,
}

pub fn alpha_clip_cutoff(pattern: &AlphaClipPattern) -> Option<(f32, Option<String>)> {
    match pattern {
        AlphaClipPattern::Round => Some((0.5, None)),
        AlphaClipPattern::SubtractLessThan { cutoff, path }
        | AlphaClipPattern::SubtractGreaterThan { cutoff, path }
        | AlphaClipPattern::GreaterThan { cutoff, path }
        | AlphaClipPattern::LessThan { cutoff, path } => Some((*cutoff, path.clone())),
        AlphaClipPattern::None => None,
    }
}

/// Gathered alpha info.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AlphaInfo {
    pub alpha_mode: Option<String>,
    pub alpha_cutoff: Option<f32>,
    pub alpha_cutoff_path: Option<String>,
    pub alpha_factor: Option<f32>,
    pub alpha_color_attrib: Option<String>,
    pub alpha_color_attrib_type: Option<String>,
    pub alpha_path: Option<String>,
}

/// `gather_alpha_info` decision logic over resolved probes:
/// constant 1 is opaque; a clip pattern is MASK; otherwise factor
/// 0 -> MASK/0.5, factor 1 -> OPAQUE, else BLEND.
pub fn gather_alpha_info(
    has_nav: bool,
    constant: Option<f32>,
    constant_path: Option<String>,
    clip: &AlphaClipPattern,
    multiply_constant: Option<f32>,
    color_attrib: Option<String>,
) -> AlphaInfo {
    let mut info = AlphaInfo::default();
    if !has_nav {
        return info;
    }
    if constant == Some(1.0) {
        info.alpha_mode = Some("OPAQUE".into());
        info.alpha_path = constant_path;
        return info;
    }
    if let Some((cutoff, path)) = alpha_clip_cutoff(clip) {
        info.alpha_mode = Some("MASK".into());
        info.alpha_cutoff = Some(cutoff);
        info.alpha_cutoff_path = path;
    }
    // Two passes in the original handle factor-then-attrib through
    // a multiply; resolved probes collapse to this precedence.
    if let Some(c) = constant {
        info.alpha_factor = Some(c);
        info.alpha_path = constant_path;
    } else if let Some(c) = multiply_constant {
        info.alpha_factor = Some(c);
    }
    if let Some(attr) = color_attrib {
        info.alpha_color_attrib_type = Some(attrib_type(&attr).into());
        info.alpha_color_attrib = Some(attr);
    }
    if info.alpha_mode.is_none() {
        match info.alpha_factor {
            Some(f) if f == 0.0 => {
                info.alpha_mode = Some("MASK".into());
                info.alpha_cutoff = Some(0.5);
            }
            Some(f) if f == 1.0 => info.alpha_mode = Some("OPAQUE".into()),
            _ => info.alpha_mode = Some("BLEND".into()),
        }
    }
    info
}

/// Gathered colour info.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColorInfo {
    pub color_factor: Option<[f32; 3]>,
    pub color_attrib: Option<String>,
    pub color_attrib_type: Option<String>,
    pub color_path: Option<String>,
}

pub fn gather_color_info(
    constant: Option<[f32; 4]>,
    constant_path: Option<String>,
    multiply_constant: Option<[f32; 4]>,
    color_attrib: Option<String>,
) -> ColorInfo {
    let mut info = ColorInfo::default();
    if let Some(c) = constant {
        info.color_factor = Some([c[0], c[1], c[2]]);
        info.color_path = constant_path;
    } else if let Some(c) = multiply_constant {
        info.color_factor = Some([c[0], c[1], c[2]]);
        info.color_path = constant_path;
    }
    if let Some(attr) = color_attrib {
        info.color_attrib_type = Some(attrib_type(&attr).into());
        info.color_attrib = Some(attr);
    }
    info
}

/// Mapping-node texture transform.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextureTransform {
    pub offset: Option<[f32; 2]>,
    pub rotation: Option<f32>,
    pub scale: Option<[f32; 2]>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MappingOutcome {
    Transform(TextureTransform),
    Skipped { warning: String },
}

/// `get_texture_transform_from_mapping_node` gating + identity
/// field omission. TEXTURE-type inversion / Blender->glTF
/// conversion are supplied pre-applied in `converted`.
pub fn mapping_transform(
    vector_type: &str,
    location: [f32; 3],
    rotation: [f32; 3],
    scale: [f32; 3],
    converted: Option<TextureTransform>,
) -> MappingOutcome {
    if !matches!(vector_type, "TEXTURE" | "POINT" | "VECTOR") {
        return MappingOutcome::Skipped {
            warning: format!(
                "Skipping exporting texture transform because it had type {vector_type}; recommend using POINT instead"
            ),
        };
    }
    if rotation[0] != 0.0 || rotation[1] != 0.0 {
        return MappingOutcome::Skipped {
            warning: "Skipping exporting texture transform because it had non-zero rotations in the X/Y direction; only a Z rotation can be exported!".into(),
        };
    }
    let _ = (location, scale);
    match converted {
        None => MappingOutcome::Skipped {
            warning: "Skipping exporting texture transform with type TEXTURE because we couldn't convert it to TRS; recommend using POINT instead".into(),
        },
        Some(mut t) => {
            if vector_type == "VECTOR" {
                t.offset = Some([0.0, 0.0]);
            }
            if t.offset == Some([0.0, 0.0]) {
                t.offset = None;
            }
            if t.scale == Some([1.0, 1.0]) {
                t.scale = None;
            }
            if t.rotation == Some(0.0) {
                t.rotation = None;
            }
            MappingOutcome::Transform(t)
        }
    }
}

/// Pointer registrations for a mapping node: offset (not for
/// VECTOR), scale, rotation, with lengths 2/2/1.
pub fn mapping_pointer_registrations(vector_type: &str) -> Vec<(&'static str, usize)> {
    let mut v = Vec::new();
    if vector_type != "VECTOR" {
        v.push(("/materials/XXX/YYY/KHR_texture_transform/offset", 2));
    }
    v.push(("/materials/XXX/YYY/KHR_texture_transform/scale", 2));
    v.push(("/materials/XXX/YYY/KHR_texture_transform/rotation", 1));
    v
}

/// `get_attribute_name`: (found, name, is_active).
pub fn get_attribute_name(
    node_type: Option<&str>,
    attribute_type: Option<&str>,
    attribute_name: Option<&str>,
    layer_name: Option<&str>,
) -> (bool, Option<String>, Option<bool>) {
    match node_type {
        Some("ATTRIBUTE") if attribute_type == Some("GEOMETRY") => match attribute_name {
            Some(name) if !name.is_empty() => (true, Some(name.to_string()), None),
            Some(_) => (true, None, Some(true)),
            None => (false, None, None),
        },
        Some("VERTEX_COLOR") => match layer_name {
            Some(name) if !name.is_empty() => (true, Some(name.to_string()), None),
            _ => (true, None, Some(true)),
        },
        _ => (false, None, None),
    }
}

/// Iridescence thickness pattern facts; all must hold.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct IridescenceThicknessFacts {
    pub mix_is_float_mix: bool,
    pub separate_color_feeds_factor: bool,
    pub tex_image_feeds_separate: bool,
    pub value_node_feeds_a: bool,
    pub value_node_feeds_b: bool,
    pub min_socket_linked_to_same_value: bool,
}

pub fn detect_iridescence_thickness(f: &IridescenceThicknessFacts) -> bool {
    f.mix_is_float_mix
        && f.separate_color_feeds_factor
        && f.tex_image_feeds_separate
        && f.value_node_feeds_a
        && f.value_node_feeds_b
        && f.min_socket_linked_to_same_value
}

/// Anisotropy pattern facts; all must hold.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnisotropyFacts {
    pub tangent_uv_map: bool,
    pub multiply_math: bool,
    pub separate_xyz_z_to_multiply: bool,
    pub arctan2_math: bool,
    pub arctan2_y_x_order: bool,
    pub rotation_add_math: bool,
    pub divide_math: bool,
    pub feeds_principled: bool,
    pub multiply_add_vector_math: bool,
    pub tex_image_feeds_multiply_add: bool,
}

pub fn detect_anisotropy(f: &AnisotropyFacts) -> bool {
    f.tangent_uv_map
        && f.multiply_math
        && f.separate_xyz_z_to_multiply
        && f.arctan2_math
        && f.arctan2_y_x_order
        && f.rotation_add_math
        && f.divide_math
        && f.feeds_principled
        && f.multiply_add_vector_math
        && f.tex_image_feeds_multiply_add
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, ty: &str, class: &str, inputs: Vec<InputSocket>) -> ShaderNode {
        ShaderNode {
            name: name.into(),
            node_type: ty.into(),
            class_name: class.into(),
            inputs,
            outputs: vec![],
            layer_name: None,
            attribute_type: None,
            attribute_name: None,
            blend_type: None,
            data_type: None,
            operation: None,
            vector_type: None,
            direction_type: None,
        }
    }

    fn input(name: &str, link: Option<(usize, &str)>) -> InputSocket {
        InputSocket {
            name: name.into(),
            identifier: name.into(),
            socket_type: "RGBA".into(),
            default_rgba: None,
            default_value: None,
            default_vector: None,
            link: link.map(|(i, s)| (i, s.to_string())),
            path_from_id: String::new(),
        }
    }

    #[test]
    fn search_back_finds_image() {
        let nodes = vec![
            node("Tex", "TEX_IMAGE", "ShaderNodeTexImage", vec![input("Vector", None)]),
            node("Mix", "MIX", "ShaderNodeMix", vec![input("A", Some((0, "Color")))]),
            node("BSDF", "BSDF_PRINCIPLED", "ShaderNodeBsdfPrincipled", vec![input("Base Color", Some((1, "Result")))]),
        ];
        assert_eq!(get_texture_node_from_socket(&nodes, 2, "Base Color"), Some(0));
        assert!(has_image_node_from_socket(&nodes, 2, "Base Color"));
    }

    #[test]
    fn alpha_modes() {
        let info = gather_alpha_info(true, Some(1.0), None, &AlphaClipPattern::None, None, None);
        assert_eq!(info.alpha_mode.as_deref(), Some("OPAQUE"));
        let info = gather_alpha_info(true, Some(0.0), None, &AlphaClipPattern::None, None, None);
        assert_eq!(info.alpha_mode.as_deref(), Some("MASK"));
        assert_eq!(info.alpha_cutoff, Some(0.5));
        let info = gather_alpha_info(
            true,
            None,
            None,
            &AlphaClipPattern::GreaterThan { cutoff: 0.3, path: None },
            None,
            None,
        );
        assert_eq!(info.alpha_cutoff, Some(0.3));
    }
}

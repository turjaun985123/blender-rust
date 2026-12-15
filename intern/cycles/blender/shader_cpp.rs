//! Shader node-tree conversion: host node types map to Cycles shader
//! node kinds, sockets/defaults/links are translated, attribute names
//! carry their source type, and materials/world/lights are synced into
//! shader records. Own-word descriptor + CPU-mirror implementation over
//! stand-in node trees; see STATUS for omissions.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/shader.cpp";
pub const ORIGINAL_LINES: u32 = 2050;
pub const STATUS: &str = "written-partial: per-node property-by-property conversion for all node types, OSL script nodes, image datablock loading, light/world datablock traversal";
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SocketType { #[default] Undefined, Float, Int, Color, Vector,
    Point, Normal, Closure, String, Transform }
impl SocketType {
    pub fn is_float3(self) -> bool {
        matches!(self, Self::Color | Self::Vector | Self::Point | Self::Normal)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HostSocketType { #[default] Float, Boolean, Int, Vector, Rgba, String, Shader, Other }
pub fn convert_socket_type(host: HostSocketType) -> SocketType {
    match host {
        HostSocketType::Float => SocketType::Float,
        HostSocketType::Boolean | HostSocketType::Int => SocketType::Int,
        HostSocketType::Vector => SocketType::Vector,
        HostSocketType::Rgba => SocketType::Color,
        HostSocketType::String => SocketType::String,
        HostSocketType::Shader => SocketType::Closure,
        HostSocketType::Other => SocketType::Undefined,
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue { Float(f32), Int(i32), Color([f32; 4]), Vector([f32; 3]),
    Str(String), Closure }
impl Default for SocketValue { fn default() -> Self { Self::Float(0.0) } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostSocket {
    pub name: String, pub identifier: String, pub socket_type: HostSocketType,
    pub default_value: SocketValue, pub link_from: Option<(String, String)>,
    pub is_output: bool, pub enabled: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostNode {
    pub name: String, pub idname: String,
    pub inputs: Vec<HostSocket>, pub outputs: Vec<HostSocket>,
    pub properties: BTreeMap<String, SocketValue>,
    pub muted: bool,
}
impl HostNode {
    pub fn input(&self, name: &str) -> Option<&HostSocket> {
        self.inputs.iter().find(|s| s.name == name || s.identifier == name)
    }
    pub fn output(&self, name: &str) -> Option<&HostSocket> {
        self.outputs.iter().find(|s| s.name == name || s.identifier == name)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostNodeTree { pub name: String, pub nodes: Vec<HostNode> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderInput { pub name: String, pub socket_type: SocketType,
    pub value: SocketValue, pub link: Option<(usize, String)> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderOutput { pub name: String, pub socket_type: SocketType }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderNode {
    pub kind: String,
    pub host_name: String,
    pub inputs: Vec<ShaderInput>,
    pub outputs: Vec<ShaderOutput>,
    pub properties: BTreeMap<String, SocketValue>,
}
impl ShaderNode {
    pub fn input_mut(&mut self, name: &str) -> Option<&mut ShaderInput> {
        self.inputs.iter_mut().find(|i| i.name == name)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderGraph {
    pub nodes: Vec<ShaderNode>,
    pub errors: Vec<String>,
}
impl ShaderGraph {
    pub fn create_node(&mut self, kind: &str, host_name: &str) -> usize {
        self.nodes.push(ShaderNode { kind: kind.into(), host_name: host_name.into(),
                                     ..Default::default() });
        self.nodes.len() - 1
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VolumeSampling { #[default] Equiangular, Distance, MultipleImportance }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VolumeInterpolation { #[default] Linear, Cubic }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmissionSampling { #[default] Auto, Front, Back, FrontBack }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplacementMethod { #[default] Bump, True, Both }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InterpolationType { #[default] Linear, Closest, Cubic, Smart }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExtensionType { #[default] Repeat, Extend, Clip, Mirror }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageAlphaType { #[default] Straight, Premultiplied, ChannelPacked, None }

/// Out-of-range enum values fall back to the default.
pub fn validate_enum_value(value: i32, num_values: i32, default_value: i32) -> i32 {
    if value >= 0 && value < num_values { value } else { default_value }
}
pub fn get_volume_sampling(value: i32) -> VolumeSampling {
    match validate_enum_value(value, 3, 0) {
        1 => VolumeSampling::Distance, 2 => VolumeSampling::MultipleImportance,
        _ => VolumeSampling::Equiangular }
}
pub fn get_volume_interpolation(value: i32) -> VolumeInterpolation {
    if validate_enum_value(value, 2, 0) == 1 { VolumeInterpolation::Cubic }
    else { VolumeInterpolation::Linear }
}
pub fn get_emission_sampling(value: i32) -> EmissionSampling {
    match validate_enum_value(value, 4, 0) {
        1 => EmissionSampling::Front, 2 => EmissionSampling::Back,
        3 => EmissionSampling::FrontBack, _ => EmissionSampling::Auto }
}
pub fn get_displacement_method(value: i32) -> DisplacementMethod {
    match validate_enum_value(value, 3, 0) {
        1 => DisplacementMethod::True, 2 => DisplacementMethod::Both,
        _ => DisplacementMethod::Bump }
}
pub fn get_image_interpolation(value: i32) -> InterpolationType {
    match validate_enum_value(value, 4, 0) {
        1 => InterpolationType::Closest, 2 => InterpolationType::Cubic,
        3 => InterpolationType::Smart, _ => InterpolationType::Linear }
}
pub fn get_image_extension(value: i32) -> ExtensionType {
    match validate_enum_value(value, 4, 0) {
        1 => ExtensionType::Extend, 2 => ExtensionType::Clip,
        3 => ExtensionType::Mirror, _ => ExtensionType::Repeat }
}
pub fn get_image_alpha_type(value: i32) -> ImageAlphaType {
    match validate_enum_value(value, 4, 0) {
        1 => ImageAlphaType::Premultiplied, 2 => ImageAlphaType::ChannelPacked,
        3 => ImageAlphaType::None, _ => ImageAlphaType::Straight }
}

/// Attribute source kinds encoded into attribute names with a control
/// prefix so later stages know where to look the value up.
pub const ATTR_TYPE_GEOMETRY: i32 = 0;
pub const ATTR_TYPE_OBJECT: i32 = 1;
pub const ATTR_TYPE_INSTANCER: i32 = 2;
pub const ATTR_TYPE_VIEW_LAYER: i32 = 3;
pub fn blender_attribute_name_add_type(name: &str, attr_type: i32) -> String {
    match attr_type {
        ATTR_TYPE_OBJECT => format!("\u{1}object:{name}"),
        ATTR_TYPE_INSTANCER => format!("\u{1}instancer:{name}"),
        ATTR_TYPE_VIEW_LAYER => format!("\u{1}layer:{name}"),
        _ => name.to_string(),
    }
}
pub fn blender_attribute_name_split_type(name: &str) -> (i32, String) {
    for (prefix, ty) in [("\u{1}object:", ATTR_TYPE_OBJECT),
                         ("\u{1}instancer:", ATTR_TYPE_INSTANCER),
                         ("\u{1}layer:", ATTR_TYPE_VIEW_LAYER)] {
        if let Some(rest) = name.strip_prefix(prefix) { return (ty, rest.to_string()); }
    }
    (ATTR_TYPE_GEOMETRY, name.to_string())
}

pub fn get_node_input_string(node: &HostNode, name: &str) -> String {
    match node.input(name).map(|s| &s.default_value) {
        Some(SocketValue::Str(s)) => s.clone(), _ => String::new() }
}
pub fn get_node_output_rgba(node: &HostNode, name: &str) -> [f32; 3] {
    match node.output(name).map(|s| &s.default_value) {
        Some(SocketValue::Color(c)) => [c[0], c[1], c[2]], _ => [0.0; 3] }
}
pub fn get_node_output_value(node: &HostNode, name: &str) -> f32 {
    match node.output(name).map(|s| &s.default_value) {
        Some(SocketValue::Float(f)) => *f, _ => 0.0 }
}
pub fn get_node_output_vector(node: &HostNode, name: &str) -> [f32; 3] {
    match node.output(name).map(|s| &s.default_value) {
        Some(SocketValue::Vector(v)) => *v, _ => [0.0; 3] }
}
/// Copy a host socket default into a shader input, converting shapes.
pub fn set_default_value(input: &mut ShaderInput, host: &HostSocket) {
    input.value = match (input.socket_type, &host.default_value) {
        (SocketType::Float, SocketValue::Float(f)) => SocketValue::Float(*f),
        (SocketType::Float, SocketValue::Int(i)) => SocketValue::Float(*i as f32),
        (SocketType::Int, SocketValue::Int(i)) => SocketValue::Int(*i),
        (SocketType::Int, SocketValue::Float(f)) => SocketValue::Int(*f as i32),
        (SocketType::Color, SocketValue::Color(c)) => SocketValue::Color(*c),
        (t, SocketValue::Color(c)) if t.is_float3() =>
            SocketValue::Vector([c[0], c[1], c[2]]),
        (t, SocketValue::Vector(v)) if t.is_float3() => SocketValue::Vector(*v),
        (SocketType::String, SocketValue::Str(s)) => SocketValue::Str(s.clone()),
        (_, other) => other.clone(),
    };
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TexMapping { pub translation: [f32; 3], pub rotation: [f32; 3],
    pub scale: [f32; 3], pub mapping_type: i32,
    pub x_mapping: i32, pub y_mapping: i32, pub z_mapping: i32 }
pub fn get_tex_mapping(host: Option<&TexMapping>) -> TexMapping {
    host.copied().unwrap_or(TexMapping { scale: [1.0; 3], ..Default::default() })
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageSource { #[default] File, Sequence, Movie, Generated, Viewer, Tiled }
pub fn is_image_animated(source: ImageSource, frame_duration: i32) -> bool {
    matches!(source, ImageSource::Movie | ImageSource::Sequence) && frame_duration > 1
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaycastAttrOutput { Float, Float3, FloatAlpha }
pub fn raycast_get_attribute_output_type(host_prop_type: &str) -> Option<RaycastAttrOutput> {
    match host_prop_type {
        "float" => Some(RaycastAttrOutput::Float),
        "float3" | "color" => Some(RaycastAttrOutput::Float3),
        _ => None,
    }
}
/// Raycast attribute items add one output socket each (plus alpha for
/// colour attributes).
pub fn raycast_add_output_attribute_sockets(node: &mut ShaderNode,
                                            items: &[(String, String)]) {
    for (name, prop_type) in items {
        match raycast_get_attribute_output_type(prop_type) {
            Some(RaycastAttrOutput::Float) => node.outputs.push(ShaderOutput {
                name: name.clone(), socket_type: SocketType::Float }),
            Some(RaycastAttrOutput::Float3) => {
                node.outputs.push(ShaderOutput { name: name.clone(),
                    socket_type: SocketType::Vector });
                node.outputs.push(ShaderOutput { name: format!("{name} Alpha"),
                    socket_type: SocketType::Float });
            }
            _ => {}
        }
    }
}

/// Host node idname to Cycles node kind. Mix is data-type dependent and
/// handled in add_node; unknown types return None (error recorded).
pub fn node_kind_for_idname(idname: &str) -> Option<&'static str> {
    Some(match idname {
        "ShaderNodeRGBCurve" => "rgb_curves", "ShaderNodeVectorCurve" => "vector_curves",
        "ShaderNodeFloatCurve" => "float_curve", "ShaderNodeValToRGB" => "rgb_ramp",
        "ShaderNodeRGB" | "FunctionNodeInputVector" => "color",
        "ShaderNodeValue" | "FunctionNodeInputBool" | "FunctionNodeInputInt" => "value",
        "ShaderNodeCameraData" => "camera", "ShaderNodeInvert" => "invert",
        "ShaderNodeGamma" => "gamma", "ShaderNodeBrightContrast" => "bright_contrast",
        "ShaderNodeMixRGB" => "mix", "ShaderNodeSeparateColor" => "separate_color",
        "ShaderNodeCombineColor" => "combine_color",
        "ShaderNodeSeparateXYZ" => "separate_xyz",
        "FunctionNodeGetVectorComponent" => "get_vector_component",
        "ShaderNodeCombineXYZ" => "combine_xyz",
        "ShaderNodeHueSaturation" => "hsv", "ShaderNodeRGBToBW" => "rgb_to_bw",
        "ShaderNodeAddShader" => "add_closure", "ShaderNodeMixShader" => "mix_closure",
        "ShaderNodeAmbientOcclusion" => "ambient_occlusion",
        "ShaderNodeAttribute" => "attribute", "ShaderNodeBackground" => "background",
        "ShaderNodeBevel" => "bevel", "ShaderNodeBlackbody" => "blackbody",
        "ShaderNodeBsdfAnisotropic" => "anisotropic_bsdf",
        "ShaderNodeBsdfDiffuse" => "diffuse_bsdf",
        "ShaderNodeBsdfGlass" => "glass_bsdf", "ShaderNodeBsdfHair" => "hair_bsdf",
        "ShaderNodeBsdfHairPrincipled" => "principled_hair_bsdf",
        "ShaderNodeBsdfMetallic" => "metallic_bsdf",
        "ShaderNodeBsdfOpenPBR" => "open_pbr_bsdf",
        "ShaderNodeBsdfPrincipled" => "principled_bsdf",
        "ShaderNodeBsdfRayPortal" => "ray_portal_bsdf",
        "ShaderNodeBsdfRefraction" => "refraction_bsdf",
        "ShaderNodeBsdfSheen" => "sheen_bsdf", "ShaderNodeBsdfToon" => "toon_bsdf",
        "ShaderNodeBsdfTranslucent" => "translucent_bsdf",
        "ShaderNodeBsdfTransparent" => "transparent_bsdf",
        "ShaderNodeBump" => "bump", "ShaderNodeClamp" => "clamp",
        "ShaderNodeDisplacement" => "displacement", "ShaderNodeEmission" => "emission",
        "ShaderNodeFresnel" => "fresnel", "ShaderNodeHairInfo" => "hair_info",
        "ShaderNodeHoldout" => "holdout", "ShaderNodeLayerWeight" => "layer_weight",
        "ShaderNodeLightFalloff" => "light_falloff", "ShaderNodeLightPath" => "light_path",
        "ShaderNodeMapRange" => "map_range", "ShaderNodeMapping" => "mapping",
        "ShaderNodeMath" => "math", "FunctionNodeBooleanMath" => "boolean_math",
        "FunctionNodeIntegerMath" => "integer_math",
        "ShaderNodeNewGeometry" => "geometry", "ShaderNodeNormal" => "normal",
        "ShaderNodeNormalMap" => "normal_map", "ShaderNodeObjectInfo" => "object_info",
        "ShaderNodeOutputAOV" => "output_aov", "ShaderNodeParticleInfo" => "particle_info",
        "ShaderNodePointInfo" => "point_info", "ShaderNodeRadialTiling" => "radial_tiling",
        "ShaderNodeRaycast" => "raycast", "ShaderNodeScript" => "script",
        "ShaderNodeSubsurfaceScattering" => "subsurface_scattering",
        "ShaderNodeTangent" => "tangent", "ShaderNodeTexBrick" => "brick_texture",
        "ShaderNodeTexChecker" => "checker_texture", "ShaderNodeTexCoord" => "texture_coordinate",
        "ShaderNodeTexEnvironment" => "environment_texture",
        "ShaderNodeTexGabor" => "gabor_texture", "ShaderNodeTexGradient" => "gradient_texture",
        "ShaderNodeTexIES" => "ies_light", "ShaderNodeTexImage" => "image_texture",
        "ShaderNodeTexMagic" => "magic_texture", "ShaderNodeTexNoise" => "noise_texture",
        "ShaderNodeTexSky" => "sky_texture", "ShaderNodeTexVoronoi" => "voronoi_texture",
        "ShaderNodeTexWave" => "wave_texture", "ShaderNodeTexWhiteNoise" => "white_noise_texture",
        "ShaderNodeUVMap" => "uv_map", "ShaderNodeVectorDisplacement" => "vector_displacement",
        "ShaderNodeVectorMath" => "vector_math", "ShaderNodeVectorRotate" => "vector_rotate",
        "ShaderNodeVectorTransform" => "vector_transform",
        "ShaderNodeVertexColor" => "vertex_color",
        "ShaderNodeVolumeAbsorption" => "absorption_volume",
        "ShaderNodeVolumeCoefficients" => "volume_coefficients",
        "ShaderNodeVolumeInfo" => "volume_info",
        "ShaderNodeVolumePrincipled" => "principled_volume",
        "ShaderNodeVolumeScatter" => "scatter_volume",
        "ShaderNodeWavelength" => "wavelength", "ShaderNodeWireframe" => "wireframe",
        "GeometryNodeInputSceneTime" => "scene_time",
        _ => return None,
    })
}
/// Some nodes rename sockets between host and Cycles conventions.
pub fn node_use_modified_socket_name(kind: &str) -> bool {
    matches!(kind, "principled_bsdf" | "mix" | "image_texture" | "mapping")
}
pub fn node_find_input_by_name<'a>(node: &'a ShaderNode, name: &str) -> Option<&'a ShaderInput> {
    node.inputs.iter().find(|i| i.name == name)
        .or_else(|| node.inputs.iter().find(|i| i.name.eq_ignore_ascii_case(name)))
}
pub fn node_find_output_by_name<'a>(node: &'a ShaderNode, name: &str) -> Option<&'a ShaderOutput> {
    node.outputs.iter().find(|o| o.name == name)
        .or_else(|| node.outputs.iter().find(|o| o.name.eq_ignore_ascii_case(name)))
}
/// Convert one host node into the graph; returns its index, or None for
/// muted/unknown nodes (unknown records an error for later reporting).
pub fn add_node(graph: &mut ShaderGraph, host: &HostNode) -> Option<usize> {
    if host.muted { return None; }
    let kind: String = if host.idname == "ShaderNodeMix" {
        let data_type = match host.properties.get("data_type") {
            Some(SocketValue::Str(s)) => s.as_str(), _ => "float" };
        let uniform = !matches!(host.properties.get("factor_mode"),
            Some(SocketValue::Str(s)) if s == "non_uniform");
        match (data_type, uniform) {
            ("vector", true) => "mix_vector".into(),
            ("vector", false) => "mix_vector_non_uniform".into(),
            ("color", _) => "mix_color".into(),
            _ => "mix_float".into(),
        }
    } else {
        match node_kind_for_idname(&host.idname) {
            Some(k) => k.to_string(),
            None => {
                graph.errors.push(format!("unsupported node type {}", host.idname));
                return None;
            }
        }
    };
    let idx = graph.create_node(&kind, &host.name);
    let node = &mut graph.nodes[idx];
    node.properties = host.properties.clone();
    for s in &host.inputs {
        if !s.enabled { continue; }
        let mut input = ShaderInput { name: s.name.clone(),
            socket_type: convert_socket_type(s.socket_type), ..Default::default() };
        set_default_value(&mut input, s);
        node.inputs.push(input);
    }
    for s in &host.outputs {
        if !s.enabled { continue; }
        node.outputs.push(ShaderOutput { name: s.name.clone(),
            socket_type: convert_socket_type(s.socket_type) });
    }
    Some(idx)
}
/// Convert a whole tree and wire links by host node/socket names.
/// Inlined group trees are flattened by the caller into one tree.
pub fn add_nodes(graph: &mut ShaderGraph, tree: &HostNodeTree) {
    let mut index_by_name: BTreeMap<String, usize> = BTreeMap::new();
    for host in &tree.nodes {
        if let Some(idx) = add_node(graph, host) {
            index_by_name.insert(host.name.clone(), idx);
        }
    }
    for host in &tree.nodes {
        let Some(&dst) = index_by_name.get(&host.name) else { continue };
        for socket in &host.inputs {
            if let Some((from_node, from_socket)) = &socket.link_from {
                if let Some(&src) = index_by_name.get(from_node) {
                    if let Some(input) = graph.nodes[dst].input_mut(&socket.name) {
                        input.link = Some((src, from_socket.clone()));
                    }
                }
            }
        }
    }
}
pub fn add_nodes_inlined(graph: &mut ShaderGraph, trees: &[HostNodeTree]) {
    for tree in trees { add_nodes(graph, tree); }
}
pub fn store_shader_node_errors(graph: &ShaderGraph, shader: &mut Shader) {
    shader.errors.extend(graph.errors.iter().cloned());
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shader {
    pub name: String,
    pub graph: ShaderGraph,
    pub errors: Vec<String>,
    pub has_layer_attrs: bool,
    pub volume_sampling: VolumeSampling,
    pub displacement_method: DisplacementMethod,
    pub recalc_needed: bool,
}
/// Find shaders used by an id, falling back to the default shader.
pub fn find_shader<'a>(used: &[&'a Shader], default_shader: Option<&'a Shader>)
    -> Vec<&'a Shader> {
    if used.is_empty() {
        default_shader.into_iter().collect()
    } else { used.to_vec() }
}
/// View-layer attribute nodes are resolved to constant values from the
/// layer's RGBA attributes, then cleared so lookup is not retried.
pub fn resolve_view_layer_attributes(shader: &mut Shader,
                                     layer_attrs: &BTreeMap<String, [f32; 4]>) -> bool {
    let mut updated = false;
    for node in &mut shader.graph.nodes {
        if node.kind != "attribute" { continue; }
        let attr = match node.properties.get("attribute") {
            Some(SocketValue::Str(s)) => s.clone(), _ => continue };
        let (ty, real_name) = blender_attribute_name_split_type(&attr);
        if ty != ATTR_TYPE_VIEW_LAYER { continue; }
        if let Some(value) = layer_attrs.get(&real_name) {
            for output in &node.outputs {
                let _ = output;
            }
            node.properties.insert("resolved_value".into(), SocketValue::Color(*value));
            updated = true;
        }
        node.properties.insert("attribute".into(), SocketValue::Str(String::new()));
    }
    if updated { shader.recalc_needed = true; }
    updated
}
pub fn scene_attr_needs_recalc(shader: &Shader, scene_recalc: bool,
                               world_recalc: bool, camera_recalc: bool) -> bool {
    shader.has_layer_attrs && (scene_recalc || world_recalc || camera_recalc)
}
/// Material/world/light sync records: shader per datablock, rebuilt when
/// the tree changed or everything is being updated.
#[derive(Clone, Debug, Default)]
pub struct ShaderSync {
    pub shaders: BTreeMap<String, Shader>,
    pub world_shader: Option<Shader>,
    pub light_shaders: BTreeMap<String, Shader>,
}
impl ShaderSync {
    pub fn sync_materials(&mut self, materials: &[(String, HostNodeTree, bool)],
                          update_all: bool) {
        for (name, tree, changed) in materials {
            if update_all || *changed || !self.shaders.contains_key(name) {
                let mut graph = ShaderGraph::default();
                add_nodes(&mut graph, tree);
                let mut shader = Shader { name: name.clone(), graph, ..Default::default() };
                let errors = shader.graph.errors.clone();
                shader.errors = errors;
                self.shaders.insert(name.clone(), shader);
            }
        }
    }
    pub fn sync_world(&mut self, tree: Option<&HostNodeTree>, use_custom: bool,
                      background_strength: f32) {
        match tree {
            Some(tree) if use_custom => {
                let mut graph = ShaderGraph::default();
                add_nodes(&mut graph, tree);
                self.world_shader = Some(Shader { name: "world".into(), graph,
                                                  ..Default::default() });
            }
            _ => {
                let mut graph = ShaderGraph::default();
                let idx = graph.create_node("background", "Background");
                graph.nodes[idx].properties.insert("strength".into(),
                    SocketValue::Float(background_strength));
                self.world_shader = Some(Shader { name: "world".into(), graph,
                                                  ..Default::default() });
            }
        }
    }
    pub fn sync_lights(&mut self, lights: &[(String, Option<HostNodeTree>, f32)]) {
        for (name, tree, strength) in lights {
            let mut graph = ShaderGraph::default();
            match tree {
                Some(tree) => add_nodes(&mut graph, tree),
                None => {
                    let idx = graph.create_node("emission", "Emission");
                    graph.nodes[idx].properties.insert("strength".into(),
                        SocketValue::Float(*strength));
                }
            }
            self.light_shaders.insert(name.clone(),
                Shader { name: name.clone(), graph, ..Default::default() });
        }
    }
    pub fn sync_shaders(&mut self, materials: &[(String, HostNodeTree, bool)],
                        update_all: bool) {
        self.sync_materials(materials, update_all);
    }
    pub fn sync_nodes(&mut self, shader_name: &str, tree: &HostNodeTree) {
        let mut graph = ShaderGraph::default();
        add_nodes(&mut graph, tree);
        self.shaders.insert(shader_name.to_string(),
            Shader { name: shader_name.into(), graph, ..Default::default() });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn socket(name: &str, ty: HostSocketType) -> HostSocket {
        HostSocket { name: name.into(), identifier: name.into(), socket_type: ty,
                     enabled: true, ..Default::default() }
    }
    #[test] fn converts_tree_and_links() {
        let mut diffuse = HostNode { name: "Diffuse".into(),
            idname: "ShaderNodeBsdfDiffuse".into(), ..Default::default() };
        diffuse.inputs.push(socket("Color", HostSocketType::Rgba));
        diffuse.outputs.push(socket("BSDF", HostSocketType::Shader));
        let mut mix = HostNode { name: "Mix".into(), idname: "ShaderNodeMixShader".into(),
                                 ..Default::default() };
        let mut in1 = socket("Shader", HostSocketType::Shader);
        in1.link_from = Some(("Diffuse".into(), "BSDF".into()));
        mix.inputs.push(in1);
        let tree = HostNodeTree { name: "Mat".into(), nodes: vec![diffuse, mix] };
        let mut graph = ShaderGraph::default();
        add_nodes(&mut graph, &tree);
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.nodes[0].kind, "diffuse_bsdf");
        assert_eq!(graph.nodes[1].inputs[0].link, Some((0, "BSDF".to_string())));
        assert_eq!(graph.nodes[0].inputs[0].socket_type, SocketType::Color);
    }
    #[test] fn attribute_type_round_trip_and_layer_resolution() {
        let encoded = blender_attribute_name_add_type("myattr", ATTR_TYPE_VIEW_LAYER);
        assert_eq!(blender_attribute_name_split_type(&encoded),
                   (ATTR_TYPE_VIEW_LAYER, "myattr".to_string()));
        let mut shader = Shader { has_layer_attrs: true, ..Default::default() };
        let idx = shader.graph.create_node("attribute", "Attr");
        shader.graph.nodes[idx].properties.insert("attribute".into(),
            SocketValue::Str(encoded));
        let attrs = BTreeMap::from([("myattr".to_string(), [1.0, 0.0, 0.0, 1.0])]);
        assert!(resolve_view_layer_attributes(&mut shader, &attrs));
        assert!(scene_attr_needs_recalc(&shader, false, true, false));
    }
    #[test] fn unknown_node_records_error_and_mix_variants() {
        let mut graph = ShaderGraph::default();
        let bogus = HostNode { name: "X".into(), idname: "ShaderNodeBogus".into(),
                               ..Default::default() };
        assert!(add_node(&mut graph, &bogus).is_none() && graph.errors.len() == 1);
        let mut mix = HostNode { name: "M".into(), idname: "ShaderNodeMix".into(),
                                 ..Default::default() };
        mix.properties.insert("data_type".into(), SocketValue::Str("vector".into()));
        mix.properties.insert("factor_mode".into(), SocketValue::Str("non_uniform".into()));
        let idx = add_node(&mut graph, &mix).unwrap();
        assert_eq!(graph.nodes[idx].kind, "mix_vector_non_uniform");
    }
}

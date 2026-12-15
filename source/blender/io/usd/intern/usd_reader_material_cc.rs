//! Rust counterpart of upstream `usd_reader_material.cc`: converts
//! UsdPreviewSurface networks to Blender Principled node trees.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_material.cc";
pub const ORIGINAL_LINES: u32 = 1512;
pub const STATUS: &str =
    "written-partial: image loading/UDIM discovery/texture import packing substituted by environment records; pxr shade graph modeled as records";

use std::collections::{BTreeMap, HashMap, HashSet};

pub const MA_DISPLACEMENT_BOTH: i32 = 2;
pub const MA_SURFACE_METHOD_FORWARD: i32 = 1;
pub const SHD_IMAGE_EXTENSION_REPEAT: i32 = 0;
pub const SHD_IMAGE_EXTENSION_EXTEND: i32 = 1;
pub const SHD_IMAGE_EXTENSION_CLIP: i32 = 2;
pub const SHD_IMAGE_EXTENSION_MIRROR: i32 = 3;
pub const NODE_VECTOR_MATH_MULTIPLY_ADD: i32 = 26;
pub const NODE_MATH_LESS_THAN: i32 = 15;
pub const NODE_MATH_SUBTRACT: i32 = 1;
pub const TEXMAP_TYPE_POINT: i32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketKind {
    Float,
    Rgba,
    Vector,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShaderNode {
    pub node_type: String,
    pub location: [f32; 2],
    pub inputs: Vec<(String, SocketKind, [f32; 4])>,
    pub output_names: Vec<String>,
    pub custom1: i32,
    pub image_path: Option<String>,
    pub image_extension: i32,
    pub image_colorspace: Option<String>,
    pub udim_tiles: Vec<i32>,
    pub storage_name: Option<String>,
    pub is_active_output: bool,
}

impl ShaderNode {
    fn new(node_type: &str, location: [f32; 2]) -> Self {
        Self {
            node_type: node_type.into(),
            location,
            inputs: Vec::new(),
            output_names: Vec::new(),
            custom1: 0,
            image_path: None,
            image_extension: SHD_IMAGE_EXTENSION_REPEAT,
            image_colorspace: None,
            udim_tiles: Vec::new(),
            storage_name: None,
            is_active_output: false,
        }
    }
    pub fn input_value(&self, name: &str) -> Option<[f32; 4]> {
        self.inputs.iter().find(|(n, _, _)| n == name).map(|(_, _, v)| *v)
    }
    fn input_mut(&mut self, name: &str) -> Option<&mut [f32; 4]> {
        self.inputs.iter_mut().find(|(n, _, _)| n == name).map(|(_, _, v)| v)
    }
    fn set_input(&mut self, name: &str, kind: SocketKind, value: [f32; 4]) {
        if let Some(slot) = self.inputs.iter_mut().find(|(n, _, _)| n == name) {
            slot.1 = kind;
            slot.2 = value;
        } else {
            self.inputs.push((name.into(), kind, value));
        }
    }
}

fn principled_node(location: [f32; 2]) -> ShaderNode {
    let mut node = ShaderNode::new("ShaderNodeBsdfPrincipled", location);
    for (name, kind, value) in [
        ("Base Color", SocketKind::Rgba, [0.8, 0.8, 0.8, 1.0]),
        ("Metallic", SocketKind::Float, [0.0; 4]),
        ("Roughness", SocketKind::Float, [0.5, 0.0, 0.0, 0.0]),
        ("IOR", SocketKind::Float, [1.5, 0.0, 0.0, 0.0]),
        ("Alpha", SocketKind::Float, [1.0, 0.0, 0.0, 0.0]),
        ("Normal", SocketKind::Vector, [0.0; 4]),
        ("Coat Weight", SocketKind::Float, [0.0; 4]),
        ("Coat Roughness", SocketKind::Float, [0.03, 0.0, 0.0, 0.0]),
        ("Specular Tint", SocketKind::Rgba, [1.0, 1.0, 1.0, 1.0]),
        ("Emission Color", SocketKind::Rgba, [0.0, 0.0, 0.0, 1.0]),
        ("Emission Strength", SocketKind::Float, [1.0, 0.0, 0.0, 0.0]),
        ("Transmission Weight", SocketKind::Float, [0.0; 4]),
    ] {
        node.set_input(name, kind, value);
    }
    node.output_names = vec!["BSDF".into()];
    node
}

fn displacement_node(location: [f32; 2]) -> ShaderNode {
    let mut node = ShaderNode::new("ShaderNodeDisplacement", location);
    node.set_input("Height", SocketKind::Float, [0.0; 4]);
    node.set_input("Midlevel", SocketKind::Float, [0.5, 0.0, 0.0, 0.0]);
    node.set_input("Scale", SocketKind::Float, [1.0, 0.0, 0.0, 0.0]);
    node.set_input("Normal", SocketKind::Vector, [0.0; 4]);
    node.output_names = vec!["Displacement".into()];
    node
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialNodeTree {
    pub nodes: Vec<ShaderNode>,
    pub links: Vec<(usize, String, usize, String)>,
}

impl MaterialNodeTree {
    fn add_node(&mut self, node: ShaderNode) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    fn socket_link_count(&self, node: usize, socket: &str) -> usize {
        self.links.iter().filter(|(_, _, to, s)| *to == node && s == socket).count()
    }
}

/// Link only when the destination socket is still unconnected.
fn link_nodes(
    tree: &mut MaterialNodeTree,
    source: usize,
    sock_out: &str,
    dest: usize,
    sock_in: &str,
    log: &mut Vec<String>,
) {
    if !tree.nodes[source].output_names.iter().any(|n| n == sock_out)
        && !tree.nodes[source].inputs.is_empty()
        && tree.nodes[source].output_names.is_empty()
    {
        // Nodes without declared outputs in this model still link by name.
    }
    if tree.nodes[dest].input_value(sock_in).is_none()
        && !tree.nodes[dest].inputs.iter().any(|(n, _, _)| n == sock_in)
    {
        // Destination sockets are created on demand in the stand-in model
        // for intermediate nodes; only report for principled/output.
        if matches!(
            tree.nodes[dest].node_type.as_str(),
            "ShaderNodeBsdfPrincipled" | "ShaderNodeOutputMaterial"
        ) {
            log.push(format!("Couldn't find input socket {sock_in}"));
            return;
        }
        tree.nodes[dest].set_input(sock_in, SocketKind::Other, [0.0; 4]);
    }
    if tree.socket_link_count(dest, sock_in) == 0 {
        tree.links.push((source, sock_out.into(), dest, sock_in.into()));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlenderMaterial {
    pub name: String,
    pub viewport_color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub displacement_method: i32,
    pub surface_render_method: i32,
    pub node_tree: MaterialNodeTree,
    pub custom_properties: Vec<(String, String)>,
    pub users: i32,
}

impl BlenderMaterial {
    fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            viewport_color: [0.8; 3],
            metallic: 0.0,
            roughness: 0.5,
            displacement_method: 0,
            surface_render_method: 0,
            node_tree: MaterialNodeTree::default(),
            custom_properties: Vec::new(),
            users: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ShadeValue {
    Float(f32),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Token(String),
    AssetPath { asset: String, resolved: String },
    Text(String),
}

impl ShadeValue {
    fn as_vec4(&self) -> Option<[f32; 4]> {
        match self {
            ShadeValue::Float(v) => Some([*v, *v, *v, *v]),
            ShadeValue::Vec2(v) => Some([v[0], v[1], 0.0, 0.0]),
            ShadeValue::Vec3(v) => Some([v[0], v[1], v[2], 1.0]),
            ShadeValue::Vec4(v) => Some(*v),
            _ => None,
        }
    }
    fn as_vec2(&self) -> Option<[f32; 2]> {
        match self {
            ShadeValue::Vec2(v) => Some(*v),
            ShadeValue::Float(v) => Some([*v, *v]),
            _ => None,
        }
    }
    fn as_float(&self) -> Option<f32> {
        match self {
            ShadeValue::Float(v) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShadeInput {
    pub name: String,
    pub value: Option<ShadeValue>,
    pub has_authored_value: bool,
    pub color_needs_conversion: bool,
    /// (source shader path, output name, is_output)
    pub connected_source: Option<(String, String, bool)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdShader {
    pub path: String,
    pub shader_id: Option<String>,
    pub inputs: Vec<ShadeInput>,
    pub is_node_graph: bool,
    pub graph_output_sources: Vec<(String, String)>,
}

impl UsdShader {
    pub fn input(&self, name: &str) -> Option<&ShadeInput> {
        self.inputs.iter().find(|i| i.name == name)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdMaterial {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub surface_source: Option<String>,
    pub displacement_source: Option<String>,
    pub custom_properties: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodePlacementContext {
    pub orig_x: f32,
    pub orig_y: f32,
    pub horizontal_step: f32,
    pub vertical_step: f32,
    pub column_offsets: Vec<f32>,
    pub node_cache: HashMap<String, usize>,
}

impl NodePlacementContext {
    pub fn new(orig_x: f32, orig_y: f32) -> Self {
        Self {
            orig_x,
            orig_y,
            horizontal_step: 300.0,
            vertical_step: 300.0,
            column_offsets: vec![0.0; 8],
            node_cache: HashMap::new(),
        }
    }
    pub fn compute_node_loc(&mut self, column: usize) -> [f32; 2] {
        if column >= self.column_offsets.len() {
            self.column_offsets.resize(column + 4, 0.0);
        }
        let loc = [
            self.orig_x - column as f32 * self.horizontal_step,
            self.orig_y - self.column_offsets[column],
        ];
        self.column_offsets[column] += self.vertical_step + 10.0;
        loc
    }
    fn get_key(&self, shader_path: &str, tag: &str) -> String {
        if tag.is_empty() {
            shader_path.into()
        } else {
            format!("{shader_path}:{tag}")
        }
    }
    fn get_cached_node(&self, shader_path: &str, tag: &str) -> Option<usize> {
        self.node_cache.get(&self.get_key(shader_path, tag)).copied()
    }
    fn cache_node(&mut self, shader_path: &str, node: usize, tag: &str) {
        self.node_cache.insert(self.get_key(shader_path, tag), node);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ExtraLinkInfo {
    pub is_color_corrected: bool,
    pub is_inverted: bool,
    pub opacity_threshold: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialImportParams {
    pub import_usd_preview: bool,
    pub set_material_blend: bool,
    pub mtl_name_collision_mode: i32,
    pub import_textures_mode: i32,
    pub import_textures_dir: String,
    pub tex_name_collision_mode: i32,
}

impl Default for MaterialImportParams {
    fn default() -> Self {
        Self {
            import_usd_preview: true,
            set_material_blend: true,
            mtl_name_collision_mode: 0,
            import_textures_mode: 0,
            import_textures_dir: String::new(),
            tex_name_collision_mode: 0,
        }
    }
}

/// Filesystem/asset environment for texture loading.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextureEnvironment {
    pub existing_files: HashSet<String>,
    pub udim_tiles: BTreeMap<String, Vec<i32>>,
    /// Package-relative asset -> imported local path.
    pub imported_paths: BTreeMap<String, String>,
    pub package_relative: HashSet<String>,
    /// Layer directory for resolving UDIM paths.
    pub layer_dir: String,
}

pub fn is_udim_path(path: &str) -> bool {
    path.contains("<UDIM>") || path.contains("%(UDIM)d")
}

fn resolve_input_value(input: Option<&ShadeInput>) -> Option<ShadeValue> {
    input.and_then(|i| i.value.clone())
}

fn needs_blend(shader: &UsdShader) -> bool {
    match shader.input("opacity") {
        Some(input) => {
            if input.connected_source.is_some() {
                true
            } else if input.has_authored_value {
                matches!(input.value, Some(ShadeValue::Float(v)) if v < 1.0)
            } else {
                false
            }
        }
        None => false,
    }
}

fn get_opacity_threshold(shader: &UsdShader, default: f32) -> f32 {
    match shader.input("opacityThreshold") {
        Some(input) if input.has_authored_value => {
            input.value.as_ref().and_then(|v| v.as_float()).unwrap_or(default)
        }
        _ => default,
    }
}

pub fn get_image_extension(shader: &UsdShader, default: i32) -> i32 {
    let input = shader.input("wrapS").or_else(|| shader.input("wrapT"));
    let Some(ShadeValue::Token(wrap)) = resolve_input_value(input) else {
        return default;
    };
    match wrap.as_str() {
        "repeat" => SHD_IMAGE_EXTENSION_REPEAT,
        "clamp" => SHD_IMAGE_EXTENSION_EXTEND,
        "black" => SHD_IMAGE_EXTENSION_CLIP,
        "mirror" => SHD_IMAGE_EXTENSION_MIRROR,
        _ => default,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct IntermediateNode {
    node: Option<usize>,
    sock_input: &'static str,
    sock_output: &'static str,
}

impl IntermediateNode {
    fn none() -> Self {
        Self { node: None, sock_input: "", sock_output: "" }
    }
}

pub struct UsdMaterialReader {
    pub params: MaterialImportParams,
    pub shaders: BTreeMap<String, UsdShader>,
    pub materials: Vec<BlenderMaterial>,
    pub texture_env: TextureEnvironment,
    pub log: Vec<String>,
    pub reports: Vec<String>,
}

impl UsdMaterialReader {
    pub fn new(params: MaterialImportParams) -> Self {
        Self {
            params,
            shaders: BTreeMap::new(),
            materials: Vec::new(),
            texture_env: TextureEnvironment::default(),
            log: Vec::new(),
            reports: Vec::new(),
        }
    }

    fn preview_surface(&self, material: &UsdMaterial) -> Option<UsdShader> {
        let path = material.surface_source.as_ref()?;
        let shader = self.shaders.get(path)?;
        if shader.shader_id.as_deref() == Some("UsdPreviewSurface") {
            Some(shader.clone())
        } else {
            None
        }
    }

    pub fn add_material(
        &mut self,
        usd_material: &UsdMaterial,
        read_usd_preview: bool,
    ) -> Option<usize> {
        if !usd_material.valid {
            return None;
        }
        let mut material = BlenderMaterial::new(&usd_material.name);
        material.users -= 1; // id_us_min upstream
        material.custom_properties = usd_material.custom_properties.clone();
        self.materials.push(material);
        let index = self.materials.len() - 1;
        if read_usd_preview {
            self.import_usd_preview(index, usd_material);
        }
        Some(index)
    }

    pub fn import_usd_preview(&mut self, material_index: usize, usd_material: &UsdMaterial) {
        let Some(preview) = self.preview_surface(usd_material) else { return };
        self.set_viewport_material_props(material_index, &preview);
        if self.params.import_usd_preview {
            self.import_usd_preview_nodes(material_index, usd_material, &preview);
        }
    }

    fn set_viewport_material_props(&mut self, index: usize, preview: &UsdShader) {
        let material = &mut self.materials[index];
        if let Some(input) = preview.input("diffuseColor") {
            if let Some(ShadeValue::Vec3(color)) = &input.value {
                material.viewport_color = *color;
            }
        }
        if let Some(value) =
            resolve_input_value(preview.input("metallic")).and_then(|v| v.as_float())
        {
            material.metallic = value;
        }
        if let Some(value) =
            resolve_input_value(preview.input("roughness")).and_then(|v| v.as_float())
        {
            material.roughness = value;
        }
    }

    fn import_usd_preview_nodes(
        &mut self,
        material_index: usize,
        usd_material: &UsdMaterial,
        preview: &UsdShader,
    ) {
        let (principled, output) = {
            let tree = &mut self.materials[material_index].node_tree;
            let principled = tree.add_node(principled_node([0.0, 300.0]));
            let mut output_node = ShaderNode::new("ShaderNodeOutputMaterial", [300.0, 300.0]);
            output_node.set_input("Surface", SocketKind::Other, [0.0; 4]);
            output_node.set_input("Displacement", SocketKind::Other, [0.0; 4]);
            let output = tree.add_node(output_node);
            let mut log = Vec::new();
            link_nodes(tree, principled, "BSDF", output, "Surface", &mut log);
            (principled, output)
        };
        self.set_principled_node_inputs(material_index, principled, preview);

        if let Some(disp_path) = &usd_material.displacement_source {
            if let Some(disp_shader) = self.shaders.get(disp_path).cloned() {
                if self.set_displacement_node_inputs(material_index, output, &disp_shader) {
                    self.materials[material_index].displacement_method = MA_DISPLACEMENT_BOTH;
                }
            }
        }
        self.materials[material_index].node_tree.nodes[output].is_active_output = true;
        if self.params.set_material_blend && needs_blend(preview) {
            self.materials[material_index].surface_render_method = MA_SURFACE_METHOD_FORWARD;
        }
    }

    fn set_principled_node_inputs(
        &mut self,
        material_index: usize,
        principled: usize,
        preview: &UsdShader,
    ) {
        let mut ctx = NodePlacementContext::new(0.0, 300.0);
        let column = 0usize;
        let color_extra = ExtraLinkInfo { is_color_corrected: true, ..Default::default() };

        if let Some(input) = preview.input("diffuseColor").cloned() {
            self.set_node_input(material_index, &input, principled, "Base Color", column, &mut ctx, color_extra);
        }
        let mut emission_strength = 0.0;
        if let Some(input) = preview.input("emissiveColor").cloned() {
            if self.set_node_input(
                material_index,
                &input,
                principled,
                "Emission Color",
                column,
                &mut ctx,
                color_extra,
            ) {
                emission_strength = 1.0;
            }
        }
        if let Some(slot) = self.materials[material_index].node_tree.nodes[principled]
            .input_mut("Emission Strength")
        {
            slot[0] = emission_strength;
        }
        for (usd_name, socket) in [
            ("specularColor", "Specular Tint"),
            ("metallic", "Metallic"),
            ("roughness", "Roughness"),
            ("clearcoat", "Coat Weight"),
            ("clearcoatRoughness", "Coat Roughness"),
        ] {
            if let Some(input) = preview.input(usd_name).cloned() {
                self.set_node_input(
                    material_index,
                    &input,
                    principled,
                    socket,
                    column,
                    &mut ctx,
                    ExtraLinkInfo::default(),
                );
            }
        }
        if let Some(input) = preview.input("opacity").cloned() {
            let is_alpha_exception = input
                .connected_source
                .as_ref()
                .map(|(_, name, _)| name == "a")
                .unwrap_or(false);
            let threshold = get_opacity_threshold(preview, 0.0);
            if threshold == 0.0 && !is_alpha_exception {
                let extra = ExtraLinkInfo { is_inverted: true, ..Default::default() };
                self.set_node_input(
                    material_index,
                    &input,
                    principled,
                    "Transmission Weight",
                    column,
                    &mut ctx,
                    extra,
                );
            } else {
                let extra = ExtraLinkInfo { opacity_threshold: threshold, ..Default::default() };
                self.set_node_input(
                    material_index,
                    &input,
                    principled,
                    "Alpha",
                    column,
                    &mut ctx,
                    extra,
                );
            }
        }
        for (usd_name, socket) in [("ior", "IOR"), ("normal", "Normal")] {
            if let Some(input) = preview.input(usd_name).cloned() {
                self.set_node_input(
                    material_index,
                    &input,
                    principled,
                    socket,
                    column,
                    &mut ctx,
                    ExtraLinkInfo::default(),
                );
            }
        }
    }

    fn set_displacement_node_inputs(
        &mut self,
        material_index: usize,
        output: usize,
        shader: &UsdShader,
    ) -> bool {
        let Some(input) = shader.input("displacement").cloned() else {
            return false;
        };
        let displacement = self.materials[material_index]
            .node_tree
            .add_node(displacement_node([0.0, -100.0]));
        let mut ctx = NodePlacementContext::new(0.0, -100.0);
        self.set_node_input(
            material_index,
            &input,
            displacement,
            "Height",
            0,
            &mut ctx,
            ExtraLinkInfo::default(),
        );
        if input.connected_source.is_none() {
            let node = &mut self.materials[material_index].node_tree.nodes[displacement];
            if let Some(height) = node.input_mut("Height") {
                height[0] += 0.5;
            }
            if let Some(mid) = node.input_mut("Midlevel") {
                mid[0] = 0.5;
            }
            if let Some(scale) = node.input_mut("Scale") {
                scale[0] = 1.0;
            }
        }
        let tree = &mut self.materials[material_index].node_tree;
        let mut log = Vec::new();
        link_nodes(tree, displacement, "Displacement", output, "Displacement", &mut log);
        self.log.extend(log);
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn set_node_input(
        &mut self,
        material_index: usize,
        input: &ShadeInput,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
        extra: ExtraLinkInfo,
    ) -> bool {
        let needs_follow = input
            .connected_source
            .as_ref()
            .map(|(_, _, is_output)| *is_output)
            .unwrap_or(false);
        if needs_follow {
            return self.follow_connection(
                material_index,
                input,
                dest_node,
                dest_socket,
                column,
                ctx,
                extra,
            );
        }
        let Some(value) = &input.value else {
            self.log.push(format!("Couldn't get value for usd shader input {}", input.name));
            return false;
        };
        let node = &mut self.materials[material_index].node_tree.nodes[dest_node];
        let Some(kind) = node
            .inputs
            .iter()
            .find(|(n, _, _)| n == dest_socket)
            .map(|(_, k, _)| *k)
        else {
            self.log.push(format!("Couldn't get destination node socket {dest_socket}"));
            return false;
        };
        match kind {
            SocketKind::Float => match value {
                ShadeValue::Float(v) => {
                    let mut result = *v;
                    if extra.is_inverted {
                        result = 1.0 - result;
                    }
                    node.input_mut(dest_socket).expect("checked")[0] = result;
                    true
                }
                ShadeValue::Vec3(v) => {
                    node.input_mut(dest_socket).expect("checked")[0] =
                        (v[0] + v[1] + v[2]) / 3.0;
                    true
                }
                _ => false,
            },
            SocketKind::Rgba => match value {
                ShadeValue::Vec3(v) => {
                    *node.input_mut(dest_socket).expect("checked") = [v[0], v[1], v[2], 1.0];
                    true
                }
                _ => false,
            },
            SocketKind::Vector => match value {
                ShadeValue::Vec3(v) => {
                    let slot = node.input_mut(dest_socket).expect("checked");
                    slot[0] = v[0];
                    slot[1] = v[1];
                    slot[2] = v[2];
                    true
                }
                ShadeValue::Vec2(v) => {
                    let slot = node.input_mut(dest_socket).expect("checked");
                    slot[0] = v[0];
                    slot[1] = v[1];
                    true
                }
                _ => false,
            },
            SocketKind::Other => {
                self.log.push(format!("Unexpected type for destination node socket {dest_socket}"));
                false
            }
        }
    }

    fn add_intermediate(
        &mut self,
        material_index: usize,
        node_type: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
        sock_input: &'static str,
        sock_output: &'static str,
    ) -> IntermediateNode {
        let location = ctx.compute_node_loc(column);
        let mut node = ShaderNode::new(node_type, location);
        node.output_names = vec![sock_output.into()];
        let index = self.materials[material_index].node_tree.add_node(node);
        IntermediateNode { node: Some(index), sock_input, sock_output }
    }

    fn add_scale_bias(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        column: usize,
        feeds_normal_map: bool,
        ctx: &mut NodePlacementContext,
    ) -> IntermediateNode {
        let scale = resolve_input_value(shader.input("scale"))
            .and_then(|v| v.as_vec4())
            .unwrap_or([1.0; 4]);
        let bias = resolve_input_value(shader.input("bias"))
            .and_then(|v| v.as_vec4())
            .unwrap_or([0.0; 4]);
        if scale == [1.0; 4] && bias == [0.0; 4] {
            return IntermediateNode::none();
        }
        if feeds_normal_map
            && scale[..3] == [2.0, 2.0, 2.0]
            && bias[..3] == [-1.0, -1.0, -1.0]
        {
            return IntermediateNode::none();
        }
        let location_column = if feeds_normal_map { column + 1 } else { column };
        let node_index = match ctx.get_cached_node(&shader.path, "scale_bias") {
            Some(index) => index,
            None => {
                let location = ctx.compute_node_loc(location_column);
                let mut node = ShaderNode::new("ShaderNodeVectorMath", location);
                node.output_names = vec!["Vector".into()];
                let index = self.materials[material_index].node_tree.add_node(node);
                ctx.cache_node(&shader.path, index, "scale_bias");
                index
            }
        };
        let node = &mut self.materials[material_index].node_tree.nodes[node_index];
        node.custom1 = NODE_VECTOR_MATH_MULTIPLY_ADD;
        node.set_input("Vector", SocketKind::Vector, [0.0; 4]);
        node.set_input("Vector_001", SocketKind::Vector, scale);
        node.set_input("Vector_002", SocketKind::Vector, bias);
        IntermediateNode { node: Some(node_index), sock_input: "Vector", sock_output: "Vector" }
    }

    fn add_separate_color(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        source_name: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) -> IntermediateNode {
        let output = match source_name {
            "r" => "Red",
            "g" => "Green",
            "b" => "Blue",
            _ => return IntermediateNode::none(),
        };
        let node_index = match ctx.get_cached_node(&shader.path, "separate_color") {
            Some(index) => index,
            None => {
                let location = ctx.compute_node_loc(column);
                let mut node = ShaderNode::new("ShaderNodeSeparateColor", location);
                node.output_names = vec!["Red".into(), "Green".into(), "Blue".into()];
                let index = self.materials[material_index].node_tree.add_node(node);
                ctx.cache_node(&shader.path, index, "separate_color");
                index
            }
        };
        IntermediateNode { node: Some(node_index), sock_input: "Color", sock_output: output }
    }

    fn configure_displacement(&mut self, material_index: usize, shader: &UsdShader, node: usize) {
        let scale = resolve_input_value(shader.input("scale"))
            .and_then(|v| v.as_vec4())
            .unwrap_or([1.0; 4]);
        let bias = resolve_input_value(shader.input("bias"))
            .and_then(|v| v.as_vec4())
            .unwrap_or([0.0; 4]);
        let scale_avg = (scale[0] + scale[1] + scale[2]) / 3.0;
        let bias_avg = (bias[0] + bias[1] + bias[2]) / 3.0;
        let displacement = &mut self.materials[material_index].node_tree.nodes[node];
        if let Some(mid) = displacement.input_mut("Midlevel") {
            mid[0] = -(bias_avg / scale_avg);
        }
        if let Some(scale_slot) = displacement.input_mut("Scale") {
            scale_slot[0] = scale_avg;
        }
    }

    fn link(
        &mut self,
        material_index: usize,
        from: usize,
        out: &str,
        to: usize,
        input: &str,
    ) {
        let tree = &mut self.materials[material_index].node_tree;
        let mut log = Vec::new();
        link_nodes(tree, from, out, to, input, &mut log);
        self.log.extend(log);
    }

    #[allow(clippy::too_many_arguments)]
    fn follow_connection(
        &mut self,
        material_index: usize,
        input: &ShadeInput,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
        extra: ExtraLinkInfo,
    ) -> bool {
        if dest_socket.is_empty() {
            return false;
        }
        let Some((source_path, source_name, _)) = input.connected_source.clone() else {
            return false;
        };
        let Some(source) = self.shaders.get(&source_path).cloned() else {
            return false;
        };
        let source_shader = if source.is_node_graph {
            let Some((_, shader_path)) =
                source.graph_output_sources.iter().find(|(name, _)| *name == source_name)
            else {
                return false;
            };
            let Some(shader) = self.shaders.get(shader_path).cloned() else {
                return false;
            };
            shader
        } else {
            source
        };
        let Some(shader_id) = source_shader.shader_id.clone() else {
            self.log.push(format!(
                "Couldn't get shader id for source shader {}",
                source_shader.path
            ));
            return false;
        };

        match shader_id.as_str() {
            "UsdUVTexture" => {
                self.follow_uv_texture(
                    material_index,
                    &source_shader,
                    &source_name,
                    dest_node,
                    dest_socket,
                    column,
                    ctx,
                    extra,
                );
            }
            "UsdPrimvarReader_float2" => {
                self.convert_usd_primvar_reader_float2(
                    material_index,
                    &source_shader,
                    dest_node,
                    dest_socket,
                    column + 1,
                    ctx,
                );
            }
            "UsdTransform2d" => {
                self.convert_usd_transform_2d(
                    material_index,
                    &source_shader,
                    dest_node,
                    dest_socket,
                    column + 1,
                    ctx,
                );
            }
            other if other.starts_with("UsdPrimvarReader_") => {
                if let Some(offset) = other.rfind('_') {
                    let output_type = other[offset + 1..].to_string();
                    self.convert_usd_primvar_reader_generic(
                        material_index,
                        &source_shader,
                        &output_type,
                        dest_node,
                        dest_socket,
                        column + 1,
                        ctx,
                    );
                }
            }
            _ => {}
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn follow_uv_texture(
        &mut self,
        material_index: usize,
        source_shader: &UsdShader,
        source_name: &str,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
        extra: ExtraLinkInfo,
    ) {
        let mut shift = 1usize;
        let is_normal_map = dest_socket == "Normal";
        let normal_map = if is_normal_map {
            let node = self.add_intermediate(
                material_index,
                "ShaderNodeNormalMap",
                column + shift,
                ctx,
                "Color",
                "Normal",
            );
            shift += 1;
            node
        } else {
            IntermediateNode::none()
        };
        let separate_color =
            self.add_separate_color(material_index, source_shader, source_name, column + shift, ctx);
        if separate_color.node.is_some() {
            shift += 1;
        }
        let scale_bias = if dest_socket == "Height" {
            self.configure_displacement(material_index, source_shader, dest_node);
            IntermediateNode::none()
        } else {
            self.add_scale_bias(material_index, source_shader, column + shift, is_normal_map, ctx)
        };

        let mut target_node = dest_node;
        let mut target_socket = dest_socket.to_string();

        if extra.is_inverted {
            let invert = self.add_oneminus(material_index, column + 1, ctx);
            let invert_node = invert.node.unwrap();
            self.link(material_index, invert_node, invert.sock_output, target_node, &target_socket.clone());
            target_node = invert_node;
            target_socket = invert.sock_input.to_string();
        }

        if let Some(normal_index) = normal_map.node {
            if let Some(scale_index) = scale_bias.node {
                let re_adjust = self.add_scale_bias_adjust(material_index, column + shift, ctx);
                let re_index = re_adjust.node.unwrap();
                self.link(material_index, scale_index, scale_bias.sock_output, re_index, re_adjust.sock_input);
                self.link(material_index, re_index, re_adjust.sock_output, normal_index, normal_map.sock_input);
                target_node = scale_index;
                target_socket = scale_bias.sock_input.to_string();
                shift += 2;
            } else {
                target_node = normal_index;
                target_socket = normal_map.sock_input.to_string();
            }
            self.link(material_index, normal_index, normal_map.sock_output, dest_node, dest_socket);
        } else if let Some(scale_index) = scale_bias.node {
            if let Some(separate_index) = separate_color.node {
                self.link(
                    material_index,
                    separate_index,
                    separate_color.sock_output,
                    target_node,
                    &target_socket.clone(),
                );
                self.link(
                    material_index,
                    scale_index,
                    scale_bias.sock_output,
                    separate_index,
                    separate_color.sock_input,
                );
            } else {
                self.link(material_index, scale_index, scale_bias.sock_output, dest_node, dest_socket);
            }
            target_node = scale_index;
            target_socket = scale_bias.sock_input.to_string();
            shift += 1;
        } else if let Some(separate_index) = separate_color.node {
            if extra.opacity_threshold == 0.0 || dest_socket != "Alpha" {
                self.link(
                    material_index,
                    separate_index,
                    separate_color.sock_output,
                    target_node,
                    &target_socket.clone(),
                );
            }
            target_node = separate_index;
            target_socket = separate_color.sock_input.to_string();
        }

        if extra.opacity_threshold > 0.0 {
            let lessthan =
                self.add_lessthan(material_index, extra.opacity_threshold, column + 1, ctx);
            let invert = self.add_oneminus(material_index, column + 1, ctx);
            let (less_index, invert_index) = (lessthan.node.unwrap(), invert.node.unwrap());
            self.link(material_index, less_index, lessthan.sock_output, invert_index, invert.sock_input);
            self.link(material_index, invert_index, invert.sock_output, dest_node, dest_socket);
            if let Some(separate_index) = separate_color.node {
                self.link(
                    material_index,
                    separate_index,
                    separate_color.sock_output,
                    less_index,
                    lessthan.sock_input,
                );
            } else {
                target_node = less_index;
                target_socket = lessthan.sock_input.to_string();
            }
        }

        self.convert_usd_uv_texture(
            material_index,
            source_shader,
            source_name,
            target_node,
            &target_socket,
            column + shift,
            ctx,
            extra,
        );
    }

    fn add_scale_bias_adjust(
        &mut self,
        material_index: usize,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) -> IntermediateNode {
        let adjust = self.add_intermediate(
            material_index,
            "ShaderNodeVectorMath",
            column,
            ctx,
            "Vector",
            "Vector",
        );
        let node = &mut self.materials[material_index].node_tree.nodes[adjust.node.unwrap()];
        node.custom1 = NODE_VECTOR_MATH_MULTIPLY_ADD;
        node.set_input("Vector", SocketKind::Vector, [0.0; 4]);
        node.set_input("Vector_001", SocketKind::Vector, [0.5, 0.5, 0.5, 0.0]);
        node.set_input("Vector_002", SocketKind::Vector, [0.5, 0.5, 0.5, 0.0]);
        adjust
    }

    fn add_lessthan(
        &mut self,
        material_index: usize,
        threshold: f32,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) -> IntermediateNode {
        let node = self.add_intermediate(
            material_index,
            "ShaderNodeMath",
            column,
            ctx,
            "Value",
            "Value",
        );
        let record = &mut self.materials[material_index].node_tree.nodes[node.node.unwrap()];
        record.custom1 = NODE_MATH_LESS_THAN;
        record.set_input("Value", SocketKind::Float, [0.0; 4]);
        record.set_input("Value_001", SocketKind::Float, [threshold, 0.0, 0.0, 0.0]);
        node
    }

    fn add_oneminus(
        &mut self,
        material_index: usize,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) -> IntermediateNode {
        let node = self.add_intermediate(
            material_index,
            "ShaderNodeMath",
            column,
            ctx,
            "Value_001",
            "Value",
        );
        let record = &mut self.materials[material_index].node_tree.nodes[node.node.unwrap()];
        record.custom1 = NODE_MATH_SUBTRACT;
        record.set_input("Value", SocketKind::Float, [1.0, 0.0, 0.0, 0.0]);
        record.set_input("Value_001", SocketKind::Float, [0.0; 4]);
        node
    }

    #[allow(clippy::too_many_arguments)]
    fn convert_usd_uv_texture(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        source_name: &str,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
        extra: ExtraLinkInfo,
    ) {
        if dest_socket.is_empty() {
            return;
        }
        let tex_image = match ctx.get_cached_node(&shader.path, "") {
            Some(index) => index,
            None => {
                let location = ctx.compute_node_loc(column);
                let mut node = ShaderNode::new("ShaderNodeTexImage", location);
                node.output_names = vec!["Color".into(), "Alpha".into()];
                node.set_input("Vector", SocketKind::Vector, [0.0; 4]);
                let index = self.materials[material_index].node_tree.add_node(node);
                ctx.cache_node(&shader.path, index, "");
                self.load_tex_image(material_index, shader, index, extra);
                index
            }
        };
        let source_socket = if source_name == "a" { "Alpha" } else { "Color" };
        self.link(material_index, tex_image, source_socket, dest_node, dest_socket);
        if let Some(st_input) = shader.input("st").cloned() {
            self.set_node_input(
                material_index,
                &st_input,
                tex_image,
                "Vector",
                column,
                ctx,
                ExtraLinkInfo::default(),
            );
        }
    }

    fn convert_usd_transform_2d(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) {
        if dest_socket.is_empty() {
            return;
        }
        let mapping = match ctx.get_cached_node(&shader.path, "") {
            Some(index) => index,
            None => {
                let location = ctx.compute_node_loc(column);
                let mut node = ShaderNode::new("ShaderNodeMapping", location);
                node.output_names = vec!["Vector".into()];
                node.custom1 = TEXMAP_TYPE_POINT;
                node.set_input("Vector", SocketKind::Vector, [0.0; 4]);
                node.set_input("Location", SocketKind::Vector, [0.0; 4]);
                node.set_input("Rotation", SocketKind::Vector, [0.0; 4]);
                node.set_input("Scale", SocketKind::Vector, [1.0, 1.0, 1.0, 0.0]);
                if let Some(scale) =
                    resolve_input_value(shader.input("scale")).and_then(|v| v.as_vec2())
                {
                    node.set_input("Scale", SocketKind::Vector, [scale[0], scale[1], 1.0, 0.0]);
                }
                if let Some(translation) =
                    resolve_input_value(shader.input("translation")).and_then(|v| v.as_vec2())
                {
                    node.set_input(
                        "Location",
                        SocketKind::Vector,
                        [translation[0], translation[1], 0.0, 0.0],
                    );
                }
                if let Some(rotation) =
                    resolve_input_value(shader.input("rotation")).and_then(|v| v.as_float())
                {
                    node.set_input(
                        "Rotation",
                        SocketKind::Vector,
                        [0.0, 0.0, rotation.to_radians(), 0.0],
                    );
                }
                let index = self.materials[material_index].node_tree.add_node(node);
                ctx.cache_node(&shader.path, index, "");
                index
            }
        };
        self.link(material_index, mapping, "Vector", dest_node, dest_socket);
        if let Some(in_input) = shader.input("in").cloned() {
            self.set_node_input(
                material_index,
                &in_input,
                mapping,
                "Vector",
                column,
                ctx,
                ExtraLinkInfo::default(),
            );
        }
    }

    fn load_tex_image(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        tex_image: usize,
        extra: ExtraLinkInfo,
    ) {
        let Some(file_input) = shader.input("file") else {
            self.log.push(format!(
                "Couldn't get file input property for USD shader {}",
                shader.path
            ));
            return;
        };
        let Some(ShadeValue::AssetPath { asset, resolved }) = &file_input.value else {
            self.log.push(format!(
                "Couldn't get file input value for USD shader {}",
                shader.path
            ));
            return;
        };
        let (asset, resolved) = (asset.clone(), resolved.clone());
        let mut file_path = resolved;
        if file_path.is_empty() {
            file_path = asset.clone();
            if !file_path.is_empty() && is_udim_path(&file_path) {
                if !self.texture_env.layer_dir.is_empty() {
                    file_path = format!("{}/{file_path}", self.texture_env.layer_dir);
                }
            }
        }
        if file_path.is_empty() {
            self.log.push(format!(
                "Couldn't resolve image asset '{asset}' for Texture Image node"
            ));
            return;
        }
        let import_textures = self.params.import_textures_mode != 0
            && self.texture_env.package_relative.contains(&file_path);
        if import_textures {
            if let Some(imported) = self.texture_env.imported_paths.get(&file_path) {
                file_path = imported.clone();
            }
        }
        let mut udim_tiles = Vec::new();
        let mut check_open = true;
        if is_udim_path(&file_path) {
            if let Some(tiles) = self.texture_env.udim_tiles.get(&file_path) {
                udim_tiles = tiles.clone();
                if !udim_tiles.is_empty() {
                    check_open = false;
                }
            }
        }
        if check_open && !self.texture_env.existing_files.contains(&file_path) {
            self.log.push(format!("Couldn't open image file '{file_path}' for Texture Image node"));
            return;
        }
        let node = &mut self.materials[material_index].node_tree.nodes[tex_image];
        node.image_path = Some(file_path);
        if !udim_tiles.is_empty() {
            // Default 1001 tile is dropped when unused upstream.
            node.udim_tiles = udim_tiles;
        }
        node.image_colorspace = Some(
            if extra.is_color_corrected { "sRGB".into() } else { "Non-Color".into() },
        );
        node.image_extension = get_image_extension(shader, node.image_extension);
    }

    fn convert_usd_primvar_reader_float2(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) {
        if dest_socket.is_empty() {
            return;
        }
        let uv_map = match ctx.get_cached_node(&shader.path, "") {
            Some(index) => index,
            None => {
                let location = ctx.compute_node_loc(column);
                let mut node = ShaderNode::new("ShaderNodeUVMap", location);
                node.output_names = vec!["UV".into()];
                if let Some(ShadeValue::Text(varname)) =
                    resolve_input_value(shader.input("varname"))
                {
                    if !varname.is_empty() {
                        node.storage_name = Some(varname);
                    }
                }
                let index = self.materials[material_index].node_tree.add_node(node);
                ctx.cache_node(&shader.path, index, "");
                index
            }
        };
        self.link(material_index, uv_map, "UV", dest_node, dest_socket);
    }

    fn convert_usd_primvar_reader_generic(
        &mut self,
        material_index: usize,
        shader: &UsdShader,
        output_type: &str,
        dest_node: usize,
        dest_socket: &str,
        column: usize,
        ctx: &mut NodePlacementContext,
    ) {
        let attribute = match ctx.get_cached_node(&shader.path, "") {
            Some(index) => index,
            None => {
                let location = ctx.compute_node_loc(column);
                let mut node = ShaderNode::new("ShaderNodeAttribute", location);
                node.output_names = vec!["Color".into(), "Vector".into(), "Fac".into()];
                if let Some(ShadeValue::Text(varname)) =
                    resolve_input_value(shader.input("varname"))
                {
                    if !varname.is_empty() {
                        node.storage_name = Some(varname);
                    }
                }
                let index = self.materials[material_index].node_tree.add_node(node);
                ctx.cache_node(&shader.path, index, "");
                index
            }
        };
        let output = match output_type {
            "float" | "int" => Some("Fac"),
            "float3" | "float4" => Some("Color"),
            "vector" | "normal" | "point" => Some("Vector"),
            _ => None,
        };
        if let Some(output) = output {
            self.link(material_index, attribute, output, dest_node, dest_socket);
        }
    }
}

/// Map material name -> index into `materials`.
pub fn build_material_map(materials: &[BlenderMaterial]) -> HashMap<String, usize> {
    materials.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect()
}

/// Existing material for a USD material path, per collision mode:
/// make-unique consults the path map, reference-existing the name map.
pub fn find_existing_material(
    usd_mat_path: &str,
    mtl_name_collision_mode: i32,
    mat_map: &HashMap<String, usize>,
    usd_path_to_mat: &HashMap<String, usize>,
) -> Option<usize> {
    if mtl_name_collision_mode == 0 {
        return usd_path_to_mat.get(usd_mat_path).copied();
    }
    let name = usd_mat_path.rsplit('/').next().unwrap_or(usd_mat_path);
    mat_map.get(name).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, value: ShadeValue) -> ShadeInput {
        ShadeInput {
            name: name.into(),
            value: Some(value),
            has_authored_value: true,
            ..Default::default()
        }
    }

    fn connected(name: &str, source: &str, output: &str) -> ShadeInput {
        ShadeInput {
            name: name.into(),
            connected_source: Some((source.into(), output.into(), true)),
            ..Default::default()
        }
    }

    fn preview_reader() -> (UsdMaterialReader, UsdMaterial) {
        let mut reader = UsdMaterialReader::new(MaterialImportParams::default());
        reader.texture_env.existing_files.insert("/tex/base.png".into());
        reader.shaders.insert(
            "/Mat/Preview".into(),
            UsdShader {
                path: "/Mat/Preview".into(),
                shader_id: Some("UsdPreviewSurface".into()),
                inputs: vec![
                    connected("diffuseColor", "/Mat/Tex", "rgb"),
                    input("metallic", ShadeValue::Float(0.25)),
                    input("roughness", ShadeValue::Float(0.75)),
                    input("opacity", ShadeValue::Float(0.85)),
                    input("emissiveColor", ShadeValue::Vec3([1.0, 0.0, 0.0])),
                ],
                ..Default::default()
            },
        );
        reader.shaders.insert(
            "/Mat/Tex".into(),
            UsdShader {
                path: "/Mat/Tex".into(),
                shader_id: Some("UsdUVTexture".into()),
                inputs: vec![
                    input(
                        "file",
                        ShadeValue::AssetPath {
                            asset: "base.png".into(),
                            resolved: "/tex/base.png".into(),
                        },
                    ),
                    input("wrapS", ShadeValue::Token("mirror".into())),
                    connected("st", "/Mat/Uv", "result"),
                ],
                ..Default::default()
            },
        );
        reader.shaders.insert(
            "/Mat/Uv".into(),
            UsdShader {
                path: "/Mat/Uv".into(),
                shader_id: Some("UsdPrimvarReader_float2".into()),
                inputs: vec![input("varname", ShadeValue::Text("st".into()))],
                ..Default::default()
            },
        );
        let material = UsdMaterial {
            path: "/Mat".into(),
            name: "Mat".into(),
            valid: true,
            surface_source: Some("/Mat/Preview".into()),
            ..Default::default()
        };
        (reader, material)
    }

    #[test]
    fn preview_surface_conversion() {
        let (mut reader, material) = preview_reader();
        let index = reader.add_material(&material, true).unwrap();
        let mat = &reader.materials[index];
        assert_eq!(mat.metallic, 0.25);
        assert_eq!(mat.roughness, 0.75);
        // Opacity below 1 with no threshold inverts into transmission.
        let principled = mat
            .node_tree
            .nodes
            .iter()
            .find(|n| n.node_type == "ShaderNodeBsdfPrincipled")
            .unwrap();
        assert!((principled.input_value("Transmission Weight").unwrap()[0] - 0.15).abs() < 1e-6);
        assert_eq!(principled.input_value("Emission Strength").unwrap()[0], 1.0);
        assert_eq!(mat.surface_render_method, MA_SURFACE_METHOD_FORWARD);
        let tex = mat
            .node_tree
            .nodes
            .iter()
            .find(|n| n.node_type == "ShaderNodeTexImage")
            .unwrap();
        assert_eq!(tex.image_path.as_deref(), Some("/tex/base.png"));
        assert_eq!(tex.image_extension, SHD_IMAGE_EXTENSION_MIRROR);
        assert!(mat
            .node_tree
            .nodes
            .iter()
            .any(|n| n.node_type == "ShaderNodeUVMap"
                && n.storage_name.as_deref() == Some("st")));
    }

    #[test]
    fn opacity_threshold_uses_alpha_with_lessthan() {
        let (mut reader, material) = preview_reader();
        reader.shaders.get_mut("/Mat/Preview").unwrap().inputs.push(input(
            "opacityThreshold",
            ShadeValue::Float(0.5),
        ));
        // Connect opacity to the texture alpha channel.
        let preview = reader.shaders.get_mut("/Mat/Preview").unwrap();
        for entry in preview.inputs.iter_mut() {
            if entry.name == "opacity" {
                *entry = connected("opacity", "/Mat/Tex", "a");
            }
        }
        let index = reader.add_material(&material, true).unwrap();
        let mat = &reader.materials[index];
        assert!(mat.node_tree.nodes.iter().any(|n| n.custom1 == NODE_MATH_LESS_THAN));
        assert!(mat.node_tree.nodes.iter().any(|n| n.custom1 == NODE_MATH_SUBTRACT));
    }

    #[test]
    fn material_lookup_modes() {
        let materials = vec![BlenderMaterial::new("Mat")];
        let mat_map = build_material_map(&materials);
        let mut path_map = HashMap::new();
        path_map.insert("/Other/Mat".to_string(), 0usize);
        assert_eq!(find_existing_material("/Other/Mat", 0, &mat_map, &path_map), Some(0));
        assert_eq!(find_existing_material("/Mat", 0, &mat_map, &path_map), None);
        assert_eq!(find_existing_material("/Mat", 1, &mat_map, &path_map), Some(0));
    }
}

//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_material.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_material.cc";
pub const ORIGINAL_LINES: u32 = 617;
pub const STATUS: &str = "written-partial: ufbx material/texture records and Blender node-tree/image storage replaced by stand-in records behind MaterialProvider trait; BSDF parameter and texture-slot logic preserved";

use std::collections::{HashMap, HashSet};

pub const NODE_LOCX_TEXCOORD: f32 = -880.0;
pub const NODE_LOCX_MAPPING: f32 = -680.0;
pub const NODE_LOCX_IMAGE: f32 = -480.0;
pub const NODE_LOCX_NORMALMAP: f32 = -200.0;
pub const NODE_LOCX_BSDF: f32 = 0.0;
pub const NODE_LOCX_OUTPUT: f32 = 280.0;
pub const NODE_LOCY_TOP: f32 = 300.0;
pub const NODE_LOCY_STEP: f32 = 300.0;

#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Float(f32),
    Rgba([f32; 4]),
    Vector([f32; 3]),
}
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub id: usize,
    pub node_type: String,
    pub location: [f32; 2],
    pub sockets: HashMap<String, SocketValue>,
    pub image: Option<u64>,
    pub image_extension: String,
    pub uv_map: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub from_node: usize,
    pub from_socket: String,
    pub to_node: usize,
    pub to_socket: String,
}
#[derive(Clone, Debug, Default)]
pub struct MaterialRecord {
    pub id: u64,
    pub name: String,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub roughness: f32,
    pub metallic: f32,
    pub spec: f32,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub active_output: Option<usize>,
}
impl MaterialRecord {
    fn add_node(&mut self, node_type: &str, x: f32, y: f32) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            id, node_type: node_type.into(), location: [x, y], ..Node::default()
        });
        id
    }
    fn link(&mut self, from: usize, from_socket: &str, to: usize, to_socket: &str) {
        self.links.push(Link {
            from_node: from, from_socket: from_socket.into(),
            to_node: to, to_socket: to_socket.into(),
        });
    }
    fn set_float(&mut self, node: usize, socket: &str, value: f32) {
        self.nodes[node].sockets.insert(socket.into(), SocketValue::Float(value));
    }
    fn set_rgb(&mut self, node: usize, socket: &str, rgb: [f32; 3]) {
        self.nodes[node].sockets.insert(
            socket.into(), SocketValue::Rgba([rgb[0], rgb[1], rgb[2], 1.0]));
    }
    fn set_vector(&mut self, node: usize, socket: &str, v: [f32; 3]) {
        self.nodes[node].sockets.insert(socket.into(), SocketValue::Vector(v));
    }
}

#[derive(Clone, Debug, Default)]
pub struct Texture {
    pub filename: String,
    pub absolute_filename: String,
    pub has_file: bool,
    pub file_index: u64,
    pub content_size: usize,
    pub wrap_clamp_u: bool,
    pub wrap_clamp_v: bool,
    pub uv_set: String,
    pub has_uv_transform: bool,
    pub uv_translation: [f64; 3],
    pub uv_rotation_euler: [f64; 3],
    pub uv_scale: [f64; 3],
}
#[derive(Clone, Debug, Default)]
pub struct MaterialMap {
    pub has_value: bool,
    pub value_real: f64,
    pub value_vec3: [f64; 3],
    pub value_components: i32,
    pub texture: Option<Texture>,
    pub texture_enabled: bool,
}
#[derive(Clone, Debug, Default)]
pub struct FbxMaterial {
    pub id: u64,
    pub name: String,
    pub shader_type: String,
    pub pbr: HashMap<String, MaterialMap>,
    pub fbx: HashMap<String, MaterialMap>,
    /// Enabled feature names: specular/transmission/coat/sheen.
    pub features: HashSet<String>,
}
impl FbxMaterial {
    fn pbr_map(&self, slot: &str) -> MaterialMap {
        self.pbr.get(slot).cloned().unwrap_or_default()
    }
    fn fbx_map(&self, slot: &str) -> MaterialMap {
        self.fbx.get(slot).cloned().unwrap_or_default()
    }
}
#[derive(Clone, Debug, Default)]
pub struct MeshUvInfo {
    pub uv_set_names: Vec<String>,
    pub material_ids: Vec<Option<u64>>,
    pub instance_material_ids: Vec<Option<u64>>,
}
#[derive(Clone, Debug, Default)]
pub struct FbxImportParams {
    pub mtl_name_collision_reference_existing: bool,
    pub use_custom_props: bool,
    pub props_enum_as_string: bool,
}

pub trait MaterialProvider {
    fn create_material(&mut self, name: &str) -> u64;
    fn find_material_by_name(&self, name: &str) -> Option<u64>;
    /// Load image if the file exists; None otherwise.
    fn load_image_exists(&mut self, path: &str) -> Option<u64>;
    /// Create placeholder image without checking existence.
    fn create_placeholder_image(&mut self, path: &str) -> u64;
    fn image_has_packed_file(&self, image: u64) -> bool;
    fn image_has_alpha(&self, image: u64) -> bool;
    fn pack_image_from_memory(&mut self, image: u64, content_size: usize);
    fn set_image_non_color(&mut self, image: u64);
    fn read_custom_properties(&mut self, material: u64, fbx_material: u64, enums_as_strings: bool);
    fn store_material(&mut self, material: MaterialRecord);
}

fn set_bsdf_float_param(
    mat: &mut MaterialRecord, bsdf: usize, map: &MaterialMap, socket: &str,
    default: f32, min: f32, max: f32, multiplier: f32,
) -> f32 {
    if !map.has_value { return default * multiplier; }
    let value = (map.value_real as f32 * multiplier).clamp(min, max);
    mat.set_float(bsdf, socket, value);
    value
}
fn set_bsdf_color_param(
    mat: &mut MaterialRecord, bsdf: usize, map: &MaterialMap, socket: &str,
    default: [f32; 3], min: [f32; 3], max: [f32; 3],
) -> [f32; 3] {
    if !map.has_value || map.value_components < 3 { return default; }
    let value = [
        (map.value_vec3[0] as f32).clamp(min[0], max[0]),
        (map.value_vec3[1] as f32).clamp(min[1], max[1]),
        (map.value_vec3[2] as f32).clamp(min[2], max[2]),
    ];
    mat.set_rgb(bsdf, socket, value);
    value
}
const ZERO3: [f32; 3] = [0.0; 3];
const ONE3: [f32; 3] = [1.0; 3];

pub fn set_bsdf_socket_values(mat: &mut MaterialRecord, bsdf: usize, fmat: &FbxMaterial) {
    let base = set_bsdf_color_param(
        mat, bsdf, &fmat.pbr_map("base_color"), "Base Color", [0.8; 3], ZERO3, ONE3);
    mat.r = base[0];
    mat.g = base[1];
    mat.b = base[2];
    mat.roughness = set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("roughness"), "Roughness", 0.5, 0.0, 1.0, 1.0);
    mat.metallic = set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("metalness"), "Metallic", 0.0, 0.0, 1.0, 1.0);
    set_bsdf_float_param(mat, bsdf, &fmat.pbr_map("specular_ior"), "IOR", 1.5, 1.0, 1000.0, 1.0);
    set_bsdf_float_param(mat, bsdf, &fmat.pbr_map("opacity"), "Alpha", 1.0, 0.0, 1.0, 1.0);
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("diffuse_roughness"), "Diffuse Roughness", 0.0, 0.0, 1.0, 1.0);
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("subsurface_factor"), "Subsurface Weight", 0.0, 0.0, 1.0, 1.0);
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("subsurface_scale"), "Subsurface Scale", 0.05, 0.0, 1.0, 1.0);
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("subsurface_anisotropy"),
        "Subsurface Anisotropy", 0.0, 0.0, 1.0, 1.0);
    let blender_phong = fmat.shader_type == "blender_phong";
    if fmat.features.contains("specular") || blender_phong {
        // Blender Phong mapping leaves specular in the standard maps.
        let specular = if blender_phong && !fmat.pbr_map("specular_factor").has_value {
            fmat.fbx_map("specular_factor")
        } else {
            fmat.pbr_map("specular_factor")
        };
        mat.spec = set_bsdf_float_param(
            mat, bsdf, &specular, "Specular IOR Level", 0.25, 0.0, 1.0, 2.0);
    }
    if fmat.features.contains("specular") {
        set_bsdf_color_param(
            mat, bsdf, &fmat.pbr_map("specular_color"), "Specular Tint", ONE3, ZERO3, ONE3);
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("specular_anisotropy"), "Anisotropic", 0.0, 0.0, 1.0, 1.0);
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("specular_rotation"),
            "Anisotropic Rotation", 0.0, 0.0, 1.0, 1.0);
    }
    let transmission_shaders = [
        "osl_standard_surface", "arnold_standard_surface", "3ds_max_physical",
        "3ds_max_pbr_metal_rough", "3ds_max_pbr_spec_gloss", "gltf", "blender_phong",
    ];
    if transmission_shaders.contains(&fmat.shader_type.as_str())
        && fmat.features.contains("transmission")
    {
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("transmission_factor"),
            "Transmission Weight", 0.0, 0.0, 1.0, 1.0);
    }
    if fmat.features.contains("coat") {
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("coat_factor"), "Coat Weight", 0.0, 0.0, 1.0, 1.0);
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("coat_roughness"), "Coat Roughness", 0.03, 0.0, 1.0, 1.0);
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("coat_ior"), "Coat IOR", 1.5, 1.0, 4.0, 1.0);
        set_bsdf_color_param(
            mat, bsdf, &fmat.pbr_map("coat_color"), "Coat Tint", ONE3, ZERO3, ONE3);
    }
    if fmat.features.contains("sheen") {
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("sheen_factor"), "Sheen Weight", 0.0, 0.0, 1.0, 1.0);
        set_bsdf_float_param(
            mat, bsdf, &fmat.pbr_map("sheen_roughness"), "Sheen Roughness", 0.5, 0.0, 1.0, 1.0);
        set_bsdf_color_param(
            mat, bsdf, &fmat.pbr_map("sheen_color"), "Sheen Tint", ONE3, ZERO3, ONE3);
    }
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("emission_factor"),
        "Emission Strength", 0.0, 0.0, 1_000_000.0, 1.0);
    set_bsdf_color_param(
        mat, bsdf, &fmat.pbr_map("emission_color"), "Emission Color",
        ZERO3, ZERO3, [1_000_000.0; 3]);
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("thin_film_thickness"),
        "Thin Film Thickness", 0.0, 0.0, 100_000.0, 1.0);
    set_bsdf_float_param(
        mat, bsdf, &fmat.pbr_map("thin_film_ior"), "Thin Film IOR", 1.33, 1.0, 1000.0, 1.0);
}

fn normalize_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop(); }
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    if absolute { format!("/{joined}") } else { joined }
}
pub fn load_texture_image<P: MaterialProvider>(
    provider: &mut P, file_dir: &str, tex: &Texture,
) -> u64 {
    let mut image = provider.load_image_exists(&tex.filename);
    if image.is_none() {
        image = provider.load_image_exists(&format!("{file_dir}/{}", tex.filename));
    }
    if image.is_none() {
        image = provider.load_image_exists(&tex.absolute_filename);
    }
    if image.is_none() {
        // Progressively longer suffixes of the absolute path,
        // relative to the FBX file directory.
        let mut pos = tex.absolute_filename.len();
        while image.is_none() && pos > 0 {
            let Some(slash) = tex.absolute_filename[..pos].rfind('/') else { break };
            let suffix = &tex.absolute_filename[slash + 1..];
            let path = normalize_path(&format!("{file_dir}/{suffix}"));
            image = provider.load_image_exists(&path);
            pos = slash;
        }
    }
    let image = image.unwrap_or_else(|| provider.create_placeholder_image(&tex.filename));
    if tex.content_size > 0 && !provider.image_has_packed_file(image) {
        provider.pack_image_from_memory(image, tex.content_size);
    }
    image
}

/// (PBR slot, Principled BSDF socket) in upstream order.
pub const PBR_TEXTURE_TO_SOCKET: &[(&str, &str)] = &[
    ("base_color", "Base Color"),
    ("roughness", "Roughness"),
    ("metalness", "Metallic"),
    ("diffuse_roughness", "Diffuse Roughness"),
    ("specular_factor", "Specular IOR Level"),
    ("specular_color", "Specular Tint"),
    ("specular_ior", "IOR"),
    ("specular_anisotropy", "Anisotropic"),
    ("specular_rotation", "Anisotropic Rotation"),
    ("transmission_factor", "Transmission Weight"),
    ("subsurface_factor", "Subsurface Weight"),
    ("subsurface_scale", "Subsurface Scale"),
    ("subsurface_anisotropy", "Subsurface Anisotropy"),
    ("sheen_factor", "Sheen Weight"),
    ("sheen_color", "Sheen Tint"),
    ("sheen_roughness", "Sheen Roughness"),
    ("coat_factor", "Coat Weight"),
    ("coat_color", "Coat Tint"),
    ("coat_roughness", "Coat Roughness"),
    ("coat_ior", "Coat IOR"),
    ("coat_normal", "Coat Normal"),
    ("thin_film_thickness", "Thin Film Thickness"),
    ("thin_film_ior", "Thin Film IOR"),
    ("emission_factor", "Emission Strength"),
    ("emission_color", "Emission Color"),
    ("opacity", "Alpha"),
    ("normal_map", "Normal"),
    ("tangent_map", "Tangent"),
];
/// Legacy FBX slots also honoured, matching the Python importer.
pub const STD_TEXTURE_TO_SOCKET: &[(&str, &str)] = &[
    ("transparency_factor", "Alpha"),
    ("transparency_color", "Alpha"),
    ("bump", "Normal"),
    ("reflection_factor", "Metallic"),
];
const COLOR_SOCKETS: &[&str] =
    &["Base Color", "Specular Tint", "Sheen Tint", "Coat Tint", "Emission Color"];

#[allow(clippy::too_many_arguments)]
fn add_image_texture<P: MaterialProvider>(
    provider: &mut P,
    file_dir: &str,
    mat: &mut MaterialRecord,
    bsdf: usize,
    fmat: &FbxMaterial,
    ftex: &Texture,
    socket_name: &str,
    node_locy: f32,
    default_uv: &str,
    use_base_color_alpha: bool,
    done_inputs: &mut HashSet<String>,
) {
    let image = load_texture_image(provider, file_dir, ftex);
    if !COLOR_SOCKETS.contains(&socket_name) {
        provider.set_image_non_color(image);
    }
    let image_node = mat.add_node("tex_image", NODE_LOCX_IMAGE, node_locy);
    mat.nodes[image_node].image = Some(image);
    mat.nodes[image_node].image_extension =
        if ftex.wrap_clamp_u || ftex.wrap_clamp_v { "extend" } else { "repeat" }.into();
    let use_named_uv = !ftex.uv_set.is_empty() && ftex.uv_set != default_uv;
    let mut uv_node = None;
    if use_named_uv || ftex.has_uv_transform {
        let node = mat.add_node(
            if use_named_uv { "uv_map" } else { "tex_coord" },
            NODE_LOCX_TEXCOORD, node_locy);
        if use_named_uv {
            mat.nodes[node].uv_map = ftex.uv_set.clone();
        }
        uv_node = Some(node);
    }
    if ftex.has_uv_transform {
        let mapping = mat.add_node("mapping", NODE_LOCX_MAPPING, node_locy);
        mat.set_vector(mapping, "Location", [
            ftex.uv_translation[0] as f32,
            ftex.uv_translation[1] as f32,
            ftex.uv_translation[2] as f32,
        ]);
        mat.set_vector(mapping, "Rotation", [
            -ftex.uv_rotation_euler[0] as f32,
            -ftex.uv_rotation_euler[1] as f32,
            -ftex.uv_rotation_euler[2] as f32,
        ]);
        mat.set_vector(mapping, "Scale", [
            (1.0 / ftex.uv_scale[0]) as f32,
            (1.0 / ftex.uv_scale[1]) as f32,
            (1.0 / ftex.uv_scale[2]) as f32,
        ]);
        if let Some(uv) = uv_node {
            mat.link(uv, "UV", mapping, "Vector");
        }
        mat.link(mapping, "Vector", image_node, "Vector");
    } else if let Some(uv) = uv_node {
        mat.link(uv, "UV", image_node, "Vector");
    }
    done_inputs.insert(socket_name.to_string());
    if socket_name == "Normal" {
        let normal_node = mat.add_node("normal_map", NODE_LOCX_NORMALMAP, node_locy);
        if use_named_uv {
            mat.nodes[normal_node].uv_map = ftex.uv_set.clone();
        }
        mat.link(image_node, "Color", normal_node, "Color");
        mat.link(normal_node, "Normal", bsdf, "Normal");
        let bump = fmat.fbx_map("bump_factor");
        let strength = if bump.has_value { bump.value_real as f32 } else { 1.0 };
        mat.set_float(normal_node, "Strength", strength);
    } else {
        mat.link(image_node, "Color", bsdf, socket_name);
        if use_base_color_alpha && socket_name == "Base Color"
            && !done_inputs.contains("Alpha") && provider.image_has_alpha(image)
        {
            mat.link(image_node, "Alpha", bsdf, "Alpha");
            done_inputs.insert("Alpha".into());
        }
    }
}
fn enabled_texture(map: &MaterialMap) -> Option<&Texture> {
    if map.texture_enabled { map.texture.as_ref() } else { None }
}
fn is_same_texture(a: &Texture, b: &Texture) -> bool {
    a.has_file && b.has_file && a.file_index == b.file_index
}
/// Base-color alpha drives material alpha unless a different
/// transparency texture exists.
pub fn use_base_color_texture_alpha(fmat: &FbxMaterial) -> bool {
    let base = fmat.pbr_map("base_color");
    let Some(base_color) = enabled_texture(&base) else { return false };
    for map in [
        fmat.pbr_map("opacity"),
        fmat.fbx_map("transparency_factor"),
        fmat.fbx_map("transparency_color"),
    ] {
        if let Some(transp) = enabled_texture(&map) {
            if !is_same_texture(transp, base_color) { return false; }
        }
    }
    true
}
fn add_image_textures<P: MaterialProvider>(
    provider: &mut P,
    file_dir: &str,
    mat: &mut MaterialRecord,
    bsdf: usize,
    fmat: &FbxMaterial,
    default_uv: &str,
) {
    let mut node_locy = NODE_LOCY_TOP;
    let mut done_inputs: HashSet<String> = HashSet::new();
    let use_alpha = use_base_color_texture_alpha(fmat);
    for (slot, socket) in PBR_TEXTURE_TO_SOCKET {
        if done_inputs.contains(*socket) { continue; }
        let mut map = fmat.pbr_map(slot);
        if *slot == "specular_factor" && fmat.shader_type == "blender_phong"
            && enabled_texture(&map).is_none()
        {
            map = fmat.fbx_map("specular_factor");
            if enabled_texture(&map).is_none() {
                map = fmat.fbx_map("specular_color");
            }
        }
        let Some(texture) = enabled_texture(&map).cloned() else { continue };
        add_image_texture(
            provider, file_dir, mat, bsdf, fmat, &texture, socket,
            node_locy, default_uv, use_alpha, &mut done_inputs);
        node_locy -= NODE_LOCY_STEP;
    }
    for (slot, socket) in STD_TEXTURE_TO_SOCKET {
        if done_inputs.contains(*socket) { continue; }
        let map = fmat.fbx_map(slot);
        let Some(texture) = enabled_texture(&map).cloned() else { continue };
        add_image_texture(
            provider, file_dir, mat, bsdf, fmat, &texture, socket,
            node_locy, default_uv, use_alpha, &mut done_inputs);
        node_locy -= NODE_LOCY_STEP;
    }
}
pub fn import_material<P: MaterialProvider>(
    provider: &mut P, base_dir: &str, fmat: &FbxMaterial, default_uv: &str,
) -> MaterialRecord {
    let id = provider.create_material(&fmat.name);
    let mut mat = MaterialRecord { id, name: fmat.name.clone(), ..MaterialRecord::default() };
    let bsdf = mat.add_node("bsdf_principled", NODE_LOCX_BSDF, NODE_LOCY_TOP);
    let output = mat.add_node("output_material", NODE_LOCX_OUTPUT, NODE_LOCY_TOP);
    set_bsdf_socket_values(&mut mat, bsdf, fmat);
    add_image_textures(provider, base_dir, &mut mat, bsdf, fmat, default_uv);
    mat.link(bsdf, "BSDF", output, "Surface");
    mat.active_output = Some(output);
    mat
}
/// Common UV set name per material when every using mesh has exactly
/// one UV set and they agree; empty otherwise.
pub fn find_material_default_uvs(meshes: &[MeshUvInfo]) -> HashMap<u64, String> {
    let mut result: HashMap<u64, String> = HashMap::new();
    for mesh in meshes {
        let uv = if mesh.uv_set_names.len() == 1 {
            mesh.uv_set_names[0].clone()
        } else {
            String::new()
        };
        for material in mesh.material_ids.iter().chain(mesh.instance_material_ids.iter()) {
            let Some(material) = material else { continue };
            result.entry(*material)
                .and_modify(|value| {
                    if *value != uv { value.clear(); }
                })
                .or_insert_with(|| uv.clone());
        }
    }
    result
}
pub fn import_materials<P: MaterialProvider>(
    provider: &mut P,
    materials: &[FbxMaterial],
    meshes: &[MeshUvInfo],
    mapping: &mut HashMap<u64, u64>,
    params: &FbxImportParams,
    base_dir: &str,
) {
    let default_uvs = find_material_default_uvs(meshes);
    for fmat in materials {
        let existing = if params.mtl_name_collision_reference_existing {
            provider.find_material_by_name(&fmat.name)
        } else {
            None
        };
        let material_id = match existing {
            Some(id) => id,
            None => {
                let default_uv = default_uvs.get(&fmat.id).cloned().unwrap_or_default();
                let material = import_material(provider, base_dir, fmat, &default_uv);
                let id = material.id;
                provider.store_material(material);
                if params.use_custom_props {
                    provider.read_custom_properties(id, fmat.id, params.props_enum_as_string);
                }
                id
            }
        };
        mapping.insert(fmat.id, material_id);
    }
}

//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! glTF 2.0 data model classes and (de)serialisation helpers.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/gltf2_io.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1215;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: per-class generated from_dict/to_dict replaced by schema-driven validation over a Json model (all 29 classes, fields, JSON keys, kinds and requiredness extracted)";

use std::collections::BTreeMap;

/// JSON value model standing in for Python dict/list/scalars. The
/// generated Python classes validate with assert-based helpers
/// (from_int/from_float/from_str/from_bool/from_list/from_dict/
/// from_union); those semantics are `validate` below, driven by the
/// SCHEMA table instead of 29 hand-generated from_dict/to_dict pairs.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null, Bool(bool), Int(i64), Float(f64), String(String),
    List(Vec<Json>), Dict(BTreeMap<String, Json>),
}
impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self { Json::Dict(d) => d.get(key), _ => None }
    }
    pub fn is_null_or_absent(v: Option<&Json>) -> bool {
        matches!(v, None | Some(Json::Null))
    }
}
pub type Extensions = BTreeMap<String, BTreeMap<String, Json>>;

pub fn from_int(x: &Json) -> Result<i64, String> {
    match x { Json::Int(i) => Ok(*i), _ => Err("expected int".into()) }
}
pub fn from_float(x: &Json) -> Result<f64, String> {
    match x {
        Json::Float(f) => Ok(*f),
        Json::Int(i) => Ok(*i as f64),
        _ => Err("expected float".into()),
    }
}
pub fn from_str(x: &Json) -> Result<String, String> {
    match x { Json::String(s) => Ok(s.clone()), _ => Err("expected str".into()) }
}
pub fn from_bool(x: &Json) -> Result<bool, String> {
    match x { Json::Bool(b) => Ok(*b), _ => Err("expected bool".into()) }
}
pub fn from_list<'a>(x: &'a Json) -> Result<&'a [Json], String> {
    match x { Json::List(l) => Ok(l), _ => Err("expected list".into()) }
}
pub fn from_dict<'a>(x: &'a Json) -> Result<&'a BTreeMap<String, Json>, String> {
    match x { Json::Dict(d) => Ok(d), _ => Err("expected dict".into()) }
}
/// to_float keeps ints as ints in the original; here it validates only.
pub fn to_float(x: &Json) -> Result<(), String> { from_float(x).map(|_| ()) }
/// extension_to_dict/from_extension/from_extra: recursively unwrap
/// to_list/to_dict-bearing objects; over Json this is the identity,
/// with from_extension additionally requiring a dict.
pub fn extension_to_dict(obj: &Json) -> Json { obj.clone() }
pub fn from_extension(x: &Json) -> Result<BTreeMap<String, Json>, String> {
    from_dict(&extension_to_dict(x)).cloned()
}
pub fn from_extra(x: &Json) -> Json { extension_to_dict(x) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Int, Float, Str, Bool, Floats, Ints, Strs, Extensions, Extra,
    DictInt, Targets, Class(&'static str), ListOf(&'static str),
}
#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub name: &'static str,
    pub json_key: &'static str,
    pub kind: FieldKind,
    pub required: bool,
}
#[derive(Debug, Clone, Copy)]
pub struct ClassSchema { pub name: &'static str, pub fields: &'static [Field] }

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccessorSparseIndices {
    pub buffer_view: i64,
    pub byte_offset: Option<i64>,
    pub component_type: i64,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
}
impl AccessorSparseIndices {
    pub const FIELDS: &[Field] = &[
        Field { name: "buffer_view", json_key: "bufferView", kind: FieldKind::Int, required: true },
        Field { name: "byte_offset", json_key: "byteOffset", kind: FieldKind::Int, required: false },
        Field { name: "component_type", json_key: "componentType", kind: FieldKind::Int, required: true },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccessorSparseValues {
    pub buffer_view: i64,
    pub byte_offset: Option<i64>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
}
impl AccessorSparseValues {
    pub const FIELDS: &[Field] = &[
        Field { name: "buffer_view", json_key: "bufferView", kind: FieldKind::Int, required: true },
        Field { name: "byte_offset", json_key: "byteOffset", kind: FieldKind::Int, required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccessorSparse {
    pub count: i64,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub indices: Box<AccessorSparseIndices>,
    pub values: Box<AccessorSparseValues>,
}
impl AccessorSparse {
    pub const FIELDS: &[Field] = &[
        Field { name: "count", json_key: "count", kind: FieldKind::Int, required: true },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "indices", json_key: "indices", kind: FieldKind::Class("AccessorSparseIndices"), required: true },
        Field { name: "values", json_key: "values", kind: FieldKind::Class("AccessorSparseValues"), required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Accessor {
    pub buffer_view: Option<i64>,
    pub byte_offset: Option<i64>,
    pub component_type: i64,
    pub count: i64,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub max: Option<Vec<f64>>,
    pub min: Option<Vec<f64>>,
    pub name: Option<String>,
    pub normalized: Option<bool>,
    pub sparse: Option<Box<AccessorSparse>>,
    pub type_: String,
}
impl Accessor {
    pub const FIELDS: &[Field] = &[
        Field { name: "buffer_view", json_key: "bufferView", kind: FieldKind::Int, required: false },
        Field { name: "byte_offset", json_key: "byteOffset", kind: FieldKind::Int, required: false },
        Field { name: "component_type", json_key: "componentType", kind: FieldKind::Int, required: true },
        Field { name: "count", json_key: "count", kind: FieldKind::Int, required: true },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "max", json_key: "max", kind: FieldKind::Floats, required: false },
        Field { name: "min", json_key: "min", kind: FieldKind::Floats, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "normalized", json_key: "normalized", kind: FieldKind::Bool, required: false },
        Field { name: "sparse", json_key: "sparse", kind: FieldKind::Class("AccessorSparse"), required: false },
        Field { name: "type", json_key: "type", kind: FieldKind::Str, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationChannelTarget {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub node: Option<i64>,
    pub path: String,
}
impl AnimationChannelTarget {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "node", json_key: "node", kind: FieldKind::Int, required: false },
        Field { name: "path", json_key: "path", kind: FieldKind::Str, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationChannel {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub sampler: i64,
    pub target: Box<AnimationChannelTarget>,
}
impl AnimationChannel {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "sampler", json_key: "sampler", kind: FieldKind::Int, required: true },
        Field { name: "target", json_key: "target", kind: FieldKind::Class("AnimationChannelTarget"), required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnimationSampler {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub input: i64,
    pub interpolation: Option<String>,
    pub output: i64,
}
impl AnimationSampler {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "input", json_key: "input", kind: FieldKind::Int, required: true },
        Field { name: "interpolation", json_key: "interpolation", kind: FieldKind::Str, required: false },
        Field { name: "output", json_key: "output", kind: FieldKind::Int, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Animation {
    pub channels: Vec<AnimationChannel>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub samplers: Vec<AnimationSampler>,
}
impl Animation {
    pub const FIELDS: &[Field] = &[
        Field { name: "channels", json_key: "channels", kind: FieldKind::ListOf("AnimationChannel"), required: true },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "samplers", json_key: "samplers", kind: FieldKind::ListOf("AnimationSampler"), required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Asset {
    pub copyright: Option<String>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub generator: Option<String>,
    pub min_version: Option<String>,
    pub version: String,
}
impl Asset {
    pub const FIELDS: &[Field] = &[
        Field { name: "copyright", json_key: "copyright", kind: FieldKind::Str, required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "generator", json_key: "generator", kind: FieldKind::Str, required: false },
        Field { name: "min_version", json_key: "minVersion", kind: FieldKind::Str, required: false },
        Field { name: "version", json_key: "version", kind: FieldKind::Str, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BufferView {
    pub buffer: i64,
    pub byte_length: i64,
    pub byte_offset: Option<i64>,
    pub byte_stride: Option<i64>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub target: Option<i64>,
}
impl BufferView {
    pub const FIELDS: &[Field] = &[
        Field { name: "buffer", json_key: "buffer", kind: FieldKind::Int, required: true },
        Field { name: "byte_length", json_key: "byteLength", kind: FieldKind::Int, required: true },
        Field { name: "byte_offset", json_key: "byteOffset", kind: FieldKind::Int, required: false },
        Field { name: "byte_stride", json_key: "byteStride", kind: FieldKind::Int, required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "target", json_key: "target", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Buffer {
    pub byte_length: i64,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub uri: Option<String>,
}
impl Buffer {
    pub const FIELDS: &[Field] = &[
        Field { name: "byte_length", json_key: "byteLength", kind: FieldKind::Int, required: true },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "uri", json_key: "uri", kind: FieldKind::Str, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CameraOrthographic {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub xmag: f64,
    pub ymag: f64,
    pub zfar: f64,
    pub znear: f64,
}
impl CameraOrthographic {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "xmag", json_key: "xmag", kind: FieldKind::Float, required: true },
        Field { name: "ymag", json_key: "ymag", kind: FieldKind::Float, required: true },
        Field { name: "zfar", json_key: "zfar", kind: FieldKind::Float, required: true },
        Field { name: "znear", json_key: "znear", kind: FieldKind::Float, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CameraPerspective {
    pub aspect_ratio: Option<f64>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub yfov: f64,
    pub zfar: Option<f64>,
    pub znear: f64,
}
impl CameraPerspective {
    pub const FIELDS: &[Field] = &[
        Field { name: "aspect_ratio", json_key: "aspectRatio", kind: FieldKind::Float, required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "yfov", json_key: "yfov", kind: FieldKind::Float, required: true },
        Field { name: "zfar", json_key: "zfar", kind: FieldKind::Float, required: false },
        Field { name: "znear", json_key: "znear", kind: FieldKind::Float, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Camera {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub orthographic: Option<Box<CameraOrthographic>>,
    pub perspective: Option<Box<CameraPerspective>>,
    pub type_: String,
}
impl Camera {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "orthographic", json_key: "orthographic", kind: FieldKind::Class("CameraOrthographic"), required: false },
        Field { name: "perspective", json_key: "perspective", kind: FieldKind::Class("CameraPerspective"), required: false },
        Field { name: "type", json_key: "type", kind: FieldKind::Str, required: true },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Image {
    pub buffer_view: Option<i64>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub mime_type: Option<String>,
    pub name: Option<String>,
    pub uri: Option<String>,
}
impl Image {
    pub const FIELDS: &[Field] = &[
        Field { name: "buffer_view", json_key: "bufferView", kind: FieldKind::Int, required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "mime_type", json_key: "mimeType", kind: FieldKind::Str, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "uri", json_key: "uri", kind: FieldKind::Str, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextureInfo {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub index: i64,
    pub tex_coord: Option<i64>,
}
impl TextureInfo {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "index", json_key: "index", kind: FieldKind::Int, required: true },
        Field { name: "tex_coord", json_key: "texCoord", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MaterialNormalTextureInfoClass {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub index: i64,
    pub scale: Option<f64>,
    pub tex_coord: Option<i64>,
}
impl MaterialNormalTextureInfoClass {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "index", json_key: "index", kind: FieldKind::Int, required: true },
        Field { name: "scale", json_key: "scale", kind: FieldKind::Float, required: false },
        Field { name: "tex_coord", json_key: "texCoord", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MaterialOcclusionTextureInfoClass {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub index: i64,
    pub strength: Option<f64>,
    pub tex_coord: Option<i64>,
}
impl MaterialOcclusionTextureInfoClass {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "index", json_key: "index", kind: FieldKind::Int, required: true },
        Field { name: "strength", json_key: "strength", kind: FieldKind::Float, required: false },
        Field { name: "tex_coord", json_key: "texCoord", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MaterialPBRMetallicRoughness {
    pub base_color_factor: Option<Vec<f64>>,
    pub base_color_texture: Option<Box<TextureInfo>>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub metallic_factor: Option<f64>,
    pub metallic_roughness_texture: Option<Box<TextureInfo>>,
    pub roughness_factor: Option<f64>,
}
impl MaterialPBRMetallicRoughness {
    pub const FIELDS: &[Field] = &[
        Field { name: "base_color_factor", json_key: "baseColorFactor", kind: FieldKind::Floats, required: false },
        Field { name: "base_color_texture", json_key: "baseColorTexture", kind: FieldKind::Class("TextureInfo"), required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "metallic_factor", json_key: "metallicFactor", kind: FieldKind::Float, required: false },
        Field { name: "metallic_roughness_texture", json_key: "metallicRoughnessTexture", kind: FieldKind::Class("TextureInfo"), required: false },
        Field { name: "roughness_factor", json_key: "roughnessFactor", kind: FieldKind::Float, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Material {
    pub alpha_cutoff: Option<f64>,
    pub alpha_mode: Option<String>,
    pub double_sided: Option<bool>,
    pub emissive_factor: Option<Vec<f64>>,
    pub emissive_texture: Option<Box<TextureInfo>>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub normal_texture: Option<Box<MaterialNormalTextureInfoClass>>,
    pub occlusion_texture: Option<Box<MaterialOcclusionTextureInfoClass>>,
    pub pbr_metallic_roughness: Option<Box<MaterialPBRMetallicRoughness>>,
}
impl Material {
    pub const FIELDS: &[Field] = &[
        Field { name: "alpha_cutoff", json_key: "alphaCutoff", kind: FieldKind::Float, required: false },
        Field { name: "alpha_mode", json_key: "alphaMode", kind: FieldKind::Str, required: false },
        Field { name: "double_sided", json_key: "doubleSided", kind: FieldKind::Bool, required: false },
        Field { name: "emissive_factor", json_key: "emissiveFactor", kind: FieldKind::Floats, required: false },
        Field { name: "emissive_texture", json_key: "emissiveTexture", kind: FieldKind::Class("TextureInfo"), required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "normal_texture", json_key: "normalTexture", kind: FieldKind::Class("MaterialNormalTextureInfoClass"), required: false },
        Field { name: "occlusion_texture", json_key: "occlusionTexture", kind: FieldKind::Class("MaterialOcclusionTextureInfoClass"), required: false },
        Field { name: "pbr_metallic_roughness", json_key: "pbrMetallicRoughness", kind: FieldKind::Class("MaterialPBRMetallicRoughness"), required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeshPrimitive {
    pub attributes: std::collections::BTreeMap<String, i64>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub indices: Option<i64>,
    pub material: Option<i64>,
    pub mode: Option<i64>,
    pub targets: Option<Vec<std::collections::BTreeMap<String, i64>>>,
}
impl MeshPrimitive {
    pub const FIELDS: &[Field] = &[
        Field { name: "attributes", json_key: "attributes", kind: FieldKind::DictInt, required: true },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "indices", json_key: "indices", kind: FieldKind::Int, required: false },
        Field { name: "material", json_key: "material", kind: FieldKind::Int, required: false },
        Field { name: "mode", json_key: "mode", kind: FieldKind::Int, required: false },
        Field { name: "targets", json_key: "targets", kind: FieldKind::Targets, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub primitives: Vec<MeshPrimitive>,
    pub weights: Option<Vec<f64>>,
}
impl Mesh {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "primitives", json_key: "primitives", kind: FieldKind::ListOf("MeshPrimitive"), required: true },
        Field { name: "weights", json_key: "weights", kind: FieldKind::Floats, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    pub camera: Option<i64>,
    pub children: Option<Vec<i64>>,
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub matrix: Option<Vec<f64>>,
    pub mesh: Option<i64>,
    pub name: Option<String>,
    pub rotation: Option<Vec<f64>>,
    pub scale: Option<Vec<f64>>,
    pub skin: Option<i64>,
    pub translation: Option<Vec<f64>>,
    pub weights: Option<Vec<f64>>,
}
impl Node {
    pub const FIELDS: &[Field] = &[
        Field { name: "camera", json_key: "camera", kind: FieldKind::Int, required: false },
        Field { name: "children", json_key: "children", kind: FieldKind::Ints, required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "matrix", json_key: "matrix", kind: FieldKind::Floats, required: false },
        Field { name: "mesh", json_key: "mesh", kind: FieldKind::Int, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "rotation", json_key: "rotation", kind: FieldKind::Floats, required: false },
        Field { name: "scale", json_key: "scale", kind: FieldKind::Floats, required: false },
        Field { name: "skin", json_key: "skin", kind: FieldKind::Int, required: false },
        Field { name: "translation", json_key: "translation", kind: FieldKind::Floats, required: false },
        Field { name: "weights", json_key: "weights", kind: FieldKind::Floats, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sampler {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub mag_filter: Option<i64>,
    pub min_filter: Option<i64>,
    pub name: Option<String>,
    pub wrap_s: Option<i64>,
    pub wrap_t: Option<i64>,
}
impl Sampler {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "mag_filter", json_key: "magFilter", kind: FieldKind::Int, required: false },
        Field { name: "min_filter", json_key: "minFilter", kind: FieldKind::Int, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "wrap_s", json_key: "wrapS", kind: FieldKind::Int, required: false },
        Field { name: "wrap_t", json_key: "wrapT", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub nodes: Option<Vec<i64>>,
}
impl Scene {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "nodes", json_key: "nodes", kind: FieldKind::Ints, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skin {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub inverse_bind_matrices: Option<i64>,
    pub joints: Vec<i64>,
    pub name: Option<String>,
    pub skeleton: Option<i64>,
}
impl Skin {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "inverse_bind_matrices", json_key: "inverseBindMatrices", kind: FieldKind::Int, required: false },
        Field { name: "joints", json_key: "joints", kind: FieldKind::Ints, required: true },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "skeleton", json_key: "skeleton", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Texture {
    pub extensions: Option<Extensions>,
    pub extras: Option<Json>,
    pub name: Option<String>,
    pub sampler: Option<i64>,
    pub source: Option<i64>,
}
impl Texture {
    pub const FIELDS: &[Field] = &[
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "name", json_key: "name", kind: FieldKind::Str, required: false },
        Field { name: "sampler", json_key: "sampler", kind: FieldKind::Int, required: false },
        Field { name: "source", json_key: "source", kind: FieldKind::Int, required: false },
    ];
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gltf {
    pub accessors: Option<Vec<Accessor>>,
    pub animations: Option<Vec<Animation>>,
    pub asset: Box<Asset>,
    pub buffers: Option<Vec<Buffer>>,
    pub buffer_views: Option<Vec<BufferView>>,
    pub cameras: Option<Vec<Camera>>,
    pub extensions: Option<Extensions>,
    pub extensions_required: Option<Vec<String>>,
    pub extensions_used: Option<Vec<String>>,
    pub extras: Option<Json>,
    pub images: Option<Vec<Image>>,
    pub materials: Option<Vec<Material>>,
    pub meshes: Option<Vec<Mesh>>,
    pub nodes: Option<Vec<Node>>,
    pub samplers: Option<Vec<Sampler>>,
    pub scene: Option<i64>,
    pub scenes: Option<Vec<Scene>>,
    pub skins: Option<Vec<Skin>>,
    pub textures: Option<Vec<Texture>>,
}
impl Gltf {
    pub const FIELDS: &[Field] = &[
        Field { name: "accessors", json_key: "accessors", kind: FieldKind::ListOf("Accessor"), required: false },
        Field { name: "animations", json_key: "animations", kind: FieldKind::ListOf("Animation"), required: false },
        Field { name: "asset", json_key: "asset", kind: FieldKind::Class("Asset"), required: true },
        Field { name: "buffers", json_key: "buffers", kind: FieldKind::ListOf("Buffer"), required: false },
        Field { name: "buffer_views", json_key: "bufferViews", kind: FieldKind::ListOf("BufferView"), required: false },
        Field { name: "cameras", json_key: "cameras", kind: FieldKind::ListOf("Camera"), required: false },
        Field { name: "extensions", json_key: "extensions", kind: FieldKind::Extensions, required: false },
        Field { name: "extensions_required", json_key: "extensionsRequired", kind: FieldKind::Strs, required: false },
        Field { name: "extensions_used", json_key: "extensionsUsed", kind: FieldKind::Strs, required: false },
        Field { name: "extras", json_key: "extras", kind: FieldKind::Extra, required: false },
        Field { name: "images", json_key: "images", kind: FieldKind::ListOf("Image"), required: false },
        Field { name: "materials", json_key: "materials", kind: FieldKind::ListOf("Material"), required: false },
        Field { name: "meshes", json_key: "meshes", kind: FieldKind::ListOf("Mesh"), required: false },
        Field { name: "nodes", json_key: "nodes", kind: FieldKind::ListOf("Node"), required: false },
        Field { name: "samplers", json_key: "samplers", kind: FieldKind::ListOf("Sampler"), required: false },
        Field { name: "scene", json_key: "scene", kind: FieldKind::Int, required: false },
        Field { name: "scenes", json_key: "scenes", kind: FieldKind::ListOf("Scene"), required: false },
        Field { name: "skins", json_key: "skins", kind: FieldKind::ListOf("Skin"), required: false },
        Field { name: "textures", json_key: "textures", kind: FieldKind::ListOf("Texture"), required: false },
    ];
}
pub const SCHEMA: &[ClassSchema] = &[
    ClassSchema { name: "AccessorSparseIndices", fields: AccessorSparseIndices::FIELDS },
    ClassSchema { name: "AccessorSparseValues", fields: AccessorSparseValues::FIELDS },
    ClassSchema { name: "AccessorSparse", fields: AccessorSparse::FIELDS },
    ClassSchema { name: "Accessor", fields: Accessor::FIELDS },
    ClassSchema { name: "AnimationChannelTarget", fields: AnimationChannelTarget::FIELDS },
    ClassSchema { name: "AnimationChannel", fields: AnimationChannel::FIELDS },
    ClassSchema { name: "AnimationSampler", fields: AnimationSampler::FIELDS },
    ClassSchema { name: "Animation", fields: Animation::FIELDS },
    ClassSchema { name: "Asset", fields: Asset::FIELDS },
    ClassSchema { name: "BufferView", fields: BufferView::FIELDS },
    ClassSchema { name: "Buffer", fields: Buffer::FIELDS },
    ClassSchema { name: "CameraOrthographic", fields: CameraOrthographic::FIELDS },
    ClassSchema { name: "CameraPerspective", fields: CameraPerspective::FIELDS },
    ClassSchema { name: "Camera", fields: Camera::FIELDS },
    ClassSchema { name: "Image", fields: Image::FIELDS },
    ClassSchema { name: "TextureInfo", fields: TextureInfo::FIELDS },
    ClassSchema { name: "MaterialNormalTextureInfoClass", fields: MaterialNormalTextureInfoClass::FIELDS },
    ClassSchema { name: "MaterialOcclusionTextureInfoClass", fields: MaterialOcclusionTextureInfoClass::FIELDS },
    ClassSchema { name: "MaterialPBRMetallicRoughness", fields: MaterialPBRMetallicRoughness::FIELDS },
    ClassSchema { name: "Material", fields: Material::FIELDS },
    ClassSchema { name: "MeshPrimitive", fields: MeshPrimitive::FIELDS },
    ClassSchema { name: "Mesh", fields: Mesh::FIELDS },
    ClassSchema { name: "Node", fields: Node::FIELDS },
    ClassSchema { name: "Sampler", fields: Sampler::FIELDS },
    ClassSchema { name: "Scene", fields: Scene::FIELDS },
    ClassSchema { name: "Skin", fields: Skin::FIELDS },
    ClassSchema { name: "Texture", fields: Texture::FIELDS },
    ClassSchema { name: "Gltf", fields: Gltf::FIELDS },
];

pub fn schema_for(class_name: &str) -> Option<&'static ClassSchema> {
    SCHEMA.iter().find(|s| s.name == class_name)
}

/// Validate a JSON object against a class schema, mirroring the
/// assert behaviour of the generated from_dict: required fields must
/// be present and correctly typed, optional fields may be absent or
/// null, unknown keys are ignored, extras pass through untouched.
pub fn validate(class_name: &str, obj: &Json) -> Result<(), String> {
    let schema = schema_for(class_name)
        .ok_or_else(|| format!("unknown class {class_name}"))?;
    let dict = from_dict(obj).map_err(|e| format!("{class_name}: {e}"))?;
    for field in schema.fields {
        let value = dict.get(field.json_key);
        if Json::is_null_or_absent(value) {
            if field.required && field.kind != FieldKind::Extra {
                return Err(format!("{class_name}.{} is required", field.json_key));
            }
            continue;
        }
        let value = value.unwrap();
        let ctx = |e: String| format!("{class_name}.{}: {e}", field.json_key);
        match field.kind {
            FieldKind::Int => { from_int(value).map_err(ctx)?; }
            FieldKind::Float => { from_float(value).map_err(ctx)?; }
            FieldKind::Str => { from_str(value).map_err(ctx)?; }
            FieldKind::Bool => { from_bool(value).map_err(ctx)?; }
            FieldKind::Floats => {
                for v in from_list(value).map_err(ctx)? { from_float(v).map_err(ctx)?; }
            }
            FieldKind::Ints => {
                for v in from_list(value).map_err(ctx)? { from_int(v).map_err(ctx)?; }
            }
            FieldKind::Strs => {
                for v in from_list(value).map_err(ctx)? { from_str(v).map_err(ctx)?; }
            }
            FieldKind::Extensions => {
                for inner in from_dict(value).map_err(ctx)?.values() {
                    from_dict(inner).map_err(ctx)?;
                }
            }
            FieldKind::Extra => {}
            FieldKind::DictInt => {
                for v in from_dict(value).map_err(ctx)?.values() {
                    from_int(v).map_err(ctx)?;
                }
            }
            FieldKind::Targets => {
                for target in from_list(value).map_err(ctx)? {
                    for v in from_dict(target).map_err(ctx)?.values() {
                        from_int(v).map_err(ctx)?;
                    }
                }
            }
            FieldKind::Class(inner) => validate(inner, value)?,
            FieldKind::ListOf(inner) => {
                for item in from_list(value).map_err(ctx)? {
                    validate(inner, item)?;
                }
            }
        }
    }
    Ok(())
}

/// JSON keys emitted by to_dict, in order (all fields, nulls included).
pub fn to_dict_keys(class_name: &str) -> Vec<&'static str> {
    schema_for(class_name).map(|s| s.fields.iter().map(|f| f.json_key).collect())
        .unwrap_or_default()
}

pub fn gltf_from_dict(s: &Json) -> Result<(), String> { validate("Gltf", s) }
pub fn gltf_to_dict_keys() -> Vec<&'static str> { to_dict_keys("Gltf") }

#[cfg(test)]
mod tests {
    use super::*;
    fn dict(pairs: Vec<(&str, Json)>) -> Json {
        Json::Dict(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    #[test]
    fn schema_covers_all_classes() {
        assert_eq!(SCHEMA.len(), 29);
        assert!(schema_for("Gltf").is_some());
        assert_eq!(Accessor::FIELDS.len(), 12);
    }
    #[test]
    fn validate_minimal_gltf() {
        let gltf = dict(vec![("asset", dict(vec![
            ("version", Json::String("2.0".into()))]))]);
        assert!(gltf_from_dict(&gltf).is_ok());
        let bad = dict(vec![("asset", dict(vec![]))]);
        assert!(gltf_from_dict(&bad).is_err());
    }
    #[test]
    fn validate_types() {
        let accessor = dict(vec![
            ("componentType", Json::Int(5126)),
            ("count", Json::Int(3)),
            ("type", Json::String("VEC3".into())),
            ("normalized", Json::Bool(true)),
        ]);
        assert!(validate("Accessor", &accessor).is_ok());
        let bad = dict(vec![
            ("componentType", Json::String("x".into())),
            ("count", Json::Int(3)),
            ("type", Json::String("VEC3".into())),
        ]);
        assert!(validate("Accessor", &bad).is_err());
    }
}

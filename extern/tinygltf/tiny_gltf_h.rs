//! Rust mirror of `extern/tinygltf/tiny_gltf.h` (Blender, commit 7d892b4e).
//!
//! TinyGLTF 2.8.21: single-header glTF 2.0 loader/saver. The header
//! is two parts: the public data model (constants, `Value`,
//! `Parameter`, the glTF object structs, `Model`, callbacks and the
//! `TinyGLTF` context class, roughly lines 80-1630) and the
//! implementation (JSON parsing/serialization, image loading via
//! stb_image, filesystem helpers, roughly lines 1630-8624). This
//! module ports the data model and the small pure helpers
//! (`GetComponentSizeInBytes`, `GetNumComponentsInType`, `Value` and
//! `Parameter` accessors, `Accessor::ByteStride`) with the same
//! field names and defaults; the parser/serializer bodies are not
//! ported (see `STATUS`), so `TinyGLTF` load/write methods report
//! that instead of pretending to parse.
//!
//! License: MIT, Copyright (c) 2017 Syoyo Fujita, Aurélien Chatelain
//! and many contributors. Independent Rust re-expression; no C++
//! code copied. `std::map` becomes `BTreeMap` (same ordering),
//! index fields keep the C convention of `-1` for "absent", and
//! every struct keeps its `extras`/`extensions` plus the raw-JSON
//! string fields used when original JSON is preserved.

use std::collections::BTreeMap;
use std::ffi::c_void;

pub const ORIGINAL_PATH: &str = "extern/tinygltf/tiny_gltf.h";
pub const ORIGINAL_LINES: u32 = 8624;
pub const STATUS: &str = "written-partial: glTF JSON parser/serializer bodies (Load*/Write* implementations), stb_image load/write, DecodeDataURI, filesystem callback bodies and URI encode/decode bodies not ported; data model, constants, Value/Parameter accessors and TinyGLTF settings ported";

pub const TINYGLTF_VERSION: &str = "2.8.21";

// Primitive modes.
pub const TINYGLTF_MODE_POINTS: i32 = 0;
pub const TINYGLTF_MODE_LINE: i32 = 1;
pub const TINYGLTF_MODE_LINE_LOOP: i32 = 2;
pub const TINYGLTF_MODE_LINE_STRIP: i32 = 3;
pub const TINYGLTF_MODE_TRIANGLES: i32 = 4;
pub const TINYGLTF_MODE_TRIANGLE_STRIP: i32 = 5;
pub const TINYGLTF_MODE_TRIANGLE_FAN: i32 = 6;

// Accessor component types (OpenGL enum values).
pub const TINYGLTF_COMPONENT_TYPE_BYTE: i32 = 5120;
pub const TINYGLTF_COMPONENT_TYPE_UNSIGNED_BYTE: i32 = 5121;
pub const TINYGLTF_COMPONENT_TYPE_SHORT: i32 = 5122;
pub const TINYGLTF_COMPONENT_TYPE_UNSIGNED_SHORT: i32 = 5123;
pub const TINYGLTF_COMPONENT_TYPE_INT: i32 = 5124;
pub const TINYGLTF_COMPONENT_TYPE_UNSIGNED_INT: i32 = 5125;
pub const TINYGLTF_COMPONENT_TYPE_FLOAT: i32 = 5126;
pub const TINYGLTF_COMPONENT_TYPE_DOUBLE: i32 = 5130;

// Sampler filters and wrapping.
pub const TINYGLTF_TEXTURE_FILTER_NEAREST: i32 = 9728;
pub const TINYGLTF_TEXTURE_FILTER_LINEAR: i32 = 9729;
pub const TINYGLTF_TEXTURE_FILTER_NEAREST_MIPMAP_NEAREST: i32 = 9984;
pub const TINYGLTF_TEXTURE_FILTER_LINEAR_MIPMAP_NEAREST: i32 = 9985;
pub const TINYGLTF_TEXTURE_FILTER_NEAREST_MIPMAP_LINEAR: i32 = 9986;
pub const TINYGLTF_TEXTURE_FILTER_LINEAR_MIPMAP_LINEAR: i32 = 9987;
pub const TINYGLTF_TEXTURE_WRAP_REPEAT: i32 = 10497;
pub const TINYGLTF_TEXTURE_WRAP_CLAMP_TO_EDGE: i32 = 33071;
pub const TINYGLTF_TEXTURE_WRAP_MIRRORED_REPEAT: i32 = 33648;

// Legacy parameter types.
pub const TINYGLTF_PARAMETER_TYPE_BYTE: i32 = 5120;
pub const TINYGLTF_PARAMETER_TYPE_UNSIGNED_BYTE: i32 = 5121;
pub const TINYGLTF_PARAMETER_TYPE_SHORT: i32 = 5122;
pub const TINYGLTF_PARAMETER_TYPE_UNSIGNED_SHORT: i32 = 5123;
pub const TINYGLTF_PARAMETER_TYPE_INT: i32 = 5124;
pub const TINYGLTF_PARAMETER_TYPE_UNSIGNED_INT: i32 = 5125;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT: i32 = 5126;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT_VEC2: i32 = 35664;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT_VEC3: i32 = 35665;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT_VEC4: i32 = 35666;
pub const TINYGLTF_PARAMETER_TYPE_INT_VEC2: i32 = 35667;
pub const TINYGLTF_PARAMETER_TYPE_INT_VEC3: i32 = 35668;
pub const TINYGLTF_PARAMETER_TYPE_INT_VEC4: i32 = 35669;
pub const TINYGLTF_PARAMETER_TYPE_BOOL: i32 = 35670;
pub const TINYGLTF_PARAMETER_TYPE_BOOL_VEC2: i32 = 35671;
pub const TINYGLTF_PARAMETER_TYPE_BOOL_VEC3: i32 = 35672;
pub const TINYGLTF_PARAMETER_TYPE_BOOL_VEC4: i32 = 35673;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT_MAT2: i32 = 35674;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT_MAT3: i32 = 35675;
pub const TINYGLTF_PARAMETER_TYPE_FLOAT_MAT4: i32 = 35676;
pub const TINYGLTF_PARAMETER_TYPE_SAMPLER_2D: i32 = 35678;

// Accessor element types.
pub const TINYGLTF_TYPE_VEC2: i32 = 2;
pub const TINYGLTF_TYPE_VEC3: i32 = 3;
pub const TINYGLTF_TYPE_VEC4: i32 = 4;
pub const TINYGLTF_TYPE_MAT2: i32 = 32 + 2;
pub const TINYGLTF_TYPE_MAT3: i32 = 32 + 3;
pub const TINYGLTF_TYPE_MAT4: i32 = 32 + 4;
pub const TINYGLTF_TYPE_SCALAR: i32 = 64 + 1;
pub const TINYGLTF_TYPE_VECTOR: i32 = 64 + 4;
pub const TINYGLTF_TYPE_MATRIX: i32 = 64 + 16;

pub const TINYGLTF_IMAGE_FORMAT_JPEG: i32 = 0;
pub const TINYGLTF_IMAGE_FORMAT_PNG: i32 = 1;
pub const TINYGLTF_IMAGE_FORMAT_BMP: i32 = 2;
pub const TINYGLTF_IMAGE_FORMAT_GIF: i32 = 3;

pub const TINYGLTF_TEXTURE_FORMAT_ALPHA: i32 = 6406;
pub const TINYGLTF_TEXTURE_FORMAT_RGB: i32 = 6407;
pub const TINYGLTF_TEXTURE_FORMAT_RGBA: i32 = 6408;
pub const TINYGLTF_TEXTURE_FORMAT_LUMINANCE: i32 = 6409;
pub const TINYGLTF_TEXTURE_FORMAT_LUMINANCE_ALPHA: i32 = 6410;
pub const TINYGLTF_TEXTURE_TARGET_TEXTURE2D: i32 = 3553;
pub const TINYGLTF_TEXTURE_TYPE_UNSIGNED_BYTE: i32 = 5121;

pub const TINYGLTF_TARGET_ARRAY_BUFFER: i32 = 34962;
pub const TINYGLTF_TARGET_ELEMENT_ARRAY_BUFFER: i32 = 34963;
pub const TINYGLTF_SHADER_TYPE_VERTEX_SHADER: i32 = 35633;
pub const TINYGLTF_SHADER_TYPE_FRAGMENT_SHADER: i32 = 35632;

pub const TINYGLTF_DOUBLE_EPS: f64 = 1e-12;

/// `TINYGLTF_DOUBLE_EQUAL(a, b)`
pub fn tinygltf_double_equal(a: f64, b: f64) -> bool {
    (b - a).abs() < TINYGLTF_DOUBLE_EPS
}

/// `Type` tags of `Value`, in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Type {
    NullType = 0,
    RealType = 1,
    IntType = 2,
    BoolType = 3,
    StringType = 4,
    ArrayType = 5,
    BinaryType = 6,
    ObjectType = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseStrictness {
    Permissive,
    Strict,
}

/// `GetComponentSizeInBytes`; -1 for an unknown component type.
pub fn get_component_size_in_bytes(component_type: u32) -> i32 {
    match component_type as i32 {
        TINYGLTF_COMPONENT_TYPE_BYTE | TINYGLTF_COMPONENT_TYPE_UNSIGNED_BYTE => 1,
        TINYGLTF_COMPONENT_TYPE_SHORT | TINYGLTF_COMPONENT_TYPE_UNSIGNED_SHORT => 2,
        TINYGLTF_COMPONENT_TYPE_INT
        | TINYGLTF_COMPONENT_TYPE_UNSIGNED_INT
        | TINYGLTF_COMPONENT_TYPE_FLOAT => 4,
        TINYGLTF_COMPONENT_TYPE_DOUBLE => 8,
        _ => -1,
    }
}

/// `GetNumComponentsInType`; -1 for an unknown element type.
pub fn get_num_components_in_type(ty: u32) -> i32 {
    match ty as i32 {
        TINYGLTF_TYPE_SCALAR => 1,
        TINYGLTF_TYPE_VEC2 => 2,
        TINYGLTF_TYPE_VEC3 => 3,
        TINYGLTF_TYPE_VEC4 | TINYGLTF_TYPE_MAT2 => 4,
        TINYGLTF_TYPE_MAT3 => 9,
        TINYGLTF_TYPE_MAT4 => 16,
        _ => -1,
    }
}

/// `IsDataURI`
pub fn is_data_uri(input: &str) -> bool {
    input.starts_with("data:")
}

/// JSON value (`Value`): a tagged union in C++, an enum here.
/// The C++ class also caches int/real views of each other; the
/// accessors below reproduce that (`GetNumberAsDouble` on an int,
/// `GetNumberAsInt` truncating a real).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    #[default]
    Null,
    Real(f64),
    Int(i32),
    Bool(bool),
    String(String),
    Array(Vec<Value>),
    Binary(Vec<u8>),
    Object(BTreeMap<String, Value>),
}

pub type ValueArray = Vec<Value>;
pub type ValueObject = BTreeMap<String, Value>;

static NULL_VALUE: Value = Value::Null;

impl Value {
    pub fn type_tag(&self) -> Type {
        match self {
            Value::Null => Type::NullType,
            Value::Real(_) => Type::RealType,
            Value::Int(_) => Type::IntType,
            Value::Bool(_) => Type::BoolType,
            Value::String(_) => Type::StringType,
            Value::Array(_) => Type::ArrayType,
            Value::Binary(_) => Type::BinaryType,
            Value::Object(_) => Type::ObjectType,
        }
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Value::Bool(_))
    }
    pub fn is_int(&self) -> bool {
        matches!(self, Value::Int(_))
    }
    pub fn is_number(&self) -> bool {
        matches!(self, Value::Real(_) | Value::Int(_))
    }
    pub fn is_real(&self) -> bool {
        matches!(self, Value::Real(_))
    }
    pub fn is_string(&self) -> bool {
        matches!(self, Value::String(_))
    }
    pub fn is_binary(&self) -> bool {
        matches!(self, Value::Binary(_))
    }
    pub fn is_array(&self) -> bool {
        matches!(self, Value::Array(_))
    }
    pub fn is_object(&self) -> bool {
        matches!(self, Value::Object(_))
    }

    pub fn get_number_as_double(&self) -> f64 {
        match self {
            Value::Int(i) => *i as f64,
            Value::Real(r) => *r,
            _ => 0.0,
        }
    }

    pub fn get_number_as_int(&self) -> i32 {
        match self {
            Value::Real(r) => *r as i32,
            Value::Int(i) => *i,
            _ => 0,
        }
    }

    /// `Get(idx)`: element of an array, or the null value when out
    /// of range (the C++ asserts the value is an array).
    pub fn get_index(&self, idx: i32) -> &Value {
        match self {
            Value::Array(a) if idx >= 0 => a.get(idx as usize).unwrap_or(&NULL_VALUE),
            _ => &NULL_VALUE,
        }
    }

    /// `Get(key)`: member of an object, or the null value.
    pub fn get_key(&self, key: &str) -> &Value {
        match self {
            Value::Object(o) => o.get(key).unwrap_or(&NULL_VALUE),
            _ => &NULL_VALUE,
        }
    }

    pub fn array_len(&self) -> usize {
        match self {
            Value::Array(a) => a.len(),
            _ => 0,
        }
    }

    pub fn has(&self, key: &str) -> bool {
        matches!(self, Value::Object(o) if o.contains_key(key))
    }

    pub fn keys(&self) -> Vec<String> {
        match self {
            Value::Object(o) => o.keys().cloned().collect(),
            _ => Vec::new(),
        }
    }

    pub fn size(&self) -> usize {
        if self.is_array() {
            self.array_len()
        } else {
            self.keys().len()
        }
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Value::Int(v)
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::Real(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::String(v.to_owned())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::String(v)
    }
}
impl From<Vec<u8>> for Value {
    fn from(v: Vec<u8>) -> Self {
        Value::Binary(v)
    }
}
impl From<ValueArray> for Value {
    fn from(v: ValueArray) -> Self {
        Value::Array(v)
    }
}
impl From<ValueObject> for Value {
    fn from(v: ValueObject) -> Self {
        Value::Object(v)
    }
}

pub type ColorValue = [f64; 4];

/// Legacy material parameter (`Parameter`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parameter {
    pub bool_value: bool,
    pub has_number_value: bool,
    pub string_value: String,
    pub number_array: Vec<f64>,
    pub json_double_value: BTreeMap<String, f64>,
    pub number_value: f64,
}

impl Parameter {
    pub fn texture_index(&self) -> i32 {
        self.json_double_value.get("index").map_or(-1, |v| *v as i32)
    }
    pub fn texture_tex_coord(&self) -> i32 {
        self.json_double_value.get("texCoord").map_or(0, |v| *v as i32)
    }
    pub fn texture_scale(&self) -> f64 {
        self.json_double_value.get("scale").copied().unwrap_or(1.0)
    }
    pub fn texture_strength(&self) -> f64 {
        self.json_double_value.get("strength").copied().unwrap_or(1.0)
    }
    pub fn factor(&self) -> f64 {
        self.number_value
    }
    /// First three components plus alpha (1.0 when absent). The C++
    /// indexes `number_array[0..2]` unchecked; missing components
    /// read as 0.0 here instead of being undefined.
    pub fn color_factor(&self) -> ColorValue {
        let get = |i: usize| self.number_array.get(i).copied();
        [get(0).unwrap_or(0.0), get(1).unwrap_or(0.0), get(2).unwrap_or(0.0), get(3).unwrap_or(1.0)]
    }
}

pub type ParameterMap = BTreeMap<String, Parameter>;
pub type ExtensionMap = BTreeMap<String, Value>;

// The glTF object structs. Field order follows the header; `-1`
// index defaults and other non-zero defaults match it exactly.

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationChannel {
    pub sampler: i32,
    pub target_node: i32,
    /// "translation" | "rotation" | "scale" | "weights" (or custom).
    pub target_path: String,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub target_extras: Value,
    pub target_extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
    pub target_extras_json_string: String,
    pub target_extensions_json_string: String,
}
impl Default for AnimationChannel {
    fn default() -> Self {
        Self {
            sampler: -1,
            target_node: -1,
            target_path: String::new(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            target_extras: Value::Null,
            target_extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
            target_extras_json_string: String::new(),
            target_extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationSampler {
    pub input: i32,
    pub output: i32,
    /// "LINEAR" (default) | "STEP" | "CUBICSPLINE" | custom.
    pub interpolation: String,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for AnimationSampler {
    fn default() -> Self {
        Self {
            input: -1,
            output: -1,
            interpolation: "LINEAR".to_owned(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Animation {
    pub name: String,
    pub channels: Vec<AnimationChannel>,
    pub samplers: Vec<AnimationSampler>,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub name: String,
    pub inverse_bind_matrices: i32,
    pub skeleton: i32,
    pub joints: Vec<i32>,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Skin {
    fn default() -> Self {
        Self {
            name: String::new(),
            inverse_bind_matrices: -1,
            skeleton: -1,
            joints: Vec::new(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sampler {
    pub name: String,
    /// -1 = no filter defined.
    pub min_filter: i32,
    pub mag_filter: i32,
    pub wrap_s: i32,
    pub wrap_t: i32,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Sampler {
    fn default() -> Self {
        Self {
            name: String::new(),
            min_filter: -1,
            mag_filter: -1,
            wrap_s: TINYGLTF_TEXTURE_WRAP_REPEAT,
            wrap_t: TINYGLTF_TEXTURE_WRAP_REPEAT,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub component: i32,
    /// Bit depth per channel: 8, 16 or 32.
    pub bits: i32,
    /// A `TINYGLTF_COMPONENT_TYPE_*` value.
    pub pixel_type: i32,
    pub image: Vec<u8>,
    pub buffer_view: i32,
    pub mime_type: String,
    pub uri: String,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
    /// Keep the encoded bytes as-is instead of decoding.
    pub as_is: bool,
}
impl Default for Image {
    fn default() -> Self {
        Self {
            name: String::new(),
            width: -1,
            height: -1,
            component: -1,
            bits: -1,
            pixel_type: -1,
            image: Vec::new(),
            buffer_view: -1,
            mime_type: String::new(),
            uri: String::new(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
            as_is: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    pub name: String,
    pub sampler: i32,
    pub source: i32,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Texture {
    fn default() -> Self {
        Self {
            name: String::new(),
            sampler: -1,
            source: -1,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextureInfo {
    pub index: i32,
    pub tex_coord: i32,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for TextureInfo {
    fn default() -> Self {
        Self {
            index: -1,
            tex_coord: 0,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NormalTextureInfo {
    pub index: i32,
    pub tex_coord: i32,
    pub scale: f64,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for NormalTextureInfo {
    fn default() -> Self {
        Self {
            index: -1,
            tex_coord: 0,
            scale: 1.0,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcclusionTextureInfo {
    pub index: i32,
    pub tex_coord: i32,
    pub strength: f64,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for OcclusionTextureInfo {
    fn default() -> Self {
        Self {
            index: -1,
            tex_coord: 0,
            strength: 1.0,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PbrMetallicRoughness {
    pub base_color_factor: Vec<f64>,
    pub base_color_texture: TextureInfo,
    pub metallic_factor: f64,
    pub roughness_factor: f64,
    pub metallic_roughness_texture: TextureInfo,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for PbrMetallicRoughness {
    fn default() -> Self {
        Self {
            base_color_factor: vec![1.0, 1.0, 1.0, 1.0],
            base_color_texture: TextureInfo::default(),
            metallic_factor: 1.0,
            roughness_factor: 1.0,
            metallic_roughness_texture: TextureInfo::default(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: String,
    pub emissive_factor: Vec<f64>,
    /// "OPAQUE" (default) | "MASK" | "BLEND".
    pub alpha_mode: String,
    pub alpha_cutoff: f64,
    pub double_sided: bool,
    /// MSFT_lod level-of-detail materials.
    pub lods: Vec<i32>,
    pub pbr_metallic_roughness: PbrMetallicRoughness,
    pub normal_texture: NormalTextureInfo,
    pub occlusion_texture: OcclusionTextureInfo,
    pub emissive_texture: TextureInfo,
    pub values: ParameterMap,
    pub additional_values: ParameterMap,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            name: String::new(),
            emissive_factor: vec![0.0, 0.0, 0.0],
            alpha_mode: "OPAQUE".to_owned(),
            alpha_cutoff: 0.5,
            double_sided: false,
            lods: Vec::new(),
            pbr_metallic_roughness: PbrMetallicRoughness::default(),
            normal_texture: NormalTextureInfo::default(),
            occlusion_texture: OcclusionTextureInfo::default(),
            emissive_texture: TextureInfo::default(),
            values: ParameterMap::new(),
            additional_values: ParameterMap::new(),
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BufferView {
    pub name: String,
    pub buffer: i32,
    pub byte_offset: usize,
    /// Required, minimum 1; 0 = invalid.
    pub byte_length: usize,
    /// 0 = tightly packed; otherwise 4..=252, multiple of 4.
    pub byte_stride: usize,
    /// 0, or a `TINYGLTF_TARGET_*` value.
    pub target: i32,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
    pub draco_decoded: bool,
}
impl Default for BufferView {
    fn default() -> Self {
        Self {
            name: String::new(),
            buffer: -1,
            byte_offset: 0,
            byte_length: 0,
            byte_stride: 0,
            target: 0,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
            draco_decoded: false,
        }
    }
}

/// Sparse accessor overrides (`Accessor::Sparse`). The C++ leaves
/// the inner fields uninitialized until parsed; defaults here are
/// `count: 0, is_sparse: false` (as the `Accessor` constructor sets)
/// and `-1`/`0` for the index/value descriptors.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sparse {
    pub count: i32,
    pub is_sparse: bool,
    pub indices: SparseIndices,
    pub values: SparseValues,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SparseIndices {
    pub byte_offset: usize,
    pub buffer_view: i32,
    pub component_type: i32,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for SparseIndices {
    fn default() -> Self {
        Self {
            byte_offset: 0,
            buffer_view: -1,
            component_type: 0,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SparseValues {
    pub buffer_view: i32,
    pub byte_offset: usize,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for SparseValues {
    fn default() -> Self {
        Self {
            buffer_view: -1,
            byte_offset: 0,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Accessor {
    pub buffer_view: i32,
    pub name: String,
    pub byte_offset: usize,
    pub normalized: bool,
    /// A `TINYGLTF_COMPONENT_TYPE_*` value.
    pub component_type: i32,
    pub count: usize,
    /// A `TINYGLTF_TYPE_*` value.
    pub ty: i32,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
    pub min_values: Vec<f64>,
    pub max_values: Vec<f64>,
    pub sparse: Sparse,
}
impl Default for Accessor {
    fn default() -> Self {
        Self {
            buffer_view: -1,
            name: String::new(),
            byte_offset: 0,
            normalized: false,
            component_type: -1,
            count: 0,
            ty: -1,
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
            min_values: Vec::new(),
            max_values: Vec::new(),
            sparse: Sparse::default(),
        }
    }
}
impl Accessor {
    /// `ByteStride`: element stride within `buffer_view`, or -1 when
    /// the component/element type is unknown or the view's stride is
    /// not a multiple of the component size.
    pub fn byte_stride(&self, buffer_view: &BufferView) -> i32 {
        let component_size = get_component_size_in_bytes(self.component_type as u32);
        if component_size <= 0 {
            return -1;
        }
        if buffer_view.byte_stride == 0 {
            let num_components = get_num_components_in_type(self.ty as u32);
            if num_components <= 0 {
                return -1;
            }
            component_size * num_components
        } else {
            if buffer_view.byte_stride % component_size as usize != 0 {
                return -1;
            }
            buffer_view.byte_stride as i32
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PerspectiveCamera {
    pub aspect_ratio: f64,
    pub yfov: f64,
    pub zfar: f64,
    pub znear: f64,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct OrthographicCamera {
    pub xmag: f64,
    pub ymag: f64,
    pub zfar: f64,
    pub znear: f64,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Camera {
    /// "perspective" or "orthographic".
    pub ty: String,
    pub name: String,
    pub perspective: PerspectiveCamera,
    pub orthographic: OrthographicCamera,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Primitive {
    pub attributes: BTreeMap<String, i32>,
    pub material: i32,
    pub indices: i32,
    /// A `TINYGLTF_MODE_*` value; -1 until set.
    pub mode: i32,
    pub targets: Vec<BTreeMap<String, i32>>,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Primitive {
    fn default() -> Self {
        Self {
            attributes: BTreeMap::new(),
            material: -1,
            indices: -1,
            mode: -1,
            targets: Vec::new(),
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub name: String,
    pub primitives: Vec<Primitive>,
    pub weights: Vec<f64>,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub camera: i32,
    pub name: String,
    pub skin: i32,
    pub mesh: i32,
    /// KHR_lights_punctual light index.
    pub light: i32,
    /// KHR_audio emitter index.
    pub emitter: i32,
    pub lods: Vec<i32>,
    pub children: Vec<i32>,
    /// Length 0 or 4 (quaternion).
    pub rotation: Vec<f64>,
    /// Length 0 or 3.
    pub scale: Vec<f64>,
    /// Length 0 or 3.
    pub translation: Vec<f64>,
    /// Length 0 or 16 (column-major).
    pub matrix: Vec<f64>,
    pub weights: Vec<f64>,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Node {
    fn default() -> Self {
        Self {
            camera: -1,
            name: String::new(),
            skin: -1,
            mesh: -1,
            light: -1,
            emitter: -1,
            lods: Vec::new(),
            children: Vec::new(),
            rotation: Vec::new(),
            scale: Vec::new(),
            translation: Vec::new(),
            matrix: Vec::new(),
            weights: Vec::new(),
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Buffer {
    pub name: String,
    pub data: Vec<u8>,
    pub uri: String,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    pub version: String,
    pub generator: String,
    pub min_version: String,
    pub copyright: String,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Asset {
    fn default() -> Self {
        Self {
            version: "2.0".to_owned(),
            generator: String::new(),
            min_version: String::new(),
            copyright: String::new(),
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    pub name: String,
    pub nodes: Vec<i32>,
    /// KHR_audio global emitters.
    pub audio_emitters: Vec<i32>,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpotLight {
    pub inner_cone_angle: f64,
    pub outer_cone_angle: f64,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for SpotLight {
    fn default() -> Self {
        Self {
            inner_cone_angle: 0.0,
            outer_cone_angle: 0.7853981634,
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub name: String,
    pub color: Vec<f64>,
    pub intensity: f64,
    /// "directional" | "point" | "spot".
    pub ty: String,
    /// 0.0 = infinite.
    pub range: f64,
    pub spot: SpotLight,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Light {
    fn default() -> Self {
        Self {
            name: String::new(),
            color: Vec::new(),
            intensity: 1.0,
            ty: String::new(),
            range: 0.0,
            spot: SpotLight::default(),
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PositionalEmitter {
    pub cone_inner_angle: f64,
    pub cone_outer_angle: f64,
    pub cone_outer_gain: f64,
    pub max_distance: f64,
    pub ref_distance: f64,
    pub rolloff_factor: f64,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for PositionalEmitter {
    fn default() -> Self {
        Self {
            cone_inner_angle: 6.283185307179586,
            cone_outer_angle: 6.283185307179586,
            cone_outer_gain: 0.0,
            max_distance: 100.0,
            ref_distance: 1.0,
            rolloff_factor: 1.0,
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioEmitter {
    pub name: String,
    pub gain: f64,
    pub loop_: bool,
    pub playing: bool,
    /// "global" (default) | "positional".
    pub ty: String,
    /// "inverse" (default) | "linear" | "exponential".
    pub distance_model: String,
    pub positional: PositionalEmitter,
    pub source: i32,
    pub extensions: ExtensionMap,
    pub extras: Value,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for AudioEmitter {
    fn default() -> Self {
        Self {
            name: String::new(),
            gain: 1.0,
            loop_: false,
            playing: false,
            ty: "global".to_owned(),
            distance_model: "inverse".to_owned(),
            positional: PositionalEmitter::default(),
            source: -1,
            extensions: ExtensionMap::new(),
            extras: Value::Null,
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioSource {
    pub name: String,
    pub uri: String,
    pub buffer_view: i32,
    pub mime_type: String,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for AudioSource {
    fn default() -> Self {
        Self {
            name: String::new(),
            uri: String::new(),
            buffer_view: -1,
            mime_type: String::new(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

/// A whole glTF asset (`Model`).
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub accessors: Vec<Accessor>,
    pub animations: Vec<Animation>,
    pub buffers: Vec<Buffer>,
    pub buffer_views: Vec<BufferView>,
    pub materials: Vec<Material>,
    pub meshes: Vec<Mesh>,
    pub nodes: Vec<Node>,
    pub textures: Vec<Texture>,
    pub images: Vec<Image>,
    pub skins: Vec<Skin>,
    pub samplers: Vec<Sampler>,
    pub cameras: Vec<Camera>,
    pub scenes: Vec<Scene>,
    pub lights: Vec<Light>,
    pub audio_emitters: Vec<AudioEmitter>,
    pub audio_sources: Vec<AudioSource>,
    pub default_scene: i32,
    pub extensions_used: Vec<String>,
    pub extensions_required: Vec<String>,
    pub asset: Asset,
    pub extras: Value,
    pub extensions: ExtensionMap,
    pub extras_json_string: String,
    pub extensions_json_string: String,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            accessors: Vec::new(),
            animations: Vec::new(),
            buffers: Vec::new(),
            buffer_views: Vec::new(),
            materials: Vec::new(),
            meshes: Vec::new(),
            nodes: Vec::new(),
            textures: Vec::new(),
            images: Vec::new(),
            skins: Vec::new(),
            samplers: Vec::new(),
            cameras: Vec::new(),
            scenes: Vec::new(),
            lights: Vec::new(),
            audio_emitters: Vec::new(),
            audio_sources: Vec::new(),
            default_scene: -1,
            extensions_used: Vec::new(),
            extensions_required: Vec::new(),
            asset: Asset::default(),
            extras: Value::Null,
            extensions: ExtensionMap::new(),
            extras_json_string: String::new(),
            extensions_json_string: String::new(),
        }
    }
}

/// `SectionCheck` flags for the load functions.
pub const NO_REQUIRE: u32 = 0x00;
pub const REQUIRE_VERSION: u32 = 0x01;
pub const REQUIRE_SCENE: u32 = 0x02;
pub const REQUIRE_SCENES: u32 = 0x04;
pub const REQUIRE_NODES: u32 = 0x08;
pub const REQUIRE_ACCESSORS: u32 = 0x10;
pub const REQUIRE_BUFFERS: u32 = 0x20;
pub const REQUIRE_BUFFER_VIEWS: u32 = 0x40;
pub const REQUIRE_ALL: u32 = 0x7f;

// Callbacks. Signatures are the header's, with C++ out-parameters
// as `&mut` and byte buffers as slices; `user_data` stays an opaque
// pointer exactly as in C (never dereferenced here).

pub type UriEncodeFunction =
    fn(in_uri: &str, object_type: &str, out_uri: &mut String, user_data: *mut c_void) -> bool;
pub type UriDecodeFunction =
    fn(in_uri: &str, out_uri: &mut String, user_data: *mut c_void) -> bool;

#[derive(Debug, Clone, Copy)]
pub struct UriCallbacks {
    /// Optional.
    pub encode: Option<UriEncodeFunction>,
    /// Required in C; `None` until set here.
    pub decode: Option<UriDecodeFunction>,
    pub user_data: *mut c_void,
}
impl Default for UriCallbacks {
    fn default() -> Self {
        Self { encode: None, decode: None, user_data: std::ptr::null_mut() }
    }
}

pub type LoadImageDataFunction = fn(
    image: &mut Image,
    image_idx: i32,
    err: &mut String,
    warn: &mut String,
    req_width: i32,
    req_height: i32,
    bytes: &[u8],
    user_pointer: *mut c_void,
) -> bool;

pub type WriteImageDataFunction = fn(
    basepath: &str,
    filename: &str,
    image: &Image,
    embed_images: bool,
    uri_cb: &UriCallbacks,
    out_uri: &mut String,
    user_pointer: *mut c_void,
) -> bool;

pub type FileExistsFunction = fn(abs_filename: &str, user_data: *mut c_void) -> bool;
pub type ExpandFilePathFunction = fn(filepath: &str, user_data: *mut c_void) -> String;
pub type ReadWholeFileFunction =
    fn(out: &mut Vec<u8>, err: &mut String, filepath: &str, user_data: *mut c_void) -> bool;
pub type WriteWholeFileFunction =
    fn(err: &mut String, filepath: &str, contents: &[u8], user_data: *mut c_void) -> bool;
pub type GetFileSizeFunction =
    fn(filesize_out: &mut usize, err: &mut String, abs_filename: &str, user_data: *mut c_void) -> bool;

#[derive(Debug, Clone, Copy)]
pub struct FsCallbacks {
    pub file_exists: Option<FileExistsFunction>,
    pub expand_file_path: Option<ExpandFilePathFunction>,
    pub read_whole_file: Option<ReadWholeFileFunction>,
    pub write_whole_file: Option<WriteWholeFileFunction>,
    pub get_file_size_in_bytes: Option<GetFileSizeFunction>,
    pub user_data: *mut c_void,
}
impl Default for FsCallbacks {
    fn default() -> Self {
        Self {
            file_exists: None,
            expand_file_path: None,
            read_whole_file: None,
            write_whole_file: None,
            get_file_size_in_bytes: None,
            user_data: std::ptr::null_mut(),
        }
    }
}

const NOT_PORTED: &str =
    "tinygltf parser/serializer bodies are not ported in this module (see STATUS)";

/// Parser/serializer context (`TinyGLTF`). Settings and callback
/// registration match the header, including defaults (strict
/// parsing, 2 GiB external-file cap); the load/write entry points
/// have the header's signatures but report `NOT_PORTED` in `err`
/// and return false, since their bodies are the unported part.
#[derive(Debug, Clone)]
pub struct TinyGltf {
    strictness: ParseStrictness,
    serialize_default_values: bool,
    store_original_json_for_extras_and_extensions: bool,
    preserve_image_channels: bool,
    max_external_file_size: usize,
    fs: FsCallbacks,
    uri_cb: UriCallbacks,
    load_image_data: Option<LoadImageDataFunction>,
    load_image_user_data: *mut c_void,
    user_image_loader: bool,
    write_image_data: Option<WriteImageDataFunction>,
    write_image_user_data: *mut c_void,
}

impl Default for TinyGltf {
    fn default() -> Self {
        Self {
            strictness: ParseStrictness::Strict,
            serialize_default_values: false,
            store_original_json_for_extras_and_extensions: false,
            preserve_image_channels: false,
            max_external_file_size: i32::MAX as usize,
            fs: FsCallbacks::default(),
            uri_cb: UriCallbacks::default(),
            load_image_data: None,
            load_image_user_data: std::ptr::null_mut(),
            user_image_loader: false,
            write_image_data: None,
            write_image_user_data: std::ptr::null_mut(),
        }
    }
}

impl TinyGltf {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_parse_strictness(&mut self, strictness: ParseStrictness) {
        self.strictness = strictness;
    }
    pub fn parse_strictness(&self) -> ParseStrictness {
        self.strictness
    }

    pub fn set_image_loader(&mut self, loader: LoadImageDataFunction, user_data: *mut c_void) {
        self.load_image_data = Some(loader);
        self.load_image_user_data = user_data;
        self.user_image_loader = true;
    }
    pub fn remove_image_loader(&mut self) {
        self.load_image_data = None;
        self.load_image_user_data = std::ptr::null_mut();
        self.user_image_loader = false;
    }
    pub fn has_user_image_loader(&self) -> bool {
        self.user_image_loader
    }

    pub fn set_image_writer(&mut self, writer: WriteImageDataFunction, user_data: *mut c_void) {
        self.write_image_data = Some(writer);
        self.write_image_user_data = user_data;
    }

    pub fn set_uri_callbacks(&mut self, callbacks: UriCallbacks) {
        self.uri_cb = callbacks;
    }
    pub fn uri_callbacks(&self) -> &UriCallbacks {
        &self.uri_cb
    }

    pub fn set_fs_callbacks(&mut self, callbacks: FsCallbacks) {
        self.fs = callbacks;
    }
    pub fn fs_callbacks(&self) -> &FsCallbacks {
        &self.fs
    }

    pub fn set_serialize_default_values(&mut self, enabled: bool) {
        self.serialize_default_values = enabled;
    }
    pub fn get_serialize_default_values(&self) -> bool {
        self.serialize_default_values
    }

    pub fn set_store_original_json_for_extras_and_extensions(&mut self, enabled: bool) {
        self.store_original_json_for_extras_and_extensions = enabled;
    }
    pub fn get_store_original_json_for_extras_and_extensions(&self) -> bool {
        self.store_original_json_for_extras_and_extensions
    }

    pub fn set_preserve_image_channels(&mut self, onoff: bool) {
        self.preserve_image_channels = onoff;
    }
    pub fn get_preserve_image_channels(&self) -> bool {
        self.preserve_image_channels
    }

    pub fn set_max_external_file_size(&mut self, max_bytes: usize) {
        self.max_external_file_size = max_bytes;
    }
    pub fn get_max_external_file_size(&self) -> usize {
        self.max_external_file_size
    }

    // Load/write entry points: signatures mirror the header
    // (`check_sections` defaults to `REQUIRE_VERSION` in C++ and is
    // explicit here); bodies are not ported.

    pub fn load_ascii_from_file(
        &mut self,
        _model: &mut Model,
        err: &mut String,
        _warn: &mut String,
        _filename: &str,
        _check_sections: u32,
    ) -> bool {
        err.push_str(NOT_PORTED);
        false
    }

    pub fn load_ascii_from_string(
        &mut self,
        _model: &mut Model,
        err: &mut String,
        _warn: &mut String,
        _input: &str,
        _base_dir: &str,
        _check_sections: u32,
    ) -> bool {
        err.push_str(NOT_PORTED);
        false
    }

    pub fn load_binary_from_file(
        &mut self,
        _model: &mut Model,
        err: &mut String,
        _warn: &mut String,
        _filename: &str,
        _check_sections: u32,
    ) -> bool {
        err.push_str(NOT_PORTED);
        false
    }

    pub fn load_binary_from_memory(
        &mut self,
        _model: &mut Model,
        err: &mut String,
        _warn: &mut String,
        _bytes: &[u8],
        _base_dir: &str,
        _check_sections: u32,
    ) -> bool {
        err.push_str(NOT_PORTED);
        false
    }

    /// `WriteGltfSceneToStream`; the stream is a byte sink here.
    pub fn write_gltf_scene_to_stream(
        &mut self,
        _model: &Model,
        _stream: &mut Vec<u8>,
        _pretty_print: bool,
        _write_binary: bool,
    ) -> bool {
        false
    }

    pub fn write_gltf_scene_to_file(
        &mut self,
        _model: &Model,
        _filename: &str,
        _embed_images: bool,
        _embed_buffers: bool,
        _pretty_print: bool,
        _write_binary: bool,
    ) -> bool {
        false
    }
}

/// The C++ class name, kept as an alias.
pub type TinyGLTF = TinyGltf;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_header() {
        assert_eq!(TINYGLTF_MODE_TRIANGLES, 4);
        assert_eq!(TINYGLTF_COMPONENT_TYPE_FLOAT, 5126);
        assert_eq!(TINYGLTF_COMPONENT_TYPE_DOUBLE, 5130);
        assert_eq!(TINYGLTF_TEXTURE_WRAP_REPEAT, 10497);
        assert_eq!(TINYGLTF_TEXTURE_WRAP_CLAMP_TO_EDGE, 33071);
        assert_eq!(TINYGLTF_TYPE_SCALAR, 65);
        assert_eq!(TINYGLTF_TYPE_MAT4, 36);
        assert_eq!(TINYGLTF_TARGET_ELEMENT_ARRAY_BUFFER, 34963);
        assert_eq!(REQUIRE_ALL, 0x7f);
        assert!(tinygltf_double_equal(1.0, 1.0 + 1e-13));
        assert!(!tinygltf_double_equal(1.0, 1.0 + 1e-9));
    }

    #[test]
    fn component_helpers() {
        assert_eq!(get_component_size_in_bytes(5126), 4);
        assert_eq!(get_component_size_in_bytes(5130), 8);
        assert_eq!(get_component_size_in_bytes(9999), -1);
        assert_eq!(get_num_components_in_type(TINYGLTF_TYPE_VEC3 as u32), 3);
        assert_eq!(get_num_components_in_type(TINYGLTF_TYPE_MAT4 as u32), 16);
        assert_eq!(get_num_components_in_type(1), -1);
        assert!(is_data_uri("data:image/png;base64,AAAA"));
        assert!(!is_data_uri("texture.png"));
    }

    #[test]
    fn value_accessors() {
        let mut object = ValueObject::new();
        object.insert("count".to_owned(), Value::from(3));
        object.insert("items".to_owned(), Value::from(vec![Value::from(1.5), Value::from(true)]));
        let value = Value::from(object);
        assert!(value.is_object());
        assert!(value.has("count"));
        assert_eq!(value.keys(), vec!["count".to_owned(), "items".to_owned()]);
        assert_eq!(value.get_key("count").get_number_as_double(), 3.0);
        assert_eq!(value.get_key("items").array_len(), 2);
        assert_eq!(value.get_key("items").get_index(0).get_number_as_int(), 1);
        assert!(value.get_key("missing").is_object() == false);
        assert_eq!(value.get_key("missing").type_tag(), Type::NullType);
        assert_eq!(Value::default().size(), 0);
    }

    #[test]
    fn parameter_and_defaults() {
        let mut parameter = Parameter::default();
        assert_eq!(parameter.texture_index(), -1);
        assert_eq!(parameter.texture_scale(), 1.0);
        parameter.json_double_value.insert("index".to_owned(), 2.0);
        parameter.number_array = vec![0.1, 0.2, 0.3];
        assert_eq!(parameter.texture_index(), 2);
        assert_eq!(parameter.color_factor(), [0.1, 0.2, 0.3, 1.0]);

        assert_eq!(Sampler::default().wrap_s, TINYGLTF_TEXTURE_WRAP_REPEAT);
        assert_eq!(AnimationSampler::default().interpolation, "LINEAR");
        assert_eq!(Material::default().alpha_mode, "OPAQUE");
        assert_eq!(Material::default().alpha_cutoff, 0.5);
        assert_eq!(PbrMetallicRoughness::default().base_color_factor, vec![1.0, 1.0, 1.0, 1.0]);
        assert_eq!(Asset::default().version, "2.0");
        assert_eq!(Model::default().default_scene, -1);
        assert_eq!(AudioEmitter::default().distance_model, "inverse");
        assert_eq!(Primitive::default().mode, -1);
    }

    #[test]
    fn accessor_byte_stride() {
        let accessor = Accessor {
            component_type: TINYGLTF_COMPONENT_TYPE_FLOAT,
            ty: TINYGLTF_TYPE_VEC3,
            ..Accessor::default()
        };
        assert_eq!(accessor.byte_stride(&BufferView::default()), 12);
        let strided = BufferView { byte_stride: 16, ..BufferView::default() };
        assert_eq!(accessor.byte_stride(&strided), 16);
        let bad = BufferView { byte_stride: 6, ..BufferView::default() };
        assert_eq!(accessor.byte_stride(&bad), -1);
        assert!(!accessor.sparse.is_sparse);
    }

    #[test]
    fn context_defaults_and_unported_load() {
        let mut ctx = TinyGLTF::new();
        assert_eq!(ctx.parse_strictness(), ParseStrictness::Strict);
        assert_eq!(ctx.get_max_external_file_size(), i32::MAX as usize);
        assert!(!ctx.get_serialize_default_values());
        ctx.set_serialize_default_values(true);
        assert!(ctx.get_serialize_default_values());

        let mut model = Model::default();
        let (mut err, mut warn) = (String::new(), String::new());
        assert!(!ctx.load_ascii_from_string(
            &mut model,
            &mut err,
            &mut warn,
            "{}",
            "",
            REQUIRE_VERSION
        ));
        assert!(err.contains("not ported"));
    }
}

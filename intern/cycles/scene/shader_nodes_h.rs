//! Rust mirror of upstream `intern/cycles/scene/shader_nodes.h`.
//!
//! Declaration surface for every Cycles shader node class: texture mapping
//! value type, socket/node definition records, verified enum value tables,
//! and a per-class inventory (base class, socket-API fields, declared
//! methods, registration macro, inline shader-node-type where present).
//! External types (graph base node, image handle, compilers) are local
//! stand-in records so the file is self-contained.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/shader_nodes.h";
pub const ORIGINAL_LINES: u32 = 2042;
pub const STATUS: &str = "written-partial: external graph/compiler/image types are stand-in records; OSLNode trailing-allocation layout not modeled";

/// Three-component float vector (color / vector / point / normal payload).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn is_float3_kind(kind: SocketKind) -> bool {
        matches!(kind, SocketKind::Color | SocketKind::Vector | SocketKind::Point | SocketKind::Normal)
    }
}

/// Row-major 4x4 transform stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub m: [[f32; 4]; 4] }
impl Default for Transform {
    fn default() -> Self {
        Self { m: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] }
    }
}

/// Texture coordinate mapping mode; discriminants match upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum TextureMappingType { Point = 0, Texture = 1, Vector = 2, Normal = 3 }
/// Axis selection for one mapping row; discriminants match upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum TextureMappingAxis { None = 0, X = 1, Y = 2, Z = 3 }
/// Projection used by texture mapping; order matches upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum TextureMappingProjection { Flat = 0, Cube = 1, Tube = 2, Sphere = 3 }

/// Texture mapping parameters carried by every texture node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureMapping {
    pub translation: Float3,
    pub rotation: Float3,
    pub scale: Float3,
    pub min: Float3,
    pub max: Float3,
    pub use_minmax: bool,
    pub ty: TextureMappingType,
    pub x_mapping: TextureMappingAxis,
    pub y_mapping: TextureMappingAxis,
    pub z_mapping: TextureMappingAxis,
    pub projection: TextureMappingProjection,
}
impl Default for TextureMapping {
    fn default() -> Self {
        Self {
            translation: Float3::ZERO, rotation: Float3::ZERO, scale: Float3::ONE,
            min: Float3::splat(f32::MIN), max: Float3::splat(f32::MAX),
            use_minmax: false, ty: TextureMappingType::Texture,
            x_mapping: TextureMappingAxis::X, y_mapping: TextureMappingAxis::Y,
            z_mapping: TextureMappingAxis::Z, projection: TextureMappingProjection::Flat,
        }
    }
}
impl TextureMapping {
    /// True when the mapping is the identity and can be skipped at compile.
    pub fn skip(&self) -> bool {
        self.translation == Float3::ZERO && self.rotation == Float3::ZERO
            && self.scale == Float3::ONE
            && self.x_mapping == TextureMappingAxis::X
            && self.y_mapping == TextureMappingAxis::Y
            && self.z_mapping == TextureMappingAxis::Z
            && !self.use_minmax
    }
}

/// Socket payload kinds used across the node definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    Float, Int, Boolean, Color, Vector, Point, Normal, String, Closure,
    Enum, Transform, Quaternion, FloatArray, ColorArray, VectorArray, IntArray,
}
/// Whether a socket is a linkable input, an output, or a plain property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output, Property }

/// One named value of an enum socket, with its verified numeric value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumEntry { pub name: &'static str, pub symbol: &'static str, pub value: i64 }

/// Static definition of one socket: name, UI label, kind, default
/// expression as written upstream, implicit link source, enum table.
#[derive(Clone, Copy, Debug)]
pub struct SocketDef {
    pub name: &'static str,
    pub ui_name: &'static str,
    pub direction: Direction,
    pub kind: SocketKind,
    pub default_expr: &'static str,
    pub link: &'static str,
    pub enum_entries: &'static [EnumEntry],
}
impl SocketDef {
    pub fn enum_value(&self, name: &str) -> Option<i64> {
        self.enum_entries.iter().find(|e| e.name == name).map(|e| e.value)
    }
    pub fn enum_name(&self, value: i64) -> Option<&'static str> {
        self.enum_entries.iter().find(|e| e.value == value).map(|e| e.name)
    }
}

/// Static definition of one registered node type.
#[derive(Clone, Copy, Debug)]
pub struct NodeDef {
    pub class_name: &'static str,
    pub type_name: &'static str,
    pub base_class: &'static str,
    pub has_texture_mapping: bool,
    pub sockets: &'static [SocketDef],
    pub methods: &'static [&'static str],
}
impl NodeDef {
    pub fn socket(&self, name: &str) -> Option<&SocketDef> {
        self.sockets.iter().find(|s| s.name == name)
    }
    pub fn inputs(&self) -> impl Iterator<Item = &SocketDef> {
        self.sockets.iter().filter(|s| s.direction == Direction::Input)
    }
    pub fn outputs(&self) -> impl Iterator<Item = &SocketDef> {
        self.sockets.iter().filter(|s| s.direction == Direction::Output)
    }
}

/// One socket-API field declared on a node class in the header.
#[derive(Clone, Copy, Debug)]
pub struct FieldDef { pub ty: &'static str, pub name: &'static str }

/// Header inventory entry for one class.
#[derive(Clone, Copy, Debug)]
pub struct ClassDef {
    pub name: &'static str,
    pub base: &'static str,
    pub registration: &'static str,
    pub shader_node_type: &'static str,
    pub fields: &'static [FieldDef],
    pub declared_methods: &'static [&'static str],
}

/// Runtime value carried by a graph record socket.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Float(f32), Int(i64), Bool(bool), Float3(Float3), Text(String),
    Enum(i64), Closure, FloatArray(Vec<f32>), IntArray(Vec<i64>),
    ColorArray(Vec<Float3>), None,
}

/// Stand-in graph node instance: a type name plus socket values.
#[derive(Clone, Debug, Default)]
pub struct NodeInstance {
    pub type_name: String,
    pub values: Vec<(String, Value)>,
}
impl NodeInstance {
    pub fn new(type_name: &str) -> Self {
        Self { type_name: type_name.to_string(), values: Vec::new() }
    }
    pub fn set(&mut self, socket: &str, value: Value) {
        if let Some(slot) = self.values.iter_mut().find(|(n, _)| n == socket) {
            slot.1 = value;
        } else {
            self.values.push((socket.to_string(), value));
        }
    }
    pub fn get(&self, socket: &str) -> Option<&Value> {
        self.values.iter().find(|(n, _)| n == socket).map(|(_, v)| v)
    }
}

/// Link between an output socket of one node and an input of another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub from_node: usize, pub from_socket: &'static str,
    pub to_node: usize, pub to_socket: &'static str,
}

/// Stand-in shader graph: node instances plus links.
#[derive(Clone, Debug, Default)]
pub struct ShaderGraphRecord {
    pub nodes: Vec<NodeInstance>,
    pub links: Vec<Link>,
}

/// Forward-declared collaborators in the header.
pub const FORWARD_DECLARATIONS: &[&str] = &["ImageManager", "LightManager", "Scene", "Shader"];

/// Magenta used for missing image data (upstream IMAGE_MISSING_RGB).
pub const IMAGE_MISSING_RGB: Float3 = Float3 { x: 1.0, y: 0.0, z: 1.0 };

/// Verified values for upstream `NodeAttributeOutputType`.
pub const ENUM_NODE_ATTRIBUTE_OUTPUT_TYPE: &[(&str, i64)] = &[("NODE_ATTR_OUTPUT_FLOAT3", 0), ("NODE_ATTR_OUTPUT_FLOAT", 1), ("NODE_ATTR_OUTPUT_FLOAT_ALPHA", 2)];
/// Verified values for upstream `NodeAttributeType`.
pub const ENUM_NODE_ATTRIBUTE_TYPE: &[(&str, i64)] = &[("NODE_ATTR_FLOAT", 0), ("NODE_ATTR_FLOAT2", 1), ("NODE_ATTR_FLOAT3", 2), ("NODE_ATTR_FLOAT4", 3), ("NODE_ATTR_RGBA", 4), ("NODE_ATTR_MATRIX", 5), ("NODE_ATTR_QUATERNION", 6), ("NODE_ATTR_SPHERICAL_HARMONICS_REST", 7)];
/// Verified values for upstream `NodeGeometry`.
pub const ENUM_NODE_GEOMETRY: &[(&str, i64)] = &[("NODE_GEOM_P", 0), ("NODE_GEOM_N", 1), ("NODE_GEOM_T", 2), ("NODE_GEOM_I", 3), ("NODE_GEOM_Ng", 4), ("NODE_GEOM_uv", 5)];
/// Verified values for upstream `NodeObjectInfo`.
pub const ENUM_NODE_OBJECT_INFO: &[(&str, i64)] = &[("NODE_INFO_OB_LOCATION", 0), ("NODE_INFO_OB_COLOR", 1), ("NODE_INFO_OB_ALPHA", 2), ("NODE_INFO_OB_INDEX", 3), ("NODE_INFO_MAT_INDEX", 4), ("NODE_INFO_OB_RANDOM", 5)];
/// Verified values for upstream `NodeParticleInfo`.
pub const ENUM_NODE_PARTICLE_INFO: &[(&str, i64)] = &[("NODE_INFO_PAR_INDEX", 0), ("NODE_INFO_PAR_RANDOM", 1), ("NODE_INFO_PAR_AGE", 2), ("NODE_INFO_PAR_LIFETIME", 3), ("NODE_INFO_PAR_LOCATION", 4), ("NODE_INFO_PAR_SIZE", 5), ("NODE_INFO_PAR_VELOCITY", 6), ("NODE_INFO_PAR_ANGULAR_VELOCITY", 7)];
/// Verified values for upstream `NodeHairInfo`.
pub const ENUM_NODE_HAIR_INFO: &[(&str, i64)] = &[("NODE_INFO_CURVE_IS_STRAND", 0), ("NODE_INFO_CURVE_INTERCEPT", 1), ("NODE_INFO_CURVE_LENGTH", 2), ("NODE_INFO_CURVE_THICKNESS", 3), ("NODE_INFO_CURVE_TANGENT_NORMAL", 4), ("NODE_INFO_CURVE_RANDOM", 5)];
/// Verified values for upstream `NodePointInfo`.
pub const ENUM_NODE_POINT_INFO: &[(&str, i64)] = &[("NODE_INFO_POINT_POSITION", 0), ("NODE_INFO_POINT_RADIUS", 1), ("NODE_INFO_POINT_RANDOM", 2)];
/// Verified values for upstream `NodeLightPath`.
pub const ENUM_NODE_LIGHT_PATH: &[(&str, i64)] = &[("NODE_LP_camera", 0), ("NODE_LP_shadow", 1), ("NODE_LP_diffuse", 2), ("NODE_LP_glossy", 3), ("NODE_LP_singular", 4), ("NODE_LP_reflection", 5), ("NODE_LP_transmission", 6), ("NODE_LP_volume_scatter", 7), ("NODE_LP_backfacing", 8), ("NODE_LP_ray_length", 9), ("NODE_LP_ray_depth", 10), ("NODE_LP_ray_diffuse", 11), ("NODE_LP_ray_glossy", 12), ("NODE_LP_ray_transparent", 13), ("NODE_LP_ray_transmission", 14), ("NODE_LP_ray_portal", 15)];
/// Verified values for upstream `NodeLightFalloff`.
pub const ENUM_NODE_LIGHT_FALLOFF: &[(&str, i64)] = &[("NODE_LIGHT_FALLOFF_QUADRATIC", 0), ("NODE_LIGHT_FALLOFF_LINEAR", 1), ("NODE_LIGHT_FALLOFF_CONSTANT", 2)];
/// Verified values for upstream `NodeTexCoord`.
pub const ENUM_NODE_TEX_COORD: &[(&str, i64)] = &[("NODE_TEXCO_NORMAL", 0), ("NODE_TEXCO_OBJECT", 1), ("NODE_TEXCO_OBJECT_WITH_TRANSFORM", 2), ("NODE_TEXCO_CAMERA", 3), ("NODE_TEXCO_WINDOW", 4), ("NODE_TEXCO_REFLECTION", 5), ("NODE_TEXCO_DUPLI_GENERATED", 6), ("NODE_TEXCO_DUPLI_UV", 7), ("NODE_TEXCO_VOLUME_GENERATED", 8)];
/// Verified values for upstream `NodeMix`.
pub const ENUM_NODE_MIX: &[(&str, i64)] = &[("NODE_MIX_BLEND", 0), ("NODE_MIX_ADD", 1), ("NODE_MIX_MUL", 2), ("NODE_MIX_SUB", 3), ("NODE_MIX_SCREEN", 4), ("NODE_MIX_DIV", 5), ("NODE_MIX_DIFF", 6), ("NODE_MIX_DARK", 7), ("NODE_MIX_LIGHT", 8), ("NODE_MIX_OVERLAY", 9), ("NODE_MIX_DODGE", 10), ("NODE_MIX_BURN", 11), ("NODE_MIX_HUE", 12), ("NODE_MIX_SAT", 13), ("NODE_MIX_VAL", 14), ("NODE_MIX_COL", 15), ("NODE_MIX_SOFT", 16), ("NODE_MIX_LINEAR", 17), ("NODE_MIX_EXCLUSION", 18), ("NODE_MIX_CLAMP", 19)];
/// Verified values for upstream `NodeMathType`.
pub const ENUM_NODE_MATH_TYPE: &[(&str, i64)] = &[("NODE_MATH_ADD", 0), ("NODE_MATH_SUBTRACT", 1), ("NODE_MATH_MULTIPLY", 2), ("NODE_MATH_DIVIDE", 3), ("NODE_MATH_SINE", 4), ("NODE_MATH_COSINE", 5), ("NODE_MATH_TANGENT", 6), ("NODE_MATH_ARCSINE", 7), ("NODE_MATH_ARCCOSINE", 8), ("NODE_MATH_ARCTANGENT", 9), ("NODE_MATH_POWER", 10), ("NODE_MATH_LOGARITHM", 11), ("NODE_MATH_MINIMUM", 12), ("NODE_MATH_MAXIMUM", 13), ("NODE_MATH_ROUND", 14), ("NODE_MATH_LESS_THAN", 15), ("NODE_MATH_GREATER_THAN", 16), ("NODE_MATH_MODULO", 17), ("NODE_MATH_ABSOLUTE", 18), ("NODE_MATH_ARCTAN2", 19), ("NODE_MATH_FLOOR", 20), ("NODE_MATH_CEIL", 21), ("NODE_MATH_FRACTION", 22), ("NODE_MATH_SQRT", 23), ("NODE_MATH_INV_SQRT", 24), ("NODE_MATH_SIGN", 25), ("NODE_MATH_EXPONENT", 26), ("NODE_MATH_RADIANS", 27), ("NODE_MATH_DEGREES", 28), ("NODE_MATH_SINH", 29), ("NODE_MATH_COSH", 30), ("NODE_MATH_TANH", 31), ("NODE_MATH_TRUNC", 32), ("NODE_MATH_SNAP", 33), ("NODE_MATH_WRAP", 34), ("NODE_MATH_COMPARE", 35), ("NODE_MATH_MULTIPLY_ADD", 36), ("NODE_MATH_PINGPONG", 37), ("NODE_MATH_SMOOTH_MIN", 38), ("NODE_MATH_SMOOTH_MAX", 39), ("NODE_MATH_FLOORED_MODULO", 40)];
/// Verified values for upstream `NodeBooleanMathType`.
pub const ENUM_NODE_BOOLEAN_MATH_TYPE: &[(&str, i64)] = &[("NODE_BOOLEAN_MATH_AND", 0), ("NODE_BOOLEAN_MATH_OR", 1), ("NODE_BOOLEAN_MATH_NOT", 2), ("NODE_BOOLEAN_MATH_NAND", 3), ("NODE_BOOLEAN_MATH_NOR", 4), ("NODE_BOOLEAN_MATH_XNOR", 5), ("NODE_BOOLEAN_MATH_XOR", 6), ("NODE_BOOLEAN_MATH_IMPLY", 7), ("NODE_BOOLEAN_MATH_NIMPLY", 8)];
/// Verified values for upstream `NodeIntegerMathType`.
pub const ENUM_NODE_INTEGER_MATH_TYPE: &[(&str, i64)] = &[("NODE_INTEGER_MATH_ADD", 0), ("NODE_INTEGER_MATH_SUBTRACT", 1), ("NODE_INTEGER_MATH_MULTIPLY", 2), ("NODE_INTEGER_MATH_DIVIDE", 3), ("NODE_INTEGER_MATH_MULTIPLY_ADD", 4), ("NODE_INTEGER_MATH_POWER", 5), ("NODE_INTEGER_MATH_FLOORED_MODULO", 6), ("NODE_INTEGER_MATH_ABSOLUTE", 7), ("NODE_INTEGER_MATH_MINIMUM", 8), ("NODE_INTEGER_MATH_MAXIMUM", 9), ("NODE_INTEGER_MATH_GCD", 10), ("NODE_INTEGER_MATH_LCM", 11), ("NODE_INTEGER_MATH_NEGATE", 12), ("NODE_INTEGER_MATH_SIGN", 13), ("NODE_INTEGER_MATH_DIVIDE_FLOOR", 14), ("NODE_INTEGER_MATH_DIVIDE_CEIL", 15), ("NODE_INTEGER_MATH_DIVIDE_ROUND", 16), ("NODE_INTEGER_MATH_MODULO", 17)];
/// Verified values for upstream `NodeVectorMathType`.
pub const ENUM_NODE_VECTOR_MATH_TYPE: &[(&str, i64)] = &[("NODE_VECTOR_MATH_ADD", 0), ("NODE_VECTOR_MATH_SUBTRACT", 1), ("NODE_VECTOR_MATH_MULTIPLY", 2), ("NODE_VECTOR_MATH_DIVIDE", 3), ("NODE_VECTOR_MATH_CROSS_PRODUCT", 4), ("NODE_VECTOR_MATH_PROJECT", 5), ("NODE_VECTOR_MATH_REFLECT", 6), ("NODE_VECTOR_MATH_DOT_PRODUCT", 7), ("NODE_VECTOR_MATH_DISTANCE", 8), ("NODE_VECTOR_MATH_LENGTH", 9), ("NODE_VECTOR_MATH_SCALE", 10), ("NODE_VECTOR_MATH_NORMALIZE", 11), ("NODE_VECTOR_MATH_SNAP", 12), ("NODE_VECTOR_MATH_FLOOR", 13), ("NODE_VECTOR_MATH_CEIL", 14), ("NODE_VECTOR_MATH_MODULO", 15), ("NODE_VECTOR_MATH_FRACTION", 16), ("NODE_VECTOR_MATH_ABSOLUTE", 17), ("NODE_VECTOR_MATH_MINIMUM", 18), ("NODE_VECTOR_MATH_MAXIMUM", 19), ("NODE_VECTOR_MATH_WRAP", 20), ("NODE_VECTOR_MATH_SINE", 21), ("NODE_VECTOR_MATH_COSINE", 22), ("NODE_VECTOR_MATH_TANGENT", 23), ("NODE_VECTOR_MATH_REFRACT", 24), ("NODE_VECTOR_MATH_FACEFORWARD", 25), ("NODE_VECTOR_MATH_MULTIPLY_ADD", 26), ("NODE_VECTOR_MATH_POWER", 27), ("NODE_VECTOR_MATH_SIGN", 28), ("NODE_VECTOR_MATH_ROUND", 29), ("NODE_VECTOR_MATH_INTERIOR_VOLUME_SCATTER", 30), ("NODE_VECTOR_MATH_INTERIOR_VOLUME_ABSORPTION", 31)];
/// Verified values for upstream `NodeClampType`.
pub const ENUM_NODE_CLAMP_TYPE: &[(&str, i64)] = &[("NODE_CLAMP_MINMAX", 0), ("NODE_CLAMP_RANGE", 1)];
/// Verified values for upstream `NodeMapRangeType`.
pub const ENUM_NODE_MAP_RANGE_TYPE: &[(&str, i64)] = &[("NODE_MAP_RANGE_LINEAR", 0), ("NODE_MAP_RANGE_STEPPED", 1), ("NODE_MAP_RANGE_SMOOTHSTEP", 2), ("NODE_MAP_RANGE_SMOOTHERSTEP", 3)];
/// Verified values for upstream `NodeMappingType`.
pub const ENUM_NODE_MAPPING_TYPE: &[(&str, i64)] = &[("NODE_MAPPING_TYPE_POINT", 0), ("NODE_MAPPING_TYPE_TEXTURE", 1), ("NODE_MAPPING_TYPE_VECTOR", 2), ("NODE_MAPPING_TYPE_NORMAL", 3)];
/// Verified values for upstream `NodeVectorRotateType`.
pub const ENUM_NODE_VECTOR_ROTATE_TYPE: &[(&str, i64)] = &[("NODE_VECTOR_ROTATE_TYPE_AXIS", 0), ("NODE_VECTOR_ROTATE_TYPE_AXIS_X", 1), ("NODE_VECTOR_ROTATE_TYPE_AXIS_Y", 2), ("NODE_VECTOR_ROTATE_TYPE_AXIS_Z", 3), ("NODE_VECTOR_ROTATE_TYPE_EULER_XYZ", 4)];
/// Verified values for upstream `NodeVectorTransformType`.
pub const ENUM_NODE_VECTOR_TRANSFORM_TYPE: &[(&str, i64)] = &[("NODE_VECTOR_TRANSFORM_TYPE_VECTOR", 0), ("NODE_VECTOR_TRANSFORM_TYPE_POINT", 1), ("NODE_VECTOR_TRANSFORM_TYPE_NORMAL", 2)];
/// Verified values for upstream `NodeVectorTransformConvertSpace`.
pub const ENUM_NODE_VECTOR_TRANSFORM_CONVERT_SPACE: &[(&str, i64)] = &[("NODE_VECTOR_TRANSFORM_CONVERT_SPACE_WORLD", 0), ("NODE_VECTOR_TRANSFORM_CONVERT_SPACE_OBJECT", 1), ("NODE_VECTOR_TRANSFORM_CONVERT_SPACE_CAMERA", 2)];
/// Verified values for upstream `NodeConvert`.
pub const ENUM_NODE_CONVERT: &[(&str, i64)] = &[("NODE_CONVERT_FV", 0), ("NODE_CONVERT_FI", 1), ("NODE_CONVERT_CF", 2), ("NODE_CONVERT_CI", 3), ("NODE_CONVERT_VF", 4), ("NODE_CONVERT_VI", 5), ("NODE_CONVERT_IF", 6), ("NODE_CONVERT_IV", 7), ("NODE_CONVERT_NONE", 8)];
/// Verified values for upstream `NodeNoiseType`.
pub const ENUM_NODE_NOISE_TYPE: &[(&str, i64)] = &[("NODE_NOISE_MULTIFRACTAL", 0), ("NODE_NOISE_FBM", 1), ("NODE_NOISE_HYBRID_MULTIFRACTAL", 2), ("NODE_NOISE_RIDGED_MULTIFRACTAL", 3), ("NODE_NOISE_HETERO_TERRAIN", 4)];
/// Verified values for upstream `NodeGaborType`.
pub const ENUM_NODE_GABOR_TYPE: &[(&str, i64)] = &[("NODE_GABOR_TYPE_2D", 0), ("NODE_GABOR_TYPE_3D", 1)];
/// Verified values for upstream `NodeWaveType`.
pub const ENUM_NODE_WAVE_TYPE: &[(&str, i64)] = &[("NODE_WAVE_BANDS", 0), ("NODE_WAVE_RINGS", 1)];
/// Verified values for upstream `NodeWaveBandsDirection`.
pub const ENUM_NODE_WAVE_BANDS_DIRECTION: &[(&str, i64)] = &[("NODE_WAVE_BANDS_DIRECTION_X", 0), ("NODE_WAVE_BANDS_DIRECTION_Y", 1), ("NODE_WAVE_BANDS_DIRECTION_Z", 2), ("NODE_WAVE_BANDS_DIRECTION_DIAGONAL", 3)];
/// Verified values for upstream `NodeWaveRingsDirection`.
pub const ENUM_NODE_WAVE_RINGS_DIRECTION: &[(&str, i64)] = &[("NODE_WAVE_RINGS_DIRECTION_X", 0), ("NODE_WAVE_RINGS_DIRECTION_Y", 1), ("NODE_WAVE_RINGS_DIRECTION_Z", 2), ("NODE_WAVE_RINGS_DIRECTION_SPHERICAL", 3)];
/// Verified values for upstream `NodeWaveProfile`.
pub const ENUM_NODE_WAVE_PROFILE: &[(&str, i64)] = &[("NODE_WAVE_PROFILE_SIN", 0), ("NODE_WAVE_PROFILE_SAW", 1), ("NODE_WAVE_PROFILE_TRI", 2)];
/// Verified values for upstream `NodeSkyType`.
pub const ENUM_NODE_SKY_TYPE: &[(&str, i64)] = &[("NODE_SKY_PREETHAM", 0), ("NODE_SKY_HOSEK", 1), ("NODE_SKY_SINGLE_SCATTERING", 2), ("NODE_SKY_MULTIPLE_SCATTERING", 3)];
/// Verified values for upstream `NodeGradientType`.
pub const ENUM_NODE_GRADIENT_TYPE: &[(&str, i64)] = &[("NODE_BLEND_LINEAR", 0), ("NODE_BLEND_QUADRATIC", 1), ("NODE_BLEND_EASING", 2), ("NODE_BLEND_DIAGONAL", 3), ("NODE_BLEND_RADIAL", 4), ("NODE_BLEND_QUADRATIC_SPHERE", 5), ("NODE_BLEND_SPHERICAL", 6)];
/// Verified values for upstream `NodeVoronoiDistanceMetric`.
pub const ENUM_NODE_VORONOI_DISTANCE_METRIC: &[(&str, i64)] = &[("NODE_VORONOI_EUCLIDEAN", 0), ("NODE_VORONOI_MANHATTAN", 1), ("NODE_VORONOI_CHEBYCHEV", 2), ("NODE_VORONOI_MINKOWSKI", 3)];
/// Verified values for upstream `NodeVoronoiFeature`.
pub const ENUM_NODE_VORONOI_FEATURE: &[(&str, i64)] = &[("NODE_VORONOI_F1", 0), ("NODE_VORONOI_F2", 1), ("NODE_VORONOI_SMOOTH_F1", 2), ("NODE_VORONOI_DISTANCE_TO_EDGE", 3), ("NODE_VORONOI_N_SPHERE_RADIUS", 4)];
/// Verified values for upstream `NodeBlendWeightType`.
pub const ENUM_NODE_BLEND_WEIGHT_TYPE: &[(&str, i64)] = &[("NODE_LAYER_WEIGHT_FRESNEL", 0), ("NODE_LAYER_WEIGHT_FACING", 1)];
/// Verified values for upstream `NodeTangentDirectionType`.
pub const ENUM_NODE_TANGENT_DIRECTION_TYPE: &[(&str, i64)] = &[("NODE_TANGENT_RADIAL", 0), ("NODE_TANGENT_UVMAP", 1)];
/// Verified values for upstream `NodeTangentAxis`.
pub const ENUM_NODE_TANGENT_AXIS: &[(&str, i64)] = &[("NODE_TANGENT_AXIS_X", 0), ("NODE_TANGENT_AXIS_Y", 1), ("NODE_TANGENT_AXIS_Z", 2)];
/// Verified values for upstream `NodeNormalMapSpace`.
pub const ENUM_NODE_NORMAL_MAP_SPACE: &[(&str, i64)] = &[("NODE_NORMAL_MAP_TANGENT", 0), ("NODE_NORMAL_MAP_OBJECT", 1), ("NODE_NORMAL_MAP_WORLD", 2), ("NODE_NORMAL_MAP_BLENDER_OBJECT", 3), ("NODE_NORMAL_MAP_BLENDER_WORLD", 4)];
/// Verified values for upstream `NodeNormalMapConvention`.
pub const ENUM_NODE_NORMAL_MAP_CONVENTION: &[(&str, i64)] = &[("NODE_NORMAL_MAP_CONVENTION_OPENGL", 0), ("NODE_NORMAL_MAP_CONVENTION_DIRECTX", 1)];
/// Verified values for upstream `NodeNormalMapBase`.
pub const ENUM_NODE_NORMAL_MAP_BASE: &[(&str, i64)] = &[("NODE_NORMAL_MAP_BASE_ORIGINAL", 0), ("NODE_NORMAL_MAP_BASE_DISPLACED", 1)];
/// Verified values for upstream `NodeNormalMapFlags`.
pub const ENUM_NODE_NORMAL_MAP_FLAGS: &[(&str, i64)] = &[("NODE_NORMAL_MAP_FLAG_SPACE_MASK", 7), ("NODE_NORMAL_MAP_FLAG_DIRECTX", 8), ("NODE_NORMAL_MAP_FLAG_ORIGINAL", 16)];
/// Verified values for upstream `NodeImageProjection`.
pub const ENUM_NODE_IMAGE_PROJECTION: &[(&str, i64)] = &[("NODE_IMAGE_PROJ_FLAT", 0), ("NODE_IMAGE_PROJ_BOX", 1), ("NODE_IMAGE_PROJ_SPHERE", 2), ("NODE_IMAGE_PROJ_TUBE", 3)];
/// Verified values for upstream `NodeImageFlags`.
pub const ENUM_NODE_IMAGE_FLAGS: &[(&str, i64)] = &[("NODE_IMAGE_COMPRESS_AS_SRGB", 1), ("NODE_IMAGE_ALPHA_UNASSOCIATE", 2)];
/// Verified values for upstream `NodeEnvironmentProjection`.
pub const ENUM_NODE_ENVIRONMENT_PROJECTION: &[(&str, i64)] = &[("NODE_ENVIRONMENT_EQUIRECTANGULAR", 0), ("NODE_ENVIRONMENT_MIRROR_BALL", 1)];
/// Verified values for upstream `NodeBumpOffset`.
pub const ENUM_NODE_BUMP_OFFSET: &[(&str, i64)] = &[("NODE_BUMP_OFFSET_CENTER", 0), ("NODE_BUMP_OFFSET_DX", 1), ("NODE_BUMP_OFFSET_DY", 2)];
/// Verified values for upstream `NodeAO`.
pub const ENUM_NODE_A_O: &[(&str, i64)] = &[("NODE_AO_ONLY_LOCAL", 1), ("NODE_AO_INSIDE", 2), ("NODE_AO_GLOBAL_RADIUS", 4)];
/// Verified values for upstream `ShaderType`.
pub const ENUM_SHADER_TYPE: &[(&str, i64)] = &[("SHADER_TYPE_SURFACE", 0), ("SHADER_TYPE_VOLUME", 1), ("SHADER_TYPE_DISPLACEMENT", 2), ("SHADER_TYPE_BUMP", 3)];
/// Verified values for upstream `NodePrincipledHairModel`.
pub const ENUM_NODE_PRINCIPLED_HAIR_MODEL: &[(&str, i64)] = &[("NODE_PRINCIPLED_HAIR_CHIANG", 0), ("NODE_PRINCIPLED_HAIR_HUANG", 1), ("NODE_PRINCIPLED_HAIR_MODEL_NUM", 2)];
/// Verified values for upstream `NodePrincipledHairParametrization`.
pub const ENUM_NODE_PRINCIPLED_HAIR_PARAMETRIZATION: &[(&str, i64)] = &[("NODE_PRINCIPLED_HAIR_REFLECTANCE", 0), ("NODE_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION", 1), ("NODE_PRINCIPLED_HAIR_DIRECT_ABSORPTION", 2), ("NODE_PRINCIPLED_HAIR_PARAMETRIZATION_NUM", 3)];
/// Verified values for upstream `NodeCombSepColorType`.
pub const ENUM_NODE_COMB_SEP_COLOR_TYPE: &[(&str, i64)] = &[("NODE_COMBSEP_COLOR_RGB", 0), ("NODE_COMBSEP_COLOR_HSV", 1), ("NODE_COMBSEP_COLOR_HSL", 2)];
/// Verified values for upstream `ClosureType`.
pub const ENUM_CLOSURE_TYPE: &[(&str, i64)] = &[("CLOSURE_NONE_ID", 0), ("CLOSURE_BSDF_ID", 1), ("CLOSURE_BSDF_DIFFUSE_ID", 2), ("CLOSURE_BSDF_OREN_NAYAR_ID", 3), ("CLOSURE_BSDF_ROUGH_TRANSLUCENT_ID", 4), ("CLOSURE_BSDF_BURLEY_ID", 5), ("CLOSURE_BSDF_DIFFUSE_RAMP_ID", 6), ("CLOSURE_BSDF_SHEEN_ID", 7), ("CLOSURE_BSDF_DIFFUSE_TOON_ID", 8), ("CLOSURE_BSDF_TRANSLUCENT_ID", 9), ("CLOSURE_BSDF_PHYSICAL_CONDUCTOR", 10), ("CLOSURE_BSDF_F82_CONDUCTOR", 11), ("CLOSURE_BSDF_MICROFACET_GGX_ID", 12), ("CLOSURE_BSDF_MICROFACET_BECKMANN_ID", 13), ("CLOSURE_BSDF_MICROFACET_MULTI_GGX_ID", 14), ("CLOSURE_BSDF_ASHIKHMIN_SHIRLEY_ID", 15), ("CLOSURE_BSDF_ASHIKHMIN_VELVET_ID", 16), ("CLOSURE_BSDF_PHONG_RAMP_ID", 17), ("CLOSURE_BSDF_GLOSSY_TOON_ID", 18), ("CLOSURE_BSDF_HAIR_REFLECTION_ID", 19), ("CLOSURE_BSDF_MICROFACET_BECKMANN_REFRACTION_ID", 20), ("CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID", 21), ("CLOSURE_BSDF_THIN_GLASS_TRANSMISSION_ID", 22), ("CLOSURE_BSDF_HAIR_TRANSMISSION_ID", 23), ("CLOSURE_BSDF_MICROFACET_BECKMANN_GLASS_ID", 24), ("CLOSURE_BSDF_MICROFACET_GGX_GLASS_ID", 25), ("CLOSURE_BSDF_MICROFACET_MULTI_GGX_GLASS_ID", 26), ("CLOSURE_BSDF_HAIR_CHIANG_ID", 27), ("CLOSURE_BSDF_HAIR_HUANG_ID", 28), ("CLOSURE_BSDF_RAY_PORTAL_ID", 29), ("CLOSURE_BSDF_TRANSPARENT_ID", 30), ("CLOSURE_BSSRDF_BURLEY_ID", 31), ("CLOSURE_BSSRDF_RANDOM_WALK_ID", 32), ("CLOSURE_BSSRDF_RANDOM_WALK_LEGACY_ID", 33), ("CLOSURE_BSSRDF_RANDOM_WALK_SKIN_ID", 34), ("CLOSURE_HOLDOUT_ID", 35), ("CLOSURE_VOLUME_ID", 36), ("CLOSURE_VOLUME_ABSORPTION_ID", 37), ("CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID", 38), ("CLOSURE_VOLUME_MIE_ID", 39), ("CLOSURE_VOLUME_FOURNIER_FORAND_ID", 40), ("CLOSURE_VOLUME_RAYLEIGH_ID", 41), ("CLOSURE_VOLUME_DRAINE_ID", 42), ("CLOSURE_BSDF_PRINCIPLED_ID", 43), ("CLOSURE_BSDF_OPEN_PBR_ID", 44), ("NBUILTIN_CLOSURES", 45)];
/// Verified values for upstream `InterpolationType`.
pub const ENUM_INTERPOLATION_TYPE: &[(&str, i64)] = &[("INTERPOLATION_NONE", 255), ("INTERPOLATION_LINEAR", 0), ("INTERPOLATION_CLOSEST", 1), ("INTERPOLATION_CUBIC", 2), ("INTERPOLATION_SMART", 3), ("INTERPOLATION_NUM_TYPES", 4)];
/// Verified values for upstream `ImageDataType`.
pub const ENUM_IMAGE_DATA_TYPE: &[(&str, i64)] = &[("IMAGE_DATA_TYPE_FLOAT4", 0), ("IMAGE_DATA_TYPE_BYTE4", 1), ("IMAGE_DATA_TYPE_HALF4", 2), ("IMAGE_DATA_TYPE_FLOAT", 3), ("IMAGE_DATA_TYPE_BYTE", 4), ("IMAGE_DATA_TYPE_HALF", 5), ("IMAGE_DATA_TYPE_USHORT4", 6), ("IMAGE_DATA_TYPE_USHORT", 7), ("IMAGE_DATA_TYPE_NANOVDB_FLOAT", 8), ("IMAGE_DATA_TYPE_NANOVDB_FLOAT3", 9), ("IMAGE_DATA_TYPE_NANOVDB_FLOAT4", 10), ("IMAGE_DATA_TYPE_NANOVDB_FPN", 11), ("IMAGE_DATA_TYPE_NANOVDB_FP16", 12), ("IMAGE_DATA_TYPE_NANOVDB_EMPTY", 13), ("IMAGE_DATA_NUM_TYPES", 14)];
/// Verified values for upstream `ImageAlphaType`.
pub const ENUM_IMAGE_ALPHA_TYPE: &[(&str, i64)] = &[("IMAGE_ALPHA_UNASSOCIATED", 0), ("IMAGE_ALPHA_ASSOCIATED", 1), ("IMAGE_ALPHA_CHANNEL_PACKED", 2), ("IMAGE_ALPHA_IGNORE", 3), ("IMAGE_ALPHA_AUTO", 4), ("IMAGE_ALPHA_NUM_TYPES", 5)];
/// Verified values for upstream `ImageFormatType`.
pub const ENUM_IMAGE_FORMAT_TYPE: &[(&str, i64)] = &[("IMAGE_FORMAT_PLAIN", 0), ("IMAGE_FORMAT_EQUIANGULAR", 1)];
/// Verified values for upstream `ExtensionType`.
pub const ENUM_EXTENSION_TYPE: &[(&str, i64)] = &[("EXTENSION_REPEAT", 0), ("EXTENSION_EXTEND", 1), ("EXTENSION_CLIP", 2), ("EXTENSION_MIRROR", 3), ("EXTENSION_NUM_TYPES", 4)];
/// Verified values for upstream `TextureMappingType`.
pub const ENUM_TEXTURE_MAPPING_TYPE: &[(&str, i64)] = &[("POINT", 0), ("TEXTURE", 1), ("VECTOR", 2), ("NORMAL", 3)];
/// Verified values for upstream `TextureMappingAxis`.
pub const ENUM_TEXTURE_MAPPING_AXIS: &[(&str, i64)] = &[("NONE", 0), ("X", 1), ("Y", 2), ("Z", 3)];
/// Verified values for upstream `TextureMappingProjection`.
pub const ENUM_TEXTURE_MAPPING_PROJECTION: &[(&str, i64)] = &[("FLAT", 0), ("CUBE", 1), ("TUBE", 2), ("SPHERE", 3)];
/// Verified values for upstream `RaycastAttributeOutputType`.
pub const ENUM_RAYCAST_ATTRIBUTE_OUTPUT_TYPE: &[(&str, i64)] = &[("ATTR_OUTPUT_FLOAT3", 0), ("ATTR_OUTPUT_FLOAT", 1), ("ATTR_OUTPUT_FLOAT_ALPHA", 2)];

/// Every class declared in the header, in declaration order.
pub const CLASS_DEFS: &[ClassDef] = &[
    ClassDef { name: "TextureMapping", base: "", registration: "", shader_node_type: "",
        fields: &[],
        declared_methods: &["compute_transform", "skip", "compile", "compile_begin", "compile_end"] },
    ClassDef { name: "TextureNode", base: "ShaderNode", registration: "", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "tex_mapping.translation" }, FieldDef { ty: "float3", name: "tex_mapping.rotation" }, FieldDef { ty: "float3", name: "tex_mapping.scale" }, FieldDef { ty: "float3", name: "tex_mapping.min" }, FieldDef { ty: "float3", name: "tex_mapping.max" }, FieldDef { ty: "bool", name: "tex_mapping.use_minmax" }, FieldDef { ty: "TextureMapping::Type", name: "tex_mapping.type" }, FieldDef { ty: "TextureMapping::Mapping", name: "tex_mapping.x_mapping" }, FieldDef { ty: "TextureMapping::Mapping", name: "tex_mapping.y_mapping" }, FieldDef { ty: "TextureMapping::Mapping", name: "tex_mapping.z_mapping" }, FieldDef { ty: "TextureMapping::Projection", name: "tex_mapping.projection" }],
        declared_methods: &[] },
    ClassDef { name: "ImageSlotTextureNode", base: "TextureNode", registration: "", shader_node_type: "",
        fields: &[],
        declared_methods: &["equals", "is_texture_node_and_needs_derivatives", "update_images", "need_derivatives"] },
    ClassDef { name: "ImageTextureNode", base: "ImageSlotTextureNode", registration: "SHADER_NODE_NO_CLONE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ustring", name: "filename" }, FieldDef { ty: "ustring", name: "colorspace" }, FieldDef { ty: "ImageAlphaType", name: "alpha_type" }, FieldDef { ty: "NodeImageProjection", name: "projection" }, FieldDef { ty: "InterpolationType", name: "interpolation" }, FieldDef { ty: "ExtensionType", name: "extension" }, FieldDef { ty: "float", name: "projection_blend" }, FieldDef { ty: "bool", name: "animated" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float3", name: "missing" }, FieldDef { ty: "float", name: "missing_alpha" }, FieldDef { ty: "array<int>", name: "tiles" }],
        declared_methods: &["SHADER_NODE_NO_CLONE_CLASS", "attributes", "has_attribute_dependency", "equals", "image_params", "update_images", "shader_node_type", "NODE_SOCKET_API"] },
    ClassDef { name: "EnvironmentTextureNode", base: "ImageSlotTextureNode", registration: "SHADER_NODE_NO_CLONE_CLASS", shader_node_type: "NODE_TEX_ENVIRONMENT",
        fields: &[FieldDef { ty: "ustring", name: "filename" }, FieldDef { ty: "ustring", name: "colorspace" }, FieldDef { ty: "ImageAlphaType", name: "alpha_type" }, FieldDef { ty: "NodeEnvironmentProjection", name: "projection" }, FieldDef { ty: "InterpolationType", name: "interpolation" }, FieldDef { ty: "bool", name: "animated" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float3", name: "missing" }, FieldDef { ty: "float", name: "missing_alpha" }],
        declared_methods: &["SHADER_NODE_NO_CLONE_CLASS", "attributes", "has_attribute_dependency", "equals", "image_params", "update_images", "shader_node_type"] },
    ClassDef { name: "SkyTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeSkyType", name: "sky_type" }, FieldDef { ty: "float3", name: "sun_direction" }, FieldDef { ty: "float", name: "turbidity" }, FieldDef { ty: "float", name: "ground_albedo" }, FieldDef { ty: "bool", name: "sun_disc" }, FieldDef { ty: "float", name: "sun_size" }, FieldDef { ty: "float", name: "sun_intensity" }, FieldDef { ty: "float", name: "sun_elevation" }, FieldDef { ty: "float", name: "sun_rotation" }, FieldDef { ty: "float", name: "altitude" }, FieldDef { ty: "float", name: "air_density" }, FieldDef { ty: "float", name: "aerosol_density" }, FieldDef { ty: "float", name: "ozone_density" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &["simplify_settings", "get_sun_size", "fmaxf", "get_sun_average_radiance"] },
    ClassDef { name: "OutputNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "Node *", name: "surface" }, FieldDef { ty: "Node *", name: "volume" }, FieldDef { ty: "float3", name: "displacement" }, FieldDef { ty: "float3", name: "normal" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "OutputAOVNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "value" }, FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "ustring", name: "name" }],
        declared_methods: &["SHADER_NODE_CLASS", "NODE_SOCKET_API", "is_linear_operation"] },
    ClassDef { name: "GradientTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeGradientType", name: "gradient_type" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &[] },
    ClassDef { name: "NoiseTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "int", name: "dimensions" }, FieldDef { ty: "NodeNoiseType", name: "type" }, FieldDef { ty: "bool", name: "use_normalize" }, FieldDef { ty: "float", name: "w" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float", name: "detail" }, FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "lacunarity" }, FieldDef { ty: "float", name: "offset" }, FieldDef { ty: "float", name: "gain" }, FieldDef { ty: "float", name: "distortion" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &[] },
    ClassDef { name: "GaborTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeGaborType", name: "type" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float", name: "frequency" }, FieldDef { ty: "float", name: "anisotropy" }, FieldDef { ty: "float", name: "orientation_2d" }, FieldDef { ty: "float3", name: "orientation_3d" }],
        declared_methods: &[] },
    ClassDef { name: "VoronoiTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "int", name: "dimensions" }, FieldDef { ty: "NodeVoronoiDistanceMetric", name: "metric" }, FieldDef { ty: "NodeVoronoiFeature", name: "feature" }, FieldDef { ty: "bool", name: "use_normalize" }, FieldDef { ty: "float", name: "w" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float", name: "detail" }, FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "lacunarity" }, FieldDef { ty: "float", name: "exponent" }, FieldDef { ty: "float", name: "smoothness" }, FieldDef { ty: "float", name: "randomness" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &["SHADER_NODE_CLASS", "if"] },
    ClassDef { name: "WaveTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeWaveType", name: "wave_type" }, FieldDef { ty: "NodeWaveBandsDirection", name: "bands_direction" }, FieldDef { ty: "NodeWaveRingsDirection", name: "rings_direction" }, FieldDef { ty: "NodeWaveProfile", name: "profile" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float", name: "distortion" }, FieldDef { ty: "float", name: "detail" }, FieldDef { ty: "float", name: "detail_scale" }, FieldDef { ty: "float", name: "detail_roughness" }, FieldDef { ty: "float", name: "phase" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &[] },
    ClassDef { name: "MagicTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "int", name: "depth" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float", name: "distortion" }],
        declared_methods: &[] },
    ClassDef { name: "CheckerTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float3", name: "color1" }, FieldDef { ty: "float3", name: "color2" }, FieldDef { ty: "float", name: "scale" }],
        declared_methods: &[] },
    ClassDef { name: "BrickTextureNode", base: "TextureNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "offset" }, FieldDef { ty: "float", name: "squash" }, FieldDef { ty: "int", name: "offset_frequency" }, FieldDef { ty: "int", name: "squash_frequency" }, FieldDef { ty: "float3", name: "color1" }, FieldDef { ty: "float3", name: "color2" }, FieldDef { ty: "float3", name: "mortar" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float", name: "mortar_size" }, FieldDef { ty: "float", name: "mortar_smooth" }, FieldDef { ty: "float", name: "bias" }, FieldDef { ty: "float", name: "brick_width" }, FieldDef { ty: "float", name: "row_height" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &[] },
    ClassDef { name: "IESLightNode", base: "TextureNode", registration: "SHADER_NODE_NO_CLONE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ustring", name: "filename" }, FieldDef { ty: "ustring", name: "ies" }, FieldDef { ty: "float", name: "strength" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &["SHADER_NODE_NO_CLONE_CLASS", "clone", "get_slot"] },
    ClassDef { name: "WhiteNoiseTextureNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "int", name: "dimensions" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float", name: "w" }],
        declared_methods: &[] },
    ClassDef { name: "MappingNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_MAPPING",
        fields: &[FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float3", name: "location" }, FieldDef { ty: "float3", name: "rotation" }, FieldDef { ty: "float3", name: "scale" }, FieldDef { ty: "NodeMappingType", name: "mapping_type" }],
        declared_methods: &["SHADER_NODE_CLASS", "shader_node_type"] },
    ClassDef { name: "RGBToBWNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_CONVERT",
        fields: &[FieldDef { ty: "float3", name: "color" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation", "shader_node_type"] },
    ClassDef { name: "ConvertNode", base: "ShaderNode", registration: "SHADER_NODE_BASE_CLASS", shader_node_type: "NODE_CONVERT",
        fields: &[],
        declared_methods: &["SHADER_NODE_BASE_CLASS", "is_linear_operation", "convert_type", "shader_node_type", "create"] },
    ClassDef { name: "BsdfBaseNode", base: "ShaderNode", registration: "", shader_node_type: "NODE_CLOSURE_BSDF",
        fields: &[],
        declared_methods: &["is_linear_operation", "has_spatial_varying", "get_closure_type", "has_bump", "equals", "get_feature", "shader_node_type"] },
    ClassDef { name: "BsdfNode", base: "BsdfBaseNode", registration: "SHADER_NODE_BASE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "float", name: "surface_mix_weight" }],
        declared_methods: &["SHADER_NODE_BASE_CLASS"] },
    ClassDef { name: "DiffuseBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "roughness" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "OpenPBRBsdfNode", base: "BsdfBaseNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "base_weight" }, FieldDef { ty: "float3", name: "base_color" }, FieldDef { ty: "float", name: "base_metalness" }, FieldDef { ty: "float", name: "base_diffuse_roughness" }, FieldDef { ty: "float", name: "specular_weight" }, FieldDef { ty: "float3", name: "specular_color" }, FieldDef { ty: "float", name: "specular_roughness" }, FieldDef { ty: "float", name: "specular_roughness_anisotropy" }, FieldDef { ty: "float", name: "specular_ior" }, FieldDef { ty: "float", name: "transmission_weight" }, FieldDef { ty: "float3", name: "transmission_color" }, FieldDef { ty: "float", name: "transmission_depth" }, FieldDef { ty: "float3", name: "transmission_scatter" }, FieldDef { ty: "float", name: "transmission_scatter_anisotropy" }, FieldDef { ty: "float", name: "transmission_dispersion_scale" }, FieldDef { ty: "float", name: "transmission_dispersion_abbe_number" }, FieldDef { ty: "float", name: "subsurface_weight" }, FieldDef { ty: "float3", name: "subsurface_color" }, FieldDef { ty: "float", name: "subsurface_radius" }, FieldDef { ty: "float3", name: "subsurface_radius_scale" }, FieldDef { ty: "float", name: "subsurface_scatter_anisotropy" }, FieldDef { ty: "float", name: "coat_weight" }, FieldDef { ty: "float3", name: "coat_color" }, FieldDef { ty: "float", name: "coat_roughness" }, FieldDef { ty: "float", name: "coat_roughness_anisotropy" }, FieldDef { ty: "float", name: "coat_ior" }, FieldDef { ty: "float", name: "coat_darkening" }, FieldDef { ty: "float", name: "fuzz_weight" }, FieldDef { ty: "float3", name: "fuzz_color" }, FieldDef { ty: "float", name: "fuzz_roughness" }, FieldDef { ty: "float", name: "emission_luminance" }, FieldDef { ty: "float3", name: "emission_color" }, FieldDef { ty: "float", name: "thin_film_weight" }, FieldDef { ty: "float", name: "thin_film_thickness" }, FieldDef { ty: "float", name: "thin_film_ior" }, FieldDef { ty: "float", name: "geometry_opacity" }, FieldDef { ty: "int", name: "geometry_thin_walled" }, FieldDef { ty: "float3", name: "geometry_normal" }, FieldDef { ty: "float3", name: "geometry_tangent" }, FieldDef { ty: "float3", name: "geometry_coat_normal" }, FieldDef { ty: "float3", name: "geometry_coat_tangent" }, FieldDef { ty: "float", name: "surface_mix_weight" }],
        declared_methods: &["SHADER_NODE_CLASS", "NODE_SOCKET_API", "has_surface_transparent", "has_surface_emission", "has_surface_bssrdf", "has_dispersion", "simplify_settings", "expand", "has_bump", "has_bssrdf_bump", "has_implicit_volume", "is_possibly_nonzero", "is_thin_wall", "subsurface_has_positive_weight"] },
    ClassDef { name: "PrincipledBsdfNode", base: "BsdfBaseNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "base_color" }, FieldDef { ty: "float", name: "metallic" }, FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "ior" }, FieldDef { ty: "int", name: "thin_wall" }, FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "float", name: "alpha" }, FieldDef { ty: "float", name: "diffuse_roughness" }, FieldDef { ty: "ClosureType", name: "subsurface_method" }, FieldDef { ty: "float", name: "subsurface_weight" }, FieldDef { ty: "float3", name: "subsurface_radius" }, FieldDef { ty: "float", name: "subsurface_scale" }, FieldDef { ty: "float", name: "subsurface_ior" }, FieldDef { ty: "float", name: "subsurface_anisotropy" }, FieldDef { ty: "ClosureType", name: "distribution" }, FieldDef { ty: "float", name: "specular_ior_level" }, FieldDef { ty: "float3", name: "specular_tint" }, FieldDef { ty: "float", name: "anisotropic" }, FieldDef { ty: "float", name: "anisotropic_rotation" }, FieldDef { ty: "float3", name: "tangent" }, FieldDef { ty: "float", name: "transmission_weight" }, FieldDef { ty: "float", name: "transmission_dispersion_scale" }, FieldDef { ty: "float", name: "transmission_dispersion_abbe_number" }, FieldDef { ty: "float", name: "sheen_weight" }, FieldDef { ty: "float", name: "sheen_roughness" }, FieldDef { ty: "float3", name: "sheen_tint" }, FieldDef { ty: "float", name: "coat_weight" }, FieldDef { ty: "float", name: "coat_roughness" }, FieldDef { ty: "float", name: "coat_ior" }, FieldDef { ty: "float3", name: "coat_tint" }, FieldDef { ty: "float3", name: "coat_normal" }, FieldDef { ty: "float3", name: "emission_color" }, FieldDef { ty: "float", name: "emission_strength" }, FieldDef { ty: "float", name: "surface_mix_weight" }, FieldDef { ty: "float", name: "thin_film_thickness" }, FieldDef { ty: "float", name: "thin_film_ior" }],
        declared_methods: &["SHADER_NODE_CLASS", "subsurface_has_positive_weight", "has_surface_bssrdf", "has_bssrdf_bump", "simplify_settings", "NODE_SOCKET_API", "has_attribute_dependency", "has_surface_transparent", "has_surface_emission", "has_dispersion", "has_nonzero_weight"] },
    ClassDef { name: "TranslucentBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &[] },
    ClassDef { name: "TransparentBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "RayPortalBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "position" }, FieldDef { ty: "float3", name: "direction" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_feature"] },
    ClassDef { name: "SheenBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "ClosureType", name: "distribution" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "MetallicBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "edge_tint" }, FieldDef { ty: "float3", name: "ior" }, FieldDef { ty: "float3", name: "k" }, FieldDef { ty: "float3", name: "tangent" }, FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "anisotropy" }, FieldDef { ty: "float", name: "rotation" }, FieldDef { ty: "float", name: "thin_film_thickness" }, FieldDef { ty: "float", name: "thin_film_ior" }, FieldDef { ty: "ClosureType", name: "distribution" }, FieldDef { ty: "ClosureType", name: "fresnel_type" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_closure_type", "NODE_SOCKET_API", "has_attribute_dependency", "is_isotropic"] },
    ClassDef { name: "GlossyBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "tangent" }, FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "anisotropy" }, FieldDef { ty: "float", name: "rotation" }, FieldDef { ty: "ClosureType", name: "distribution" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_closure_type", "NODE_SOCKET_API", "has_attribute_dependency", "is_isotropic"] },
    ClassDef { name: "GlassBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "tangent" }, FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "anisotropy" }, FieldDef { ty: "float", name: "rotation" }, FieldDef { ty: "float", name: "IOR" }, FieldDef { ty: "float", name: "thin_film_thickness" }, FieldDef { ty: "float", name: "thin_film_ior" }, FieldDef { ty: "ClosureType", name: "distribution" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_closure_type", "NODE_SOCKET_API", "has_attribute_dependency", "is_isotropic"] },
    ClassDef { name: "RefractionBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "IOR" }, FieldDef { ty: "ClosureType", name: "distribution" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "ToonBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "smooth" }, FieldDef { ty: "float", name: "size" }, FieldDef { ty: "ClosureType", name: "component" }],
        declared_methods: &[] },
    ClassDef { name: "SubsurfaceScatteringNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float3", name: "radius" }, FieldDef { ty: "float", name: "subsurface_ior" }, FieldDef { ty: "float", name: "subsurface_roughness" }, FieldDef { ty: "float", name: "subsurface_anisotropy" }, FieldDef { ty: "ClosureType", name: "method" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_bssrdf_bump", "get_closure_type"] },
    ClassDef { name: "EmissionNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "strength" }, FieldDef { ty: "float", name: "surface_mix_weight" }, FieldDef { ty: "float", name: "volume_mix_weight" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_surface_emission", "has_volume_support", "is_linear_operation", "get_feature"] },
    ClassDef { name: "BackgroundNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "strength" }, FieldDef { ty: "float", name: "surface_mix_weight" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation", "get_feature"] },
    ClassDef { name: "HoldoutNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "surface_mix_weight" }, FieldDef { ty: "float", name: "volume_mix_weight" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "AmbientOcclusionNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "distance" }, FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "int", name: "samples" }, FieldDef { ty: "bool", name: "only_local" }, FieldDef { ty: "bool", name: "inside" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_feature"] },
    ClassDef { name: "VolumeNode", base: "ShaderNode", registration: "SHADER_NODE_BASE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "density" }, FieldDef { ty: "float", name: "volume_mix_weight" }],
        declared_methods: &["SHADER_NODE_BASE_CLASS", "compile", "get_feature", "get_closure_type", "has_volume_support", "equals"] },
    ClassDef { name: "AbsorptionVolumeNode", base: "VolumeNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &[] },
    ClassDef { name: "ScatterVolumeNode", base: "VolumeNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "anisotropy" }, FieldDef { ty: "float", name: "IOR" }, FieldDef { ty: "float", name: "backscatter" }, FieldDef { ty: "float", name: "alpha" }, FieldDef { ty: "float", name: "diameter" }, FieldDef { ty: "ClosureType", name: "phase" }],
        declared_methods: &[] },
    ClassDef { name: "VolumeCoefficientsNode", base: "ScatterVolumeNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "scatter_coeffs" }, FieldDef { ty: "float3", name: "absorption_coeffs" }, FieldDef { ty: "float3", name: "emission_coeffs" }],
        declared_methods: &[] },
    ClassDef { name: "PrincipledVolumeNode", base: "VolumeNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ustring", name: "density_attribute" }, FieldDef { ty: "ustring", name: "color_attribute" }, FieldDef { ty: "ustring", name: "temperature_attribute" }, FieldDef { ty: "float", name: "anisotropy" }, FieldDef { ty: "float3", name: "absorption_color" }, FieldDef { ty: "float", name: "emission_strength" }, FieldDef { ty: "float3", name: "emission_color" }, FieldDef { ty: "float", name: "blackbody_intensity" }, FieldDef { ty: "float3", name: "blackbody_tint" }, FieldDef { ty: "float", name: "temperature" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency"] },
    ClassDef { name: "PrincipledHairBsdfNode", base: "BsdfBaseNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "roughness" }, FieldDef { ty: "float", name: "radial_roughness" }, FieldDef { ty: "float", name: "random_roughness" }, FieldDef { ty: "float", name: "coat" }, FieldDef { ty: "float", name: "ior" }, FieldDef { ty: "float", name: "offset" }, FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "melanin" }, FieldDef { ty: "float", name: "melanin_redness" }, FieldDef { ty: "float3", name: "tint" }, FieldDef { ty: "float", name: "random_color" }, FieldDef { ty: "float3", name: "absorption_coefficient" }, FieldDef { ty: "float", name: "aspect_ratio" }, FieldDef { ty: "float", name: "R" }, FieldDef { ty: "float", name: "TT" }, FieldDef { ty: "float", name: "TRT" }, FieldDef { ty: "float", name: "surface_mix_weight" }, FieldDef { ty: "float", name: "random" }, FieldDef { ty: "NodePrincipledHairParametrization", name: "parametrization" }, FieldDef { ty: "NodePrincipledHairModel", name: "model" }],
        declared_methods: &["SHADER_NODE_CLASS", "NODE_SOCKET_API", "has_surface_transparent"] },
    ClassDef { name: "HairBsdfNode", base: "BsdfNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ClosureType", name: "component" }, FieldDef { ty: "float", name: "offset" }, FieldDef { ty: "float", name: "roughness_u" }, FieldDef { ty: "float", name: "roughness_v" }, FieldDef { ty: "float3", name: "tangent" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "GeometryNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "get_group", "shader_node_type"] },
    ClassDef { name: "TextureCoordinateNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "bool", name: "from_dupli" }, FieldDef { ty: "bool", name: "use_transform" }, FieldDef { ty: "Transform", name: "ob_tfm" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "shader_node_type"] },
    ClassDef { name: "UVMapNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ustring", name: "attribute" }, FieldDef { ty: "bool", name: "from_dupli" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "shader_node_type"] },
    ClassDef { name: "LightPathNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &[] },
    ClassDef { name: "LightFalloffNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "strength" }, FieldDef { ty: "float", name: "smooth" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "ObjectInfoNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &[] },
    ClassDef { name: "ParticleInfoNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency"] },
    ClassDef { name: "HairInfoNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying"] },
    ClassDef { name: "PointInfoNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying"] },
    ClassDef { name: "VolumeInfoNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "expand"] },
    ClassDef { name: "VertexColorNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ustring", name: "layer_name" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "expand"] },
    ClassDef { name: "ValueNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "value" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "ColorNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "value" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "AddClosureNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MixClosureNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "fac" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MixClosureWeightNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "weight" }, FieldDef { ty: "float", name: "fac" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "InvertNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "float3", name: "color" }],
        declared_methods: &["SHADER_NODE_CLASS", "NODE_SOCKET_API"] },
    ClassDef { name: "MixNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeMix", name: "mix_type" }, FieldDef { ty: "bool", name: "use_clamp" }, FieldDef { ty: "float3", name: "color1" }, FieldDef { ty: "float3", name: "color2" }, FieldDef { ty: "float", name: "fac" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MixColorNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "a" }, FieldDef { ty: "float3", name: "b" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "bool", name: "use_clamp" }, FieldDef { ty: "bool", name: "use_clamp_result" }, FieldDef { ty: "NodeMix", name: "blend_type" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MixFloatNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "a" }, FieldDef { ty: "float", name: "b" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "bool", name: "use_clamp" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MixVectorNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "a" }, FieldDef { ty: "float3", name: "b" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "bool", name: "use_clamp" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MixVectorNonUniformNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "a" }, FieldDef { ty: "float3", name: "b" }, FieldDef { ty: "float3", name: "fac" }, FieldDef { ty: "bool", name: "use_clamp" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "CombineColorNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeCombSepColorType", name: "color_type" }, FieldDef { ty: "float", name: "r" }, FieldDef { ty: "float", name: "g" }, FieldDef { ty: "float", name: "b" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "CombineXYZNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_COMBINE_VECTOR",
        fields: &[FieldDef { ty: "float", name: "x" }, FieldDef { ty: "float", name: "y" }, FieldDef { ty: "float", name: "z" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation", "shader_node_type"] },
    ClassDef { name: "GammaNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "gamma" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "BrightContrastNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "float", name: "bright" }, FieldDef { ty: "float", name: "contrast" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "SeparateColorNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeCombSepColorType", name: "color_type" }, FieldDef { ty: "float3", name: "color" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "SeparateXYZNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_SEPARATE_VECTOR",
        fields: &[FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation", "shader_node_type"] },
    ClassDef { name: "GetVectorComponentNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_GET_VECTOR_COMPONENT",
        fields: &[FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "int", name: "index" }],
        declared_methods: &["SHADER_NODE_CLASS", "shader_node_type"] },
    ClassDef { name: "HSVNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "hue" }, FieldDef { ty: "float", name: "saturation" }, FieldDef { ty: "float", name: "value" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "float3", name: "color" }],
        declared_methods: &[] },
    ClassDef { name: "AttributeNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "ustring", name: "attribute" }, FieldDef { ty: "float3", name: "missing" }, FieldDef { ty: "float", name: "missing_alpha" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "shader_node_type"] },
    ClassDef { name: "CameraNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "FresnelNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "float", name: "IOR" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "LayerWeightNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "float", name: "blend" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "WireframeNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "size" }, FieldDef { ty: "bool", name: "use_pixel_size" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "WavelengthNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "wavelength" }],
        declared_methods: &[] },
    ClassDef { name: "BlackbodyNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "temperature" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "VectorMapRangeNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float3", name: "from_min" }, FieldDef { ty: "float3", name: "from_max" }, FieldDef { ty: "float3", name: "to_min" }, FieldDef { ty: "float3", name: "to_max" }, FieldDef { ty: "float3", name: "steps" }, FieldDef { ty: "NodeMapRangeType", name: "range_type" }, FieldDef { ty: "bool", name: "use_clamp" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "MapRangeNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "value" }, FieldDef { ty: "float", name: "from_min" }, FieldDef { ty: "float", name: "from_max" }, FieldDef { ty: "float", name: "to_min" }, FieldDef { ty: "float", name: "to_max" }, FieldDef { ty: "float", name: "steps" }, FieldDef { ty: "NodeMapRangeType", name: "range_type" }, FieldDef { ty: "bool", name: "clamp" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation"] },
    ClassDef { name: "ClampNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "value" }, FieldDef { ty: "float", name: "min" }, FieldDef { ty: "float", name: "max" }, FieldDef { ty: "NodeClampType", name: "clamp_type" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "MathNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "value1" }, FieldDef { ty: "float", name: "value2" }, FieldDef { ty: "float", name: "value3" }, FieldDef { ty: "NodeMathType", name: "math_type" }, FieldDef { ty: "bool", name: "use_clamp" }],
        declared_methods: &["SHADER_NODE_CLASS", "constant_fold", "is_linear_operation"] },
    ClassDef { name: "BooleanMathNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "int", name: "boolean1" }, FieldDef { ty: "int", name: "boolean2" }, FieldDef { ty: "NodeBooleanMathType", name: "math_type" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "IntegerMathNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "int", name: "value1" }, FieldDef { ty: "int", name: "value2" }, FieldDef { ty: "int", name: "value3" }, FieldDef { ty: "NodeIntegerMathType", name: "math_type" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "NormalNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float3", name: "direction" }, FieldDef { ty: "float3", name: "normal" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "VectorMathNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_VECTOR_MATH",
        fields: &[FieldDef { ty: "float3", name: "vector1" }, FieldDef { ty: "float3", name: "vector2" }, FieldDef { ty: "float3", name: "vector3" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "NodeVectorMathType", name: "math_type" }],
        declared_methods: &["SHADER_NODE_CLASS", "is_linear_operation", "shader_node_type"] },
    ClassDef { name: "VectorRotateNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_VECTOR_ROTATE",
        fields: &[FieldDef { ty: "NodeVectorRotateType", name: "rotate_type" }, FieldDef { ty: "bool", name: "invert" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float3", name: "center" }, FieldDef { ty: "float3", name: "axis" }, FieldDef { ty: "float", name: "angle" }, FieldDef { ty: "float3", name: "rotation" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "VectorTransformNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_VECTOR_TRANSFORM",
        fields: &[FieldDef { ty: "NodeVectorTransformType", name: "transform_type" }, FieldDef { ty: "NodeVectorTransformConvertSpace", name: "convert_from" }, FieldDef { ty: "NodeVectorTransformConvertSpace", name: "convert_to" }, FieldDef { ty: "float3", name: "vector" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "BumpNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "bool", name: "invert" }, FieldDef { ty: "bool", name: "use_object_space" }, FieldDef { ty: "float", name: "height" }, FieldDef { ty: "float", name: "filter_width" }, FieldDef { ty: "float", name: "sample_center" }, FieldDef { ty: "float", name: "sample_x" }, FieldDef { ty: "float", name: "sample_y" }, FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "float", name: "strength" }, FieldDef { ty: "float", name: "distance" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_spatial_varying", "get_feature"] },
    ClassDef { name: "CurvesNode", base: "ShaderNode", registration: "SHADER_NODE_BASE_CLASS", shader_node_type: "NODE_CURVES",
        fields: &[FieldDef { ty: "array<packed_float3>", name: "curves" }, FieldDef { ty: "float", name: "min_x" }, FieldDef { ty: "float", name: "max_x" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "float3", name: "value" }, FieldDef { ty: "bool", name: "extrapolate" }],
        declared_methods: &["constant_fold", "compile", "shader_node_type"] },
    ClassDef { name: "RGBCurvesNode", base: "CurvesNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "VectorCurvesNode", base: "CurvesNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "FloatCurveNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "array<float>", name: "curve" }, FieldDef { ty: "float", name: "min_x" }, FieldDef { ty: "float", name: "max_x" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "float", name: "value" }, FieldDef { ty: "bool", name: "extrapolate" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "RGBRampNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "array<packed_float3>", name: "ramp" }, FieldDef { ty: "array<float>", name: "ramp_alpha" }, FieldDef { ty: "float", name: "fac" }, FieldDef { ty: "bool", name: "interpolate" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "SetNormalNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_CLOSURE_SET_NORMAL",
        fields: &[FieldDef { ty: "float3", name: "direction" }],
        declared_methods: &["SHADER_NODE_CLASS"] },
    ClassDef { name: "OSLNode", base: "ShaderNode", registration: "SHADER_NODE_NO_CLONE_CLASS", shader_node_type: "",
        fields: &[],
        declared_methods: &["create", "delete", "clone", "attributes", "input_default_value", "add_input", "add_output", "SHADER_NODE_NO_CLONE_CLASS", "has_spatial_varying", "has_volume_support", "get_feature", "equals"] },
    ClassDef { name: "NormalMapNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeNormalMapSpace", name: "space" }, FieldDef { ty: "ustring", name: "attribute" }, FieldDef { ty: "float", name: "strength" }, FieldDef { ty: "float3", name: "color" }, FieldDef { ty: "int", name: "convention" }, FieldDef { ty: "int", name: "base" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying"] },
    ClassDef { name: "RadialTilingNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "bool", name: "use_normalize" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float", name: "r_gon_sides" }, FieldDef { ty: "float", name: "r_gon_roundness" }],
        declared_methods: &[] },
    ClassDef { name: "TangentNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_TANGENT",
        fields: &[FieldDef { ty: "NodeTangentDirectionType", name: "direction_type" }, FieldDef { ty: "NodeTangentAxis", name: "axis" }, FieldDef { ty: "ustring", name: "attribute" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "has_spatial_varying", "shader_node_type"] },
    ClassDef { name: "BevelNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "radius" }, FieldDef { ty: "float3", name: "normal" }, FieldDef { ty: "int", name: "samples" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_feature"] },
    ClassDef { name: "DisplacementNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeNormalMapSpace", name: "space" }, FieldDef { ty: "float", name: "height" }, FieldDef { ty: "float", name: "midlevel" }, FieldDef { ty: "float", name: "scale" }, FieldDef { ty: "float3", name: "normal" }],
        declared_methods: &["SHADER_NODE_CLASS", "get_feature"] },
    ClassDef { name: "VectorDisplacementNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "NodeNormalMapSpace", name: "space" }, FieldDef { ty: "ustring", name: "attribute" }, FieldDef { ty: "float3", name: "vector" }, FieldDef { ty: "float", name: "midlevel" }, FieldDef { ty: "float", name: "scale" }],
        declared_methods: &["SHADER_NODE_CLASS", "has_attribute_dependency", "constant_fold", "get_feature"] },
    ClassDef { name: "RaycastNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "NODE_RAYCAST",
        fields: &[FieldDef { ty: "float3", name: "position" }, FieldDef { ty: "float3", name: "direction" }, FieldDef { ty: "float", name: "length" }, FieldDef { ty: "bool", name: "only_local" }],
        declared_methods: &["SHADER_NODE_CLASS", "global_attributes", "has_spatial_varying", "get_feature", "shader_node_type", "add_output_attribute_socket"] },
    ClassDef { name: "SceneTimeNode", base: "ShaderNode", registration: "SHADER_NODE_CLASS", shader_node_type: "",
        fields: &[FieldDef { ty: "float", name: "seconds" }, FieldDef { ty: "float", name: "frame" }],
        declared_methods: &[] },
];

pub fn class_def(name: &str) -> Option<&'static ClassDef> {
    CLASS_DEFS.iter().find(|c| c.name == name)
}

/// Ancestor chain of a class, nearest base first, cycle-safe.
pub fn class_ancestors(name: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut cur = name;
    while let Some(def) = class_def(cur) {
        if def.base.is_empty() || out.contains(&def.base) { break; }
        out.push(def.base);
        cur = def.base;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_defaults_skip() {
        assert!(TextureMapping::default().skip());
        let mut m = TextureMapping::default();
        m.scale = Float3::splat(2.0);
        assert!(!m.skip());
    }
    #[test]
    fn class_inventory_complete() {
        assert!(class_def("PrincipledBsdfNode").is_some());
        assert!(class_def("OSLNode").is_some());
        assert!(class_def("ConvertNode").is_some());
        assert_eq!(class_ancestors("ImageTextureNode"),
                   vec!["ImageSlotTextureNode", "TextureNode", "ShaderNode"]);
    }
    #[test]
    fn enum_tables_verified() {
        assert!(ENUM_NODE_MIX.iter().any(|(n, v)| *n == "NODE_MIX_BLEND" && *v == 0));
        assert!(ENUM_INTERPOLATION_TYPE.iter().any(|(n, v)| *n == "INTERPOLATION_NONE" && *v == 255));
    }
}

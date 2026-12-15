//! SVM node/closure type enums and packed inputs.
//! Rust conversion of upstream Cycles `svm/types.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/types.h";
pub const ORIGINAL_LINES: u32 = 618;
pub const STATUS: &str = "written";

pub const SVM_INPUT_STACK_OFFSET_MASK: u32 = 2143289344;
pub const SVM_STACK_SIZE: u32 = 255;
pub const SVM_BUMP_EVAL_STATE_SIZE: u32 = 10;
pub const CLOSURE_WEIGHT_CUTOFF: f32 = 1e-05;
pub const THINFILM_THICKNESS_CUTOFF: f32 = 0.1;

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderNodeType {
    NODE_END = 0,
    NODE_SHADER_JUMP = 1,
    NODE_CLOSURE_BSDF = 2,
    NODE_CLOSURE_EMISSION = 3,
    NODE_CLOSURE_BACKGROUND = 4,
    NODE_CLOSURE_SET_WEIGHT = 5,
    NODE_CLOSURE_WEIGHT = 6,
    NODE_EMISSION_WEIGHT = 7,
    NODE_MIX_CLOSURE = 8,
    NODE_JUMP_IF_ZERO = 9,
    NODE_JUMP_IF_ONE = 10,
    NODE_GEOMETRY = 11,
    NODE_GEOMETRY_DERIVATIVE = 12,
    NODE_CONVERT = 13,
    NODE_CONVERT_DERIVATIVE = 14,
    NODE_TEX_COORD = 15,
    NODE_TEX_COORD_DERIVATIVE = 16,
    NODE_VALUE_F = 17,
    NODE_VALUE_F_DERIVATIVE = 18,
    NODE_VALUE_V = 19,
    NODE_VALUE_V_DERIVATIVE = 20,
    NODE_ATTR = 21,
    NODE_ATTR_DERIVATIVE = 22,
    NODE_SET_DISPLACEMENT = 23,
    NODE_DISPLACEMENT = 24,
    NODE_VECTOR_DISPLACEMENT = 25,
    NODE_TEX_IMAGE = 26,
    NODE_TEX_IMAGE_DERIVATIVE = 27,
    NODE_TEX_IMAGE_BOX = 28,
    NODE_TEX_IMAGE_BOX_DERIVATIVE = 29,
    NODE_TEX_NOISE = 30,
    NODE_SET_BUMP = 31,
    NODE_CLOSURE_SET_NORMAL = 32,
    NODE_ENTER_BUMP_EVAL = 33,
    NODE_LEAVE_BUMP_EVAL = 34,
    NODE_HSV = 35,
    NODE_CLOSURE_HOLDOUT = 36,
    NODE_FRESNEL = 37,
    NODE_LAYER_WEIGHT = 38,
    NODE_CLOSURE_VOLUME = 39,
    NODE_VOLUME_COEFFICIENTS = 40,
    NODE_PRINCIPLED_VOLUME = 41,
    NODE_MATH = 42,
    NODE_BOOLEAN_MATH = 43,
    NODE_INTEGER_MATH = 44,
    NODE_VECTOR_MATH = 45,
    NODE_VECTOR_MATH_DERIVATIVE = 46,
    NODE_RGB_RAMP = 47,
    NODE_GAMMA = 48,
    NODE_BRIGHTCONTRAST = 49,
    NODE_LIGHT_PATH = 50,
    NODE_OBJECT_INFO = 51,
    NODE_PARTICLE_INFO = 52,
    NODE_HAIR_INFO = 53,
    NODE_POINT_INFO = 54,
    NODE_TEXTURE_MAPPING = 55,
    NODE_TEXTURE_MAPPING_DERIVATIVE = 56,
    NODE_MAPPING = 57,
    NODE_MAPPING_DERIVATIVE = 58,
    NODE_MIN_MAX = 59,
    NODE_CAMERA = 60,
    NODE_TEX_ENVIRONMENT = 61,
    NODE_TEX_ENVIRONMENT_DERIVATIVE = 62,
    NODE_TEX_SKY = 63,
    NODE_TEX_GRADIENT = 64,
    NODE_TEX_VORONOI = 65,
    NODE_TEX_GABOR = 66,
    NODE_TEX_WAVE = 67,
    NODE_TEX_MAGIC = 68,
    NODE_TEX_CHECKER = 69,
    NODE_TEX_BRICK = 70,
    NODE_TEX_WHITE_NOISE = 71,
    NODE_NORMAL = 72,
    NODE_LIGHT_FALLOFF = 73,
    NODE_IES = 74,
    NODE_CURVES = 75,
    NODE_TANGENT = 76,
    NODE_TANGENT_DERIVATIVE = 77,
    NODE_NORMAL_MAP = 78,
    NODE_RADIAL_TILING = 79,
    NODE_INVERT = 80,
    NODE_MIX = 81,
    NODE_SEPARATE_COLOR = 82,
    NODE_COMBINE_COLOR = 83,
    NODE_SEPARATE_VECTOR = 84,
    NODE_SEPARATE_VECTOR_DERIVATIVE = 85,
    NODE_COMBINE_VECTOR = 86,
    NODE_COMBINE_VECTOR_DERIVATIVE = 87,
    NODE_GET_VECTOR_COMPONENT = 88,
    NODE_GET_VECTOR_COMPONENT_DERIVATIVE = 89,
    NODE_VECTOR_ROTATE = 90,
    NODE_VECTOR_TRANSFORM = 91,
    NODE_WIREFRAME = 92,
    NODE_WAVELENGTH = 93,
    NODE_BLACKBODY = 94,
    NODE_MAP_RANGE = 95,
    NODE_VECTOR_MAP_RANGE = 96,
    NODE_CLAMP = 97,
    NODE_BEVEL = 98,
    NODE_AMBIENT_OCCLUSION = 99,
    NODE_RAYCAST = 100,
    NODE_AOV_START = 101,
    NODE_AOV_COLOR = 102,
    NODE_AOV_VALUE = 103,
    NODE_FLOAT_CURVE = 104,
    NODE_MIX_COLOR = 105,
    NODE_MIX_FLOAT = 106,
    NODE_MIX_VECTOR = 107,
    NODE_MIX_VECTOR_NON_UNIFORM = 108,
    NODE_SCENE_TIME = 109,
    NODE_NONE = 110,
    NODE_PAD1 = 111,
    NODE_NUM = 112,
}
impl ShaderNodeType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_END),
            1 => Some(Self::NODE_SHADER_JUMP),
            2 => Some(Self::NODE_CLOSURE_BSDF),
            3 => Some(Self::NODE_CLOSURE_EMISSION),
            4 => Some(Self::NODE_CLOSURE_BACKGROUND),
            5 => Some(Self::NODE_CLOSURE_SET_WEIGHT),
            6 => Some(Self::NODE_CLOSURE_WEIGHT),
            7 => Some(Self::NODE_EMISSION_WEIGHT),
            8 => Some(Self::NODE_MIX_CLOSURE),
            9 => Some(Self::NODE_JUMP_IF_ZERO),
            10 => Some(Self::NODE_JUMP_IF_ONE),
            11 => Some(Self::NODE_GEOMETRY),
            12 => Some(Self::NODE_GEOMETRY_DERIVATIVE),
            13 => Some(Self::NODE_CONVERT),
            14 => Some(Self::NODE_CONVERT_DERIVATIVE),
            15 => Some(Self::NODE_TEX_COORD),
            16 => Some(Self::NODE_TEX_COORD_DERIVATIVE),
            17 => Some(Self::NODE_VALUE_F),
            18 => Some(Self::NODE_VALUE_F_DERIVATIVE),
            19 => Some(Self::NODE_VALUE_V),
            20 => Some(Self::NODE_VALUE_V_DERIVATIVE),
            21 => Some(Self::NODE_ATTR),
            22 => Some(Self::NODE_ATTR_DERIVATIVE),
            23 => Some(Self::NODE_SET_DISPLACEMENT),
            24 => Some(Self::NODE_DISPLACEMENT),
            25 => Some(Self::NODE_VECTOR_DISPLACEMENT),
            26 => Some(Self::NODE_TEX_IMAGE),
            27 => Some(Self::NODE_TEX_IMAGE_DERIVATIVE),
            28 => Some(Self::NODE_TEX_IMAGE_BOX),
            29 => Some(Self::NODE_TEX_IMAGE_BOX_DERIVATIVE),
            30 => Some(Self::NODE_TEX_NOISE),
            31 => Some(Self::NODE_SET_BUMP),
            32 => Some(Self::NODE_CLOSURE_SET_NORMAL),
            33 => Some(Self::NODE_ENTER_BUMP_EVAL),
            34 => Some(Self::NODE_LEAVE_BUMP_EVAL),
            35 => Some(Self::NODE_HSV),
            36 => Some(Self::NODE_CLOSURE_HOLDOUT),
            37 => Some(Self::NODE_FRESNEL),
            38 => Some(Self::NODE_LAYER_WEIGHT),
            39 => Some(Self::NODE_CLOSURE_VOLUME),
            40 => Some(Self::NODE_VOLUME_COEFFICIENTS),
            41 => Some(Self::NODE_PRINCIPLED_VOLUME),
            42 => Some(Self::NODE_MATH),
            43 => Some(Self::NODE_BOOLEAN_MATH),
            44 => Some(Self::NODE_INTEGER_MATH),
            45 => Some(Self::NODE_VECTOR_MATH),
            46 => Some(Self::NODE_VECTOR_MATH_DERIVATIVE),
            47 => Some(Self::NODE_RGB_RAMP),
            48 => Some(Self::NODE_GAMMA),
            49 => Some(Self::NODE_BRIGHTCONTRAST),
            50 => Some(Self::NODE_LIGHT_PATH),
            51 => Some(Self::NODE_OBJECT_INFO),
            52 => Some(Self::NODE_PARTICLE_INFO),
            53 => Some(Self::NODE_HAIR_INFO),
            54 => Some(Self::NODE_POINT_INFO),
            55 => Some(Self::NODE_TEXTURE_MAPPING),
            56 => Some(Self::NODE_TEXTURE_MAPPING_DERIVATIVE),
            57 => Some(Self::NODE_MAPPING),
            58 => Some(Self::NODE_MAPPING_DERIVATIVE),
            59 => Some(Self::NODE_MIN_MAX),
            60 => Some(Self::NODE_CAMERA),
            61 => Some(Self::NODE_TEX_ENVIRONMENT),
            62 => Some(Self::NODE_TEX_ENVIRONMENT_DERIVATIVE),
            63 => Some(Self::NODE_TEX_SKY),
            64 => Some(Self::NODE_TEX_GRADIENT),
            65 => Some(Self::NODE_TEX_VORONOI),
            66 => Some(Self::NODE_TEX_GABOR),
            67 => Some(Self::NODE_TEX_WAVE),
            68 => Some(Self::NODE_TEX_MAGIC),
            69 => Some(Self::NODE_TEX_CHECKER),
            70 => Some(Self::NODE_TEX_BRICK),
            71 => Some(Self::NODE_TEX_WHITE_NOISE),
            72 => Some(Self::NODE_NORMAL),
            73 => Some(Self::NODE_LIGHT_FALLOFF),
            74 => Some(Self::NODE_IES),
            75 => Some(Self::NODE_CURVES),
            76 => Some(Self::NODE_TANGENT),
            77 => Some(Self::NODE_TANGENT_DERIVATIVE),
            78 => Some(Self::NODE_NORMAL_MAP),
            79 => Some(Self::NODE_RADIAL_TILING),
            80 => Some(Self::NODE_INVERT),
            81 => Some(Self::NODE_MIX),
            82 => Some(Self::NODE_SEPARATE_COLOR),
            83 => Some(Self::NODE_COMBINE_COLOR),
            84 => Some(Self::NODE_SEPARATE_VECTOR),
            85 => Some(Self::NODE_SEPARATE_VECTOR_DERIVATIVE),
            86 => Some(Self::NODE_COMBINE_VECTOR),
            87 => Some(Self::NODE_COMBINE_VECTOR_DERIVATIVE),
            88 => Some(Self::NODE_GET_VECTOR_COMPONENT),
            89 => Some(Self::NODE_GET_VECTOR_COMPONENT_DERIVATIVE),
            90 => Some(Self::NODE_VECTOR_ROTATE),
            91 => Some(Self::NODE_VECTOR_TRANSFORM),
            92 => Some(Self::NODE_WIREFRAME),
            93 => Some(Self::NODE_WAVELENGTH),
            94 => Some(Self::NODE_BLACKBODY),
            95 => Some(Self::NODE_MAP_RANGE),
            96 => Some(Self::NODE_VECTOR_MAP_RANGE),
            97 => Some(Self::NODE_CLAMP),
            98 => Some(Self::NODE_BEVEL),
            99 => Some(Self::NODE_AMBIENT_OCCLUSION),
            100 => Some(Self::NODE_RAYCAST),
            101 => Some(Self::NODE_AOV_START),
            102 => Some(Self::NODE_AOV_COLOR),
            103 => Some(Self::NODE_AOV_VALUE),
            104 => Some(Self::NODE_FLOAT_CURVE),
            105 => Some(Self::NODE_MIX_COLOR),
            106 => Some(Self::NODE_MIX_FLOAT),
            107 => Some(Self::NODE_MIX_VECTOR),
            108 => Some(Self::NODE_MIX_VECTOR_NON_UNIFORM),
            109 => Some(Self::NODE_SCENE_TIME),
            110 => Some(Self::NODE_NONE),
            111 => Some(Self::NODE_PAD1),
            112 => Some(Self::NODE_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeAttributeOutputType {
    NODE_ATTR_OUTPUT_FLOAT3 = 0,
    NODE_ATTR_OUTPUT_FLOAT = 1,
    NODE_ATTR_OUTPUT_FLOAT_ALPHA = 2,
}
impl NodeAttributeOutputType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_ATTR_OUTPUT_FLOAT3),
            1 => Some(Self::NODE_ATTR_OUTPUT_FLOAT),
            2 => Some(Self::NODE_ATTR_OUTPUT_FLOAT_ALPHA),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeAttributeType {
    NODE_ATTR_FLOAT = 0,
    NODE_ATTR_FLOAT2 = 1,
    NODE_ATTR_FLOAT3 = 2,
    NODE_ATTR_FLOAT4 = 3,
    NODE_ATTR_RGBA = 4,
    NODE_ATTR_MATRIX = 5,
    NODE_ATTR_QUATERNION = 6,
    NODE_ATTR_SPHERICAL_HARMONICS_REST = 7,
}
impl NodeAttributeType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_ATTR_FLOAT),
            1 => Some(Self::NODE_ATTR_FLOAT2),
            2 => Some(Self::NODE_ATTR_FLOAT3),
            3 => Some(Self::NODE_ATTR_FLOAT4),
            4 => Some(Self::NODE_ATTR_RGBA),
            5 => Some(Self::NODE_ATTR_MATRIX),
            6 => Some(Self::NODE_ATTR_QUATERNION),
            7 => Some(Self::NODE_ATTR_SPHERICAL_HARMONICS_REST),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeGeometry {
    NODE_GEOM_P = 0,
    NODE_GEOM_N = 1,
    NODE_GEOM_T = 2,
    NODE_GEOM_I = 3,
    NODE_GEOM_Ng = 4,
    NODE_GEOM_uv = 5,
}
impl NodeGeometry {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_GEOM_P),
            1 => Some(Self::NODE_GEOM_N),
            2 => Some(Self::NODE_GEOM_T),
            3 => Some(Self::NODE_GEOM_I),
            4 => Some(Self::NODE_GEOM_Ng),
            5 => Some(Self::NODE_GEOM_uv),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeObjectInfo {
    NODE_INFO_OB_LOCATION = 0,
    NODE_INFO_OB_COLOR = 1,
    NODE_INFO_OB_ALPHA = 2,
    NODE_INFO_OB_INDEX = 3,
    NODE_INFO_MAT_INDEX = 4,
    NODE_INFO_OB_RANDOM = 5,
}
impl NodeObjectInfo {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_INFO_OB_LOCATION),
            1 => Some(Self::NODE_INFO_OB_COLOR),
            2 => Some(Self::NODE_INFO_OB_ALPHA),
            3 => Some(Self::NODE_INFO_OB_INDEX),
            4 => Some(Self::NODE_INFO_MAT_INDEX),
            5 => Some(Self::NODE_INFO_OB_RANDOM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeParticleInfo {
    NODE_INFO_PAR_INDEX = 0,
    NODE_INFO_PAR_RANDOM = 1,
    NODE_INFO_PAR_AGE = 2,
    NODE_INFO_PAR_LIFETIME = 3,
    NODE_INFO_PAR_LOCATION = 4,
    NODE_INFO_PAR_SIZE = 5,
    NODE_INFO_PAR_VELOCITY = 6,
    NODE_INFO_PAR_ANGULAR_VELOCITY = 7,
}
impl NodeParticleInfo {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_INFO_PAR_INDEX),
            1 => Some(Self::NODE_INFO_PAR_RANDOM),
            2 => Some(Self::NODE_INFO_PAR_AGE),
            3 => Some(Self::NODE_INFO_PAR_LIFETIME),
            4 => Some(Self::NODE_INFO_PAR_LOCATION),
            5 => Some(Self::NODE_INFO_PAR_SIZE),
            6 => Some(Self::NODE_INFO_PAR_VELOCITY),
            7 => Some(Self::NODE_INFO_PAR_ANGULAR_VELOCITY),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeHairInfo {
    NODE_INFO_CURVE_IS_STRAND = 0,
    NODE_INFO_CURVE_INTERCEPT = 1,
    NODE_INFO_CURVE_LENGTH = 2,
    NODE_INFO_CURVE_THICKNESS = 3,
    NODE_INFO_CURVE_TANGENT_NORMAL = 4,
    NODE_INFO_CURVE_RANDOM = 5,
}
impl NodeHairInfo {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_INFO_CURVE_IS_STRAND),
            1 => Some(Self::NODE_INFO_CURVE_INTERCEPT),
            2 => Some(Self::NODE_INFO_CURVE_LENGTH),
            3 => Some(Self::NODE_INFO_CURVE_THICKNESS),
            4 => Some(Self::NODE_INFO_CURVE_TANGENT_NORMAL),
            5 => Some(Self::NODE_INFO_CURVE_RANDOM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodePointInfo {
    NODE_INFO_POINT_POSITION = 0,
    NODE_INFO_POINT_RADIUS = 1,
    NODE_INFO_POINT_RANDOM = 2,
}
impl NodePointInfo {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_INFO_POINT_POSITION),
            1 => Some(Self::NODE_INFO_POINT_RADIUS),
            2 => Some(Self::NODE_INFO_POINT_RANDOM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeLightPath {
    NODE_LP_camera = 0,
    NODE_LP_shadow = 1,
    NODE_LP_diffuse = 2,
    NODE_LP_glossy = 3,
    NODE_LP_singular = 4,
    NODE_LP_reflection = 5,
    NODE_LP_transmission = 6,
    NODE_LP_volume_scatter = 7,
    NODE_LP_backfacing = 8,
    NODE_LP_ray_length = 9,
    NODE_LP_ray_depth = 10,
    NODE_LP_ray_diffuse = 11,
    NODE_LP_ray_glossy = 12,
    NODE_LP_ray_transparent = 13,
    NODE_LP_ray_transmission = 14,
    NODE_LP_ray_portal = 15,
}
impl NodeLightPath {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_LP_camera),
            1 => Some(Self::NODE_LP_shadow),
            2 => Some(Self::NODE_LP_diffuse),
            3 => Some(Self::NODE_LP_glossy),
            4 => Some(Self::NODE_LP_singular),
            5 => Some(Self::NODE_LP_reflection),
            6 => Some(Self::NODE_LP_transmission),
            7 => Some(Self::NODE_LP_volume_scatter),
            8 => Some(Self::NODE_LP_backfacing),
            9 => Some(Self::NODE_LP_ray_length),
            10 => Some(Self::NODE_LP_ray_depth),
            11 => Some(Self::NODE_LP_ray_diffuse),
            12 => Some(Self::NODE_LP_ray_glossy),
            13 => Some(Self::NODE_LP_ray_transparent),
            14 => Some(Self::NODE_LP_ray_transmission),
            15 => Some(Self::NODE_LP_ray_portal),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeLightFalloff {
    NODE_LIGHT_FALLOFF_QUADRATIC = 0,
    NODE_LIGHT_FALLOFF_LINEAR = 1,
    NODE_LIGHT_FALLOFF_CONSTANT = 2,
}
impl NodeLightFalloff {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_LIGHT_FALLOFF_QUADRATIC),
            1 => Some(Self::NODE_LIGHT_FALLOFF_LINEAR),
            2 => Some(Self::NODE_LIGHT_FALLOFF_CONSTANT),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeTexCoord {
    NODE_TEXCO_NORMAL = 0,
    NODE_TEXCO_OBJECT = 1,
    NODE_TEXCO_OBJECT_WITH_TRANSFORM = 2,
    NODE_TEXCO_CAMERA = 3,
    NODE_TEXCO_WINDOW = 4,
    NODE_TEXCO_REFLECTION = 5,
    NODE_TEXCO_DUPLI_GENERATED = 6,
    NODE_TEXCO_DUPLI_UV = 7,
    NODE_TEXCO_VOLUME_GENERATED = 8,
}
impl NodeTexCoord {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_TEXCO_NORMAL),
            1 => Some(Self::NODE_TEXCO_OBJECT),
            2 => Some(Self::NODE_TEXCO_OBJECT_WITH_TRANSFORM),
            3 => Some(Self::NODE_TEXCO_CAMERA),
            4 => Some(Self::NODE_TEXCO_WINDOW),
            5 => Some(Self::NODE_TEXCO_REFLECTION),
            6 => Some(Self::NODE_TEXCO_DUPLI_GENERATED),
            7 => Some(Self::NODE_TEXCO_DUPLI_UV),
            8 => Some(Self::NODE_TEXCO_VOLUME_GENERATED),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeMix {
    NODE_MIX_BLEND = 0,
    NODE_MIX_ADD = 1,
    NODE_MIX_MUL = 2,
    NODE_MIX_SUB = 3,
    NODE_MIX_SCREEN = 4,
    NODE_MIX_DIV = 5,
    NODE_MIX_DIFF = 6,
    NODE_MIX_DARK = 7,
    NODE_MIX_LIGHT = 8,
    NODE_MIX_OVERLAY = 9,
    NODE_MIX_DODGE = 10,
    NODE_MIX_BURN = 11,
    NODE_MIX_HUE = 12,
    NODE_MIX_SAT = 13,
    NODE_MIX_VAL = 14,
    NODE_MIX_COL = 15,
    NODE_MIX_SOFT = 16,
    NODE_MIX_LINEAR = 17,
    NODE_MIX_EXCLUSION = 18,
    NODE_MIX_CLAMP = 19,
}
impl NodeMix {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_MIX_BLEND),
            1 => Some(Self::NODE_MIX_ADD),
            2 => Some(Self::NODE_MIX_MUL),
            3 => Some(Self::NODE_MIX_SUB),
            4 => Some(Self::NODE_MIX_SCREEN),
            5 => Some(Self::NODE_MIX_DIV),
            6 => Some(Self::NODE_MIX_DIFF),
            7 => Some(Self::NODE_MIX_DARK),
            8 => Some(Self::NODE_MIX_LIGHT),
            9 => Some(Self::NODE_MIX_OVERLAY),
            10 => Some(Self::NODE_MIX_DODGE),
            11 => Some(Self::NODE_MIX_BURN),
            12 => Some(Self::NODE_MIX_HUE),
            13 => Some(Self::NODE_MIX_SAT),
            14 => Some(Self::NODE_MIX_VAL),
            15 => Some(Self::NODE_MIX_COL),
            16 => Some(Self::NODE_MIX_SOFT),
            17 => Some(Self::NODE_MIX_LINEAR),
            18 => Some(Self::NODE_MIX_EXCLUSION),
            19 => Some(Self::NODE_MIX_CLAMP),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeMathType {
    NODE_MATH_ADD = 0,
    NODE_MATH_SUBTRACT = 1,
    NODE_MATH_MULTIPLY = 2,
    NODE_MATH_DIVIDE = 3,
    NODE_MATH_SINE = 4,
    NODE_MATH_COSINE = 5,
    NODE_MATH_TANGENT = 6,
    NODE_MATH_ARCSINE = 7,
    NODE_MATH_ARCCOSINE = 8,
    NODE_MATH_ARCTANGENT = 9,
    NODE_MATH_POWER = 10,
    NODE_MATH_LOGARITHM = 11,
    NODE_MATH_MINIMUM = 12,
    NODE_MATH_MAXIMUM = 13,
    NODE_MATH_ROUND = 14,
    NODE_MATH_LESS_THAN = 15,
    NODE_MATH_GREATER_THAN = 16,
    NODE_MATH_MODULO = 17,
    NODE_MATH_ABSOLUTE = 18,
    NODE_MATH_ARCTAN2 = 19,
    NODE_MATH_FLOOR = 20,
    NODE_MATH_CEIL = 21,
    NODE_MATH_FRACTION = 22,
    NODE_MATH_SQRT = 23,
    NODE_MATH_INV_SQRT = 24,
    NODE_MATH_SIGN = 25,
    NODE_MATH_EXPONENT = 26,
    NODE_MATH_RADIANS = 27,
    NODE_MATH_DEGREES = 28,
    NODE_MATH_SINH = 29,
    NODE_MATH_COSH = 30,
    NODE_MATH_TANH = 31,
    NODE_MATH_TRUNC = 32,
    NODE_MATH_SNAP = 33,
    NODE_MATH_WRAP = 34,
    NODE_MATH_COMPARE = 35,
    NODE_MATH_MULTIPLY_ADD = 36,
    NODE_MATH_PINGPONG = 37,
    NODE_MATH_SMOOTH_MIN = 38,
    NODE_MATH_SMOOTH_MAX = 39,
    NODE_MATH_FLOORED_MODULO = 40,
}
impl NodeMathType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_MATH_ADD),
            1 => Some(Self::NODE_MATH_SUBTRACT),
            2 => Some(Self::NODE_MATH_MULTIPLY),
            3 => Some(Self::NODE_MATH_DIVIDE),
            4 => Some(Self::NODE_MATH_SINE),
            5 => Some(Self::NODE_MATH_COSINE),
            6 => Some(Self::NODE_MATH_TANGENT),
            7 => Some(Self::NODE_MATH_ARCSINE),
            8 => Some(Self::NODE_MATH_ARCCOSINE),
            9 => Some(Self::NODE_MATH_ARCTANGENT),
            10 => Some(Self::NODE_MATH_POWER),
            11 => Some(Self::NODE_MATH_LOGARITHM),
            12 => Some(Self::NODE_MATH_MINIMUM),
            13 => Some(Self::NODE_MATH_MAXIMUM),
            14 => Some(Self::NODE_MATH_ROUND),
            15 => Some(Self::NODE_MATH_LESS_THAN),
            16 => Some(Self::NODE_MATH_GREATER_THAN),
            17 => Some(Self::NODE_MATH_MODULO),
            18 => Some(Self::NODE_MATH_ABSOLUTE),
            19 => Some(Self::NODE_MATH_ARCTAN2),
            20 => Some(Self::NODE_MATH_FLOOR),
            21 => Some(Self::NODE_MATH_CEIL),
            22 => Some(Self::NODE_MATH_FRACTION),
            23 => Some(Self::NODE_MATH_SQRT),
            24 => Some(Self::NODE_MATH_INV_SQRT),
            25 => Some(Self::NODE_MATH_SIGN),
            26 => Some(Self::NODE_MATH_EXPONENT),
            27 => Some(Self::NODE_MATH_RADIANS),
            28 => Some(Self::NODE_MATH_DEGREES),
            29 => Some(Self::NODE_MATH_SINH),
            30 => Some(Self::NODE_MATH_COSH),
            31 => Some(Self::NODE_MATH_TANH),
            32 => Some(Self::NODE_MATH_TRUNC),
            33 => Some(Self::NODE_MATH_SNAP),
            34 => Some(Self::NODE_MATH_WRAP),
            35 => Some(Self::NODE_MATH_COMPARE),
            36 => Some(Self::NODE_MATH_MULTIPLY_ADD),
            37 => Some(Self::NODE_MATH_PINGPONG),
            38 => Some(Self::NODE_MATH_SMOOTH_MIN),
            39 => Some(Self::NODE_MATH_SMOOTH_MAX),
            40 => Some(Self::NODE_MATH_FLOORED_MODULO),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeBooleanMathType {
    NODE_BOOLEAN_MATH_AND = 0,
    NODE_BOOLEAN_MATH_OR = 1,
    NODE_BOOLEAN_MATH_NOT = 2,
    NODE_BOOLEAN_MATH_NAND = 3,
    NODE_BOOLEAN_MATH_NOR = 4,
    NODE_BOOLEAN_MATH_XNOR = 5,
    NODE_BOOLEAN_MATH_XOR = 6,
    NODE_BOOLEAN_MATH_IMPLY = 7,
    NODE_BOOLEAN_MATH_NIMPLY = 8,
}
impl NodeBooleanMathType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_BOOLEAN_MATH_AND),
            1 => Some(Self::NODE_BOOLEAN_MATH_OR),
            2 => Some(Self::NODE_BOOLEAN_MATH_NOT),
            3 => Some(Self::NODE_BOOLEAN_MATH_NAND),
            4 => Some(Self::NODE_BOOLEAN_MATH_NOR),
            5 => Some(Self::NODE_BOOLEAN_MATH_XNOR),
            6 => Some(Self::NODE_BOOLEAN_MATH_XOR),
            7 => Some(Self::NODE_BOOLEAN_MATH_IMPLY),
            8 => Some(Self::NODE_BOOLEAN_MATH_NIMPLY),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeIntegerMathType {
    NODE_INTEGER_MATH_ADD = 0,
    NODE_INTEGER_MATH_SUBTRACT = 1,
    NODE_INTEGER_MATH_MULTIPLY = 2,
    NODE_INTEGER_MATH_DIVIDE = 3,
    NODE_INTEGER_MATH_MULTIPLY_ADD = 4,
    NODE_INTEGER_MATH_POWER = 5,
    NODE_INTEGER_MATH_FLOORED_MODULO = 6,
    NODE_INTEGER_MATH_ABSOLUTE = 7,
    NODE_INTEGER_MATH_MINIMUM = 8,
    NODE_INTEGER_MATH_MAXIMUM = 9,
    NODE_INTEGER_MATH_GCD = 10,
    NODE_INTEGER_MATH_LCM = 11,
    NODE_INTEGER_MATH_NEGATE = 12,
    NODE_INTEGER_MATH_SIGN = 13,
    NODE_INTEGER_MATH_DIVIDE_FLOOR = 14,
    NODE_INTEGER_MATH_DIVIDE_CEIL = 15,
    NODE_INTEGER_MATH_DIVIDE_ROUND = 16,
    NODE_INTEGER_MATH_MODULO = 17,
}
impl NodeIntegerMathType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_INTEGER_MATH_ADD),
            1 => Some(Self::NODE_INTEGER_MATH_SUBTRACT),
            2 => Some(Self::NODE_INTEGER_MATH_MULTIPLY),
            3 => Some(Self::NODE_INTEGER_MATH_DIVIDE),
            4 => Some(Self::NODE_INTEGER_MATH_MULTIPLY_ADD),
            5 => Some(Self::NODE_INTEGER_MATH_POWER),
            6 => Some(Self::NODE_INTEGER_MATH_FLOORED_MODULO),
            7 => Some(Self::NODE_INTEGER_MATH_ABSOLUTE),
            8 => Some(Self::NODE_INTEGER_MATH_MINIMUM),
            9 => Some(Self::NODE_INTEGER_MATH_MAXIMUM),
            10 => Some(Self::NODE_INTEGER_MATH_GCD),
            11 => Some(Self::NODE_INTEGER_MATH_LCM),
            12 => Some(Self::NODE_INTEGER_MATH_NEGATE),
            13 => Some(Self::NODE_INTEGER_MATH_SIGN),
            14 => Some(Self::NODE_INTEGER_MATH_DIVIDE_FLOOR),
            15 => Some(Self::NODE_INTEGER_MATH_DIVIDE_CEIL),
            16 => Some(Self::NODE_INTEGER_MATH_DIVIDE_ROUND),
            17 => Some(Self::NODE_INTEGER_MATH_MODULO),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeVectorMathType {
    NODE_VECTOR_MATH_ADD = 0,
    NODE_VECTOR_MATH_SUBTRACT = 1,
    NODE_VECTOR_MATH_MULTIPLY = 2,
    NODE_VECTOR_MATH_DIVIDE = 3,
    NODE_VECTOR_MATH_CROSS_PRODUCT = 4,
    NODE_VECTOR_MATH_PROJECT = 5,
    NODE_VECTOR_MATH_REFLECT = 6,
    NODE_VECTOR_MATH_DOT_PRODUCT = 7,
    NODE_VECTOR_MATH_DISTANCE = 8,
    NODE_VECTOR_MATH_LENGTH = 9,
    NODE_VECTOR_MATH_SCALE = 10,
    NODE_VECTOR_MATH_NORMALIZE = 11,
    NODE_VECTOR_MATH_SNAP = 12,
    NODE_VECTOR_MATH_FLOOR = 13,
    NODE_VECTOR_MATH_CEIL = 14,
    NODE_VECTOR_MATH_MODULO = 15,
    NODE_VECTOR_MATH_FRACTION = 16,
    NODE_VECTOR_MATH_ABSOLUTE = 17,
    NODE_VECTOR_MATH_MINIMUM = 18,
    NODE_VECTOR_MATH_MAXIMUM = 19,
    NODE_VECTOR_MATH_WRAP = 20,
    NODE_VECTOR_MATH_SINE = 21,
    NODE_VECTOR_MATH_COSINE = 22,
    NODE_VECTOR_MATH_TANGENT = 23,
    NODE_VECTOR_MATH_REFRACT = 24,
    NODE_VECTOR_MATH_FACEFORWARD = 25,
    NODE_VECTOR_MATH_MULTIPLY_ADD = 26,
    NODE_VECTOR_MATH_POWER = 27,
    NODE_VECTOR_MATH_SIGN = 28,
    NODE_VECTOR_MATH_ROUND = 29,
    NODE_VECTOR_MATH_INTERIOR_VOLUME_SCATTER = 30,
    NODE_VECTOR_MATH_INTERIOR_VOLUME_ABSORPTION = 31,
}
impl NodeVectorMathType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_VECTOR_MATH_ADD),
            1 => Some(Self::NODE_VECTOR_MATH_SUBTRACT),
            2 => Some(Self::NODE_VECTOR_MATH_MULTIPLY),
            3 => Some(Self::NODE_VECTOR_MATH_DIVIDE),
            4 => Some(Self::NODE_VECTOR_MATH_CROSS_PRODUCT),
            5 => Some(Self::NODE_VECTOR_MATH_PROJECT),
            6 => Some(Self::NODE_VECTOR_MATH_REFLECT),
            7 => Some(Self::NODE_VECTOR_MATH_DOT_PRODUCT),
            8 => Some(Self::NODE_VECTOR_MATH_DISTANCE),
            9 => Some(Self::NODE_VECTOR_MATH_LENGTH),
            10 => Some(Self::NODE_VECTOR_MATH_SCALE),
            11 => Some(Self::NODE_VECTOR_MATH_NORMALIZE),
            12 => Some(Self::NODE_VECTOR_MATH_SNAP),
            13 => Some(Self::NODE_VECTOR_MATH_FLOOR),
            14 => Some(Self::NODE_VECTOR_MATH_CEIL),
            15 => Some(Self::NODE_VECTOR_MATH_MODULO),
            16 => Some(Self::NODE_VECTOR_MATH_FRACTION),
            17 => Some(Self::NODE_VECTOR_MATH_ABSOLUTE),
            18 => Some(Self::NODE_VECTOR_MATH_MINIMUM),
            19 => Some(Self::NODE_VECTOR_MATH_MAXIMUM),
            20 => Some(Self::NODE_VECTOR_MATH_WRAP),
            21 => Some(Self::NODE_VECTOR_MATH_SINE),
            22 => Some(Self::NODE_VECTOR_MATH_COSINE),
            23 => Some(Self::NODE_VECTOR_MATH_TANGENT),
            24 => Some(Self::NODE_VECTOR_MATH_REFRACT),
            25 => Some(Self::NODE_VECTOR_MATH_FACEFORWARD),
            26 => Some(Self::NODE_VECTOR_MATH_MULTIPLY_ADD),
            27 => Some(Self::NODE_VECTOR_MATH_POWER),
            28 => Some(Self::NODE_VECTOR_MATH_SIGN),
            29 => Some(Self::NODE_VECTOR_MATH_ROUND),
            30 => Some(Self::NODE_VECTOR_MATH_INTERIOR_VOLUME_SCATTER),
            31 => Some(Self::NODE_VECTOR_MATH_INTERIOR_VOLUME_ABSORPTION),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeClampType {
    NODE_CLAMP_MINMAX = 0,
    NODE_CLAMP_RANGE = 1,
}
impl NodeClampType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_CLAMP_MINMAX),
            1 => Some(Self::NODE_CLAMP_RANGE),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeMapRangeType {
    NODE_MAP_RANGE_LINEAR = 0,
    NODE_MAP_RANGE_STEPPED = 1,
    NODE_MAP_RANGE_SMOOTHSTEP = 2,
    NODE_MAP_RANGE_SMOOTHERSTEP = 3,
}
impl NodeMapRangeType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_MAP_RANGE_LINEAR),
            1 => Some(Self::NODE_MAP_RANGE_STEPPED),
            2 => Some(Self::NODE_MAP_RANGE_SMOOTHSTEP),
            3 => Some(Self::NODE_MAP_RANGE_SMOOTHERSTEP),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeMappingType {
    NODE_MAPPING_TYPE_POINT = 0,
    NODE_MAPPING_TYPE_TEXTURE = 1,
    NODE_MAPPING_TYPE_VECTOR = 2,
    NODE_MAPPING_TYPE_NORMAL = 3,
}
impl NodeMappingType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_MAPPING_TYPE_POINT),
            1 => Some(Self::NODE_MAPPING_TYPE_TEXTURE),
            2 => Some(Self::NODE_MAPPING_TYPE_VECTOR),
            3 => Some(Self::NODE_MAPPING_TYPE_NORMAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeVectorRotateType {
    NODE_VECTOR_ROTATE_TYPE_AXIS = 0,
    NODE_VECTOR_ROTATE_TYPE_AXIS_X = 1,
    NODE_VECTOR_ROTATE_TYPE_AXIS_Y = 2,
    NODE_VECTOR_ROTATE_TYPE_AXIS_Z = 3,
    NODE_VECTOR_ROTATE_TYPE_EULER_XYZ = 4,
}
impl NodeVectorRotateType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_VECTOR_ROTATE_TYPE_AXIS),
            1 => Some(Self::NODE_VECTOR_ROTATE_TYPE_AXIS_X),
            2 => Some(Self::NODE_VECTOR_ROTATE_TYPE_AXIS_Y),
            3 => Some(Self::NODE_VECTOR_ROTATE_TYPE_AXIS_Z),
            4 => Some(Self::NODE_VECTOR_ROTATE_TYPE_EULER_XYZ),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeVectorTransformType {
    NODE_VECTOR_TRANSFORM_TYPE_VECTOR = 0,
    NODE_VECTOR_TRANSFORM_TYPE_POINT = 1,
    NODE_VECTOR_TRANSFORM_TYPE_NORMAL = 2,
}
impl NodeVectorTransformType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_VECTOR_TRANSFORM_TYPE_VECTOR),
            1 => Some(Self::NODE_VECTOR_TRANSFORM_TYPE_POINT),
            2 => Some(Self::NODE_VECTOR_TRANSFORM_TYPE_NORMAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeVectorTransformConvertSpace {
    NODE_VECTOR_TRANSFORM_CONVERT_SPACE_WORLD = 0,
    NODE_VECTOR_TRANSFORM_CONVERT_SPACE_OBJECT = 1,
    NODE_VECTOR_TRANSFORM_CONVERT_SPACE_CAMERA = 2,
}
impl NodeVectorTransformConvertSpace {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_VECTOR_TRANSFORM_CONVERT_SPACE_WORLD),
            1 => Some(Self::NODE_VECTOR_TRANSFORM_CONVERT_SPACE_OBJECT),
            2 => Some(Self::NODE_VECTOR_TRANSFORM_CONVERT_SPACE_CAMERA),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeConvert {
    NODE_CONVERT_FV = 0,
    NODE_CONVERT_FI = 1,
    NODE_CONVERT_CF = 2,
    NODE_CONVERT_CI = 3,
    NODE_CONVERT_VF = 4,
    NODE_CONVERT_VI = 5,
    NODE_CONVERT_IF = 6,
    NODE_CONVERT_IV = 7,
    NODE_CONVERT_NONE = 8,
}
impl NodeConvert {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_CONVERT_FV),
            1 => Some(Self::NODE_CONVERT_FI),
            2 => Some(Self::NODE_CONVERT_CF),
            3 => Some(Self::NODE_CONVERT_CI),
            4 => Some(Self::NODE_CONVERT_VF),
            5 => Some(Self::NODE_CONVERT_VI),
            6 => Some(Self::NODE_CONVERT_IF),
            7 => Some(Self::NODE_CONVERT_IV),
            8 => Some(Self::NODE_CONVERT_NONE),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeNoiseType {
    NODE_NOISE_MULTIFRACTAL = 0,
    NODE_NOISE_FBM = 1,
    NODE_NOISE_HYBRID_MULTIFRACTAL = 2,
    NODE_NOISE_RIDGED_MULTIFRACTAL = 3,
    NODE_NOISE_HETERO_TERRAIN = 4,
}
impl NodeNoiseType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_NOISE_MULTIFRACTAL),
            1 => Some(Self::NODE_NOISE_FBM),
            2 => Some(Self::NODE_NOISE_HYBRID_MULTIFRACTAL),
            3 => Some(Self::NODE_NOISE_RIDGED_MULTIFRACTAL),
            4 => Some(Self::NODE_NOISE_HETERO_TERRAIN),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeGaborType {
    NODE_GABOR_TYPE_2D = 0,
    NODE_GABOR_TYPE_3D = 1,
}
impl NodeGaborType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_GABOR_TYPE_2D),
            1 => Some(Self::NODE_GABOR_TYPE_3D),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeWaveType {
    NODE_WAVE_BANDS = 0,
    NODE_WAVE_RINGS = 1,
}
impl NodeWaveType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_WAVE_BANDS),
            1 => Some(Self::NODE_WAVE_RINGS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeWaveBandsDirection {
    NODE_WAVE_BANDS_DIRECTION_X = 0,
    NODE_WAVE_BANDS_DIRECTION_Y = 1,
    NODE_WAVE_BANDS_DIRECTION_Z = 2,
    NODE_WAVE_BANDS_DIRECTION_DIAGONAL = 3,
}
impl NodeWaveBandsDirection {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_WAVE_BANDS_DIRECTION_X),
            1 => Some(Self::NODE_WAVE_BANDS_DIRECTION_Y),
            2 => Some(Self::NODE_WAVE_BANDS_DIRECTION_Z),
            3 => Some(Self::NODE_WAVE_BANDS_DIRECTION_DIAGONAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeWaveRingsDirection {
    NODE_WAVE_RINGS_DIRECTION_X = 0,
    NODE_WAVE_RINGS_DIRECTION_Y = 1,
    NODE_WAVE_RINGS_DIRECTION_Z = 2,
    NODE_WAVE_RINGS_DIRECTION_SPHERICAL = 3,
}
impl NodeWaveRingsDirection {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_WAVE_RINGS_DIRECTION_X),
            1 => Some(Self::NODE_WAVE_RINGS_DIRECTION_Y),
            2 => Some(Self::NODE_WAVE_RINGS_DIRECTION_Z),
            3 => Some(Self::NODE_WAVE_RINGS_DIRECTION_SPHERICAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeWaveProfile {
    NODE_WAVE_PROFILE_SIN = 0,
    NODE_WAVE_PROFILE_SAW = 1,
    NODE_WAVE_PROFILE_TRI = 2,
}
impl NodeWaveProfile {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_WAVE_PROFILE_SIN),
            1 => Some(Self::NODE_WAVE_PROFILE_SAW),
            2 => Some(Self::NODE_WAVE_PROFILE_TRI),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeSkyType {
    NODE_SKY_PREETHAM = 0,
    NODE_SKY_HOSEK = 1,
    NODE_SKY_SINGLE_SCATTERING = 2,
    NODE_SKY_MULTIPLE_SCATTERING = 3,
}
impl NodeSkyType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_SKY_PREETHAM),
            1 => Some(Self::NODE_SKY_HOSEK),
            2 => Some(Self::NODE_SKY_SINGLE_SCATTERING),
            3 => Some(Self::NODE_SKY_MULTIPLE_SCATTERING),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeGradientType {
    NODE_BLEND_LINEAR = 0,
    NODE_BLEND_QUADRATIC = 1,
    NODE_BLEND_EASING = 2,
    NODE_BLEND_DIAGONAL = 3,
    NODE_BLEND_RADIAL = 4,
    NODE_BLEND_QUADRATIC_SPHERE = 5,
    NODE_BLEND_SPHERICAL = 6,
}
impl NodeGradientType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_BLEND_LINEAR),
            1 => Some(Self::NODE_BLEND_QUADRATIC),
            2 => Some(Self::NODE_BLEND_EASING),
            3 => Some(Self::NODE_BLEND_DIAGONAL),
            4 => Some(Self::NODE_BLEND_RADIAL),
            5 => Some(Self::NODE_BLEND_QUADRATIC_SPHERE),
            6 => Some(Self::NODE_BLEND_SPHERICAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeVoronoiDistanceMetric {
    NODE_VORONOI_EUCLIDEAN = 0,
    NODE_VORONOI_MANHATTAN = 1,
    NODE_VORONOI_CHEBYCHEV = 2,
    NODE_VORONOI_MINKOWSKI = 3,
}
impl NodeVoronoiDistanceMetric {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_VORONOI_EUCLIDEAN),
            1 => Some(Self::NODE_VORONOI_MANHATTAN),
            2 => Some(Self::NODE_VORONOI_CHEBYCHEV),
            3 => Some(Self::NODE_VORONOI_MINKOWSKI),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeVoronoiFeature {
    NODE_VORONOI_F1 = 0,
    NODE_VORONOI_F2 = 1,
    NODE_VORONOI_SMOOTH_F1 = 2,
    NODE_VORONOI_DISTANCE_TO_EDGE = 3,
    NODE_VORONOI_N_SPHERE_RADIUS = 4,
}
impl NodeVoronoiFeature {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_VORONOI_F1),
            1 => Some(Self::NODE_VORONOI_F2),
            2 => Some(Self::NODE_VORONOI_SMOOTH_F1),
            3 => Some(Self::NODE_VORONOI_DISTANCE_TO_EDGE),
            4 => Some(Self::NODE_VORONOI_N_SPHERE_RADIUS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeBlendWeightType {
    NODE_LAYER_WEIGHT_FRESNEL = 0,
    NODE_LAYER_WEIGHT_FACING = 1,
}
impl NodeBlendWeightType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_LAYER_WEIGHT_FRESNEL),
            1 => Some(Self::NODE_LAYER_WEIGHT_FACING),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeTangentDirectionType {
    NODE_TANGENT_RADIAL = 0,
    NODE_TANGENT_UVMAP = 1,
}
impl NodeTangentDirectionType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_TANGENT_RADIAL),
            1 => Some(Self::NODE_TANGENT_UVMAP),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeTangentAxis {
    NODE_TANGENT_AXIS_X = 0,
    NODE_TANGENT_AXIS_Y = 1,
    NODE_TANGENT_AXIS_Z = 2,
}
impl NodeTangentAxis {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_TANGENT_AXIS_X),
            1 => Some(Self::NODE_TANGENT_AXIS_Y),
            2 => Some(Self::NODE_TANGENT_AXIS_Z),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeNormalMapSpace {
    NODE_NORMAL_MAP_TANGENT = 0,
    NODE_NORMAL_MAP_OBJECT = 1,
    NODE_NORMAL_MAP_WORLD = 2,
    NODE_NORMAL_MAP_BLENDER_OBJECT = 3,
    NODE_NORMAL_MAP_BLENDER_WORLD = 4,
}
impl NodeNormalMapSpace {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_NORMAL_MAP_TANGENT),
            1 => Some(Self::NODE_NORMAL_MAP_OBJECT),
            2 => Some(Self::NODE_NORMAL_MAP_WORLD),
            3 => Some(Self::NODE_NORMAL_MAP_BLENDER_OBJECT),
            4 => Some(Self::NODE_NORMAL_MAP_BLENDER_WORLD),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeNormalMapConvention {
    NODE_NORMAL_MAP_CONVENTION_OPENGL = 0,
    NODE_NORMAL_MAP_CONVENTION_DIRECTX = 1,
}
impl NodeNormalMapConvention {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_NORMAL_MAP_CONVENTION_OPENGL),
            1 => Some(Self::NODE_NORMAL_MAP_CONVENTION_DIRECTX),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeNormalMapBase {
    NODE_NORMAL_MAP_BASE_ORIGINAL = 0,
    NODE_NORMAL_MAP_BASE_DISPLACED = 1,
}
impl NodeNormalMapBase {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_NORMAL_MAP_BASE_ORIGINAL),
            1 => Some(Self::NODE_NORMAL_MAP_BASE_DISPLACED),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeNormalMapFlags {
    NODE_NORMAL_MAP_FLAG_SPACE_MASK = 7,
    NODE_NORMAL_MAP_FLAG_DIRECTX = 8,
    NODE_NORMAL_MAP_FLAG_ORIGINAL = 16,
}
impl NodeNormalMapFlags {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            7 => Some(Self::NODE_NORMAL_MAP_FLAG_SPACE_MASK),
            8 => Some(Self::NODE_NORMAL_MAP_FLAG_DIRECTX),
            16 => Some(Self::NODE_NORMAL_MAP_FLAG_ORIGINAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeImageProjection {
    NODE_IMAGE_PROJ_FLAT = 0,
    NODE_IMAGE_PROJ_BOX = 1,
    NODE_IMAGE_PROJ_SPHERE = 2,
    NODE_IMAGE_PROJ_TUBE = 3,
}
impl NodeImageProjection {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_IMAGE_PROJ_FLAT),
            1 => Some(Self::NODE_IMAGE_PROJ_BOX),
            2 => Some(Self::NODE_IMAGE_PROJ_SPHERE),
            3 => Some(Self::NODE_IMAGE_PROJ_TUBE),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeImageFlags {
    NODE_IMAGE_COMPRESS_AS_SRGB = 1,
    NODE_IMAGE_ALPHA_UNASSOCIATE = 2,
}
impl NodeImageFlags {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::NODE_IMAGE_COMPRESS_AS_SRGB),
            2 => Some(Self::NODE_IMAGE_ALPHA_UNASSOCIATE),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeEnvironmentProjection {
    NODE_ENVIRONMENT_EQUIRECTANGULAR = 0,
    NODE_ENVIRONMENT_MIRROR_BALL = 1,
}
impl NodeEnvironmentProjection {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_ENVIRONMENT_EQUIRECTANGULAR),
            1 => Some(Self::NODE_ENVIRONMENT_MIRROR_BALL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeBumpOffset {
    NODE_BUMP_OFFSET_CENTER = 0,
    NODE_BUMP_OFFSET_DX = 1,
    NODE_BUMP_OFFSET_DY = 2,
}
impl NodeBumpOffset {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_BUMP_OFFSET_CENTER),
            1 => Some(Self::NODE_BUMP_OFFSET_DX),
            2 => Some(Self::NODE_BUMP_OFFSET_DY),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeAO {
    NODE_AO_ONLY_LOCAL = 1,
    NODE_AO_INSIDE = 2,
    NODE_AO_GLOBAL_RADIUS = 4,
}
impl NodeAO {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::NODE_AO_ONLY_LOCAL),
            2 => Some(Self::NODE_AO_INSIDE),
            4 => Some(Self::NODE_AO_GLOBAL_RADIUS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderType {
    SHADER_TYPE_SURFACE = 0,
    SHADER_TYPE_VOLUME = 1,
    SHADER_TYPE_DISPLACEMENT = 2,
    SHADER_TYPE_BUMP = 3,
}
impl ShaderType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::SHADER_TYPE_SURFACE),
            1 => Some(Self::SHADER_TYPE_VOLUME),
            2 => Some(Self::SHADER_TYPE_DISPLACEMENT),
            3 => Some(Self::SHADER_TYPE_BUMP),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodePrincipledHairModel {
    NODE_PRINCIPLED_HAIR_CHIANG = 0,
    NODE_PRINCIPLED_HAIR_HUANG = 1,
    NODE_PRINCIPLED_HAIR_MODEL_NUM = 2,
}
impl NodePrincipledHairModel {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_PRINCIPLED_HAIR_CHIANG),
            1 => Some(Self::NODE_PRINCIPLED_HAIR_HUANG),
            2 => Some(Self::NODE_PRINCIPLED_HAIR_MODEL_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodePrincipledHairParametrization {
    NODE_PRINCIPLED_HAIR_REFLECTANCE = 0,
    NODE_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION = 1,
    NODE_PRINCIPLED_HAIR_DIRECT_ABSORPTION = 2,
    NODE_PRINCIPLED_HAIR_PARAMETRIZATION_NUM = 3,
}
impl NodePrincipledHairParametrization {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_PRINCIPLED_HAIR_REFLECTANCE),
            1 => Some(Self::NODE_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION),
            2 => Some(Self::NODE_PRINCIPLED_HAIR_DIRECT_ABSORPTION),
            3 => Some(Self::NODE_PRINCIPLED_HAIR_PARAMETRIZATION_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum NodeCombSepColorType {
    NODE_COMBSEP_COLOR_RGB = 0,
    NODE_COMBSEP_COLOR_HSV = 1,
    NODE_COMBSEP_COLOR_HSL = 2,
}
impl NodeCombSepColorType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::NODE_COMBSEP_COLOR_RGB),
            1 => Some(Self::NODE_COMBSEP_COLOR_HSV),
            2 => Some(Self::NODE_COMBSEP_COLOR_HSL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ClosureType {
    CLOSURE_NONE_ID = 0,
    CLOSURE_BSDF_ID = 1,
    CLOSURE_BSDF_DIFFUSE_ID = 2,
    CLOSURE_BSDF_OREN_NAYAR_ID = 3,
    CLOSURE_BSDF_ROUGH_TRANSLUCENT_ID = 4,
    CLOSURE_BSDF_BURLEY_ID = 5,
    CLOSURE_BSDF_DIFFUSE_RAMP_ID = 6,
    CLOSURE_BSDF_SHEEN_ID = 7,
    CLOSURE_BSDF_DIFFUSE_TOON_ID = 8,
    CLOSURE_BSDF_TRANSLUCENT_ID = 9,
    CLOSURE_BSDF_PHYSICAL_CONDUCTOR = 10,
    CLOSURE_BSDF_F82_CONDUCTOR = 11,
    CLOSURE_BSDF_MICROFACET_GGX_ID = 12,
    CLOSURE_BSDF_MICROFACET_BECKMANN_ID = 13,
    CLOSURE_BSDF_MICROFACET_MULTI_GGX_ID = 14,
    CLOSURE_BSDF_ASHIKHMIN_SHIRLEY_ID = 15,
    CLOSURE_BSDF_ASHIKHMIN_VELVET_ID = 16,
    CLOSURE_BSDF_PHONG_RAMP_ID = 17,
    CLOSURE_BSDF_GLOSSY_TOON_ID = 18,
    CLOSURE_BSDF_HAIR_REFLECTION_ID = 19,
    CLOSURE_BSDF_MICROFACET_BECKMANN_REFRACTION_ID = 20,
    CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID = 21,
    CLOSURE_BSDF_THIN_GLASS_TRANSMISSION_ID = 22,
    CLOSURE_BSDF_HAIR_TRANSMISSION_ID = 23,
    CLOSURE_BSDF_MICROFACET_BECKMANN_GLASS_ID = 24,
    CLOSURE_BSDF_MICROFACET_GGX_GLASS_ID = 25,
    CLOSURE_BSDF_MICROFACET_MULTI_GGX_GLASS_ID = 26,
    CLOSURE_BSDF_HAIR_CHIANG_ID = 27,
    CLOSURE_BSDF_HAIR_HUANG_ID = 28,
    CLOSURE_BSDF_RAY_PORTAL_ID = 29,
    CLOSURE_BSDF_TRANSPARENT_ID = 30,
    CLOSURE_BSSRDF_BURLEY_ID = 31,
    CLOSURE_BSSRDF_RANDOM_WALK_ID = 32,
    CLOSURE_BSSRDF_RANDOM_WALK_LEGACY_ID = 33,
    CLOSURE_BSSRDF_RANDOM_WALK_SKIN_ID = 34,
    CLOSURE_HOLDOUT_ID = 35,
    CLOSURE_VOLUME_ID = 36,
    CLOSURE_VOLUME_ABSORPTION_ID = 37,
    CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID = 38,
    CLOSURE_VOLUME_MIE_ID = 39,
    CLOSURE_VOLUME_FOURNIER_FORAND_ID = 40,
    CLOSURE_VOLUME_RAYLEIGH_ID = 41,
    CLOSURE_VOLUME_DRAINE_ID = 42,
    CLOSURE_BSDF_PRINCIPLED_ID = 43,
    CLOSURE_BSDF_OPEN_PBR_ID = 44,
    NBUILTIN_CLOSURES = 45,
}
impl ClosureType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::CLOSURE_NONE_ID),
            1 => Some(Self::CLOSURE_BSDF_ID),
            2 => Some(Self::CLOSURE_BSDF_DIFFUSE_ID),
            3 => Some(Self::CLOSURE_BSDF_OREN_NAYAR_ID),
            4 => Some(Self::CLOSURE_BSDF_ROUGH_TRANSLUCENT_ID),
            5 => Some(Self::CLOSURE_BSDF_BURLEY_ID),
            6 => Some(Self::CLOSURE_BSDF_DIFFUSE_RAMP_ID),
            7 => Some(Self::CLOSURE_BSDF_SHEEN_ID),
            8 => Some(Self::CLOSURE_BSDF_DIFFUSE_TOON_ID),
            9 => Some(Self::CLOSURE_BSDF_TRANSLUCENT_ID),
            10 => Some(Self::CLOSURE_BSDF_PHYSICAL_CONDUCTOR),
            11 => Some(Self::CLOSURE_BSDF_F82_CONDUCTOR),
            12 => Some(Self::CLOSURE_BSDF_MICROFACET_GGX_ID),
            13 => Some(Self::CLOSURE_BSDF_MICROFACET_BECKMANN_ID),
            14 => Some(Self::CLOSURE_BSDF_MICROFACET_MULTI_GGX_ID),
            15 => Some(Self::CLOSURE_BSDF_ASHIKHMIN_SHIRLEY_ID),
            16 => Some(Self::CLOSURE_BSDF_ASHIKHMIN_VELVET_ID),
            17 => Some(Self::CLOSURE_BSDF_PHONG_RAMP_ID),
            18 => Some(Self::CLOSURE_BSDF_GLOSSY_TOON_ID),
            19 => Some(Self::CLOSURE_BSDF_HAIR_REFLECTION_ID),
            20 => Some(Self::CLOSURE_BSDF_MICROFACET_BECKMANN_REFRACTION_ID),
            21 => Some(Self::CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID),
            22 => Some(Self::CLOSURE_BSDF_THIN_GLASS_TRANSMISSION_ID),
            23 => Some(Self::CLOSURE_BSDF_HAIR_TRANSMISSION_ID),
            24 => Some(Self::CLOSURE_BSDF_MICROFACET_BECKMANN_GLASS_ID),
            25 => Some(Self::CLOSURE_BSDF_MICROFACET_GGX_GLASS_ID),
            26 => Some(Self::CLOSURE_BSDF_MICROFACET_MULTI_GGX_GLASS_ID),
            27 => Some(Self::CLOSURE_BSDF_HAIR_CHIANG_ID),
            28 => Some(Self::CLOSURE_BSDF_HAIR_HUANG_ID),
            29 => Some(Self::CLOSURE_BSDF_RAY_PORTAL_ID),
            30 => Some(Self::CLOSURE_BSDF_TRANSPARENT_ID),
            31 => Some(Self::CLOSURE_BSSRDF_BURLEY_ID),
            32 => Some(Self::CLOSURE_BSSRDF_RANDOM_WALK_ID),
            33 => Some(Self::CLOSURE_BSSRDF_RANDOM_WALK_LEGACY_ID),
            34 => Some(Self::CLOSURE_BSSRDF_RANDOM_WALK_SKIN_ID),
            35 => Some(Self::CLOSURE_HOLDOUT_ID),
            36 => Some(Self::CLOSURE_VOLUME_ID),
            37 => Some(Self::CLOSURE_VOLUME_ABSORPTION_ID),
            38 => Some(Self::CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID),
            39 => Some(Self::CLOSURE_VOLUME_MIE_ID),
            40 => Some(Self::CLOSURE_VOLUME_FOURNIER_FORAND_ID),
            41 => Some(Self::CLOSURE_VOLUME_RAYLEIGH_ID),
            42 => Some(Self::CLOSURE_VOLUME_DRAINE_ID),
            43 => Some(Self::CLOSURE_BSDF_PRINCIPLED_ID),
            44 => Some(Self::CLOSURE_BSDF_OPEN_PBR_ID),
            45 => Some(Self::NBUILTIN_CLOSURES),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}


/// Packed node input types (exact field layout).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMInputInt { pub value: i32, pub offset: u8, pub _pad: [u8; 3] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMInputFloat { pub bits: u32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMInputFloat3 { pub x: SVMInputFloat, pub y: SVMInputFloat, pub z: SVMInputFloat }
impl SVMInputFloat {
    pub fn from_value(v: f32) -> Self { Self { bits: v.to_bits() } }
    pub fn from_stack_offset(offset: u8) -> Self {
        Self { bits: SVM_INPUT_STACK_OFFSET_MASK | offset as u32 }
    }
    pub fn is_stack_offset(self) -> bool {
        (self.bits >> 8) == (SVM_INPUT_STACK_OFFSET_MASK >> 8)
    }
    pub fn stack_offset(self) -> u8 { (self.bits & 0xFF) as u8 }
    pub fn value(self) -> f32 { f32::from_bits(self.bits) }
}
/// Closure classification predicates (exact ranges from the original macros).
pub fn closure_is_bsdf(t: ClosureType) -> bool {
    t != ClosureType::CLOSURE_NONE_ID && (t as i64) <= ClosureType::CLOSURE_BSDF_TRANSPARENT_ID as i64
}
pub fn closure_is_bsdf_diffuse(t: ClosureType) -> bool {
    (t as i64) >= ClosureType::CLOSURE_BSDF_DIFFUSE_ID as i64
        && (t as i64) <= ClosureType::CLOSURE_BSDF_TRANSLUCENT_ID as i64
}
pub fn closure_is_bsdf_glossy(t: ClosureType) -> bool {
    ((t as i64) >= ClosureType::CLOSURE_BSDF_MICROFACET_GGX_ID as i64
        && (t as i64) <= ClosureType::CLOSURE_BSDF_HAIR_REFLECTION_ID as i64)
        || t == ClosureType::CLOSURE_BSDF_HAIR_CHIANG_ID
        || t == ClosureType::CLOSURE_BSDF_HAIR_HUANG_ID
}
pub fn closure_is_bsdf_transmission(t: ClosureType) -> bool {
    (t as i64) >= ClosureType::CLOSURE_BSDF_MICROFACET_BECKMANN_REFRACTION_ID as i64
        && (t as i64) <= ClosureType::CLOSURE_BSDF_HAIR_TRANSMISSION_ID as i64
}
pub fn closure_is_bsdf_singular(t: ClosureType) -> bool {
    t == ClosureType::CLOSURE_BSDF_TRANSPARENT_ID || t == ClosureType::CLOSURE_BSDF_RAY_PORTAL_ID
}
pub fn closure_is_bssrdf(t: ClosureType) -> bool {
    (t as i64) >= ClosureType::CLOSURE_BSSRDF_BURLEY_ID as i64
        && (t as i64) <= ClosureType::CLOSURE_BSSRDF_RANDOM_WALK_SKIN_ID as i64
}
pub fn closure_is_volume(t: ClosureType) -> bool {
    (t as i64) >= ClosureType::CLOSURE_VOLUME_ID as i64
        && (t as i64) <= ClosureType::CLOSURE_VOLUME_DRAINE_ID as i64
}
pub fn closure_is_volume_scatter(t: ClosureType) -> bool {
    (t as i64) >= ClosureType::CLOSURE_VOLUME_HENYEY_GREENSTEIN_ID as i64
        && (t as i64) <= ClosureType::CLOSURE_VOLUME_DRAINE_ID as i64
}
pub fn closure_is_holdout(t: ClosureType) -> bool { t == ClosureType::CLOSURE_HOLDOUT_ID }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(ShaderNodeType::NODE_END.value(),0); assert!(SVMInputFloat::from_stack_offset(7).is_stack_offset()); assert!(closure_is_bsdf_diffuse(ClosureType::CLOSURE_BSDF_DIFFUSE_ID)); }
}

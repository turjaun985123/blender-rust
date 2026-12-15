//! Kernel core types, flags and data structs.
//! Rust conversion of upstream Cycles `types.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/types.h";
pub const ORIGINAL_LINES: u32 = 1904;
pub const STATUS: &str = "written-partial: GPU handle types, ShaderData methods and KernelData macro layout as stand-ins";

pub const OBJECT_MOTION_PASS_SIZE: u32 = 2;
pub const FILTER_TABLE_SIZE: u32 = 1024;
pub const RAMP_TABLE_SIZE: u32 = 256;
pub const SHUTTER_TABLE_SIZE: u32 = 256;
pub const THIN_FILM_TABLE_SIZE: u32 = 512;
pub const BSSRDF_MIN_RADIUS: f32 = 1e-08;
pub const BSSRDF_MAX_HITS: u32 = 4;
pub const BSSRDF_MAX_BOUNCES: u32 = 256;
pub const LOCAL_MAX_HITS: u32 = 4;
pub const VOLUME_BOUNDS_MAX: u32 = 1024;
pub const SHADER_NONE: u32 = 4294967295;
pub const OBJECT_NONE: u32 = 4294967295;
pub const PRIM_NONE: u32 = 4294967295;
pub const LAMP_NONE: u32 = 4294967295;
pub const EMITTER_NONE: u32 = 4294967295;
pub const ID_NONE: f32 = 0.0;
pub const PASS_UNUSED: u32 = 4294967295;
pub const LIGHTGROUP_NONE: u32 = 4294967295;
pub const LIGHT_LINK_SET_MAX: u32 = 64;
pub const LIGHT_LINK_MASK_ALL: i64 = -1;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_CPU: u32 = 1024;
pub const INTEGRATOR_SHADOW_ISECT_SIZE_GPU: u32 = 4;
pub const PASS_ANY: u32 = 4294967295;
pub const MAX_VOLUME_CLOSURE: u32 = 8;
pub const VOLUME_OCTREE_MAX_DEPTH: u32 = 7;
pub const PATCH_MAX_CONTROL_VERTS: u32 = 16;
pub const PATCH_MAP_NODE_IS_SET: u32 = 1073741824;
pub const PATCH_MAP_NODE_IS_LEAF: u32 = 2147483648;
pub const MIN_TAB_SOBOL_SAMPLES: u32 = 256;
pub const MAX_TAB_SOBOL_SAMPLES: u32 = 8192;
pub const NUM_TAB_SOBOL_DIMENSIONS: u32 = 4;
pub const NUM_TAB_SOBOL_PATTERNS: u32 = 256;

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PathTraceDimension {
    PRNG_FILTER = 0,
    PRNG_LENS_TIME = 1,
    PRNG_TERMINATE = 0,
    PRNG_LIGHT = 1,
    PRNG_LIGHT_TERMINATE = 2,
    PRNG_SURFACE_BSDF = 3,
    PRNG_SURFACE_AO = 4,
    PRNG_SURFACE_BEVEL = 5,
    PRNG_SURFACE_BSDF_GUIDING = 6,
    PRNG_SURFACE_RIS_GUIDING_0 = 10,
    PRNG_SURFACE_RIS_GUIDING_1 = 11,
    PRNG_VOLUME_PHASE = 3,
    PRNG_VOLUME_RESERVOIR = 4,
    PRNG_VOLUME_SCATTER_DISTANCE = 5,
    PRNG_VOLUME_EXPANSION_ORDER = 6,
    PRNG_VOLUME_SHADE_OFFSET = 7,
    PRNG_VOLUME_PHASE_GUIDING_DISTANCE = 8,
    PRNG_VOLUME_PHASE_GUIDING_EQUIANGULAR = 9,
    PRNG_VOLUME_COLOR_CHANNEL = 4,
    PRNG_VOLUME_OFFSET = 6,
    PRNG_SUBSURFACE_BSDF = 0,
    PRNG_SUBSURFACE_COLOR_CHANNEL = 1,
    PRNG_SUBSURFACE_SCATTER_DISTANCE = 2,
    PRNG_SUBSURFACE_GUIDE_STRATEGY = 3,
    PRNG_SUBSURFACE_GUIDE_DIRECTION = 4,
    PRNG_SUBSURFACE_DISK = 0,
    PRNG_SUBSURFACE_DISK_RESAMPLE = 1,
    PRNG_BAKE_VOLUME_DENSITY_EVAL = 0,
    PRNG_WAVELENGTH = 12,
    PRNG_BOUNCE_NUM = 16,
}
impl PathTraceDimension {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PRNG_FILTER),
            1 => Some(Self::PRNG_LENS_TIME),
            0 => Some(Self::PRNG_TERMINATE),
            1 => Some(Self::PRNG_LIGHT),
            2 => Some(Self::PRNG_LIGHT_TERMINATE),
            3 => Some(Self::PRNG_SURFACE_BSDF),
            4 => Some(Self::PRNG_SURFACE_AO),
            5 => Some(Self::PRNG_SURFACE_BEVEL),
            6 => Some(Self::PRNG_SURFACE_BSDF_GUIDING),
            10 => Some(Self::PRNG_SURFACE_RIS_GUIDING_0),
            11 => Some(Self::PRNG_SURFACE_RIS_GUIDING_1),
            3 => Some(Self::PRNG_VOLUME_PHASE),
            4 => Some(Self::PRNG_VOLUME_RESERVOIR),
            5 => Some(Self::PRNG_VOLUME_SCATTER_DISTANCE),
            6 => Some(Self::PRNG_VOLUME_EXPANSION_ORDER),
            7 => Some(Self::PRNG_VOLUME_SHADE_OFFSET),
            8 => Some(Self::PRNG_VOLUME_PHASE_GUIDING_DISTANCE),
            9 => Some(Self::PRNG_VOLUME_PHASE_GUIDING_EQUIANGULAR),
            4 => Some(Self::PRNG_VOLUME_COLOR_CHANNEL),
            6 => Some(Self::PRNG_VOLUME_OFFSET),
            0 => Some(Self::PRNG_SUBSURFACE_BSDF),
            1 => Some(Self::PRNG_SUBSURFACE_COLOR_CHANNEL),
            2 => Some(Self::PRNG_SUBSURFACE_SCATTER_DISTANCE),
            3 => Some(Self::PRNG_SUBSURFACE_GUIDE_STRATEGY),
            4 => Some(Self::PRNG_SUBSURFACE_GUIDE_DIRECTION),
            0 => Some(Self::PRNG_SUBSURFACE_DISK),
            1 => Some(Self::PRNG_SUBSURFACE_DISK_RESAMPLE),
            0 => Some(Self::PRNG_BAKE_VOLUME_DENSITY_EVAL),
            12 => Some(Self::PRNG_WAVELENGTH),
            16 => Some(Self::PRNG_BOUNCE_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum SamplingPattern {
    SAMPLING_PATTERN_SOBOL_BURLEY = 0,
    SAMPLING_PATTERN_TABULATED_SOBOL = 1,
    SAMPLING_PATTERN_BLUE_NOISE_PURE = 2,
    SAMPLING_PATTERN_BLUE_NOISE_FIRST = 3,
    SAMPLING_PATTERN_BLUE_NOISE_ROUND = 4,
    SAMPLING_PATTERN_AUTOMATIC = 5,
    SAMPLING_NUM_PATTERNS = 6,
}
impl SamplingPattern {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::SAMPLING_PATTERN_SOBOL_BURLEY),
            1 => Some(Self::SAMPLING_PATTERN_TABULATED_SOBOL),
            2 => Some(Self::SAMPLING_PATTERN_BLUE_NOISE_PURE),
            3 => Some(Self::SAMPLING_PATTERN_BLUE_NOISE_FIRST),
            4 => Some(Self::SAMPLING_PATTERN_BLUE_NOISE_ROUND),
            5 => Some(Self::SAMPLING_PATTERN_AUTOMATIC),
            6 => Some(Self::SAMPLING_NUM_PATTERNS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PathRayVisibilityFlag {
    PATH_RAY_VISIBILITY_NONE = 0,
    PATH_RAY_VISIBILITY_CAMERA = 1,
    PATH_RAY_VISIBILITY_TRANSMIT = 2,
    PATH_RAY_VISIBILITY_DIFFUSE = 4,
    PATH_RAY_VISIBILITY_GLOSSY = 8,
    PATH_RAY_VISIBILITY_VOLUME_SCATTER = 16,
    PATH_RAY_VISIBILITY_SHADOW_OPAQUE = 32,
    PATH_RAY_VISIBILITY_SHADOW_TRANSPARENT = 64,
    PATH_RAY_VISIBILITY_SHADOW = 96,
    PATH_RAY_VISIBILITY_ALL = 127,
    PATH_RAY_VISIBILITY_RAYCAST = 128,
    PATH_RAY_VISIBILITY_OBJECT_ALL = 255,
    PATH_RAY_VISIBILITY_NODE_UNALIGNED = 32768,
}
impl PathRayVisibilityFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PATH_RAY_VISIBILITY_NONE),
            1 => Some(Self::PATH_RAY_VISIBILITY_CAMERA),
            2 => Some(Self::PATH_RAY_VISIBILITY_TRANSMIT),
            4 => Some(Self::PATH_RAY_VISIBILITY_DIFFUSE),
            8 => Some(Self::PATH_RAY_VISIBILITY_GLOSSY),
            16 => Some(Self::PATH_RAY_VISIBILITY_VOLUME_SCATTER),
            32 => Some(Self::PATH_RAY_VISIBILITY_SHADOW_OPAQUE),
            64 => Some(Self::PATH_RAY_VISIBILITY_SHADOW_TRANSPARENT),
            96 => Some(Self::PATH_RAY_VISIBILITY_SHADOW),
            127 => Some(Self::PATH_RAY_VISIBILITY_ALL),
            128 => Some(Self::PATH_RAY_VISIBILITY_RAYCAST),
            255 => Some(Self::PATH_RAY_VISIBILITY_OBJECT_ALL),
            32768 => Some(Self::PATH_RAY_VISIBILITY_NODE_UNALIGNED),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PathRayFlag {
    PATH_RAY_FLAG_NONE = 0,
    PATH_RAY_REFLECT = 1,
    PATH_RAY_SINGULAR = 2,
    PATH_RAY_TRANSPARENT = 4,
    PATH_RAY_IMPORTANCE_BAKE = 8,
    PATH_RAY_DIFFUSE_ANCESTOR = 16,
    PATH_RAY_EMISSION = 32,
    PATH_RAY_MIS_HAD_TRANSMISSION = 64,
    PATH_RAY_MIS_SKIP = 128,
    PATH_RAY_SINGLE_PASS_DONE = 256,
    PATH_RAY_TRANSPARENT_BACKGROUND = 512,
    PATH_RAY_TERMINATE_ON_NEXT_SURFACE = 1024,
    PATH_RAY_TERMINATE_IN_NEXT_VOLUME = 2048,
    PATH_RAY_TERMINATE_AFTER_TRANSPARENT = 4096,
    PATH_RAY_TERMINATE_AFTER_VOLUME = 8192,
    PATH_RAY_TERMINATE = 15360,
    PATH_RAY_SUBSURFACE_RANDOM_WALK = 16384,
    PATH_RAY_SUBSURFACE_DISK = 32768,
    PATH_RAY_SUBSURFACE_BACKFACING = 65536,
    PATH_RAY_SUBSURFACE = 114688,
    PATH_RAY_DENOISING_FEATURES = 131072,
    PATH_RAY_SURFACE_PASS = 262144,
    PATH_RAY_VOLUME_PASS = 524288,
    PATH_RAY_ANY_PASS = 786432,
    PATH_RAY_SHADOW_FOR_AO = 1048576,
    PATH_RAY_SHADOW_CATCHER_HIT = 2097152,
    PATH_RAY_SHADOW_CATCHER_PASS = 4194304,
    PATH_RAY_SHADOW_CATCHER_BACKGROUND = 8388608,
    PATH_RAY_VOLUME_PRIMARY_TRANSMIT = 16777216,
    PATH_RAY_SHADOW_FOR_LIGHT_LINKING = 33554432,
    PATH_RAY_EXTINCTION = 67108864,
    PATH_RAY_SPECTRAL = 134217728,
}
impl PathRayFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PATH_RAY_FLAG_NONE),
            1 => Some(Self::PATH_RAY_REFLECT),
            2 => Some(Self::PATH_RAY_SINGULAR),
            4 => Some(Self::PATH_RAY_TRANSPARENT),
            8 => Some(Self::PATH_RAY_IMPORTANCE_BAKE),
            16 => Some(Self::PATH_RAY_DIFFUSE_ANCESTOR),
            32 => Some(Self::PATH_RAY_EMISSION),
            64 => Some(Self::PATH_RAY_MIS_HAD_TRANSMISSION),
            128 => Some(Self::PATH_RAY_MIS_SKIP),
            256 => Some(Self::PATH_RAY_SINGLE_PASS_DONE),
            512 => Some(Self::PATH_RAY_TRANSPARENT_BACKGROUND),
            1024 => Some(Self::PATH_RAY_TERMINATE_ON_NEXT_SURFACE),
            2048 => Some(Self::PATH_RAY_TERMINATE_IN_NEXT_VOLUME),
            4096 => Some(Self::PATH_RAY_TERMINATE_AFTER_TRANSPARENT),
            8192 => Some(Self::PATH_RAY_TERMINATE_AFTER_VOLUME),
            15360 => Some(Self::PATH_RAY_TERMINATE),
            16384 => Some(Self::PATH_RAY_SUBSURFACE_RANDOM_WALK),
            32768 => Some(Self::PATH_RAY_SUBSURFACE_DISK),
            65536 => Some(Self::PATH_RAY_SUBSURFACE_BACKFACING),
            114688 => Some(Self::PATH_RAY_SUBSURFACE),
            131072 => Some(Self::PATH_RAY_DENOISING_FEATURES),
            262144 => Some(Self::PATH_RAY_SURFACE_PASS),
            524288 => Some(Self::PATH_RAY_VOLUME_PASS),
            786432 => Some(Self::PATH_RAY_ANY_PASS),
            1048576 => Some(Self::PATH_RAY_SHADOW_FOR_AO),
            2097152 => Some(Self::PATH_RAY_SHADOW_CATCHER_HIT),
            4194304 => Some(Self::PATH_RAY_SHADOW_CATCHER_PASS),
            8388608 => Some(Self::PATH_RAY_SHADOW_CATCHER_BACKGROUND),
            16777216 => Some(Self::PATH_RAY_VOLUME_PRIMARY_TRANSMIT),
            33554432 => Some(Self::PATH_RAY_SHADOW_FOR_LIGHT_LINKING),
            67108864 => Some(Self::PATH_RAY_EXTINCTION),
            134217728 => Some(Self::PATH_RAY_SPECTRAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PathRayMNEE {
    PATH_MNEE_NONE = 0,
    PATH_MNEE_VALID = 1,
    PATH_MNEE_RECEIVER_ANCESTOR = 2,
    PATH_MNEE_CULL_LIGHT_CONNECTION = 4,
    PATH_MNEE_SAMPLED = 8,
}
impl PathRayMNEE {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PATH_MNEE_NONE),
            1 => Some(Self::PATH_MNEE_VALID),
            2 => Some(Self::PATH_MNEE_RECEIVER_ANCESTOR),
            4 => Some(Self::PATH_MNEE_CULL_LIGHT_CONNECTION),
            8 => Some(Self::PATH_MNEE_SAMPLED),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ClosureLabel {
    LABEL_NONE = 0,
    LABEL_TRANSMIT = 1,
    LABEL_REFLECT = 2,
    LABEL_DIFFUSE = 4,
    LABEL_GLOSSY = 8,
    LABEL_SINGULAR = 16,
    LABEL_TRANSPARENT = 32,
    LABEL_VOLUME_SCATTER = 64,
    LABEL_TRANSMIT_TRANSPARENT = 128,
    LABEL_SUBSURFACE_SCATTER = 256,
    LABEL_RAY_PORTAL = 512,
    LABEL_CACHE_MISS = 1024,
}
impl ClosureLabel {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::LABEL_NONE),
            1 => Some(Self::LABEL_TRANSMIT),
            2 => Some(Self::LABEL_REFLECT),
            4 => Some(Self::LABEL_DIFFUSE),
            8 => Some(Self::LABEL_GLOSSY),
            16 => Some(Self::LABEL_SINGULAR),
            32 => Some(Self::LABEL_TRANSPARENT),
            64 => Some(Self::LABEL_VOLUME_SCATTER),
            128 => Some(Self::LABEL_TRANSMIT_TRANSPARENT),
            256 => Some(Self::LABEL_SUBSURFACE_SCATTER),
            512 => Some(Self::LABEL_RAY_PORTAL),
            1024 => Some(Self::LABEL_CACHE_MISS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PassType {
    PASS_NONE = 0,
    PASS_COMBINED = 1,
    PASS_EMISSION = 2,
    PASS_BACKGROUND = 3,
    PASS_AO = 4,
    PASS_DIFFUSE = 5,
    PASS_DIFFUSE_DIRECT = 6,
    PASS_DIFFUSE_INDIRECT = 7,
    PASS_GLOSSY = 8,
    PASS_GLOSSY_DIRECT = 9,
    PASS_GLOSSY_INDIRECT = 10,
    PASS_TRANSMISSION = 11,
    PASS_TRANSMISSION_DIRECT = 12,
    PASS_TRANSMISSION_INDIRECT = 13,
    PASS_VOLUME = 14,
    PASS_VOLUME_DIRECT = 15,
    PASS_VOLUME_INDIRECT = 16,
    PASS_VOLUME_SCATTER = 17,
    PASS_VOLUME_TRANSMIT = 18,
    PASS_CATEGORY_LIGHT_END = 31,
    PASS_DEPTH = 32,
    PASS_POSITION = 33,
    PASS_NORMAL = 34,
    PASS_ROUGHNESS = 35,
    PASS_UV = 36,
    PASS_OBJECT_ID = 37,
    PASS_MATERIAL_ID = 38,
    PASS_MOTION = 39,
    PASS_MOTION_WEIGHT = 40,
    PASS_CRYPTOMATTE = 41,
    PASS_AOV_COLOR = 42,
    PASS_AOV_VALUE = 43,
    PASS_ADAPTIVE_AUX_BUFFER = 44,
    PASS_SAMPLE_COUNT = 45,
    PASS_DIFFUSE_COLOR = 46,
    PASS_GLOSSY_COLOR = 47,
    PASS_TRANSMISSION_COLOR = 48,
    PASS_MIST = 49,
    PASS_RENDER_TIME = 50,
    PASS_SHADOW_CATCHER = 51,
    PASS_SHADOW_CATCHER_SAMPLE_COUNT = 52,
    PASS_SHADOW_CATCHER_MATTE = 53,
    PASS_GUIDING_COLOR = 54,
    PASS_GUIDING_PROBABILITY = 55,
    PASS_GUIDING_AVG_ROUGHNESS = 56,
    PASS_VOLUME_MAJORANT = 57,
    PASS_VOLUME_MAJORANT_SAMPLE_COUNT = 58,
    PASS_CATEGORY_DATA_END = 63,
    PASS_DENOISING_ALBEDO = 64,
    PASS_DENOISING_SPECULAR_ALBEDO = 65,
    PASS_DENOISING_NORMAL = 66,
    PASS_DENOISING_ROUGHNESS = 67,
    PASS_DENOISING_DEPTH = 68,
    PASS_DENOISING_BACKWARD_MOTION = 69,
    PASS_DENOISING_SPECULAR_MOTION = 70,
    PASS_CATEGORY_DENOISING_END = 95,
    PASS_BAKE_PRIMITIVE = 96,
    PASS_BAKE_SEED = 97,
    PASS_BAKE_DIFFERENTIAL = 98,
    PASS_CATEGORY_BAKE_END = 127,
    PASS_DENOISING_PREVIOUS = 128,
    PASS_NUM = 129,
}
impl PassType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PASS_NONE),
            1 => Some(Self::PASS_COMBINED),
            2 => Some(Self::PASS_EMISSION),
            3 => Some(Self::PASS_BACKGROUND),
            4 => Some(Self::PASS_AO),
            5 => Some(Self::PASS_DIFFUSE),
            6 => Some(Self::PASS_DIFFUSE_DIRECT),
            7 => Some(Self::PASS_DIFFUSE_INDIRECT),
            8 => Some(Self::PASS_GLOSSY),
            9 => Some(Self::PASS_GLOSSY_DIRECT),
            10 => Some(Self::PASS_GLOSSY_INDIRECT),
            11 => Some(Self::PASS_TRANSMISSION),
            12 => Some(Self::PASS_TRANSMISSION_DIRECT),
            13 => Some(Self::PASS_TRANSMISSION_INDIRECT),
            14 => Some(Self::PASS_VOLUME),
            15 => Some(Self::PASS_VOLUME_DIRECT),
            16 => Some(Self::PASS_VOLUME_INDIRECT),
            17 => Some(Self::PASS_VOLUME_SCATTER),
            18 => Some(Self::PASS_VOLUME_TRANSMIT),
            31 => Some(Self::PASS_CATEGORY_LIGHT_END),
            32 => Some(Self::PASS_DEPTH),
            33 => Some(Self::PASS_POSITION),
            34 => Some(Self::PASS_NORMAL),
            35 => Some(Self::PASS_ROUGHNESS),
            36 => Some(Self::PASS_UV),
            37 => Some(Self::PASS_OBJECT_ID),
            38 => Some(Self::PASS_MATERIAL_ID),
            39 => Some(Self::PASS_MOTION),
            40 => Some(Self::PASS_MOTION_WEIGHT),
            41 => Some(Self::PASS_CRYPTOMATTE),
            42 => Some(Self::PASS_AOV_COLOR),
            43 => Some(Self::PASS_AOV_VALUE),
            44 => Some(Self::PASS_ADAPTIVE_AUX_BUFFER),
            45 => Some(Self::PASS_SAMPLE_COUNT),
            46 => Some(Self::PASS_DIFFUSE_COLOR),
            47 => Some(Self::PASS_GLOSSY_COLOR),
            48 => Some(Self::PASS_TRANSMISSION_COLOR),
            49 => Some(Self::PASS_MIST),
            50 => Some(Self::PASS_RENDER_TIME),
            51 => Some(Self::PASS_SHADOW_CATCHER),
            52 => Some(Self::PASS_SHADOW_CATCHER_SAMPLE_COUNT),
            53 => Some(Self::PASS_SHADOW_CATCHER_MATTE),
            54 => Some(Self::PASS_GUIDING_COLOR),
            55 => Some(Self::PASS_GUIDING_PROBABILITY),
            56 => Some(Self::PASS_GUIDING_AVG_ROUGHNESS),
            57 => Some(Self::PASS_VOLUME_MAJORANT),
            58 => Some(Self::PASS_VOLUME_MAJORANT_SAMPLE_COUNT),
            63 => Some(Self::PASS_CATEGORY_DATA_END),
            64 => Some(Self::PASS_DENOISING_ALBEDO),
            65 => Some(Self::PASS_DENOISING_SPECULAR_ALBEDO),
            66 => Some(Self::PASS_DENOISING_NORMAL),
            67 => Some(Self::PASS_DENOISING_ROUGHNESS),
            68 => Some(Self::PASS_DENOISING_DEPTH),
            69 => Some(Self::PASS_DENOISING_BACKWARD_MOTION),
            70 => Some(Self::PASS_DENOISING_SPECULAR_MOTION),
            95 => Some(Self::PASS_CATEGORY_DENOISING_END),
            96 => Some(Self::PASS_BAKE_PRIMITIVE),
            97 => Some(Self::PASS_BAKE_SEED),
            98 => Some(Self::PASS_BAKE_DIFFERENTIAL),
            127 => Some(Self::PASS_CATEGORY_BAKE_END),
            128 => Some(Self::PASS_DENOISING_PREVIOUS),
            129 => Some(Self::PASS_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum CryptomatteType {
    CRYPT_NONE = 0,
    CRYPT_OBJECT = 1,
    CRYPT_MATERIAL = 2,
    CRYPT_ASSET = 4,
    CRYPT_ACCURATE = 8,
}
impl CryptomatteType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::CRYPT_NONE),
            1 => Some(Self::CRYPT_OBJECT),
            2 => Some(Self::CRYPT_MATERIAL),
            4 => Some(Self::CRYPT_ASSET),
            8 => Some(Self::CRYPT_ACCURATE),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum DenoisingPassFlag {
    DENOISING_PASS_FOLLOW_REFLECTIONS = 1,
    DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING = 2,
}
impl DenoisingPassFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::DENOISING_PASS_FOLLOW_REFLECTIONS),
            2 => Some(Self::DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum FilterClosures {
    FILTER_CLOSURE_EMISSION = 1,
    FILTER_CLOSURE_DIFFUSE = 2,
    FILTER_CLOSURE_GLOSSY = 4,
    FILTER_CLOSURE_TRANSMISSION = 8,
    FILTER_CLOSURE_TRANSPARENT = 16,
    FILTER_CLOSURE_DIRECT_LIGHT = 32,
}
impl FilterClosures {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::FILTER_CLOSURE_EMISSION),
            2 => Some(Self::FILTER_CLOSURE_DIFFUSE),
            4 => Some(Self::FILTER_CLOSURE_GLOSSY),
            8 => Some(Self::FILTER_CLOSURE_TRANSMISSION),
            16 => Some(Self::FILTER_CLOSURE_TRANSPARENT),
            32 => Some(Self::FILTER_CLOSURE_DIRECT_LIGHT),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderFlag {
    SHADER_SMOOTH_NORMAL = 2147483648,
    SHADER_CAST_SHADOW = 1073741824,
    SHADER_USE_MIS = 268435456,
    SHADER_EXCLUDE_DIFFUSE = 134217728,
    SHADER_EXCLUDE_GLOSSY = 67108864,
    SHADER_EXCLUDE_TRANSMIT = 33554432,
    SHADER_EXCLUDE_CAMERA = 16777216,
    SHADER_EXCLUDE_SCATTER = 8388608,
    SHADER_EXCLUDE_SHADOW_CATCHER = 4194304,
    SHADER_EXCLUDE_ANY = 264241152,
    SHADER_MASK = -3753902081,
}
impl ShaderFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            2147483648 => Some(Self::SHADER_SMOOTH_NORMAL),
            1073741824 => Some(Self::SHADER_CAST_SHADOW),
            268435456 => Some(Self::SHADER_USE_MIS),
            134217728 => Some(Self::SHADER_EXCLUDE_DIFFUSE),
            67108864 => Some(Self::SHADER_EXCLUDE_GLOSSY),
            33554432 => Some(Self::SHADER_EXCLUDE_TRANSMIT),
            16777216 => Some(Self::SHADER_EXCLUDE_CAMERA),
            8388608 => Some(Self::SHADER_EXCLUDE_SCATTER),
            4194304 => Some(Self::SHADER_EXCLUDE_SHADOW_CATCHER),
            264241152 => Some(Self::SHADER_EXCLUDE_ANY),
            -3753902081 => Some(Self::SHADER_MASK),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum EmissionSampling {
    EMISSION_SAMPLING_NONE = 0,
    EMISSION_SAMPLING_AUTO = 1,
    EMISSION_SAMPLING_FRONT = 2,
    EMISSION_SAMPLING_BACK = 3,
    EMISSION_SAMPLING_FRONT_BACK = 4,
    EMISSION_SAMPLING_NUM = 5,
}
impl EmissionSampling {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::EMISSION_SAMPLING_NONE),
            1 => Some(Self::EMISSION_SAMPLING_AUTO),
            2 => Some(Self::EMISSION_SAMPLING_FRONT),
            3 => Some(Self::EMISSION_SAMPLING_BACK),
            4 => Some(Self::EMISSION_SAMPLING_FRONT_BACK),
            5 => Some(Self::EMISSION_SAMPLING_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum LightType {
    LIGHT_POINT = 0,
    LIGHT_SUN = 1,
    LIGHT_BACKGROUND = 2,
    LIGHT_AREA = 3,
    LIGHT_SPOT = 4,
    LIGHT_TRIANGLE = 5,
}
impl LightType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::LIGHT_POINT),
            1 => Some(Self::LIGHT_SUN),
            2 => Some(Self::LIGHT_BACKGROUND),
            3 => Some(Self::LIGHT_AREA),
            4 => Some(Self::LIGHT_SPOT),
            5 => Some(Self::LIGHT_TRIANGLE),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum GuidingDistributionType {
    GUIDING_TYPE_PARALLAX_AWARE_VMM = 0,
    GUIDING_TYPE_DIRECTIONAL_QUAD_TREE = 1,
    GUIDING_TYPE_VMM = 2,
    GUIDING_NUM_TYPES = 3,
}
impl GuidingDistributionType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::GUIDING_TYPE_PARALLAX_AWARE_VMM),
            1 => Some(Self::GUIDING_TYPE_DIRECTIONAL_QUAD_TREE),
            2 => Some(Self::GUIDING_TYPE_VMM),
            3 => Some(Self::GUIDING_NUM_TYPES),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum GuidingDirectionalSamplingType {
    GUIDING_DIRECTIONAL_SAMPLING_TYPE_PRODUCT_MIS = 0,
    GUIDING_DIRECTIONAL_SAMPLING_TYPE_RIS = 1,
    GUIDING_DIRECTIONAL_SAMPLING_TYPE_ROUGHNESS = 2,
    GUIDING_DIRECTIONAL_SAMPLING_NUM_TYPES = 3,
}
impl GuidingDirectionalSamplingType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::GUIDING_DIRECTIONAL_SAMPLING_TYPE_PRODUCT_MIS),
            1 => Some(Self::GUIDING_DIRECTIONAL_SAMPLING_TYPE_RIS),
            2 => Some(Self::GUIDING_DIRECTIONAL_SAMPLING_TYPE_ROUGHNESS),
            3 => Some(Self::GUIDING_DIRECTIONAL_SAMPLING_NUM_TYPES),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum CameraType {
    CAMERA_PERSPECTIVE = 0,
    CAMERA_ORTHOGRAPHIC = 1,
    CAMERA_PANORAMA = 2,
    CAMERA_CUSTOM = 3,
}
impl CameraType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::CAMERA_PERSPECTIVE),
            1 => Some(Self::CAMERA_ORTHOGRAPHIC),
            2 => Some(Self::CAMERA_PANORAMA),
            3 => Some(Self::CAMERA_CUSTOM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PanoramaType {
    PANORAMA_EQUIRECTANGULAR = 0,
    PANORAMA_FISHEYE_EQUIDISTANT = 1,
    PANORAMA_FISHEYE_EQUISOLID = 2,
    PANORAMA_MIRRORBALL = 3,
    PANORAMA_FISHEYE_LENS_POLYNOMIAL = 4,
    PANORAMA_EQUIANGULAR_CUBEMAP_FACE = 5,
    PANORAMA_CENTRAL_CYLINDRICAL = 6,
    PANORAMA_NUM_TYPES = 7,
}
impl PanoramaType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PANORAMA_EQUIRECTANGULAR),
            1 => Some(Self::PANORAMA_FISHEYE_EQUIDISTANT),
            2 => Some(Self::PANORAMA_FISHEYE_EQUISOLID),
            3 => Some(Self::PANORAMA_MIRRORBALL),
            4 => Some(Self::PANORAMA_FISHEYE_LENS_POLYNOMIAL),
            5 => Some(Self::PANORAMA_EQUIANGULAR_CUBEMAP_FACE),
            6 => Some(Self::PANORAMA_CENTRAL_CYLINDRICAL),
            7 => Some(Self::PANORAMA_NUM_TYPES),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum MotionPosition {
    MOTION_POSITION_START = 0,
    MOTION_POSITION_CENTER = 1,
    MOTION_POSITION_END = 2,
    MOTION_NUM_POSITIONS = 3,
}
impl MotionPosition {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::MOTION_POSITION_START),
            1 => Some(Self::MOTION_POSITION_CENTER),
            2 => Some(Self::MOTION_POSITION_END),
            3 => Some(Self::MOTION_NUM_POSITIONS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum DirectLightSamplingType {
    DIRECT_LIGHT_SAMPLING_MIS = 0,
    DIRECT_LIGHT_SAMPLING_FORWARD = 1,
    DIRECT_LIGHT_SAMPLING_NEE = 2,
    DIRECT_LIGHT_SAMPLING_NUM = 3,
}
impl DirectLightSamplingType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::DIRECT_LIGHT_SAMPLING_MIS),
            1 => Some(Self::DIRECT_LIGHT_SAMPLING_FORWARD),
            2 => Some(Self::DIRECT_LIGHT_SAMPLING_NEE),
            3 => Some(Self::DIRECT_LIGHT_SAMPLING_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum PrimitiveType {
    PRIMITIVE_NONE = 0,
    PRIMITIVE_TRIANGLE = 1,
    PRIMITIVE_CURVE_THICK = 2,
    PRIMITIVE_CURVE_RIBBON = 4,
    PRIMITIVE_CURVE_THICK_LINEAR = 6,
    PRIMITIVE_POINT = 8,
    PRIMITIVE_VOLUME = 16,
    PRIMITIVE_LAMP = 32,
    PRIMITIVE_GSPLAT = 64,
    PRIMITIVE_MOTION = 128,
    PRIMITIVE_MOTION_TRIANGLE = 129,
    PRIMITIVE_MOTION_CURVE_THICK = 130,
    PRIMITIVE_MOTION_CURVE_RIBBON = 132,
    PRIMITIVE_MOTION_CURVE_THICK_LINEAR = 134,
    PRIMITIVE_MOTION_POINT = 136,
    PRIMITIVE_MOTION_GSPLAT = 192,
    PRIMITIVE_CURVE = 6,
    PRIMITIVE_ALL = 255,
    PRIMITIVE_ANY_POINT = 72,
    PRIMITIVE_NUM_SHAPES = 7,
    PRIMITIVE_NUM_BITS = 8,
    PRIMITIVE_NUM = 14,
}
impl PrimitiveType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::PRIMITIVE_NONE),
            1 => Some(Self::PRIMITIVE_TRIANGLE),
            2 => Some(Self::PRIMITIVE_CURVE_THICK),
            4 => Some(Self::PRIMITIVE_CURVE_RIBBON),
            6 => Some(Self::PRIMITIVE_CURVE_THICK_LINEAR),
            8 => Some(Self::PRIMITIVE_POINT),
            16 => Some(Self::PRIMITIVE_VOLUME),
            32 => Some(Self::PRIMITIVE_LAMP),
            64 => Some(Self::PRIMITIVE_GSPLAT),
            128 => Some(Self::PRIMITIVE_MOTION),
            129 => Some(Self::PRIMITIVE_MOTION_TRIANGLE),
            130 => Some(Self::PRIMITIVE_MOTION_CURVE_THICK),
            132 => Some(Self::PRIMITIVE_MOTION_CURVE_RIBBON),
            134 => Some(Self::PRIMITIVE_MOTION_CURVE_THICK_LINEAR),
            136 => Some(Self::PRIMITIVE_MOTION_POINT),
            192 => Some(Self::PRIMITIVE_MOTION_GSPLAT),
            6 => Some(Self::PRIMITIVE_CURVE),
            255 => Some(Self::PRIMITIVE_ALL),
            72 => Some(Self::PRIMITIVE_ANY_POINT),
            7 => Some(Self::PRIMITIVE_NUM_SHAPES),
            8 => Some(Self::PRIMITIVE_NUM_BITS),
            14 => Some(Self::PRIMITIVE_NUM),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum CurveShapeType {
    CURVE_RIBBON = 0,
    CURVE_THICK = 1,
    CURVE_THICK_LINEAR = 2,
    CURVE_NUM_SHAPE_TYPES = 3,
}
impl CurveShapeType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::CURVE_RIBBON),
            1 => Some(Self::CURVE_THICK),
            2 => Some(Self::CURVE_THICK_LINEAR),
            3 => Some(Self::CURVE_NUM_SHAPE_TYPES),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum AttributePrimitive {
    ATTR_PRIM_GEOMETRY = 0,
    ATTR_PRIM_SUBD = 1,
    ATTR_PRIM_TYPES = 2,
}
impl AttributePrimitive {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::ATTR_PRIM_GEOMETRY),
            1 => Some(Self::ATTR_PRIM_SUBD),
            2 => Some(Self::ATTR_PRIM_TYPES),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum AttributeElement {
    ATTR_ELEMENT_NONE = 0,
    ATTR_ELEMENT_OBJECT = 1,
    ATTR_ELEMENT_MESH = 2,
    ATTR_ELEMENT_FACE = 4,
    ATTR_ELEMENT_VERTEX = 8,
    ATTR_ELEMENT_CORNER = 16,
    ATTR_ELEMENT_CURVE = 32,
    ATTR_ELEMENT_CURVE_KEY = 64,
    ATTR_ELEMENT_VOXEL = 128,
    ATTR_ELEMENT_IS_MOTION = 256,
    ATTR_ELEMENT_IS_NORMAL = 512,
    ATTR_ELEMENT_IS_BYTE = 1024,
    ATTR_ELEMENT_VERTEX_NORMAL = 520,
    ATTR_ELEMENT_CORNER_BYTE = 1040,
    ATTR_ELEMENT_CORNER_NORMAL = 528,
    ATTR_ELEMENT_CURVE_KEY_NORMAL = 576,
}
impl AttributeElement {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::ATTR_ELEMENT_NONE),
            1 => Some(Self::ATTR_ELEMENT_OBJECT),
            2 => Some(Self::ATTR_ELEMENT_MESH),
            4 => Some(Self::ATTR_ELEMENT_FACE),
            8 => Some(Self::ATTR_ELEMENT_VERTEX),
            16 => Some(Self::ATTR_ELEMENT_CORNER),
            32 => Some(Self::ATTR_ELEMENT_CURVE),
            64 => Some(Self::ATTR_ELEMENT_CURVE_KEY),
            128 => Some(Self::ATTR_ELEMENT_VOXEL),
            256 => Some(Self::ATTR_ELEMENT_IS_MOTION),
            512 => Some(Self::ATTR_ELEMENT_IS_NORMAL),
            1024 => Some(Self::ATTR_ELEMENT_IS_BYTE),
            520 => Some(Self::ATTR_ELEMENT_VERTEX_NORMAL),
            1040 => Some(Self::ATTR_ELEMENT_CORNER_BYTE),
            528 => Some(Self::ATTR_ELEMENT_CORNER_NORMAL),
            576 => Some(Self::ATTR_ELEMENT_CURVE_KEY_NORMAL),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum AttributeStandard {
    ATTR_STD_NONE = 0,
    ATTR_STD_POSITION = 1,
    ATTR_STD_RADIUS = 2,
    ATTR_STD_VERTEX_NORMAL = 3,
    ATTR_STD_CORNER_NORMAL = 4,
    ATTR_STD_UV = 5,
    ATTR_STD_UV_TANGENT = 6,
    ATTR_STD_UV_TANGENT_SIGN = 7,
    ATTR_STD_UV_TANGENT_UNDISPLACED = 8,
    ATTR_STD_UV_TANGENT_SIGN_UNDISPLACED = 9,
    ATTR_STD_VERTEX_COLOR = 10,
    ATTR_STD_GENERATED = 11,
    ATTR_STD_GENERATED_TRANSFORM = 12,
    ATTR_STD_POSITION_UNDEFORMED = 13,
    ATTR_STD_POSITION_UNDISPLACED = 14,
    ATTR_STD_NORMAL_UNDISPLACED = 15,
    ATTR_STD_PARTICLE = 16,
    ATTR_STD_CURVE_INTERCEPT = 17,
    ATTR_STD_CURVE_LENGTH = 18,
    ATTR_STD_CURVE_RANDOM = 19,
    ATTR_STD_POINT_RANDOM = 20,
    ATTR_STD_PTEX_FACE_ID = 21,
    ATTR_STD_PTEX_UV = 22,
    ATTR_STD_VOLUME_DENSITY = 23,
    ATTR_STD_VOLUME_COLOR = 24,
    ATTR_STD_VOLUME_FLAME = 25,
    ATTR_STD_VOLUME_HEAT = 26,
    ATTR_STD_VOLUME_TEMPERATURE = 27,
    ATTR_STD_VOLUME_VELOCITY = 28,
    ATTR_STD_VOLUME_VELOCITY_X = 29,
    ATTR_STD_VOLUME_VELOCITY_Y = 30,
    ATTR_STD_VOLUME_VELOCITY_Z = 31,
    ATTR_STD_POINTINESS = 32,
    ATTR_STD_RANDOM_PER_ISLAND = 33,
    ATTR_STD_SHADOW_TRANSPARENCY = 34,
    ATTR_STD_GSPLAT_RADIANCE_BASE = 35,
    ATTR_STD_GSPLAT_RADIANCE_SPHERICAL_HARMONICS_REST = 36,
    ATTR_STD_GSPLAT_RADIANCE = 37,
    ATTR_STD_GSPLAT_ROTATION = 38,
    ATTR_STD_GSPLAT_SCALE = 39,
    ATTR_STD_NUM = 40,
    ATTR_STD_NOT_FOUND = -2147483647,
}
impl AttributeStandard {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::ATTR_STD_NONE),
            1 => Some(Self::ATTR_STD_POSITION),
            2 => Some(Self::ATTR_STD_RADIUS),
            3 => Some(Self::ATTR_STD_VERTEX_NORMAL),
            4 => Some(Self::ATTR_STD_CORNER_NORMAL),
            5 => Some(Self::ATTR_STD_UV),
            6 => Some(Self::ATTR_STD_UV_TANGENT),
            7 => Some(Self::ATTR_STD_UV_TANGENT_SIGN),
            8 => Some(Self::ATTR_STD_UV_TANGENT_UNDISPLACED),
            9 => Some(Self::ATTR_STD_UV_TANGENT_SIGN_UNDISPLACED),
            10 => Some(Self::ATTR_STD_VERTEX_COLOR),
            11 => Some(Self::ATTR_STD_GENERATED),
            12 => Some(Self::ATTR_STD_GENERATED_TRANSFORM),
            13 => Some(Self::ATTR_STD_POSITION_UNDEFORMED),
            14 => Some(Self::ATTR_STD_POSITION_UNDISPLACED),
            15 => Some(Self::ATTR_STD_NORMAL_UNDISPLACED),
            16 => Some(Self::ATTR_STD_PARTICLE),
            17 => Some(Self::ATTR_STD_CURVE_INTERCEPT),
            18 => Some(Self::ATTR_STD_CURVE_LENGTH),
            19 => Some(Self::ATTR_STD_CURVE_RANDOM),
            20 => Some(Self::ATTR_STD_POINT_RANDOM),
            21 => Some(Self::ATTR_STD_PTEX_FACE_ID),
            22 => Some(Self::ATTR_STD_PTEX_UV),
            23 => Some(Self::ATTR_STD_VOLUME_DENSITY),
            24 => Some(Self::ATTR_STD_VOLUME_COLOR),
            25 => Some(Self::ATTR_STD_VOLUME_FLAME),
            26 => Some(Self::ATTR_STD_VOLUME_HEAT),
            27 => Some(Self::ATTR_STD_VOLUME_TEMPERATURE),
            28 => Some(Self::ATTR_STD_VOLUME_VELOCITY),
            29 => Some(Self::ATTR_STD_VOLUME_VELOCITY_X),
            30 => Some(Self::ATTR_STD_VOLUME_VELOCITY_Y),
            31 => Some(Self::ATTR_STD_VOLUME_VELOCITY_Z),
            32 => Some(Self::ATTR_STD_POINTINESS),
            33 => Some(Self::ATTR_STD_RANDOM_PER_ISLAND),
            34 => Some(Self::ATTR_STD_SHADOW_TRANSPARENCY),
            35 => Some(Self::ATTR_STD_GSPLAT_RADIANCE_BASE),
            36 => Some(Self::ATTR_STD_GSPLAT_RADIANCE_SPHERICAL_HARMONICS_REST),
            37 => Some(Self::ATTR_STD_GSPLAT_RADIANCE),
            38 => Some(Self::ATTR_STD_GSPLAT_ROTATION),
            39 => Some(Self::ATTR_STD_GSPLAT_SCALE),
            40 => Some(Self::ATTR_STD_NUM),
            -2147483647 => Some(Self::ATTR_STD_NOT_FOUND),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum AttributeFlag {
    ATTR_SUBDIVIDE_SMOOTH_FVAR = 1,
}
impl AttributeFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::ATTR_SUBDIVIDE_SMOOTH_FVAR),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderRuntimeFlag {
    SR_BACKFACING = 1,
    SR_CACHE_MISS = 2,
    SR_EMISSION = 4,
    SR_BSDF = 8,
    SR_BSDF_HAS_EVAL = 16,
    SR_BSSRDF = 32,
    SR_HOLDOUT = 64,
    SR_EXTINCTION = 128,
    SR_SCATTER = 256,
    SR_IS_VOLUME_SHADER_EVAL = 512,
    SR_TRANSPARENT = 1024,
    SR_BSDF_HAS_TRANSMISSION = 2048,
    SR_RAY_PORTAL = 4096,
    SR_BSDF_HAS_DISPERSION = 8192,
    SR_CLOSURE_FLAG = 16380,
}
impl ShaderRuntimeFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::SR_BACKFACING),
            2 => Some(Self::SR_CACHE_MISS),
            4 => Some(Self::SR_EMISSION),
            8 => Some(Self::SR_BSDF),
            16 => Some(Self::SR_BSDF_HAS_EVAL),
            32 => Some(Self::SR_BSSRDF),
            64 => Some(Self::SR_HOLDOUT),
            128 => Some(Self::SR_EXTINCTION),
            256 => Some(Self::SR_SCATTER),
            512 => Some(Self::SR_IS_VOLUME_SHADER_EVAL),
            1024 => Some(Self::SR_TRANSPARENT),
            2048 => Some(Self::SR_BSDF_HAS_TRANSMISSION),
            4096 => Some(Self::SR_RAY_PORTAL),
            8192 => Some(Self::SR_BSDF_HAS_DISPERSION),
            16380 => Some(Self::SR_CLOSURE_FLAG),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderDataFlag {
    SD_REQUIRES_WAVELENGTH = 4096,
    SD_HAS_LIGHT_PATH_NODE = 8192,
    SD_HAS_BUMP_FROM_SURFACE = 16384,
    SD_USE_BUMP_MAP_CORRECTION = 32768,
    SD_MIS_FRONT = 65536,
    SD_HAS_TRANSPARENT_SHADOW = 131072,
    SD_HAS_VOLUME = 262144,
    SD_HAS_ONLY_VOLUME = 524288,
    SD_HETEROGENEOUS_VOLUME = 1048576,
    SD_HAS_BSSRDF_BUMP = 2097152,
    SD_VOLUME_EQUIANGULAR = 4194304,
    SD_VOLUME_MIS = 8388608,
    SD_VOLUME_CUBIC = 16777216,
    SD_HAS_BUMP_FROM_DISPLACEMENT = 33554432,
    SD_HAS_BUMP = 33570816,
    SD_HAS_DISPLACEMENT = 67108864,
    SD_HAS_CONSTANT_EMISSION = 134217728,
    SD_NEED_VOLUME_ATTRIBUTES = 268435456,
    SD_HAS_EMISSION = 536870912,
    SD_HAS_RAYTRACE = 1073741824,
    SD_MIS_BACK = 2147483648,
}
impl ShaderDataFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            4096 => Some(Self::SD_REQUIRES_WAVELENGTH),
            8192 => Some(Self::SD_HAS_LIGHT_PATH_NODE),
            16384 => Some(Self::SD_HAS_BUMP_FROM_SURFACE),
            32768 => Some(Self::SD_USE_BUMP_MAP_CORRECTION),
            65536 => Some(Self::SD_MIS_FRONT),
            131072 => Some(Self::SD_HAS_TRANSPARENT_SHADOW),
            262144 => Some(Self::SD_HAS_VOLUME),
            524288 => Some(Self::SD_HAS_ONLY_VOLUME),
            1048576 => Some(Self::SD_HETEROGENEOUS_VOLUME),
            2097152 => Some(Self::SD_HAS_BSSRDF_BUMP),
            4194304 => Some(Self::SD_VOLUME_EQUIANGULAR),
            8388608 => Some(Self::SD_VOLUME_MIS),
            16777216 => Some(Self::SD_VOLUME_CUBIC),
            33554432 => Some(Self::SD_HAS_BUMP_FROM_DISPLACEMENT),
            33570816 => Some(Self::SD_HAS_BUMP),
            67108864 => Some(Self::SD_HAS_DISPLACEMENT),
            134217728 => Some(Self::SD_HAS_CONSTANT_EMISSION),
            268435456 => Some(Self::SD_NEED_VOLUME_ATTRIBUTES),
            536870912 => Some(Self::SD_HAS_EMISSION),
            1073741824 => Some(Self::SD_HAS_RAYTRACE),
            2147483648 => Some(Self::SD_MIS_BACK),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderDataObjectFlag {
    SD_OBJECT_HOLDOUT_MASK = 1,
    SD_OBJECT_MOTION = 2,
    SD_OBJECT_TRANSFORM_APPLIED = 4,
    SD_OBJECT_NEGATIVE_SCALE = 8,
    SD_OBJECT_HAS_VOLUME = 16,
    SD_OBJECT_INTERSECTS_VOLUME = 32,
    SD_OBJECT_HAS_VERTEX_MOTION = 64,
    SD_OBJECT_SHADOW_CATCHER = 128,
    SD_OBJECT_HAS_VOLUME_ATTRIBUTES = 256,
    SD_OBJECT_CAUSTICS_CASTER = 512,
    SD_OBJECT_CAUSTICS_RECEIVER = 1024,
    SD_OBJECT_HAS_VOLUME_MOTION = 2048,
    SD_OBJECT_HAS_CORNER_NORMALS = 4096,
    SD_OBJECT_CAUSTICS = 1536,
    SD_OBJECT_FLAGS = 8127,
}
impl ShaderDataObjectFlag {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::SD_OBJECT_HOLDOUT_MASK),
            2 => Some(Self::SD_OBJECT_MOTION),
            4 => Some(Self::SD_OBJECT_TRANSFORM_APPLIED),
            8 => Some(Self::SD_OBJECT_NEGATIVE_SCALE),
            16 => Some(Self::SD_OBJECT_HAS_VOLUME),
            32 => Some(Self::SD_OBJECT_INTERSECTS_VOLUME),
            64 => Some(Self::SD_OBJECT_HAS_VERTEX_MOTION),
            128 => Some(Self::SD_OBJECT_SHADOW_CATCHER),
            256 => Some(Self::SD_OBJECT_HAS_VOLUME_ATTRIBUTES),
            512 => Some(Self::SD_OBJECT_CAUSTICS_CASTER),
            1024 => Some(Self::SD_OBJECT_CAUSTICS_RECEIVER),
            2048 => Some(Self::SD_OBJECT_HAS_VOLUME_MOTION),
            4096 => Some(Self::SD_OBJECT_HAS_CORNER_NORMALS),
            1536 => Some(Self::SD_OBJECT_CAUSTICS),
            8127 => Some(Self::SD_OBJECT_FLAGS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum LightTreeNodeType {
    LIGHT_TREE_INSTANCE = 1,
    LIGHT_TREE_INNER = 2,
    LIGHT_TREE_LEAF = 4,
    LIGHT_TREE_DISTANT = 8,
}
impl LightTreeNodeType {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            1 => Some(Self::LIGHT_TREE_INSTANCE),
            2 => Some(Self::LIGHT_TREE_INNER),
            4 => Some(Self::LIGHT_TREE_LEAF),
            8 => Some(Self::LIGHT_TREE_DISTANT),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

/// Exact discriminants from the original enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ShaderEvalResult {
    SHADER_EVAL_EMPTY = 0,
    SHADER_EVAL_OK = 1,
    SHADER_EVAL_CACHE_MISS = 2,
}
impl ShaderEvalResult {
    pub fn from_i64(v: i64) -> Option<Self> {
        match v {
            0 => Some(Self::SHADER_EVAL_EMPTY),
            1 => Some(Self::SHADER_EVAL_OK),
            2 => Some(Self::SHADER_EVAL_CACHE_MISS),
            _ => None,
        }
    }
    pub fn value(self) -> i64 { self as i64 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BsdfEval {
    pub diffuse: [f32; 3], // original: Spectrum
    pub glossy: [f32; 3], // original: Spectrum
    pub sum: [f32; 3], // original: Spectrum
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct differential3 {
    pub dx: [f32; 3], // original: float3
    pub dy: [f32; 3], // original: float3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct differential {
    pub dx: f32, // original: float
    pub dy: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaySelfPrimitives {
    pub prim: i32, // original: int
    pub object: i32, // original: int
    pub light_prim: i32, // original: int
    pub light_object: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub P: [f32; 3], // original: float3
    pub D: [f32; 3], // original: float3
    pub tmin: f32, // original: float
    pub tmax: f32, // original: float
    pub time: f32, // original: float
    pub dP: f32, // original: float
    pub dD: f32, // original: float
    pub self: u32, // original: RaySelfPrimitives
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Intersection {
    pub prim: i32, // original: int
    pub object: i32, // original: int
    pub type_: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeDescriptor {
    pub element: u32, // original: AttributeElement
    pub type_: u8, // original: NodeAttributeType
    pub offset: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttributeMap {
    pub id: u64, // original: uint64_t
    pub offset: i32, // original: int
    pub element: u16, // original: uint16_t
    pub type_: u8, // original: uint8_t
    pub pad: u8, // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderClosure {
    pub pad: [u8; 1], // original: char
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderVolumeClosure {
    pub weight: [f32; 3], // original: Spectrum
    pub type_: u32, // original: ClosureType
    pub sample_weight: f32, // original: float
    pub param: [f32; 3], // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderVolumePhases {
    pub closure: [u32; 1], // original: ShaderVolumeClosure
    pub num_closure: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeStack {
    pub object: i32, // original: int
    pub shader: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalIntersection {
    pub num_hits: i32, // original: int
    pub hits: [u32; 1], // original: Intersection
    pub Ng: [[f32; 3]; 1], // original: float3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelCamera {
    pub type_: i32, // original: int
    pub use_dof_or_motion_blur: i32, // original: int
    pub aperturesize: f32, // original: float
    pub blades: f32, // original: float
    pub bladesrotation: f32, // original: float
    pub focaldistance: f32, // original: float
    pub shuttertime: f32, // original: float
    pub pad1: i32, // original: int
    pub pad2: i32, // original: int
    pub pad3: i32, // original: int
    pub panorama_type: i32, // original: int
    pub fisheye_fov: f32, // original: float
    pub fisheye_lens: f32, // original: float
    pub fisheye_lens_polynomial_bias: f32, // original: float
    pub equirectangular_range: [f32; 4], // original: float4
    pub fisheye_lens_polynomial_coefficients: [f32; 4], // original: float4
    pub central_cylindrical_range: [f32; 4], // original: float4
    pub interocular_offset: f32, // original: float
    pub convergence_distance: f32, // original: float
    pub pole_merge_angle_from: f32, // original: float
    pub pole_merge_angle_to: f32, // original: float
    pub cameratoworld: [[f32; 4]; 3], // original: Transform
    pub rastertocamera: [[f32; 4]; 4], // original: ProjectionTransform
    pub dx: [f32; 4], // original: float4
    pub dy: [f32; 4], // original: float4
    pub differential_scale: f32, // original: float
    pub nearclip: f32, // original: float
    pub cliplength: f32, // original: float
    pub sensorwidth: f32, // original: float
    pub sensorheight: f32, // original: float
    pub inv_aperture_ratio: f32, // original: float
    pub is_inside_volume: i32, // original: int
    pub screentoworld: [[f32; 4]; 4], // original: ProjectionTransform
    pub rastertoworld: [[f32; 4]; 4], // original: ProjectionTransform
    pub ndctoworld: [[f32; 4]; 4], // original: ProjectionTransform
    pub worldtoscreen: [[f32; 4]; 4], // original: ProjectionTransform
    pub worldtoraster: [[f32; 4]; 4], // original: ProjectionTransform
    pub worldtondc: [[f32; 4]; 4], // original: ProjectionTransform
    pub worldtocamera: [[f32; 4]; 3], // original: Transform
    pub perspective_pre: [[f32; 4]; 4], // original: ProjectionTransform
    pub perspective_post: [[f32; 4]; 4], // original: ProjectionTransform
    pub motion_pass_pre: [[f32; 4]; 3], // original: Transform
    pub motion_pass_post: [[f32; 4]; 3], // original: Transform
    pub shutter_table_offset: i32, // original: int
    pub rolling_shutter_type: i32, // original: int
    pub rolling_shutter_duration: f32, // original: float
    pub motion_position: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelFilmConvert {
    pub pass_offset: i32, // original: int
    pub pass_stride: i32, // original: int
    pub pass_use_exposure: i32, // original: int
    pub pass_use_filter: i32, // original: int
    pub pass_divide: i32, // original: int
    pub pass_indirect: i32, // original: int
    pub pass_combined: i32, // original: int
    pub pass_sample_count: i32, // original: int
    pub pass_adaptive_aux_buffer: i32, // original: int
    pub pass_motion_weight: i32, // original: int
    pub pass_shadow_catcher: i32, // original: int
    pub pass_shadow_catcher_sample_count: i32, // original: int
    pub pass_shadow_catcher_matte: i32, // original: int
    pub pass_background: i32, // original: int
    pub scale: f32, // original: float
    pub exposure: f32, // original: float
    pub scale_exposure: f32, // original: float
    pub use_approximate_shadow_catcher: i32, // original: int
    pub use_approximate_shadow_catcher_background: i32, // original: int
    pub show_active_pixels: i32, // original: int
    pub num_components: i32, // original: int
    pub pixel_stride: i32, // original: int
    pub is_denoised: i32, // original: int
    pub pad1: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelBake {
    pub use: i32, // original: int
    pub object_index: i32, // original: int
    pub tri_offset: i32, // original: int
    pub use_camera: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelLightLinkSet {
    pub light_tree_root: u32, // original: uint
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelSceneTime {
    pub time: f32, // original: float
    pub frame: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelData {
    pub kernel_features: u64, // original: uint64_t
    pub max_closures: u32, // original: uint
    pub max_shaders: u32, // original: uint
    pub volume_stack_size: u32, // original: uint
    pub cam: u32, // original: KernelCamera
    pub bake: u32, // original: KernelBake
    pub tables: u32, // original: KernelTables
    pub light_link_sets: [u32; 1], // original: KernelLightLinkSet
    pub scene_time: u32, // original: KernelSceneTime
    pub device_bvh: u32, // original: OptixTraversableHandle
    pub pad1: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelCurve {
    pub shader_id: i32, // original: int
    pub first_key: i32, // original: int
    pub num_keys: i32, // original: int
    pub type_: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelCurveSegment {
    pub prim: i32, // original: int
    pub type_: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelSpotLight {
    pub dir: [f32; 3], // original: packed_float3
    pub radius: f32, // original: float
    pub eval_fac: f32, // original: float
    pub cos_half_spot_angle: f32, // original: float
    pub half_cot_half_spot_angle: f32, // original: float
    pub spot_smooth: f32, // original: float
    pub is_sphere: i32, // original: int
    pub cos_half_larger_spread: f32, // original: float
    pub ray_segment_dp: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelAreaLight {
    pub axis_u: [f32; 3], // original: packed_float3
    pub len_u: f32, // original: float
    pub axis_v: [f32; 3], // original: packed_float3
    pub len_v: f32, // original: float
    pub dir: [f32; 3], // original: packed_float3
    pub invarea: f32, // original: float
    pub tan_half_spread: f32, // original: float
    pub normalize_spread: f32, // original: float
    pub pad: [f32; 2], // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelSunLight {
    pub angle: f32, // original: float
    pub one_minus_cosangle: f32, // original: float
    pub half_inv_sin_half_angle: f32, // original: float
    pub pdf: f32, // original: float
    pub eval_fac: f32, // original: float
    pub pad: [f32; 3], // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelLightDistribution {
    pub totarea: f32, // original: float
    pub prim: i32, // original: int
    pub visibility_flag: i32, // original: int
    pub object_id: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelBoundingBox {
    pub min: [f32; 3], // original: packed_float3
    pub max: [f32; 3], // original: packed_float3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelBoundingCone {
    pub axis: [f32; 3], // original: packed_float3
    pub theta_o: f32, // original: float
    pub theta_e: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelOctreeRoot {
    pub scale: [f32; 3], // original: packed_float3
    pub id: i32, // original: int
    pub translation: [f32; 3], // original: packed_float3
    pub shader: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelOctreeNode {
    pub parent: i32, // original: int
    pub first_child: i32, // original: int
    pub sigma: u32, // original: Extrema<float>
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelParticle {
    pub index: i32, // original: int
    pub age: f32, // original: float
    pub lifetime: f32, // original: float
    pub size: f32, // original: float
    pub rotation: [f32; 4], // original: float4
    pub location: [f32; 4], // original: float4
    pub velocity: [f32; 4], // original: float4
    pub angular_velocity: [f32; 4], // original: float4
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelShader {
    pub constant_emission: [f32; 3], // original: float
    pub cryptomatte_id: f32, // original: float
    pub flags: i32, // original: int
    pub pass_id: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelWorkTile {
    pub start_sample: u32, // original: uint
    pub num_samples: u32, // original: uint
    pub sample_offset: u32, // original: uint
    pub offset: i32, // original: int
    pub stride: u32, // original: uint
    pub path_index_offset: i32, // original: int
    pub work_size: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelShaderEvalInput {
    pub object: i32, // original: int
    pub prim: i32, // original: int
}


/// Shadow-catcher / OSL ray-type packing (exact shifts from the original).
pub fn shadow_catcher_visibility_shift(visibility: u32) -> u32 { visibility << 16 }
pub fn osl_raytype_pack(visibility: u32, path_flag: u32) -> u32 {
    visibility | (path_flag << 16)
}
pub fn osl_raytype_to_visibility(raytype: u32) -> u32 { raytype & 0xffff }
pub fn osl_raytype_to_partial_path_flag(raytype: u32) -> u32 { raytype >> 16 }
pub fn pass_mask(pass: u32) -> u32 { 1u32 << (pass % 32) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(osl_raytype_to_visibility(osl_raytype_pack(5,7)),5); assert_eq!(FILTER_TABLE_SIZE,1024); }
}

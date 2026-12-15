//! Rust equivalent of upstream `extern/ufbx/ufbx.h` (ufbx 0.24.0 by
//! Samuli Raivio; dual MIT / public-domain Unlicense, see
//! `extern/ufbx/LICENSE`): the public API of the single-file FBX loader.
//!
//! This is the header surface ported over local stand-in types:
//!
//! * every enum/flag type becomes an `i32` alias plus one constant per
//!   enumerator, values verified against the header (including the
//!   generated `*_COUNT` constants);
//! * every struct is a plain owned Rust struct — C pointers become
//!   `Option<Box<T>>`, `ufbx_*_list` types become `Vec<T>`, strings and
//!   blobs own their bytes, anonymous unions are flattened into their
//!   alternative fields (so `element` and the duplicated `name`/`props`
//!   header fields coexist), and callback structs hold `fn` pointers;
//! * the data constants (identity matrix/transform/quaternion, zero
//!   vectors, coordinate-axis presets) and the purely computational
//!   functions (vector/quaternion/matrix math, baked-key sampling,
//!   vertex-attribute and skin-matrix access, DOM/property lookup
//!   helpers) are implemented for real;
//! * the remaining entry points — loading, evaluation, tessellation,
//!   subdivision, geometry caches — are declared as the [`UfbxApi`]
//!   trait over the stand-in types. Their implementation lives in
//!   `ufbx.c`, a separate upstream file, and is not ported here.
//!
//! C++-only surface (string-view overloads, `ufbx_converter`,
//! `ufbx_unique_ptr`/type traits) is represented by the
//! [`UfbxStringView`] alias only.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/ufbx/ufbx.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 6074;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: header surface only - C implementation body (ufbx.c) not ported, declared as UfbxApi trait; C++ string-view overloads/converter/unique_ptr represented by alias only; anonymous unions flattened";

/// Pack a version the way `ufbx_pack_version` does.
pub const fn ufbx_pack_version(major: u32, minor: u32, patch: u32) -> u32 {
    major * 1_000_000 + minor * 1_000 + patch
}
pub const fn ufbx_version_major(version: u32) -> u32 { version / 1_000_000 % 1000 }
pub const fn ufbx_version_minor(version: u32) -> u32 { version / 1_000 % 1000 }
pub const fn ufbx_version_patch(version: u32) -> u32 { version % 1000 }

/// Version of this header (0.24.0).
pub const UFBX_HEADER_VERSION: u32 = ufbx_pack_version(0, 24, 0);
/// Alias of [`UFBX_HEADER_VERSION`].
pub const UFBX_VERSION: u32 = UFBX_HEADER_VERSION;
/// Sentinel for a missing index.
pub const UFBX_NO_INDEX: u32 = u32::MAX;
pub const UFBX_ERROR_STACK_MAX_DEPTH: usize = 8;
pub const UFBX_PANIC_MESSAGE_LENGTH: usize = 128;
pub const UFBX_ERROR_INFO_LENGTH: usize = 256;
pub const UFBX_THREAD_GROUP_COUNT: usize = 4;


/// Main floating-point type (`ufbx_real`); upstream defaults to `double`
/// unless `UFBX_REAL_IS_FLOAT` is defined.
pub type UfbxReal = f64;

/// Null-terminated UTF-8 string in the file, owned here.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct UfbxString {
    pub data: String,
}
impl UfbxString {
    pub fn new(data: impl Into<String>) -> Self { Self { data: data.into() } }
    pub fn as_str(&self) -> &str { &self.data }
    pub fn length(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
}
impl From<&str> for UfbxString {
    fn from(s: &str) -> Self { Self::new(s) }
}
/// C++ `ufbx_string_view` overloads map onto this alias.
pub type UfbxStringView = UfbxString;

/// Opaque byte buffer, owned here.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct UfbxBlob {
    pub data: Vec<u8>,
}
impl UfbxBlob {
    pub fn size(&self) -> usize { self.data.len() }
}

macro_rules! vec_type {
    ($name:ident, $($comp:ident),+) => {
        #[derive(Clone, Copy, PartialEq, Debug, Default)]
        pub struct $name { $(pub $comp: UfbxReal),+ }
        impl $name {
            pub const ZERO: Self = Self { $($comp: 0.0),+ };
            pub fn to_array(self) -> [UfbxReal; vec_type!(@count $($comp),+)] {
                [$(self.$comp),+]
            }
        }
    };
    (@count $a:ident) => { 1 };
    (@count $a:ident, $($rest:ident),+) => { 1 + vec_type!(@count $($rest),+) };
}
vec_type!(UfbxVec2, x, y);
vec_type!(UfbxVec3, x, y, z);
vec_type!(UfbxVec4, x, y, z, w);

impl UfbxVec3 {
    pub fn new(x: UfbxReal, y: UfbxReal, z: UfbxReal) -> Self { Self { x, y, z } }
    pub fn dot(self, o: Self) -> UfbxReal { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn length(self) -> UfbxReal { self.dot(self).sqrt() }
    pub fn scale(self, s: UfbxReal) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn lerp(self, o: Self, t: UfbxReal) -> Self { self.add(o.sub(self).scale(t)) }
}

/// Quaternion, `w` last as upstream.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UfbxQuat { pub x: UfbxReal, pub y: UfbxReal, pub z: UfbxReal, pub w: UfbxReal }
impl Default for UfbxQuat {
    fn default() -> Self { Self::IDENTITY }
}
impl UfbxQuat {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    pub fn new(x: UfbxReal, y: UfbxReal, z: UfbxReal, w: UfbxReal) -> Self { Self { x, y, z, w } }
    pub fn conjugate(self) -> Self { Self::new(-self.x, -self.y, -self.z, self.w) }
    pub fn neg(self) -> Self { Self::new(-self.x, -self.y, -self.z, -self.w) }
}

/// Explicit translation + quaternion rotation + scale.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UfbxTransform {
    pub translation: UfbxVec3,
    pub rotation: UfbxQuat,
    pub scale: UfbxVec3,
}
impl Default for UfbxTransform {
    fn default() -> Self { Self::IDENTITY }
}
impl UfbxTransform {
    pub const IDENTITY: Self = Self {
        translation: UfbxVec3::ZERO,
        rotation: UfbxQuat::IDENTITY,
        scale: UfbxVec3 { x: 1.0, y: 1.0, z: 1.0 },
    };
}

/// 4x3 affine matrix: basis columns `cols[0..3]`, translation `cols[3]`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UfbxMatrix {
    pub cols: [UfbxVec3; 4],
}
impl Default for UfbxMatrix {
    fn default() -> Self { Self::IDENTITY }
}
impl UfbxMatrix {
    pub const IDENTITY: Self = Self { cols: [
        UfbxVec3 { x: 1.0, y: 0.0, z: 0.0 },
        UfbxVec3 { x: 0.0, y: 1.0, z: 0.0 },
        UfbxVec3 { x: 0.0, y: 0.0, z: 1.0 },
        UfbxVec3::ZERO,
    ]};
    /// Element access by (row, column), matching `m{row}{col}` upstream.
    pub fn get(&self, row: usize, col: usize) -> UfbxReal {
        let c = self.cols[col];
        match row { 0 => c.x, 1 => c.y, _ => c.z }
    }
    pub fn to_array(&self) -> [UfbxReal; 12] {
        let mut out = [0.0; 12];
        for (i, c) in self.cols.iter().enumerate() {
            out[i * 3] = c.x; out[i * 3 + 1] = c.y; out[i * 3 + 2] = c.z;
        }
        out
    }
}

/// Untyped list (`ufbx_void_list`): byte storage plus element count.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct UfbxVoidList {
    pub data: Vec<u8>,
    pub count: usize,
}

pub const UFBX_EMPTY_STRING: UfbxString = UfbxString { data: String::new() };
pub const UFBX_ZERO_VEC2: UfbxVec2 = UfbxVec2::ZERO;
pub const UFBX_ZERO_VEC3: UfbxVec3 = UfbxVec3::ZERO;
pub const UFBX_ZERO_VEC4: UfbxVec4 = UfbxVec4::ZERO;
pub const UFBX_IDENTITY_QUAT: UfbxQuat = UfbxQuat::IDENTITY;
pub const UFBX_IDENTITY_MATRIX: UfbxMatrix = UfbxMatrix::IDENTITY;
pub const UFBX_IDENTITY_TRANSFORM: UfbxTransform = UfbxTransform::IDENTITY;


// ---------------------------------------------------------------------------
// Enumerations and flags: i32 aliases with one constant per enumerator.
// ---------------------------------------------------------------------------

pub type UfbxRotationOrder = i32;
pub const UFBX_ROTATION_ORDER_XYZ: UfbxRotationOrder = 0;
pub const UFBX_ROTATION_ORDER_XZY: UfbxRotationOrder = 1;
pub const UFBX_ROTATION_ORDER_YZX: UfbxRotationOrder = 2;
pub const UFBX_ROTATION_ORDER_YXZ: UfbxRotationOrder = 3;
pub const UFBX_ROTATION_ORDER_ZXY: UfbxRotationOrder = 4;
pub const UFBX_ROTATION_ORDER_ZYX: UfbxRotationOrder = 5;
pub const UFBX_ROTATION_ORDER_SPHERIC: UfbxRotationOrder = 6;

pub type UfbxDomValueType = i32;
pub const UFBX_DOM_VALUE_NUMBER: UfbxDomValueType = 0;
pub const UFBX_DOM_VALUE_STRING: UfbxDomValueType = 1;
pub const UFBX_DOM_VALUE_BLOB: UfbxDomValueType = 2;
pub const UFBX_DOM_VALUE_ARRAY_I32: UfbxDomValueType = 3;
pub const UFBX_DOM_VALUE_ARRAY_I64: UfbxDomValueType = 4;
pub const UFBX_DOM_VALUE_ARRAY_F32: UfbxDomValueType = 5;
pub const UFBX_DOM_VALUE_ARRAY_F64: UfbxDomValueType = 6;
pub const UFBX_DOM_VALUE_ARRAY_BLOB: UfbxDomValueType = 7;
pub const UFBX_DOM_VALUE_ARRAY_IGNORED: UfbxDomValueType = 8;

pub type UfbxPropType = i32;
pub const UFBX_PROP_UNKNOWN: UfbxPropType = 0;
pub const UFBX_PROP_BOOLEAN: UfbxPropType = 1;
pub const UFBX_PROP_INTEGER: UfbxPropType = 2;
pub const UFBX_PROP_NUMBER: UfbxPropType = 3;
pub const UFBX_PROP_VECTOR: UfbxPropType = 4;
pub const UFBX_PROP_COLOR: UfbxPropType = 5;
pub const UFBX_PROP_COLOR_WITH_ALPHA: UfbxPropType = 6;
pub const UFBX_PROP_STRING: UfbxPropType = 7;
pub const UFBX_PROP_DATE_TIME: UfbxPropType = 8;
pub const UFBX_PROP_TRANSLATION: UfbxPropType = 9;
pub const UFBX_PROP_ROTATION: UfbxPropType = 10;
pub const UFBX_PROP_SCALING: UfbxPropType = 11;
pub const UFBX_PROP_DISTANCE: UfbxPropType = 12;
pub const UFBX_PROP_COMPOUND: UfbxPropType = 13;
pub const UFBX_PROP_BLOB: UfbxPropType = 14;
pub const UFBX_PROP_REFERENCE: UfbxPropType = 15;

pub type UfbxPropFlags = i32;
pub const UFBX_PROP_FLAG_ANIMATABLE: UfbxPropFlags = 1;
pub const UFBX_PROP_FLAG_USER_DEFINED: UfbxPropFlags = 2;
pub const UFBX_PROP_FLAG_HIDDEN: UfbxPropFlags = 4;
pub const UFBX_PROP_FLAG_LOCK_X: UfbxPropFlags = 16;
pub const UFBX_PROP_FLAG_LOCK_Y: UfbxPropFlags = 32;
pub const UFBX_PROP_FLAG_LOCK_Z: UfbxPropFlags = 64;
pub const UFBX_PROP_FLAG_LOCK_W: UfbxPropFlags = 128;
pub const UFBX_PROP_FLAG_MUTE_X: UfbxPropFlags = 256;
pub const UFBX_PROP_FLAG_MUTE_Y: UfbxPropFlags = 512;
pub const UFBX_PROP_FLAG_MUTE_Z: UfbxPropFlags = 1024;
pub const UFBX_PROP_FLAG_MUTE_W: UfbxPropFlags = 2048;
pub const UFBX_PROP_FLAG_SYNTHETIC: UfbxPropFlags = 4096;
pub const UFBX_PROP_FLAG_ANIMATED: UfbxPropFlags = 8192;
pub const UFBX_PROP_FLAG_NOT_FOUND: UfbxPropFlags = 16384;
pub const UFBX_PROP_FLAG_CONNECTED: UfbxPropFlags = 32768;
pub const UFBX_PROP_FLAG_NO_VALUE: UfbxPropFlags = 65536;
pub const UFBX_PROP_FLAG_OVERRIDDEN: UfbxPropFlags = 131072;
pub const UFBX_PROP_FLAG_VALUE_REAL: UfbxPropFlags = 1048576;
pub const UFBX_PROP_FLAG_VALUE_VEC2: UfbxPropFlags = 2097152;
pub const UFBX_PROP_FLAG_VALUE_VEC3: UfbxPropFlags = 4194304;
pub const UFBX_PROP_FLAG_VALUE_VEC4: UfbxPropFlags = 8388608;
pub const UFBX_PROP_FLAG_VALUE_INT: UfbxPropFlags = 16777216;
pub const UFBX_PROP_FLAG_VALUE_STR: UfbxPropFlags = 33554432;
pub const UFBX_PROP_FLAG_VALUE_BLOB: UfbxPropFlags = 67108864;

pub type UfbxElementType = i32;
pub const UFBX_ELEMENT_UNKNOWN: UfbxElementType = 0;
pub const UFBX_ELEMENT_NODE: UfbxElementType = 1;
pub const UFBX_ELEMENT_MESH: UfbxElementType = 2;
pub const UFBX_ELEMENT_LIGHT: UfbxElementType = 3;
pub const UFBX_ELEMENT_CAMERA: UfbxElementType = 4;
pub const UFBX_ELEMENT_BONE: UfbxElementType = 5;
pub const UFBX_ELEMENT_EMPTY: UfbxElementType = 6;
pub const UFBX_ELEMENT_LINE_CURVE: UfbxElementType = 7;
pub const UFBX_ELEMENT_NURBS_CURVE: UfbxElementType = 8;
pub const UFBX_ELEMENT_NURBS_SURFACE: UfbxElementType = 9;
pub const UFBX_ELEMENT_NURBS_TRIM_SURFACE: UfbxElementType = 10;
pub const UFBX_ELEMENT_NURBS_TRIM_BOUNDARY: UfbxElementType = 11;
pub const UFBX_ELEMENT_PROCEDURAL_GEOMETRY: UfbxElementType = 12;
pub const UFBX_ELEMENT_STEREO_CAMERA: UfbxElementType = 13;
pub const UFBX_ELEMENT_CAMERA_SWITCHER: UfbxElementType = 14;
pub const UFBX_ELEMENT_MARKER: UfbxElementType = 15;
pub const UFBX_ELEMENT_LOD_GROUP: UfbxElementType = 16;
pub const UFBX_ELEMENT_SKIN_DEFORMER: UfbxElementType = 17;
pub const UFBX_ELEMENT_SKIN_CLUSTER: UfbxElementType = 18;
pub const UFBX_ELEMENT_BLEND_DEFORMER: UfbxElementType = 19;
pub const UFBX_ELEMENT_BLEND_CHANNEL: UfbxElementType = 20;
pub const UFBX_ELEMENT_BLEND_SHAPE: UfbxElementType = 21;
pub const UFBX_ELEMENT_CACHE_DEFORMER: UfbxElementType = 22;
pub const UFBX_ELEMENT_CACHE_FILE: UfbxElementType = 23;
pub const UFBX_ELEMENT_MATERIAL: UfbxElementType = 24;
pub const UFBX_ELEMENT_TEXTURE: UfbxElementType = 25;
pub const UFBX_ELEMENT_VIDEO: UfbxElementType = 26;
pub const UFBX_ELEMENT_SHADER: UfbxElementType = 27;
pub const UFBX_ELEMENT_SHADER_BINDING: UfbxElementType = 28;
pub const UFBX_ELEMENT_ANIM_STACK: UfbxElementType = 29;
pub const UFBX_ELEMENT_ANIM_LAYER: UfbxElementType = 30;
pub const UFBX_ELEMENT_ANIM_VALUE: UfbxElementType = 31;
pub const UFBX_ELEMENT_ANIM_CURVE: UfbxElementType = 32;
pub const UFBX_ELEMENT_DISPLAY_LAYER: UfbxElementType = 33;
pub const UFBX_ELEMENT_SELECTION_SET: UfbxElementType = 34;
pub const UFBX_ELEMENT_SELECTION_NODE: UfbxElementType = 35;
pub const UFBX_ELEMENT_CHARACTER: UfbxElementType = 36;
pub const UFBX_ELEMENT_CONSTRAINT: UfbxElementType = 37;
pub const UFBX_ELEMENT_AUDIO_LAYER: UfbxElementType = 38;
pub const UFBX_ELEMENT_AUDIO_CLIP: UfbxElementType = 39;
pub const UFBX_ELEMENT_POSE: UfbxElementType = 40;
pub const UFBX_ELEMENT_METADATA_OBJECT: UfbxElementType = 41;
pub const UFBX_ELEMENT_TYPE_FIRST_ATTRIB: UfbxElementType = 2;
pub const UFBX_ELEMENT_TYPE_LAST_ATTRIB: UfbxElementType = 16;

pub type UfbxInheritMode = i32;
pub const UFBX_INHERIT_MODE_NORMAL: UfbxInheritMode = 0;
pub const UFBX_INHERIT_MODE_IGNORE_PARENT_SCALE: UfbxInheritMode = 1;
pub const UFBX_INHERIT_MODE_COMPONENTWISE_SCALE: UfbxInheritMode = 2;

pub type UfbxMirrorAxis = i32;
pub const UFBX_MIRROR_AXIS_NONE: UfbxMirrorAxis = 0;
pub const UFBX_MIRROR_AXIS_X: UfbxMirrorAxis = 1;
pub const UFBX_MIRROR_AXIS_Y: UfbxMirrorAxis = 2;
pub const UFBX_MIRROR_AXIS_Z: UfbxMirrorAxis = 3;

pub type UfbxSubdivisionDisplayMode = i32;
pub const UFBX_SUBDIVISION_DISPLAY_DISABLED: UfbxSubdivisionDisplayMode = 0;
pub const UFBX_SUBDIVISION_DISPLAY_HULL: UfbxSubdivisionDisplayMode = 1;
pub const UFBX_SUBDIVISION_DISPLAY_HULL_AND_SMOOTH: UfbxSubdivisionDisplayMode = 2;
pub const UFBX_SUBDIVISION_DISPLAY_SMOOTH: UfbxSubdivisionDisplayMode = 3;

pub type UfbxSubdivisionBoundary = i32;
pub const UFBX_SUBDIVISION_BOUNDARY_DEFAULT: UfbxSubdivisionBoundary = 0;
pub const UFBX_SUBDIVISION_BOUNDARY_LEGACY: UfbxSubdivisionBoundary = 1;
pub const UFBX_SUBDIVISION_BOUNDARY_SHARP_CORNERS: UfbxSubdivisionBoundary = 2;
pub const UFBX_SUBDIVISION_BOUNDARY_SHARP_NONE: UfbxSubdivisionBoundary = 3;
pub const UFBX_SUBDIVISION_BOUNDARY_SHARP_BOUNDARY: UfbxSubdivisionBoundary = 4;
pub const UFBX_SUBDIVISION_BOUNDARY_SHARP_INTERIOR: UfbxSubdivisionBoundary = 5;

pub type UfbxLightType = i32;
pub const UFBX_LIGHT_POINT: UfbxLightType = 0;
pub const UFBX_LIGHT_DIRECTIONAL: UfbxLightType = 1;
pub const UFBX_LIGHT_SPOT: UfbxLightType = 2;
pub const UFBX_LIGHT_AREA: UfbxLightType = 3;
pub const UFBX_LIGHT_VOLUME: UfbxLightType = 4;

pub type UfbxLightDecay = i32;
pub const UFBX_LIGHT_DECAY_NONE: UfbxLightDecay = 0;
pub const UFBX_LIGHT_DECAY_LINEAR: UfbxLightDecay = 1;
pub const UFBX_LIGHT_DECAY_QUADRATIC: UfbxLightDecay = 2;
pub const UFBX_LIGHT_DECAY_CUBIC: UfbxLightDecay = 3;

pub type UfbxLightAreaShape = i32;
pub const UFBX_LIGHT_AREA_SHAPE_RECTANGLE: UfbxLightAreaShape = 0;
pub const UFBX_LIGHT_AREA_SHAPE_SPHERE: UfbxLightAreaShape = 1;

pub type UfbxProjectionMode = i32;
pub const UFBX_PROJECTION_MODE_PERSPECTIVE: UfbxProjectionMode = 0;
pub const UFBX_PROJECTION_MODE_ORTHOGRAPHIC: UfbxProjectionMode = 1;

pub type UfbxAspectMode = i32;
pub const UFBX_ASPECT_MODE_WINDOW_SIZE: UfbxAspectMode = 0;
pub const UFBX_ASPECT_MODE_FIXED_RATIO: UfbxAspectMode = 1;
pub const UFBX_ASPECT_MODE_FIXED_RESOLUTION: UfbxAspectMode = 2;
pub const UFBX_ASPECT_MODE_FIXED_WIDTH: UfbxAspectMode = 3;
pub const UFBX_ASPECT_MODE_FIXED_HEIGHT: UfbxAspectMode = 4;

pub type UfbxApertureMode = i32;
pub const UFBX_APERTURE_MODE_HORIZONTAL_AND_VERTICAL: UfbxApertureMode = 0;
pub const UFBX_APERTURE_MODE_HORIZONTAL: UfbxApertureMode = 1;
pub const UFBX_APERTURE_MODE_VERTICAL: UfbxApertureMode = 2;
pub const UFBX_APERTURE_MODE_FOCAL_LENGTH: UfbxApertureMode = 3;

pub type UfbxGateFit = i32;
pub const UFBX_GATE_FIT_NONE: UfbxGateFit = 0;
pub const UFBX_GATE_FIT_VERTICAL: UfbxGateFit = 1;
pub const UFBX_GATE_FIT_HORIZONTAL: UfbxGateFit = 2;
pub const UFBX_GATE_FIT_FILL: UfbxGateFit = 3;
pub const UFBX_GATE_FIT_OVERSCAN: UfbxGateFit = 4;
pub const UFBX_GATE_FIT_STRETCH: UfbxGateFit = 5;

pub type UfbxApertureFormat = i32;
pub const UFBX_APERTURE_FORMAT_CUSTOM: UfbxApertureFormat = 0;
pub const UFBX_APERTURE_FORMAT_16MM_THEATRICAL: UfbxApertureFormat = 1;
pub const UFBX_APERTURE_FORMAT_SUPER_16MM: UfbxApertureFormat = 2;
pub const UFBX_APERTURE_FORMAT_35MM_ACADEMY: UfbxApertureFormat = 3;
pub const UFBX_APERTURE_FORMAT_35MM_TV_PROJECTION: UfbxApertureFormat = 4;
pub const UFBX_APERTURE_FORMAT_35MM_FULL_APERTURE: UfbxApertureFormat = 5;
pub const UFBX_APERTURE_FORMAT_35MM_185_PROJECTION: UfbxApertureFormat = 6;
pub const UFBX_APERTURE_FORMAT_35MM_ANAMORPHIC: UfbxApertureFormat = 7;
pub const UFBX_APERTURE_FORMAT_70MM_PROJECTION: UfbxApertureFormat = 8;
pub const UFBX_APERTURE_FORMAT_VISTAVISION: UfbxApertureFormat = 9;
pub const UFBX_APERTURE_FORMAT_DYNAVISION: UfbxApertureFormat = 10;
pub const UFBX_APERTURE_FORMAT_IMAX: UfbxApertureFormat = 11;

pub type UfbxCoordinateAxis = i32;
pub const UFBX_COORDINATE_AXIS_POSITIVE_X: UfbxCoordinateAxis = 0;
pub const UFBX_COORDINATE_AXIS_NEGATIVE_X: UfbxCoordinateAxis = 1;
pub const UFBX_COORDINATE_AXIS_POSITIVE_Y: UfbxCoordinateAxis = 2;
pub const UFBX_COORDINATE_AXIS_NEGATIVE_Y: UfbxCoordinateAxis = 3;
pub const UFBX_COORDINATE_AXIS_POSITIVE_Z: UfbxCoordinateAxis = 4;
pub const UFBX_COORDINATE_AXIS_NEGATIVE_Z: UfbxCoordinateAxis = 5;
pub const UFBX_COORDINATE_AXIS_UNKNOWN: UfbxCoordinateAxis = 6;

pub type UfbxNurbsTopology = i32;
pub const UFBX_NURBS_TOPOLOGY_OPEN: UfbxNurbsTopology = 0;
pub const UFBX_NURBS_TOPOLOGY_PERIODIC: UfbxNurbsTopology = 1;
pub const UFBX_NURBS_TOPOLOGY_CLOSED: UfbxNurbsTopology = 2;

pub type UfbxMarkerType = i32;
pub const UFBX_MARKER_UNKNOWN: UfbxMarkerType = 0;
pub const UFBX_MARKER_FK_EFFECTOR: UfbxMarkerType = 1;
pub const UFBX_MARKER_IK_EFFECTOR: UfbxMarkerType = 2;

pub type UfbxLodDisplay = i32;
pub const UFBX_LOD_DISPLAY_USE_LOD: UfbxLodDisplay = 0;
pub const UFBX_LOD_DISPLAY_SHOW: UfbxLodDisplay = 1;
pub const UFBX_LOD_DISPLAY_HIDE: UfbxLodDisplay = 2;

pub type UfbxSkinningMethod = i32;
pub const UFBX_SKINNING_METHOD_LINEAR: UfbxSkinningMethod = 0;
pub const UFBX_SKINNING_METHOD_RIGID: UfbxSkinningMethod = 1;
pub const UFBX_SKINNING_METHOD_DUAL_QUATERNION: UfbxSkinningMethod = 2;
pub const UFBX_SKINNING_METHOD_BLENDED_DQ_LINEAR: UfbxSkinningMethod = 3;

pub type UfbxCacheFileFormat = i32;
pub const UFBX_CACHE_FILE_FORMAT_UNKNOWN: UfbxCacheFileFormat = 0;
pub const UFBX_CACHE_FILE_FORMAT_PC2: UfbxCacheFileFormat = 1;
pub const UFBX_CACHE_FILE_FORMAT_MC: UfbxCacheFileFormat = 2;

pub type UfbxCacheDataFormat = i32;
pub const UFBX_CACHE_DATA_FORMAT_UNKNOWN: UfbxCacheDataFormat = 0;
pub const UFBX_CACHE_DATA_FORMAT_REAL_FLOAT: UfbxCacheDataFormat = 1;
pub const UFBX_CACHE_DATA_FORMAT_VEC3_FLOAT: UfbxCacheDataFormat = 2;
pub const UFBX_CACHE_DATA_FORMAT_REAL_DOUBLE: UfbxCacheDataFormat = 3;
pub const UFBX_CACHE_DATA_FORMAT_VEC3_DOUBLE: UfbxCacheDataFormat = 4;

pub type UfbxCacheDataEncoding = i32;
pub const UFBX_CACHE_DATA_ENCODING_UNKNOWN: UfbxCacheDataEncoding = 0;
pub const UFBX_CACHE_DATA_ENCODING_LITTLE_ENDIAN: UfbxCacheDataEncoding = 1;
pub const UFBX_CACHE_DATA_ENCODING_BIG_ENDIAN: UfbxCacheDataEncoding = 2;

pub type UfbxCacheInterpretation = i32;
pub const UFBX_CACHE_INTERPRETATION_UNKNOWN: UfbxCacheInterpretation = 0;
pub const UFBX_CACHE_INTERPRETATION_POINTS: UfbxCacheInterpretation = 1;
pub const UFBX_CACHE_INTERPRETATION_VERTEX_POSITION: UfbxCacheInterpretation = 2;
pub const UFBX_CACHE_INTERPRETATION_VERTEX_NORMAL: UfbxCacheInterpretation = 3;

pub type UfbxShaderType = i32;
pub const UFBX_SHADER_UNKNOWN: UfbxShaderType = 0;
pub const UFBX_SHADER_FBX_LAMBERT: UfbxShaderType = 1;
pub const UFBX_SHADER_FBX_PHONG: UfbxShaderType = 2;
pub const UFBX_SHADER_OSL_STANDARD_SURFACE: UfbxShaderType = 3;
pub const UFBX_SHADER_ARNOLD_STANDARD_SURFACE: UfbxShaderType = 4;
pub const UFBX_SHADER_3DS_MAX_PHYSICAL_MATERIAL: UfbxShaderType = 5;
pub const UFBX_SHADER_3DS_MAX_PBR_METAL_ROUGH: UfbxShaderType = 6;
pub const UFBX_SHADER_3DS_MAX_PBR_SPEC_GLOSS: UfbxShaderType = 7;
pub const UFBX_SHADER_GLTF_MATERIAL: UfbxShaderType = 8;
pub const UFBX_SHADER_OPENPBR_MATERIAL: UfbxShaderType = 9;
pub const UFBX_SHADER_SHADERFX_GRAPH: UfbxShaderType = 10;
pub const UFBX_SHADER_BLENDER_PHONG: UfbxShaderType = 11;
pub const UFBX_SHADER_WAVEFRONT_MTL: UfbxShaderType = 12;

pub type UfbxMaterialFbxMap = i32;
pub const UFBX_MATERIAL_FBX_DIFFUSE_FACTOR: UfbxMaterialFbxMap = 0;
pub const UFBX_MATERIAL_FBX_DIFFUSE_COLOR: UfbxMaterialFbxMap = 1;
pub const UFBX_MATERIAL_FBX_SPECULAR_FACTOR: UfbxMaterialFbxMap = 2;
pub const UFBX_MATERIAL_FBX_SPECULAR_COLOR: UfbxMaterialFbxMap = 3;
pub const UFBX_MATERIAL_FBX_SPECULAR_EXPONENT: UfbxMaterialFbxMap = 4;
pub const UFBX_MATERIAL_FBX_REFLECTION_FACTOR: UfbxMaterialFbxMap = 5;
pub const UFBX_MATERIAL_FBX_REFLECTION_COLOR: UfbxMaterialFbxMap = 6;
pub const UFBX_MATERIAL_FBX_TRANSPARENCY_FACTOR: UfbxMaterialFbxMap = 7;
pub const UFBX_MATERIAL_FBX_TRANSPARENCY_COLOR: UfbxMaterialFbxMap = 8;
pub const UFBX_MATERIAL_FBX_EMISSION_FACTOR: UfbxMaterialFbxMap = 9;
pub const UFBX_MATERIAL_FBX_EMISSION_COLOR: UfbxMaterialFbxMap = 10;
pub const UFBX_MATERIAL_FBX_AMBIENT_FACTOR: UfbxMaterialFbxMap = 11;
pub const UFBX_MATERIAL_FBX_AMBIENT_COLOR: UfbxMaterialFbxMap = 12;
pub const UFBX_MATERIAL_FBX_NORMAL_MAP: UfbxMaterialFbxMap = 13;
pub const UFBX_MATERIAL_FBX_BUMP: UfbxMaterialFbxMap = 14;
pub const UFBX_MATERIAL_FBX_BUMP_FACTOR: UfbxMaterialFbxMap = 15;
pub const UFBX_MATERIAL_FBX_DISPLACEMENT_FACTOR: UfbxMaterialFbxMap = 16;
pub const UFBX_MATERIAL_FBX_DISPLACEMENT: UfbxMaterialFbxMap = 17;
pub const UFBX_MATERIAL_FBX_VECTOR_DISPLACEMENT_FACTOR: UfbxMaterialFbxMap = 18;
pub const UFBX_MATERIAL_FBX_VECTOR_DISPLACEMENT: UfbxMaterialFbxMap = 19;

pub type UfbxMaterialPbrMap = i32;
pub const UFBX_MATERIAL_PBR_BASE_FACTOR: UfbxMaterialPbrMap = 0;
pub const UFBX_MATERIAL_PBR_BASE_COLOR: UfbxMaterialPbrMap = 1;
pub const UFBX_MATERIAL_PBR_ROUGHNESS: UfbxMaterialPbrMap = 2;
pub const UFBX_MATERIAL_PBR_METALNESS: UfbxMaterialPbrMap = 3;
pub const UFBX_MATERIAL_PBR_DIFFUSE_ROUGHNESS: UfbxMaterialPbrMap = 4;
pub const UFBX_MATERIAL_PBR_SPECULAR_FACTOR: UfbxMaterialPbrMap = 5;
pub const UFBX_MATERIAL_PBR_SPECULAR_COLOR: UfbxMaterialPbrMap = 6;
pub const UFBX_MATERIAL_PBR_SPECULAR_IOR: UfbxMaterialPbrMap = 7;
pub const UFBX_MATERIAL_PBR_SPECULAR_ANISOTROPY: UfbxMaterialPbrMap = 8;
pub const UFBX_MATERIAL_PBR_SPECULAR_ROTATION: UfbxMaterialPbrMap = 9;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_FACTOR: UfbxMaterialPbrMap = 10;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_COLOR: UfbxMaterialPbrMap = 11;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_DEPTH: UfbxMaterialPbrMap = 12;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_SCATTER: UfbxMaterialPbrMap = 13;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_SCATTER_ANISOTROPY: UfbxMaterialPbrMap = 14;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_DISPERSION: UfbxMaterialPbrMap = 15;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_ROUGHNESS: UfbxMaterialPbrMap = 16;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_EXTRA_ROUGHNESS: UfbxMaterialPbrMap = 17;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_PRIORITY: UfbxMaterialPbrMap = 18;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_ENABLE_IN_AOV: UfbxMaterialPbrMap = 19;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_FACTOR: UfbxMaterialPbrMap = 20;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_COLOR: UfbxMaterialPbrMap = 21;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_RADIUS: UfbxMaterialPbrMap = 22;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_SCALE: UfbxMaterialPbrMap = 23;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_ANISOTROPY: UfbxMaterialPbrMap = 24;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_TINT_COLOR: UfbxMaterialPbrMap = 25;
pub const UFBX_MATERIAL_PBR_SUBSURFACE_TYPE: UfbxMaterialPbrMap = 26;
pub const UFBX_MATERIAL_PBR_SHEEN_FACTOR: UfbxMaterialPbrMap = 27;
pub const UFBX_MATERIAL_PBR_SHEEN_COLOR: UfbxMaterialPbrMap = 28;
pub const UFBX_MATERIAL_PBR_SHEEN_ROUGHNESS: UfbxMaterialPbrMap = 29;
pub const UFBX_MATERIAL_PBR_COAT_FACTOR: UfbxMaterialPbrMap = 30;
pub const UFBX_MATERIAL_PBR_COAT_COLOR: UfbxMaterialPbrMap = 31;
pub const UFBX_MATERIAL_PBR_COAT_ROUGHNESS: UfbxMaterialPbrMap = 32;
pub const UFBX_MATERIAL_PBR_COAT_IOR: UfbxMaterialPbrMap = 33;
pub const UFBX_MATERIAL_PBR_COAT_ANISOTROPY: UfbxMaterialPbrMap = 34;
pub const UFBX_MATERIAL_PBR_COAT_ROTATION: UfbxMaterialPbrMap = 35;
pub const UFBX_MATERIAL_PBR_COAT_NORMAL: UfbxMaterialPbrMap = 36;
pub const UFBX_MATERIAL_PBR_COAT_AFFECT_BASE_COLOR: UfbxMaterialPbrMap = 37;
pub const UFBX_MATERIAL_PBR_COAT_AFFECT_BASE_ROUGHNESS: UfbxMaterialPbrMap = 38;
pub const UFBX_MATERIAL_PBR_THIN_FILM_FACTOR: UfbxMaterialPbrMap = 39;
pub const UFBX_MATERIAL_PBR_THIN_FILM_THICKNESS: UfbxMaterialPbrMap = 40;
pub const UFBX_MATERIAL_PBR_THIN_FILM_IOR: UfbxMaterialPbrMap = 41;
pub const UFBX_MATERIAL_PBR_EMISSION_FACTOR: UfbxMaterialPbrMap = 42;
pub const UFBX_MATERIAL_PBR_EMISSION_COLOR: UfbxMaterialPbrMap = 43;
pub const UFBX_MATERIAL_PBR_OPACITY: UfbxMaterialPbrMap = 44;
pub const UFBX_MATERIAL_PBR_INDIRECT_DIFFUSE: UfbxMaterialPbrMap = 45;
pub const UFBX_MATERIAL_PBR_INDIRECT_SPECULAR: UfbxMaterialPbrMap = 46;
pub const UFBX_MATERIAL_PBR_NORMAL_MAP: UfbxMaterialPbrMap = 47;
pub const UFBX_MATERIAL_PBR_TANGENT_MAP: UfbxMaterialPbrMap = 48;
pub const UFBX_MATERIAL_PBR_DISPLACEMENT_MAP: UfbxMaterialPbrMap = 49;
pub const UFBX_MATERIAL_PBR_MATTE_FACTOR: UfbxMaterialPbrMap = 50;
pub const UFBX_MATERIAL_PBR_MATTE_COLOR: UfbxMaterialPbrMap = 51;
pub const UFBX_MATERIAL_PBR_AMBIENT_OCCLUSION: UfbxMaterialPbrMap = 52;
pub const UFBX_MATERIAL_PBR_GLOSSINESS: UfbxMaterialPbrMap = 53;
pub const UFBX_MATERIAL_PBR_COAT_GLOSSINESS: UfbxMaterialPbrMap = 54;
pub const UFBX_MATERIAL_PBR_TRANSMISSION_GLOSSINESS: UfbxMaterialPbrMap = 55;

pub type UfbxMaterialFeature = i32;
pub const UFBX_MATERIAL_FEATURE_PBR: UfbxMaterialFeature = 0;
pub const UFBX_MATERIAL_FEATURE_METALNESS: UfbxMaterialFeature = 1;
pub const UFBX_MATERIAL_FEATURE_DIFFUSE: UfbxMaterialFeature = 2;
pub const UFBX_MATERIAL_FEATURE_SPECULAR: UfbxMaterialFeature = 3;
pub const UFBX_MATERIAL_FEATURE_EMISSION: UfbxMaterialFeature = 4;
pub const UFBX_MATERIAL_FEATURE_TRANSMISSION: UfbxMaterialFeature = 5;
pub const UFBX_MATERIAL_FEATURE_COAT: UfbxMaterialFeature = 6;
pub const UFBX_MATERIAL_FEATURE_SHEEN: UfbxMaterialFeature = 7;
pub const UFBX_MATERIAL_FEATURE_OPACITY: UfbxMaterialFeature = 8;
pub const UFBX_MATERIAL_FEATURE_AMBIENT_OCCLUSION: UfbxMaterialFeature = 9;
pub const UFBX_MATERIAL_FEATURE_MATTE: UfbxMaterialFeature = 10;
pub const UFBX_MATERIAL_FEATURE_UNLIT: UfbxMaterialFeature = 11;
pub const UFBX_MATERIAL_FEATURE_IOR: UfbxMaterialFeature = 12;
pub const UFBX_MATERIAL_FEATURE_DIFFUSE_ROUGHNESS: UfbxMaterialFeature = 13;
pub const UFBX_MATERIAL_FEATURE_TRANSMISSION_ROUGHNESS: UfbxMaterialFeature = 14;
pub const UFBX_MATERIAL_FEATURE_THIN_WALLED: UfbxMaterialFeature = 15;
pub const UFBX_MATERIAL_FEATURE_CAUSTICS: UfbxMaterialFeature = 16;
pub const UFBX_MATERIAL_FEATURE_EXIT_TO_BACKGROUND: UfbxMaterialFeature = 17;
pub const UFBX_MATERIAL_FEATURE_INTERNAL_REFLECTIONS: UfbxMaterialFeature = 18;
pub const UFBX_MATERIAL_FEATURE_DOUBLE_SIDED: UfbxMaterialFeature = 19;
pub const UFBX_MATERIAL_FEATURE_ROUGHNESS_AS_GLOSSINESS: UfbxMaterialFeature = 20;
pub const UFBX_MATERIAL_FEATURE_COAT_ROUGHNESS_AS_GLOSSINESS: UfbxMaterialFeature = 21;
pub const UFBX_MATERIAL_FEATURE_TRANSMISSION_ROUGHNESS_AS_GLOSSINESS: UfbxMaterialFeature = 22;

pub type UfbxTextureType = i32;
pub const UFBX_TEXTURE_FILE: UfbxTextureType = 0;
pub const UFBX_TEXTURE_LAYERED: UfbxTextureType = 1;
pub const UFBX_TEXTURE_PROCEDURAL: UfbxTextureType = 2;
pub const UFBX_TEXTURE_SHADER: UfbxTextureType = 3;

pub type UfbxBlendMode = i32;
pub const UFBX_BLEND_TRANSLUCENT: UfbxBlendMode = 0;
pub const UFBX_BLEND_ADDITIVE: UfbxBlendMode = 1;
pub const UFBX_BLEND_MULTIPLY: UfbxBlendMode = 2;
pub const UFBX_BLEND_MULTIPLY_2X: UfbxBlendMode = 3;
pub const UFBX_BLEND_OVER: UfbxBlendMode = 4;
pub const UFBX_BLEND_REPLACE: UfbxBlendMode = 5;
pub const UFBX_BLEND_DISSOLVE: UfbxBlendMode = 6;
pub const UFBX_BLEND_DARKEN: UfbxBlendMode = 7;
pub const UFBX_BLEND_COLOR_BURN: UfbxBlendMode = 8;
pub const UFBX_BLEND_LINEAR_BURN: UfbxBlendMode = 9;
pub const UFBX_BLEND_DARKER_COLOR: UfbxBlendMode = 10;
pub const UFBX_BLEND_LIGHTEN: UfbxBlendMode = 11;
pub const UFBX_BLEND_SCREEN: UfbxBlendMode = 12;
pub const UFBX_BLEND_COLOR_DODGE: UfbxBlendMode = 13;
pub const UFBX_BLEND_LINEAR_DODGE: UfbxBlendMode = 14;
pub const UFBX_BLEND_LIGHTER_COLOR: UfbxBlendMode = 15;
pub const UFBX_BLEND_SOFT_LIGHT: UfbxBlendMode = 16;
pub const UFBX_BLEND_HARD_LIGHT: UfbxBlendMode = 17;
pub const UFBX_BLEND_VIVID_LIGHT: UfbxBlendMode = 18;
pub const UFBX_BLEND_LINEAR_LIGHT: UfbxBlendMode = 19;
pub const UFBX_BLEND_PIN_LIGHT: UfbxBlendMode = 20;
pub const UFBX_BLEND_HARD_MIX: UfbxBlendMode = 21;
pub const UFBX_BLEND_DIFFERENCE: UfbxBlendMode = 22;
pub const UFBX_BLEND_EXCLUSION: UfbxBlendMode = 23;
pub const UFBX_BLEND_SUBTRACT: UfbxBlendMode = 24;
pub const UFBX_BLEND_DIVIDE: UfbxBlendMode = 25;
pub const UFBX_BLEND_HUE: UfbxBlendMode = 26;
pub const UFBX_BLEND_SATURATION: UfbxBlendMode = 27;
pub const UFBX_BLEND_COLOR: UfbxBlendMode = 28;
pub const UFBX_BLEND_LUMINOSITY: UfbxBlendMode = 29;
pub const UFBX_BLEND_OVERLAY: UfbxBlendMode = 30;

pub type UfbxWrapMode = i32;
pub const UFBX_WRAP_REPEAT: UfbxWrapMode = 0;
pub const UFBX_WRAP_CLAMP: UfbxWrapMode = 1;

pub type UfbxShaderTextureType = i32;
pub const UFBX_SHADER_TEXTURE_UNKNOWN: UfbxShaderTextureType = 0;
pub const UFBX_SHADER_TEXTURE_SELECT_OUTPUT: UfbxShaderTextureType = 1;
pub const UFBX_SHADER_TEXTURE_OSL: UfbxShaderTextureType = 2;

pub type UfbxInterpolation = i32;
pub const UFBX_INTERPOLATION_CONSTANT_PREV: UfbxInterpolation = 0;
pub const UFBX_INTERPOLATION_CONSTANT_NEXT: UfbxInterpolation = 1;
pub const UFBX_INTERPOLATION_LINEAR: UfbxInterpolation = 2;
pub const UFBX_INTERPOLATION_CUBIC: UfbxInterpolation = 3;

pub type UfbxExtrapolationMode = i32;
pub const UFBX_EXTRAPOLATION_CONSTANT: UfbxExtrapolationMode = 0;
pub const UFBX_EXTRAPOLATION_REPEAT: UfbxExtrapolationMode = 1;
pub const UFBX_EXTRAPOLATION_MIRROR: UfbxExtrapolationMode = 2;
pub const UFBX_EXTRAPOLATION_SLOPE: UfbxExtrapolationMode = 3;
pub const UFBX_EXTRAPOLATION_REPEAT_RELATIVE: UfbxExtrapolationMode = 4;

pub type UfbxConstraintType = i32;
pub const UFBX_CONSTRAINT_UNKNOWN: UfbxConstraintType = 0;
pub const UFBX_CONSTRAINT_AIM: UfbxConstraintType = 1;
pub const UFBX_CONSTRAINT_PARENT: UfbxConstraintType = 2;
pub const UFBX_CONSTRAINT_POSITION: UfbxConstraintType = 3;
pub const UFBX_CONSTRAINT_ROTATION: UfbxConstraintType = 4;
pub const UFBX_CONSTRAINT_SCALE: UfbxConstraintType = 5;
pub const UFBX_CONSTRAINT_SINGLE_CHAIN_IK: UfbxConstraintType = 6;

pub type UfbxConstraintAimUpType = i32;
pub const UFBX_CONSTRAINT_AIM_UP_SCENE: UfbxConstraintAimUpType = 0;
pub const UFBX_CONSTRAINT_AIM_UP_TO_NODE: UfbxConstraintAimUpType = 1;
pub const UFBX_CONSTRAINT_AIM_UP_ALIGN_NODE: UfbxConstraintAimUpType = 2;
pub const UFBX_CONSTRAINT_AIM_UP_VECTOR: UfbxConstraintAimUpType = 3;
pub const UFBX_CONSTRAINT_AIM_UP_NONE: UfbxConstraintAimUpType = 4;

pub type UfbxConstraintIkPoleType = i32;
pub const UFBX_CONSTRAINT_IK_POLE_VECTOR: UfbxConstraintIkPoleType = 0;
pub const UFBX_CONSTRAINT_IK_POLE_NODE: UfbxConstraintIkPoleType = 1;

pub type UfbxExporter = i32;
pub const UFBX_EXPORTER_UNKNOWN: UfbxExporter = 0;
pub const UFBX_EXPORTER_FBX_SDK: UfbxExporter = 1;
pub const UFBX_EXPORTER_BLENDER_BINARY: UfbxExporter = 2;
pub const UFBX_EXPORTER_BLENDER_ASCII: UfbxExporter = 3;
pub const UFBX_EXPORTER_MOTION_BUILDER: UfbxExporter = 4;
pub const UFBX_EXPORTER_UFBX_WRITE: UfbxExporter = 5;

pub type UfbxFileFormat = i32;
pub const UFBX_FILE_FORMAT_UNKNOWN: UfbxFileFormat = 0;
pub const UFBX_FILE_FORMAT_FBX: UfbxFileFormat = 1;
pub const UFBX_FILE_FORMAT_OBJ: UfbxFileFormat = 2;
pub const UFBX_FILE_FORMAT_MTL: UfbxFileFormat = 3;

pub type UfbxWarningType = i32;
pub const UFBX_WARNING_MISSING_EXTERNAL_FILE: UfbxWarningType = 0;
pub const UFBX_WARNING_IMPLICIT_MTL: UfbxWarningType = 1;
pub const UFBX_WARNING_TRUNCATED_ARRAY: UfbxWarningType = 2;
pub const UFBX_WARNING_MISSING_GEOMETRY_DATA: UfbxWarningType = 3;
pub const UFBX_WARNING_DUPLICATE_CONNECTION: UfbxWarningType = 4;
pub const UFBX_WARNING_BAD_VERTEX_W_ATTRIBUTE: UfbxWarningType = 5;
pub const UFBX_WARNING_MISSING_POLYGON_MAPPING: UfbxWarningType = 6;
pub const UFBX_WARNING_UNSUPPORTED_VERSION: UfbxWarningType = 7;
pub const UFBX_WARNING_INDEX_CLAMPED: UfbxWarningType = 8;
pub const UFBX_WARNING_BAD_UNICODE: UfbxWarningType = 9;
pub const UFBX_WARNING_BAD_BASE64_CONTENT: UfbxWarningType = 10;
pub const UFBX_WARNING_BAD_ELEMENT_CONNECTED_TO_ROOT: UfbxWarningType = 11;
pub const UFBX_WARNING_DUPLICATE_OBJECT_ID: UfbxWarningType = 12;
pub const UFBX_WARNING_EMPTY_FACE_REMOVED: UfbxWarningType = 13;
pub const UFBX_WARNING_UNKNOWN_OBJ_DIRECTIVE: UfbxWarningType = 14;
pub const UFBX_WARNING_TYPE_FIRST_DEDUPLICATED: UfbxWarningType = 8;

pub type UfbxThumbnailFormat = i32;
pub const UFBX_THUMBNAIL_FORMAT_UNKNOWN: UfbxThumbnailFormat = 0;
pub const UFBX_THUMBNAIL_FORMAT_RGB_24: UfbxThumbnailFormat = 1;
pub const UFBX_THUMBNAIL_FORMAT_RGBA_32: UfbxThumbnailFormat = 2;

pub type UfbxSpaceConversion = i32;
pub const UFBX_SPACE_CONVERSION_TRANSFORM_ROOT: UfbxSpaceConversion = 0;
pub const UFBX_SPACE_CONVERSION_ADJUST_TRANSFORMS: UfbxSpaceConversion = 1;
pub const UFBX_SPACE_CONVERSION_MODIFY_GEOMETRY: UfbxSpaceConversion = 2;

pub type UfbxGeometryTransformHandling = i32;
pub const UFBX_GEOMETRY_TRANSFORM_HANDLING_PRESERVE: UfbxGeometryTransformHandling = 0;
pub const UFBX_GEOMETRY_TRANSFORM_HANDLING_HELPER_NODES: UfbxGeometryTransformHandling = 1;
pub const UFBX_GEOMETRY_TRANSFORM_HANDLING_MODIFY_GEOMETRY: UfbxGeometryTransformHandling = 2;
pub const UFBX_GEOMETRY_TRANSFORM_HANDLING_MODIFY_GEOMETRY_NO_FALLBACK: UfbxGeometryTransformHandling = 3;

pub type UfbxInheritModeHandling = i32;
pub const UFBX_INHERIT_MODE_HANDLING_PRESERVE: UfbxInheritModeHandling = 0;
pub const UFBX_INHERIT_MODE_HANDLING_HELPER_NODES: UfbxInheritModeHandling = 1;
pub const UFBX_INHERIT_MODE_HANDLING_COMPENSATE: UfbxInheritModeHandling = 2;
pub const UFBX_INHERIT_MODE_HANDLING_COMPENSATE_NO_FALLBACK: UfbxInheritModeHandling = 3;
pub const UFBX_INHERIT_MODE_HANDLING_IGNORE: UfbxInheritModeHandling = 4;

pub type UfbxPivotHandling = i32;
pub const UFBX_PIVOT_HANDLING_RETAIN: UfbxPivotHandling = 0;
pub const UFBX_PIVOT_HANDLING_ADJUST_TO_PIVOT: UfbxPivotHandling = 1;
pub const UFBX_PIVOT_HANDLING_ADJUST_TO_ROTATION_PIVOT: UfbxPivotHandling = 2;

pub type UfbxTimeMode = i32;
pub const UFBX_TIME_MODE_DEFAULT: UfbxTimeMode = 0;
pub const UFBX_TIME_MODE_120_FPS: UfbxTimeMode = 1;
pub const UFBX_TIME_MODE_100_FPS: UfbxTimeMode = 2;
pub const UFBX_TIME_MODE_60_FPS: UfbxTimeMode = 3;
pub const UFBX_TIME_MODE_50_FPS: UfbxTimeMode = 4;
pub const UFBX_TIME_MODE_48_FPS: UfbxTimeMode = 5;
pub const UFBX_TIME_MODE_30_FPS: UfbxTimeMode = 6;
pub const UFBX_TIME_MODE_30_FPS_DROP: UfbxTimeMode = 7;
pub const UFBX_TIME_MODE_NTSC_DROP_FRAME: UfbxTimeMode = 8;
pub const UFBX_TIME_MODE_NTSC_FULL_FRAME: UfbxTimeMode = 9;
pub const UFBX_TIME_MODE_PAL: UfbxTimeMode = 10;
pub const UFBX_TIME_MODE_24_FPS: UfbxTimeMode = 11;
pub const UFBX_TIME_MODE_1000_FPS: UfbxTimeMode = 12;
pub const UFBX_TIME_MODE_FILM_FULL_FRAME: UfbxTimeMode = 13;
pub const UFBX_TIME_MODE_CUSTOM: UfbxTimeMode = 14;
pub const UFBX_TIME_MODE_96_FPS: UfbxTimeMode = 15;
pub const UFBX_TIME_MODE_72_FPS: UfbxTimeMode = 16;
pub const UFBX_TIME_MODE_59_94_FPS: UfbxTimeMode = 17;

pub type UfbxTimeProtocol = i32;
pub const UFBX_TIME_PROTOCOL_SMPTE: UfbxTimeProtocol = 0;
pub const UFBX_TIME_PROTOCOL_FRAME_COUNT: UfbxTimeProtocol = 1;
pub const UFBX_TIME_PROTOCOL_DEFAULT: UfbxTimeProtocol = 2;

pub type UfbxSnapMode = i32;
pub const UFBX_SNAP_MODE_NONE: UfbxSnapMode = 0;
pub const UFBX_SNAP_MODE_SNAP: UfbxSnapMode = 1;
pub const UFBX_SNAP_MODE_PLAY: UfbxSnapMode = 2;
pub const UFBX_SNAP_MODE_SNAP_AND_PLAY: UfbxSnapMode = 3;

pub type UfbxTopoFlags = i32;
pub const UFBX_TOPO_NON_MANIFOLD: UfbxTopoFlags = 1;

pub type UfbxOpenFileType = i32;
pub const UFBX_OPEN_FILE_MAIN_MODEL: UfbxOpenFileType = 0;
pub const UFBX_OPEN_FILE_GEOMETRY_CACHE: UfbxOpenFileType = 1;
pub const UFBX_OPEN_FILE_OBJ_MTL: UfbxOpenFileType = 2;

pub type UfbxErrorType = i32;
pub const UFBX_ERROR_NONE: UfbxErrorType = 0;
pub const UFBX_ERROR_UNKNOWN: UfbxErrorType = 1;
pub const UFBX_ERROR_FILE_NOT_FOUND: UfbxErrorType = 2;
pub const UFBX_ERROR_EMPTY_FILE: UfbxErrorType = 3;
pub const UFBX_ERROR_EXTERNAL_FILE_NOT_FOUND: UfbxErrorType = 4;
pub const UFBX_ERROR_OUT_OF_MEMORY: UfbxErrorType = 5;
pub const UFBX_ERROR_MEMORY_LIMIT: UfbxErrorType = 6;
pub const UFBX_ERROR_ALLOCATION_LIMIT: UfbxErrorType = 7;
pub const UFBX_ERROR_TRUNCATED_FILE: UfbxErrorType = 8;
pub const UFBX_ERROR_IO: UfbxErrorType = 9;
pub const UFBX_ERROR_CANCELLED: UfbxErrorType = 10;
pub const UFBX_ERROR_UNRECOGNIZED_FILE_FORMAT: UfbxErrorType = 11;
pub const UFBX_ERROR_UNINITIALIZED_OPTIONS: UfbxErrorType = 12;
pub const UFBX_ERROR_ZERO_VERTEX_SIZE: UfbxErrorType = 13;
pub const UFBX_ERROR_TRUNCATED_VERTEX_STREAM: UfbxErrorType = 14;
pub const UFBX_ERROR_INVALID_UTF8: UfbxErrorType = 15;
pub const UFBX_ERROR_FEATURE_DISABLED: UfbxErrorType = 16;
pub const UFBX_ERROR_BAD_NURBS: UfbxErrorType = 17;
pub const UFBX_ERROR_BAD_INDEX: UfbxErrorType = 18;
pub const UFBX_ERROR_NODE_DEPTH_LIMIT: UfbxErrorType = 19;
pub const UFBX_ERROR_THREADED_ASCII_PARSE: UfbxErrorType = 20;
pub const UFBX_ERROR_UNSAFE_OPTIONS: UfbxErrorType = 21;
pub const UFBX_ERROR_DUPLICATE_OVERRIDE: UfbxErrorType = 22;
pub const UFBX_ERROR_UNSUPPORTED_VERSION: UfbxErrorType = 23;

pub type UfbxProgressResult = i32;
pub const UFBX_PROGRESS_CONTINUE: UfbxProgressResult = 256;
pub const UFBX_PROGRESS_CANCEL: UfbxProgressResult = 512;

pub type UfbxIndexErrorHandling = i32;
pub const UFBX_INDEX_ERROR_HANDLING_CLAMP: UfbxIndexErrorHandling = 0;
pub const UFBX_INDEX_ERROR_HANDLING_NO_INDEX: UfbxIndexErrorHandling = 1;
pub const UFBX_INDEX_ERROR_HANDLING_ABORT_LOADING: UfbxIndexErrorHandling = 2;
pub const UFBX_INDEX_ERROR_HANDLING_UNSAFE_IGNORE: UfbxIndexErrorHandling = 3;

pub type UfbxUnicodeErrorHandling = i32;
pub const UFBX_UNICODE_ERROR_HANDLING_REPLACEMENT_CHARACTER: UfbxUnicodeErrorHandling = 0;
pub const UFBX_UNICODE_ERROR_HANDLING_UNDERSCORE: UfbxUnicodeErrorHandling = 1;
pub const UFBX_UNICODE_ERROR_HANDLING_QUESTION_MARK: UfbxUnicodeErrorHandling = 2;
pub const UFBX_UNICODE_ERROR_HANDLING_REMOVE: UfbxUnicodeErrorHandling = 3;
pub const UFBX_UNICODE_ERROR_HANDLING_ABORT_LOADING: UfbxUnicodeErrorHandling = 4;
pub const UFBX_UNICODE_ERROR_HANDLING_UNSAFE_IGNORE: UfbxUnicodeErrorHandling = 5;

pub type UfbxBakedKeyFlags = i32;
pub const UFBX_BAKED_KEY_STEP_LEFT: UfbxBakedKeyFlags = 1;
pub const UFBX_BAKED_KEY_STEP_RIGHT: UfbxBakedKeyFlags = 2;
pub const UFBX_BAKED_KEY_STEP_KEY: UfbxBakedKeyFlags = 4;
pub const UFBX_BAKED_KEY_KEYFRAME: UfbxBakedKeyFlags = 8;
pub const UFBX_BAKED_KEY_REDUCED: UfbxBakedKeyFlags = 16;

pub type UfbxEvaluateFlags = i32;
pub const UFBX_EVALUATE_FLAG_NO_EXTRAPOLATION: UfbxEvaluateFlags = 1;

pub type UfbxBakeStepHandling = i32;
pub const UFBX_BAKE_STEP_HANDLING_DEFAULT: UfbxBakeStepHandling = 0;
pub const UFBX_BAKE_STEP_HANDLING_CUSTOM_DURATION: UfbxBakeStepHandling = 1;
pub const UFBX_BAKE_STEP_HANDLING_IDENTICAL_TIME: UfbxBakeStepHandling = 2;
pub const UFBX_BAKE_STEP_HANDLING_ADJACENT_DOUBLE: UfbxBakeStepHandling = 3;
pub const UFBX_BAKE_STEP_HANDLING_IGNORE: UfbxBakeStepHandling = 4;

pub type UfbxTransformFlags = i32;
pub const UFBX_TRANSFORM_FLAG_IGNORE_SCALE_HELPER: UfbxTransformFlags = 1;
pub const UFBX_TRANSFORM_FLAG_IGNORE_COMPONENTWISE_SCALE: UfbxTransformFlags = 2;
pub const UFBX_TRANSFORM_FLAG_EXPLICIT_INCLUDES: UfbxTransformFlags = 4;
pub const UFBX_TRANSFORM_FLAG_INCLUDE_TRANSLATION: UfbxTransformFlags = 16;
pub const UFBX_TRANSFORM_FLAG_INCLUDE_ROTATION: UfbxTransformFlags = 32;
pub const UFBX_TRANSFORM_FLAG_INCLUDE_SCALE: UfbxTransformFlags = 64;
pub const UFBX_TRANSFORM_FLAG_NO_EXTRAPOLATION: UfbxTransformFlags = 128;

pub const UFBX_ROTATION_ORDER_COUNT: usize = 7;
pub const UFBX_DOM_VALUE_TYPE_COUNT: usize = 9;
pub const UFBX_PROP_TYPE_COUNT: usize = 16;
pub const UFBX_ELEMENT_TYPE_COUNT: usize = 42;
pub const UFBX_INHERIT_MODE_COUNT: usize = 3;
pub const UFBX_MIRROR_AXIS_COUNT: usize = 4;
pub const UFBX_SUBDIVISION_DISPLAY_MODE_COUNT: usize = 4;
pub const UFBX_SUBDIVISION_BOUNDARY_COUNT: usize = 6;
pub const UFBX_LIGHT_TYPE_COUNT: usize = 5;
pub const UFBX_LIGHT_DECAY_COUNT: usize = 4;
pub const UFBX_LIGHT_AREA_SHAPE_COUNT: usize = 2;
pub const UFBX_PROJECTION_MODE_COUNT: usize = 2;
pub const UFBX_ASPECT_MODE_COUNT: usize = 5;
pub const UFBX_APERTURE_MODE_COUNT: usize = 4;
pub const UFBX_GATE_FIT_COUNT: usize = 6;
pub const UFBX_APERTURE_FORMAT_COUNT: usize = 12;
pub const UFBX_COORDINATE_AXIS_COUNT: usize = 7;
pub const UFBX_NURBS_TOPOLOGY_COUNT: usize = 3;
pub const UFBX_MARKER_TYPE_COUNT: usize = 3;
pub const UFBX_LOD_DISPLAY_COUNT: usize = 3;
pub const UFBX_SKINNING_METHOD_COUNT: usize = 4;
pub const UFBX_CACHE_FILE_FORMAT_COUNT: usize = 3;
pub const UFBX_CACHE_DATA_FORMAT_COUNT: usize = 5;
pub const UFBX_CACHE_DATA_ENCODING_COUNT: usize = 3;
pub const UFBX_CACHE_INTERPRETATION_COUNT: usize = 4;
pub const UFBX_SHADER_TYPE_COUNT: usize = 13;
pub const UFBX_MATERIAL_FBX_MAP_COUNT: usize = 20;
pub const UFBX_MATERIAL_PBR_MAP_COUNT: usize = 56;
pub const UFBX_MATERIAL_FEATURE_COUNT: usize = 23;
pub const UFBX_TEXTURE_TYPE_COUNT: usize = 4;
pub const UFBX_BLEND_MODE_COUNT: usize = 31;
pub const UFBX_WRAP_MODE_COUNT: usize = 2;
pub const UFBX_SHADER_TEXTURE_TYPE_COUNT: usize = 3;
pub const UFBX_INTERPOLATION_COUNT: usize = 4;
pub const UFBX_EXTRAPOLATION_MODE_COUNT: usize = 5;
pub const UFBX_CONSTRAINT_TYPE_COUNT: usize = 7;
pub const UFBX_CONSTRAINT_AIM_UP_TYPE_COUNT: usize = 5;
pub const UFBX_CONSTRAINT_IK_POLE_TYPE_COUNT: usize = 2;
pub const UFBX_EXPORTER_COUNT: usize = 6;
pub const UFBX_FILE_FORMAT_COUNT: usize = 4;
pub const UFBX_WARNING_TYPE_COUNT: usize = 15;
pub const UFBX_THUMBNAIL_FORMAT_COUNT: usize = 3;
pub const UFBX_SPACE_CONVERSION_COUNT: usize = 3;
pub const UFBX_GEOMETRY_TRANSFORM_HANDLING_COUNT: usize = 4;
pub const UFBX_INHERIT_MODE_HANDLING_COUNT: usize = 5;
pub const UFBX_PIVOT_HANDLING_COUNT: usize = 3;
pub const UFBX_TIME_MODE_COUNT: usize = 18;
pub const UFBX_TIME_PROTOCOL_COUNT: usize = 3;
pub const UFBX_SNAP_MODE_COUNT: usize = 4;
pub const UFBX_OPEN_FILE_TYPE_COUNT: usize = 3;
pub const UFBX_ERROR_TYPE_COUNT: usize = 24;
pub const UFBX_INDEX_ERROR_HANDLING_COUNT: usize = 4;
pub const UFBX_UNICODE_ERROR_HANDLING_COUNT: usize = 6;
pub const UFBX_BAKE_STEP_HANDLING_COUNT: usize = 5;

pub type UfbxOpenFileContext = usize;
pub type UfbxThreadPoolContext = usize;

// Callback function-pointer types.

pub type UfbxAllocFn = fn(user: usize, size: usize) -> usize;
pub type UfbxReallocFn = fn(user: usize, old_ptr: usize, old_size: usize, new_size: usize) -> usize;
pub type UfbxFreeFn = fn(user: usize, ptr: usize, size: usize) -> ();
pub type UfbxFreeAllocatorFn = fn(user: usize) -> ();
pub type UfbxReadFn = fn(user: usize, data: &mut [u8], size: usize) -> usize;
pub type UfbxSkipFn = fn(user: usize, size: usize) -> bool;
pub type UfbxSizeFn = fn(user: usize) -> u64;
pub type UfbxCloseFn = fn(user: usize) -> ();
pub type UfbxOpenFileFn = fn(user: usize, stream: Option<&mut UfbxStream>, path: &str, path_len: usize, info: Option<&UfbxOpenFileInfo>) -> bool;
pub type UfbxCloseMemoryFn = fn(user: usize, data: &mut [u8], data_size: usize) -> ();
pub type UfbxProgressFn = fn(user: usize, progress: Option<&UfbxProgress>) -> UfbxProgressResult;
pub type UfbxThreadPoolInitFn = fn(user: usize, ctx: UfbxThreadPoolContext, info: Option<&UfbxThreadPoolInfo>) -> bool;
pub type UfbxThreadPoolRunFn = fn(user: usize, ctx: UfbxThreadPoolContext, group: u32, start_index: u32, count: u32) -> ();
pub type UfbxThreadPoolWaitFn = fn(user: usize, ctx: UfbxThreadPoolContext, group: u32, max_index: u32) -> ();
pub type UfbxThreadPoolFreeFn = fn(user: usize, ctx: UfbxThreadPoolContext) -> ();

// List types: owned vectors (pointer elements are boxed).

pub type UfbxBoolList = Vec<bool>;
pub type UfbxUint32List = Vec<u32>;
pub type UfbxRealList = Vec<UfbxReal>;
pub type UfbxVec2List = Vec<UfbxVec2>;
pub type UfbxVec3List = Vec<UfbxVec3>;
pub type UfbxVec4List = Vec<UfbxVec4>;
pub type UfbxStringList = Vec<UfbxString>;
pub type UfbxInt32List = Vec<i32>;
pub type UfbxInt64List = Vec<i64>;
pub type UfbxFloatList = Vec<f32>;
pub type UfbxDoubleList = Vec<f64>;
pub type UfbxBlobList = Vec<UfbxBlob>;
pub type UfbxDomNodeList = Vec<Box<UfbxDomNode>>;
pub type UfbxDomValueList = Vec<UfbxDomValue>;
pub type UfbxPropList = Vec<UfbxProp>;
pub type UfbxElementList = Vec<Box<UfbxElement>>;
pub type UfbxUnknownList = Vec<Box<UfbxUnknown>>;
pub type UfbxNodeList = Vec<Box<UfbxNode>>;
pub type UfbxMeshList = Vec<Box<UfbxMesh>>;
pub type UfbxLightList = Vec<Box<UfbxLight>>;
pub type UfbxCameraList = Vec<Box<UfbxCamera>>;
pub type UfbxBoneList = Vec<Box<UfbxBone>>;
pub type UfbxEmptyList = Vec<Box<UfbxEmpty>>;
pub type UfbxLineCurveList = Vec<Box<UfbxLineCurve>>;
pub type UfbxNurbsCurveList = Vec<Box<UfbxNurbsCurve>>;
pub type UfbxNurbsSurfaceList = Vec<Box<UfbxNurbsSurface>>;
pub type UfbxNurbsTrimSurfaceList = Vec<Box<UfbxNurbsTrimSurface>>;
pub type UfbxNurbsTrimBoundaryList = Vec<Box<UfbxNurbsTrimBoundary>>;
pub type UfbxProceduralGeometryList = Vec<Box<UfbxProceduralGeometry>>;
pub type UfbxStereoCameraList = Vec<Box<UfbxStereoCamera>>;
pub type UfbxCameraSwitcherList = Vec<Box<UfbxCameraSwitcher>>;
pub type UfbxMarkerList = Vec<Box<UfbxMarker>>;
pub type UfbxLodGroupList = Vec<Box<UfbxLodGroup>>;
pub type UfbxSkinDeformerList = Vec<Box<UfbxSkinDeformer>>;
pub type UfbxSkinClusterList = Vec<Box<UfbxSkinCluster>>;
pub type UfbxBlendDeformerList = Vec<Box<UfbxBlendDeformer>>;
pub type UfbxBlendChannelList = Vec<Box<UfbxBlendChannel>>;
pub type UfbxBlendShapeList = Vec<Box<UfbxBlendShape>>;
pub type UfbxCacheDeformerList = Vec<Box<UfbxCacheDeformer>>;
pub type UfbxCacheFileList = Vec<Box<UfbxCacheFile>>;
pub type UfbxMaterialList = Vec<Box<UfbxMaterial>>;
pub type UfbxTextureList = Vec<Box<UfbxTexture>>;
pub type UfbxVideoList = Vec<Box<UfbxVideo>>;
pub type UfbxShaderList = Vec<Box<UfbxShader>>;
pub type UfbxShaderBindingList = Vec<Box<UfbxShaderBinding>>;
pub type UfbxAnimStackList = Vec<Box<UfbxAnimStack>>;
pub type UfbxAnimLayerList = Vec<Box<UfbxAnimLayer>>;
pub type UfbxAnimValueList = Vec<Box<UfbxAnimValue>>;
pub type UfbxAnimCurveList = Vec<Box<UfbxAnimCurve>>;
pub type UfbxDisplayLayerList = Vec<Box<UfbxDisplayLayer>>;
pub type UfbxSelectionSetList = Vec<Box<UfbxSelectionSet>>;
pub type UfbxSelectionNodeList = Vec<Box<UfbxSelectionNode>>;
pub type UfbxCharacterList = Vec<Box<UfbxCharacter>>;
pub type UfbxConstraintList = Vec<Box<UfbxConstraint>>;
pub type UfbxAudioLayerList = Vec<Box<UfbxAudioLayer>>;
pub type UfbxAudioClipList = Vec<Box<UfbxAudioClip>>;
pub type UfbxPoseList = Vec<Box<UfbxPose>>;
pub type UfbxMetadataObjectList = Vec<Box<UfbxMetadataObject>>;
pub type UfbxConnectionList = Vec<UfbxConnection>;
pub type UfbxUvSetList = Vec<UfbxUvSet>;
pub type UfbxColorSetList = Vec<UfbxColorSet>;
pub type UfbxEdgeList = Vec<UfbxEdge>;
pub type UfbxFaceList = Vec<UfbxFace>;
pub type UfbxMeshPartList = Vec<UfbxMeshPart>;
pub type UfbxFaceGroupList = Vec<UfbxFaceGroup>;
pub type UfbxSubdivisionWeightRangeList = Vec<UfbxSubdivisionWeightRange>;
pub type UfbxSubdivisionWeightList = Vec<UfbxSubdivisionWeight>;
pub type UfbxLineSegmentList = Vec<UfbxLineSegment>;
pub type UfbxLodLevelList = Vec<UfbxLodLevel>;
pub type UfbxSkinVertexList = Vec<UfbxSkinVertex>;
pub type UfbxSkinWeightList = Vec<UfbxSkinWeight>;
pub type UfbxBlendKeyframeList = Vec<UfbxBlendKeyframe>;
pub type UfbxCacheFrameList = Vec<UfbxCacheFrame>;
pub type UfbxCacheChannelList = Vec<UfbxCacheChannel>;
pub type UfbxMaterialTextureList = Vec<UfbxMaterialTexture>;
pub type UfbxTextureLayerList = Vec<UfbxTextureLayer>;
pub type UfbxShaderTextureInputList = Vec<UfbxShaderTextureInput>;
pub type UfbxTextureFileList = Vec<UfbxTextureFile>;
pub type UfbxShaderPropBindingList = Vec<UfbxShaderPropBinding>;
pub type UfbxPropOverrideList = Vec<UfbxPropOverride>;
pub type UfbxTransformOverrideList = Vec<UfbxTransformOverride>;
pub type UfbxAnimPropList = Vec<UfbxAnimProp>;
pub type UfbxKeyframeList = Vec<UfbxKeyframe>;
pub type UfbxConstraintTargetList = Vec<UfbxConstraintTarget>;
pub type UfbxBonePoseList = Vec<UfbxBonePose>;
pub type UfbxNameElementList = Vec<UfbxNameElement>;
pub type UfbxWarningList = Vec<UfbxWarning>;
pub type UfbxBakedVec3List = Vec<UfbxBakedVec3>;
pub type UfbxBakedQuatList = Vec<UfbxBakedQuat>;
pub type UfbxBakedNodeList = Vec<UfbxBakedNode>;
pub type UfbxBakedPropList = Vec<UfbxBakedProp>;
pub type UfbxBakedElementList = Vec<UfbxBakedElement>;
pub type UfbxConstUint32List = Vec<u32>;
pub type UfbxConstRealList = Vec<UfbxReal>;
pub type UfbxConstPropOverrideDescList = Vec<UfbxPropOverrideDesc>;
pub type UfbxConstTransformOverrideList = Vec<UfbxTransformOverride>;

// ---------------------------------------------------------------------------
// Data structures.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct UfbxDomValue {
    pub r#type: UfbxDomValueType,
    pub value_str: UfbxString,
    pub value_blob: UfbxBlob,
    pub value_int: i64,
    pub value_float: f64,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxDomNode {
    pub name: UfbxString,
    pub children: UfbxDomNodeList,
    pub values: UfbxDomValueList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxProp {
    pub name: UfbxString,
    pub _internal_key: u32,
    pub r#type: UfbxPropType,
    pub flags: UfbxPropFlags,
    pub value_str: UfbxString,
    pub value_blob: UfbxBlob,
    pub value_int: i64,
    pub value_real_arr: [UfbxReal; 4],
    pub value_real: UfbxReal,
    pub value_vec2: UfbxVec2,
    pub value_vec3: UfbxVec3,
    pub value_vec4: UfbxVec4,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxProps {
    pub props: UfbxPropList,
    pub num_animated: usize,
    pub defaults: Option<Box<UfbxProps>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxConnection {
    pub src: Option<Box<UfbxElement>>,
    pub dst: Option<Box<UfbxElement>>,
    pub src_prop: UfbxString,
    pub dst_prop: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxElement {
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub r#type: UfbxElementType,
    pub connections_src: UfbxConnectionList,
    pub connections_dst: UfbxConnectionList,
    pub dom_node: Option<Box<UfbxDomNode>>,
    pub scene: Option<Box<UfbxScene>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxUnknown {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub r#type: UfbxString,
    pub super_type: UfbxString,
    pub sub_type: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNode {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub parent: Option<Box<UfbxNode>>,
    pub children: UfbxNodeList,
    pub mesh: Option<Box<UfbxMesh>>,
    pub light: Option<Box<UfbxLight>>,
    pub camera: Option<Box<UfbxCamera>>,
    pub bone: Option<Box<UfbxBone>>,
    pub attrib: Option<Box<UfbxElement>>,
    pub geometry_transform_helper: Option<Box<UfbxNode>>,
    pub scale_helper: Option<Box<UfbxNode>>,
    pub attrib_type: UfbxElementType,
    pub all_attribs: UfbxElementList,
    pub inherit_mode: UfbxInheritMode,
    pub original_inherit_mode: UfbxInheritMode,
    pub local_transform: UfbxTransform,
    pub geometry_transform: UfbxTransform,
    pub inherit_scale: UfbxVec3,
    pub inherit_scale_node: Option<Box<UfbxNode>>,
    pub rotation_order: UfbxRotationOrder,
    pub euler_rotation: UfbxVec3,
    pub node_to_parent: UfbxMatrix,
    pub node_to_world: UfbxMatrix,
    pub geometry_to_node: UfbxMatrix,
    pub geometry_to_world: UfbxMatrix,
    pub unscaled_node_to_world: UfbxMatrix,
    pub adjust_pre_translation: UfbxVec3,
    pub adjust_pre_rotation: UfbxQuat,
    pub adjust_pre_scale: UfbxReal,
    pub adjust_post_rotation: UfbxQuat,
    pub adjust_post_scale: UfbxReal,
    pub adjust_translation_scale: UfbxReal,
    pub adjust_mirror_axis: UfbxMirrorAxis,
    pub materials: UfbxMaterialList,
    pub bind_pose: Option<Box<UfbxPose>>,
    pub visible: bool,
    pub is_root: bool,
    pub has_geometry_transform: bool,
    pub use_rotation_space: bool,
    pub has_adjust_transform: bool,
    pub has_root_adjust_transform: bool,
    pub is_geometry_transform_helper: bool,
    pub is_scale_helper: bool,
    pub is_scale_compensate_parent: bool,
    pub node_depth: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVertexAttrib {
    pub exists: bool,
    pub values: UfbxVoidList,
    pub indices: UfbxUint32List,
    pub value_reals: usize,
    pub unique_per_vertex: bool,
    pub values_w: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVertexReal {
    pub exists: bool,
    pub values: UfbxRealList,
    pub indices: UfbxUint32List,
    pub value_reals: usize,
    pub unique_per_vertex: bool,
    pub values_w: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVertexVec2 {
    pub exists: bool,
    pub values: UfbxVec2List,
    pub indices: UfbxUint32List,
    pub value_reals: usize,
    pub unique_per_vertex: bool,
    pub values_w: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVertexVec3 {
    pub exists: bool,
    pub values: UfbxVec3List,
    pub indices: UfbxUint32List,
    pub value_reals: usize,
    pub unique_per_vertex: bool,
    pub values_w: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVertexVec4 {
    pub exists: bool,
    pub values: UfbxVec4List,
    pub indices: UfbxUint32List,
    pub value_reals: usize,
    pub unique_per_vertex: bool,
    pub values_w: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxUvSet {
    pub name: UfbxString,
    pub index: u32,
    pub vertex_uv: UfbxVertexVec2,
    pub vertex_tangent: UfbxVertexVec3,
    pub vertex_bitangent: UfbxVertexVec3,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxColorSet {
    pub name: UfbxString,
    pub index: u32,
    pub vertex_color: UfbxVertexVec4,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxEdge {
    pub a: u32,
    pub b: u32,
    pub indices: [u32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct UfbxFace {
    pub index_begin: u32,
    pub num_indices: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMeshPart {
    pub index: u32,
    pub num_faces: usize,
    pub num_triangles: usize,
    pub num_empty_faces: usize,
    pub num_point_faces: usize,
    pub num_line_faces: usize,
    pub face_indices: UfbxUint32List,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxFaceGroup {
    pub id: i32,
    pub name: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSubdivisionWeightRange {
    pub weight_begin: u32,
    pub num_weights: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSubdivisionWeight {
    pub weight: UfbxReal,
    pub index: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSubdivisionResult {
    pub result_memory_used: usize,
    pub temp_memory_used: usize,
    pub result_allocs: usize,
    pub temp_allocs: usize,
    pub source_vertex_ranges: UfbxSubdivisionWeightRangeList,
    pub source_vertex_weights: UfbxSubdivisionWeightList,
    pub skin_cluster_ranges: UfbxSubdivisionWeightRangeList,
    pub skin_cluster_weights: UfbxSubdivisionWeightList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMesh {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub num_vertices: usize,
    pub num_indices: usize,
    pub num_faces: usize,
    pub num_triangles: usize,
    pub num_edges: usize,
    pub max_face_triangles: usize,
    pub num_empty_faces: usize,
    pub num_point_faces: usize,
    pub num_line_faces: usize,
    pub faces: UfbxFaceList,
    pub face_smoothing: UfbxBoolList,
    pub face_material: UfbxUint32List,
    pub face_group: UfbxUint32List,
    pub face_hole: UfbxBoolList,
    pub face_smoothing_mask: UfbxUint32List,
    pub edges: UfbxEdgeList,
    pub edge_smoothing: UfbxBoolList,
    pub edge_crease: UfbxRealList,
    pub edge_visibility: UfbxBoolList,
    pub vertex_indices: UfbxUint32List,
    pub vertices: UfbxVec3List,
    pub vertex_first_index: UfbxUint32List,
    pub vertex_position: UfbxVertexVec3,
    pub vertex_normal: UfbxVertexVec3,
    pub vertex_uv: UfbxVertexVec2,
    pub vertex_tangent: UfbxVertexVec3,
    pub vertex_bitangent: UfbxVertexVec3,
    pub vertex_color: UfbxVertexVec4,
    pub vertex_crease: UfbxVertexReal,
    pub uv_sets: UfbxUvSetList,
    pub color_sets: UfbxColorSetList,
    pub materials: UfbxMaterialList,
    pub face_groups: UfbxFaceGroupList,
    pub material_parts: UfbxMeshPartList,
    pub face_group_parts: UfbxMeshPartList,
    pub material_part_usage_order: UfbxUint32List,
    pub skinned_is_local: bool,
    pub skinned_position: UfbxVertexVec3,
    pub skinned_normal: UfbxVertexVec3,
    pub skin_deformers: UfbxSkinDeformerList,
    pub blend_deformers: UfbxBlendDeformerList,
    pub cache_deformers: UfbxCacheDeformerList,
    pub all_deformers: UfbxElementList,
    pub subdivision_preview_levels: u32,
    pub subdivision_render_levels: u32,
    pub subdivision_display_mode: UfbxSubdivisionDisplayMode,
    pub subdivision_boundary: UfbxSubdivisionBoundary,
    pub subdivision_uv_boundary: UfbxSubdivisionBoundary,
    pub reversed_winding: bool,
    pub generated_normals: bool,
    pub subdivision_evaluated: bool,
    pub subdivision_result: Option<Box<UfbxSubdivisionResult>>,
    pub from_tessellated_nurbs: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxLight {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub color: UfbxVec3,
    pub intensity: UfbxReal,
    pub local_direction: UfbxVec3,
    pub r#type: UfbxLightType,
    pub decay: UfbxLightDecay,
    pub area_shape: UfbxLightAreaShape,
    pub inner_angle: UfbxReal,
    pub outer_angle: UfbxReal,
    pub cast_light: bool,
    pub cast_shadows: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCoordinateAxes {
    pub right: UfbxCoordinateAxis,
    pub up: UfbxCoordinateAxis,
    pub front: UfbxCoordinateAxis,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCamera {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub projection_mode: UfbxProjectionMode,
    pub resolution_is_pixels: bool,
    pub resolution: UfbxVec2,
    pub field_of_view_deg: UfbxVec2,
    pub field_of_view_tan: UfbxVec2,
    pub orthographic_extent: UfbxReal,
    pub orthographic_size: UfbxVec2,
    pub projection_plane: UfbxVec2,
    pub aspect_ratio: UfbxReal,
    pub near_plane: UfbxReal,
    pub far_plane: UfbxReal,
    pub projection_axes: UfbxCoordinateAxes,
    pub aspect_mode: UfbxAspectMode,
    pub aperture_mode: UfbxApertureMode,
    pub gate_fit: UfbxGateFit,
    pub aperture_format: UfbxApertureFormat,
    pub focal_length_mm: UfbxReal,
    pub film_size_inch: UfbxVec2,
    pub aperture_size_inch: UfbxVec2,
    pub squeeze_ratio: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBone {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub radius: UfbxReal,
    pub relative_length: UfbxReal,
    pub is_root: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxEmpty {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxLineSegment {
    pub index_begin: u32,
    pub num_indices: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxLineCurve {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub color: UfbxVec3,
    pub control_points: UfbxVec3List,
    pub point_indices: UfbxUint32List,
    pub segments: UfbxLineSegmentList,
    pub from_tessellated_nurbs: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNurbsBasis {
    pub order: u32,
    pub topology: UfbxNurbsTopology,
    pub knot_vector: UfbxRealList,
    pub t_min: UfbxReal,
    pub t_max: UfbxReal,
    pub spans: UfbxRealList,
    pub is_2d: bool,
    pub num_wrap_control_points: usize,
    pub valid: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNurbsCurve {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub basis: UfbxNurbsBasis,
    pub control_points: UfbxVec4List,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNurbsSurface {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub basis_u: UfbxNurbsBasis,
    pub basis_v: UfbxNurbsBasis,
    pub num_control_points_u: usize,
    pub num_control_points_v: usize,
    pub control_points: UfbxVec4List,
    pub span_subdivision_u: u32,
    pub span_subdivision_v: u32,
    pub flip_normals: bool,
    pub material: Option<Box<UfbxMaterial>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNurbsTrimSurface {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNurbsTrimBoundary {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxProceduralGeometry {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxStereoCamera {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub left: Option<Box<UfbxCamera>>,
    pub right: Option<Box<UfbxCamera>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCameraSwitcher {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMarker {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub r#type: UfbxMarkerType,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxLodLevel {
    pub distance: UfbxReal,
    pub display: UfbxLodDisplay,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxLodGroup {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub instances: UfbxNodeList,
    pub relative_distances: bool,
    pub lod_levels: UfbxLodLevelList,
    pub ignore_parent_transform: bool,
    pub use_distance_limit: bool,
    pub distance_limit_min: UfbxReal,
    pub distance_limit_max: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSkinVertex {
    pub weight_begin: u32,
    pub num_weights: u32,
    pub dq_weight: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSkinWeight {
    pub cluster_index: u32,
    pub weight: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSkinDeformer {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub skinning_method: UfbxSkinningMethod,
    pub clusters: UfbxSkinClusterList,
    pub vertices: UfbxSkinVertexList,
    pub weights: UfbxSkinWeightList,
    pub max_weights_per_vertex: usize,
    pub num_dq_weights: usize,
    pub dq_vertices: UfbxUint32List,
    pub dq_weights: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSkinCluster {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub bone_node: Option<Box<UfbxNode>>,
    pub geometry_to_bone: UfbxMatrix,
    pub mesh_node_to_bone: UfbxMatrix,
    pub bind_to_world: UfbxMatrix,
    pub geometry_to_world: UfbxMatrix,
    pub geometry_to_world_transform: UfbxTransform,
    pub num_weights: usize,
    pub vertices: UfbxUint32List,
    pub weights: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBlendDeformer {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub channels: UfbxBlendChannelList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBlendKeyframe {
    pub shape: Option<Box<UfbxBlendShape>>,
    pub target_weight: UfbxReal,
    pub effective_weight: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBlendChannel {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub weight: UfbxReal,
    pub keyframes: UfbxBlendKeyframeList,
    pub target_shape: Option<Box<UfbxBlendShape>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBlendShape {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub num_offsets: usize,
    pub offset_vertices: UfbxUint32List,
    pub position_offsets: UfbxVec3List,
    pub normal_offsets: UfbxVec3List,
    pub offset_weights: UfbxRealList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCacheFrame {
    pub channel: UfbxString,
    pub time: f64,
    pub filename: UfbxString,
    pub file_format: UfbxCacheFileFormat,
    pub mirror_axis: UfbxMirrorAxis,
    pub scale_factor: UfbxReal,
    pub data_format: UfbxCacheDataFormat,
    pub data_encoding: UfbxCacheDataEncoding,
    pub data_offset: u64,
    pub data_count: u32,
    pub data_element_bytes: u32,
    pub data_total_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCacheChannel {
    pub name: UfbxString,
    pub interpretation: UfbxCacheInterpretation,
    pub interpretation_name: UfbxString,
    pub frames: UfbxCacheFrameList,
    pub mirror_axis: UfbxMirrorAxis,
    pub scale_factor: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxGeometryCache {
    pub root_filename: UfbxString,
    pub channels: UfbxCacheChannelList,
    pub frames: UfbxCacheFrameList,
    pub extra_info: UfbxStringList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCacheDeformer {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub channel: UfbxString,
    pub file: Option<Box<UfbxCacheFile>>,
    pub external_cache: Option<Box<UfbxGeometryCache>>,
    pub external_channel: Option<Box<UfbxCacheChannel>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCacheFile {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub filename: UfbxString,
    pub absolute_filename: UfbxString,
    pub relative_filename: UfbxString,
    pub raw_filename: UfbxBlob,
    pub raw_absolute_filename: UfbxBlob,
    pub raw_relative_filename: UfbxBlob,
    pub format: UfbxCacheFileFormat,
    pub external_cache: Option<Box<UfbxGeometryCache>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterialMap {
    pub value_real: UfbxReal,
    pub value_vec2: UfbxVec2,
    pub value_vec3: UfbxVec3,
    pub value_vec4: UfbxVec4,
    pub value_int: i64,
    pub texture: Option<Box<UfbxTexture>>,
    pub has_value: bool,
    pub texture_enabled: bool,
    pub feature_disabled: bool,
    pub value_components: u8,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterialFeatureInfo {
    pub enabled: bool,
    pub is_explicit: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterialTexture {
    pub material_prop: UfbxString,
    pub shader_prop: UfbxString,
    pub texture: Option<Box<UfbxTexture>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterialFbxMaps {
    pub maps: [UfbxMaterialMap; UFBX_MATERIAL_FBX_MAP_COUNT],
    pub diffuse_factor: UfbxMaterialMap,
    pub diffuse_color: UfbxMaterialMap,
    pub specular_factor: UfbxMaterialMap,
    pub specular_color: UfbxMaterialMap,
    pub specular_exponent: UfbxMaterialMap,
    pub reflection_factor: UfbxMaterialMap,
    pub reflection_color: UfbxMaterialMap,
    pub transparency_factor: UfbxMaterialMap,
    pub transparency_color: UfbxMaterialMap,
    pub emission_factor: UfbxMaterialMap,
    pub emission_color: UfbxMaterialMap,
    pub ambient_factor: UfbxMaterialMap,
    pub ambient_color: UfbxMaterialMap,
    pub normal_map: UfbxMaterialMap,
    pub bump: UfbxMaterialMap,
    pub bump_factor: UfbxMaterialMap,
    pub displacement_factor: UfbxMaterialMap,
    pub displacement: UfbxMaterialMap,
    pub vector_displacement_factor: UfbxMaterialMap,
    pub vector_displacement: UfbxMaterialMap,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterialPbrMaps {
    pub maps: [UfbxMaterialMap; UFBX_MATERIAL_PBR_MAP_COUNT],
    pub base_factor: UfbxMaterialMap,
    pub base_color: UfbxMaterialMap,
    pub roughness: UfbxMaterialMap,
    pub metalness: UfbxMaterialMap,
    pub diffuse_roughness: UfbxMaterialMap,
    pub specular_factor: UfbxMaterialMap,
    pub specular_color: UfbxMaterialMap,
    pub specular_ior: UfbxMaterialMap,
    pub specular_anisotropy: UfbxMaterialMap,
    pub specular_rotation: UfbxMaterialMap,
    pub transmission_factor: UfbxMaterialMap,
    pub transmission_color: UfbxMaterialMap,
    pub transmission_depth: UfbxMaterialMap,
    pub transmission_scatter: UfbxMaterialMap,
    pub transmission_scatter_anisotropy: UfbxMaterialMap,
    pub transmission_dispersion: UfbxMaterialMap,
    pub transmission_roughness: UfbxMaterialMap,
    pub transmission_extra_roughness: UfbxMaterialMap,
    pub transmission_priority: UfbxMaterialMap,
    pub transmission_enable_in_aov: UfbxMaterialMap,
    pub subsurface_factor: UfbxMaterialMap,
    pub subsurface_color: UfbxMaterialMap,
    pub subsurface_radius: UfbxMaterialMap,
    pub subsurface_scale: UfbxMaterialMap,
    pub subsurface_anisotropy: UfbxMaterialMap,
    pub subsurface_tint_color: UfbxMaterialMap,
    pub subsurface_type: UfbxMaterialMap,
    pub sheen_factor: UfbxMaterialMap,
    pub sheen_color: UfbxMaterialMap,
    pub sheen_roughness: UfbxMaterialMap,
    pub coat_factor: UfbxMaterialMap,
    pub coat_color: UfbxMaterialMap,
    pub coat_roughness: UfbxMaterialMap,
    pub coat_ior: UfbxMaterialMap,
    pub coat_anisotropy: UfbxMaterialMap,
    pub coat_rotation: UfbxMaterialMap,
    pub coat_normal: UfbxMaterialMap,
    pub coat_affect_base_color: UfbxMaterialMap,
    pub coat_affect_base_roughness: UfbxMaterialMap,
    pub thin_film_factor: UfbxMaterialMap,
    pub thin_film_thickness: UfbxMaterialMap,
    pub thin_film_ior: UfbxMaterialMap,
    pub emission_factor: UfbxMaterialMap,
    pub emission_color: UfbxMaterialMap,
    pub opacity: UfbxMaterialMap,
    pub indirect_diffuse: UfbxMaterialMap,
    pub indirect_specular: UfbxMaterialMap,
    pub normal_map: UfbxMaterialMap,
    pub tangent_map: UfbxMaterialMap,
    pub displacement_map: UfbxMaterialMap,
    pub matte_factor: UfbxMaterialMap,
    pub matte_color: UfbxMaterialMap,
    pub ambient_occlusion: UfbxMaterialMap,
    pub glossiness: UfbxMaterialMap,
    pub coat_glossiness: UfbxMaterialMap,
    pub transmission_glossiness: UfbxMaterialMap,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterialFeatures {
    pub features: [UfbxMaterialFeatureInfo; UFBX_MATERIAL_FEATURE_COUNT],
    pub pbr: UfbxMaterialFeatureInfo,
    pub metalness: UfbxMaterialFeatureInfo,
    pub diffuse: UfbxMaterialFeatureInfo,
    pub specular: UfbxMaterialFeatureInfo,
    pub emission: UfbxMaterialFeatureInfo,
    pub transmission: UfbxMaterialFeatureInfo,
    pub coat: UfbxMaterialFeatureInfo,
    pub sheen: UfbxMaterialFeatureInfo,
    pub opacity: UfbxMaterialFeatureInfo,
    pub ambient_occlusion: UfbxMaterialFeatureInfo,
    pub matte: UfbxMaterialFeatureInfo,
    pub unlit: UfbxMaterialFeatureInfo,
    pub ior: UfbxMaterialFeatureInfo,
    pub diffuse_roughness: UfbxMaterialFeatureInfo,
    pub transmission_roughness: UfbxMaterialFeatureInfo,
    pub thin_walled: UfbxMaterialFeatureInfo,
    pub caustics: UfbxMaterialFeatureInfo,
    pub exit_to_background: UfbxMaterialFeatureInfo,
    pub internal_reflections: UfbxMaterialFeatureInfo,
    pub double_sided: UfbxMaterialFeatureInfo,
    pub roughness_as_glossiness: UfbxMaterialFeatureInfo,
    pub coat_roughness_as_glossiness: UfbxMaterialFeatureInfo,
    pub transmission_roughness_as_glossiness: UfbxMaterialFeatureInfo,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMaterial {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub fbx: UfbxMaterialFbxMaps,
    pub pbr: UfbxMaterialPbrMaps,
    pub features: UfbxMaterialFeatures,
    pub shader_type: UfbxShaderType,
    pub shader: Option<Box<UfbxShader>>,
    pub shading_model_name: UfbxString,
    pub shader_prop_prefix: UfbxString,
    pub textures: UfbxMaterialTextureList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTextureLayer {
    pub texture: Option<Box<UfbxTexture>>,
    pub blend_mode: UfbxBlendMode,
    pub alpha: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxShaderTextureInput {
    pub name: UfbxString,
    pub value_real: UfbxReal,
    pub value_vec2: UfbxVec2,
    pub value_vec3: UfbxVec3,
    pub value_vec4: UfbxVec4,
    pub value_int: i64,
    pub value_str: UfbxString,
    pub value_blob: UfbxBlob,
    pub texture: Option<Box<UfbxTexture>>,
    pub texture_output_index: i64,
    pub texture_enabled: bool,
    pub prop: Option<Box<UfbxProp>>,
    pub texture_prop: Option<Box<UfbxProp>>,
    pub texture_enabled_prop: Option<Box<UfbxProp>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxShaderTexture {
    pub r#type: UfbxShaderTextureType,
    pub shader_name: UfbxString,
    pub shader_type_id: u64,
    pub inputs: UfbxShaderTextureInputList,
    pub shader_source: UfbxString,
    pub raw_shader_source: UfbxBlob,
    pub main_texture: Option<Box<UfbxTexture>>,
    pub main_texture_output_index: i64,
    pub prop_prefix: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTextureFile {
    pub index: u32,
    pub filename: UfbxString,
    pub absolute_filename: UfbxString,
    pub relative_filename: UfbxString,
    pub raw_filename: UfbxBlob,
    pub raw_absolute_filename: UfbxBlob,
    pub raw_relative_filename: UfbxBlob,
    pub content: UfbxBlob,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTexture {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub r#type: UfbxTextureType,
    pub filename: UfbxString,
    pub absolute_filename: UfbxString,
    pub relative_filename: UfbxString,
    pub raw_filename: UfbxBlob,
    pub raw_absolute_filename: UfbxBlob,
    pub raw_relative_filename: UfbxBlob,
    pub content: UfbxBlob,
    pub video: Option<Box<UfbxVideo>>,
    pub file_index: u32,
    pub has_file: bool,
    pub layers: UfbxTextureLayerList,
    pub shader: Option<Box<UfbxShaderTexture>>,
    pub file_textures: UfbxTextureList,
    pub uv_set: UfbxString,
    pub wrap_u: UfbxWrapMode,
    pub wrap_v: UfbxWrapMode,
    pub has_uv_transform: bool,
    pub uv_transform: UfbxTransform,
    pub texture_to_uv: UfbxMatrix,
    pub uv_to_texture: UfbxMatrix,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVideo {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub filename: UfbxString,
    pub absolute_filename: UfbxString,
    pub relative_filename: UfbxString,
    pub raw_filename: UfbxBlob,
    pub raw_absolute_filename: UfbxBlob,
    pub raw_relative_filename: UfbxBlob,
    pub content: UfbxBlob,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxShader {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub r#type: UfbxShaderType,
    pub bindings: UfbxShaderBindingList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxShaderPropBinding {
    pub shader_prop: UfbxString,
    pub material_prop: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxShaderBinding {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub prop_bindings: UfbxShaderPropBindingList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxPropOverride {
    pub element_id: u32,
    pub _internal_key: u32,
    pub prop_name: UfbxString,
    pub value: UfbxVec4,
    pub value_str: UfbxString,
    pub value_int: i64,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTransformOverride {
    pub node_id: u32,
    pub transform: UfbxTransform,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnim {
    pub time_begin: f64,
    pub time_end: f64,
    pub layers: UfbxAnimLayerList,
    pub override_layer_weights: UfbxRealList,
    pub prop_overrides: UfbxPropOverrideList,
    pub transform_overrides: UfbxTransformOverrideList,
    pub ignore_connections: bool,
    pub custom: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnimStack {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub time_begin: f64,
    pub time_end: f64,
    pub layers: UfbxAnimLayerList,
    pub anim: Option<Box<UfbxAnim>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnimProp {
    pub element: Option<Box<UfbxElement>>,
    pub _internal_key: u32,
    pub prop_name: UfbxString,
    pub anim_value: Option<Box<UfbxAnimValue>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnimLayer {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub weight: UfbxReal,
    pub weight_is_animated: bool,
    pub blended: bool,
    pub additive: bool,
    pub compose_rotation: bool,
    pub compose_scale: bool,
    pub anim_values: UfbxAnimValueList,
    pub anim_props: UfbxAnimPropList,
    pub anim: Option<Box<UfbxAnim>>,
    pub _min_element_id: u32,
    pub _max_element_id: u32,
    pub _element_id_bitmask: [u32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnimValue {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub default_value: UfbxVec3,
    pub curves: [Option<Box<UfbxAnimCurve>>; 3],
}

#[derive(Clone, Debug, Default)]
pub struct UfbxExtrapolation {
    pub mode: UfbxExtrapolationMode,
    pub repeat_count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTangent {
    pub dx: f32,
    pub dy: f32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxKeyframe {
    pub time: f64,
    pub value: UfbxReal,
    pub interpolation: UfbxInterpolation,
    pub left: UfbxTangent,
    pub right: UfbxTangent,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnimCurve {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub keyframes: UfbxKeyframeList,
    pub pre_extrapolation: UfbxExtrapolation,
    pub post_extrapolation: UfbxExtrapolation,
    pub min_value: UfbxReal,
    pub max_value: UfbxReal,
    pub min_time: f64,
    pub max_time: f64,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxDisplayLayer {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub nodes: UfbxNodeList,
    pub visible: bool,
    pub frozen: bool,
    pub ui_color: UfbxVec3,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSelectionSet {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub nodes: UfbxSelectionNodeList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSelectionNode {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub target_node: Option<Box<UfbxNode>>,
    pub target_mesh: Option<Box<UfbxMesh>>,
    pub include_node: bool,
    pub vertices: UfbxUint32List,
    pub edges: UfbxUint32List,
    pub faces: UfbxUint32List,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCharacter {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxConstraintTarget {
    pub node: Option<Box<UfbxNode>>,
    pub weight: UfbxReal,
    pub transform: UfbxTransform,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxConstraint {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub r#type: UfbxConstraintType,
    pub type_name: UfbxString,
    pub node: Option<Box<UfbxNode>>,
    pub targets: UfbxConstraintTargetList,
    pub weight: UfbxReal,
    pub active: bool,
    pub constrain_translation: [bool; 3],
    pub constrain_rotation: [bool; 3],
    pub constrain_scale: [bool; 3],
    pub transform_offset: UfbxTransform,
    pub aim_vector: UfbxVec3,
    pub aim_up_type: UfbxConstraintAimUpType,
    pub aim_up_node: Option<Box<UfbxNode>>,
    pub aim_up_vector: UfbxVec3,
    pub ik_effector: Option<Box<UfbxNode>>,
    pub ik_end_node: Option<Box<UfbxNode>>,
    pub ik_pole_vector: UfbxVec3,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAudioLayer {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub clips: UfbxAudioClipList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAudioClip {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub filename: UfbxString,
    pub absolute_filename: UfbxString,
    pub relative_filename: UfbxString,
    pub raw_filename: UfbxBlob,
    pub raw_absolute_filename: UfbxBlob,
    pub raw_relative_filename: UfbxBlob,
    pub content: UfbxBlob,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBonePose {
    pub bone_node: Option<Box<UfbxNode>>,
    pub bone_to_world: UfbxMatrix,
    pub bone_to_parent: UfbxMatrix,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxPose {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
    pub is_bind_pose: bool,
    pub bone_poses: UfbxBonePoseList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMetadataObject {
    pub element: UfbxElement,
    pub name: UfbxString,
    pub props: UfbxProps,
    pub element_id: u32,
    pub typed_id: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxNameElement {
    pub name: UfbxString,
    pub r#type: UfbxElementType,
    pub _internal_key: u32,
    pub element: Option<Box<UfbxElement>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxApplication {
    pub vendor: UfbxString,
    pub name: UfbxString,
    pub version: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxWarning {
    pub r#type: UfbxWarningType,
    pub description: UfbxString,
    pub element_id: u32,
    pub count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxThumbnail {
    pub props: UfbxProps,
    pub width: u32,
    pub height: u32,
    pub format: UfbxThumbnailFormat,
    pub data: UfbxBlob,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxMetadata {
    pub warnings: UfbxWarningList,
    pub ascii: bool,
    pub version: u32,
    pub file_format: UfbxFileFormat,
    pub may_contain_no_index: bool,
    pub may_contain_missing_vertex_position: bool,
    pub may_contain_broken_elements: bool,
    pub is_unsafe: bool,
    pub has_warning: [bool; UFBX_WARNING_TYPE_COUNT],
    pub creator: UfbxString,
    pub big_endian: bool,
    pub filename: UfbxString,
    pub relative_root: UfbxString,
    pub raw_filename: UfbxBlob,
    pub raw_relative_root: UfbxBlob,
    pub exporter: UfbxExporter,
    pub exporter_version: u32,
    pub scene_props: UfbxProps,
    pub original_application: UfbxApplication,
    pub latest_application: UfbxApplication,
    pub thumbnail: UfbxThumbnail,
    pub geometry_ignored: bool,
    pub animation_ignored: bool,
    pub embedded_ignored: bool,
    pub max_face_triangles: usize,
    pub result_memory_used: usize,
    pub temp_memory_used: usize,
    pub result_allocs: usize,
    pub temp_allocs: usize,
    pub element_buffer_size: usize,
    pub num_shader_textures: usize,
    pub bone_prop_size_unit: UfbxReal,
    pub bone_prop_limb_length_relative: bool,
    pub ortho_size_unit: UfbxReal,
    pub ktime_second: i64,
    pub original_file_path: UfbxString,
    pub raw_original_file_path: UfbxBlob,
    pub space_conversion: UfbxSpaceConversion,
    pub geometry_transform_handling: UfbxGeometryTransformHandling,
    pub inherit_mode_handling: UfbxInheritModeHandling,
    pub pivot_handling: UfbxPivotHandling,
    pub handedness_conversion_axis: UfbxMirrorAxis,
    pub root_rotation: UfbxQuat,
    pub root_scale: UfbxReal,
    pub mirror_axis: UfbxMirrorAxis,
    pub geometry_scale: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSceneSettings {
    pub props: UfbxProps,
    pub axes: UfbxCoordinateAxes,
    pub unit_meters: UfbxReal,
    pub frames_per_second: f64,
    pub ambient_color: UfbxVec3,
    pub default_camera: UfbxString,
    pub time_mode: UfbxTimeMode,
    pub time_protocol: UfbxTimeProtocol,
    pub snap_mode: UfbxSnapMode,
    pub original_axis_up: UfbxCoordinateAxis,
    pub original_unit_meters: UfbxReal,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxScene {
    pub metadata: UfbxMetadata,
    pub settings: UfbxSceneSettings,
    pub root_node: Option<Box<UfbxNode>>,
    pub anim: Option<Box<UfbxAnim>>,
    pub unknowns: UfbxUnknownList,
    pub nodes: UfbxNodeList,
    pub meshes: UfbxMeshList,
    pub lights: UfbxLightList,
    pub cameras: UfbxCameraList,
    pub bones: UfbxBoneList,
    pub empties: UfbxEmptyList,
    pub line_curves: UfbxLineCurveList,
    pub nurbs_curves: UfbxNurbsCurveList,
    pub nurbs_surfaces: UfbxNurbsSurfaceList,
    pub nurbs_trim_surfaces: UfbxNurbsTrimSurfaceList,
    pub nurbs_trim_boundaries: UfbxNurbsTrimBoundaryList,
    pub procedural_geometries: UfbxProceduralGeometryList,
    pub stereo_cameras: UfbxStereoCameraList,
    pub camera_switchers: UfbxCameraSwitcherList,
    pub markers: UfbxMarkerList,
    pub lod_groups: UfbxLodGroupList,
    pub skin_deformers: UfbxSkinDeformerList,
    pub skin_clusters: UfbxSkinClusterList,
    pub blend_deformers: UfbxBlendDeformerList,
    pub blend_channels: UfbxBlendChannelList,
    pub blend_shapes: UfbxBlendShapeList,
    pub cache_deformers: UfbxCacheDeformerList,
    pub cache_files: UfbxCacheFileList,
    pub materials: UfbxMaterialList,
    pub textures: UfbxTextureList,
    pub videos: UfbxVideoList,
    pub shaders: UfbxShaderList,
    pub shader_bindings: UfbxShaderBindingList,
    pub anim_stacks: UfbxAnimStackList,
    pub anim_layers: UfbxAnimLayerList,
    pub anim_values: UfbxAnimValueList,
    pub anim_curves: UfbxAnimCurveList,
    pub display_layers: UfbxDisplayLayerList,
    pub selection_sets: UfbxSelectionSetList,
    pub selection_nodes: UfbxSelectionNodeList,
    pub characters: UfbxCharacterList,
    pub constraints: UfbxConstraintList,
    pub audio_layers: UfbxAudioLayerList,
    pub audio_clips: UfbxAudioClipList,
    pub poses: UfbxPoseList,
    pub metadata_objects: UfbxMetadataObjectList,
    pub elements_by_type: [UfbxElementList; UFBX_ELEMENT_TYPE_COUNT],
    pub texture_files: UfbxTextureFileList,
    pub elements: UfbxElementList,
    pub connections_src: UfbxConnectionList,
    pub connections_dst: UfbxConnectionList,
    pub elements_by_name: UfbxNameElementList,
    pub dom_root: Option<Box<UfbxDomNode>>,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCurvePoint {
    pub valid: bool,
    pub position: UfbxVec3,
    pub derivative: UfbxVec3,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSurfacePoint {
    pub valid: bool,
    pub position: UfbxVec3,
    pub derivative_u: UfbxVec3,
    pub derivative_v: UfbxVec3,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTopoEdge {
    pub index: u32,
    pub next: u32,
    pub prev: u32,
    pub twin: u32,
    pub face: u32,
    pub edge: u32,
    pub flags: UfbxTopoFlags,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxVertexStream {
    pub data: usize,
    pub vertex_count: usize,
    pub vertex_size: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAllocator {
    pub alloc_fn: Option<UfbxAllocFn>,
    pub realloc_fn: Option<UfbxReallocFn>,
    pub free_fn: Option<UfbxFreeFn>,
    pub free_allocator_fn: Option<UfbxFreeAllocatorFn>,
    pub user: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAllocatorOpts {
    pub allocator: UfbxAllocator,
    pub memory_limit: usize,
    pub allocation_limit: usize,
    pub huge_threshold: usize,
    pub max_chunk_size: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxStream {
    pub read_fn: Option<UfbxReadFn>,
    pub skip_fn: Option<UfbxSkipFn>,
    pub size_fn: Option<UfbxSizeFn>,
    pub close_fn: Option<UfbxCloseFn>,
    pub user: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxOpenFileInfo {
    pub context: UfbxOpenFileContext,
    pub r#type: UfbxOpenFileType,
    pub original_filename: UfbxBlob,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxOpenFileCb {
    pub r#fn: Option<UfbxOpenFileFn>,
    pub user: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxOpenFileOpts {
    pub _begin_zero: u32,
    pub allocator: UfbxAllocatorOpts,
    pub filename_null_terminated: bool,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxCloseMemoryCb {
    pub r#fn: Option<UfbxCloseMemoryFn>,
    pub user: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxOpenMemoryOpts {
    pub _begin_zero: u32,
    pub allocator: UfbxAllocatorOpts,
    pub no_copy: bool,
    pub close_cb: UfbxCloseMemoryCb,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxErrorFrame {
    pub source_line: u32,
    pub function: UfbxString,
    pub description: UfbxString,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxError {
    pub r#type: UfbxErrorType,
    pub description: UfbxString,
    pub stack_size: u32,
    pub stack: [UfbxErrorFrame; UFBX_ERROR_STACK_MAX_DEPTH],
    pub info_length: usize,
    pub info: [u8; UFBX_ERROR_INFO_LENGTH],
}

#[derive(Clone, Debug, Default)]
pub struct UfbxProgress {
    pub bytes_read: u64,
    pub bytes_total: u64,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxProgressCb {
    pub r#fn: Option<UfbxProgressFn>,
    pub user: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxInflateInput {
    pub total_size: usize,
    pub data: usize,
    pub data_size: usize,
    pub buffer: usize,
    pub buffer_size: usize,
    pub read_fn: Option<UfbxReadFn>,
    pub read_user: usize,
    pub progress_cb: UfbxProgressCb,
    pub progress_interval_hint: u64,
    pub progress_size_before: u64,
    pub progress_size_after: u64,
    pub no_header: bool,
    pub no_checksum: bool,
    pub internal_fast_bits: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxInflateRetain {
    pub initialized: bool,
    pub data: [u64; 1024],
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedVec3 {
    pub time: f64,
    pub value: UfbxVec3,
    pub flags: UfbxBakedKeyFlags,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedQuat {
    pub time: f64,
    pub value: UfbxQuat,
    pub flags: UfbxBakedKeyFlags,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedNode {
    pub typed_id: u32,
    pub element_id: u32,
    pub constant_translation: bool,
    pub constant_rotation: bool,
    pub constant_scale: bool,
    pub translation_keys: UfbxBakedVec3List,
    pub rotation_keys: UfbxBakedQuatList,
    pub scale_keys: UfbxBakedVec3List,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedProp {
    pub name: UfbxString,
    pub constant_value: bool,
    pub keys: UfbxBakedVec3List,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedElement {
    pub element_id: u32,
    pub props: UfbxBakedPropList,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedAnimMetadata {
    pub result_memory_used: usize,
    pub temp_memory_used: usize,
    pub result_allocs: usize,
    pub temp_allocs: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakedAnim {
    pub nodes: UfbxBakedNodeList,
    pub elements: UfbxBakedElementList,
    pub playback_time_begin: f64,
    pub playback_time_end: f64,
    pub playback_duration: f64,
    pub key_time_min: f64,
    pub key_time_max: f64,
    pub metadata: UfbxBakedAnimMetadata,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxThreadPoolInfo {
    pub max_concurrent_tasks: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxThreadPool {
    pub init_fn: Option<UfbxThreadPoolInitFn>,
    pub run_fn: Option<UfbxThreadPoolRunFn>,
    pub wait_fn: Option<UfbxThreadPoolWaitFn>,
    pub free_fn: Option<UfbxThreadPoolFreeFn>,
    pub user: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxThreadOpts {
    pub pool: UfbxThreadPool,
    pub num_tasks: usize,
    pub memory_limit: usize,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxLoadOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub thread_opts: UfbxThreadOpts,
    pub ignore_geometry: bool,
    pub ignore_animation: bool,
    pub ignore_embedded: bool,
    pub ignore_all_content: bool,
    pub evaluate_skinning: bool,
    pub evaluate_caches: bool,
    pub load_external_files: bool,
    pub ignore_missing_external_files: bool,
    pub skip_skin_vertices: bool,
    pub skip_mesh_parts: bool,
    pub clean_skin_weights: bool,
    pub use_blender_pbr_material: bool,
    pub disable_quirks: bool,
    pub strict: bool,
    pub force_single_thread_ascii_parsing: bool,
    pub allow_unsafe: bool,
    pub index_error_handling: UfbxIndexErrorHandling,
    pub connect_broken_elements: bool,
    pub allow_nodes_out_of_root: bool,
    pub allow_missing_vertex_position: bool,
    pub allow_empty_faces: bool,
    pub generate_missing_normals: bool,
    pub open_main_file_with_default: bool,
    pub path_separator: u8,
    pub node_depth_limit: u32,
    pub file_size_estimate: u64,
    pub read_buffer_size: usize,
    pub filename: UfbxString,
    pub raw_filename: UfbxBlob,
    pub progress_cb: UfbxProgressCb,
    pub progress_interval_hint: u64,
    pub open_file_cb: UfbxOpenFileCb,
    pub geometry_transform_handling: UfbxGeometryTransformHandling,
    pub inherit_mode_handling: UfbxInheritModeHandling,
    pub space_conversion: UfbxSpaceConversion,
    pub pivot_handling: UfbxPivotHandling,
    pub pivot_handling_retain_empties: bool,
    pub handedness_conversion_axis: UfbxMirrorAxis,
    pub handedness_conversion_retain_winding: bool,
    pub reverse_winding: bool,
    pub target_axes: UfbxCoordinateAxes,
    pub target_unit_meters: UfbxReal,
    pub target_camera_axes: UfbxCoordinateAxes,
    pub target_light_axes: UfbxCoordinateAxes,
    pub geometry_transform_helper_name: UfbxString,
    pub scale_helper_name: UfbxString,
    pub normalize_normals: bool,
    pub normalize_tangents: bool,
    pub use_root_transform: bool,
    pub root_transform: UfbxTransform,
    pub key_clamp_threshold: f64,
    pub unicode_error_handling: UfbxUnicodeErrorHandling,
    pub retain_vertex_attrib_w: bool,
    pub retain_dom: bool,
    pub file_format: UfbxFileFormat,
    pub file_format_lookahead: usize,
    pub no_format_from_content: bool,
    pub no_format_from_extension: bool,
    pub obj_search_mtl_by_filename: bool,
    pub obj_merge_objects: bool,
    pub obj_merge_groups: bool,
    pub obj_split_groups: bool,
    pub obj_mtl_path: UfbxString,
    pub obj_mtl_data: UfbxBlob,
    pub obj_unit_meters: UfbxReal,
    pub obj_axes: UfbxCoordinateAxes,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxEvaluateOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub evaluate_skinning: bool,
    pub evaluate_caches: bool,
    pub evaluate_flags: u32,
    pub load_external_files: bool,
    pub open_file_cb: UfbxOpenFileCb,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxPropOverrideDesc {
    pub element_id: u32,
    pub prop_name: UfbxString,
    pub value: UfbxVec4,
    pub value_str: UfbxString,
    pub value_int: i64,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxAnimOpts {
    pub _begin_zero: u32,
    pub layer_ids: UfbxConstUint32List,
    pub override_layer_weights: UfbxConstRealList,
    pub prop_overrides: UfbxConstPropOverrideDescList,
    pub transform_overrides: UfbxConstTransformOverrideList,
    pub ignore_connections: bool,
    pub result_allocator: UfbxAllocatorOpts,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxBakeOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub trim_start_time: bool,
    pub resample_rate: f64,
    pub minimum_sample_rate: f64,
    pub maximum_sample_rate: f64,
    pub bake_transform_props: bool,
    pub skip_node_transforms: bool,
    pub no_resample_rotation: bool,
    pub ignore_layer_weight_animation: bool,
    pub max_keyframe_segments: usize,
    pub step_handling: UfbxBakeStepHandling,
    pub step_custom_duration: f64,
    pub step_custom_epsilon: f64,
    pub evaluate_flags: u32,
    pub key_reduction_enabled: bool,
    pub key_reduction_rotation: bool,
    pub key_reduction_threshold: f64,
    pub key_reduction_passes: usize,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTessellateCurveOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub span_subdivision: usize,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxTessellateSurfaceOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub span_subdivision_u: usize,
    pub span_subdivision_v: usize,
    pub skip_mesh_parts: bool,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxSubdivideOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub boundary: UfbxSubdivisionBoundary,
    pub uv_boundary: UfbxSubdivisionBoundary,
    pub ignore_normals: bool,
    pub interpolate_normals: bool,
    pub interpolate_tangents: bool,
    pub evaluate_source_vertices: bool,
    pub max_source_vertices: usize,
    pub evaluate_skin_weights: bool,
    pub max_skin_weights: usize,
    pub skin_deformer_index: usize,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxGeometryCacheOpts {
    pub _begin_zero: u32,
    pub temp_allocator: UfbxAllocatorOpts,
    pub result_allocator: UfbxAllocatorOpts,
    pub open_file_cb: UfbxOpenFileCb,
    pub frames_per_second: f64,
    pub mirror_axis: UfbxMirrorAxis,
    pub use_scale_factor: bool,
    pub scale_factor: UfbxReal,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxGeometryCacheDataOpts {
    pub _begin_zero: u32,
    pub open_file_cb: UfbxOpenFileCb,
    pub additive: bool,
    pub use_weight: bool,
    pub weight: UfbxReal,
    pub ignore_transform: bool,
    pub _end_zero: u32,
}

#[derive(Clone, Debug, Default)]
pub struct UfbxPanic {
    pub did_panic: bool,
    pub message_length: usize,
    pub message: [u8; UFBX_PANIC_MESSAGE_LENGTH],
}


/// Right-handed, Y up: right +X, up +Y, front +Z.
pub const UFBX_AXES_RIGHT_HANDED_Y_UP: UfbxCoordinateAxes = UfbxCoordinateAxes {
    right: UFBX_COORDINATE_AXIS_POSITIVE_X,
    up: UFBX_COORDINATE_AXIS_POSITIVE_Y,
    front: UFBX_COORDINATE_AXIS_POSITIVE_Z,
};
/// Right-handed, Z up: right +X, up +Z, front -Y.
pub const UFBX_AXES_RIGHT_HANDED_Z_UP: UfbxCoordinateAxes = UfbxCoordinateAxes {
    right: UFBX_COORDINATE_AXIS_POSITIVE_X,
    up: UFBX_COORDINATE_AXIS_POSITIVE_Z,
    front: UFBX_COORDINATE_AXIS_NEGATIVE_Y,
};
/// Left-handed, Y up: right +X, up +Y, front -Z.
pub const UFBX_AXES_LEFT_HANDED_Y_UP: UfbxCoordinateAxes = UfbxCoordinateAxes {
    right: UFBX_COORDINATE_AXIS_POSITIVE_X,
    up: UFBX_COORDINATE_AXIS_POSITIVE_Y,
    front: UFBX_COORDINATE_AXIS_NEGATIVE_Z,
};
/// Left-handed, Z up: right +X, up +Z, front +Y.
pub const UFBX_AXES_LEFT_HANDED_Z_UP: UfbxCoordinateAxes = UfbxCoordinateAxes {
    right: UFBX_COORDINATE_AXIS_POSITIVE_X,
    up: UFBX_COORDINATE_AXIS_POSITIVE_Z,
    front: UFBX_COORDINATE_AXIS_POSITIVE_Y,
};


// ---------------------------------------------------------------------------
// Entry points implemented by ufbx.c, declared over the stand-in types.
// Pointer parameters are Option<&T> / Option<&mut T>; pointer returns are
// Option<Box<T>> (the refcounted allocation upstream). `const char*` is
// &str, writable char/void buffers are &mut [u8], opaque user/context
// pointers are usize handles.
// ---------------------------------------------------------------------------
pub trait UfbxApi {

    fn ufbx_load_memory(&self, data: &[u8], data_size: usize, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_load_file(&self, filename: &str, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_load_file_len(&self, filename: &str, filename_len: usize, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_load_stdio(&self, file: usize, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_load_stdio_prefix(&self, file: usize, prefix: &[u8], prefix_size: usize, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_load_stream(&self, stream: Option<&UfbxStream>, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_load_stream_prefix(&self, stream: Option<&UfbxStream>, prefix: &[u8], prefix_size: usize, opts: Option<&UfbxLoadOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_free_scene(&self, scene: Option<&mut UfbxScene>);
    fn ufbx_retain_scene(&self, scene: Option<&mut UfbxScene>);
    fn ufbx_format_error(&self, dst: &mut [u8], dst_size: usize, error: Option<&UfbxError>) -> usize;
    fn ufbx_find_prop_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize) -> Option<Box<UfbxProp>>;
    fn ufbx_find_prop(&self, props: Option<&UfbxProps>, name: &str) -> Option<Box<UfbxProp>>;
    fn ufbx_find_real_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize, def: UfbxReal) -> UfbxReal;
    fn ufbx_find_real(&self, props: Option<&UfbxProps>, name: &str, def: UfbxReal) -> UfbxReal;
    fn ufbx_find_vec3_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize, def: UfbxVec3) -> UfbxVec3;
    fn ufbx_find_vec3(&self, props: Option<&UfbxProps>, name: &str, def: UfbxVec3) -> UfbxVec3;
    fn ufbx_find_int_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize, def: i64) -> i64;
    fn ufbx_find_int(&self, props: Option<&UfbxProps>, name: &str, def: i64) -> i64;
    fn ufbx_find_bool_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize, def: bool) -> bool;
    fn ufbx_find_bool(&self, props: Option<&UfbxProps>, name: &str, def: bool) -> bool;
    fn ufbx_find_string_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize, def: UfbxString) -> UfbxString;
    fn ufbx_find_string(&self, props: Option<&UfbxProps>, name: &str, def: UfbxString) -> UfbxString;
    fn ufbx_find_blob_len(&self, props: Option<&UfbxProps>, name: &str, name_len: usize, def: UfbxBlob) -> UfbxBlob;
    fn ufbx_find_blob(&self, props: Option<&UfbxProps>, name: &str, def: UfbxBlob) -> UfbxBlob;
    fn ufbx_find_prop_concat(&self, props: Option<&UfbxProps>, parts: Option<&UfbxString>, num_parts: usize) -> Option<Box<UfbxProp>>;
    fn ufbx_get_prop_element(&self, element: Option<&UfbxElement>, prop: Option<&UfbxProp>, r#type: UfbxElementType) -> Option<Box<UfbxElement>>;
    fn ufbx_find_prop_element_len(&self, element: Option<&UfbxElement>, name: &str, name_len: usize, r#type: UfbxElementType) -> Option<Box<UfbxElement>>;
    fn ufbx_find_prop_element(&self, element: Option<&UfbxElement>, name: &str, r#type: UfbxElementType) -> Option<Box<UfbxElement>>;
    fn ufbx_find_element_len(&self, scene: Option<&UfbxScene>, r#type: UfbxElementType, name: &str, name_len: usize) -> Option<Box<UfbxElement>>;
    fn ufbx_find_element(&self, scene: Option<&UfbxScene>, r#type: UfbxElementType, name: &str) -> Option<Box<UfbxElement>>;
    fn ufbx_find_node_len(&self, scene: Option<&UfbxScene>, name: &str, name_len: usize) -> Option<Box<UfbxNode>>;
    fn ufbx_find_node(&self, scene: Option<&UfbxScene>, name: &str) -> Option<Box<UfbxNode>>;
    fn ufbx_find_anim_stack_len(&self, scene: Option<&UfbxScene>, name: &str, name_len: usize) -> Option<Box<UfbxAnimStack>>;
    fn ufbx_find_anim_stack(&self, scene: Option<&UfbxScene>, name: &str) -> Option<Box<UfbxAnimStack>>;
    fn ufbx_find_material_len(&self, scene: Option<&UfbxScene>, name: &str, name_len: usize) -> Option<Box<UfbxMaterial>>;
    fn ufbx_find_material(&self, scene: Option<&UfbxScene>, name: &str) -> Option<Box<UfbxMaterial>>;
    fn ufbx_find_anim_prop_len(&self, layer: Option<&UfbxAnimLayer>, element: Option<&UfbxElement>, prop: &str, prop_len: usize) -> Option<Box<UfbxAnimProp>>;
    fn ufbx_find_anim_prop(&self, layer: Option<&UfbxAnimLayer>, element: Option<&UfbxElement>, prop: &str) -> Option<Box<UfbxAnimProp>>;
    fn ufbx_find_anim_props(&self, layer: Option<&UfbxAnimLayer>, element: Option<&UfbxElement>) -> UfbxAnimPropList;
    fn ufbx_get_compatible_matrix_for_normals(&self, node: Option<&UfbxNode>) -> UfbxMatrix;
    fn ufbx_inflate(&self, dst: &mut [u8], dst_size: usize, input: Option<&UfbxInflateInput>, retain: Option<&mut UfbxInflateRetain>) -> isize;
    fn ufbx_default_open_file(&self, user: usize, stream: Option<&mut UfbxStream>, path: &str, path_len: usize, info: Option<&UfbxOpenFileInfo>) -> bool;
    fn ufbx_open_file(&self, stream: Option<&mut UfbxStream>, path: &str, path_len: usize, opts: Option<&UfbxOpenFileOpts>, error: Option<&mut UfbxError>) -> bool;
    fn ufbx_open_file_ctx(&self, stream: Option<&mut UfbxStream>, ctx: UfbxOpenFileContext, path: &str, path_len: usize, opts: Option<&UfbxOpenFileOpts>, error: Option<&mut UfbxError>) -> bool;
    fn ufbx_open_memory(&self, stream: Option<&mut UfbxStream>, data: &[u8], data_size: usize, opts: Option<&UfbxOpenMemoryOpts>, error: Option<&mut UfbxError>) -> bool;
    fn ufbx_open_memory_ctx(&self, stream: Option<&mut UfbxStream>, ctx: UfbxOpenFileContext, data: &[u8], data_size: usize, opts: Option<&UfbxOpenMemoryOpts>, error: Option<&mut UfbxError>) -> bool;
    fn ufbx_evaluate_curve(&self, curve: Option<&UfbxAnimCurve>, time: f64, default_value: UfbxReal) -> UfbxReal;
    fn ufbx_evaluate_curve_flags(&self, curve: Option<&UfbxAnimCurve>, time: f64, default_value: UfbxReal, flags: u32) -> UfbxReal;
    fn ufbx_evaluate_anim_value_real(&self, anim_value: Option<&UfbxAnimValue>, time: f64) -> UfbxReal;
    fn ufbx_evaluate_anim_value_vec3(&self, anim_value: Option<&UfbxAnimValue>, time: f64) -> UfbxVec3;
    fn ufbx_evaluate_anim_value_real_flags(&self, anim_value: Option<&UfbxAnimValue>, time: f64, flags: u32) -> UfbxReal;
    fn ufbx_evaluate_anim_value_vec3_flags(&self, anim_value: Option<&UfbxAnimValue>, time: f64, flags: u32) -> UfbxVec3;
    fn ufbx_evaluate_prop_len(&self, anim: Option<&UfbxAnim>, element: Option<&UfbxElement>, name: &str, name_len: usize, time: f64) -> UfbxProp;
    fn ufbx_evaluate_prop(&self, anim: Option<&UfbxAnim>, element: Option<&UfbxElement>, name: &str, time: f64) -> UfbxProp;
    fn ufbx_evaluate_prop_flags_len(&self, anim: Option<&UfbxAnim>, element: Option<&UfbxElement>, name: &str, name_len: usize, time: f64, flags: u32) -> UfbxProp;
    fn ufbx_evaluate_prop_flags(&self, anim: Option<&UfbxAnim>, element: Option<&UfbxElement>, name: &str, time: f64, flags: u32) -> UfbxProp;
    fn ufbx_evaluate_props(&self, anim: Option<&UfbxAnim>, element: Option<&UfbxElement>, time: f64, buffer: Option<&mut UfbxProp>, buffer_size: usize) -> UfbxProps;
    fn ufbx_evaluate_props_flags(&self, anim: Option<&UfbxAnim>, element: Option<&UfbxElement>, time: f64, buffer: Option<&mut UfbxProp>, buffer_size: usize, flags: u32) -> UfbxProps;
    fn ufbx_evaluate_transform(&self, anim: Option<&UfbxAnim>, node: Option<&UfbxNode>, time: f64) -> UfbxTransform;
    fn ufbx_evaluate_transform_flags(&self, anim: Option<&UfbxAnim>, node: Option<&UfbxNode>, time: f64, flags: u32) -> UfbxTransform;
    fn ufbx_evaluate_blend_weight(&self, anim: Option<&UfbxAnim>, channel: Option<&UfbxBlendChannel>, time: f64) -> UfbxReal;
    fn ufbx_evaluate_blend_weight_flags(&self, anim: Option<&UfbxAnim>, channel: Option<&UfbxBlendChannel>, time: f64, flags: u32) -> UfbxReal;
    fn ufbx_evaluate_scene(&self, scene: Option<&UfbxScene>, anim: Option<&UfbxAnim>, time: f64, opts: Option<&UfbxEvaluateOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxScene>>;
    fn ufbx_create_anim(&self, scene: Option<&UfbxScene>, opts: Option<&UfbxAnimOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxAnim>>;
    fn ufbx_free_anim(&self, anim: Option<&mut UfbxAnim>);
    fn ufbx_retain_anim(&self, anim: Option<&mut UfbxAnim>);
    fn ufbx_bake_anim(&self, scene: Option<&UfbxScene>, anim: Option<&UfbxAnim>, opts: Option<&UfbxBakeOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxBakedAnim>>;
    fn ufbx_retain_baked_anim(&self, bake: Option<&mut UfbxBakedAnim>);
    fn ufbx_free_baked_anim(&self, bake: Option<&mut UfbxBakedAnim>);
    fn ufbx_find_baked_node_by_typed_id(&self, bake: Option<&mut UfbxBakedAnim>, typed_id: u32) -> Option<Box<UfbxBakedNode>>;
    fn ufbx_find_baked_node(&self, bake: Option<&mut UfbxBakedAnim>, node: Option<&mut UfbxNode>) -> Option<Box<UfbxBakedNode>>;
    fn ufbx_find_baked_element_by_element_id(&self, bake: Option<&mut UfbxBakedAnim>, element_id: u32) -> Option<Box<UfbxBakedElement>>;
    fn ufbx_find_baked_element(&self, bake: Option<&mut UfbxBakedAnim>, element: Option<&mut UfbxElement>) -> Option<Box<UfbxBakedElement>>;
    fn ufbx_get_bone_pose(&self, pose: Option<&UfbxPose>, node: Option<&UfbxNode>) -> Option<Box<UfbxBonePose>>;
    fn ufbx_find_prop_texture_len(&self, material: Option<&UfbxMaterial>, name: &str, name_len: usize) -> Option<Box<UfbxTexture>>;
    fn ufbx_find_prop_texture(&self, material: Option<&UfbxMaterial>, name: &str) -> Option<Box<UfbxTexture>>;
    fn ufbx_find_shader_prop_len(&self, shader: Option<&UfbxShader>, name: &str, name_len: usize) -> UfbxString;
    fn ufbx_find_shader_prop(&self, shader: Option<&UfbxShader>, name: &str) -> UfbxString;
    fn ufbx_find_shader_prop_bindings_len(&self, shader: Option<&UfbxShader>, name: &str, name_len: usize) -> UfbxShaderPropBindingList;
    fn ufbx_find_shader_prop_bindings(&self, shader: Option<&UfbxShader>, name: &str) -> UfbxShaderPropBindingList;
    fn ufbx_find_shader_texture_input_len(&self, shader: Option<&UfbxShaderTexture>, name: &str, name_len: usize) -> Option<Box<UfbxShaderTextureInput>>;
    fn ufbx_find_shader_texture_input(&self, shader: Option<&UfbxShaderTexture>, name: &str) -> Option<Box<UfbxShaderTextureInput>>;
    fn ufbx_quat_to_euler(&self, q: UfbxQuat, order: UfbxRotationOrder) -> UfbxVec3;
    fn ufbx_catch_get_skin_vertex_matrix(&self, panic: Option<&mut UfbxPanic>, skin: Option<&UfbxSkinDeformer>, vertex: usize, fallback: Option<&UfbxMatrix>) -> UfbxMatrix;
    fn ufbx_get_blend_shape_offset_index(&self, shape: Option<&UfbxBlendShape>, vertex: usize) -> u32;
    fn ufbx_get_blend_shape_vertex_offset(&self, shape: Option<&UfbxBlendShape>, vertex: usize) -> UfbxVec3;
    fn ufbx_get_blend_vertex_offset(&self, blend: Option<&UfbxBlendDeformer>, vertex: usize) -> UfbxVec3;
    fn ufbx_add_blend_shape_vertex_offsets(&self, shape: Option<&UfbxBlendShape>, vertices: Option<&mut UfbxVec3>, num_vertices: usize, weight: UfbxReal);
    fn ufbx_add_blend_vertex_offsets(&self, blend: Option<&UfbxBlendDeformer>, vertices: Option<&mut UfbxVec3>, num_vertices: usize, weight: UfbxReal);
    fn ufbx_evaluate_nurbs_basis(&self, basis: Option<&UfbxNurbsBasis>, u: UfbxReal, weights: Option<&mut UfbxReal>, num_weights: usize, derivatives: Option<&mut UfbxReal>, num_derivatives: usize) -> usize;
    fn ufbx_evaluate_nurbs_curve(&self, curve: Option<&UfbxNurbsCurve>, u: UfbxReal) -> UfbxCurvePoint;
    fn ufbx_evaluate_nurbs_surface(&self, surface: Option<&UfbxNurbsSurface>, u: UfbxReal, v: UfbxReal) -> UfbxSurfacePoint;
    fn ufbx_tessellate_nurbs_curve(&self, curve: Option<&UfbxNurbsCurve>, opts: Option<&UfbxTessellateCurveOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxLineCurve>>;
    fn ufbx_tessellate_nurbs_surface(&self, surface: Option<&UfbxNurbsSurface>, opts: Option<&UfbxTessellateSurfaceOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxMesh>>;
    fn ufbx_free_line_curve(&self, curve: Option<&mut UfbxLineCurve>);
    fn ufbx_retain_line_curve(&self, curve: Option<&mut UfbxLineCurve>);
    fn ufbx_find_face_index(&self, mesh: Option<&mut UfbxMesh>, index: usize) -> u32;
    fn ufbx_catch_triangulate_face(&self, panic: Option<&mut UfbxPanic>, indices: Option<&mut u32>, num_indices: usize, mesh: Option<&UfbxMesh>, face: UfbxFace) -> u32;
    fn ufbx_triangulate_face(&self, indices: Option<&mut u32>, num_indices: usize, mesh: Option<&UfbxMesh>, face: UfbxFace) -> u32;
    fn ufbx_catch_compute_topology(&self, panic: Option<&mut UfbxPanic>, mesh: Option<&UfbxMesh>, topo: Option<&mut UfbxTopoEdge>, num_topo: usize);
    fn ufbx_compute_topology(&self, mesh: Option<&UfbxMesh>, topo: Option<&mut UfbxTopoEdge>, num_topo: usize);
    fn ufbx_catch_topo_next_vertex_edge(&self, panic: Option<&mut UfbxPanic>, topo: Option<&UfbxTopoEdge>, num_topo: usize, index: u32) -> u32;
    fn ufbx_topo_next_vertex_edge(&self, topo: Option<&UfbxTopoEdge>, num_topo: usize, index: u32) -> u32;
    fn ufbx_catch_topo_prev_vertex_edge(&self, panic: Option<&mut UfbxPanic>, topo: Option<&UfbxTopoEdge>, num_topo: usize, index: u32) -> u32;
    fn ufbx_topo_prev_vertex_edge(&self, topo: Option<&UfbxTopoEdge>, num_topo: usize, index: u32) -> u32;
    fn ufbx_catch_get_weighted_face_normal(&self, panic: Option<&mut UfbxPanic>, positions: Option<&UfbxVertexVec3>, face: UfbxFace) -> UfbxVec3;
    fn ufbx_get_weighted_face_normal(&self, positions: Option<&UfbxVertexVec3>, face: UfbxFace) -> UfbxVec3;
    fn ufbx_catch_generate_normal_mapping(&self, panic: Option<&mut UfbxPanic>, mesh: Option<&UfbxMesh>, topo: Option<&UfbxTopoEdge>, num_topo: usize, normal_indices: Option<&mut u32>, num_normal_indices: usize, assume_smooth: bool) -> usize;
    fn ufbx_generate_normal_mapping(&self, mesh: Option<&UfbxMesh>, topo: Option<&UfbxTopoEdge>, num_topo: usize, normal_indices: Option<&mut u32>, num_normal_indices: usize, assume_smooth: bool) -> usize;
    fn ufbx_catch_compute_normals(&self, panic: Option<&mut UfbxPanic>, mesh: Option<&UfbxMesh>, positions: Option<&UfbxVertexVec3>, normal_indices: Option<&u32>, num_normal_indices: usize, normals: Option<&mut UfbxVec3>, num_normals: usize);
    fn ufbx_compute_normals(&self, mesh: Option<&UfbxMesh>, positions: Option<&UfbxVertexVec3>, normal_indices: Option<&u32>, num_normal_indices: usize, normals: Option<&mut UfbxVec3>, num_normals: usize);
    fn ufbx_subdivide_mesh(&self, mesh: Option<&UfbxMesh>, level: usize, opts: Option<&UfbxSubdivideOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxMesh>>;
    fn ufbx_free_mesh(&self, mesh: Option<&mut UfbxMesh>);
    fn ufbx_retain_mesh(&self, mesh: Option<&mut UfbxMesh>);
    fn ufbx_load_geometry_cache(&self, filename: &str, opts: Option<&UfbxGeometryCacheOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxGeometryCache>>;
    fn ufbx_load_geometry_cache_len(&self, filename: &str, filename_len: usize, opts: Option<&UfbxGeometryCacheOpts>, error: Option<&mut UfbxError>) -> Option<Box<UfbxGeometryCache>>;
    fn ufbx_free_geometry_cache(&self, cache: Option<&mut UfbxGeometryCache>);
    fn ufbx_retain_geometry_cache(&self, cache: Option<&mut UfbxGeometryCache>);
    fn ufbx_read_geometry_cache_real(&self, frame: Option<&UfbxCacheFrame>, data: Option<&mut UfbxReal>, num_data: usize, opts: Option<&UfbxGeometryCacheDataOpts>) -> usize;
    fn ufbx_read_geometry_cache_vec3(&self, frame: Option<&UfbxCacheFrame>, data: Option<&mut UfbxVec3>, num_data: usize, opts: Option<&UfbxGeometryCacheDataOpts>) -> usize;
    fn ufbx_sample_geometry_cache_real(&self, channel: Option<&UfbxCacheChannel>, time: f64, data: Option<&mut UfbxReal>, num_data: usize, opts: Option<&UfbxGeometryCacheDataOpts>) -> usize;
    fn ufbx_sample_geometry_cache_vec3(&self, channel: Option<&UfbxCacheChannel>, time: f64, data: Option<&mut UfbxVec3>, num_data: usize, opts: Option<&UfbxGeometryCacheDataOpts>) -> usize;
    fn ufbx_dom_find_len(&self, parent: Option<&UfbxDomNode>, name: &str, name_len: usize) -> Option<Box<UfbxDomNode>>;
    fn ufbx_dom_find(&self, parent: Option<&UfbxDomNode>, name: &str) -> Option<Box<UfbxDomNode>>;
    fn ufbx_generate_indices(&self, streams: Option<&UfbxVertexStream>, num_streams: usize, indices: Option<&mut u32>, num_indices: usize, allocator: Option<&UfbxAllocatorOpts>, error: Option<&mut UfbxError>) -> usize;
    fn ufbx_thread_pool_run_task(&self, ctx: UfbxThreadPoolContext, index: u32);
    fn ufbx_thread_pool_set_user_ptr(&self, ctx: UfbxThreadPoolContext, user_ptr: usize);
    fn ufbx_thread_pool_get_user_ptr(&self, ctx: UfbxThreadPoolContext) -> usize;
    fn ufbx_catch_get_vertex_real(&self, panic: Option<&mut UfbxPanic>, v: Option<&UfbxVertexReal>, index: usize) -> UfbxReal;
    fn ufbx_catch_get_vertex_vec2(&self, panic: Option<&mut UfbxPanic>, v: Option<&UfbxVertexVec2>, index: usize) -> UfbxVec2;
    fn ufbx_catch_get_vertex_vec3(&self, panic: Option<&mut UfbxPanic>, v: Option<&UfbxVertexVec3>, index: usize) -> UfbxVec3;
    fn ufbx_catch_get_vertex_vec4(&self, panic: Option<&mut UfbxPanic>, v: Option<&UfbxVertexVec4>, index: usize) -> UfbxVec4;
    fn ufbx_catch_get_vertex_w_vec3(&self, panic: Option<&mut UfbxPanic>, v: Option<&UfbxVertexVec3>, index: usize) -> UfbxReal;
    fn ufbx_as_unknown(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxUnknown>>;
    fn ufbx_as_node(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxNode>>;
    fn ufbx_as_mesh(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxMesh>>;
    fn ufbx_as_light(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxLight>>;
    fn ufbx_as_camera(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxCamera>>;
    fn ufbx_as_bone(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxBone>>;
    fn ufbx_as_empty(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxEmpty>>;
    fn ufbx_as_line_curve(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxLineCurve>>;
    fn ufbx_as_nurbs_curve(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxNurbsCurve>>;
    fn ufbx_as_nurbs_surface(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxNurbsSurface>>;
    fn ufbx_as_nurbs_trim_surface(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxNurbsTrimSurface>>;
    fn ufbx_as_nurbs_trim_boundary(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxNurbsTrimBoundary>>;
    fn ufbx_as_procedural_geometry(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxProceduralGeometry>>;
    fn ufbx_as_stereo_camera(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxStereoCamera>>;
    fn ufbx_as_camera_switcher(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxCameraSwitcher>>;
    fn ufbx_as_marker(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxMarker>>;
    fn ufbx_as_lod_group(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxLodGroup>>;
    fn ufbx_as_skin_deformer(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxSkinDeformer>>;
    fn ufbx_as_skin_cluster(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxSkinCluster>>;
    fn ufbx_as_blend_deformer(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxBlendDeformer>>;
    fn ufbx_as_blend_channel(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxBlendChannel>>;
    fn ufbx_as_blend_shape(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxBlendShape>>;
    fn ufbx_as_cache_deformer(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxCacheDeformer>>;
    fn ufbx_as_cache_file(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxCacheFile>>;
    fn ufbx_as_material(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxMaterial>>;
    fn ufbx_as_texture(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxTexture>>;
    fn ufbx_as_video(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxVideo>>;
    fn ufbx_as_shader(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxShader>>;
    fn ufbx_as_shader_binding(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxShaderBinding>>;
    fn ufbx_as_anim_stack(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxAnimStack>>;
    fn ufbx_as_anim_layer(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxAnimLayer>>;
    fn ufbx_as_anim_value(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxAnimValue>>;
    fn ufbx_as_anim_curve(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxAnimCurve>>;
    fn ufbx_as_display_layer(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxDisplayLayer>>;
    fn ufbx_as_selection_set(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxSelectionSet>>;
    fn ufbx_as_selection_node(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxSelectionNode>>;
    fn ufbx_as_character(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxCharacter>>;
    fn ufbx_as_constraint(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxConstraint>>;
    fn ufbx_as_audio_layer(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxAudioLayer>>;
    fn ufbx_as_audio_clip(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxAudioClip>>;
    fn ufbx_as_pose(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxPose>>;
    fn ufbx_as_metadata_object(&self, element: Option<&UfbxElement>) -> Option<Box<UfbxMetadataObject>>;
    fn ufbx_dom_as_int32_list(&self, node: Option<&UfbxDomNode>) -> UfbxInt32List;
    fn ufbx_dom_as_int64_list(&self, node: Option<&UfbxDomNode>) -> UfbxInt64List;
    fn ufbx_dom_as_float_list(&self, node: Option<&UfbxDomNode>) -> UfbxFloatList;
    fn ufbx_dom_as_double_list(&self, node: Option<&UfbxDomNode>) -> UfbxDoubleList;
    fn ufbx_dom_as_real_list(&self, node: Option<&UfbxDomNode>) -> UfbxRealList;
    fn ufbx_dom_as_blob_list(&self, node: Option<&UfbxDomNode>) -> UfbxBlobList;
}


// ---------------------------------------------------------------------------
// Implemented computational helpers (the header's inline functions and the
// pure math/sampling entry points).
// ---------------------------------------------------------------------------

/// The library is thread-safe when each scene is used from one thread at
/// a time with its own allocator; upstream reports `true`.
pub fn ufbx_is_thread_safe() -> bool { true }

pub fn ufbx_vec3_normalize(v: UfbxVec3) -> UfbxVec3 {
    let len = v.length();
    if len > 0.0 { v.scale(1.0 / len) } else { UfbxVec3::ZERO }
}

pub fn ufbx_quat_dot(a: UfbxQuat, b: UfbxQuat) -> UfbxReal {
    a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w
}

/// Hamilton product: applies `b` first, then `a`.
pub fn ufbx_quat_mul(a: UfbxQuat, b: UfbxQuat) -> UfbxQuat {
    UfbxQuat::new(
        a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    )
}

pub fn ufbx_quat_normalize(q: UfbxQuat) -> UfbxQuat {
    let len = ufbx_quat_dot(q, q).sqrt();
    if len > 0.0 {
        UfbxQuat::new(q.x / len, q.y / len, q.z / len, q.w / len)
    } else {
        UfbxQuat::IDENTITY
    }
}

/// Flip `q` into the same hemisphere as `reference` (q and -q are the
/// same rotation; interpolation wants the short way round).
pub fn ufbx_quat_fix_antipodal(q: UfbxQuat, reference: UfbxQuat) -> UfbxQuat {
    if ufbx_quat_dot(q, reference) < 0.0 { q.neg() } else { q }
}

pub fn ufbx_quat_slerp(a: UfbxQuat, b: UfbxQuat, t: UfbxReal) -> UfbxQuat {
    let b = ufbx_quat_fix_antipodal(b, a);
    let dot = ufbx_quat_dot(a, b).clamp(-1.0, 1.0);
    if dot > 0.9995 {
        // Nearly parallel: normalised lerp is accurate enough.
        return ufbx_quat_normalize(UfbxQuat::new(
            a.x + (b.x - a.x) * t,
            a.y + (b.y - a.y) * t,
            a.z + (b.z - a.z) * t,
            a.w + (b.w - a.w) * t,
        ));
    }
    let theta = dot.acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    UfbxQuat::new(
        a.x * wa + b.x * wb,
        a.y * wa + b.y * wb,
        a.z * wa + b.z * wb,
        a.w * wa + b.w * wb,
    )
}

pub fn ufbx_quat_rotate_vec3(q: UfbxQuat, v: UfbxVec3) -> UfbxVec3 {
    let qv = UfbxVec3::new(q.x, q.y, q.z);
    let t = qv.cross(v).scale(2.0);
    v.add(t.scale(q.w)).add(qv.cross(t))
}

fn axis_quat(axis: usize, angle: UfbxReal) -> UfbxQuat {
    let (s, c) = (angle * 0.5).sin_cos();
    match axis {
        0 => UfbxQuat::new(s, 0.0, 0.0, c),
        1 => UfbxQuat::new(0.0, s, 0.0, c),
        _ => UfbxQuat::new(0.0, 0.0, s, c),
    }
}

/// Euler angles (radians) to quaternion. The order names the axes in
/// the order they are *applied*, so `XYZ` composes as Z*Y*X. The
/// spheric order is treated as XYZ (upstream leaves it undefined).
pub fn ufbx_euler_to_quat(v: UfbxVec3, order: UfbxRotationOrder) -> UfbxQuat {
    let axes: [usize; 3] = match order {
        UFBX_ROTATION_ORDER_XZY => [0, 2, 1],
        UFBX_ROTATION_ORDER_YZX => [1, 2, 0],
        UFBX_ROTATION_ORDER_YXZ => [1, 0, 2],
        UFBX_ROTATION_ORDER_ZXY => [2, 0, 1],
        UFBX_ROTATION_ORDER_ZYX => [2, 1, 0],
        _ => [0, 1, 2], // XYZ and SPHERIC
    };
    let angles = [v.x, v.y, v.z];
    let mut q = UfbxQuat::IDENTITY;
    for axis in axes {
        q = ufbx_quat_mul(axis_quat(axis, angles[axis]), q);
    }
    ufbx_quat_normalize(q)
}

/// Matrix product `a * b` (apply `b`, then `a`).
pub fn ufbx_matrix_mul(a: &UfbxMatrix, b: &UfbxMatrix) -> UfbxMatrix {
    let mut cols = [UfbxVec3::ZERO; 4];
    for (i, col) in cols.iter_mut().enumerate() {
        let mut v = ufbx_transform_direction(a, b.cols[i]);
        if i == 3 {
            v = v.add(a.cols[3]);
        }
        *col = v;
    }
    UfbxMatrix { cols }
}

pub fn ufbx_matrix_determinant(m: &UfbxMatrix) -> UfbxReal {
    m.cols[0].dot(m.cols[1].cross(m.cols[2]))
}

/// Inverse affine matrix; a singular basis yields the identity rotation
/// part with negated translation rather than NaNs.
pub fn ufbx_matrix_invert(m: &UfbxMatrix) -> UfbxMatrix {
    let det = ufbx_matrix_determinant(m);
    if det.abs() < 1e-20 {
        return UfbxMatrix { cols: [
            UfbxMatrix::IDENTITY.cols[0],
            UfbxMatrix::IDENTITY.cols[1],
            UfbxMatrix::IDENTITY.cols[2],
            m.cols[3].scale(-1.0),
        ]};
    }
    let inv_det = 1.0 / det;
    // Rows of the inverse are cross products of the original columns.
    let rows = [
        m.cols[1].cross(m.cols[2]).scale(inv_det),
        m.cols[2].cross(m.cols[0]).scale(inv_det),
        m.cols[0].cross(m.cols[1]).scale(inv_det),
    ];
    let mut cols = [UfbxVec3::ZERO; 4];
    for c in 0..3 {
        cols[c] = UfbxVec3::new(rows[0].to_array()[c], rows[1].to_array()[c], rows[2].to_array()[c]);
    }
    cols[3] = UfbxVec3::new(
        -rows[0].dot(m.cols[3]),
        -rows[1].dot(m.cols[3]),
        -rows[2].dot(m.cols[3]),
    );
    UfbxMatrix { cols }
}

/// Matrix for transforming normals: inverse-transpose of the basis.
pub fn ufbx_matrix_for_normals(m: &UfbxMatrix) -> UfbxMatrix {
    let inv = ufbx_matrix_invert(m);
    let mut cols = [UfbxVec3::ZERO; 4];
    for c in 0..3 {
        cols[c] = UfbxVec3::new(inv.get(c, 0), inv.get(c, 1), inv.get(c, 2));
    }
    UfbxMatrix { cols }
}

pub fn ufbx_transform_direction(m: &UfbxMatrix, v: UfbxVec3) -> UfbxVec3 {
    m.cols[0].scale(v.x).add(m.cols[1].scale(v.y)).add(m.cols[2].scale(v.z))
}

pub fn ufbx_transform_position(m: &UfbxMatrix, v: UfbxVec3) -> UfbxVec3 {
    ufbx_transform_direction(m, v).add(m.cols[3])
}

pub fn ufbx_transform_to_matrix(t: &UfbxTransform) -> UfbxMatrix {
    let q = ufbx_quat_normalize(t.rotation);
    let basis = [
        ufbx_quat_rotate_vec3(q, UfbxVec3::new(1.0, 0.0, 0.0)).scale(t.scale.x),
        ufbx_quat_rotate_vec3(q, UfbxVec3::new(0.0, 1.0, 0.0)).scale(t.scale.y),
        ufbx_quat_rotate_vec3(q, UfbxVec3::new(0.0, 0.0, 1.0)).scale(t.scale.z),
    ];
    UfbxMatrix { cols: [basis[0], basis[1], basis[2], t.translation] }
}

/// Decompose a matrix into translation/rotation/scale. A negative
/// determinant is folded into the X scale, as upstream does.
pub fn ufbx_matrix_to_transform(m: &UfbxMatrix) -> UfbxTransform {
    let mut scale = UfbxVec3::new(m.cols[0].length(), m.cols[1].length(), m.cols[2].length());
    if ufbx_matrix_determinant(m) < 0.0 {
        scale.x = -scale.x;
    }
    let basis = [
        if scale.x != 0.0 { m.cols[0].scale(1.0 / scale.x) } else { UfbxVec3::new(1.0, 0.0, 0.0) },
        if scale.y != 0.0 { m.cols[1].scale(1.0 / scale.y) } else { UfbxVec3::new(0.0, 1.0, 0.0) },
        if scale.z != 0.0 { m.cols[2].scale(1.0 / scale.z) } else { UfbxVec3::new(0.0, 0.0, 1.0) },
    ];
    // Rotation matrix (columns = basis) to quaternion, trace method.
    let (m00, m10, m20) = (basis[0].x, basis[0].y, basis[0].z);
    let (m01, m11, m21) = (basis[1].x, basis[1].y, basis[1].z);
    let (m02, m12, m22) = (basis[2].x, basis[2].y, basis[2].z);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        UfbxQuat::new((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s)
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        UfbxQuat::new(0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        UfbxQuat::new((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s)
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        UfbxQuat::new((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s)
    };
    UfbxTransform {
        translation: m.cols[3],
        rotation: ufbx_quat_normalize(q),
        scale,
    }
}

/// Axes are valid when each is a signed principal axis and all three
/// refer to different axes.
pub fn ufbx_coordinate_axes_valid(axes: UfbxCoordinateAxes) -> bool {
    let all = [axes.right, axes.up, axes.front];
    if all.iter().any(|a| *a < UFBX_COORDINATE_AXIS_POSITIVE_X || *a > UFBX_COORDINATE_AXIS_NEGATIVE_Z) {
        return false;
    }
    let axis_of = |a: UfbxCoordinateAxis| a / 2;
    axis_of(axes.right) != axis_of(axes.up)
        && axis_of(axes.right) != axis_of(axes.front)
        && axis_of(axes.up) != axis_of(axes.front)
}

fn baked_segment<T>(keyframes: &[T], time: f64, time_of: impl Fn(&T) -> f64) -> Option<(usize, f64)> {
    if keyframes.is_empty() {
        return None;
    }
    if time <= time_of(&keyframes[0]) {
        return Some((0, 0.0));
    }
    for i in 1..keyframes.len() {
        let (t0, t1) = (time_of(&keyframes[i - 1]), time_of(&keyframes[i]));
        if time <= t1 {
            let f = if t1 > t0 { (time - t0) / (t1 - t0) } else { 0.0 };
            return Some((i - 1, f));
        }
    }
    Some((keyframes.len() - 1, 0.0))
}

/// Sample baked vec3 keyframes with linear interpolation, clamped at
/// the ends.
pub fn ufbx_evaluate_baked_vec3(keyframes: &UfbxBakedVec3List, time: f64) -> UfbxVec3 {
    match baked_segment(keyframes, time, |k| k.time) {
        None => UfbxVec3::ZERO,
        Some((i, f)) => {
            let a = keyframes[i].value;
            if f == 0.0 || i + 1 >= keyframes.len() {
                a
            } else {
                a.lerp(keyframes[i + 1].value, f)
            }
        }
    }
}

/// Sample baked quaternion keyframes with slerp, clamped at the ends.
pub fn ufbx_evaluate_baked_quat(keyframes: &UfbxBakedQuatList, time: f64) -> UfbxQuat {
    match baked_segment(keyframes, time, |k| k.time) {
        None => UfbxQuat::IDENTITY,
        Some((i, f)) => {
            let a = keyframes[i].value;
            if f == 0.0 || i + 1 >= keyframes.len() {
                a
            } else {
                ufbx_quat_slerp(a, keyframes[i + 1].value, f)
            }
        }
    }
}

/// Indexed vertex-attribute access (the header's inline getters).
/// Out-of-range indices yield the zero value instead of asserting.
pub fn ufbx_get_vertex_real(v: &UfbxVertexReal, index: usize) -> UfbxReal {
    v.indices.get(index)
        .and_then(|i| v.values.get(*i as usize))
        .copied()
        .unwrap_or(0.0)
}
pub fn ufbx_get_vertex_vec2(v: &UfbxVertexVec2, index: usize) -> UfbxVec2 {
    v.indices.get(index)
        .and_then(|i| v.values.get(*i as usize))
        .copied()
        .unwrap_or(UfbxVec2::ZERO)
}
pub fn ufbx_get_vertex_vec3(v: &UfbxVertexVec3, index: usize) -> UfbxVec3 {
    v.indices.get(index)
        .and_then(|i| v.values.get(*i as usize))
        .copied()
        .unwrap_or(UfbxVec3::ZERO)
}
pub fn ufbx_get_vertex_vec4(v: &UfbxVertexVec4, index: usize) -> UfbxVec4 {
    v.indices.get(index)
        .and_then(|i| v.values.get(*i as usize))
        .copied()
        .unwrap_or(UfbxVec4::ZERO)
}
/// The optional W component of a vec3 attribute; 0 when absent.
pub fn ufbx_get_vertex_w_vec3(v: &UfbxVertexVec3, index: usize) -> UfbxReal {
    if v.values_w.is_empty() {
        return 0.0;
    }
    v.indices.get(index)
        .and_then(|i| v.values_w.get(*i as usize))
        .copied()
        .unwrap_or(0.0)
}

/// Weighted skinning matrix for one vertex: the weight-blended sum of
/// cluster `geometry_to_world` matrices, or `fallback` (identity when
/// `None`) for unweighted/out-of-range vertices. Dual-quaternion
/// skinning data, when present, is not blended here.
pub fn ufbx_get_skin_vertex_matrix(
    skin: &UfbxSkinDeformer,
    vertex: usize,
    fallback: Option<&UfbxMatrix>,
) -> UfbxMatrix {
    let fallback = fallback.copied().unwrap_or(UfbxMatrix::IDENTITY);
    let Some(sv) = skin.vertices.get(vertex) else { return fallback };
    if sv.num_weights == 0 {
        return fallback;
    }
    let mut cols = [UfbxVec3::ZERO; 4];
    let mut total = 0.0;
    for w in skin.weights.iter().skip(sv.weight_begin as usize).take(sv.num_weights as usize) {
        if let Some(cluster) = skin.clusters.get(w.cluster_index as usize) {
            for c in 0..4 {
                cols[c] = cols[c].add(cluster.geometry_to_world.cols[c].scale(w.weight));
            }
            total += w.weight;
        }
    }
    if total == 0.0 {
        fallback
    } else {
        UfbxMatrix { cols }
    }
}

impl UfbxProps {
    /// Find a property by name, searching the defaults chain like
    /// `ufbx_find_prop` does.
    pub fn find(&self, name: &str) -> Option<&UfbxProp> {
        self.props.iter().find(|p| p.name.as_str() == name)
            .or_else(|| self.defaults.as_deref().and_then(|d| d.find(name)))
    }
    pub fn find_real(&self, name: &str, def: UfbxReal) -> UfbxReal {
        self.find(name).map(|p| p.value_real).unwrap_or(def)
    }
    pub fn find_vec3(&self, name: &str, def: UfbxVec3) -> UfbxVec3 {
        self.find(name).map(|p| p.value_vec3).unwrap_or(def)
    }
    pub fn find_int(&self, name: &str, def: i64) -> i64 {
        self.find(name).map(|p| p.value_int).unwrap_or(def)
    }
    pub fn find_bool(&self, name: &str, def: bool) -> bool {
        self.find(name).map(|p| p.value_int != 0).unwrap_or(def)
    }
    pub fn find_string<'a>(&'a self, name: &str, def: &'a UfbxString) -> &'a UfbxString {
        self.find(name).map(|p| &p.value_str).unwrap_or(def)
    }
}

impl UfbxDomNode {
    /// Find a child node by name (`ufbx_dom_find`).
    pub fn find(&self, name: &str) -> Option<&UfbxDomNode> {
        self.children.iter().find(|c| c.name.as_str() == name)
    }
}

/// Whether a DOM node holds an array value.
pub fn ufbx_dom_is_array(node: &UfbxDomNode) -> bool {
    node.values.iter().any(|v| {
        matches!(
            v.r#type,
            UFBX_DOM_VALUE_ARRAY_I32
                | UFBX_DOM_VALUE_ARRAY_I64
                | UFBX_DOM_VALUE_ARRAY_F32
                | UFBX_DOM_VALUE_ARRAY_F64
                | UFBX_DOM_VALUE_ARRAY_BLOB
                | UFBX_DOM_VALUE_ARRAY_IGNORED
        )
    })
}

/// Number of values in a DOM node (array length for array nodes in this
/// owned representation).
pub fn ufbx_dom_array_size(node: &UfbxDomNode) -> usize {
    node.values.len()
}

impl UfbxElement {
    /// Type-tag test behind the `ufbx_as_*` cast helpers.
    pub fn is_type(&self, ty: UfbxElementType) -> bool {
        self.r#type == ty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_and_constants() {
        assert_eq!(UFBX_HEADER_VERSION, 24_000);
        assert_eq!(ufbx_version_major(UFBX_VERSION), 0);
        assert_eq!(ufbx_version_minor(UFBX_VERSION), 24);
        assert_eq!(UFBX_NO_INDEX, u32::MAX);
        assert_eq!(UFBX_ELEMENT_UNKNOWN, 0);
        assert_eq!(UFBX_ELEMENT_TYPE_FIRST_ATTRIB, UFBX_ELEMENT_MESH);
        assert!(UFBX_ELEMENT_TYPE_COUNT > UFBX_ELEMENT_METADATA_OBJECT as usize);
        assert_eq!(UFBX_PROP_FLAG_ANIMATABLE, 0x1);
        assert_eq!(UFBX_PROP_FLAG_VALUE_BLOB, 0x400_0000);
    }

    #[test]
    fn quat_and_matrix_math() {
        let q = ufbx_euler_to_quat(UfbxVec3::new(0.0, 0.0, std::f64::consts::FRAC_PI_2), UFBX_ROTATION_ORDER_XYZ);
        let v = ufbx_quat_rotate_vec3(q, UfbxVec3::new(1.0, 0.0, 0.0));
        assert!(v.x.abs() < 1e-12 && (v.y - 1.0).abs() < 1e-12);
        let m = ufbx_transform_to_matrix(&UfbxTransform {
            translation: UfbxVec3::new(1.0, 2.0, 3.0),
            rotation: q,
            scale: UfbxVec3::new(2.0, 2.0, 2.0),
        });
        let back = ufbx_matrix_to_transform(&m);
        assert!((back.translation.x - 1.0).abs() < 1e-12);
        assert!((back.scale.x - 2.0).abs() < 1e-12);
        assert!(ufbx_quat_dot(back.rotation, q).abs() > 0.999_999);
        let inv = ufbx_matrix_mul(&m, &ufbx_matrix_invert(&m));
        for c in 0..3 {
            assert!((inv.cols[c].length() - 1.0).abs() < 1e-9);
        }
        assert!(inv.cols[3].length() < 1e-9);
    }

    #[test]
    fn axes_and_baked_sampling() {
        assert!(ufbx_coordinate_axes_valid(UFBX_AXES_RIGHT_HANDED_Y_UP));
        assert!(ufbx_coordinate_axes_valid(UFBX_AXES_LEFT_HANDED_Z_UP));
        assert!(!ufbx_coordinate_axes_valid(UfbxCoordinateAxes {
            right: UFBX_COORDINATE_AXIS_POSITIVE_X,
            up: UFBX_COORDINATE_AXIS_NEGATIVE_X,
            front: UFBX_COORDINATE_AXIS_POSITIVE_Z,
        }));
        let keys = vec![
            UfbxBakedVec3 { time: 0.0, value: UfbxVec3::ZERO, flags: 0 },
            UfbxBakedVec3 { time: 2.0, value: UfbxVec3::new(2.0, 4.0, 6.0), flags: 0 },
        ];
        assert_eq!(ufbx_evaluate_baked_vec3(&keys, 1.0), UfbxVec3::new(1.0, 2.0, 3.0));
        assert_eq!(ufbx_evaluate_baked_vec3(&keys, 99.0), UfbxVec3::new(2.0, 4.0, 6.0));
    }

    #[test]
    fn prop_lookup_searches_defaults() {
        let mut defaults = UfbxProps::default();
        let mut prop = UfbxProp::default();
        prop.name = UfbxString::new("Visibility");
        prop.value_real = 0.5;
        defaults.props.push(prop);
        let props = UfbxProps { props: Vec::new(), num_animated: 0, defaults: Some(Box::new(defaults)) };
        assert_eq!(props.find_real("Visibility", 1.0), 0.5);
        assert_eq!(props.find_real("Missing", 1.0), 1.0);
    }
}

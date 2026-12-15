// Rust port of `source/blender/makesdna/DNA_anim_enums.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_anim_enums.h";
pub const ORIGINAL_LINES: usize = 597;
pub const STATUS: &str = "written";


pub const MAX_DRIVER_TARGETS: i32 = 8;
pub const DVAR_ALL_INVALID_FLAGS: i32 = 510;
pub const FCURVE_ACTIVE_KEYFRAME_NONE: i32 = -1;
pub const SELECT: i32 = 1;

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFModifier_Types {
    FMODIFIER_TYPE_NULL = 0,
    FMODIFIER_TYPE_GENERATOR = 1,
    FMODIFIER_TYPE_FN_GENERATOR = 2,
    FMODIFIER_TYPE_ENVELOPE = 3,
    FMODIFIER_TYPE_CYCLES = 4,
    FMODIFIER_TYPE_NOISE = 5,
    FMODIFIER_TYPE_FILTER = 6,
    FMODIFIER_TYPE_PYTHON = 7,
    FMODIFIER_TYPE_LIMITS = 8,
    FMODIFIER_TYPE_STEPPED = 9,
    FMODIFIER_TYPE_SMOOTH = 10,
    FMODIFIER_NUM_TYPES = 11,
}
impl Default for eFModifier_Types { fn default() -> Self { Self::FMODIFIER_TYPE_NULL } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFModifier_Flags(pub i16);
impl eFModifier_Flags {
    pub const FMODIFIER_FLAG_DISABLED: Self = Self(1);
    pub const FMODIFIER_FLAG_EXPANDED: Self = Self(2);
    pub const FMODIFIER_FLAG_ACTIVE: Self = Self(4);
    pub const FMODIFIER_FLAG_MUTED: Self = Self(8);
    pub const FMODIFIER_FLAG_RANGERESTRICT: Self = Self(16);
    pub const FMODIFIER_FLAG_USEINFLUENCE: Self = Self(32);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFModifier_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFModifier_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFModifier_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFModifier_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFModifier_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFModifier_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Generator_Modes {
    FCM_GENERATOR_POLYNOMIAL = 0,
    FCM_GENERATOR_POLYNOMIAL_FACTORISED = 1,
}
impl Default for eFMod_Generator_Modes { fn default() -> Self { Self::FCM_GENERATOR_POLYNOMIAL } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Generator_Flags {
    FCM_GENERATOR_ADDITIVE = 1,
}
impl Default for eFMod_Generator_Flags { fn default() -> Self { Self::FCM_GENERATOR_ADDITIVE } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Generator_Functions {
    FCM_GENERATOR_FN_SIN = 0,
    FCM_GENERATOR_FN_COS = 1,
    FCM_GENERATOR_FN_TAN = 2,
    FCM_GENERATOR_FN_SQRT = 3,
    FCM_GENERATOR_FN_LN = 4,
    FCM_GENERATOR_FN_SINC = 5,
}
impl Default for eFMod_Generator_Functions { fn default() -> Self { Self::FCM_GENERATOR_FN_SIN } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFMod_Cycling_Modes {
    FCM_EXTRAPOLATE_NONE = 0,
    FCM_EXTRAPOLATE_CYCLIC = 1,
    FCM_EXTRAPOLATE_CYCLIC_OFFSET = 2,
    FCM_EXTRAPOLATE_MIRROR = 3,
}
impl Default for eFMod_Cycling_Modes { fn default() -> Self { Self::FCM_EXTRAPOLATE_NONE } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Limit_Flags {
    FCM_LIMIT_XMIN = 1,
    FCM_LIMIT_XMAX = 2,
    FCM_LIMIT_YMIN = 4,
    FCM_LIMIT_YMAX = 8,
}
impl Default for eFMod_Limit_Flags { fn default() -> Self { Self::FCM_LIMIT_XMIN } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFMod_Noise_Modifications {
    FCM_NOISE_MODIF_REPLACE = 0,
    FCM_NOISE_MODIF_ADD = 1,
    FCM_NOISE_MODIF_SUBTRACT = 2,
    FCM_NOISE_MODIF_MULTIPLY = 3,
}
impl Default for eFMod_Noise_Modifications { fn default() -> Self { Self::FCM_NOISE_MODIF_REPLACE } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFMod_Stepped_Flags {
    FCM_STEPPED_NO_BEFORE = 1,
    FCM_STEPPED_NO_AFTER = 2,
}
impl Default for eFMod_Stepped_Flags { fn default() -> Self { Self::FCM_STEPPED_NO_BEFORE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eDriverTarget_Options {
    DTAR_OPTION_USE_FALLBACK = 1,
}
impl Default for eDriverTarget_Options { fn default() -> Self { Self::DTAR_OPTION_USE_FALLBACK } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDriverTarget_Flag(pub i16);
impl eDriverTarget_Flag {
    pub const DTAR_FLAG_STRUCT_REF: Self = Self(1);
    pub const DTAR_FLAG_ID_OB_ONLY: Self = Self(2);
    pub const DTAR_FLAG_LOCALSPACE: Self = Self(4);
    pub const DTAR_FLAG_LOCAL_CONSTS: Self = Self(8);
    pub const DTAR_FLAG_INVALID: Self = Self(16);
    pub const DTAR_FLAG_FALLBACK_USED: Self = Self(32);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDriverTarget_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDriverTarget_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDriverTarget_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDriverTarget_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDriverTarget_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDriverTarget_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eDriverTarget_TransformChannels {
    DTAR_TRANSCHAN_LOCX = 0,
    DTAR_TRANSCHAN_LOCY = 1,
    DTAR_TRANSCHAN_LOCZ = 2,
    DTAR_TRANSCHAN_ROTX = 3,
    DTAR_TRANSCHAN_ROTY = 4,
    DTAR_TRANSCHAN_ROTZ = 5,
    DTAR_TRANSCHAN_SCALEX = 6,
    DTAR_TRANSCHAN_SCALEY = 7,
    DTAR_TRANSCHAN_SCALEZ = 8,
    DTAR_TRANSCHAN_SCALE_AVG = 9,
    DTAR_TRANSCHAN_ROTW = 10,
    MAX_DTAR_TRANSCHAN_TYPES = 11,
}
impl Default for eDriverTarget_TransformChannels { fn default() -> Self { Self::DTAR_TRANSCHAN_LOCX } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eDriverTarget_RotationMode {
    DTAR_ROTMODE_AUTO = 0,
    DTAR_ROTMODE_EULER_XYZ = 1,
    DTAR_ROTMODE_EULER_XZY = 2,
    DTAR_ROTMODE_EULER_YXZ = 3,
    DTAR_ROTMODE_EULER_YZX = 4,
    DTAR_ROTMODE_EULER_ZXY = 5,
    DTAR_ROTMODE_EULER_ZYX = 6,
    DTAR_ROTMODE_QUATERNION = 7,
    DTAR_ROTMODE_SWING_TWIST_X = 8,
    DTAR_ROTMODE_SWING_TWIST_Y = 9,
    DTAR_ROTMODE_SWING_TWIST_Z = 10,
}
impl eDriverTarget_RotationMode {
    // Upstream alias enumerators: EULER_MIN = EULER_XYZ, EULER_MAX = EULER_ZYX.
    pub const DTAR_ROTMODE_EULER_MIN: Self = Self::DTAR_ROTMODE_EULER_XYZ;
    pub const DTAR_ROTMODE_EULER_MAX: Self = Self::DTAR_ROTMODE_EULER_ZYX;
}
impl Default for eDriverTarget_RotationMode { fn default() -> Self { Self::DTAR_ROTMODE_AUTO } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eDriverTarget_ContextProperty {
    DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE = 0,
    DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER = 1,
}
impl Default for eDriverTarget_ContextProperty { fn default() -> Self { Self::DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eDriverVar_Types {
    DVAR_TYPE_SINGLE_PROP = 0,
    DVAR_TYPE_ROT_DIFF = 1,
    DVAR_TYPE_LOC_DIFF = 2,
    DVAR_TYPE_TRANSFORM_CHAN = 3,
    DVAR_TYPE_CONTEXT_PROP = 4,
    MAX_DVAR_TYPES = 5,
}
impl Default for eDriverVar_Types { fn default() -> Self { Self::DVAR_TYPE_SINGLE_PROP } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDriverVar_Flags(pub i16);
impl eDriverVar_Flags {
    pub const DVAR_FLAG_ERROR: Self = Self(1);
    pub const DVAR_FLAG_INVALID_NAME: Self = Self(2);
    pub const DVAR_FLAG_INVALID_START_NUM: Self = Self(4);
    pub const DVAR_FLAG_INVALID_START_CHAR: Self = Self(8);
    pub const DVAR_FLAG_INVALID_HAS_SPACE: Self = Self(16);
    pub const DVAR_FLAG_INVALID_HAS_DOT: Self = Self(32);
    pub const DVAR_FLAG_INVALID_HAS_SPECIAL: Self = Self(64);
    pub const DVAR_FLAG_INVALID_PY_KEYWORD: Self = Self(128);
    pub const DVAR_FLAG_INVALID_EMPTY: Self = Self(256);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDriverVar_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDriverVar_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDriverVar_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDriverVar_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDriverVar_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDriverVar_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eDriver_Types {
    DRIVER_TYPE_AVERAGE = 0,
    DRIVER_TYPE_PYTHON = 1,
    DRIVER_TYPE_SUM = 2,
    DRIVER_TYPE_MIN = 3,
    DRIVER_TYPE_MAX = 4,
}
impl Default for eDriver_Types { fn default() -> Self { Self::DRIVER_TYPE_AVERAGE } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eDriver_Flags(pub i32);
impl eDriver_Flags {
    pub const DRIVER_FLAG_INVALID: Self = Self(1);
    pub const DRIVER_FLAG_DEPRECATED: Self = Self(2);
    pub const DRIVER_FLAG_RECOMPILE: Self = Self(8);
    pub const DRIVER_FLAG_RENAMEVAR: Self = Self(16);
    pub const DRIVER_FLAG_PYTHON_BLOCKED: Self = Self(32);
    pub const DRIVER_FLAG_USE_SELF: Self = Self(64);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDriver_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDriver_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDriver_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eDriver_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eDriver_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eDriver_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eFCurve_Flags(pub i16);
impl eFCurve_Flags {
    pub const FCURVE_VISIBLE: Self = Self(1);
    pub const FCURVE_SELECTED: Self = Self(2);
    pub const FCURVE_ACTIVE: Self = Self(4);
    pub const FCURVE_PROTECTED: Self = Self(8);
    pub const FCURVE_MUTED: Self = Self(16);
    pub const FCURVE_AUTO_HANDLES: Self = Self(32);
    pub const FCURVE_MOD_OFF: Self = Self(64);
    pub const FCURVE_DISABLED: Self = Self(1024);
    pub const FCURVE_INT_VALUES: Self = Self(2048);
    pub const FCURVE_DISCRETE_VALUES: Self = Self(4096);
    pub const FCURVE_TAGGED: Self = Self(4097);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFCurve_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFCurve_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFCurve_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eFCurve_Flags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eFCurve_Flags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eFCurve_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eFCurve_Extend {
    FCURVE_EXTRAPOLATE_CONSTANT = 0,
    FCURVE_EXTRAPOLATE_LINEAR = 1,
}
impl Default for eFCurve_Extend { fn default() -> Self { Self::FCURVE_EXTRAPOLATE_CONSTANT } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eFCurve_Coloring {
    FCURVE_COLOR_AUTO_RAINBOW = 0,
    FCURVE_COLOR_AUTO_RGB = 1,
    FCURVE_COLOR_AUTO_YRGB = 3,
    FCURVE_COLOR_CUSTOM = 2,
}
impl Default for eFCurve_Coloring { fn default() -> Self { Self::FCURVE_COLOR_AUTO_RAINBOW } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eFCurve_Smoothing {
    FCURVE_SMOOTH_NONE = 0,
    FCURVE_SMOOTH_CONT_ACCEL = 1,
}
impl Default for eFCurve_Smoothing { fn default() -> Self { Self::FCURVE_SMOOTH_NONE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNlaStrip_Blend_Mode {
    NLASTRIP_MODE_REPLACE = 0,
    NLASTRIP_MODE_ADD = 1,
    NLASTRIP_MODE_SUBTRACT = 2,
    NLASTRIP_MODE_MULTIPLY = 3,
    NLASTRIP_MODE_COMBINE = 4,
}
impl Default for eNlaStrip_Blend_Mode { fn default() -> Self { Self::NLASTRIP_MODE_REPLACE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNlaStrip_Extrapolate_Mode {
    NLASTRIP_EXTEND_HOLD = 0,
    NLASTRIP_EXTEND_HOLD_FORWARD = 1,
    NLASTRIP_EXTEND_NOTHING = 2,
}
impl Default for eNlaStrip_Extrapolate_Mode { fn default() -> Self { Self::NLASTRIP_EXTEND_HOLD } }

/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eNlaStrip_Flag(pub u32);
impl eNlaStrip_Flag {
    pub const NLASTRIP_FLAG_ACTIVE: Self = Self(1);
    pub const NLASTRIP_FLAG_SELECT: Self = Self(2);
    pub const NLASTRIP_FLAG_TWEAKUSER: Self = Self(16);
    pub const NLASTRIP_FLAG_USR_INFLUENCE: Self = Self(32);
    pub const NLASTRIP_FLAG_USR_TIME: Self = Self(64);
    pub const NLASTRIP_FLAG_USR_TIME_CYCLIC: Self = Self(128);
    pub const NLASTRIP_FLAG_SYNC_LENGTH: Self = Self(512);
    pub const NLASTRIP_FLAG_AUTO_BLENDS: Self = Self(1024);
    pub const NLASTRIP_FLAG_REVERSE: Self = Self(2048);
    pub const NLASTRIP_FLAG_MUTED: Self = Self(4096);
    pub const NLASTRIP_FLAG_INVALID_LOCATION: Self = Self(268435456);
    pub const NLASTRIP_FLAG_NO_TIME_MAP: Self = Self(536870912);
    pub const NLASTRIP_FLAG_TEMP_META: Self = Self(1073741824);
    pub const NLASTRIP_FLAG_EDIT_TOUCHED: Self = Self(2147483648);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNlaStrip_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNlaStrip_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNlaStrip_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eNlaStrip_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNlaStrip_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eNlaStrip_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNlaStrip_Type {
    NLASTRIP_TYPE_CLIP = 0,
    NLASTRIP_TYPE_TRANSITION = 1,
    NLASTRIP_TYPE_META = 2,
    NLASTRIP_TYPE_SOUND = 3,
}
impl Default for eNlaStrip_Type { fn default() -> Self { Self::NLASTRIP_TYPE_CLIP } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eNlaTrack_Flag(pub i32);
impl eNlaTrack_Flag {
    pub const NLATRACK_ACTIVE: Self = Self(1);
    pub const NLATRACK_SELECTED: Self = Self(2);
    pub const NLATRACK_MUTED: Self = Self(4);
    pub const NLATRACK_SOLO: Self = Self(8);
    pub const NLATRACK_PROTECTED: Self = Self(16);
    pub const NLATRACK_DISABLED: Self = Self(1024);
    pub const NLATRACK_TEMPORARILY_ADDED: Self = Self(2048);
    pub const NLATRACK_OVERRIDELIBRARY_LOCAL: Self = Self(65536);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNlaTrack_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNlaTrack_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNlaTrack_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eNlaTrack_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNlaTrack_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eNlaTrack_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eKS_Settings(pub i16);
impl eKS_Settings {
    pub const KEYINGSET_ABSOLUTE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eKS_Settings { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eKS_Settings { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eKS_Settings { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eKS_Settings { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eKS_Settings { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eKS_Settings { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eInsertKeyFlags(pub i16);
impl eInsertKeyFlags {
    pub const INSERTKEY_NOFLAGS: Self = Self(0);
    pub const INSERTKEY_NEEDED: Self = Self(1);
    pub const INSERTKEY_MATRIX: Self = Self(2);
    pub const INSERTKEY_FAST: Self = Self(4);
    pub const INSERTKEY_REPLACE: Self = Self(16);
    pub const INSERTKEY_NO_USERPREF: Self = Self(64);
    pub const INSERTKEY_OVERWRITE_FULL: Self = Self(128);
    pub const INSERTKEY_CYCLE_AWARE: Self = Self(512);
    pub const INSERTKEY_AVAILABLE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eInsertKeyFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eInsertKeyFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eInsertKeyFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eInsertKeyFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eInsertKeyFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eInsertKeyFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eKSP_Settings(pub i16);
impl eKSP_Settings {
    pub const KSP_FLAG_WHOLE_ARRAY: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eKSP_Settings { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eKSP_Settings { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eKSP_Settings { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eKSP_Settings { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eKSP_Settings { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eKSP_Settings { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eKSP_Grouping {
    KSP_GROUP_NAMED = 0,
    KSP_GROUP_NONE = 1,
    KSP_GROUP_KSNAME = 2,
}
impl Default for eKSP_Grouping { fn default() -> Self { Self::KSP_GROUP_NAMED } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eAnimData_Flag(pub i32);
impl eAnimData_Flag {
    pub const ADT_NLA_SOLO_TRACK: Self = Self(1);
    pub const ADT_NLA_EVAL_OFF: Self = Self(2);
    pub const ADT_NLA_EDIT_ON: Self = Self(4);
    pub const ADT_NLA_EDIT_NOMAP: Self = Self(8);
    pub const ADT_NLA_SKEYS_COLLAPSED: Self = Self(16);
    pub const ADT_NLA_EVAL_UPPER_TRACKS: Self = Self(32);
    pub const ADT_DRIVERS_COLLAPSED: Self = Self(1024);
    pub const ADT_UI_SELECTED: Self = Self(16384);
    pub const ADT_UI_ACTIVE: Self = Self(32768);
    pub const ADT_CURVES_NOT_VISIBLE: Self = Self(65536);
    pub const ADT_CURVES_ALWAYS_VISIBLE: Self = Self(131072);
    pub const ADT_UI_EXPANDED: Self = Self(262144);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eAnimData_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eAnimData_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eAnimData_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eAnimData_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eAnimData_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eAnimData_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_efmodifier_types_values() {
        assert_eq!(eFModifier_Types::FMODIFIER_TYPE_NULL as i64, 0);
        assert_eq!(eFModifier_Types::FMODIFIER_TYPE_GENERATOR as i64, 1);
        assert_eq!(eFModifier_Types::FMODIFIER_TYPE_FN_GENERATOR as i64, 2);
    }
    #[test] fn enum_efmodifier_flags_values() {
        assert_eq!(eFModifier_Flags::FMODIFIER_FLAG_DISABLED.bits(), 1);
        assert_eq!(eFModifier_Flags::FMODIFIER_FLAG_EXPANDED.bits(), 2);
        assert_eq!(eFModifier_Flags::FMODIFIER_FLAG_ACTIVE.bits(), 4);
    }
    #[test] fn enum_efmod_generator_modes_values() {
        assert_eq!(eFMod_Generator_Modes::FCM_GENERATOR_POLYNOMIAL as i64, 0);
        assert_eq!(eFMod_Generator_Modes::FCM_GENERATOR_POLYNOMIAL_FACTORISED as i64, 1);
    }
    #[test] fn enum_efmod_generator_flags_values() {
        assert_eq!(eFMod_Generator_Flags::FCM_GENERATOR_ADDITIVE as i64, 1);
    }
    #[test] fn enum_efmod_generator_functions_values() {
        assert_eq!(eFMod_Generator_Functions::FCM_GENERATOR_FN_SIN as i64, 0);
        assert_eq!(eFMod_Generator_Functions::FCM_GENERATOR_FN_COS as i64, 1);
        assert_eq!(eFMod_Generator_Functions::FCM_GENERATOR_FN_TAN as i64, 2);
    }
    #[test] fn enum_efmod_cycling_modes_values() {
        assert_eq!(eFMod_Cycling_Modes::FCM_EXTRAPOLATE_NONE as i64, 0);
        assert_eq!(eFMod_Cycling_Modes::FCM_EXTRAPOLATE_CYCLIC as i64, 1);
        assert_eq!(eFMod_Cycling_Modes::FCM_EXTRAPOLATE_CYCLIC_OFFSET as i64, 2);
    }
    #[test] fn enum_efmod_limit_flags_values() {
        assert_eq!(eFMod_Limit_Flags::FCM_LIMIT_XMIN as i64, 1);
        assert_eq!(eFMod_Limit_Flags::FCM_LIMIT_XMAX as i64, 2);
        assert_eq!(eFMod_Limit_Flags::FCM_LIMIT_YMIN as i64, 4);
    }
    #[test] fn enum_efmod_noise_modifications_values() {
        assert_eq!(eFMod_Noise_Modifications::FCM_NOISE_MODIF_REPLACE as i64, 0);
        assert_eq!(eFMod_Noise_Modifications::FCM_NOISE_MODIF_ADD as i64, 1);
        assert_eq!(eFMod_Noise_Modifications::FCM_NOISE_MODIF_SUBTRACT as i64, 2);
    }
}

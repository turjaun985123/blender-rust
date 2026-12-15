// Rust port of the DNA definitions in `source/blender/makesdna/DNA_grease_pencil_modifier_types.h`.
//
// Field order, field names, fixed array sizes, explicit padding
// members and enumeration values follow the original header, since
// DNA layout is part of the .blend file format. Pointers stay raw
// pointers (null by default) so member sizes match the C layout;
// ownership/lifetime rules live in the code that uses these types,
// exactly as in the original. Types defined in other headers are
// duplicated locally where they are enumerations, and represented
// by opaque stand-ins where they are structs (see STATUS).

// #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_grease_pencil_modifier_types.h";
pub const ORIGINAL_LINES: usize = 1260;
pub const STATUS: &str = "written";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ColorBand { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CurveMapping { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LatticeDeformData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LineartCache { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LineartData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Material { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ShrinkwrapTreeData { pub _opaque: [usize; 0] }

/// DNA enumeration `GpencilModifierMode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GpencilModifierMode(pub i32);
impl GpencilModifierMode {
    pub const eGpencilModifierMode_Realtime: Self = Self(((1 << 0)) as i32);
    pub const eGpencilModifierMode_Render: Self = Self(((1 << 1)) as i32);
    pub const eGpencilModifierMode_Editmode: Self = Self(((1 << 2)) as i32);
    pub const eGpencilModifierMode_Expanded_DEPRECATED: Self = Self(((1 << 3)) as i32);
    pub const eGpencilModifierMode_Virtual: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GpencilModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GpencilModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GpencilModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GpencilModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const eGpencilModifierMode_Realtime: GpencilModifierMode = GpencilModifierMode::eGpencilModifierMode_Realtime;
pub const eGpencilModifierMode_Render: GpencilModifierMode = GpencilModifierMode::eGpencilModifierMode_Render;
pub const eGpencilModifierMode_Editmode: GpencilModifierMode = GpencilModifierMode::eGpencilModifierMode_Editmode;
pub const eGpencilModifierMode_Expanded_DEPRECATED: GpencilModifierMode = GpencilModifierMode::eGpencilModifierMode_Expanded_DEPRECATED;
pub const eGpencilModifierMode_Virtual: GpencilModifierMode = GpencilModifierMode::eGpencilModifierMode_Virtual;

/// DNA enumeration `GpencilModifierFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GpencilModifierFlag(pub i16);
impl GpencilModifierFlag {
    pub const eGpencilModifierFlag_OverrideLibrary_Local: Self = Self(((1 << 0)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GpencilModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GpencilModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GpencilModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GpencilModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const eGpencilModifierFlag_OverrideLibrary_Local: GpencilModifierFlag = GpencilModifierFlag::eGpencilModifierFlag_OverrideLibrary_Local;

/// DNA enumeration `eGpencilModifierSpace` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGpencilModifierSpace(pub i32);
impl eGpencilModifierSpace {
    pub const GP_SPACE_LOCAL: Self = Self((0) as i32);
    pub const GP_SPACE_WORLD: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGpencilModifierSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGpencilModifierSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGpencilModifierSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGpencilModifierSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SPACE_LOCAL: eGpencilModifierSpace = eGpencilModifierSpace::GP_SPACE_LOCAL;
pub const GP_SPACE_WORLD: eGpencilModifierSpace = eGpencilModifierSpace::GP_SPACE_WORLD;

/// DNA enumeration `GpencilModifierType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GpencilModifierType(pub i32);
impl GpencilModifierType {
    pub const eGpencilModifierType_None: Self = Self((0) as i32);
    pub const eGpencilModifierType_Noise: Self = Self((1) as i32);
    pub const eGpencilModifierType_Subdiv: Self = Self((2) as i32);
    pub const eGpencilModifierType_Thick: Self = Self((3) as i32);
    pub const eGpencilModifierType_Tint: Self = Self((4) as i32);
    pub const eGpencilModifierType_Array: Self = Self((5) as i32);
    pub const eGpencilModifierType_Build: Self = Self((6) as i32);
    pub const eGpencilModifierType_Opacity: Self = Self((7) as i32);
    pub const eGpencilModifierType_Color: Self = Self((8) as i32);
    pub const eGpencilModifierType_Lattice: Self = Self((9) as i32);
    pub const eGpencilModifierType_Simplify: Self = Self((10) as i32);
    pub const eGpencilModifierType_Smooth: Self = Self((11) as i32);
    pub const eGpencilModifierType_Hook: Self = Self((12) as i32);
    pub const eGpencilModifierType_Offset: Self = Self((13) as i32);
    pub const eGpencilModifierType_Mirror: Self = Self((14) as i32);
    pub const eGpencilModifierType_Armature: Self = Self((15) as i32);
    pub const eGpencilModifierType_Time: Self = Self((16) as i32);
    pub const eGpencilModifierType_Multiply: Self = Self((17) as i32);
    pub const eGpencilModifierType_Texture: Self = Self((18) as i32);
    pub const eGpencilModifierType_Lineart: Self = Self((19) as i32);
    pub const eGpencilModifierType_Length: Self = Self((20) as i32);
    pub const eGpencilModifierType_WeightProximity: Self = Self((21) as i32);
    pub const eGpencilModifierType_Dash: Self = Self((22) as i32);
    pub const eGpencilModifierType_WeightAngle: Self = Self((23) as i32);
    pub const eGpencilModifierType_Shrinkwrap: Self = Self((24) as i32);
    pub const eGpencilModifierType_Envelope: Self = Self((25) as i32);
    pub const eGpencilModifierType_Outline: Self = Self((26) as i32);
    pub const NUM_GREASEPENCIL_MODIFIER_TYPES: Self = Self(Self::eGpencilModifierType_Outline.0 + 1);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for GpencilModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GpencilModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GpencilModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GpencilModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const eGpencilModifierType_None: GpencilModifierType = GpencilModifierType::eGpencilModifierType_None;
pub const eGpencilModifierType_Noise: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Noise;
pub const eGpencilModifierType_Subdiv: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Subdiv;
pub const eGpencilModifierType_Thick: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Thick;
pub const eGpencilModifierType_Tint: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Tint;
pub const eGpencilModifierType_Array: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Array;
pub const eGpencilModifierType_Build: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Build;
pub const eGpencilModifierType_Opacity: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Opacity;
pub const eGpencilModifierType_Color: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Color;
pub const eGpencilModifierType_Lattice: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Lattice;
pub const eGpencilModifierType_Simplify: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Simplify;
pub const eGpencilModifierType_Smooth: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Smooth;
pub const eGpencilModifierType_Hook: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Hook;
pub const eGpencilModifierType_Offset: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Offset;
pub const eGpencilModifierType_Mirror: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Mirror;
pub const eGpencilModifierType_Armature: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Armature;
pub const eGpencilModifierType_Time: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Time;
pub const eGpencilModifierType_Multiply: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Multiply;
pub const eGpencilModifierType_Texture: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Texture;
pub const eGpencilModifierType_Lineart: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Lineart;
pub const eGpencilModifierType_Length: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Length;
pub const eGpencilModifierType_WeightProximity: GpencilModifierType = GpencilModifierType::eGpencilModifierType_WeightProximity;
pub const eGpencilModifierType_Dash: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Dash;
pub const eGpencilModifierType_WeightAngle: GpencilModifierType = GpencilModifierType::eGpencilModifierType_WeightAngle;
pub const eGpencilModifierType_Shrinkwrap: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Shrinkwrap;
pub const eGpencilModifierType_Envelope: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Envelope;
pub const eGpencilModifierType_Outline: GpencilModifierType = GpencilModifierType::eGpencilModifierType_Outline;
pub const NUM_GREASEPENCIL_MODIFIER_TYPES: GpencilModifierType = GpencilModifierType::NUM_GREASEPENCIL_MODIFIER_TYPES;

/// DNA enumeration `eSubdivGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSubdivGpencil_Flag(pub i32);
impl eSubdivGpencil_Flag {
    pub const GP_SUBDIV_INVERT_LAYER: Self = Self(((1 << 1)) as i32);
    pub const GP_SUBDIV_INVERT_PASS: Self = Self(((1 << 2)) as i32);
    pub const GP_SUBDIV_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_SUBDIV_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSubdivGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSubdivGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSubdivGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSubdivGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SUBDIV_INVERT_LAYER: eSubdivGpencil_Flag = eSubdivGpencil_Flag::GP_SUBDIV_INVERT_LAYER;
pub const GP_SUBDIV_INVERT_PASS: eSubdivGpencil_Flag = eSubdivGpencil_Flag::GP_SUBDIV_INVERT_PASS;
pub const GP_SUBDIV_INVERT_LAYERPASS: eSubdivGpencil_Flag = eSubdivGpencil_Flag::GP_SUBDIV_INVERT_LAYERPASS;
pub const GP_SUBDIV_INVERT_MATERIAL: eSubdivGpencil_Flag = eSubdivGpencil_Flag::GP_SUBDIV_INVERT_MATERIAL;

/// DNA enumeration `eSubdivGpencil_Type` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSubdivGpencil_Type(pub i16);
impl eSubdivGpencil_Type {
    pub const GP_SUBDIV_CATMULL: Self = Self((0) as i16);
    pub const GP_SUBDIV_SIMPLE: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSubdivGpencil_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSubdivGpencil_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSubdivGpencil_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSubdivGpencil_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SUBDIV_CATMULL: eSubdivGpencil_Type = eSubdivGpencil_Type::GP_SUBDIV_CATMULL;
pub const GP_SUBDIV_SIMPLE: eSubdivGpencil_Type = eSubdivGpencil_Type::GP_SUBDIV_SIMPLE;

/// DNA enumeration `eThickGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eThickGpencil_Flag(pub i32);
impl eThickGpencil_Flag {
    pub const GP_THICK_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_THICK_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_THICK_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_THICK_CUSTOM_CURVE: Self = Self(((1 << 3)) as i32);
    pub const GP_THICK_NORMALIZE: Self = Self(((1 << 4)) as i32);
    pub const GP_THICK_INVERT_LAYERPASS: Self = Self(((1 << 5)) as i32);
    pub const GP_THICK_INVERT_MATERIAL: Self = Self(((1 << 6)) as i32);
    pub const GP_THICK_WEIGHT_FACTOR: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eThickGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eThickGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eThickGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eThickGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_THICK_INVERT_LAYER: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_INVERT_LAYER;
pub const GP_THICK_INVERT_PASS: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_INVERT_PASS;
pub const GP_THICK_INVERT_VGROUP: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_INVERT_VGROUP;
pub const GP_THICK_CUSTOM_CURVE: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_CUSTOM_CURVE;
pub const GP_THICK_NORMALIZE: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_NORMALIZE;
pub const GP_THICK_INVERT_LAYERPASS: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_INVERT_LAYERPASS;
pub const GP_THICK_INVERT_MATERIAL: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_INVERT_MATERIAL;
pub const GP_THICK_WEIGHT_FACTOR: eThickGpencil_Flag = eThickGpencil_Flag::GP_THICK_WEIGHT_FACTOR;

/// DNA enumeration `eTimeGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTimeGpencil_Flag(pub i32);
impl eTimeGpencil_Flag {
    pub const GP_TIME_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_TIME_KEEP_LOOP: Self = Self(((1 << 1)) as i32);
    pub const GP_TIME_INVERT_LAYERPASS: Self = Self(((1 << 2)) as i32);
    pub const GP_TIME_CUSTOM_RANGE: Self = Self(((1 << 3)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTimeGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTimeGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTimeGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTimeGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TIME_INVERT_LAYER: eTimeGpencil_Flag = eTimeGpencil_Flag::GP_TIME_INVERT_LAYER;
pub const GP_TIME_KEEP_LOOP: eTimeGpencil_Flag = eTimeGpencil_Flag::GP_TIME_KEEP_LOOP;
pub const GP_TIME_INVERT_LAYERPASS: eTimeGpencil_Flag = eTimeGpencil_Flag::GP_TIME_INVERT_LAYERPASS;
pub const GP_TIME_CUSTOM_RANGE: eTimeGpencil_Flag = eTimeGpencil_Flag::GP_TIME_CUSTOM_RANGE;

/// DNA enumeration `eTimeGpencil_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTimeGpencil_Mode(pub i32);
impl eTimeGpencil_Mode {
    pub const GP_TIME_MODE_NORMAL: Self = Self((0) as i32);
    pub const GP_TIME_MODE_REVERSE: Self = Self((1) as i32);
    pub const GP_TIME_MODE_FIX: Self = Self((2) as i32);
    pub const GP_TIME_MODE_PINGPONG: Self = Self((3) as i32);
    pub const GP_TIME_MODE_CHAIN: Self = Self((4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTimeGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTimeGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTimeGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTimeGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TIME_MODE_NORMAL: eTimeGpencil_Mode = eTimeGpencil_Mode::GP_TIME_MODE_NORMAL;
pub const GP_TIME_MODE_REVERSE: eTimeGpencil_Mode = eTimeGpencil_Mode::GP_TIME_MODE_REVERSE;
pub const GP_TIME_MODE_FIX: eTimeGpencil_Mode = eTimeGpencil_Mode::GP_TIME_MODE_FIX;
pub const GP_TIME_MODE_PINGPONG: eTimeGpencil_Mode = eTimeGpencil_Mode::GP_TIME_MODE_PINGPONG;
pub const GP_TIME_MODE_CHAIN: eTimeGpencil_Mode = eTimeGpencil_Mode::GP_TIME_MODE_CHAIN;

/// DNA enumeration `eTimeGpencil_Seg_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTimeGpencil_Seg_Mode(pub i32);
impl eTimeGpencil_Seg_Mode {
    pub const GP_TIME_SEG_MODE_NORMAL: Self = Self((0) as i32);
    pub const GP_TIME_SEG_MODE_REVERSE: Self = Self((1) as i32);
    pub const GP_TIME_SEG_MODE_PINGPONG: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTimeGpencil_Seg_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTimeGpencil_Seg_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTimeGpencil_Seg_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTimeGpencil_Seg_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TIME_SEG_MODE_NORMAL: eTimeGpencil_Seg_Mode = eTimeGpencil_Seg_Mode::GP_TIME_SEG_MODE_NORMAL;
pub const GP_TIME_SEG_MODE_REVERSE: eTimeGpencil_Seg_Mode = eTimeGpencil_Seg_Mode::GP_TIME_SEG_MODE_REVERSE;
pub const GP_TIME_SEG_MODE_PINGPONG: eTimeGpencil_Seg_Mode = eTimeGpencil_Seg_Mode::GP_TIME_SEG_MODE_PINGPONG;

/// DNA enumeration `eModifyColorGpencil_Flag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eModifyColorGpencil_Flag(pub i8);
impl eModifyColorGpencil_Flag {
    pub const GP_MODIFY_COLOR_BOTH: Self = Self((0) as i8);
    pub const GP_MODIFY_COLOR_STROKE: Self = Self((1) as i8);
    pub const GP_MODIFY_COLOR_FILL: Self = Self((2) as i8);
    pub const GP_MODIFY_COLOR_HARDNESS: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eModifyColorGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eModifyColorGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eModifyColorGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eModifyColorGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MODIFY_COLOR_BOTH: eModifyColorGpencil_Flag = eModifyColorGpencil_Flag::GP_MODIFY_COLOR_BOTH;
pub const GP_MODIFY_COLOR_STROKE: eModifyColorGpencil_Flag = eModifyColorGpencil_Flag::GP_MODIFY_COLOR_STROKE;
pub const GP_MODIFY_COLOR_FILL: eModifyColorGpencil_Flag = eModifyColorGpencil_Flag::GP_MODIFY_COLOR_FILL;
pub const GP_MODIFY_COLOR_HARDNESS: eModifyColorGpencil_Flag = eModifyColorGpencil_Flag::GP_MODIFY_COLOR_HARDNESS;

/// DNA enumeration `eOpacityModesGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eOpacityModesGpencil_Flag(pub i32);
impl eOpacityModesGpencil_Flag {
    pub const GP_OPACITY_MODE_MATERIAL: Self = Self((0) as i32);
    pub const GP_OPACITY_MODE_STRENGTH: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOpacityModesGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOpacityModesGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOpacityModesGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eOpacityModesGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_OPACITY_MODE_MATERIAL: eOpacityModesGpencil_Flag = eOpacityModesGpencil_Flag::GP_OPACITY_MODE_MATERIAL;
pub const GP_OPACITY_MODE_STRENGTH: eOpacityModesGpencil_Flag = eOpacityModesGpencil_Flag::GP_OPACITY_MODE_STRENGTH;

/// DNA enumeration `eColorGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eColorGpencil_Flag(pub i32);
impl eColorGpencil_Flag {
    pub const GP_COLOR_INVERT_LAYER: Self = Self(((1 << 1)) as i32);
    pub const GP_COLOR_INVERT_PASS: Self = Self(((1 << 2)) as i32);
    pub const GP_COLOR_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_COLOR_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const GP_COLOR_CUSTOM_CURVE: Self = Self(((1 << 5)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eColorGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eColorGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eColorGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eColorGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_COLOR_INVERT_LAYER: eColorGpencil_Flag = eColorGpencil_Flag::GP_COLOR_INVERT_LAYER;
pub const GP_COLOR_INVERT_PASS: eColorGpencil_Flag = eColorGpencil_Flag::GP_COLOR_INVERT_PASS;
pub const GP_COLOR_INVERT_LAYERPASS: eColorGpencil_Flag = eColorGpencil_Flag::GP_COLOR_INVERT_LAYERPASS;
pub const GP_COLOR_INVERT_MATERIAL: eColorGpencil_Flag = eColorGpencil_Flag::GP_COLOR_INVERT_MATERIAL;
pub const GP_COLOR_CUSTOM_CURVE: eColorGpencil_Flag = eColorGpencil_Flag::GP_COLOR_CUSTOM_CURVE;

/// DNA enumeration `eOpacityGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eOpacityGpencil_Flag(pub i32);
impl eOpacityGpencil_Flag {
    pub const GP_OPACITY_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_OPACITY_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_OPACITY_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_OPACITY_INVERT_LAYERPASS: Self = Self(((1 << 4)) as i32);
    pub const GP_OPACITY_INVERT_MATERIAL: Self = Self(((1 << 5)) as i32);
    pub const GP_OPACITY_CUSTOM_CURVE: Self = Self(((1 << 6)) as i32);
    pub const GP_OPACITY_NORMALIZE: Self = Self(((1 << 7)) as i32);
    pub const GP_OPACITY_WEIGHT_FACTOR: Self = Self(((1 << 8)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOpacityGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOpacityGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOpacityGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eOpacityGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_OPACITY_INVERT_LAYER: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_INVERT_LAYER;
pub const GP_OPACITY_INVERT_PASS: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_INVERT_PASS;
pub const GP_OPACITY_INVERT_VGROUP: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_INVERT_VGROUP;
pub const GP_OPACITY_INVERT_LAYERPASS: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_INVERT_LAYERPASS;
pub const GP_OPACITY_INVERT_MATERIAL: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_INVERT_MATERIAL;
pub const GP_OPACITY_CUSTOM_CURVE: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_CUSTOM_CURVE;
pub const GP_OPACITY_NORMALIZE: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_NORMALIZE;
pub const GP_OPACITY_WEIGHT_FACTOR: eOpacityGpencil_Flag = eOpacityGpencil_Flag::GP_OPACITY_WEIGHT_FACTOR;

/// DNA enumeration `eOutlineGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eOutlineGpencil_Flag(pub i32);
impl eOutlineGpencil_Flag {
    pub const GP_OUTLINE_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_OUTLINE_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_OUTLINE_INVERT_LAYERPASS: Self = Self(((1 << 2)) as i32);
    pub const GP_OUTLINE_INVERT_MATERIAL: Self = Self(((1 << 3)) as i32);
    pub const GP_OUTLINE_KEEP_SHAPE: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOutlineGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOutlineGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOutlineGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eOutlineGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_OUTLINE_INVERT_LAYER: eOutlineGpencil_Flag = eOutlineGpencil_Flag::GP_OUTLINE_INVERT_LAYER;
pub const GP_OUTLINE_INVERT_PASS: eOutlineGpencil_Flag = eOutlineGpencil_Flag::GP_OUTLINE_INVERT_PASS;
pub const GP_OUTLINE_INVERT_LAYERPASS: eOutlineGpencil_Flag = eOutlineGpencil_Flag::GP_OUTLINE_INVERT_LAYERPASS;
pub const GP_OUTLINE_INVERT_MATERIAL: eOutlineGpencil_Flag = eOutlineGpencil_Flag::GP_OUTLINE_INVERT_MATERIAL;
pub const GP_OUTLINE_KEEP_SHAPE: eOutlineGpencil_Flag = eOutlineGpencil_Flag::GP_OUTLINE_KEEP_SHAPE;

/// DNA enumeration `eBuildGpencil_Mode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBuildGpencil_Mode(pub i16);
impl eBuildGpencil_Mode {
    pub const GP_BUILD_MODE_SEQUENTIAL: Self = Self((0) as i16);
    pub const GP_BUILD_MODE_CONCURRENT: Self = Self((1) as i16);
    pub const GP_BUILD_MODE_ADDITIVE: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBuildGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBuildGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBuildGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBuildGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_BUILD_MODE_SEQUENTIAL: eBuildGpencil_Mode = eBuildGpencil_Mode::GP_BUILD_MODE_SEQUENTIAL;
pub const GP_BUILD_MODE_CONCURRENT: eBuildGpencil_Mode = eBuildGpencil_Mode::GP_BUILD_MODE_CONCURRENT;
pub const GP_BUILD_MODE_ADDITIVE: eBuildGpencil_Mode = eBuildGpencil_Mode::GP_BUILD_MODE_ADDITIVE;

/// DNA enumeration `eBuildGpencil_Transition` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBuildGpencil_Transition(pub i16);
impl eBuildGpencil_Transition {
    pub const GP_BUILD_TRANSITION_GROW: Self = Self((0) as i16);
    pub const GP_BUILD_TRANSITION_SHRINK: Self = Self((1) as i16);
    pub const GP_BUILD_TRANSITION_VANISH: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBuildGpencil_Transition { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBuildGpencil_Transition { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBuildGpencil_Transition { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBuildGpencil_Transition { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_BUILD_TRANSITION_GROW: eBuildGpencil_Transition = eBuildGpencil_Transition::GP_BUILD_TRANSITION_GROW;
pub const GP_BUILD_TRANSITION_SHRINK: eBuildGpencil_Transition = eBuildGpencil_Transition::GP_BUILD_TRANSITION_SHRINK;
pub const GP_BUILD_TRANSITION_VANISH: eBuildGpencil_Transition = eBuildGpencil_Transition::GP_BUILD_TRANSITION_VANISH;

/// DNA enumeration `eBuildGpencil_TimeAlignment` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBuildGpencil_TimeAlignment(pub i16);
impl eBuildGpencil_TimeAlignment {
    pub const GP_BUILD_TIMEALIGN_START: Self = Self((0) as i16);
    pub const GP_BUILD_TIMEALIGN_END: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBuildGpencil_TimeAlignment { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBuildGpencil_TimeAlignment { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBuildGpencil_TimeAlignment { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBuildGpencil_TimeAlignment { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_BUILD_TIMEALIGN_START: eBuildGpencil_TimeAlignment = eBuildGpencil_TimeAlignment::GP_BUILD_TIMEALIGN_START;
pub const GP_BUILD_TIMEALIGN_END: eBuildGpencil_TimeAlignment = eBuildGpencil_TimeAlignment::GP_BUILD_TIMEALIGN_END;

/// DNA enumeration `eBuildGpencil_TimeMode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBuildGpencil_TimeMode(pub i16);
impl eBuildGpencil_TimeMode {
    pub const GP_BUILD_TIMEMODE_FRAMES: Self = Self((0) as i16);
    pub const GP_BUILD_TIMEMODE_PERCENTAGE: Self = Self((1) as i16);
    pub const GP_BUILD_TIMEMODE_DRAWSPEED: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBuildGpencil_TimeMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBuildGpencil_TimeMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBuildGpencil_TimeMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBuildGpencil_TimeMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_BUILD_TIMEMODE_FRAMES: eBuildGpencil_TimeMode = eBuildGpencil_TimeMode::GP_BUILD_TIMEMODE_FRAMES;
pub const GP_BUILD_TIMEMODE_PERCENTAGE: eBuildGpencil_TimeMode = eBuildGpencil_TimeMode::GP_BUILD_TIMEMODE_PERCENTAGE;
pub const GP_BUILD_TIMEMODE_DRAWSPEED: eBuildGpencil_TimeMode = eBuildGpencil_TimeMode::GP_BUILD_TIMEMODE_DRAWSPEED;

/// DNA enumeration `eBuildGpencil_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBuildGpencil_Flag(pub i16);
impl eBuildGpencil_Flag {
    pub const GP_BUILD_INVERT_LAYER: Self = Self(((1 << 0)) as i16);
    pub const GP_BUILD_INVERT_PASS: Self = Self(((1 << 1)) as i16);
    pub const GP_BUILD_RESTRICT_TIME: Self = Self(((1 << 2)) as i16);
    pub const GP_BUILD_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i16);
    pub const GP_BUILD_USE_FADING: Self = Self(((1 << 4)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBuildGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBuildGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBuildGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBuildGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_BUILD_INVERT_LAYER: eBuildGpencil_Flag = eBuildGpencil_Flag::GP_BUILD_INVERT_LAYER;
pub const GP_BUILD_INVERT_PASS: eBuildGpencil_Flag = eBuildGpencil_Flag::GP_BUILD_INVERT_PASS;
pub const GP_BUILD_RESTRICT_TIME: eBuildGpencil_Flag = eBuildGpencil_Flag::GP_BUILD_RESTRICT_TIME;
pub const GP_BUILD_INVERT_LAYERPASS: eBuildGpencil_Flag = eBuildGpencil_Flag::GP_BUILD_INVERT_LAYERPASS;
pub const GP_BUILD_USE_FADING: eBuildGpencil_Flag = eBuildGpencil_Flag::GP_BUILD_USE_FADING;

/// DNA enumeration `eLatticeGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLatticeGpencil_Flag(pub i32);
impl eLatticeGpencil_Flag {
    pub const GP_LATTICE_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_LATTICE_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_LATTICE_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_LATTICE_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_LATTICE_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLatticeGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLatticeGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLatticeGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLatticeGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LATTICE_INVERT_LAYER: eLatticeGpencil_Flag = eLatticeGpencil_Flag::GP_LATTICE_INVERT_LAYER;
pub const GP_LATTICE_INVERT_PASS: eLatticeGpencil_Flag = eLatticeGpencil_Flag::GP_LATTICE_INVERT_PASS;
pub const GP_LATTICE_INVERT_VGROUP: eLatticeGpencil_Flag = eLatticeGpencil_Flag::GP_LATTICE_INVERT_VGROUP;
pub const GP_LATTICE_INVERT_LAYERPASS: eLatticeGpencil_Flag = eLatticeGpencil_Flag::GP_LATTICE_INVERT_LAYERPASS;
pub const GP_LATTICE_INVERT_MATERIAL: eLatticeGpencil_Flag = eLatticeGpencil_Flag::GP_LATTICE_INVERT_MATERIAL;

/// DNA enumeration `eDashGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDashGpencil_Flag(pub i32);
impl eDashGpencil_Flag {
    pub const GP_DASH_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_DASH_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_DASH_INVERT_LAYERPASS: Self = Self(((1 << 2)) as i32);
    pub const GP_DASH_INVERT_MATERIAL: Self = Self(((1 << 3)) as i32);
    pub const GP_DASH_USE_CYCLIC: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDashGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDashGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDashGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDashGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_DASH_INVERT_LAYER: eDashGpencil_Flag = eDashGpencil_Flag::GP_DASH_INVERT_LAYER;
pub const GP_DASH_INVERT_PASS: eDashGpencil_Flag = eDashGpencil_Flag::GP_DASH_INVERT_PASS;
pub const GP_DASH_INVERT_LAYERPASS: eDashGpencil_Flag = eDashGpencil_Flag::GP_DASH_INVERT_LAYERPASS;
pub const GP_DASH_INVERT_MATERIAL: eDashGpencil_Flag = eDashGpencil_Flag::GP_DASH_INVERT_MATERIAL;
pub const GP_DASH_USE_CYCLIC: eDashGpencil_Flag = eDashGpencil_Flag::GP_DASH_USE_CYCLIC;

/// DNA enumeration `eMirrorGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMirrorGpencil_Flag(pub i32);
impl eMirrorGpencil_Flag {
    pub const GP_MIRROR_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_MIRROR_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_MIRROR_CLIPPING: Self = Self(((1 << 2)) as i32);
    pub const GP_MIRROR_AXIS_X: Self = Self(((1 << 3)) as i32);
    pub const GP_MIRROR_AXIS_Y: Self = Self(((1 << 4)) as i32);
    pub const GP_MIRROR_AXIS_Z: Self = Self(((1 << 5)) as i32);
    pub const GP_MIRROR_INVERT_LAYERPASS: Self = Self(((1 << 6)) as i32);
    pub const GP_MIRROR_INVERT_MATERIAL: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMirrorGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMirrorGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMirrorGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMirrorGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MIRROR_INVERT_LAYER: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_INVERT_LAYER;
pub const GP_MIRROR_INVERT_PASS: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_INVERT_PASS;
pub const GP_MIRROR_CLIPPING: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_CLIPPING;
pub const GP_MIRROR_AXIS_X: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_AXIS_X;
pub const GP_MIRROR_AXIS_Y: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_AXIS_Y;
pub const GP_MIRROR_AXIS_Z: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_AXIS_Z;
pub const GP_MIRROR_INVERT_LAYERPASS: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_INVERT_LAYERPASS;
pub const GP_MIRROR_INVERT_MATERIAL: eMirrorGpencil_Flag = eMirrorGpencil_Flag::GP_MIRROR_INVERT_MATERIAL;

/// DNA enumeration `eHookGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eHookGpencil_Flag(pub i32);
impl eHookGpencil_Flag {
    pub const GP_HOOK_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_HOOK_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_HOOK_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_HOOK_UNIFORM_SPACE: Self = Self(((1 << 3)) as i32);
    pub const GP_HOOK_INVERT_LAYERPASS: Self = Self(((1 << 4)) as i32);
    pub const GP_HOOK_INVERT_MATERIAL: Self = Self(((1 << 5)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eHookGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eHookGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eHookGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eHookGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_HOOK_INVERT_LAYER: eHookGpencil_Flag = eHookGpencil_Flag::GP_HOOK_INVERT_LAYER;
pub const GP_HOOK_INVERT_PASS: eHookGpencil_Flag = eHookGpencil_Flag::GP_HOOK_INVERT_PASS;
pub const GP_HOOK_INVERT_VGROUP: eHookGpencil_Flag = eHookGpencil_Flag::GP_HOOK_INVERT_VGROUP;
pub const GP_HOOK_UNIFORM_SPACE: eHookGpencil_Flag = eHookGpencil_Flag::GP_HOOK_UNIFORM_SPACE;
pub const GP_HOOK_INVERT_LAYERPASS: eHookGpencil_Flag = eHookGpencil_Flag::GP_HOOK_INVERT_LAYERPASS;
pub const GP_HOOK_INVERT_MATERIAL: eHookGpencil_Flag = eHookGpencil_Flag::GP_HOOK_INVERT_MATERIAL;

/// DNA enumeration `eHookGpencil_Falloff` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eHookGpencil_Falloff(pub i8);
impl eHookGpencil_Falloff {
    pub const eGPHook_Falloff_None: Self = Self((0) as i8);
    pub const eGPHook_Falloff_Curve: Self = Self((1) as i8);
    pub const eGPHook_Falloff_Sharp: Self = Self((2) as i8);
    pub const eGPHook_Falloff_Smooth: Self = Self((3) as i8);
    pub const eGPHook_Falloff_Root: Self = Self((4) as i8);
    pub const eGPHook_Falloff_Linear: Self = Self((5) as i8);
    pub const eGPHook_Falloff_Const: Self = Self((6) as i8);
    pub const eGPHook_Falloff_Sphere: Self = Self((7) as i8);
    pub const eGPHook_Falloff_InvSquare: Self = Self((8) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eHookGpencil_Falloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eHookGpencil_Falloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eHookGpencil_Falloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eHookGpencil_Falloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const eGPHook_Falloff_None: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_None;
pub const eGPHook_Falloff_Curve: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Curve;
pub const eGPHook_Falloff_Sharp: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Sharp;
pub const eGPHook_Falloff_Smooth: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Smooth;
pub const eGPHook_Falloff_Root: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Root;
pub const eGPHook_Falloff_Linear: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Linear;
pub const eGPHook_Falloff_Const: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Const;
pub const eGPHook_Falloff_Sphere: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_Sphere;
pub const eGPHook_Falloff_InvSquare: eHookGpencil_Falloff = eHookGpencil_Falloff::eGPHook_Falloff_InvSquare;

/// DNA enumeration `eSimplifyGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSimplifyGpencil_Flag(pub i32);
impl eSimplifyGpencil_Flag {
    pub const GP_SIMPLIFY_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_SIMPLIFY_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_SIMPLIFY_INVERT_LAYERPASS: Self = Self(((1 << 2)) as i32);
    pub const GP_SIMPLIFY_INVERT_MATERIAL: Self = Self(((1 << 3)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSimplifyGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSimplifyGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSimplifyGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSimplifyGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SIMPLIFY_INVERT_LAYER: eSimplifyGpencil_Flag = eSimplifyGpencil_Flag::GP_SIMPLIFY_INVERT_LAYER;
pub const GP_SIMPLIFY_INVERT_PASS: eSimplifyGpencil_Flag = eSimplifyGpencil_Flag::GP_SIMPLIFY_INVERT_PASS;
pub const GP_SIMPLIFY_INVERT_LAYERPASS: eSimplifyGpencil_Flag = eSimplifyGpencil_Flag::GP_SIMPLIFY_INVERT_LAYERPASS;
pub const GP_SIMPLIFY_INVERT_MATERIAL: eSimplifyGpencil_Flag = eSimplifyGpencil_Flag::GP_SIMPLIFY_INVERT_MATERIAL;

/// DNA enumeration `eSimplifyGpencil_Mode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSimplifyGpencil_Mode(pub i16);
impl eSimplifyGpencil_Mode {
    pub const GP_SIMPLIFY_FIXED: Self = Self((0) as i16);
    pub const GP_SIMPLIFY_ADAPTIVE: Self = Self((1) as i16);
    pub const GP_SIMPLIFY_SAMPLE: Self = Self((2) as i16);
    pub const GP_SIMPLIFY_MERGE: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSimplifyGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSimplifyGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSimplifyGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSimplifyGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SIMPLIFY_FIXED: eSimplifyGpencil_Mode = eSimplifyGpencil_Mode::GP_SIMPLIFY_FIXED;
pub const GP_SIMPLIFY_ADAPTIVE: eSimplifyGpencil_Mode = eSimplifyGpencil_Mode::GP_SIMPLIFY_ADAPTIVE;
pub const GP_SIMPLIFY_SAMPLE: eSimplifyGpencil_Mode = eSimplifyGpencil_Mode::GP_SIMPLIFY_SAMPLE;
pub const GP_SIMPLIFY_MERGE: eSimplifyGpencil_Mode = eSimplifyGpencil_Mode::GP_SIMPLIFY_MERGE;

/// DNA enumeration `eOffsetGpencil_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eOffsetGpencil_Mode(pub i32);
impl eOffsetGpencil_Mode {
    pub const GP_OFFSET_RANDOM: Self = Self((0) as i32);
    pub const GP_OFFSET_LAYER: Self = Self((1) as i32);
    pub const GP_OFFSET_MATERIAL: Self = Self((2) as i32);
    pub const GP_OFFSET_STROKE: Self = Self((3) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOffsetGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOffsetGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOffsetGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eOffsetGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_OFFSET_RANDOM: eOffsetGpencil_Mode = eOffsetGpencil_Mode::GP_OFFSET_RANDOM;
pub const GP_OFFSET_LAYER: eOffsetGpencil_Mode = eOffsetGpencil_Mode::GP_OFFSET_LAYER;
pub const GP_OFFSET_MATERIAL: eOffsetGpencil_Mode = eOffsetGpencil_Mode::GP_OFFSET_MATERIAL;
pub const GP_OFFSET_STROKE: eOffsetGpencil_Mode = eOffsetGpencil_Mode::GP_OFFSET_STROKE;

/// DNA enumeration `eOffsetGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eOffsetGpencil_Flag(pub i32);
impl eOffsetGpencil_Flag {
    pub const GP_OFFSET_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_OFFSET_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_OFFSET_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_OFFSET_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_OFFSET_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const GP_OFFSET_UNIFORM_RANDOM_SCALE: Self = Self(((1 << 5)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eOffsetGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eOffsetGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eOffsetGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eOffsetGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_OFFSET_INVERT_LAYER: eOffsetGpencil_Flag = eOffsetGpencil_Flag::GP_OFFSET_INVERT_LAYER;
pub const GP_OFFSET_INVERT_PASS: eOffsetGpencil_Flag = eOffsetGpencil_Flag::GP_OFFSET_INVERT_PASS;
pub const GP_OFFSET_INVERT_VGROUP: eOffsetGpencil_Flag = eOffsetGpencil_Flag::GP_OFFSET_INVERT_VGROUP;
pub const GP_OFFSET_INVERT_LAYERPASS: eOffsetGpencil_Flag = eOffsetGpencil_Flag::GP_OFFSET_INVERT_LAYERPASS;
pub const GP_OFFSET_INVERT_MATERIAL: eOffsetGpencil_Flag = eOffsetGpencil_Flag::GP_OFFSET_INVERT_MATERIAL;
pub const GP_OFFSET_UNIFORM_RANDOM_SCALE: eOffsetGpencil_Flag = eOffsetGpencil_Flag::GP_OFFSET_UNIFORM_RANDOM_SCALE;

/// DNA enumeration `eSmoothGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSmoothGpencil_Flag(pub i32);
impl eSmoothGpencil_Flag {
    pub const GP_SMOOTH_MOD_LOCATION: Self = Self(((1 << 0)) as i32);
    pub const GP_SMOOTH_MOD_STRENGTH: Self = Self(((1 << 1)) as i32);
    pub const GP_SMOOTH_MOD_THICKNESS: Self = Self(((1 << 2)) as i32);
    pub const GP_SMOOTH_INVERT_LAYER: Self = Self(((1 << 3)) as i32);
    pub const GP_SMOOTH_INVERT_PASS: Self = Self(((1 << 4)) as i32);
    pub const GP_SMOOTH_INVERT_VGROUP: Self = Self(((1 << 5)) as i32);
    pub const GP_SMOOTH_MOD_UV: Self = Self(((1 << 6)) as i32);
    pub const GP_SMOOTH_INVERT_LAYERPASS: Self = Self(((1 << 7)) as i32);
    pub const GP_SMOOTH_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const GP_SMOOTH_CUSTOM_CURVE: Self = Self(((1 << 8)) as i32);
    pub const GP_SMOOTH_KEEP_SHAPE: Self = Self(((1 << 9)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSmoothGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSmoothGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSmoothGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSmoothGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SMOOTH_MOD_LOCATION: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_MOD_LOCATION;
pub const GP_SMOOTH_MOD_STRENGTH: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_MOD_STRENGTH;
pub const GP_SMOOTH_MOD_THICKNESS: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_MOD_THICKNESS;
pub const GP_SMOOTH_INVERT_LAYER: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_INVERT_LAYER;
pub const GP_SMOOTH_INVERT_PASS: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_INVERT_PASS;
pub const GP_SMOOTH_INVERT_VGROUP: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_INVERT_VGROUP;
pub const GP_SMOOTH_MOD_UV: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_MOD_UV;
pub const GP_SMOOTH_INVERT_LAYERPASS: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_INVERT_LAYERPASS;
pub const GP_SMOOTH_INVERT_MATERIAL: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_INVERT_MATERIAL;
pub const GP_SMOOTH_CUSTOM_CURVE: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_CUSTOM_CURVE;
pub const GP_SMOOTH_KEEP_SHAPE: eSmoothGpencil_Flag = eSmoothGpencil_Flag::GP_SMOOTH_KEEP_SHAPE;

/// DNA enumeration `eMultiplyGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eMultiplyGpencil_Flag(pub i32);
impl eMultiplyGpencil_Flag {
    pub const GP_MULTIPLY_ENABLE_FADING: Self = Self(((1 << 2)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eMultiplyGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMultiplyGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMultiplyGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMultiplyGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_MULTIPLY_ENABLE_FADING: eMultiplyGpencil_Flag = eMultiplyGpencil_Flag::GP_MULTIPLY_ENABLE_FADING;

/// DNA enumeration `eTintGpencil_Type` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTintGpencil_Type(pub i32);
impl eTintGpencil_Type {
    pub const GP_TINT_UNIFORM: Self = Self((0) as i32);
    pub const GP_TINT_GRADIENT: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTintGpencil_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTintGpencil_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTintGpencil_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTintGpencil_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TINT_UNIFORM: eTintGpencil_Type = eTintGpencil_Type::GP_TINT_UNIFORM;
pub const GP_TINT_GRADIENT: eTintGpencil_Type = eTintGpencil_Type::GP_TINT_GRADIENT;

/// DNA enumeration `eTintGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTintGpencil_Flag(pub i32);
impl eTintGpencil_Flag {
    pub const GP_TINT_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_TINT_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_TINT_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_TINT_INVERT_LAYERPASS: Self = Self(((1 << 4)) as i32);
    pub const GP_TINT_INVERT_MATERIAL: Self = Self(((1 << 5)) as i32);
    pub const GP_TINT_CUSTOM_CURVE: Self = Self(((1 << 6)) as i32);
    pub const GP_TINT_WEIGHT_FACTOR: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTintGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTintGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTintGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTintGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TINT_INVERT_LAYER: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_INVERT_LAYER;
pub const GP_TINT_INVERT_PASS: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_INVERT_PASS;
pub const GP_TINT_INVERT_VGROUP: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_INVERT_VGROUP;
pub const GP_TINT_INVERT_LAYERPASS: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_INVERT_LAYERPASS;
pub const GP_TINT_INVERT_MATERIAL: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_INVERT_MATERIAL;
pub const GP_TINT_CUSTOM_CURVE: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_CUSTOM_CURVE;
pub const GP_TINT_WEIGHT_FACTOR: eTintGpencil_Flag = eTintGpencil_Flag::GP_TINT_WEIGHT_FACTOR;

/// DNA enumeration `eTextureGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTextureGpencil_Flag(pub i32);
impl eTextureGpencil_Flag {
    pub const GP_TEX_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_TEX_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_TEX_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_TEX_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_TEX_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTextureGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTextureGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTextureGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTextureGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TEX_INVERT_LAYER: eTextureGpencil_Flag = eTextureGpencil_Flag::GP_TEX_INVERT_LAYER;
pub const GP_TEX_INVERT_PASS: eTextureGpencil_Flag = eTextureGpencil_Flag::GP_TEX_INVERT_PASS;
pub const GP_TEX_INVERT_VGROUP: eTextureGpencil_Flag = eTextureGpencil_Flag::GP_TEX_INVERT_VGROUP;
pub const GP_TEX_INVERT_LAYERPASS: eTextureGpencil_Flag = eTextureGpencil_Flag::GP_TEX_INVERT_LAYERPASS;
pub const GP_TEX_INVERT_MATERIAL: eTextureGpencil_Flag = eTextureGpencil_Flag::GP_TEX_INVERT_MATERIAL;

/// DNA enumeration `eTextureGpencil_Mode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTextureGpencil_Mode(pub i16);
impl eTextureGpencil_Mode {
    pub const STROKE: Self = Self((0) as i16);
    pub const FILL: Self = Self((1) as i16);
    pub const STROKE_AND_FILL: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTextureGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTextureGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTextureGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTextureGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const STROKE: eTextureGpencil_Mode = eTextureGpencil_Mode::STROKE;
pub const FILL: eTextureGpencil_Mode = eTextureGpencil_Mode::FILL;
pub const STROKE_AND_FILL: eTextureGpencil_Mode = eTextureGpencil_Mode::STROKE_AND_FILL;

/// DNA enumeration `eWeightGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eWeightGpencil_Flag(pub i32);
impl eWeightGpencil_Flag {
    pub const GP_WEIGHT_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_WEIGHT_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_WEIGHT_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_WEIGHT_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_WEIGHT_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const GP_WEIGHT_MULTIPLY_DATA: Self = Self(((1 << 5)) as i32);
    pub const GP_WEIGHT_INVERT_OUTPUT: Self = Self(((1 << 6)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eWeightGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eWeightGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eWeightGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eWeightGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_WEIGHT_INVERT_LAYER: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_INVERT_LAYER;
pub const GP_WEIGHT_INVERT_PASS: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_INVERT_PASS;
pub const GP_WEIGHT_INVERT_VGROUP: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_INVERT_VGROUP;
pub const GP_WEIGHT_INVERT_LAYERPASS: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_INVERT_LAYERPASS;
pub const GP_WEIGHT_INVERT_MATERIAL: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_INVERT_MATERIAL;
pub const GP_WEIGHT_MULTIPLY_DATA: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_MULTIPLY_DATA;
pub const GP_WEIGHT_INVERT_OUTPUT: eWeightGpencil_Flag = eWeightGpencil_Flag::GP_WEIGHT_INVERT_OUTPUT;

/// DNA enumeration `eLineArtGPencilModifierFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineArtGPencilModifierFlags(pub i32);
impl eLineArtGPencilModifierFlags {
    pub const MOD_LINEART_BINARY_WEIGHTS: Self = Self(((1 << 2)) as i32);
    pub const MOD_LINEART_IS_BAKED: Self = Self(((1 << 3)) as i32);
    pub const MOD_LINEART_USE_CACHE: Self = Self(((1 << 4)) as i32);
    pub const MOD_LINEART_OFFSET_TOWARDS_CUSTOM_CAMERA: Self = Self(((1 << 5)) as i32);
    pub const MOD_LINEART_INVERT_COLLECTION: Self = Self(((1 << 6)) as i32);
    pub const MOD_LINEART_INVERT_SILHOUETTE_FILTER: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineArtGPencilModifierFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineArtGPencilModifierFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineArtGPencilModifierFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineArtGPencilModifierFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_LINEART_BINARY_WEIGHTS: eLineArtGPencilModifierFlags = eLineArtGPencilModifierFlags::MOD_LINEART_BINARY_WEIGHTS;
pub const MOD_LINEART_IS_BAKED: eLineArtGPencilModifierFlags = eLineArtGPencilModifierFlags::MOD_LINEART_IS_BAKED;
pub const MOD_LINEART_USE_CACHE: eLineArtGPencilModifierFlags = eLineArtGPencilModifierFlags::MOD_LINEART_USE_CACHE;
pub const MOD_LINEART_OFFSET_TOWARDS_CUSTOM_CAMERA: eLineArtGPencilModifierFlags = eLineArtGPencilModifierFlags::MOD_LINEART_OFFSET_TOWARDS_CUSTOM_CAMERA;
pub const MOD_LINEART_INVERT_COLLECTION: eLineArtGPencilModifierFlags = eLineArtGPencilModifierFlags::MOD_LINEART_INVERT_COLLECTION;
pub const MOD_LINEART_INVERT_SILHOUETTE_FILTER: eLineArtGPencilModifierFlags = eLineArtGPencilModifierFlags::MOD_LINEART_INVERT_SILHOUETTE_FILTER;

/// DNA enumeration `eShrinkwrapGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eShrinkwrapGpencil_Flag(pub i32);
impl eShrinkwrapGpencil_Flag {
    pub const GP_SHRINKWRAP_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_SHRINKWRAP_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_SHRINKWRAP_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_SHRINKWRAP_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const GP_SHRINKWRAP_INVERT_VGROUP: Self = Self(((1 << 6)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eShrinkwrapGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrapGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrapGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrapGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_SHRINKWRAP_INVERT_LAYER: eShrinkwrapGpencil_Flag = eShrinkwrapGpencil_Flag::GP_SHRINKWRAP_INVERT_LAYER;
pub const GP_SHRINKWRAP_INVERT_PASS: eShrinkwrapGpencil_Flag = eShrinkwrapGpencil_Flag::GP_SHRINKWRAP_INVERT_PASS;
pub const GP_SHRINKWRAP_INVERT_LAYERPASS: eShrinkwrapGpencil_Flag = eShrinkwrapGpencil_Flag::GP_SHRINKWRAP_INVERT_LAYERPASS;
pub const GP_SHRINKWRAP_INVERT_MATERIAL: eShrinkwrapGpencil_Flag = eShrinkwrapGpencil_Flag::GP_SHRINKWRAP_INVERT_MATERIAL;
pub const GP_SHRINKWRAP_INVERT_VGROUP: eShrinkwrapGpencil_Flag = eShrinkwrapGpencil_Flag::GP_SHRINKWRAP_INVERT_VGROUP;

/// DNA enumeration `eEnvelopeGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eEnvelopeGpencil_Flag(pub i32);
impl eEnvelopeGpencil_Flag {
    pub const GP_ENVELOPE_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_ENVELOPE_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_ENVELOPE_INVERT_VGROUP: Self = Self(((1 << 2)) as i32);
    pub const GP_ENVELOPE_INVERT_LAYERPASS: Self = Self(((1 << 3)) as i32);
    pub const GP_ENVELOPE_INVERT_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eEnvelopeGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eEnvelopeGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eEnvelopeGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eEnvelopeGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ENVELOPE_INVERT_LAYER: eEnvelopeGpencil_Flag = eEnvelopeGpencil_Flag::GP_ENVELOPE_INVERT_LAYER;
pub const GP_ENVELOPE_INVERT_PASS: eEnvelopeGpencil_Flag = eEnvelopeGpencil_Flag::GP_ENVELOPE_INVERT_PASS;
pub const GP_ENVELOPE_INVERT_VGROUP: eEnvelopeGpencil_Flag = eEnvelopeGpencil_Flag::GP_ENVELOPE_INVERT_VGROUP;
pub const GP_ENVELOPE_INVERT_LAYERPASS: eEnvelopeGpencil_Flag = eEnvelopeGpencil_Flag::GP_ENVELOPE_INVERT_LAYERPASS;
pub const GP_ENVELOPE_INVERT_MATERIAL: eEnvelopeGpencil_Flag = eEnvelopeGpencil_Flag::GP_ENVELOPE_INVERT_MATERIAL;

/// DNA enumeration `eEnvelopeGpencil_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eEnvelopeGpencil_Mode(pub i32);
impl eEnvelopeGpencil_Mode {
    pub const GP_ENVELOPE_DEFORM: Self = Self((0) as i32);
    pub const GP_ENVELOPE_SEGMENTS: Self = Self((1) as i32);
    pub const GP_ENVELOPE_FILLS: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eEnvelopeGpencil_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eEnvelopeGpencil_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eEnvelopeGpencil_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eEnvelopeGpencil_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ENVELOPE_DEFORM: eEnvelopeGpencil_Mode = eEnvelopeGpencil_Mode::GP_ENVELOPE_DEFORM;
pub const GP_ENVELOPE_SEGMENTS: eEnvelopeGpencil_Mode = eEnvelopeGpencil_Mode::GP_ENVELOPE_SEGMENTS;
pub const GP_ENVELOPE_FILLS: eEnvelopeGpencil_Mode = eEnvelopeGpencil_Mode::GP_ENVELOPE_FILLS;

/// DNA enumeration `eLineartMainFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLineartMainFlags(pub i32);
impl eLineartMainFlags {
    pub const MOD_LINEART_INTERSECTION_AS_CONTOUR: Self = Self(((1 << 0)) as i32);
    pub const MOD_LINEART_EVERYTHING_AS_CONTOUR: Self = Self(((1 << 1)) as i32);
    pub const MOD_LINEART_ALLOW_DUPLI_OBJECTS: Self = Self(((1 << 2)) as i32);
    pub const MOD_LINEART_ALLOW_OVERLAPPING_EDGES: Self = Self(((1 << 3)) as i32);
    pub const MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES: Self = Self(((1 << 4)) as i32);
    pub const MOD_LINEART_LOOSE_AS_CONTOUR: Self = Self(((1 << 6)) as i32);
    pub const MOD_LINEART_INVERT_SOURCE_VGROUP: Self = Self(((1 << 7)) as i32);
    pub const MOD_LINEART_MATCH_OUTPUT_VGROUP: Self = Self(((1 << 8)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK: Self = Self(((1 << 9)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK_INVERT: Self = Self(((1 << 10)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES: Self = Self(((1 << 11)) as i32);
    pub const MOD_LINEART_CHAIN_LOOSE_EDGES: Self = Self(((1 << 12)) as i32);
    pub const MOD_LINEART_CHAIN_GEOMETRY_SPACE: Self = Self(((1 << 13)) as i32);
    pub const MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES: Self = Self(((1 << 14)) as i32);
    pub const MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES: Self = Self(((1 << 15)) as i32);
    pub const MOD_LINEART_USE_CREASE_ON_SHARP_EDGES: Self = Self(((1 << 16)) as i32);
    pub const MOD_LINEART_USE_CUSTOM_CAMERA: Self = Self(((1 << 17)) as i32);
    pub const MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR: Self = Self(((1 << 18)) as i32);
    pub const MOD_LINEART_USE_BACK_FACE_CULLING: Self = Self(((1 << 19)) as i32);
    pub const MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING: Self = Self(((1 << 20)) as i32);
    pub const MOD_LINEART_CHAIN_PRESERVE_DETAILS: Self = Self(((1 << 22)) as i32);
    pub const MOD_LINEART_SHADOW_USE_SILHOUETTE: Self = Self(((1 << 24)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLineartMainFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLineartMainFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLineartMainFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLineartMainFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_LINEART_INTERSECTION_AS_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_INTERSECTION_AS_CONTOUR;
pub const MOD_LINEART_EVERYTHING_AS_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_EVERYTHING_AS_CONTOUR;
pub const MOD_LINEART_ALLOW_DUPLI_OBJECTS: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_DUPLI_OBJECTS;
pub const MOD_LINEART_ALLOW_OVERLAPPING_EDGES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_OVERLAPPING_EDGES;
pub const MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES;
pub const MOD_LINEART_LOOSE_AS_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_LOOSE_AS_CONTOUR;
pub const MOD_LINEART_INVERT_SOURCE_VGROUP: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_INVERT_SOURCE_VGROUP;
pub const MOD_LINEART_MATCH_OUTPUT_VGROUP: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_MATCH_OUTPUT_VGROUP;
pub const MOD_LINEART_FILTER_FACE_MARK: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK;
pub const MOD_LINEART_FILTER_FACE_MARK_INVERT: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_INVERT;
pub const MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES;
pub const MOD_LINEART_CHAIN_LOOSE_EDGES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_CHAIN_LOOSE_EDGES;
pub const MOD_LINEART_CHAIN_GEOMETRY_SPACE: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_CHAIN_GEOMETRY_SPACE;
pub const MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES;
pub const MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES;
pub const MOD_LINEART_USE_CREASE_ON_SHARP_EDGES: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_CREASE_ON_SHARP_EDGES;
pub const MOD_LINEART_USE_CUSTOM_CAMERA: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_CUSTOM_CAMERA;
pub const MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR;
pub const MOD_LINEART_USE_BACK_FACE_CULLING: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_BACK_FACE_CULLING;
pub const MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING;
pub const MOD_LINEART_CHAIN_PRESERVE_DETAILS: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_CHAIN_PRESERVE_DETAILS;
pub const MOD_LINEART_SHADOW_USE_SILHOUETTE: eLineartMainFlags = eLineartMainFlags::MOD_LINEART_SHADOW_USE_SILHOUETTE;

/// DNA enumeration `eNoiseGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eNoiseGpencil_Flag(pub i32);
impl eNoiseGpencil_Flag {
    pub const GP_NOISE_USE_RANDOM: Self = Self(((1 << 0)) as i32);
    pub const GP_NOISE_MOD_LOCATION: Self = Self(((1 << 1)) as i32);
    pub const GP_NOISE_MOD_STRENGTH: Self = Self(((1 << 2)) as i32);
    pub const GP_NOISE_MOD_THICKNESS: Self = Self(((1 << 3)) as i32);
    pub const GP_NOISE_FULL_STROKE: Self = Self(((1 << 4)) as i32);
    pub const GP_NOISE_CUSTOM_CURVE: Self = Self(((1 << 5)) as i32);
    pub const GP_NOISE_INVERT_LAYER: Self = Self(((1 << 6)) as i32);
    pub const GP_NOISE_INVERT_PASS: Self = Self(((1 << 7)) as i32);
    pub const GP_NOISE_INVERT_VGROUP: Self = Self(((1 << 8)) as i32);
    pub const GP_NOISE_MOD_UV: Self = Self(((1 << 9)) as i32);
    pub const GP_NOISE_INVERT_LAYERPASS: Self = Self(((1 << 10)) as i32);
    pub const GP_NOISE_INVERT_MATERIAL: Self = Self(((1 << 11)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNoiseGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNoiseGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNoiseGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNoiseGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_NOISE_USE_RANDOM: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_USE_RANDOM;
pub const GP_NOISE_MOD_LOCATION: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_MOD_LOCATION;
pub const GP_NOISE_MOD_STRENGTH: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_MOD_STRENGTH;
pub const GP_NOISE_MOD_THICKNESS: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_MOD_THICKNESS;
pub const GP_NOISE_FULL_STROKE: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_FULL_STROKE;
pub const GP_NOISE_CUSTOM_CURVE: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_CUSTOM_CURVE;
pub const GP_NOISE_INVERT_LAYER: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_INVERT_LAYER;
pub const GP_NOISE_INVERT_PASS: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_INVERT_PASS;
pub const GP_NOISE_INVERT_VGROUP: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_INVERT_VGROUP;
pub const GP_NOISE_MOD_UV: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_MOD_UV;
pub const GP_NOISE_INVERT_LAYERPASS: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_INVERT_LAYERPASS;
pub const GP_NOISE_INVERT_MATERIAL: eNoiseGpencil_Flag = eNoiseGpencil_Flag::GP_NOISE_INVERT_MATERIAL;

/// DNA enumeration `eArrayGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eArrayGpencil_Flag(pub i32);
impl eArrayGpencil_Flag {
    pub const GP_ARRAY_INVERT_LAYER: Self = Self(((1 << 2)) as i32);
    pub const GP_ARRAY_INVERT_PASS: Self = Self(((1 << 3)) as i32);
    pub const GP_ARRAY_INVERT_LAYERPASS: Self = Self(((1 << 5)) as i32);
    pub const GP_ARRAY_INVERT_MATERIAL: Self = Self(((1 << 6)) as i32);
    pub const GP_ARRAY_USE_OFFSET: Self = Self(((1 << 7)) as i32);
    pub const GP_ARRAY_USE_RELATIVE: Self = Self(((1 << 8)) as i32);
    pub const GP_ARRAY_USE_OB_OFFSET: Self = Self(((1 << 9)) as i32);
    pub const GP_ARRAY_UNIFORM_RANDOM_SCALE: Self = Self(((1 << 10)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eArrayGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eArrayGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eArrayGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eArrayGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_ARRAY_INVERT_LAYER: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_INVERT_LAYER;
pub const GP_ARRAY_INVERT_PASS: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_INVERT_PASS;
pub const GP_ARRAY_INVERT_LAYERPASS: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_INVERT_LAYERPASS;
pub const GP_ARRAY_INVERT_MATERIAL: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_INVERT_MATERIAL;
pub const GP_ARRAY_USE_OFFSET: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_USE_OFFSET;
pub const GP_ARRAY_USE_RELATIVE: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_USE_RELATIVE;
pub const GP_ARRAY_USE_OB_OFFSET: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_USE_OB_OFFSET;
pub const GP_ARRAY_UNIFORM_RANDOM_SCALE: eArrayGpencil_Flag = eArrayGpencil_Flag::GP_ARRAY_UNIFORM_RANDOM_SCALE;

/// DNA enumeration `eLengthGpencil_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLengthGpencil_Flag(pub i32);
impl eLengthGpencil_Flag {
    pub const GP_LENGTH_INVERT_LAYER: Self = Self(((1 << 0)) as i32);
    pub const GP_LENGTH_INVERT_PASS: Self = Self(((1 << 1)) as i32);
    pub const GP_LENGTH_INVERT_LAYERPASS: Self = Self(((1 << 2)) as i32);
    pub const GP_LENGTH_INVERT_MATERIAL: Self = Self(((1 << 3)) as i32);
    pub const GP_LENGTH_USE_CURVATURE: Self = Self(((1 << 4)) as i32);
    pub const GP_LENGTH_INVERT_CURVATURE: Self = Self(((1 << 5)) as i32);
    pub const GP_LENGTH_USE_RANDOM: Self = Self(((1 << 6)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLengthGpencil_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLengthGpencil_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLengthGpencil_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLengthGpencil_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_LENGTH_INVERT_LAYER: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_INVERT_LAYER;
pub const GP_LENGTH_INVERT_PASS: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_INVERT_PASS;
pub const GP_LENGTH_INVERT_LAYERPASS: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_INVERT_LAYERPASS;
pub const GP_LENGTH_INVERT_MATERIAL: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_INVERT_MATERIAL;
pub const GP_LENGTH_USE_CURVATURE: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_USE_CURVATURE;
pub const GP_LENGTH_INVERT_CURVATURE: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_INVERT_CURVATURE;
pub const GP_LENGTH_USE_RANDOM: eLengthGpencil_Flag = eLengthGpencil_Flag::GP_LENGTH_USE_RANDOM;

/// DNA enumeration `eArmature_DeformFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eArmature_DeformFlag(pub i16);
impl eArmature_DeformFlag {
    pub const ARM_DEF_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const ARM_DEF_ENVELOPE: Self = Self(((1 << 1)) as i16);
    pub const ARM_DEF_QUATERNION: Self = Self(((1 << 2)) as i16);
    pub const ARM_DEF_B_BONE_REST: Self = Self(((1 << 3)) as i16);
    pub const ARM_DEF_INVERT_VGROUP: Self = Self(((1 << 4)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eArmature_DeformFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eArmature_DeformFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eArmature_DeformFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eArmature_DeformFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ARM_DEF_VGROUP: eArmature_DeformFlag = eArmature_DeformFlag::ARM_DEF_VGROUP;
pub const ARM_DEF_ENVELOPE: eArmature_DeformFlag = eArmature_DeformFlag::ARM_DEF_ENVELOPE;
pub const ARM_DEF_QUATERNION: eArmature_DeformFlag = eArmature_DeformFlag::ARM_DEF_QUATERNION;
pub const ARM_DEF_B_BONE_REST: eArmature_DeformFlag = eArmature_DeformFlag::ARM_DEF_B_BONE_REST;
pub const ARM_DEF_INVERT_VGROUP: eArmature_DeformFlag = eArmature_DeformFlag::ARM_DEF_INVERT_VGROUP;

/// DNA enumeration `eGp_Vertex_Mode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eGp_Vertex_Mode(pub i32);
impl eGp_Vertex_Mode {
    pub const GPPAINT_MODE_STROKE: Self = Self((0) as i32);
    pub const GPPAINT_MODE_FILL: Self = Self((1) as i32);
    pub const GPPAINT_MODE_BOTH: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eGp_Vertex_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGp_Vertex_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGp_Vertex_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGp_Vertex_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GPPAINT_MODE_STROKE: eGp_Vertex_Mode = eGp_Vertex_Mode::GPPAINT_MODE_STROKE;
pub const GPPAINT_MODE_FILL: eGp_Vertex_Mode = eGp_Vertex_Mode::GPPAINT_MODE_FILL;
pub const GPPAINT_MODE_BOTH: eGp_Vertex_Mode = eGp_Vertex_Mode::GPPAINT_MODE_BOTH;

/// DNA enumeration `eTextureGpencil_Fit` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eTextureGpencil_Fit(pub i16);
impl eTextureGpencil_Fit {
    pub const GP_TEX_FIT_STROKE: Self = Self((0) as i16);
    pub const GP_TEX_CONSTANT_LENGTH: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eTextureGpencil_Fit { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eTextureGpencil_Fit { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eTextureGpencil_Fit { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eTextureGpencil_Fit { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GP_TEX_FIT_STROKE: eTextureGpencil_Fit = eTextureGpencil_Fit::GP_TEX_FIT_STROKE;
pub const GP_TEX_CONSTANT_LENGTH: eTextureGpencil_Fit = eTextureGpencil_Fit::GP_TEX_CONSTANT_LENGTH;

/// DNA enumeration `eShrinkwrap_Type` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eShrinkwrap_Type(pub i16);
impl eShrinkwrap_Type {
    pub const MOD_SHRINKWRAP_NEAREST_SURFACE: Self = Self((0) as i16);
    pub const MOD_SHRINKWRAP_PROJECT: Self = Self((1) as i16);
    pub const MOD_SHRINKWRAP_NEAREST_VERTEX: Self = Self((2) as i16);
    pub const MOD_SHRINKWRAP_TARGET_PROJECT: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eShrinkwrap_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrap_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_SHRINKWRAP_NEAREST_SURFACE: eShrinkwrap_Type = eShrinkwrap_Type::MOD_SHRINKWRAP_NEAREST_SURFACE;
pub const MOD_SHRINKWRAP_PROJECT: eShrinkwrap_Type = eShrinkwrap_Type::MOD_SHRINKWRAP_PROJECT;
pub const MOD_SHRINKWRAP_NEAREST_VERTEX: eShrinkwrap_Type = eShrinkwrap_Type::MOD_SHRINKWRAP_NEAREST_VERTEX;
pub const MOD_SHRINKWRAP_TARGET_PROJECT: eShrinkwrap_Type = eShrinkwrap_Type::MOD_SHRINKWRAP_TARGET_PROJECT;

/// DNA enumeration `eShrinkwrap_Opts` (underlying `u8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eShrinkwrap_Opts(pub u8);
impl eShrinkwrap_Opts {
    pub const MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR: Self = Self(((1 << 0)) as u8);
    pub const MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR: Self = Self(((1 << 1)) as u8);
    pub const MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE: Self = Self(((1 << 3)) as u8);
    pub const MOD_SHRINKWRAP_CULL_TARGET_BACKFACE: Self = Self(((1 << 4)) as u8);
    pub const MOD_SHRINKWRAP_KEEP_ABOVE_SURFACE: Self = Self(((1 << 5)) as u8);
    pub const MOD_SHRINKWRAP_INVERT_VGROUP: Self = Self(((1 << 6)) as u8);
    pub const MOD_SHRINKWRAP_INVERT_CULL_TARGET: Self = Self(((1 << 7)) as u8);
    pub const fn from_raw(raw: u8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eShrinkwrap_Opts { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eShrinkwrap_Opts { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eShrinkwrap_Opts { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eShrinkwrap_Opts { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR;
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR;
pub const MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE;
pub const MOD_SHRINKWRAP_CULL_TARGET_BACKFACE: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_CULL_TARGET_BACKFACE;
pub const MOD_SHRINKWRAP_KEEP_ABOVE_SURFACE: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_KEEP_ABOVE_SURFACE;
pub const MOD_SHRINKWRAP_INVERT_VGROUP: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_INVERT_VGROUP;
pub const MOD_SHRINKWRAP_INVERT_CULL_TARGET: eShrinkwrap_Opts = eShrinkwrap_Opts::MOD_SHRINKWRAP_INVERT_CULL_TARGET;

/// DNA struct `GpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpencilModifierData {
    pub next: *mut GpencilModifierData,
    pub prev: *mut GpencilModifierData,
    pub r#type: GpencilModifierType,
    pub mode: GpencilModifierMode,
    pub _pad0: [i8; 4],
    pub flag: GpencilModifierFlag,
    pub ui_expand_flag: i16,
    pub name: [i8; 64],
    pub error: *mut i8,
}
impl Default for GpencilModifierData {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: GpencilModifierType::eGpencilModifierType_None,
            mode: Default::default(),
            _pad0: [0; 4],
            flag: Default::default(),
            ui_expand_flag: 0,
            name: [0; 64],
            error: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `NoiseGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: i32,
    pub factor: f32,
    pub factor_strength: f32,
    pub factor_thickness: f32,
    pub factor_uvs: f32,
    pub noise_scale: f32,
    pub noise_offset: f32,
    pub noise_mode: i16,
    pub _pad: [i8; 2],
    pub step: i32,
    pub layer_pass: i32,
    pub seed: i32,
    pub curve_intensity: *mut CurveMapping,
}
impl Default for NoiseGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: GP_NOISE_FULL_STROKE.0 | GP_NOISE_USE_RANDOM.0,
            factor: 0.5f32,
            factor_strength: 0.0f32,
            factor_thickness: 0.0f32,
            factor_uvs: 0.0f32,
            noise_scale: 0.0f32,
            noise_offset: 0.0f32,
            noise_mode: 0,
            _pad: [0; 2],
            step: 4,
            layer_pass: 0,
            seed: 1,
            curve_intensity: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `SubdivGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubdivGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub pass_index: i32,
    pub flag: eSubdivGpencil_Flag,
    pub level: i32,
    pub layer_pass: i32,
    pub r#type: eSubdivGpencil_Type,
    pub _pad: [i8; 6],
}
impl Default for SubdivGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            level: 1,
            layer_pass: 0,
            r#type: eSubdivGpencil_Type::GP_SUBDIV_CATMULL,
            _pad: [0; 6],
        }
    }
}

/// DNA struct `ThickGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThickGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eThickGpencil_Flag,
    pub thickness_fac: f32,
    pub thickness: i32,
    pub layer_pass: i32,
    pub _pad: [i8; 4],
    pub curve_thickness: *mut CurveMapping,
}
impl Default for ThickGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            thickness_fac: 1.0f32,
            thickness: 30,
            layer_pass: 0,
            _pad: [0; 4],
            curve_thickness: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `TimeGpencilModifierSegment`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeGpencilModifierSegment {
    pub name: [i8; 64],
    pub gpmd: *mut TimeGpencilModifierData,
    pub seg_start: i32,
    pub seg_end: i32,
    pub seg_mode: eTimeGpencil_Seg_Mode,
    pub seg_repeat: i32,
}
impl Default for TimeGpencilModifierSegment {
    fn default() -> Self {
        Self {
            name: [0; 64],
            gpmd: core::ptr::null_mut(),
            seg_start: 1,
            seg_end: 2,
            seg_mode: eTimeGpencil_Seg_Mode::GP_TIME_SEG_MODE_NORMAL,
            seg_repeat: 1,
        }
    }
}

/// DNA struct `TimeGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub layer_pass: i32,
    pub flag: eTimeGpencil_Flag,
    pub offset: i32,
    pub frame_scale: f32,
    pub mode: eTimeGpencil_Mode,
    pub sfra: i32,
    pub efra: i32,
    pub _pad: [i8; 4],
    pub segments: *mut TimeGpencilModifierSegment,
    pub segments_len: i32,
    pub segment_active_index: i32,
}
impl Default for TimeGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            layer_pass: 0,
            flag: eTimeGpencil_Flag::GP_TIME_KEEP_LOOP,
            offset: 1,
            frame_scale: 1.0f32,
            mode: eTimeGpencil_Mode::GP_TIME_MODE_NORMAL,
            sfra: 1,
            efra: 250,
            _pad: [0; 4],
            segments: core::ptr::null_mut(),
            segments_len: 1,
            segment_active_index: 0,
        }
    }
}

/// DNA struct `ColorGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub pass_index: i32,
    pub flag: eColorGpencil_Flag,
    pub hsv: [f32; 3],
    pub modify_color: eModifyColorGpencil_Flag,
    pub _pad: [i8; 3],
    pub layer_pass: i32,
    pub _pad1: [i8; 4],
    pub curve_intensity: *mut CurveMapping,
}
impl Default for ColorGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            hsv: [0.5f32, 1.0f32, 1.0f32],
            modify_color: eModifyColorGpencil_Flag::GP_MODIFY_COLOR_BOTH,
            _pad: [0; 3],
            layer_pass: 0,
            _pad1: [0; 4],
            curve_intensity: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `OpacityGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpacityGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eOpacityGpencil_Flag,
    pub factor: f32,
    pub modify_color: eModifyColorGpencil_Flag,
    pub _pad: [i8; 3],
    pub layer_pass: i32,
    pub hardness: f32,
    pub curve_intensity: *mut CurveMapping,
}
impl Default for OpacityGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            factor: 1.0f32,
            modify_color: eModifyColorGpencil_Flag::GP_MODIFY_COLOR_BOTH,
            _pad: [0; 3],
            layer_pass: 0,
            hardness: 1.0f32,
            curve_intensity: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `OutlineGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutlineGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub object: *mut Object,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub pass_index: i32,
    pub flag: eOutlineGpencil_Flag,
    pub thickness: i32,
    pub sample_length: f32,
    pub subdiv: i32,
    pub layer_pass: i32,
    pub outline_material: *mut Material,
}
impl Default for OutlineGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            pass_index: 0,
            flag: eOutlineGpencil_Flag::GP_OUTLINE_KEEP_SHAPE,
            thickness: 1,
            sample_length: 0.0f32,
            subdiv: 3,
            layer_pass: 0,
            outline_material: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `ArrayGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrayGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub object: *mut Object,
    pub material: *mut Material,
    pub count: i32,
    pub flag: i32,
    pub offset: [f32; 3],
    pub shift: [f32; 3],
    pub rnd_offset: [f32; 3],
    pub rnd_rot: [f32; 3],
    pub rnd_scale: [f32; 3],
    pub _pad: [i8; 4],
    pub seed: i32,
    pub pass_index: i32,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub mat_rpl: i32,
    pub layer_pass: i32,
}
impl Default for ArrayGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            count: 2,
            flag: GP_ARRAY_USE_RELATIVE.0,
            offset: [0.0f32, 0.0f32, 0.0f32],
            shift: [1.0f32, 0.0f32, 0.0f32],
            rnd_offset: [0.0f32, 0.0f32, 0.0f32],
            rnd_rot: [0.0f32, 0.0f32, 0.0f32],
            rnd_scale: [0.0f32, 0.0f32, 0.0f32],
            _pad: [0; 4],
            seed: 1,
            pass_index: 0,
            layername: [0; 64],
            materialname: [0; 64],
            mat_rpl: 0,
            layer_pass: 0,
        }
    }
}

/// DNA struct `BuildGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub pass_index: i32,
    pub materialname: [i8; 64],
    pub layer_pass: i32,
    pub start_frame: f32,
    pub end_frame: f32,
    pub start_delay: f32,
    pub length: f32,
    pub flag: eBuildGpencil_Flag,
    pub mode: eBuildGpencil_Mode,
    pub transition: eBuildGpencil_Transition,
    pub time_alignment: eBuildGpencil_TimeAlignment,
    pub speed_fac: f32,
    pub speed_maxgap: f32,
    pub time_mode: eBuildGpencil_TimeMode,
    pub _pad: [i8; 6],
    pub object: *mut Object,
    pub percentage_fac: f32,
    pub fade_fac: f32,
    pub target_vgname: [i8; 64],
    pub fade_opacity_strength: f32,
    pub fade_thickness_strength: f32,
}
impl Default for BuildGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            pass_index: 0,
            materialname: [0; 64],
            layer_pass: 0,
            start_frame: 1.0,
            end_frame: 125.0,
            start_delay: 0.0f32,
            length: 100.0f32,
            flag: Default::default(),
            mode: eBuildGpencil_Mode::GP_BUILD_MODE_SEQUENTIAL,
            transition: eBuildGpencil_Transition::GP_BUILD_TRANSITION_GROW,
            time_alignment: eBuildGpencil_TimeAlignment::GP_BUILD_TIMEALIGN_START,
            speed_fac: 1.2f32,
            speed_maxgap: 0.5f32,
            time_mode: eBuildGpencil_TimeMode::GP_BUILD_TIMEMODE_FRAMES,
            _pad: [0; 6],
            object: core::ptr::null_mut(),
            percentage_fac: 0.0f32,
            fade_fac: 0.0,
            target_vgname: [0; 64],
            fade_opacity_strength: 0.0,
            fade_thickness_strength: 0.0,
        }
    }
}

/// DNA struct `LatticeGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub object: *mut Object,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eLatticeGpencil_Flag,
    pub strength: f32,
    pub layer_pass: i32,
    pub cache_data: *mut LatticeDeformData,
}
impl Default for LatticeGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            strength: 1.0f32,
            layer_pass: 0,
            cache_data: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LengthGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LengthGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub pass_index: i32,
    pub flag: i32,
    pub layer_pass: i32,
    pub start_fac: f32,
    pub end_fac: f32,
    pub rand_start_fac: f32,
    pub rand_end_fac: f32,
    pub rand_offset: f32,
    pub overshoot_fac: f32,
    pub seed: i32,
    pub step: i32,
    pub mode: i32,
    pub _pad: [i8; 4],
    pub point_density: f32,
    pub segment_influence: f32,
    pub max_angle: f32,
}
impl Default for LengthGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            pass_index: 0,
            flag: GP_LENGTH_USE_CURVATURE.0,
            layer_pass: 0,
            start_fac: 0.1f32,
            end_fac: 0.1f32,
            rand_start_fac: 0.0f32,
            rand_end_fac: 0.0f32,
            rand_offset: 0.0f32,
            overshoot_fac: 0.1f32,
            seed: 0,
            step: 4,
            mode: 0,
            _pad: [0; 4],
            point_density: 30.0f32,
            segment_influence: 0.0f32,
            max_angle: (170.0f32 * (core::f32::consts::PI / 180.0)),
        }
    }
}

/// DNA struct `DashGpencilModifierSegment`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashGpencilModifierSegment {
    pub name: [i8; 64],
    pub dmd: *mut DashGpencilModifierData,
    pub dash: i32,
    pub gap: i32,
    pub radius: f32,
    pub opacity: f32,
    pub mat_nr: i32,
    pub flag: i32,
}
impl Default for DashGpencilModifierSegment {
    fn default() -> Self {
        Self {
            name: [0; 64],
            dmd: core::ptr::null_mut(),
            dash: 2,
            gap: 1,
            radius: 1.0f32,
            opacity: 1.0f32,
            mat_nr: -1,
            flag: 0,
        }
    }
}

/// DNA struct `DashGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub pass_index: i32,
    pub flag: eDashGpencil_Flag,
    pub layer_pass: i32,
    pub dash_offset: i32,
    pub segments: *mut DashGpencilModifierSegment,
    pub segments_len: i32,
    pub segment_active_index: i32,
}
impl Default for DashGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            layer_pass: 0,
            dash_offset: 0,
            segments: core::ptr::null_mut(),
            segments_len: 1,
            segment_active_index: 0,
        }
    }
}

/// DNA struct `MirrorGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MirrorGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub object: *mut Object,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub pass_index: i32,
    pub flag: eMirrorGpencil_Flag,
    pub layer_pass: i32,
    pub _pad: [i8; 4],
}
impl Default for MirrorGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            pass_index: 0,
            flag: eMirrorGpencil_Flag::GP_MIRROR_AXIS_X,
            layer_pass: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `HookGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HookGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub object: *mut Object,
    pub material: *mut Material,
    pub subtarget: [i8; 64],
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub layer_pass: i32,
    pub _pad: [i8; 4],
    pub flag: eHookGpencil_Flag,
    pub falloff_type: eHookGpencil_Falloff,
    pub _pad1: [i8; 3],
    pub parentinv: [[f32; 4]; 4],
    pub cent: [f32; 3],
    pub falloff: f32,
    pub force: f32,
    pub curfalloff: *mut CurveMapping,
}
impl Default for HookGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            subtarget: [0; 64],
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            layer_pass: 0,
            _pad: [0; 4],
            flag: Default::default(),
            falloff_type: eHookGpencil_Falloff::eGPHook_Falloff_Smooth,
            _pad1: [0; 3],
            parentinv: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            cent: [0.0f32, 0.0f32, 0.0f32],
            falloff: 0.0f32,
            force: 0.5f32,
            curfalloff: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `SimplifyGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimplifyGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub pass_index: i32,
    pub flag: eSimplifyGpencil_Flag,
    pub factor: f32,
    pub mode: eSimplifyGpencil_Mode,
    pub step: i16,
    pub layer_pass: i32,
    pub length: f32,
    pub sharp_threshold: f32,
    pub distance: f32,
}
impl Default for SimplifyGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            factor: 0.0f32,
            mode: eSimplifyGpencil_Mode::GP_SIMPLIFY_FIXED,
            step: 1,
            layer_pass: 0,
            length: 0.1f32,
            sharp_threshold: 0.0,
            distance: 0.1f32,
        }
    }
}

/// DNA struct `OffsetGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffsetGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eOffsetGpencil_Flag,
    pub loc: [f32; 3],
    pub rot: [f32; 3],
    pub scale: [f32; 3],
    pub rnd_offset: [f32; 3],
    pub rnd_rot: [f32; 3],
    pub rnd_scale: [f32; 3],
    pub seed: i32,
    pub mode: eOffsetGpencil_Mode,
    pub stroke_step: i32,
    pub stroke_start_offset: i32,
    pub layer_pass: i32,
    pub _pad: [i8; 4],
}
impl Default for OffsetGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            loc: [0.0f32, 0.0f32, 0.0f32],
            rot: [0.0f32, 0.0f32, 0.0f32],
            scale: [0.0f32, 0.0f32, 0.0f32],
            rnd_offset: [0.0; 3],
            rnd_rot: [0.0; 3],
            rnd_scale: [0.0; 3],
            seed: 0,
            mode: eOffsetGpencil_Mode::GP_OFFSET_RANDOM,
            stroke_step: 1,
            stroke_start_offset: 0,
            layer_pass: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `SmoothGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmoothGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eSmoothGpencil_Flag,
    pub factor: f32,
    pub step: i32,
    pub layer_pass: i32,
    pub _pad1: [i8; 4],
    pub curve_intensity: *mut CurveMapping,
}
impl Default for SmoothGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: eSmoothGpencil_Flag::GP_SMOOTH_MOD_LOCATION,
            factor: 1.0f32,
            step: 1,
            layer_pass: 0,
            _pad1: [0; 4],
            curve_intensity: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `ArmatureGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmatureGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub deformflag: i16,
    pub multi: i16,
    pub _pad: i32,
    pub object: *mut Object,
    pub vert_coords_prev: *mut [f32; 3],
    pub vgname: [i8; 64],
}
impl Default for ArmatureGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            deformflag: ARM_DEF_VGROUP.0,
            multi: 0,
            _pad: 0,
            object: core::ptr::null_mut(),
            vert_coords_prev: core::ptr::null_mut(),
            vgname: [0; 64],
        }
    }
}

/// DNA struct `MultiplyGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MultiplyGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub pass_index: i32,
    pub flag: i32,
    pub layer_pass: i32,
    pub flags: eMultiplyGpencil_Flag,
    pub duplications: i32,
    pub distance: f32,
    pub offset: f32,
    pub fading_center: f32,
    pub fading_thickness: f32,
    pub fading_opacity: f32,
}
impl Default for MultiplyGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            pass_index: 0,
            flag: 0,
            layer_pass: 0,
            flags: Default::default(),
            duplications: 3,
            distance: 0.1f32,
            offset: 0.0f32,
            fading_center: 0.5f32,
            fading_thickness: 0.5f32,
            fading_opacity: 0.5f32,
        }
    }
}

/// DNA struct `TintGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TintGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub object: *mut Object,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub layer_pass: i32,
    pub flag: eTintGpencil_Flag,
    pub mode: i32,
    pub factor: f32,
    pub radius: f32,
    pub rgb: [f32; 3],
    pub r#type: eTintGpencil_Type,
    pub curve_intensity: *mut CurveMapping,
    pub colorband: *mut ColorBand,
}
impl Default for TintGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            layer_pass: 0,
            flag: Default::default(),
            mode: GPPAINT_MODE_BOTH.0,
            factor: 0.5f32,
            radius: 1.0f32,
            rgb: [1.0f32, 1.0f32, 1.0f32],
            r#type: eTintGpencil_Type::GP_TINT_UNIFORM,
            curve_intensity: core::ptr::null_mut(),
            colorband: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `TextureGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub materialname: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eTextureGpencil_Flag,
    pub uv_offset: f32,
    pub uv_scale: f32,
    pub fill_rotation: f32,
    pub fill_offset: [f32; 2],
    pub fill_scale: f32,
    pub layer_pass: i32,
    pub fit_method: i16,
    pub mode: eTextureGpencil_Mode,
    pub alignment_rotation: f32,
    pub _pad: [i8; 4],
}
impl Default for TextureGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            materialname: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            uv_offset: 0.0f32,
            uv_scale: 1.0f32,
            fill_rotation: 0.0f32,
            fill_offset: [0.0f32, 0.0f32],
            fill_scale: 1.0f32,
            layer_pass: 0,
            fit_method: GP_TEX_CONSTANT_LENGTH.0,
            mode: eTextureGpencil_Mode::STROKE,
            alignment_rotation: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `WeightProxGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightProxGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub target_vgname: [i8; 64],
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eWeightGpencil_Flag,
    pub min_weight: f32,
    pub layer_pass: i32,
    pub dist_start: f32,
    pub dist_end: f32,
    pub object: *mut Object,
}
impl Default for WeightProxGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target_vgname: [0; 64],
            material: core::ptr::null_mut(),
            layername: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            min_weight: 0.0,
            layer_pass: 0,
            dist_start: 0.0f32,
            dist_end: 20.0f32,
            object: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `WeightAngleGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightAngleGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub target_vgname: [i8; 64],
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eWeightGpencil_Flag,
    pub min_weight: f32,
    pub layer_pass: i32,
    pub axis: i16,
    pub space: i16,
    pub angle: f32,
}
impl Default for WeightAngleGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target_vgname: [0; 64],
            material: core::ptr::null_mut(),
            layername: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            min_weight: 0.0,
            layer_pass: 0,
            axis: 1,
            space: 0,
            angle: 0.0,
        }
    }
}

/// DNA struct `LineartGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineartGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub edge_types: u16,
    pub source_type: i8,
    pub use_multiple_levels: i8,
    pub level_start: i16,
    pub level_end: i16,
    pub source_camera: *mut Object,
    pub light_contour_object: *mut Object,
    pub source_object: *mut Object,
    pub source_collection: *mut Collection,
    pub target_material: *mut Material,
    pub target_layer: [i8; 64],
    pub source_vertex_group: [i8; 64],
    pub vgname: [i8; 64],
    pub overscan: f32,
    pub shadow_camera_fov: f32,
    pub shadow_camera_size: f32,
    pub shadow_camera_near: f32,
    pub shadow_camera_far: f32,
    pub opacity: f32,
    pub thickness: i16,
    pub mask_switches: u8,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub shadow_selection: u8,
    pub silhouette_selection: u8,
    pub _pad: [i8; 1],
    pub crease_threshold: f32,
    pub angle_splitting_threshold: f32,
    pub chain_smooth_tolerance: f32,
    pub chaining_image_threshold: f32,
    pub calculation_flags: eLineartMainFlags,
    pub flags: eLineArtGPencilModifierFlags,
    pub stroke_depth_offset: f32,
    pub level_start_override: i8,
    pub level_end_override: i8,
    pub edge_types_override: i16,
    pub shadow_selection_override: i8,
    pub shadow_use_silhouette_override: i8,
    pub _pad2: [i8; 6],
    pub cache: *mut LineartCache,
    pub la_data_ptr: *mut LineartData,
}
impl Default for LineartGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            edge_types: (55),
            source_type: 0,
            use_multiple_levels: 0,
            level_start: 0,
            level_end: 0,
            source_camera: core::ptr::null_mut(),
            light_contour_object: core::ptr::null_mut(),
            source_object: core::ptr::null_mut(),
            source_collection: core::ptr::null_mut(),
            target_material: core::ptr::null_mut(),
            target_layer: [0; 64],
            source_vertex_group: [0; 64],
            vgname: [0; 64],
            overscan: 0.1f32,
            shadow_camera_fov: 0.0,
            shadow_camera_size: 200.0f32,
            shadow_camera_near: 0.1f32,
            shadow_camera_far: 200.0f32,
            opacity: 1.0f32,
            thickness: 25,
            mask_switches: 0,
            material_mask_bits: 0,
            intersection_mask: 0,
            shadow_selection: 0,
            silhouette_selection: 0,
            _pad: [0; 1],
            crease_threshold: (140.0f32 * (core::f32::consts::PI / 180.0)),
            angle_splitting_threshold: 0.0f32,
            chain_smooth_tolerance: 0.0f32,
            chaining_image_threshold: 0.001f32,
            calculation_flags: eLineartMainFlags((MOD_LINEART_ALLOW_DUPLI_OBJECTS.0 | MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES.0 | MOD_LINEART_USE_CREASE_ON_SHARP_EDGES.0 | MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR.0 | MOD_LINEART_MATCH_OUTPUT_VGROUP.0) as i32),
            flags: Default::default(),
            stroke_depth_offset: 0.05,
            level_start_override: 0,
            level_end_override: 0,
            edge_types_override: 0,
            shadow_selection_override: 0,
            shadow_use_silhouette_override: 0,
            _pad2: [0; 6],
            cache: core::ptr::null_mut(),
            la_data_ptr: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `ShrinkwrapGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShrinkwrapGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub target: *mut Object,
    pub aux_target: *mut Object,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eShrinkwrapGpencil_Flag,
    pub layer_pass: i32,
    pub keep_dist: f32,
    pub shrink_type: i16,
    pub shrink_opts: i8,
    pub shrink_mode: i8,
    pub proj_limit: f32,
    pub proj_axis: i8,
    pub subsurf_levels: i8,
    pub _pad: [i8; 6],
    pub smooth_factor: f32,
    pub smooth_step: i32,
    pub cache_data: *mut ShrinkwrapTreeData,
}
impl Default for ShrinkwrapGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target: core::ptr::null_mut(),
            aux_target: core::ptr::null_mut(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            layer_pass: 0,
            keep_dist: 0.05f32,
            shrink_type: MOD_SHRINKWRAP_NEAREST_SURFACE.0,
            shrink_opts: MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR.0 as i8,
            shrink_mode: 0,
            proj_limit: 0.0f32,
            proj_axis: 0,
            subsurf_levels: 0,
            _pad: [0; 6],
            smooth_factor: 0.05f32,
            smooth_step: 1,
            cache_data: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `EnvelopeGpencilModifierData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvelopeGpencilModifierData {
    pub modifier: GpencilModifierData,
    pub material: *mut Material,
    pub layername: [i8; 64],
    pub vgname: [i8; 64],
    pub pass_index: i32,
    pub flag: eEnvelopeGpencil_Flag,
    pub mode: eEnvelopeGpencil_Mode,
    pub mat_nr: i32,
    pub thickness: f32,
    pub strength: f32,
    pub skip: i32,
    pub layer_pass: i32,
    pub spread: i32,
    pub _pad: [i8; 4],
}
impl Default for EnvelopeGpencilModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            material: core::ptr::null_mut(),
            layername: [0; 64],
            vgname: [0; 64],
            pass_index: 0,
            flag: Default::default(),
            mode: eEnvelopeGpencil_Mode::GP_ENVELOPE_SEGMENTS,
            mat_nr: -1,
            thickness: 1.0f32,
            strength: 1.0f32,
            skip: 0,
            layer_pass: 0,
            spread: 10,
            _pad: [0; 4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = GpencilModifierData::default();
        let _ = NoiseGpencilModifierData::default();
        let _ = SubdivGpencilModifierData::default();
        let _ = ThickGpencilModifierData::default();
        let _ = TimeGpencilModifierSegment::default();
        let _ = TimeGpencilModifierData::default();
        let _ = ColorGpencilModifierData::default();
        let _ = OpacityGpencilModifierData::default();
        let _ = OutlineGpencilModifierData::default();
        let _ = ArrayGpencilModifierData::default();
        let _ = BuildGpencilModifierData::default();
        let _ = LatticeGpencilModifierData::default();
        let _ = LengthGpencilModifierData::default();
        let _ = DashGpencilModifierSegment::default();
        let _ = DashGpencilModifierData::default();
        let _ = MirrorGpencilModifierData::default();
        let _ = HookGpencilModifierData::default();
        let _ = SimplifyGpencilModifierData::default();
        let _ = OffsetGpencilModifierData::default();
        let _ = SmoothGpencilModifierData::default();
        let _ = ArmatureGpencilModifierData::default();
        let _ = MultiplyGpencilModifierData::default();
        let _ = TintGpencilModifierData::default();
        let _ = TextureGpencilModifierData::default();
        let _ = WeightProxGpencilModifierData::default();
        let _ = WeightAngleGpencilModifierData::default();
        let _ = LineartGpencilModifierData::default();
        let _ = ShrinkwrapGpencilModifierData::default();
        let _ = EnvelopeGpencilModifierData::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_LAYER.to_raw() as i64, 1);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_PASS.to_raw() as i64, 2);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_LAYERPASS.to_raw() as i64, 4);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_MATERIAL.to_raw() as i64, 8);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_USE_CURVATURE.to_raw() as i64, 16);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_INVERT_CURVATURE.to_raw() as i64, 32);
        assert_eq!(eLengthGpencil_Flag::GP_LENGTH_USE_RANDOM.to_raw() as i64, 64);
        assert_eq!(eOutlineGpencil_Flag::GP_OUTLINE_INVERT_LAYER.to_raw() as i64, 1);
        assert_eq!(eOutlineGpencil_Flag::GP_OUTLINE_INVERT_PASS.to_raw() as i64, 2);
        assert_eq!(eOutlineGpencil_Flag::GP_OUTLINE_INVERT_LAYERPASS.to_raw() as i64, 4);
        assert_eq!(eOutlineGpencil_Flag::GP_OUTLINE_INVERT_MATERIAL.to_raw() as i64, 8);
        assert_eq!(eOutlineGpencil_Flag::GP_OUTLINE_KEEP_SHAPE.to_raw() as i64, 16);
        assert_eq!(eTimeGpencil_Flag::GP_TIME_INVERT_LAYER.to_raw() as i64, 1);
        assert_eq!(eTimeGpencil_Flag::GP_TIME_KEEP_LOOP.to_raw() as i64, 2);
        assert_eq!(eTimeGpencil_Flag::GP_TIME_INVERT_LAYERPASS.to_raw() as i64, 4);
        assert_eq!(eTimeGpencil_Flag::GP_TIME_CUSTOM_RANGE.to_raw() as i64, 8);
        assert_eq!(eGp_Vertex_Mode::GPPAINT_MODE_STROKE.to_raw() as i64, 0);
        assert_eq!(eGp_Vertex_Mode::GPPAINT_MODE_FILL.to_raw() as i64, 1);
        assert_eq!(eGp_Vertex_Mode::GPPAINT_MODE_BOTH.to_raw() as i64, 2);
        assert_eq!(eSubdivGpencil_Flag::GP_SUBDIV_INVERT_LAYER.to_raw() as i64, 2);
        assert_eq!(eSubdivGpencil_Flag::GP_SUBDIV_INVERT_PASS.to_raw() as i64, 4);
        assert_eq!(eSubdivGpencil_Flag::GP_SUBDIV_INVERT_LAYERPASS.to_raw() as i64, 8);
        assert_eq!(eSubdivGpencil_Flag::GP_SUBDIV_INVERT_MATERIAL.to_raw() as i64, 16);
        assert_eq!(GpencilModifierType::eGpencilModifierType_None.to_raw() as i64, 0);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Noise.to_raw() as i64, 1);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Subdiv.to_raw() as i64, 2);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Thick.to_raw() as i64, 3);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Tint.to_raw() as i64, 4);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Array.to_raw() as i64, 5);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Build.to_raw() as i64, 6);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Opacity.to_raw() as i64, 7);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Color.to_raw() as i64, 8);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Lattice.to_raw() as i64, 9);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Simplify.to_raw() as i64, 10);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Smooth.to_raw() as i64, 11);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Hook.to_raw() as i64, 12);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Offset.to_raw() as i64, 13);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Mirror.to_raw() as i64, 14);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Armature.to_raw() as i64, 15);
        assert_eq!(GpencilModifierType::eGpencilModifierType_Time.to_raw() as i64, 16);
    }
}

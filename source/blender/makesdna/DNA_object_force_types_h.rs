//! Rust port of upstream Blender DNA header `DNA_object_force_types.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_object_force_types.h";
pub const ORIGINAL_LINES: usize = 415;
pub const STATUS: &str = "written";

/// Build a fixed-size DNA char array from a byte string, zero-padded
/// (the C++ `char name[N] = "..."` initializer).
pub const fn dna_char_array<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < s.len() && i < N { out[i] = s[i]; i += 1; }
    out
}

/// DNA intrusive doubly-linked list head (first/last node handles).
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: Option<Box<T>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBase {
    pub first: Option<Box<OpaqueListNode>>,
    pub last: Option<Box<OpaqueListNode>>,
}
/// Placeholder node type for the untyped `ListBase`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OpaqueListNode { pub _placeholder: [u8; 0] }

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct BodyPoint { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct BodySpring { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Collection { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Object { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct PointCache { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SBScratch { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Tex { pub _placeholder: [u8; 0] }

/// DNA enum `eEffectorWeight_Flag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eEffectorWeight_Flag(pub i16);
impl eEffectorWeight_Flag {
    pub const EFF_WEIGHT_DO_HAIR: Self = Self((1) as i16);
}
impl core::ops::BitOr for eEffectorWeight_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eEffectorWeight_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eEffectorWeight_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eEffectorWeight_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eEffectorWeight_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eEffectorWeight_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ePField_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ePField_Flag(pub i32);
impl ePField_Flag {
    pub const PFIELD_USEMAX: Self = Self((1 << 0) as i32);
    pub const PFIELD_GUIDE_PATH_ADD: Self = Self((1 << 2) as i32);
    pub const PFIELD_PLANAR: Self = Self((1 << 3) as i32);
    pub const PDEFLE_KILL_PART: Self = Self((1 << 4) as i32);
    pub const PFIELD_POSZ: Self = Self((1 << 5) as i32);
    pub const PFIELD_TEX_OBJECT: Self = Self((1 << 6) as i32);
    pub const PFIELD_GLOBAL_CO: Self = Self((1 << 6) as i32);
    pub const PFIELD_TEX_2D: Self = Self((1 << 7) as i32);
    pub const PFIELD_MULTIPLE_SPRINGS: Self = Self((1 << 7) as i32);
    pub const PFIELD_USEMIN: Self = Self((1 << 8) as i32);
    pub const PFIELD_USEMAXR: Self = Self((1 << 9) as i32);
    pub const PFIELD_USEMINR: Self = Self((1 << 10) as i32);
    pub const PFIELD_TEX_ROOTCO: Self = Self((1 << 11) as i32);
    pub const PFIELD_SURFACE: Self = Self((1 << 12) as i32);
    pub const PFIELD_VISIBILITY: Self = Self((1 << 13) as i32);
    pub const PFIELD_DO_LOCATION: Self = Self((1 << 14) as i32);
    pub const PFIELD_DO_ROTATION: Self = Self((1 << 15) as i32);
    pub const PFIELD_GUIDE_PATH_WEIGHT: Self = Self((1 << 16) as i32);
    pub const PFIELD_SMOKE_DENSITY: Self = Self((1 << 17) as i32);
    pub const PFIELD_GRAVITATION: Self = Self((1 << 18) as i32);
    pub const PFIELD_CLOTH_USE_CULLING: Self = Self((1 << 19) as i32);
    pub const PFIELD_CLOTH_USE_NORMAL: Self = Self((1 << 20) as i32);
}
impl core::ops::BitOr for ePField_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePField_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePField_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePField_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ePField_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePField_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ePField_Falloff` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ePField_Falloff(pub i16);
impl ePField_Falloff {
    pub const PFIELD_FALL_SPHERE: Self = Self((0) as i16);
    pub const PFIELD_FALL_TUBE: Self = Self((1) as i16);
    pub const PFIELD_FALL_CONE: Self = Self((2) as i16);
}
impl core::ops::BitOr for ePField_Falloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePField_Falloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePField_Falloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePField_Falloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ePField_Falloff { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePField_Falloff { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ePField_Shape` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ePField_Shape(pub i16);
impl ePField_Shape {
    pub const PFIELD_SHAPE_POINT: Self = Self((0) as i16);
    pub const PFIELD_SHAPE_PLANE: Self = Self((1) as i16);
    pub const PFIELD_SHAPE_SURFACE: Self = Self((2) as i16);
    pub const PFIELD_SHAPE_POINTS: Self = Self((3) as i16);
    pub const PFIELD_SHAPE_LINE: Self = Self((4) as i16);
}
impl core::ops::BitOr for ePField_Shape { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePField_Shape { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePField_Shape { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePField_Shape { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ePField_Shape { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePField_Shape { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ePField_TexMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ePField_TexMode(pub i16);
impl ePField_TexMode {
    pub const PFIELD_TEX_RGB: Self = Self((0) as i16);
    pub const PFIELD_TEX_GRAD: Self = Self((1) as i16);
    pub const PFIELD_TEX_CURL: Self = Self((2) as i16);
}
impl core::ops::BitOr for ePField_TexMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePField_TexMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePField_TexMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePField_TexMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ePField_TexMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePField_TexMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ePField_ZDir` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ePField_ZDir(pub i16);
impl ePField_ZDir {
    pub const PFIELD_Z_BOTH: Self = Self((0) as i16);
    pub const PFIELD_Z_POS: Self = Self((1) as i16);
    pub const PFIELD_Z_NEG: Self = Self((2) as i16);
}
impl core::ops::BitOr for ePField_ZDir { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePField_ZDir { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePField_ZDir { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePField_ZDir { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ePField_ZDir { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePField_ZDir { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSoftBody_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSoftBody_Flag(pub i32);
impl eSoftBody_Flag {
    pub const OB_SB_ENABLE: Self = Self((1 << 0) as i32);
    pub const OB_SB_GOAL: Self = Self((1 << 1) as i32);
    pub const OB_SB_EDGES: Self = Self((1 << 2) as i32);
    pub const OB_SB_QUADS: Self = Self((1 << 3) as i32);
    pub const OB_SB_POSTDEF: Self = Self((1 << 4) as i32);
    pub const OB_SB_SELF: Self = Self((1 << 9) as i32);
    pub const OB_SB_FACECOLL: Self = Self((1 << 10) as i32);
    pub const OB_SB_EDGECOLL: Self = Self((1 << 11) as i32);
    pub const OB_SB_AERO_ANGLE: Self = Self((1 << 14) as i32);
}
impl core::ops::BitOr for eSoftBody_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSoftBody_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSoftBody_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSoftBody_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSoftBody_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSoftBody_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSoftBody_SolverFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSoftBody_SolverFlag(pub i8);
impl eSoftBody_SolverFlag {
    pub const SBSO_MONITOR: Self = Self((1 << 0) as i8);
    pub const SBSO_OLDERR: Self = Self((1 << 1) as i8);
    pub const SBSO_ESTIMATEIPO: Self = Self((1 << 2) as i8);
}
impl core::ops::BitOr for eSoftBody_SolverFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSoftBody_SolverFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSoftBody_SolverFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSoftBody_SolverFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSoftBody_SolverFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSoftBody_SolverFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSoftBody_Mode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSoftBody_Mode(pub i16);
impl eSoftBody_Mode {
    pub const SBC_MODE_MANUAL: Self = Self((0) as i16);
    pub const SBC_MODE_AVG: Self = Self((1) as i16);
    pub const SBC_MODE_MIN: Self = Self((2) as i16);
    pub const SBC_MODE_MAX: Self = Self((3) as i16);
    pub const SBC_MODE_AVGMINMAX: Self = Self((4) as i16);
}
impl core::ops::BitOr for eSoftBody_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSoftBody_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSoftBody_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSoftBody_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSoftBody_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSoftBody_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ePFieldType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ePFieldType(pub i16);
impl ePFieldType {
    pub const PFIELD_NULL: Self = Self((0) as i16);
    pub const PFIELD_FORCE: Self = Self((1) as i16);
    pub const PFIELD_VORTEX: Self = Self((2) as i16);
    pub const PFIELD_MAGNET: Self = Self((3) as i16);
    pub const PFIELD_WIND: Self = Self((4) as i16);
    pub const PFIELD_GUIDE: Self = Self((5) as i16);
    pub const PFIELD_TEXTURE: Self = Self((6) as i16);
    pub const PFIELD_HARMONIC: Self = Self((7) as i16);
    pub const PFIELD_CHARGE: Self = Self((8) as i16);
    pub const PFIELD_LENNARDJ: Self = Self((9) as i16);
    pub const PFIELD_BOID: Self = Self((10) as i16);
    pub const PFIELD_TURBULENCE: Self = Self((11) as i16);
    pub const PFIELD_DRAG: Self = Self((12) as i16);
    pub const PFIELD_FLUIDFLOW: Self = Self((13) as i16);
    pub const NUM_PFIELD_TYPES: Self = Self(14);
}
impl core::ops::BitOr for ePFieldType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePFieldType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePFieldType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ePFieldType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ePFieldType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePFieldType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `PartDeflect`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct PartDeflect {
    pub flag: ePField_Flag,
    pub deflect: i16,
    pub forcefield: ePFieldType,
    pub falloff: ePField_Falloff,
    pub shape: ePField_Shape,
    pub tex_mode: ePField_TexMode,
    pub kink: i16,
    pub kink_axis: i16,
    pub zdir: ePField_ZDir,
    pub f_strength: f32,
    pub f_damp: f32,
    pub f_flow: f32,
    pub f_wind_factor: f32,
    pub _pad0: [u8; 4],
    pub f_size: f32,
    pub f_power: f32,
    pub maxdist: f32,
    pub mindist: f32,
    pub f_power_r: f32,
    pub maxrad: f32,
    pub minrad: f32,
    pub pdef_damp: f32,
    pub pdef_rdamp: f32,
    pub pdef_perm: f32,
    pub pdef_frict: f32,
    pub pdef_rfrict: f32,
    pub pdef_stickness: f32,
    pub absorption: f32,
    pub pdef_sbdamp: f32,
    pub pdef_sbift: f32,
    pub pdef_sboft: f32,
    pub clump_fac: f32,
    pub clump_pow: f32,
    pub kink_freq: f32,
    pub kink_shape: f32,
    pub kink_amp: f32,
    pub free_end: f32,
    pub tex_nabla: f32,
    pub tex: Option<Box<Tex>>,
    pub f_noise: f32,
    pub seed: i32,
    pub drawvec1: [f32; 4],
    pub drawvec2: [f32; 4],
    pub drawvec_falloff_min: [f32; 3],
    pub _pad1: [u8; 4],
    pub drawvec_falloff_max: [f32; 3],
    pub _pad2: [u8; 4],
    pub f_source: Option<Box<Object>>,
    pub pdef_cfrict: f32,
    pub _pad: [u8; 4],
}
impl Default for PartDeflect {
    fn default() -> Self {
        Self {
            flag: ePField_Flag(0),
            deflect: (0) as i16,
            forcefield: ePFieldType((ePFieldType::PFIELD_NULL.0) as i16),
            falloff: ePField_Falloff((ePField_Falloff::PFIELD_FALL_SPHERE.0) as i16),
            shape: ePField_Shape((ePField_Shape::PFIELD_SHAPE_POINT.0) as i16),
            tex_mode: ePField_TexMode((ePField_TexMode::PFIELD_TEX_RGB.0) as i16),
            kink: (0) as i16,
            kink_axis: (0) as i16,
            zdir: ePField_ZDir((ePField_ZDir::PFIELD_Z_BOTH.0) as i16),
            f_strength: 0.0,
            f_damp: 0.0,
            f_flow: 0.0,
            f_wind_factor: 0.0,
            _pad0: [0; 4],
            f_size: 0.0,
            f_power: 0.0,
            maxdist: 0.0,
            mindist: 0.0,
            f_power_r: 0.0,
            maxrad: 0.0,
            minrad: 0.0,
            pdef_damp: 0.0,
            pdef_rdamp: 0.0,
            pdef_perm: 0.0,
            pdef_frict: 0.0,
            pdef_rfrict: 0.0,
            pdef_stickness: 0.0,
            absorption: 0.0,
            pdef_sbdamp: 0.0,
            pdef_sbift: 0.0,
            pdef_sboft: 0.0,
            clump_fac: 0.0,
            clump_pow: 0.0,
            kink_freq: 0.0,
            kink_shape: 0.0,
            kink_amp: 0.0,
            free_end: 0.0,
            tex_nabla: 0.0,
            tex: None,
            f_noise: 0.0,
            seed: (0) as i32,
            drawvec1: [0.0; 4],
            drawvec2: [0.0; 4],
            drawvec_falloff_min: [0.0; 3],
            _pad1: [0; 4],
            drawvec_falloff_max: [0.0; 3],
            _pad2: [0; 4],
            f_source: None,
            pdef_cfrict: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `EffectorWeights`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct EffectorWeights {
    pub group: Option<Box<Collection>>,
    pub weight: [f32; 14],
    pub global_gravity: f32,
    pub flag: eEffectorWeight_Flag,
    pub _pad: [u8; 2],
}
impl Default for EffectorWeights {
    fn default() -> Self {
        Self {
            group: None,
            weight: [0.0; 14],
            global_gravity: 0.0,
            flag: eEffectorWeight_Flag(0),
            _pad: [0; 2],
        }
    }
}

/// DNA struct `SBVertex`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SBVertex {
    pub vec: [f32; 4],
}
impl Default for SBVertex {
    fn default() -> Self {
        Self {
            vec: [0.0; 4],
        }
    }
}

/// DNA struct `SoftBody_Shared`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SoftBody_Shared {
    pub pointcache: Option<Box<PointCache>>,
    pub ptcaches: ListBaseT<PointCache>,
}
impl Default for SoftBody_Shared {
    fn default() -> Self {
        Self {
            pointcache: None,
            ptcaches: Default::default(),
        }
    }
}

/// DNA struct `SoftBody`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SoftBody {
    pub bpoint: Option<Box<BodyPoint>>,
    pub bspring: Option<Box<BodySpring>>,
    pub _pad: i8,
    pub msg_lock: i8,
    pub msg_value: i16,
    pub nodemass: f32,
    pub namedVG_Mass: [u8; 64],
    pub grav: f32,
    pub mediafrict: f32,
    pub rklimit: f32,
    pub physics_speed: f32,
    pub goalspring: f32,
    pub goalfrict: f32,
    pub mingoal: f32,
    pub maxgoal: f32,
    pub defgoal: f32,
    pub vertgroup: i16,
    pub namedVG_Softgoal: [u8; 64],
    pub fuzzyness: i16,
    pub inspring: f32,
    pub infrict: f32,
    pub namedVG_Spring_K: [u8; 64],
    pub _pad1: [u8; 6],
    pub local: i8,
    pub solverflags: eSoftBody_SolverFlag,
    pub keys: Option<Box<Option<Box<SBVertex>>>>,
    pub totpointkey: i32,
    pub totkey: i32,
    pub secondspring: f32,
    pub colball: f32,
    pub balldamp: f32,
    pub ballstiff: f32,
    pub sbc_mode: eSoftBody_Mode,
    pub aeroedge: i16,
    pub minloops: i16,
    pub maxloops: i16,
    pub choke: i16,
    pub solver_ID: i16,
    pub plastic: i16,
    pub springpreload: i16,
    pub scratch: Option<Box<SBScratch>>,
    pub shearstiff: f32,
    pub inpush: f32,
    pub shared: Option<Box<SoftBody_Shared>>,
    pub pointcache: Option<Box<PointCache>>, // deprecated in the original, kept for file compatibility
    pub ptcaches: ListBaseT<PointCache>,
    pub collision_group: Option<Box<Collection>>,
    pub effector_weights: Option<Box<EffectorWeights>>,
    pub lcom: [f32; 3],
    pub lrot: [[f32; 3]; 3],
    pub lscale: [[f32; 3]; 3],
    pub last_frame: i32,
}
impl Default for SoftBody {
    fn default() -> Self {
        Self {
            bpoint: None,
            bspring: None,
            _pad: 0,
            msg_lock: (0) as i8,
            msg_value: (0) as i16,
            nodemass: 0.0,
            namedVG_Mass: dna_char_array::<64>(b""),
            grav: 0.0,
            mediafrict: 0.0,
            rklimit: 0.0,
            physics_speed: 0.0,
            goalspring: 0.0,
            goalfrict: 0.0,
            mingoal: 0.0,
            maxgoal: 0.0,
            defgoal: 0.0,
            vertgroup: (0) as i16,
            namedVG_Softgoal: dna_char_array::<64>(b""),
            fuzzyness: (0) as i16,
            inspring: 0.0,
            infrict: 0.0,
            namedVG_Spring_K: dna_char_array::<64>(b""),
            _pad1: [0; 6],
            local: (0) as i8,
            solverflags: eSoftBody_SolverFlag(0),
            keys: None,
            totpointkey: (0) as i32,
            totkey: (0) as i32,
            secondspring: 0.0,
            colball: 0.0,
            balldamp: 0.0,
            ballstiff: 0.0,
            sbc_mode: eSoftBody_Mode((eSoftBody_Mode::SBC_MODE_MANUAL.0) as i16),
            aeroedge: (0) as i16,
            minloops: (0) as i16,
            maxloops: (0) as i16,
            choke: (0) as i16,
            solver_ID: (0) as i16,
            plastic: (0) as i16,
            springpreload: (0) as i16,
            scratch: None,
            shearstiff: 0.0,
            inpush: 0.0,
            shared: None,
            pointcache: None,
            ptcaches: Default::default(),
            collision_group: None,
            effector_weights: None,
            lcom: [0.0; 3],
            lrot: [[0.0; 3]; 3],
            lscale: [[0.0; 3]; 3],
            last_frame: (0) as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = PartDeflect::default();
        let _ = EffectorWeights::default();
        let _ = SBVertex::default();
        let _ = SoftBody_Shared::default();
        let _ = SoftBody::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eEffectorWeight_Flag::EFF_WEIGHT_DO_HAIR.0, 1 as i16);
        assert_eq!(ePField_Flag::PFIELD_USEMAX.0, 1 as i32);
        assert_eq!(ePField_Flag::PFIELD_GUIDE_PATH_ADD.0, 4 as i32);
        assert_eq!(ePField_Flag::PFIELD_PLANAR.0, 8 as i32);
        assert_eq!(ePField_Falloff::PFIELD_FALL_SPHERE.0, 0 as i16);
        assert_eq!(ePField_Falloff::PFIELD_FALL_TUBE.0, 1 as i16);
        assert_eq!(ePField_Falloff::PFIELD_FALL_CONE.0, 2 as i16);
        assert_eq!(ePField_Shape::PFIELD_SHAPE_POINT.0, 0 as i16);
        assert_eq!(ePField_Shape::PFIELD_SHAPE_PLANE.0, 1 as i16);
        assert_eq!(ePField_Shape::PFIELD_SHAPE_SURFACE.0, 2 as i16);
        assert_eq!(ePField_TexMode::PFIELD_TEX_RGB.0, 0 as i16);
        assert_eq!(ePField_TexMode::PFIELD_TEX_GRAD.0, 1 as i16);
        assert_eq!(ePField_TexMode::PFIELD_TEX_CURL.0, 2 as i16);
        assert_eq!(ePField_ZDir::PFIELD_Z_BOTH.0, 0 as i16);
        assert_eq!(ePField_ZDir::PFIELD_Z_POS.0, 1 as i16);
        assert_eq!(ePField_ZDir::PFIELD_Z_NEG.0, 2 as i16);
        assert_eq!(eSoftBody_Flag::OB_SB_ENABLE.0, 1 as i32);
        assert_eq!(eSoftBody_Flag::OB_SB_GOAL.0, 2 as i32);
        assert_eq!(eSoftBody_Flag::OB_SB_EDGES.0, 4 as i32);
        assert_eq!(eSoftBody_SolverFlag::SBSO_MONITOR.0, 1 as i8);
        assert_eq!(eSoftBody_SolverFlag::SBSO_OLDERR.0, 2 as i8);
        assert_eq!(eSoftBody_SolverFlag::SBSO_ESTIMATEIPO.0, 4 as i8);
        assert_eq!(eSoftBody_Mode::SBC_MODE_MANUAL.0, 0 as i16);
        assert_eq!(eSoftBody_Mode::SBC_MODE_AVG.0, 1 as i16);
        assert_eq!(eSoftBody_Mode::SBC_MODE_MIN.0, 2 as i16);
        assert_eq!(ePFieldType::PFIELD_NULL.0, 0 as i16);
        assert_eq!(ePFieldType::PFIELD_FORCE.0, 1 as i16);
        assert_eq!(ePFieldType::PFIELD_VORTEX.0, 2 as i16);
    }
}

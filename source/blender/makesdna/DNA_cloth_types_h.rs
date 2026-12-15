// Rust port of `source/blender/makesdna/DNA_cloth_types.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_cloth_types.h";
pub const ORIGINAL_LINES: usize = 252;
pub const STATUS: &str = "written";


/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct EffectorWeights { pub _opaque: [u8; 0] }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct CLOTH_SIMSETTINGS_FLAGS(pub i32);
impl CLOTH_SIMSETTINGS_FLAGS {
    pub const CLOTH_SIMSETTINGS_FLAG_COLLOBJ: Self = Self(4);
    pub const CLOTH_SIMSETTINGS_FLAG_GOAL: Self = Self(8);
    pub const CLOTH_SIMSETTINGS_FLAG_TEARING: Self = Self(16);
    pub const CLOTH_SIMSETTINGS_FLAG_PRESSURE: Self = Self(32);
    pub const CLOTH_SIMSETTINGS_FLAG_PRESSURE_VOL: Self = Self(64);
    pub const CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS: Self = Self(128);
    pub const CLOTH_SIMSETTINGS_FLAG_SCALING: Self = Self(256);
    pub const CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS_NORMAL: Self = Self(512);
    pub const CLOTH_SIMSETTINGS_FLAG_RESIST_SPRING_COMPRESS: Self = Self(8192);
    pub const CLOTH_SIMSETTINGS_FLAG_SEW: Self = Self(16384);
    pub const CLOTH_SIMSETTINGS_FLAG_DYNAMIC_BASEMESH: Self = Self(32768);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for CLOTH_SIMSETTINGS_FLAGS { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CLOTH_SIMSETTINGS_FLAGS { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CLOTH_SIMSETTINGS_FLAGS { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for CLOTH_SIMSETTINGS_FLAGS { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CLOTH_SIMSETTINGS_FLAGS { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for CLOTH_SIMSETTINGS_FLAGS { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum CLOTH_BENDING_MODEL {
    CLOTH_BENDING_LINEAR = 0,
    CLOTH_BENDING_ANGULAR = 1,
}
impl Default for CLOTH_BENDING_MODEL { fn default() -> Self { Self::CLOTH_BENDING_LINEAR } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct CLOTH_COLLISIONSETTINGS_FLAGS(pub i32);
impl CLOTH_COLLISIONSETTINGS_FLAGS {
    pub const CLOTH_COLLSETTINGS_FLAG_ENABLED: Self = Self(2);
    pub const CLOTH_COLLSETTINGS_FLAG_SELF: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for CLOTH_COLLISIONSETTINGS_FLAGS { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CLOTH_COLLISIONSETTINGS_FLAGS { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CLOTH_COLLISIONSETTINGS_FLAGS { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for CLOTH_COLLISIONSETTINGS_FLAGS { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CLOTH_COLLISIONSETTINGS_FLAGS { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for CLOTH_COLLISIONSETTINGS_FLAGS { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ClothSimSettings {
    pub mingoal: f32,
    pub Cdis: f32,
    pub Cvi: f32,
    pub gravity: [f32; 3],
    pub dt: f32,
    pub mass: f32,
    pub structural: f32,
    pub shear: f32,
    pub bending: f32,
    pub max_bend: f32,
    pub max_struct: f32,
    pub max_shear: f32,
    pub max_sewing: f32,
    pub avg_spring_len: f32,
    pub timescale: f32,
    pub time_scale: f32,
    pub maxgoal: f32,
    pub eff_force_scale: f32,
    pub eff_wind_scale: f32,
    pub sim_time_old: f32,
    pub defgoal: f32,
    pub goalspring: f32,
    pub goalfrict: f32,
    pub velocity_smooth: f32,
    pub density_target: f32,
    pub density_strength: f32,
    pub collider_friction: f32,
    pub vel_damping: f32,
    pub shrink_min: f32,
    pub shrink_max: f32,
    pub uniform_pressure_force: f32,
    pub target_volume: f32,
    pub pressure_factor: f32,
    pub fluid_density: f32,
    pub vgroup_pressure: i16,
    pub _pad7: [u8; 6],
    pub bending_damping: f32,
    pub voxel_cell_size: f32,
    pub stepsPerFrame: i32,
    pub flags: CLOTH_SIMSETTINGS_FLAGS,
    pub preroll: i32,
    pub maxspringlen: i32,
    pub solver_type: i16,
    pub vgroup_bend: i16,
    pub vgroup_mass: i16,
    pub vgroup_struct: i16,
    pub vgroup_shrink: i16,
    pub shapekey_rest: i16,
    pub presets: i16,
    pub reset: i16,
    pub effector_weights: Option<Box<EffectorWeights>>,
    pub bending_model: CLOTH_BENDING_MODEL,
    pub vgroup_shear: i16,
    pub tension: f32,
    pub compression: f32,
    pub max_tension: f32,
    pub max_compression: f32,
    pub tension_damp: f32,
    pub compression_damp: f32,
    pub shear_damp: f32,
    pub internal_spring_max_length: f32,
    pub internal_spring_max_diversion: f32,
    pub vgroup_intern: i16,
    pub _pad1: [u8; 2],
    pub internal_tension: f32,
    pub internal_compression: f32,
    pub max_internal_tension: f32,
    pub max_internal_compression: f32,
    pub _pad0: [u8; 4],
}
impl Default for ClothSimSettings {
    fn default() -> Self {
        Self {
            mingoal: 0.0,
            Cdis: 0.0,
            Cvi: 1.0,
            gravity: [0.0, 0.0, -9.81],
            dt: 0.0,
            mass: 0.3,
            structural: 0.0,
            shear: 5.0,
            bending: 0.5,
            max_bend: 0.5,
            max_struct: 0.0,
            max_shear: 5.0,
            max_sewing: 0.0,
            avg_spring_len: 0.0,
            timescale: 1.0,
            time_scale: 1.0,
            maxgoal: 1.0,
            eff_force_scale: 1000.0,
            eff_wind_scale: 250.0,
            sim_time_old: 0.0,
            defgoal: 0.0,
            goalspring: 1.0,
            goalfrict: 0.0,
            velocity_smooth: 0.0,
            density_target: 0.0,
            density_strength: 0.0,
            collider_friction: 0.0,
            vel_damping: 0.0,
            shrink_min: 0.0,
            shrink_max: 0.0,
            uniform_pressure_force: 0.0,
            target_volume: 0.0,
            pressure_factor: 1.0,
            fluid_density: 0.0,
            vgroup_pressure: 0,
            _pad7: core::array::from_fn(|_| 0),
            bending_damping: 0.5,
            voxel_cell_size: 0.1,
            stepsPerFrame: 5,
            flags: CLOTH_SIMSETTINGS_FLAGS::CLOTH_SIMSETTINGS_FLAG_INTERNAL_SPRINGS_NORMAL,
            preroll: 0,
            maxspringlen: 10,
            solver_type: 0,
            vgroup_bend: 0,
            vgroup_mass: 0,
            vgroup_struct: 0,
            vgroup_shrink: 0,
            shapekey_rest: 0,
            presets: 2,
            reset: 0,
            effector_weights: None,
            bending_model: CLOTH_BENDING_MODEL::CLOTH_BENDING_ANGULAR,
            vgroup_shear: 0,
            tension: 15.0,
            compression: 15.0,
            max_tension: 15.0,
            max_compression: 15.0,
            tension_damp: 5.0,
            compression_damp: 5.0,
            shear_damp: 5.0,
            internal_spring_max_length: 0.0,
            internal_spring_max_diversion: core::f32::consts::FRAC_PI_4,
            vgroup_intern: 0,
            _pad1: core::array::from_fn(|_| 0),
            internal_tension: 15.0,
            internal_compression: 15.0,
            max_internal_tension: 15.0,
            max_internal_compression: 15.0,
            _pad0: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ClothCollSettings {
    pub epsilon: f32,
    pub self_friction: f32,
    pub friction: f32,
    pub damping: f32,
    pub selfepsilon: f32,
    pub repel_force: f32,
    pub distance_repel: f32,
    pub flags: CLOTH_COLLISIONSETTINGS_FLAGS,
    pub self_loop_count: i16,
    pub loop_count: i16,
    pub _pad: [u8; 4],
    pub group: Option<Box<Collection>>,
    pub vgroup_selfcol: i16,
    pub vgroup_objcol: i16,
    pub _pad2: [u8; 4],
    pub clamp: f32,
    pub self_clamp: f32,
}
impl Default for ClothCollSettings {
    fn default() -> Self {
        Self {
            epsilon: 0.015,
            self_friction: 5.0,
            friction: 5.0,
            damping: 0.0,
            selfepsilon: 0.015,
            repel_force: 0.0,
            distance_repel: 0.0,
            flags: CLOTH_COLLISIONSETTINGS_FLAGS::CLOTH_COLLSETTINGS_FLAG_ENABLED,
            self_loop_count: 0,
            loop_count: 2,
            _pad: core::array::from_fn(|_| 0),
            group: None,
            vgroup_selfcol: 0,
            vgroup_objcol: 0,
            _pad2: core::array::from_fn(|_| 0),
            clamp: 0.0,
            self_clamp: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_cloth_simsettings_flags_values() {
        assert_eq!(CLOTH_SIMSETTINGS_FLAGS::CLOTH_SIMSETTINGS_FLAG_COLLOBJ.bits(), 4);
        assert_eq!(CLOTH_SIMSETTINGS_FLAGS::CLOTH_SIMSETTINGS_FLAG_GOAL.bits(), 8);
        assert_eq!(CLOTH_SIMSETTINGS_FLAGS::CLOTH_SIMSETTINGS_FLAG_TEARING.bits(), 16);
    }
    #[test] fn enum_cloth_bending_model_values() {
        assert_eq!(CLOTH_BENDING_MODEL::CLOTH_BENDING_LINEAR as i64, 0);
        assert_eq!(CLOTH_BENDING_MODEL::CLOTH_BENDING_ANGULAR as i64, 1);
    }
    #[test] fn enum_cloth_collisionsettings_flags_values() {
        assert_eq!(CLOTH_COLLISIONSETTINGS_FLAGS::CLOTH_COLLSETTINGS_FLAG_ENABLED.bits(), 2);
        assert_eq!(CLOTH_COLLISIONSETTINGS_FLAGS::CLOTH_COLLSETTINGS_FLAG_SELF.bits(), 4);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<ClothSimSettings>(), 264, "ClothSimSettings");
        assert_eq!(core::mem::size_of::<ClothCollSettings>(), 64, "ClothCollSettings");
    }
    #[test] fn struct_defaults() {
        assert_eq!(ClothSimSettings::default().vgroup_pressure, 0);
        assert_eq!(ClothCollSettings::default().self_loop_count, 0);
    }
}

// Rust port of the DNA definitions in `source/blender/makesdna/DNA_fluid_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_fluid_types.h";
pub const ORIGINAL_LINES: usize = 875;
pub const STATUS: &str = "written";

// Constants from preprocessor definitions in the original header.
pub const FLUID_DOMAIN_BAKING_ALL: i64 = ((FLUID_DOMAIN_BAKING_DATA.0 | FLUID_DOMAIN_BAKING_NOISE.0 | FLUID_DOMAIN_BAKING_MESH.0 | FLUID_DOMAIN_BAKING_PARTICLES.0 | FLUID_DOMAIN_BAKING_GUIDE.0)) as i64;
pub const FLUID_DOMAIN_BAKED_ALL: i64 = ((FLUID_DOMAIN_BAKED_DATA.0 | FLUID_DOMAIN_BAKED_NOISE.0 | FLUID_DOMAIN_BAKED_MESH.0 | FLUID_DOMAIN_BAKED_PARTICLES.0 | FLUID_DOMAIN_BAKED_GUIDE.0)) as i64;
pub const FLUID_DOMAIN_DIR_DEFAULT: &str = "cache_fluid";
pub const FLUID_DOMAIN_DIR_CONFIG: &str = "config";
pub const FLUID_DOMAIN_DIR_DATA: &str = "data";
pub const FLUID_DOMAIN_DIR_NOISE: &str = "noise";
pub const FLUID_DOMAIN_DIR_MESH: &str = "mesh";
pub const FLUID_DOMAIN_DIR_PARTICLES: &str = "particles";
pub const FLUID_DOMAIN_DIR_GUIDE: &str = "guiding";
pub const FLUID_DOMAIN_DIR_SCRIPT: &str = "script";
pub const FLUID_DOMAIN_SMOKE_SCRIPT: &str = "smoke_script.py";
pub const FLUID_DOMAIN_LIQUID_SCRIPT: &str = "liquid_script.py";
pub const FLUID_CACHE_VERSION: &str = "C01";
pub const FLUID_NAME_CONFIG: &str = "config";
pub const FLUID_NAME_DATA: &str = "fluid_data";
pub const FLUID_NAME_NOISE: &str = "fluid_noise";
pub const FLUID_NAME_MESH: &str = "fluid_mesh";
pub const FLUID_NAME_PARTICLES: &str = "fluid_particles";
pub const FLUID_NAME_GUIDING: &str = "fluid_guiding";
pub const FLUID_NAME_FLAGS: &str = "flags";
pub const FLUID_NAME_VELOCITY: &str = "velocity";
pub const FLUID_NAME_VEL: &str = "vel";
pub const FLUID_NAME_VELOCITYTMP: &str = "velocity_previous";
pub const FLUID_NAME_VELOCITYX: &str = "x_vel";
pub const FLUID_NAME_VELOCITYY: &str = "y_vel";
pub const FLUID_NAME_VELOCITYZ: &str = "z_vel";
pub const FLUID_NAME_PRESSURE: &str = "pressure";
pub const FLUID_NAME_PHIOBS: &str = "phi_obstacle";
pub const FLUID_NAME_PHISIN: &str = "phiSIn";
pub const FLUID_NAME_PHIIN: &str = "phi_inflow";
pub const FLUID_NAME_PHIOUT: &str = "phi_out";
pub const FLUID_NAME_FORCES: &str = "forces";
pub const FLUID_NAME_FORCE_X: &str = "x_force";
pub const FLUID_NAME_FORCE_Y: &str = "y_force";
pub const FLUID_NAME_FORCE_Z: &str = "z_force";
pub const FLUID_NAME_NUMOBS: &str = "numObs";
pub const FLUID_NAME_PHIOBSSIN: &str = "phiObsSIn";
pub const FLUID_NAME_PHIOBSIN: &str = "phi_obstacle_inflow";
pub const FLUID_NAME_OBVEL: &str = "obvel";
pub const FLUID_NAME_OBVELC: &str = "obvelC";
pub const FLUID_NAME_OBVEL_X: &str = "x_obvel";
pub const FLUID_NAME_OBVEL_Y: &str = "y_obvel";
pub const FLUID_NAME_OBVEL_Z: &str = "z_obvel";
pub const FLUID_NAME_FRACTIONS: &str = "fractions";
pub const FLUID_NAME_INVELC: &str = "invelC";
pub const FLUID_NAME_INVEL_X: &str = "x_invel";
pub const FLUID_NAME_INVEL_Y: &str = "y_invel";
pub const FLUID_NAME_INVEL_Z: &str = "z_invel";
pub const FLUID_NAME_PHIOUTSIN: &str = "phiOutSIn";
pub const FLUID_NAME_PHIOUTIN: &str = "phi_out_inflow";
pub const FLUID_NAME_SHADOW: &str = "shadow";
pub const FLUID_NAME_EMISSION: &str = "emission";
pub const FLUID_NAME_EMISSIONIN: &str = "emissionIn";
pub const FLUID_NAME_DENSITY: &str = "density";
pub const FLUID_NAME_DENSITYIN: &str = "density_inflow";
pub const FLUID_NAME_HEAT: &str = "heat";
pub const FLUID_NAME_HEATIN: &str = "heatIn";
pub const FLUID_NAME_TEMPERATURE: &str = "temperature";
pub const FLUID_NAME_TEMPERATUREIN: &str = "temperature_inflow";
pub const FLUID_NAME_COLORR: &str = "color_r";
pub const FLUID_NAME_COLORG: &str = "color_g";
pub const FLUID_NAME_COLORB: &str = "color_b";
pub const FLUID_NAME_COLORRIN: &str = "color_r_inflow";
pub const FLUID_NAME_COLORGIN: &str = "color_g_inflow";
pub const FLUID_NAME_COLORBIN: &str = "color_b_inflow";
pub const FLUID_NAME_FLAME: &str = "flame";
pub const FLUID_NAME_FUEL: &str = "fuel";
pub const FLUID_NAME_REACT: &str = "react";
pub const FLUID_NAME_FUELIN: &str = "fuel_inflow";
pub const FLUID_NAME_REACTIN: &str = "react_inflow";
pub const FLUID_NAME_PHIPARTS: &str = "phi_particles";
pub const FLUID_NAME_PHI: &str = "phi";
pub const FLUID_NAME_PHITMP: &str = "phi_previous";
pub const FLUID_NAME_VELOCITYOLD: &str = "velOld";
pub const FLUID_NAME_VELOCITYPARTS: &str = "velParts";
pub const FLUID_NAME_MAPWEIGHTS: &str = "mapWeights";
pub const FLUID_NAME_PP: &str = "pp";
pub const FLUID_NAME_PVEL: &str = "pVel";
pub const FLUID_NAME_PARTS: &str = "particles";
pub const FLUID_NAME_PARTSVELOCITY: &str = "particles_velocity";
pub const FLUID_NAME_PINDEX: &str = "pindex";
pub const FLUID_NAME_GPI: &str = "gpi";
pub const FLUID_NAME_CURVATURE: &str = "gpi";
pub const FLUID_NAME_VELOCITY_NOISE: &str = "velocity_noise";
pub const FLUID_NAME_DENSITY_NOISE: &str = "density_noise";
pub const FLUID_NAME_PHIIN_NOISE: &str = "phiIn_noise";
pub const FLUID_NAME_PHIOUT_NOISE: &str = "phiOut_noise";
pub const FLUID_NAME_PHIOBS_NOISE: &str = "phiObs_noise";
pub const FLUID_NAME_FLAGS_NOISE: &str = "flags_noise";
pub const FLUID_NAME_TMPIN_NOISE: &str = "tmpIn_noise";
pub const FLUID_NAME_EMISSIONIN_NOISE: &str = "emissionIn_noise";
pub const FLUID_NAME_ENERGY: &str = "energy";
pub const FLUID_NAME_TMPFLAGS: &str = "tmpFlags";
pub const FLUID_NAME_TEXTURE_U: &str = "textureU";
pub const FLUID_NAME_TEXTURE_V: &str = "textureV";
pub const FLUID_NAME_TEXTURE_W: &str = "textureW";
pub const FLUID_NAME_TEXTURE_U2: &str = "textureU2";
pub const FLUID_NAME_TEXTURE_V2: &str = "textureV2";
pub const FLUID_NAME_TEXTURE_W2: &str = "textureW2";
pub const FLUID_NAME_UV0: &str = "uv_grid_0";
pub const FLUID_NAME_UV1: &str = "uv_grid_1";
pub const FLUID_NAME_COLORR_NOISE: &str = "color_r_noise";
pub const FLUID_NAME_COLORG_NOISE: &str = "color_g_noise";
pub const FLUID_NAME_COLORB_NOISE: &str = "color_b_noise";
pub const FLUID_NAME_FLAME_NOISE: &str = "flame_noise";
pub const FLUID_NAME_FUEL_NOISE: &str = "fuel_noise";
pub const FLUID_NAME_REACT_NOISE: &str = "react_noise";
pub const FLUID_NAME_PHIPARTS_MESH: &str = "phiParts_mesh";
pub const FLUID_NAME_PHI_MESH: &str = "phi_mesh";
pub const FLUID_NAME_PP_MESH: &str = "pp_mesh";
pub const FLUID_NAME_FLAGS_MESH: &str = "flags_mesh";
pub const FLUID_NAME_LMESH: &str = "lMesh";
pub const FLUID_NAME_VELOCITYVEC_MESH: &str = "vertex_velocities_mesh";
pub const FLUID_NAME_VELOCITY_MESH: &str = "velocity_mesh";
pub const FLUID_NAME_PINDEX_MESH: &str = "pindex_mesh";
pub const FLUID_NAME_GPI_MESH: &str = "gpi_mesh";
pub const FLUID_NAME_PP_PARTICLES: &str = "ppSnd";
pub const FLUID_NAME_PVEL_PARTICLES: &str = "pVelSnd";
pub const FLUID_NAME_PLIFE_PARTICLES: &str = "pLifeSnd";
pub const FLUID_NAME_PFORCE_PARTICLES: &str = "pForceSnd";
pub const FLUID_NAME_PARTS_PARTICLES: &str = "particles_secondary";
pub const FLUID_NAME_PARTSVEL_PARTICLES: &str = "particles_velocity_secondary";
pub const FLUID_NAME_PARTSLIFE_PARTICLES: &str = "particles_life_secondary";
pub const FLUID_NAME_PARTSFORCE_PARTICLES: &str = "particles_force_secondary";
pub const FLUID_NAME_VELOCITY_PARTICLES: &str = "velocity_secondary";
pub const FLUID_NAME_FLAGS_PARTICLES: &str = "flags_secondary";
pub const FLUID_NAME_PHI_PARTICLES: &str = "phi_secondary";
pub const FLUID_NAME_PHIOBS_PARTICLES: &str = "phiObs_secondary";
pub const FLUID_NAME_PHIOUT_PARTICLES: &str = "phiOut_secondary";
pub const FLUID_NAME_NORMAL_PARTICLES: &str = "normal_secondary";
pub const FLUID_NAME_NEIGHBORRATIO_PARTICLES: &str = "neighbor_ratio_secondary";
pub const FLUID_NAME_TRAPPEDAIR_PARTICLES: &str = "trapped_air_secondary";
pub const FLUID_NAME_WAVECREST_PARTICLES: &str = "wave_crest_secondary";
pub const FLUID_NAME_KINETICENERGY_PARTICLES: &str = "kinetic_energy_secondary";
pub const FLUID_NAME_VELT: &str = "velT";
pub const FLUID_NAME_WEIGHTGUIDE: &str = "weightGuide";
pub const FLUID_NAME_NUMGUIDES: &str = "numGuides";
pub const FLUID_NAME_PHIGUIDEIN: &str = "phiGuideIn";
pub const FLUID_NAME_GUIDEVELC: &str = "guidevelC";
pub const FLUID_NAME_GUIDEVEL_X: &str = "x_guidevel";
pub const FLUID_NAME_GUIDEVEL_Y: &str = "y_guidevel";
pub const FLUID_NAME_GUIDEVEL_Z: &str = "z_guidevel";
pub const FLUID_NAME_GUIDEVEL: &str = "guidevel";
pub const FLUID_NAME_VELOCITY_GUIDE: &str = "velocity_guide";
pub const FLUID_DOMAIN_EXTENSION_UNI: &str = ".uni";
pub const FLUID_DOMAIN_EXTENSION_OPENVDB: &str = ".vdb";
pub const FLUID_DOMAIN_EXTENSION_RAW: &str = ".raw";
pub const FLUID_DOMAIN_EXTENSION_OBJ: &str = ".obj";
pub const FLUID_DOMAIN_EXTENSION_BINOBJ: &str = ".bobj.gz";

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
pub struct EffectorWeights { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FluidModifierData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MANTA { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Mesh { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ParticleSystem { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PointCache { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Tex { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Texture { pub _opaque: [usize; 0] }

/// Doubly-linked list head: two pointers, layout-fixed for .blend files.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}
impl Default for ListBase {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl ListBase {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
}

/// Generic list element header (next/prev pair).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Link {
    pub next: *mut Link,
    pub prev: *mut Link,
}
impl Default for Link {
    fn default() -> Self { Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut() } }
}

/// List element carrying an untyped payload pointer.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct LinkData {
    pub next: *mut LinkData,
    pub prev: *mut LinkData,
    pub data: *mut core::ffi::c_void,
}
impl Default for LinkData {
    fn default() -> Self {
        Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), data: core::ptr::null_mut() }
    }
}

/// Type-tagged list head with the same two-pointer layout as `ListBase`;
/// written to .blend files as an untyped list head.
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl<T> Clone for ListBaseT<T> { fn clone(&self) -> Self { *self } }
impl<T> Copy for ListBaseT<T> {}
impl<T> PartialEq for ListBaseT<T> {
    fn eq(&self, other: &Self) -> bool { self.first_ == other.first_ && self.last_ == other.last_ }
}
impl<T> Eq for ListBaseT<T> {}
impl<T> core::fmt::Debug for ListBaseT<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ListBaseT").field("first_", &self.first_).field("last_", &self.last_).finish()
    }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
    pub fn first(&self) -> *mut T { self.first_ }
    pub fn last(&self) -> *mut T { self.last_ }
    /// Count elements by walking `next` pointers; the caller must guarantee
    /// every element begins with a next/prev pointer pair (the DNA list
    /// convention) and that the list is well-formed and acyclic.
    pub fn count(&self) -> i32 {
        let mut count = 0i32;
        let mut cur = self.first_;
        while !cur.is_null() {
            count += 1;
            // SAFETY: per the documented caller guarantee, the first word of
            // each element is its `next` pointer.
            cur = unsafe { *(cur as *const *mut T) };
        }
        count
    }
}

/// DNA enumeration `eFluidDomain_Flags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_Flags(pub i32);
impl eFluidDomain_Flags {
    pub const FLUID_DOMAIN_USE_NOISE: Self = Self(((1 << 1)) as i32);
    pub const FLUID_DOMAIN_USE_DISSOLVE: Self = Self(((1 << 2)) as i32);
    pub const FLUID_DOMAIN_USE_DISSOLVE_LOG: Self = Self(((1 << 3)) as i32);
    pub const FLUID_DOMAIN_USE_HIGH_SMOOTH: Self = Self(((1 << 5)) as i32);
    pub const FLUID_DOMAIN_FILE_LOAD: Self = Self(((1 << 6)) as i32);
    pub const FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN: Self = Self(((1 << 7)) as i32);
    pub const FLUID_DOMAIN_USE_ADAPTIVE_TIME: Self = Self(((1 << 8)) as i32);
    pub const FLUID_DOMAIN_USE_MESH: Self = Self(((1 << 9)) as i32);
    pub const FLUID_DOMAIN_USE_GUIDE: Self = Self(((1 << 10)) as i32);
    pub const FLUID_DOMAIN_USE_SPEED_VECTORS: Self = Self(((1 << 11)) as i32);
    pub const FLUID_DOMAIN_EXPORT_MANTA_SCRIPT: Self = Self(((1 << 12)) as i32);
    pub const FLUID_DOMAIN_USE_FRACTIONS: Self = Self(((1 << 13)) as i32);
    pub const FLUID_DOMAIN_DELETE_IN_OBSTACLE: Self = Self(((1 << 14)) as i32);
    pub const FLUID_DOMAIN_USE_DIFFUSION: Self = Self(((1 << 15)) as i32);
    pub const FLUID_DOMAIN_USE_RESUMABLE_CACHE: Self = Self(((1 << 16)) as i32);
    pub const FLUID_DOMAIN_USE_VISCOSITY: Self = Self(((1 << 17)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_USE_NOISE: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_NOISE;
pub const FLUID_DOMAIN_USE_DISSOLVE: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_DISSOLVE;
pub const FLUID_DOMAIN_USE_DISSOLVE_LOG: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_DISSOLVE_LOG;
pub const FLUID_DOMAIN_USE_HIGH_SMOOTH: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_HIGH_SMOOTH;
pub const FLUID_DOMAIN_FILE_LOAD: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_FILE_LOAD;
pub const FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN;
pub const FLUID_DOMAIN_USE_ADAPTIVE_TIME: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_ADAPTIVE_TIME;
pub const FLUID_DOMAIN_USE_MESH: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_MESH;
pub const FLUID_DOMAIN_USE_GUIDE: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_GUIDE;
pub const FLUID_DOMAIN_USE_SPEED_VECTORS: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_SPEED_VECTORS;
pub const FLUID_DOMAIN_EXPORT_MANTA_SCRIPT: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_EXPORT_MANTA_SCRIPT;
pub const FLUID_DOMAIN_USE_FRACTIONS: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_FRACTIONS;
pub const FLUID_DOMAIN_DELETE_IN_OBSTACLE: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_DELETE_IN_OBSTACLE;
pub const FLUID_DOMAIN_USE_DIFFUSION: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_DIFFUSION;
pub const FLUID_DOMAIN_USE_RESUMABLE_CACHE: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_RESUMABLE_CACHE;
pub const FLUID_DOMAIN_USE_VISCOSITY: eFluidDomain_Flags = eFluidDomain_Flags::FLUID_DOMAIN_USE_VISCOSITY;

/// DNA enumeration `eFluidDomain_BorderFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_BorderFlags(pub i32);
impl eFluidDomain_BorderFlags {
    pub const FLUID_DOMAIN_BORDER_FRONT: Self = Self(((1 << 1)) as i32);
    pub const FLUID_DOMAIN_BORDER_BACK: Self = Self(((1 << 2)) as i32);
    pub const FLUID_DOMAIN_BORDER_RIGHT: Self = Self(((1 << 3)) as i32);
    pub const FLUID_DOMAIN_BORDER_LEFT: Self = Self(((1 << 4)) as i32);
    pub const FLUID_DOMAIN_BORDER_TOP: Self = Self(((1 << 5)) as i32);
    pub const FLUID_DOMAIN_BORDER_BOTTOM: Self = Self(((1 << 6)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_BorderFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_BorderFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_BorderFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_BorderFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_BORDER_FRONT: eFluidDomain_BorderFlags = eFluidDomain_BorderFlags::FLUID_DOMAIN_BORDER_FRONT;
pub const FLUID_DOMAIN_BORDER_BACK: eFluidDomain_BorderFlags = eFluidDomain_BorderFlags::FLUID_DOMAIN_BORDER_BACK;
pub const FLUID_DOMAIN_BORDER_RIGHT: eFluidDomain_BorderFlags = eFluidDomain_BorderFlags::FLUID_DOMAIN_BORDER_RIGHT;
pub const FLUID_DOMAIN_BORDER_LEFT: eFluidDomain_BorderFlags = eFluidDomain_BorderFlags::FLUID_DOMAIN_BORDER_LEFT;
pub const FLUID_DOMAIN_BORDER_TOP: eFluidDomain_BorderFlags = eFluidDomain_BorderFlags::FLUID_DOMAIN_BORDER_TOP;
pub const FLUID_DOMAIN_BORDER_BOTTOM: eFluidDomain_BorderFlags = eFluidDomain_BorderFlags::FLUID_DOMAIN_BORDER_BOTTOM;

/// DNA enumeration `eFluidDomain_FileFormat` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_FileFormat(pub i8);
impl eFluidDomain_FileFormat {
    pub const FLUID_DOMAIN_FILE_UNI: Self = Self(((1 << 0)) as i8);
    pub const FLUID_DOMAIN_FILE_OPENVDB: Self = Self(((1 << 1)) as i8);
    pub const FLUID_DOMAIN_FILE_RAW: Self = Self(((1 << 2)) as i8);
    pub const FLUID_DOMAIN_FILE_OBJECT: Self = Self(((1 << 3)) as i8);
    pub const FLUID_DOMAIN_FILE_BIN_OBJECT: Self = Self(((1 << 4)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_FileFormat { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_FileFormat { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_FileFormat { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_FileFormat { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_FILE_UNI: eFluidDomain_FileFormat = eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_UNI;
pub const FLUID_DOMAIN_FILE_OPENVDB: eFluidDomain_FileFormat = eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OPENVDB;
pub const FLUID_DOMAIN_FILE_RAW: eFluidDomain_FileFormat = eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_RAW;
pub const FLUID_DOMAIN_FILE_OBJECT: eFluidDomain_FileFormat = eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OBJECT;
pub const FLUID_DOMAIN_FILE_BIN_OBJECT: eFluidDomain_FileFormat = eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_BIN_OBJECT;

/// DNA enumeration `eFluidDomain_AxisSliceMethod` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_AxisSliceMethod(pub i8);
impl eFluidDomain_AxisSliceMethod {
    pub const AXIS_SLICE_FULL: Self = Self((0) as i8);
    pub const AXIS_SLICE_SINGLE: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_AxisSliceMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_AxisSliceMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_AxisSliceMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_AxisSliceMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const AXIS_SLICE_FULL: eFluidDomain_AxisSliceMethod = eFluidDomain_AxisSliceMethod::AXIS_SLICE_FULL;
pub const AXIS_SLICE_SINGLE: eFluidDomain_AxisSliceMethod = eFluidDomain_AxisSliceMethod::AXIS_SLICE_SINGLE;

/// DNA enumeration `eFluidDomain_SliceAxis` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_SliceAxis(pub i8);
impl eFluidDomain_SliceAxis {
    pub const SLICE_AXIS_AUTO: Self = Self((0) as i8);
    pub const SLICE_AXIS_X: Self = Self((1) as i8);
    pub const SLICE_AXIS_Y: Self = Self((2) as i8);
    pub const SLICE_AXIS_Z: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_SliceAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_SliceAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_SliceAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_SliceAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SLICE_AXIS_AUTO: eFluidDomain_SliceAxis = eFluidDomain_SliceAxis::SLICE_AXIS_AUTO;
pub const SLICE_AXIS_X: eFluidDomain_SliceAxis = eFluidDomain_SliceAxis::SLICE_AXIS_X;
pub const SLICE_AXIS_Y: eFluidDomain_SliceAxis = eFluidDomain_SliceAxis::SLICE_AXIS_Y;
pub const SLICE_AXIS_Z: eFluidDomain_SliceAxis = eFluidDomain_SliceAxis::SLICE_AXIS_Z;

/// DNA enumeration `FLUID_DisplayInterpolationMethod` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FLUID_DisplayInterpolationMethod(pub i8);
impl FLUID_DisplayInterpolationMethod {
    pub const FLUID_DISPLAY_INTERP_LINEAR: Self = Self((0) as i8);
    pub const FLUID_DISPLAY_INTERP_CUBIC: Self = Self((1) as i8);
    pub const FLUID_DISPLAY_INTERP_CLOSEST: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for FLUID_DisplayInterpolationMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FLUID_DisplayInterpolationMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FLUID_DisplayInterpolationMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for FLUID_DisplayInterpolationMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DISPLAY_INTERP_LINEAR: FLUID_DisplayInterpolationMethod = FLUID_DisplayInterpolationMethod::FLUID_DISPLAY_INTERP_LINEAR;
pub const FLUID_DISPLAY_INTERP_CUBIC: FLUID_DisplayInterpolationMethod = FLUID_DisplayInterpolationMethod::FLUID_DISPLAY_INTERP_CUBIC;
pub const FLUID_DISPLAY_INTERP_CLOSEST: FLUID_DisplayInterpolationMethod = FLUID_DisplayInterpolationMethod::FLUID_DISPLAY_INTERP_CLOSEST;

/// DNA enumeration `eFluidDomain_VectorDrawType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_VectorDrawType(pub i8);
impl eFluidDomain_VectorDrawType {
    pub const VECTOR_DRAW_NEEDLE: Self = Self((0) as i8);
    pub const VECTOR_DRAW_STREAMLINE: Self = Self((1) as i8);
    pub const VECTOR_DRAW_MAC: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_VectorDrawType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_VectorDrawType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_VectorDrawType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_VectorDrawType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const VECTOR_DRAW_NEEDLE: eFluidDomain_VectorDrawType = eFluidDomain_VectorDrawType::VECTOR_DRAW_NEEDLE;
pub const VECTOR_DRAW_STREAMLINE: eFluidDomain_VectorDrawType = eFluidDomain_VectorDrawType::VECTOR_DRAW_STREAMLINE;
pub const VECTOR_DRAW_MAC: eFluidDomain_VectorDrawType = eFluidDomain_VectorDrawType::VECTOR_DRAW_MAC;

/// DNA enumeration `eFluidDomain_VectorDrawMAC` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_VectorDrawMAC(pub i8);
impl eFluidDomain_VectorDrawMAC {
    pub const VECTOR_DRAW_MAC_X: Self = Self(((1 << 0)) as i8);
    pub const VECTOR_DRAW_MAC_Y: Self = Self(((1 << 1)) as i8);
    pub const VECTOR_DRAW_MAC_Z: Self = Self(((1 << 2)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_VectorDrawMAC { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_VectorDrawMAC { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_VectorDrawMAC { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_VectorDrawMAC { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const VECTOR_DRAW_MAC_X: eFluidDomain_VectorDrawMAC = eFluidDomain_VectorDrawMAC::VECTOR_DRAW_MAC_X;
pub const VECTOR_DRAW_MAC_Y: eFluidDomain_VectorDrawMAC = eFluidDomain_VectorDrawMAC::VECTOR_DRAW_MAC_Y;
pub const VECTOR_DRAW_MAC_Z: eFluidDomain_VectorDrawMAC = eFluidDomain_VectorDrawMAC::VECTOR_DRAW_MAC_Z;

/// DNA enumeration `FLUID_DisplayVectorField` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FLUID_DisplayVectorField(pub i8);
impl FLUID_DisplayVectorField {
    pub const FLUID_DOMAIN_VECTOR_FIELD_VELOCITY: Self = Self((0) as i8);
    pub const FLUID_DOMAIN_VECTOR_FIELD_GUIDE_VELOCITY: Self = Self((1) as i8);
    pub const FLUID_DOMAIN_VECTOR_FIELD_FORCE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for FLUID_DisplayVectorField { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FLUID_DisplayVectorField { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FLUID_DisplayVectorField { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for FLUID_DisplayVectorField { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_VECTOR_FIELD_VELOCITY: FLUID_DisplayVectorField = FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_VELOCITY;
pub const FLUID_DOMAIN_VECTOR_FIELD_GUIDE_VELOCITY: FLUID_DisplayVectorField = FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_GUIDE_VELOCITY;
pub const FLUID_DOMAIN_VECTOR_FIELD_FORCE: FLUID_DisplayVectorField = FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_FORCE;

/// DNA enumeration `eFluidDomain_SndParticleBoundary` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_SndParticleBoundary(pub i8);
impl eFluidDomain_SndParticleBoundary {
    pub const SNDPARTICLE_BOUNDARY_DELETE: Self = Self((0) as i8);
    pub const SNDPARTICLE_BOUNDARY_PUSHOUT: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_SndParticleBoundary { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_SndParticleBoundary { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_SndParticleBoundary { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_SndParticleBoundary { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SNDPARTICLE_BOUNDARY_DELETE: eFluidDomain_SndParticleBoundary = eFluidDomain_SndParticleBoundary::SNDPARTICLE_BOUNDARY_DELETE;
pub const SNDPARTICLE_BOUNDARY_PUSHOUT: eFluidDomain_SndParticleBoundary = eFluidDomain_SndParticleBoundary::SNDPARTICLE_BOUNDARY_PUSHOUT;

/// DNA enumeration `eFluidDomain_SndParticleCombinedExport` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_SndParticleCombinedExport(pub i8);
impl eFluidDomain_SndParticleCombinedExport {
    pub const SNDPARTICLE_COMBINED_EXPORT_OFF: Self = Self((0) as i8);
    pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM: Self = Self((1) as i8);
    pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_BUBBLE: Self = Self((2) as i8);
    pub const SNDPARTICLE_COMBINED_EXPORT_FOAM_BUBBLE: Self = Self((3) as i8);
    pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM_BUBBLE: Self = Self((4) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_SndParticleCombinedExport { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_SndParticleCombinedExport { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_SndParticleCombinedExport { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_SndParticleCombinedExport { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SNDPARTICLE_COMBINED_EXPORT_OFF: eFluidDomain_SndParticleCombinedExport = eFluidDomain_SndParticleCombinedExport::SNDPARTICLE_COMBINED_EXPORT_OFF;
pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM: eFluidDomain_SndParticleCombinedExport = eFluidDomain_SndParticleCombinedExport::SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM;
pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_BUBBLE: eFluidDomain_SndParticleCombinedExport = eFluidDomain_SndParticleCombinedExport::SNDPARTICLE_COMBINED_EXPORT_SPRAY_BUBBLE;
pub const SNDPARTICLE_COMBINED_EXPORT_FOAM_BUBBLE: eFluidDomain_SndParticleCombinedExport = eFluidDomain_SndParticleCombinedExport::SNDPARTICLE_COMBINED_EXPORT_FOAM_BUBBLE;
pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM_BUBBLE: eFluidDomain_SndParticleCombinedExport = eFluidDomain_SndParticleCombinedExport::SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM_BUBBLE;

/// DNA enumeration `eFluidDomain_CobaField` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_CobaField(pub i8);
impl eFluidDomain_CobaField {
    pub const FLUID_DOMAIN_FIELD_DENSITY: Self = Self((0) as i8);
    pub const FLUID_DOMAIN_FIELD_HEAT: Self = Self((1) as i8);
    pub const FLUID_DOMAIN_FIELD_FUEL: Self = Self((2) as i8);
    pub const FLUID_DOMAIN_FIELD_REACT: Self = Self((3) as i8);
    pub const FLUID_DOMAIN_FIELD_FLAME: Self = Self((4) as i8);
    pub const FLUID_DOMAIN_FIELD_VELOCITY_X: Self = Self((5) as i8);
    pub const FLUID_DOMAIN_FIELD_VELOCITY_Y: Self = Self((6) as i8);
    pub const FLUID_DOMAIN_FIELD_VELOCITY_Z: Self = Self((7) as i8);
    pub const FLUID_DOMAIN_FIELD_COLOR_R: Self = Self((8) as i8);
    pub const FLUID_DOMAIN_FIELD_COLOR_G: Self = Self((9) as i8);
    pub const FLUID_DOMAIN_FIELD_COLOR_B: Self = Self((10) as i8);
    pub const FLUID_DOMAIN_FIELD_FORCE_X: Self = Self((11) as i8);
    pub const FLUID_DOMAIN_FIELD_FORCE_Y: Self = Self((12) as i8);
    pub const FLUID_DOMAIN_FIELD_FORCE_Z: Self = Self((13) as i8);
    pub const FLUID_DOMAIN_FIELD_PHI: Self = Self((14) as i8);
    pub const FLUID_DOMAIN_FIELD_PHI_IN: Self = Self((15) as i8);
    pub const FLUID_DOMAIN_FIELD_PHI_OUT: Self = Self((16) as i8);
    pub const FLUID_DOMAIN_FIELD_PHI_OBSTACLE: Self = Self((17) as i8);
    pub const FLUID_DOMAIN_FIELD_FLAGS: Self = Self((18) as i8);
    pub const FLUID_DOMAIN_FIELD_PRESSURE: Self = Self((19) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_CobaField { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_CobaField { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_CobaField { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_CobaField { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_FIELD_DENSITY: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_DENSITY;
pub const FLUID_DOMAIN_FIELD_HEAT: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_HEAT;
pub const FLUID_DOMAIN_FIELD_FUEL: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_FUEL;
pub const FLUID_DOMAIN_FIELD_REACT: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_REACT;
pub const FLUID_DOMAIN_FIELD_FLAME: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_FLAME;
pub const FLUID_DOMAIN_FIELD_VELOCITY_X: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_VELOCITY_X;
pub const FLUID_DOMAIN_FIELD_VELOCITY_Y: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_VELOCITY_Y;
pub const FLUID_DOMAIN_FIELD_VELOCITY_Z: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_VELOCITY_Z;
pub const FLUID_DOMAIN_FIELD_COLOR_R: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_COLOR_R;
pub const FLUID_DOMAIN_FIELD_COLOR_G: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_COLOR_G;
pub const FLUID_DOMAIN_FIELD_COLOR_B: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_COLOR_B;
pub const FLUID_DOMAIN_FIELD_FORCE_X: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_FORCE_X;
pub const FLUID_DOMAIN_FIELD_FORCE_Y: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_FORCE_Y;
pub const FLUID_DOMAIN_FIELD_FORCE_Z: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_FORCE_Z;
pub const FLUID_DOMAIN_FIELD_PHI: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_PHI;
pub const FLUID_DOMAIN_FIELD_PHI_IN: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_PHI_IN;
pub const FLUID_DOMAIN_FIELD_PHI_OUT: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_PHI_OUT;
pub const FLUID_DOMAIN_FIELD_PHI_OBSTACLE: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_PHI_OBSTACLE;
pub const FLUID_DOMAIN_FIELD_FLAGS: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_FLAGS;
pub const FLUID_DOMAIN_FIELD_PRESSURE: eFluidDomain_CobaField = eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_PRESSURE;

/// DNA enumeration `eFluidDomain_GridlineColorField` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_GridlineColorField(pub i8);
impl eFluidDomain_GridlineColorField {
    pub const FLUID_GRIDLINE_COLOR_TYPE_NONE: Self = Self((0) as i8);
    pub const FLUID_GRIDLINE_COLOR_TYPE_FLAGS: Self = Self((1) as i8);
    pub const FLUID_GRIDLINE_COLOR_TYPE_RANGE: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_GridlineColorField { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_GridlineColorField { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_GridlineColorField { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_GridlineColorField { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_GRIDLINE_COLOR_TYPE_NONE: eFluidDomain_GridlineColorField = eFluidDomain_GridlineColorField::FLUID_GRIDLINE_COLOR_TYPE_NONE;
pub const FLUID_GRIDLINE_COLOR_TYPE_FLAGS: eFluidDomain_GridlineColorField = eFluidDomain_GridlineColorField::FLUID_GRIDLINE_COLOR_TYPE_FLAGS;
pub const FLUID_GRIDLINE_COLOR_TYPE_RANGE: eFluidDomain_GridlineColorField = eFluidDomain_GridlineColorField::FLUID_GRIDLINE_COLOR_TYPE_RANGE;

/// DNA enumeration `eFluidDomain_GridlineCellFilter` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_GridlineCellFilter(pub i8);
impl eFluidDomain_GridlineCellFilter {
    pub const FLUID_CELL_TYPE_NONE: Self = Self((0) as i8);
    pub const FLUID_CELL_TYPE_FLUID: Self = Self(((1 << 0)) as i8);
    pub const FLUID_CELL_TYPE_OBSTACLE: Self = Self(((1 << 1)) as i8);
    pub const FLUID_CELL_TYPE_EMPTY: Self = Self(((1 << 2)) as i8);
    pub const FLUID_CELL_TYPE_INFLOW: Self = Self(((1 << 3)) as i8);
    pub const FLUID_CELL_TYPE_OUTFLOW: Self = Self(((1 << 4)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_GridlineCellFilter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_GridlineCellFilter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_GridlineCellFilter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_GridlineCellFilter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_CELL_TYPE_NONE: eFluidDomain_GridlineCellFilter = eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_NONE;
pub const FLUID_CELL_TYPE_FLUID: eFluidDomain_GridlineCellFilter = eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_FLUID;
pub const FLUID_CELL_TYPE_OBSTACLE: eFluidDomain_GridlineCellFilter = eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_OBSTACLE;
pub const FLUID_CELL_TYPE_EMPTY: eFluidDomain_GridlineCellFilter = eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_EMPTY;
pub const FLUID_CELL_TYPE_INFLOW: eFluidDomain_GridlineCellFilter = eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_INFLOW;
pub const FLUID_CELL_TYPE_OUTFLOW: eFluidDomain_GridlineCellFilter = eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_OUTFLOW;

/// DNA enumeration `eFluidDomain_Type` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_Type(pub i16);
impl eFluidDomain_Type {
    pub const FLUID_DOMAIN_TYPE_GAS: Self = Self((0) as i16);
    pub const FLUID_DOMAIN_TYPE_LIQUID: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_TYPE_GAS: eFluidDomain_Type = eFluidDomain_Type::FLUID_DOMAIN_TYPE_GAS;
pub const FLUID_DOMAIN_TYPE_LIQUID: eFluidDomain_Type = eFluidDomain_Type::FLUID_DOMAIN_TYPE_LIQUID;

/// DNA enumeration `eFluidDomain_MeshGenerator` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_MeshGenerator(pub i16);
impl eFluidDomain_MeshGenerator {
    pub const FLUID_DOMAIN_MESH_IMPROVED: Self = Self((0) as i16);
    pub const FLUID_DOMAIN_MESH_UNION: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_MeshGenerator { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_MeshGenerator { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_MeshGenerator { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_MeshGenerator { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_MESH_IMPROVED: eFluidDomain_MeshGenerator = eFluidDomain_MeshGenerator::FLUID_DOMAIN_MESH_IMPROVED;
pub const FLUID_DOMAIN_MESH_UNION: eFluidDomain_MeshGenerator = eFluidDomain_MeshGenerator::FLUID_DOMAIN_MESH_UNION;

/// DNA enumeration `eFluidDomain_GuideSource` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_GuideSource(pub i16);
impl eFluidDomain_GuideSource {
    pub const FLUID_DOMAIN_GUIDE_SRC_DOMAIN: Self = Self((0) as i16);
    pub const FLUID_DOMAIN_GUIDE_SRC_EFFECTOR: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_GuideSource { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_GuideSource { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_GuideSource { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_GuideSource { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_GUIDE_SRC_DOMAIN: eFluidDomain_GuideSource = eFluidDomain_GuideSource::FLUID_DOMAIN_GUIDE_SRC_DOMAIN;
pub const FLUID_DOMAIN_GUIDE_SRC_EFFECTOR: eFluidDomain_GuideSource = eFluidDomain_GuideSource::FLUID_DOMAIN_GUIDE_SRC_EFFECTOR;

/// DNA enumeration `eFluidDomain_ActiveFields` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_ActiveFields(pub i32);
impl eFluidDomain_ActiveFields {
    pub const FLUID_DOMAIN_ACTIVE_HEAT: Self = Self(((1 << 0)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_FIRE: Self = Self(((1 << 1)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_COLORS: Self = Self(((1 << 2)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_COLOR_SET: Self = Self(((1 << 3)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_OBSTACLE: Self = Self(((1 << 4)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_GUIDE: Self = Self(((1 << 5)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_INVEL: Self = Self(((1 << 6)) as i32);
    pub const FLUID_DOMAIN_ACTIVE_OUTFLOW: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_ActiveFields { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_ActiveFields { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_ActiveFields { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_ActiveFields { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_ACTIVE_HEAT: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_HEAT;
pub const FLUID_DOMAIN_ACTIVE_FIRE: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_FIRE;
pub const FLUID_DOMAIN_ACTIVE_COLORS: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_COLORS;
pub const FLUID_DOMAIN_ACTIVE_COLOR_SET: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_COLOR_SET;
pub const FLUID_DOMAIN_ACTIVE_OBSTACLE: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_OBSTACLE;
pub const FLUID_DOMAIN_ACTIVE_GUIDE: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_GUIDE;
pub const FLUID_DOMAIN_ACTIVE_INVEL: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_INVEL;
pub const FLUID_DOMAIN_ACTIVE_OUTFLOW: eFluidDomain_ActiveFields = eFluidDomain_ActiveFields::FLUID_DOMAIN_ACTIVE_OUTFLOW;

/// DNA enumeration `eFluidDomain_ParticleTypes` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_ParticleTypes(pub i32);
impl eFluidDomain_ParticleTypes {
    pub const FLUID_DOMAIN_PARTICLE_FLIP: Self = Self(((1 << 0)) as i32);
    pub const FLUID_DOMAIN_PARTICLE_SPRAY: Self = Self(((1 << 1)) as i32);
    pub const FLUID_DOMAIN_PARTICLE_BUBBLE: Self = Self(((1 << 2)) as i32);
    pub const FLUID_DOMAIN_PARTICLE_FOAM: Self = Self(((1 << 3)) as i32);
    pub const FLUID_DOMAIN_PARTICLE_TRACER: Self = Self(((1 << 4)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_ParticleTypes { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_ParticleTypes { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_ParticleTypes { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_ParticleTypes { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_PARTICLE_FLIP: eFluidDomain_ParticleTypes = eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_FLIP;
pub const FLUID_DOMAIN_PARTICLE_SPRAY: eFluidDomain_ParticleTypes = eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_SPRAY;
pub const FLUID_DOMAIN_PARTICLE_BUBBLE: eFluidDomain_ParticleTypes = eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_BUBBLE;
pub const FLUID_DOMAIN_PARTICLE_FOAM: eFluidDomain_ParticleTypes = eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_FOAM;
pub const FLUID_DOMAIN_PARTICLE_TRACER: eFluidDomain_ParticleTypes = eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_TRACER;

/// DNA enumeration `eFluidDomain_SimMethod` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_SimMethod(pub i16);
impl eFluidDomain_SimMethod {
    pub const FLUID_DOMAIN_METHOD_FLIP: Self = Self(((1 << 0)) as i16);
    pub const FLUID_DOMAIN_METHOD_APIC: Self = Self(((1 << 1)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_SimMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_SimMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_SimMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_SimMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_METHOD_FLIP: eFluidDomain_SimMethod = eFluidDomain_SimMethod::FLUID_DOMAIN_METHOD_FLIP;
pub const FLUID_DOMAIN_METHOD_APIC: eFluidDomain_SimMethod = eFluidDomain_SimMethod::FLUID_DOMAIN_METHOD_APIC;

/// DNA enumeration `eFluidDomain_CacheFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_CacheFlag(pub i32);
impl eFluidDomain_CacheFlag {
    pub const FLUID_DOMAIN_BAKING_DATA: Self = Self(((1 << 0)) as i32);
    pub const FLUID_DOMAIN_BAKED_DATA: Self = Self(((1 << 1)) as i32);
    pub const FLUID_DOMAIN_BAKING_NOISE: Self = Self(((1 << 2)) as i32);
    pub const FLUID_DOMAIN_BAKED_NOISE: Self = Self(((1 << 3)) as i32);
    pub const FLUID_DOMAIN_BAKING_MESH: Self = Self(((1 << 4)) as i32);
    pub const FLUID_DOMAIN_BAKED_MESH: Self = Self(((1 << 5)) as i32);
    pub const FLUID_DOMAIN_BAKING_PARTICLES: Self = Self(((1 << 6)) as i32);
    pub const FLUID_DOMAIN_BAKED_PARTICLES: Self = Self(((1 << 7)) as i32);
    pub const FLUID_DOMAIN_BAKING_GUIDE: Self = Self(((1 << 8)) as i32);
    pub const FLUID_DOMAIN_BAKED_GUIDE: Self = Self(((1 << 9)) as i32);
    pub const FLUID_DOMAIN_OUTDATED_DATA: Self = Self(((1 << 10)) as i32);
    pub const FLUID_DOMAIN_OUTDATED_NOISE: Self = Self(((1 << 11)) as i32);
    pub const FLUID_DOMAIN_OUTDATED_MESH: Self = Self(((1 << 12)) as i32);
    pub const FLUID_DOMAIN_OUTDATED_PARTICLES: Self = Self(((1 << 13)) as i32);
    pub const FLUID_DOMAIN_OUTDATED_GUIDE: Self = Self(((1 << 14)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_CacheFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_CacheFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_CacheFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_CacheFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_BAKING_DATA: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_DATA;
pub const FLUID_DOMAIN_BAKED_DATA: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_DATA;
pub const FLUID_DOMAIN_BAKING_NOISE: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_NOISE;
pub const FLUID_DOMAIN_BAKED_NOISE: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_NOISE;
pub const FLUID_DOMAIN_BAKING_MESH: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_MESH;
pub const FLUID_DOMAIN_BAKED_MESH: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_MESH;
pub const FLUID_DOMAIN_BAKING_PARTICLES: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_PARTICLES;
pub const FLUID_DOMAIN_BAKED_PARTICLES: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_PARTICLES;
pub const FLUID_DOMAIN_BAKING_GUIDE: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_GUIDE;
pub const FLUID_DOMAIN_BAKED_GUIDE: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_GUIDE;
pub const FLUID_DOMAIN_OUTDATED_DATA: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_DATA;
pub const FLUID_DOMAIN_OUTDATED_NOISE: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_NOISE;
pub const FLUID_DOMAIN_OUTDATED_MESH: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_MESH;
pub const FLUID_DOMAIN_OUTDATED_PARTICLES: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_PARTICLES;
pub const FLUID_DOMAIN_OUTDATED_GUIDE: eFluidDomain_CacheFlag = eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_GUIDE;

/// DNA enumeration `eFluidDomain_GridType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_GridType(pub i32);
impl eFluidDomain_GridType {
    pub const FLUID_DOMAIN_GRID_FLOAT: Self = Self((0) as i32);
    pub const FLUID_DOMAIN_GRID_INT: Self = Self((1) as i32);
    pub const FLUID_DOMAIN_GRID_VEC3F: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_GridType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_GridType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_GridType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_GridType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_GRID_FLOAT: eFluidDomain_GridType = eFluidDomain_GridType::FLUID_DOMAIN_GRID_FLOAT;
pub const FLUID_DOMAIN_GRID_INT: eFluidDomain_GridType = eFluidDomain_GridType::FLUID_DOMAIN_GRID_INT;
pub const FLUID_DOMAIN_GRID_VEC3F: eFluidDomain_GridType = eFluidDomain_GridType::FLUID_DOMAIN_GRID_VEC3F;

/// DNA enumeration `eFluidDomain_CacheFilesMode` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_CacheFilesMode(pub i32);
impl eFluidDomain_CacheFilesMode {
    pub const FLUID_DOMAIN_CACHE_FILES_SINGLE: Self = Self((0) as i32);
    pub const FLUID_DOMAIN_CACHE_FILES_COMBINED: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_CacheFilesMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_CacheFilesMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_CacheFilesMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_CacheFilesMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_CACHE_FILES_SINGLE: eFluidDomain_CacheFilesMode = eFluidDomain_CacheFilesMode::FLUID_DOMAIN_CACHE_FILES_SINGLE;
pub const FLUID_DOMAIN_CACHE_FILES_COMBINED: eFluidDomain_CacheFilesMode = eFluidDomain_CacheFilesMode::FLUID_DOMAIN_CACHE_FILES_COMBINED;

/// DNA enumeration `eFluidDomain_CacheType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_CacheType(pub i16);
impl eFluidDomain_CacheType {
    pub const FLUID_DOMAIN_CACHE_REPLAY: Self = Self((0) as i16);
    pub const FLUID_DOMAIN_CACHE_MODULAR: Self = Self((1) as i16);
    pub const FLUID_DOMAIN_CACHE_ALL: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_CacheType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_CacheType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_CacheType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_CacheType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_DOMAIN_CACHE_REPLAY: eFluidDomain_CacheType = eFluidDomain_CacheType::FLUID_DOMAIN_CACHE_REPLAY;
pub const FLUID_DOMAIN_CACHE_MODULAR: eFluidDomain_CacheType = eFluidDomain_CacheType::FLUID_DOMAIN_CACHE_MODULAR;
pub const FLUID_DOMAIN_CACHE_ALL: eFluidDomain_CacheType = eFluidDomain_CacheType::FLUID_DOMAIN_CACHE_ALL;

/// DNA enumeration `eFluidDomain_OpenVDBCompression` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_OpenVDBCompression(pub i32);
impl eFluidDomain_OpenVDBCompression {
    pub const VDB_COMPRESSION_BLOSC: Self = Self((0) as i32);
    pub const VDB_COMPRESSION_ZIP: Self = Self((1) as i32);
    pub const VDB_COMPRESSION_NONE: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_OpenVDBCompression { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_OpenVDBCompression { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_OpenVDBCompression { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_OpenVDBCompression { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const VDB_COMPRESSION_BLOSC: eFluidDomain_OpenVDBCompression = eFluidDomain_OpenVDBCompression::VDB_COMPRESSION_BLOSC;
pub const VDB_COMPRESSION_ZIP: eFluidDomain_OpenVDBCompression = eFluidDomain_OpenVDBCompression::VDB_COMPRESSION_ZIP;
pub const VDB_COMPRESSION_NONE: eFluidDomain_OpenVDBCompression = eFluidDomain_OpenVDBCompression::VDB_COMPRESSION_NONE;

/// DNA enumeration `eFluidDomain_OpenVDBDepth` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_OpenVDBDepth(pub i8);
impl eFluidDomain_OpenVDBDepth {
    pub const VDB_PRECISION_HALF_FLOAT: Self = Self((0) as i8);
    pub const VDB_PRECISION_FULL_FLOAT: Self = Self((1) as i8);
    pub const VDB_PRECISION_MINI_FLOAT: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_OpenVDBDepth { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_OpenVDBDepth { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_OpenVDBDepth { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_OpenVDBDepth { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const VDB_PRECISION_HALF_FLOAT: eFluidDomain_OpenVDBDepth = eFluidDomain_OpenVDBDepth::VDB_PRECISION_HALF_FLOAT;
pub const VDB_PRECISION_FULL_FLOAT: eFluidDomain_OpenVDBDepth = eFluidDomain_OpenVDBDepth::VDB_PRECISION_FULL_FLOAT;
pub const VDB_PRECISION_MINI_FLOAT: eFluidDomain_OpenVDBDepth = eFluidDomain_OpenVDBDepth::VDB_PRECISION_MINI_FLOAT;

/// DNA enumeration `eFluidDomain_CacheComp` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_CacheComp(pub i32);
impl eFluidDomain_CacheComp {
    pub const SM_CACHE_LIGHT: Self = Self((0) as i32);
    pub const SM_CACHE_HEAVY: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_CacheComp { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_CacheComp { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_CacheComp { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_CacheComp { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SM_CACHE_LIGHT: eFluidDomain_CacheComp = eFluidDomain_CacheComp::SM_CACHE_LIGHT;
pub const SM_CACHE_HEAVY: eFluidDomain_CacheComp = eFluidDomain_CacheComp::SM_CACHE_HEAVY;

/// DNA enumeration `eFluidDomain_HighresSampling` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidDomain_HighresSampling(pub i32);
impl eFluidDomain_HighresSampling {
    pub const SM_HRES_NEAREST: Self = Self((0) as i32);
    pub const SM_HRES_LINEAR: Self = Self((1) as i32);
    pub const SM_HRES_FULLSAMPLE: Self = Self((2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidDomain_HighresSampling { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidDomain_HighresSampling { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidDomain_HighresSampling { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidDomain_HighresSampling { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SM_HRES_NEAREST: eFluidDomain_HighresSampling = eFluidDomain_HighresSampling::SM_HRES_NEAREST;
pub const SM_HRES_LINEAR: eFluidDomain_HighresSampling = eFluidDomain_HighresSampling::SM_HRES_LINEAR;
pub const SM_HRES_FULLSAMPLE: eFluidDomain_HighresSampling = eFluidDomain_HighresSampling::SM_HRES_FULLSAMPLE;

/// DNA enumeration `eFluidFlow_Type` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidFlow_Type(pub i16);
impl eFluidFlow_Type {
    pub const FLUID_FLOW_TYPE_SMOKE: Self = Self((1) as i16);
    pub const FLUID_FLOW_TYPE_FIRE: Self = Self((2) as i16);
    pub const FLUID_FLOW_TYPE_SMOKEFIRE: Self = Self((3) as i16);
    pub const FLUID_FLOW_TYPE_LIQUID: Self = Self((4) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidFlow_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidFlow_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidFlow_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidFlow_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_FLOW_TYPE_SMOKE: eFluidFlow_Type = eFluidFlow_Type::FLUID_FLOW_TYPE_SMOKE;
pub const FLUID_FLOW_TYPE_FIRE: eFluidFlow_Type = eFluidFlow_Type::FLUID_FLOW_TYPE_FIRE;
pub const FLUID_FLOW_TYPE_SMOKEFIRE: eFluidFlow_Type = eFluidFlow_Type::FLUID_FLOW_TYPE_SMOKEFIRE;
pub const FLUID_FLOW_TYPE_LIQUID: eFluidFlow_Type = eFluidFlow_Type::FLUID_FLOW_TYPE_LIQUID;

/// DNA enumeration `eFluidFlow_Behavior` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidFlow_Behavior(pub i16);
impl eFluidFlow_Behavior {
    pub const FLUID_FLOW_BEHAVIOR_INFLOW: Self = Self((0) as i16);
    pub const FLUID_FLOW_BEHAVIOR_OUTFLOW: Self = Self((1) as i16);
    pub const FLUID_FLOW_BEHAVIOR_GEOMETRY: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidFlow_Behavior { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidFlow_Behavior { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidFlow_Behavior { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidFlow_Behavior { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_FLOW_BEHAVIOR_INFLOW: eFluidFlow_Behavior = eFluidFlow_Behavior::FLUID_FLOW_BEHAVIOR_INFLOW;
pub const FLUID_FLOW_BEHAVIOR_OUTFLOW: eFluidFlow_Behavior = eFluidFlow_Behavior::FLUID_FLOW_BEHAVIOR_OUTFLOW;
pub const FLUID_FLOW_BEHAVIOR_GEOMETRY: eFluidFlow_Behavior = eFluidFlow_Behavior::FLUID_FLOW_BEHAVIOR_GEOMETRY;

/// DNA enumeration `eFluidFlow_Source` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidFlow_Source(pub i16);
impl eFluidFlow_Source {
    pub const FLUID_FLOW_SOURCE_PARTICLES: Self = Self((0) as i16);
    pub const FLUID_FLOW_SOURCE_MESH: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidFlow_Source { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidFlow_Source { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidFlow_Source { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidFlow_Source { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_FLOW_SOURCE_PARTICLES: eFluidFlow_Source = eFluidFlow_Source::FLUID_FLOW_SOURCE_PARTICLES;
pub const FLUID_FLOW_SOURCE_MESH: eFluidFlow_Source = eFluidFlow_Source::FLUID_FLOW_SOURCE_MESH;

/// DNA enumeration `eFluidFlow_TextureType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidFlow_TextureType(pub i16);
impl eFluidFlow_TextureType {
    pub const FLUID_FLOW_TEXTURE_MAP_AUTO: Self = Self((0) as i16);
    pub const FLUID_FLOW_TEXTURE_MAP_UV: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidFlow_TextureType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidFlow_TextureType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidFlow_TextureType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidFlow_TextureType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_FLOW_TEXTURE_MAP_AUTO: eFluidFlow_TextureType = eFluidFlow_TextureType::FLUID_FLOW_TEXTURE_MAP_AUTO;
pub const FLUID_FLOW_TEXTURE_MAP_UV: eFluidFlow_TextureType = eFluidFlow_TextureType::FLUID_FLOW_TEXTURE_MAP_UV;

/// DNA enumeration `eFluidFlow_Flags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidFlow_Flags(pub i32);
impl eFluidFlow_Flags {
    pub const FLUID_FLOW_ABSOLUTE: Self = Self(((1 << 1)) as i32);
    pub const FLUID_FLOW_INITVELOCITY: Self = Self(((1 << 2)) as i32);
    pub const FLUID_FLOW_TEXTUREEMIT: Self = Self(((1 << 3)) as i32);
    pub const FLUID_FLOW_USE_PART_SIZE: Self = Self(((1 << 4)) as i32);
    pub const FLUID_FLOW_USE_INFLOW: Self = Self(((1 << 5)) as i32);
    pub const FLUID_FLOW_USE_PLANE_INIT: Self = Self(((1 << 6)) as i32);
    pub const FLUID_FLOW_NEEDS_UPDATE: Self = Self(((1 << 7)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidFlow_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidFlow_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidFlow_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidFlow_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_FLOW_ABSOLUTE: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_ABSOLUTE;
pub const FLUID_FLOW_INITVELOCITY: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_INITVELOCITY;
pub const FLUID_FLOW_TEXTUREEMIT: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_TEXTUREEMIT;
pub const FLUID_FLOW_USE_PART_SIZE: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_USE_PART_SIZE;
pub const FLUID_FLOW_USE_INFLOW: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_USE_INFLOW;
pub const FLUID_FLOW_USE_PLANE_INIT: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_USE_PLANE_INIT;
pub const FLUID_FLOW_NEEDS_UPDATE: eFluidFlow_Flags = eFluidFlow_Flags::FLUID_FLOW_NEEDS_UPDATE;

/// DNA enumeration `eFluidEffector_Type` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidEffector_Type(pub i16);
impl eFluidEffector_Type {
    pub const FLUID_EFFECTOR_TYPE_COLLISION: Self = Self((0) as i16);
    pub const FLUID_EFFECTOR_TYPE_GUIDE: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidEffector_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidEffector_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidEffector_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidEffector_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_EFFECTOR_TYPE_COLLISION: eFluidEffector_Type = eFluidEffector_Type::FLUID_EFFECTOR_TYPE_COLLISION;
pub const FLUID_EFFECTOR_TYPE_GUIDE: eFluidEffector_Type = eFluidEffector_Type::FLUID_EFFECTOR_TYPE_GUIDE;

/// DNA enumeration `eFluidEffector_GuideMode` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidEffector_GuideMode(pub i16);
impl eFluidEffector_GuideMode {
    pub const FLUID_EFFECTOR_GUIDE_MAX: Self = Self((0) as i16);
    pub const FLUID_EFFECTOR_GUIDE_MIN: Self = Self((1) as i16);
    pub const FLUID_EFFECTOR_GUIDE_OVERRIDE: Self = Self((2) as i16);
    pub const FLUID_EFFECTOR_GUIDE_AVERAGED: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidEffector_GuideMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidEffector_GuideMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidEffector_GuideMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidEffector_GuideMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_EFFECTOR_GUIDE_MAX: eFluidEffector_GuideMode = eFluidEffector_GuideMode::FLUID_EFFECTOR_GUIDE_MAX;
pub const FLUID_EFFECTOR_GUIDE_MIN: eFluidEffector_GuideMode = eFluidEffector_GuideMode::FLUID_EFFECTOR_GUIDE_MIN;
pub const FLUID_EFFECTOR_GUIDE_OVERRIDE: eFluidEffector_GuideMode = eFluidEffector_GuideMode::FLUID_EFFECTOR_GUIDE_OVERRIDE;
pub const FLUID_EFFECTOR_GUIDE_AVERAGED: eFluidEffector_GuideMode = eFluidEffector_GuideMode::FLUID_EFFECTOR_GUIDE_AVERAGED;

/// DNA enumeration `eFluidEffector_Flags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eFluidEffector_Flags(pub i32);
impl eFluidEffector_Flags {
    pub const FLUID_EFFECTOR_USE_EFFEC: Self = Self(((1 << 1)) as i32);
    pub const FLUID_EFFECTOR_USE_PLANE_INIT: Self = Self(((1 << 2)) as i32);
    pub const FLUID_EFFECTOR_NEEDS_UPDATE: Self = Self(((1 << 3)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eFluidEffector_Flags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eFluidEffector_Flags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eFluidEffector_Flags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eFluidEffector_Flags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const FLUID_EFFECTOR_USE_EFFEC: eFluidEffector_Flags = eFluidEffector_Flags::FLUID_EFFECTOR_USE_EFFEC;
pub const FLUID_EFFECTOR_USE_PLANE_INIT: eFluidEffector_Flags = eFluidEffector_Flags::FLUID_EFFECTOR_USE_PLANE_INIT;
pub const FLUID_EFFECTOR_NEEDS_UPDATE: eFluidEffector_Flags = eFluidEffector_Flags::FLUID_EFFECTOR_NEEDS_UPDATE;

/// DNA struct `FluidDomainSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct FluidDomainSettings {
    pub fmd: *mut FluidModifierData,
    pub fluid: *mut MANTA,
    pub fluid_old: *mut MANTA,
    pub fluid_mutex: *mut core::ffi::c_void,
    pub fluid_group: *mut Collection,
    pub force_group: *mut Collection,
    pub effector_group: *mut Collection,
    pub tex_density: *mut Texture,
    pub tex_color: *mut Texture,
    pub tex_wt: *mut Texture,
    pub tex_shadow: *mut Texture,
    pub tex_flame: *mut Texture,
    pub tex_flame_coba: *mut Texture,
    pub tex_coba: *mut Texture,
    pub tex_field: *mut Texture,
    pub tex_velocity_x: *mut Texture,
    pub tex_velocity_y: *mut Texture,
    pub tex_velocity_z: *mut Texture,
    pub tex_flags: *mut Texture,
    pub tex_range_field: *mut Texture,
    pub guide_parent: *mut Object,
    pub effector_weights: *mut EffectorWeights,
    pub p0: [f32; 3],
    pub p1: [f32; 3],
    pub dp0: [f32; 3],
    pub cell_size: [f32; 3],
    pub global_size: [f32; 3],
    pub prev_loc: [f32; 3],
    pub shift: [i32; 3],
    pub shift_f: [f32; 3],
    pub obj_shift_f: [f32; 3],
    pub imat: [[f32; 4]; 4],
    pub obmat: [[f32; 4]; 4],
    pub fluidmat: [[f32; 4]; 4],
    pub fluidmat_wt: [[f32; 4]; 4],
    pub base_res: [i32; 3],
    pub res_min: [i32; 3],
    pub res_max: [i32; 3],
    pub res: [i32; 3],
    pub total_cells: i32,
    pub dx: f32,
    pub scale: f32,
    pub boundary_width: i32,
    pub gravity_final: [f32; 3],
    pub adapt_margin: i32,
    pub adapt_res: i32,
    pub adapt_threshold: f32,
    pub maxres: i32,
    pub solver_res: i32,
    pub border_collisions: eFluidDomain_BorderFlags,
    pub flags: eFluidDomain_Flags,
    pub gravity: [f32; 3],
    pub active_fields: eFluidDomain_ActiveFields,
    pub r#type: eFluidDomain_Type,
    pub _pad2: [i8; 6],
    pub alpha: f32,
    pub beta: f32,
    pub diss_speed: i32,
    pub vorticity: f32,
    pub active_color: [f32; 3],
    pub highres_sampling: eFluidDomain_HighresSampling,
    pub burning_rate: f32,
    pub flame_smoke: f32,
    pub flame_vorticity: f32,
    pub flame_ignition: f32,
    pub flame_max_temp: f32,
    pub flame_smoke_color: [f32; 3],
    pub noise_strength: f32,
    pub noise_pos_scale: f32,
    pub noise_time_anim: f32,
    pub res_noise: [i32; 3],
    pub noise_scale: i32,
    pub _pad3: [i8; 4],
    pub particle_randomness: f32,
    pub particle_number: i32,
    pub particle_minimum: i32,
    pub particle_maximum: i32,
    pub particle_radius: f32,
    pub particle_band_width: f32,
    pub fractions_threshold: f32,
    pub fractions_distance: f32,
    pub flip_ratio: f32,
    pub sys_particle_maximum: i32,
    pub simulation_method: eFluidDomain_SimMethod,
    pub _pad4: [i8; 6],
    pub viscosity_value: f32,
    pub _pad5: [i8; 4],
    pub surface_tension: f32,
    pub viscosity_base: f32,
    pub viscosity_exponent: i32,
    pub mesh_concave_upper: f32,
    pub mesh_concave_lower: f32,
    pub mesh_particle_radius: f32,
    pub mesh_smoothen_pos: i32,
    pub mesh_smoothen_neg: i32,
    pub mesh_scale: i32,
    pub mesh_generator: eFluidDomain_MeshGenerator,
    pub _pad6: [i8; 2],
    pub particle_type: eFluidDomain_ParticleTypes,
    pub particle_scale: i32,
    pub sndparticle_tau_min_wc: f32,
    pub sndparticle_tau_max_wc: f32,
    pub sndparticle_tau_min_ta: f32,
    pub sndparticle_tau_max_ta: f32,
    pub sndparticle_tau_min_k: f32,
    pub sndparticle_tau_max_k: f32,
    pub sndparticle_k_wc: i32,
    pub sndparticle_k_ta: i32,
    pub sndparticle_k_b: f32,
    pub sndparticle_k_d: f32,
    pub sndparticle_l_min: f32,
    pub sndparticle_l_max: f32,
    pub sndparticle_potential_radius: i32,
    pub sndparticle_update_radius: i32,
    pub sndparticle_boundary: eFluidDomain_SndParticleBoundary,
    pub sndparticle_combined_export: eFluidDomain_SndParticleCombinedExport,
    pub _pad7: [i8; 6],
    pub guide_alpha: f32,
    pub guide_beta: i32,
    pub guide_vel_factor: f32,
    pub guide_res: [i32; 3],
    pub guide_source: eFluidDomain_GuideSource,
    pub _pad8: [i8; 2],
    pub cache_frame_start: i32,
    pub cache_frame_end: i32,
    pub cache_frame_pause_data: i32,
    pub cache_frame_pause_noise: i32,
    pub cache_frame_pause_mesh: i32,
    pub cache_frame_pause_particles: i32,
    pub cache_frame_pause_guide: i32,
    pub cache_frame_offset: i32,
    pub cache_flag: eFluidDomain_CacheFlag,
    pub cache_mesh_format: eFluidDomain_FileFormat,
    pub cache_data_format: eFluidDomain_FileFormat,
    pub cache_particle_format: eFluidDomain_FileFormat,
    pub cache_noise_format: eFluidDomain_FileFormat,
    pub cache_directory: [i8; 1024],
    pub error: [i8; 64],
    pub cache_type: eFluidDomain_CacheType,
    pub cache_id: [i8; 4],
    pub _pad9: [i8; 2],
    pub dt: f32,
    pub time_total: f32,
    pub time_per_frame: f32,
    pub frame_length: f32,
    pub time_scale: f32,
    pub cfl_condition: f32,
    pub timesteps_minimum: i32,
    pub timesteps_maximum: i32,
    pub slice_per_voxel: f32,
    pub slice_depth: f32,
    pub display_thickness: f32,
    pub grid_scale: f32,
    pub coba: *mut ColorBand,
    pub vector_scale: f32,
    pub gridlines_lower_bound: f32,
    pub gridlines_upper_bound: f32,
    pub gridlines_range_color: [f32; 4],
    pub axis_slice_method: eFluidDomain_AxisSliceMethod,
    pub slice_axis: eFluidDomain_SliceAxis,
    pub show_gridlines: i8,
    pub draw_velocity: i8,
    pub vector_draw_type: eFluidDomain_VectorDrawType,
    pub vector_field: FLUID_DisplayVectorField,
    pub vector_scale_with_magnitude: i8,
    pub vector_draw_mac_components: eFluidDomain_VectorDrawMAC,
    pub use_coba: i8,
    pub coba_field: eFluidDomain_CobaField,
    pub interp_method: FLUID_DisplayInterpolationMethod,
    pub gridlines_color_field: eFluidDomain_GridlineColorField,
    pub gridlines_cell_filter: eFluidDomain_GridlineCellFilter,
    pub _pad10: [i8; 3],
    pub velocity_scale: f32,
    pub openvdb_compression: eFluidDomain_OpenVDBCompression,
    pub clipping: f32,
    pub openvdb_data_depth: eFluidDomain_OpenVDBDepth,
    pub _pad11: [i8; 7],
    pub viewsettings: i32,
    pub _pad12: [i8; 4],
    pub point_cache: [*mut PointCache; 2],
    pub ptcaches: [ListBaseT<PointCache>; 2],
    pub cache_comp: eFluidDomain_CacheComp,
    pub cache_high_comp: eFluidDomain_CacheComp,
    pub cache_file_format: eFluidDomain_FileFormat,
    pub _pad13: [i8; 7],
}
impl Default for FluidDomainSettings {
    fn default() -> Self {
        Self {
            fmd: core::ptr::null_mut(),
            fluid: core::ptr::null_mut(),
            fluid_old: core::ptr::null_mut(),
            fluid_mutex: core::ptr::null_mut(),
            fluid_group: core::ptr::null_mut(),
            force_group: core::ptr::null_mut(),
            effector_group: core::ptr::null_mut(),
            tex_density: core::ptr::null_mut(),
            tex_color: core::ptr::null_mut(),
            tex_wt: core::ptr::null_mut(),
            tex_shadow: core::ptr::null_mut(),
            tex_flame: core::ptr::null_mut(),
            tex_flame_coba: core::ptr::null_mut(),
            tex_coba: core::ptr::null_mut(),
            tex_field: core::ptr::null_mut(),
            tex_velocity_x: core::ptr::null_mut(),
            tex_velocity_y: core::ptr::null_mut(),
            tex_velocity_z: core::ptr::null_mut(),
            tex_flags: core::ptr::null_mut(),
            tex_range_field: core::ptr::null_mut(),
            guide_parent: core::ptr::null_mut(),
            effector_weights: core::ptr::null_mut(),
            p0: [0.0f32, 0.0f32, 0.0f32],
            p1: [0.0f32, 0.0f32, 0.0f32],
            dp0: [0.0f32, 0.0f32, 0.0f32],
            cell_size: [0.0f32, 0.0f32, 0.0f32],
            global_size: [0.0f32, 0.0f32, 0.0f32],
            prev_loc: [0.0f32, 0.0f32, 0.0f32],
            shift: [0, 0, 0],
            shift_f: [0.0f32, 0.0f32, 0.0f32],
            obj_shift_f: [0.0f32, 0.0f32, 0.0f32],
            imat: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            obmat: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            fluidmat: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            fluidmat_wt: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            base_res: [0, 0, 0],
            res_min: [0, 0, 0],
            res_max: [0, 0, 0],
            res: [0, 0, 0],
            total_cells: 0,
            dx: 0.0,
            scale: 0.0f32,
            boundary_width: 1,
            gravity_final: [0.0f32, 0.0f32, 0.0f32],
            adapt_margin: 4,
            adapt_res: 0,
            adapt_threshold: 0.002f32,
            maxres: 32,
            solver_res: 3,
            border_collisions: Default::default(),
            flags: eFluidDomain_Flags((FLUID_DOMAIN_USE_DISSOLVE_LOG.0 | FLUID_DOMAIN_USE_ADAPTIVE_TIME.0 | FLUID_DOMAIN_USE_MESH.0) as i32),
            gravity: [0.0f32, 0.0f32, -9.81f32],
            active_fields: Default::default(),
            r#type: eFluidDomain_Type::FLUID_DOMAIN_TYPE_GAS,
            _pad2: [0; 6],
            alpha: 1.0f32,
            beta: 1.0f32,
            diss_speed: 5,
            vorticity: 0.0f32,
            active_color: [0.0f32, 0.0f32, 0.0f32],
            highres_sampling: eFluidDomain_HighresSampling::SM_HRES_FULLSAMPLE,
            burning_rate: 0.75f32,
            flame_smoke: 1.0f32,
            flame_vorticity: 0.5f32,
            flame_ignition: 1.5f32,
            flame_max_temp: 3.0f32,
            flame_smoke_color: [0.7f32, 0.7f32, 0.7f32],
            noise_strength: 1.0f32,
            noise_pos_scale: 2.0f32,
            noise_time_anim: 0.1f32,
            res_noise: [0, 0, 0],
            noise_scale: 2,
            _pad3: [0; 4],
            particle_randomness: 0.1f32,
            particle_number: 2,
            particle_minimum: 8,
            particle_maximum: 16,
            particle_radius: 1.0f32,
            particle_band_width: 3.0f32,
            fractions_threshold: 0.05f32,
            fractions_distance: 0.5f32,
            flip_ratio: 0.97f32,
            sys_particle_maximum: 0,
            simulation_method: eFluidDomain_SimMethod::FLUID_DOMAIN_METHOD_FLIP,
            _pad4: [0; 6],
            viscosity_value: 0.05f32,
            _pad5: [0; 4],
            surface_tension: 0.0f32,
            viscosity_base: 1.0f32,
            viscosity_exponent: 6,
            mesh_concave_upper: 3.5f32,
            mesh_concave_lower: 0.4f32,
            mesh_particle_radius: 2.0f32,
            mesh_smoothen_pos: 1,
            mesh_smoothen_neg: 1,
            mesh_scale: 2,
            mesh_generator: eFluidDomain_MeshGenerator::FLUID_DOMAIN_MESH_IMPROVED,
            _pad6: [0; 2],
            particle_type: Default::default(),
            particle_scale: 1,
            sndparticle_tau_min_wc: 2.0f32,
            sndparticle_tau_max_wc: 8.0f32,
            sndparticle_tau_min_ta: 5.0f32,
            sndparticle_tau_max_ta: 20.0f32,
            sndparticle_tau_min_k: 1.0f32,
            sndparticle_tau_max_k: 5.0f32,
            sndparticle_k_wc: 200,
            sndparticle_k_ta: 40,
            sndparticle_k_b: 0.5f32,
            sndparticle_k_d: 0.6f32,
            sndparticle_l_min: 10.0f32,
            sndparticle_l_max: 25.0f32,
            sndparticle_potential_radius: 2,
            sndparticle_update_radius: 2,
            sndparticle_boundary: eFluidDomain_SndParticleBoundary::SNDPARTICLE_BOUNDARY_DELETE,
            sndparticle_combined_export: eFluidDomain_SndParticleCombinedExport::SNDPARTICLE_COMBINED_EXPORT_OFF,
            _pad7: [0; 6],
            guide_alpha: 2.0f32,
            guide_beta: 5,
            guide_vel_factor: 2.0f32,
            guide_res: [0, 0, 0],
            guide_source: eFluidDomain_GuideSource::FLUID_DOMAIN_GUIDE_SRC_DOMAIN,
            _pad8: [0; 2],
            cache_frame_start: 1,
            cache_frame_end: 250,
            cache_frame_pause_data: 0,
            cache_frame_pause_noise: 0,
            cache_frame_pause_mesh: 0,
            cache_frame_pause_particles: 0,
            cache_frame_pause_guide: 0,
            cache_frame_offset: 0,
            cache_flag: Default::default(),
            cache_mesh_format: eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_BIN_OBJECT,
            cache_data_format: eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OPENVDB,
            cache_particle_format: eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OPENVDB,
            cache_noise_format: eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OPENVDB,
            cache_directory: [0; 1024],
            error: [0; 64],
            cache_type: eFluidDomain_CacheType::FLUID_DOMAIN_CACHE_REPLAY,
            cache_id: [0; 4],
            _pad9: [0; 2],
            dt: 0.0f32,
            time_total: 0.0f32,
            time_per_frame: 0.0f32,
            frame_length: 0.0f32,
            time_scale: 1.0f32,
            cfl_condition: 2.0f32,
            timesteps_minimum: 1,
            timesteps_maximum: 4,
            slice_per_voxel: 5.0f32,
            slice_depth: 0.5f32,
            display_thickness: 1.0f32,
            grid_scale: 1.0f32,
            coba: core::ptr::null_mut(),
            vector_scale: 1.0f32,
            gridlines_lower_bound: 0.0f32,
            gridlines_upper_bound: 1.0f32,
            gridlines_range_color: [1.0f32, 0.0f32, 0.0f32, 1.0f32],
            axis_slice_method: eFluidDomain_AxisSliceMethod::AXIS_SLICE_FULL,
            slice_axis: eFluidDomain_SliceAxis::SLICE_AXIS_AUTO,
            show_gridlines: 0,
            draw_velocity: 0,
            vector_draw_type: eFluidDomain_VectorDrawType::VECTOR_DRAW_NEEDLE,
            vector_field: FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_VELOCITY,
            vector_scale_with_magnitude: 1,
            vector_draw_mac_components: eFluidDomain_VectorDrawMAC((VECTOR_DRAW_MAC_X.0 | VECTOR_DRAW_MAC_Y.0 | VECTOR_DRAW_MAC_Z.0) as i8),
            use_coba: 0,
            coba_field: eFluidDomain_CobaField::FLUID_DOMAIN_FIELD_DENSITY,
            interp_method: FLUID_DisplayInterpolationMethod::FLUID_DISPLAY_INTERP_LINEAR,
            gridlines_color_field: eFluidDomain_GridlineColorField::FLUID_GRIDLINE_COLOR_TYPE_NONE,
            gridlines_cell_filter: eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_NONE,
            _pad10: [0; 3],
            velocity_scale: 1.0f32,
            openvdb_compression: eFluidDomain_OpenVDBCompression::VDB_COMPRESSION_BLOSC,
            clipping: 1e-6f32,
            openvdb_data_depth: eFluidDomain_OpenVDBDepth::VDB_PRECISION_HALF_FLOAT,
            _pad11: [0; 7],
            viewsettings: 0,
            _pad12: [0; 4],
            point_cache: [core::ptr::null_mut(), core::ptr::null_mut()],
            ptcaches: [Default::default(), Default::default()],
            cache_comp: eFluidDomain_CacheComp::SM_CACHE_LIGHT,
            cache_high_comp: eFluidDomain_CacheComp::SM_CACHE_LIGHT,
            cache_file_format: Default::default(),
            _pad13: [0; 7],
        }
    }
}

/// DNA struct `FluidFlowSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FluidFlowSettings {
    pub fmd: *mut FluidModifierData,
    pub mesh: *mut Mesh,
    pub psys: *mut ParticleSystem,
    pub noise_texture: *mut Tex,
    pub verts_old: *mut f32,
    pub numverts: i32,
    pub vel_multi: f32,
    pub vel_normal: f32,
    pub vel_random: f32,
    pub vel_coord: [f32; 3],
    pub _pad1: [i8; 4],
    pub density: f32,
    pub color: [f32; 3],
    pub fuel_amount: f32,
    pub temperature: f32,
    pub volume_density: f32,
    pub surface_distance: f32,
    pub particle_size: f32,
    pub subframes: i32,
    pub texture_size: f32,
    pub texture_offset: f32,
    pub _pad2: [i8; 4],
    pub uvlayer_name: [i8; 68],
    pub _pad3: [i8; 4],
    pub vgroup_density: i16,
    pub r#type: eFluidFlow_Type,
    pub behavior: eFluidFlow_Behavior,
    pub source: eFluidFlow_Source,
    pub texture_type: eFluidFlow_TextureType,
    pub _pad4: [i16; 3],
    pub flags: eFluidFlow_Flags,
}
impl Default for FluidFlowSettings {
    fn default() -> Self {
        Self {
            fmd: core::ptr::null_mut(),
            mesh: core::ptr::null_mut(),
            psys: core::ptr::null_mut(),
            noise_texture: core::ptr::null_mut(),
            verts_old: core::ptr::null_mut(),
            numverts: 0,
            vel_multi: 1.0f32,
            vel_normal: 0.0f32,
            vel_random: 0.0f32,
            vel_coord: [0.0f32, 0.0f32, 0.0f32],
            _pad1: [0; 4],
            density: 1.0f32,
            color: [0.7f32, 0.7f32, 0.7f32],
            fuel_amount: 1.0f32,
            temperature: 1.0f32,
            volume_density: 0.0f32,
            surface_distance: 1.0f32,
            particle_size: 1.0f32,
            subframes: 0,
            texture_size: 1.0f32,
            texture_offset: 0.0f32,
            _pad2: [0; 4],
            uvlayer_name: [0; 68],
            _pad3: [0; 4],
            vgroup_density: 0,
            r#type: eFluidFlow_Type::FLUID_FLOW_TYPE_SMOKE,
            behavior: eFluidFlow_Behavior::FLUID_FLOW_BEHAVIOR_GEOMETRY,
            source: eFluidFlow_Source::FLUID_FLOW_SOURCE_MESH,
            texture_type: eFluidFlow_TextureType::FLUID_FLOW_TEXTURE_MAP_AUTO,
            _pad4: [0; 3],
            flags: eFluidFlow_Flags((FLUID_FLOW_ABSOLUTE.0 | FLUID_FLOW_USE_PART_SIZE.0 | FLUID_FLOW_USE_INFLOW.0) as i32),
        }
    }
}

/// DNA struct `FluidEffectorSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FluidEffectorSettings {
    pub fmd: *mut FluidModifierData,
    pub mesh: *mut Mesh,
    pub verts_old: *mut f32,
    pub numverts: i32,
    pub surface_distance: f32,
    pub flags: eFluidEffector_Flags,
    pub subframes: i32,
    pub r#type: eFluidEffector_Type,
    pub _pad1: [i8; 6],
    pub vel_multi: f32,
    pub guide_mode: eFluidEffector_GuideMode,
    pub _pad2: [i8; 2],
}
impl Default for FluidEffectorSettings {
    fn default() -> Self {
        Self {
            fmd: core::ptr::null_mut(),
            mesh: core::ptr::null_mut(),
            verts_old: core::ptr::null_mut(),
            numverts: 0,
            surface_distance: 0.0f32,
            flags: eFluidEffector_Flags::FLUID_EFFECTOR_USE_EFFEC,
            subframes: 0,
            r#type: eFluidEffector_Type::FLUID_EFFECTOR_TYPE_COLLISION,
            _pad1: [0; 6],
            vel_multi: 1.0f32,
            guide_mode: eFluidEffector_GuideMode::FLUID_EFFECTOR_GUIDE_OVERRIDE,
            _pad2: [0; 2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = FluidDomainSettings::default();
        let _ = FluidFlowSettings::default();
        let _ = FluidEffectorSettings::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_VELOCITY.to_raw() as i64, 0);
        assert_eq!(FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_GUIDE_VELOCITY.to_raw() as i64, 1);
        assert_eq!(FLUID_DisplayVectorField::FLUID_DOMAIN_VECTOR_FIELD_FORCE.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_NONE.to_raw() as i64, 0);
        assert_eq!(eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_FLUID.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_OBSTACLE.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_EMPTY.to_raw() as i64, 4);
        assert_eq!(eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_INFLOW.to_raw() as i64, 8);
        assert_eq!(eFluidDomain_GridlineCellFilter::FLUID_CELL_TYPE_OUTFLOW.to_raw() as i64, 16);
        assert_eq!(eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_FLIP.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_SPRAY.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_BUBBLE.to_raw() as i64, 4);
        assert_eq!(eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_FOAM.to_raw() as i64, 8);
        assert_eq!(eFluidDomain_ParticleTypes::FLUID_DOMAIN_PARTICLE_TRACER.to_raw() as i64, 16);
        assert_eq!(eFluidDomain_HighresSampling::SM_HRES_NEAREST.to_raw() as i64, 0);
        assert_eq!(eFluidDomain_HighresSampling::SM_HRES_LINEAR.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_HighresSampling::SM_HRES_FULLSAMPLE.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_UNI.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OPENVDB.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_RAW.to_raw() as i64, 4);
        assert_eq!(eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_OBJECT.to_raw() as i64, 8);
        assert_eq!(eFluidDomain_FileFormat::FLUID_DOMAIN_FILE_BIN_OBJECT.to_raw() as i64, 16);
        assert_eq!(eFluidFlow_Source::FLUID_FLOW_SOURCE_PARTICLES.to_raw() as i64, 0);
        assert_eq!(eFluidFlow_Source::FLUID_FLOW_SOURCE_MESH.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_VectorDrawType::VECTOR_DRAW_NEEDLE.to_raw() as i64, 0);
        assert_eq!(eFluidDomain_VectorDrawType::VECTOR_DRAW_STREAMLINE.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_VectorDrawType::VECTOR_DRAW_MAC.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_DATA.to_raw() as i64, 1);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_DATA.to_raw() as i64, 2);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_NOISE.to_raw() as i64, 4);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_NOISE.to_raw() as i64, 8);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_MESH.to_raw() as i64, 16);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_MESH.to_raw() as i64, 32);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_PARTICLES.to_raw() as i64, 64);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_PARTICLES.to_raw() as i64, 128);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKING_GUIDE.to_raw() as i64, 256);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_BAKED_GUIDE.to_raw() as i64, 512);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_DATA.to_raw() as i64, 1024);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_NOISE.to_raw() as i64, 2048);
        assert_eq!(eFluidDomain_CacheFlag::FLUID_DOMAIN_OUTDATED_MESH.to_raw() as i64, 4096);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
impl Clone for LinkData {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), data: self.data }
    }
}
impl PartialEq for LinkData {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.data == other.data
    }
}
impl Clone for FluidDomainSettings {
    fn clone(&self) -> Self {
        Self { fmd: self.fmd.clone(), fluid: self.fluid.clone(), fluid_old: self.fluid_old.clone(), fluid_mutex: self.fluid_mutex, fluid_group: self.fluid_group.clone(), force_group: self.force_group.clone(), effector_group: self.effector_group.clone(), tex_density: self.tex_density.clone(), tex_color: self.tex_color.clone(), tex_wt: self.tex_wt.clone(), tex_shadow: self.tex_shadow.clone(), tex_flame: self.tex_flame.clone(), tex_flame_coba: self.tex_flame_coba.clone(), tex_coba: self.tex_coba.clone(), tex_field: self.tex_field.clone(), tex_velocity_x: self.tex_velocity_x.clone(), tex_velocity_y: self.tex_velocity_y.clone(), tex_velocity_z: self.tex_velocity_z.clone(), tex_flags: self.tex_flags.clone(), tex_range_field: self.tex_range_field.clone(), guide_parent: self.guide_parent.clone(), effector_weights: self.effector_weights.clone(), p0: self.p0.clone(), p1: self.p1.clone(), dp0: self.dp0.clone(), cell_size: self.cell_size.clone(), global_size: self.global_size.clone(), prev_loc: self.prev_loc.clone(), shift: self.shift.clone(), shift_f: self.shift_f.clone(), obj_shift_f: self.obj_shift_f.clone(), imat: self.imat.clone(), obmat: self.obmat.clone(), fluidmat: self.fluidmat.clone(), fluidmat_wt: self.fluidmat_wt.clone(), base_res: self.base_res.clone(), res_min: self.res_min.clone(), res_max: self.res_max.clone(), res: self.res.clone(), total_cells: self.total_cells.clone(), dx: self.dx.clone(), scale: self.scale.clone(), boundary_width: self.boundary_width.clone(), gravity_final: self.gravity_final.clone(), adapt_margin: self.adapt_margin.clone(), adapt_res: self.adapt_res.clone(), adapt_threshold: self.adapt_threshold.clone(), maxres: self.maxres.clone(), solver_res: self.solver_res.clone(), border_collisions: self.border_collisions.clone(), flags: self.flags.clone(), gravity: self.gravity.clone(), active_fields: self.active_fields.clone(), r#type: self.r#type.clone(), _pad2: self._pad2.clone(), alpha: self.alpha.clone(), beta: self.beta.clone(), diss_speed: self.diss_speed.clone(), vorticity: self.vorticity.clone(), active_color: self.active_color.clone(), highres_sampling: self.highres_sampling.clone(), burning_rate: self.burning_rate.clone(), flame_smoke: self.flame_smoke.clone(), flame_vorticity: self.flame_vorticity.clone(), flame_ignition: self.flame_ignition.clone(), flame_max_temp: self.flame_max_temp.clone(), flame_smoke_color: self.flame_smoke_color.clone(), noise_strength: self.noise_strength.clone(), noise_pos_scale: self.noise_pos_scale.clone(), noise_time_anim: self.noise_time_anim.clone(), res_noise: self.res_noise.clone(), noise_scale: self.noise_scale.clone(), _pad3: self._pad3.clone(), particle_randomness: self.particle_randomness.clone(), particle_number: self.particle_number.clone(), particle_minimum: self.particle_minimum.clone(), particle_maximum: self.particle_maximum.clone(), particle_radius: self.particle_radius.clone(), particle_band_width: self.particle_band_width.clone(), fractions_threshold: self.fractions_threshold.clone(), fractions_distance: self.fractions_distance.clone(), flip_ratio: self.flip_ratio.clone(), sys_particle_maximum: self.sys_particle_maximum.clone(), simulation_method: self.simulation_method.clone(), _pad4: self._pad4.clone(), viscosity_value: self.viscosity_value.clone(), _pad5: self._pad5.clone(), surface_tension: self.surface_tension.clone(), viscosity_base: self.viscosity_base.clone(), viscosity_exponent: self.viscosity_exponent.clone(), mesh_concave_upper: self.mesh_concave_upper.clone(), mesh_concave_lower: self.mesh_concave_lower.clone(), mesh_particle_radius: self.mesh_particle_radius.clone(), mesh_smoothen_pos: self.mesh_smoothen_pos.clone(), mesh_smoothen_neg: self.mesh_smoothen_neg.clone(), mesh_scale: self.mesh_scale.clone(), mesh_generator: self.mesh_generator.clone(), _pad6: self._pad6.clone(), particle_type: self.particle_type.clone(), particle_scale: self.particle_scale.clone(), sndparticle_tau_min_wc: self.sndparticle_tau_min_wc.clone(), sndparticle_tau_max_wc: self.sndparticle_tau_max_wc.clone(), sndparticle_tau_min_ta: self.sndparticle_tau_min_ta.clone(), sndparticle_tau_max_ta: self.sndparticle_tau_max_ta.clone(), sndparticle_tau_min_k: self.sndparticle_tau_min_k.clone(), sndparticle_tau_max_k: self.sndparticle_tau_max_k.clone(), sndparticle_k_wc: self.sndparticle_k_wc.clone(), sndparticle_k_ta: self.sndparticle_k_ta.clone(), sndparticle_k_b: self.sndparticle_k_b.clone(), sndparticle_k_d: self.sndparticle_k_d.clone(), sndparticle_l_min: self.sndparticle_l_min.clone(), sndparticle_l_max: self.sndparticle_l_max.clone(), sndparticle_potential_radius: self.sndparticle_potential_radius.clone(), sndparticle_update_radius: self.sndparticle_update_radius.clone(), sndparticle_boundary: self.sndparticle_boundary.clone(), sndparticle_combined_export: self.sndparticle_combined_export.clone(), _pad7: self._pad7.clone(), guide_alpha: self.guide_alpha.clone(), guide_beta: self.guide_beta.clone(), guide_vel_factor: self.guide_vel_factor.clone(), guide_res: self.guide_res.clone(), guide_source: self.guide_source.clone(), _pad8: self._pad8.clone(), cache_frame_start: self.cache_frame_start.clone(), cache_frame_end: self.cache_frame_end.clone(), cache_frame_pause_data: self.cache_frame_pause_data.clone(), cache_frame_pause_noise: self.cache_frame_pause_noise.clone(), cache_frame_pause_mesh: self.cache_frame_pause_mesh.clone(), cache_frame_pause_particles: self.cache_frame_pause_particles.clone(), cache_frame_pause_guide: self.cache_frame_pause_guide.clone(), cache_frame_offset: self.cache_frame_offset.clone(), cache_flag: self.cache_flag.clone(), cache_mesh_format: self.cache_mesh_format.clone(), cache_data_format: self.cache_data_format.clone(), cache_particle_format: self.cache_particle_format.clone(), cache_noise_format: self.cache_noise_format.clone(), cache_directory: self.cache_directory.clone(), error: self.error.clone(), cache_type: self.cache_type.clone(), cache_id: self.cache_id.clone(), _pad9: self._pad9.clone(), dt: self.dt.clone(), time_total: self.time_total.clone(), time_per_frame: self.time_per_frame.clone(), frame_length: self.frame_length.clone(), time_scale: self.time_scale.clone(), cfl_condition: self.cfl_condition.clone(), timesteps_minimum: self.timesteps_minimum.clone(), timesteps_maximum: self.timesteps_maximum.clone(), slice_per_voxel: self.slice_per_voxel.clone(), slice_depth: self.slice_depth.clone(), display_thickness: self.display_thickness.clone(), grid_scale: self.grid_scale.clone(), coba: self.coba.clone(), vector_scale: self.vector_scale.clone(), gridlines_lower_bound: self.gridlines_lower_bound.clone(), gridlines_upper_bound: self.gridlines_upper_bound.clone(), gridlines_range_color: self.gridlines_range_color.clone(), axis_slice_method: self.axis_slice_method.clone(), slice_axis: self.slice_axis.clone(), show_gridlines: self.show_gridlines.clone(), draw_velocity: self.draw_velocity.clone(), vector_draw_type: self.vector_draw_type.clone(), vector_field: self.vector_field.clone(), vector_scale_with_magnitude: self.vector_scale_with_magnitude.clone(), vector_draw_mac_components: self.vector_draw_mac_components.clone(), use_coba: self.use_coba.clone(), coba_field: self.coba_field.clone(), interp_method: self.interp_method.clone(), gridlines_color_field: self.gridlines_color_field.clone(), gridlines_cell_filter: self.gridlines_cell_filter.clone(), _pad10: self._pad10.clone(), velocity_scale: self.velocity_scale.clone(), openvdb_compression: self.openvdb_compression.clone(), clipping: self.clipping.clone(), openvdb_data_depth: self.openvdb_data_depth.clone(), _pad11: self._pad11.clone(), viewsettings: self.viewsettings.clone(), _pad12: self._pad12.clone(), point_cache: self.point_cache.clone(), ptcaches: self.ptcaches.clone(), cache_comp: self.cache_comp.clone(), cache_high_comp: self.cache_high_comp.clone(), cache_file_format: self.cache_file_format.clone(), _pad13: self._pad13.clone() }
    }
}
impl PartialEq for FluidDomainSettings {
    fn eq(&self, other: &Self) -> bool {
        self.fmd == other.fmd && self.fluid == other.fluid && self.fluid_old == other.fluid_old && self.fluid_mutex == other.fluid_mutex && self.fluid_group == other.fluid_group && self.force_group == other.force_group && self.effector_group == other.effector_group && self.tex_density == other.tex_density && self.tex_color == other.tex_color && self.tex_wt == other.tex_wt && self.tex_shadow == other.tex_shadow && self.tex_flame == other.tex_flame && self.tex_flame_coba == other.tex_flame_coba && self.tex_coba == other.tex_coba && self.tex_field == other.tex_field && self.tex_velocity_x == other.tex_velocity_x && self.tex_velocity_y == other.tex_velocity_y && self.tex_velocity_z == other.tex_velocity_z && self.tex_flags == other.tex_flags && self.tex_range_field == other.tex_range_field && self.guide_parent == other.guide_parent && self.effector_weights == other.effector_weights && self.p0 == other.p0 && self.p1 == other.p1 && self.dp0 == other.dp0 && self.cell_size == other.cell_size && self.global_size == other.global_size && self.prev_loc == other.prev_loc && self.shift == other.shift && self.shift_f == other.shift_f && self.obj_shift_f == other.obj_shift_f && self.imat == other.imat && self.obmat == other.obmat && self.fluidmat == other.fluidmat && self.fluidmat_wt == other.fluidmat_wt && self.base_res == other.base_res && self.res_min == other.res_min && self.res_max == other.res_max && self.res == other.res && self.total_cells == other.total_cells && self.dx == other.dx && self.scale == other.scale && self.boundary_width == other.boundary_width && self.gravity_final == other.gravity_final && self.adapt_margin == other.adapt_margin && self.adapt_res == other.adapt_res && self.adapt_threshold == other.adapt_threshold && self.maxres == other.maxres && self.solver_res == other.solver_res && self.border_collisions == other.border_collisions && self.flags == other.flags && self.gravity == other.gravity && self.active_fields == other.active_fields && self.r#type == other.r#type && self._pad2 == other._pad2 && self.alpha == other.alpha && self.beta == other.beta && self.diss_speed == other.diss_speed && self.vorticity == other.vorticity && self.active_color == other.active_color && self.highres_sampling == other.highres_sampling && self.burning_rate == other.burning_rate && self.flame_smoke == other.flame_smoke && self.flame_vorticity == other.flame_vorticity && self.flame_ignition == other.flame_ignition && self.flame_max_temp == other.flame_max_temp && self.flame_smoke_color == other.flame_smoke_color && self.noise_strength == other.noise_strength && self.noise_pos_scale == other.noise_pos_scale && self.noise_time_anim == other.noise_time_anim && self.res_noise == other.res_noise && self.noise_scale == other.noise_scale && self._pad3 == other._pad3 && self.particle_randomness == other.particle_randomness && self.particle_number == other.particle_number && self.particle_minimum == other.particle_minimum && self.particle_maximum == other.particle_maximum && self.particle_radius == other.particle_radius && self.particle_band_width == other.particle_band_width && self.fractions_threshold == other.fractions_threshold && self.fractions_distance == other.fractions_distance && self.flip_ratio == other.flip_ratio && self.sys_particle_maximum == other.sys_particle_maximum && self.simulation_method == other.simulation_method && self._pad4 == other._pad4 && self.viscosity_value == other.viscosity_value && self._pad5 == other._pad5 && self.surface_tension == other.surface_tension && self.viscosity_base == other.viscosity_base && self.viscosity_exponent == other.viscosity_exponent && self.mesh_concave_upper == other.mesh_concave_upper && self.mesh_concave_lower == other.mesh_concave_lower && self.mesh_particle_radius == other.mesh_particle_radius && self.mesh_smoothen_pos == other.mesh_smoothen_pos && self.mesh_smoothen_neg == other.mesh_smoothen_neg && self.mesh_scale == other.mesh_scale && self.mesh_generator == other.mesh_generator && self._pad6 == other._pad6 && self.particle_type == other.particle_type && self.particle_scale == other.particle_scale && self.sndparticle_tau_min_wc == other.sndparticle_tau_min_wc && self.sndparticle_tau_max_wc == other.sndparticle_tau_max_wc && self.sndparticle_tau_min_ta == other.sndparticle_tau_min_ta && self.sndparticle_tau_max_ta == other.sndparticle_tau_max_ta && self.sndparticle_tau_min_k == other.sndparticle_tau_min_k && self.sndparticle_tau_max_k == other.sndparticle_tau_max_k && self.sndparticle_k_wc == other.sndparticle_k_wc && self.sndparticle_k_ta == other.sndparticle_k_ta && self.sndparticle_k_b == other.sndparticle_k_b && self.sndparticle_k_d == other.sndparticle_k_d && self.sndparticle_l_min == other.sndparticle_l_min && self.sndparticle_l_max == other.sndparticle_l_max && self.sndparticle_potential_radius == other.sndparticle_potential_radius && self.sndparticle_update_radius == other.sndparticle_update_radius && self.sndparticle_boundary == other.sndparticle_boundary && self.sndparticle_combined_export == other.sndparticle_combined_export && self._pad7 == other._pad7 && self.guide_alpha == other.guide_alpha && self.guide_beta == other.guide_beta && self.guide_vel_factor == other.guide_vel_factor && self.guide_res == other.guide_res && self.guide_source == other.guide_source && self._pad8 == other._pad8 && self.cache_frame_start == other.cache_frame_start && self.cache_frame_end == other.cache_frame_end && self.cache_frame_pause_data == other.cache_frame_pause_data && self.cache_frame_pause_noise == other.cache_frame_pause_noise && self.cache_frame_pause_mesh == other.cache_frame_pause_mesh && self.cache_frame_pause_particles == other.cache_frame_pause_particles && self.cache_frame_pause_guide == other.cache_frame_pause_guide && self.cache_frame_offset == other.cache_frame_offset && self.cache_flag == other.cache_flag && self.cache_mesh_format == other.cache_mesh_format && self.cache_data_format == other.cache_data_format && self.cache_particle_format == other.cache_particle_format && self.cache_noise_format == other.cache_noise_format && self.cache_directory == other.cache_directory && self.error == other.error && self.cache_type == other.cache_type && self.cache_id == other.cache_id && self._pad9 == other._pad9 && self.dt == other.dt && self.time_total == other.time_total && self.time_per_frame == other.time_per_frame && self.frame_length == other.frame_length && self.time_scale == other.time_scale && self.cfl_condition == other.cfl_condition && self.timesteps_minimum == other.timesteps_minimum && self.timesteps_maximum == other.timesteps_maximum && self.slice_per_voxel == other.slice_per_voxel && self.slice_depth == other.slice_depth && self.display_thickness == other.display_thickness && self.grid_scale == other.grid_scale && self.coba == other.coba && self.vector_scale == other.vector_scale && self.gridlines_lower_bound == other.gridlines_lower_bound && self.gridlines_upper_bound == other.gridlines_upper_bound && self.gridlines_range_color == other.gridlines_range_color && self.axis_slice_method == other.axis_slice_method && self.slice_axis == other.slice_axis && self.show_gridlines == other.show_gridlines && self.draw_velocity == other.draw_velocity && self.vector_draw_type == other.vector_draw_type && self.vector_field == other.vector_field && self.vector_scale_with_magnitude == other.vector_scale_with_magnitude && self.vector_draw_mac_components == other.vector_draw_mac_components && self.use_coba == other.use_coba && self.coba_field == other.coba_field && self.interp_method == other.interp_method && self.gridlines_color_field == other.gridlines_color_field && self.gridlines_cell_filter == other.gridlines_cell_filter && self._pad10 == other._pad10 && self.velocity_scale == other.velocity_scale && self.openvdb_compression == other.openvdb_compression && self.clipping == other.clipping && self.openvdb_data_depth == other.openvdb_data_depth && self._pad11 == other._pad11 && self.viewsettings == other.viewsettings && self._pad12 == other._pad12 && self.point_cache == other.point_cache && self.ptcaches == other.ptcaches && self.cache_comp == other.cache_comp && self.cache_high_comp == other.cache_high_comp && self.cache_file_format == other.cache_file_format && self._pad13 == other._pad13
    }
}

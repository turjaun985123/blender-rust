//! Rust port of `extern/mantaflow/preprocessed/python/defines.py`.
//! Third-party: MantaFlow fluid solver framework (Tobias Pfaff, Nils Thuerey),
//! Apache License 2.0 (per the embedded source in defines.py.reg.cpp).
//! The preprocessed file itself is only a generated-file banner; the actual
//! constants live in the embedded Python source registered by the sibling
//! defines.py.reg.cpp, ported here as typed constants.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/python/defines.py";
pub const ORIGINAL_LINES: u32 = 11;
pub const STATUS: &str = "written";

/// MantaFlow `Real` is Python `float`.
pub type Real = f64;

// Grid cell flags (FlagGrid::CellType values).
pub const FLAG_FLUID: u32 = 1;
pub const FLAG_OBSTACLE: u32 = 2;
pub const FLAG_EMPTY: u32 = 4;
pub const FLAG_INFLOW: u32 = 8;
pub const FLAG_OUTFLOW: u32 = 16;
pub const FLAG_STICK: u32 = 64;
pub const FLAG_RESERVED: u32 = 256;
// Same values under the Type* aliases.
pub const TYPE_FLUID: u32 = FLAG_FLUID;
pub const TYPE_OBSTACLE: u32 = FLAG_OBSTACLE;
pub const TYPE_EMPTY: u32 = FLAG_EMPTY;
pub const TYPE_INFLOW: u32 = FLAG_INFLOW;
pub const TYPE_OUTFLOW: u32 = FLAG_OUTFLOW;
pub const TYPE_STICK: u32 = FLAG_STICK;
pub const TYPE_RESERVED: u32 = FLAG_RESERVED;

/// Particle advection integration mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IntegrationMode { Euler = 0, Rk2 = 1, Rk4 = 2 }

/// Conjugate-gradient preconditioner choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CgPreconditioner { None = 0, Mic = 1, MgDynamic = 2, MgStatic = 3 }

/// Secondary-particle type flags.
pub const PTYPE_SPRAY: u32 = 2;
pub const PTYPE_BUBBLE: u32 = 4;
pub const PTYPE_FOAM: u32 = 8;
pub const PTYPE_TRACER: u32 = 16;

/// OpenVDB export compression flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VdbCompression { None = 0, Zip = 1, Blosc = 2 }

/// OpenVDB export precision flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VdbPrecision { Full = 0, Half = 1, Mini = 2 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_values_match_python_defines() {
        assert_eq!(FLAG_FLUID | FLAG_OBSTACLE | FLAG_EMPTY, 7);
        assert_eq!(PTYPE_SPRAY + PTYPE_BUBBLE + PTYPE_FOAM + PTYPE_TRACER, 30);
        assert_eq!(IntegrationMode::Rk4 as i32, 2);
        assert_eq!(CgPreconditioner::MgStatic as i32, 3);
    }
}

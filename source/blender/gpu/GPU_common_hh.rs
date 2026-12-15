//! Rust mirror of Blender's `GPU_common.hh` (19 lines): the tiny shared
//! preprocessor contract every GPU translation unit sees. There is no
//! runtime state upstream, so this module records the two facts the header
//! establishes — shader programs are built without the "no optimisation"
//! escape hatch engaged, and small GPU helpers are forced inline — as
//! typed constants other converted files can depend on.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_common.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

/// Value of the upstream `PROGRAM_NO_OPTI` switch. Zero means shader
/// programs go through the backend optimiser as usual; the switch exists
/// so a developer can flip it while debugging a miscompiling shader.
pub const PROGRAM_NO_OPTI: u32 = 0;

/// Whether shader-program optimisation is disabled by the switch above.
pub const fn program_optimisation_disabled() -> bool {
    PROGRAM_NO_OPTI != 0
}

/// How a small GPU helper asks the compiler to treat it. Upstream this is
/// a macro expanding to the platform's force-inline spelling (MSVC and
/// GCC/Clang differ); in Rust the equivalent request is `#[inline(always)]`,
/// and this enum lets descriptor-style code record the intent as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InlineHint {
    /// Ordinary function; the compiler decides.
    Default,
    /// Force inlining at every call site (`GPU_INLINE` upstream).
    Always,
}

impl InlineHint {
    /// The hint `GPU_INLINE` expands to on every supported platform.
    pub const GPU_INLINE: Self = Self::Always;

    pub const fn is_forced(self) -> bool {
        matches!(self, Self::Always)
    }
}

/// Marker trait for helpers declared with the force-inline hint. It carries
/// no behaviour; it exists so converted headers can state the same contract
/// the macro stated, and so generic code can bound on it if needed.
pub trait GpuInline {
    const INLINE_HINT: InlineHint = InlineHint::GPU_INLINE;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optimisation_stays_enabled_by_default() {
        assert_eq!(PROGRAM_NO_OPTI, 0);
        assert!(!program_optimisation_disabled());
    }

    #[test]
    fn gpu_inline_forces_inlining() {
        assert!(InlineHint::GPU_INLINE.is_forced());
        assert!(!InlineHint::Default.is_forced());
    }
}

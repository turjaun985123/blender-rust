//! Rust port of `extern/gtest/include/gtest/internal/gtest-port-arch.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause (see
//! `extern/gtest/LICENSE`). Original C++ not copied; behaviour re-expressed.
pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-port-arch.h";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";

/// CPU architecture families the original header distinguishes via
/// preprocessor macros (GTEST_ARCH_*). Rust exposes the same facts through
/// `cfg!(target_arch = ...)`, evaluated at compile time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arch {
    X86, X86_64, Arm, Arm64, PowerPc, PowerPc64, S390x, Mips, Mips64,
    RiscV32, RiscV64, Sparc, Sparc64, Wasm32, Wasm64, Unknown,
}

/// Architecture this binary was compiled for.
pub const fn current_arch() -> Arch {
    #[cfg(target_arch = "x86")] { return Arch::X86; }
    #[cfg(target_arch = "x86_64")] { return Arch::X86_64; }
    #[cfg(target_arch = "arm")] { return Arch::Arm; }
    #[cfg(target_arch = "aarch64")] { return Arch::Arm64; }
    #[cfg(target_arch = "powerpc")] { return Arch::PowerPc; }
    #[cfg(target_arch = "powerpc64")] { return Arch::PowerPc64; }
    #[cfg(target_arch = "s390x")] { return Arch::S390x; }
    #[cfg(target_arch = "mips")] { return Arch::Mips; }
    #[cfg(target_arch = "mips64")] { return Arch::Mips64; }
    #[cfg(target_arch = "riscv32")] { return Arch::RiscV32; }
    #[cfg(target_arch = "riscv64")] { return Arch::RiscV64; }
    #[cfg(target_arch = "sparc")] { return Arch::Sparc; }
    #[cfg(target_arch = "sparc64")] { return Arch::Sparc64; }
    #[cfg(target_arch = "wasm32")] { return Arch::Wasm32; }
    #[cfg(target_arch = "wasm64")] { return Arch::Wasm64; }
    #[allow(unreachable_code)] Arch::Unknown
}

impl Arch {
    /// Pointer width in bits, mirroring the GTEST_ARCH_*_64 distinctions.
    pub const fn pointer_bits(self) -> u32 {
        match self {
            Arch::X86_64 | Arch::Arm64 | Arch::PowerPc64 | Arch::S390x
            | Arch::Mips64 | Arch::RiscV64 | Arch::Sparc64 | Arch::Wasm64 => 64,
            Arch::Unknown => usize::BITS,
            _ => 32,
        }
    }
    pub const fn is_64_bit(self) -> bool { self.pointer_bits() == 64 }
    /// Name as used in GoogleTest's arch macros, e.g. `X86_64`.
    pub const fn macro_suffix(self) -> &'static str {
        match self {
            Arch::X86 => "X86", Arch::X86_64 => "X86_64",
            Arch::Arm => "ARM", Arch::Arm64 => "ARM64",
            Arch::PowerPc => "PPC", Arch::PowerPc64 => "PPC64",
            Arch::S390x => "S390X", Arch::Mips => "MIPS",
            Arch::Mips64 => "MIPS64", Arch::RiscV32 => "RISCV32",
            Arch::RiscV64 => "RISCV64", Arch::Sparc => "SPARC",
            Arch::Sparc64 => "SPARC64", Arch::Wasm32 => "WASM32",
            Arch::Wasm64 => "WASM64", Arch::Unknown => "UNKNOWN",
        }
    }
}

pub const fn is_little_endian() -> bool { cfg!(target_endian = "little") }
pub const fn is_big_endian() -> bool { cfg!(target_endian = "big") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arch_consistent_with_pointer_width() {
        assert_eq!(current_arch().pointer_bits(), usize::BITS);
        assert_ne!(is_little_endian(), is_big_endian());
        assert!(!current_arch().macro_suffix().is_empty());
    }
}

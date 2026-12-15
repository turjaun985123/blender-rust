//! Rust port of upstream Blender file `source/blender/blenlib/BLI_build_config.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Compile-time platform detection: upstream 0/1 macros become `bool` consts
//! from `cfg!`. C/C++ compiler identity has no rustc equivalent, so those
//! consts are false and `COMPILER_RUSTC` is added.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_build_config.hh";
pub const ORIGINAL_LINES: u32 = 457;
pub const STATUS: &str = "written";

pub const OS_NACL: bool = false;
pub const OS_NACL_NONSFI: bool = false;
pub const OS_NACL_SFI: bool = false;
pub const OS_AIX: bool = cfg!(target_os = "aix");
pub const OS_ANDROID: bool = cfg!(target_os = "android");
pub const OS_MAC: bool = cfg!(target_os = "macos");
pub const OS_IOS: bool = cfg!(target_os = "ios");
pub const OS_HAIKU: bool = cfg!(target_os = "haiku");
pub const OS_HPUX: bool = false;
pub const OS_LINUX: bool = cfg!(target_os = "linux");
pub const LIBC_GLIBC: bool = cfg!(all(target_os = "linux", target_env = "gnu"));
pub const OS_IRIX: bool = false;
pub const OS_WINDOWS: bool = cfg!(target_os = "windows");
pub const OS_FUCHSIA: bool = cfg!(target_os = "fuchsia");
pub const OS_DRAGONFLYBSD: bool = cfg!(target_os = "dragonfly");
pub const OS_FREEBSD: bool = cfg!(target_os = "freebsd");
pub const OS_NETBSD: bool = cfg!(target_os = "netbsd");
pub const OS_OPENBSD: bool = cfg!(target_os = "openbsd");
pub const OS_SOLARIS: bool = cfg!(target_os = "solaris");
pub const OS_QNX: bool = cfg!(target_os = "nto");
pub const OS_ASMJS: bool = cfg!(target_arch = "wasm32");
pub const OS_ZOS: bool = false;

pub const OS_BSD: bool = OS_DRAGONFLYBSD || OS_FREEBSD || OS_OPENBSD || OS_NETBSD;
pub const OS_POSIX: bool = OS_AIX
    || OS_ANDROID
    || OS_ASMJS
    || OS_FREEBSD
    || OS_LINUX
    || OS_MAC
    || OS_NACL
    || OS_NETBSD
    || OS_OPENBSD
    || OS_QNX
    || OS_SOLARIS;

pub const COMPILER_CLANG: bool = false;
pub const COMPILER_GCC: bool = false;
pub const COMPILER_MSVC: bool = false;
pub const COMPILER_MINGW32: bool = false;
pub const COMPILER_MINGW64: bool = false;
pub const COMPILER_MINGW: bool = COMPILER_MINGW32 || COMPILER_MINGW64;
pub const COMPILER_RUSTC: bool = true;

pub const ARCH_CPU_X86_64: bool = cfg!(target_arch = "x86_64");
pub const ARCH_CPU_X86: bool = cfg!(target_arch = "x86");
pub const ARCH_CPU_X86_FAMILY: bool = ARCH_CPU_X86_64 || ARCH_CPU_X86;
pub const ARCH_CPU_S390X: bool = cfg!(target_arch = "s390x");
pub const ARCH_CPU_S390: bool = false;
pub const ARCH_CPU_S390_FAMILY: bool = ARCH_CPU_S390X || ARCH_CPU_S390;
pub const ARCH_CPU_PPC64: bool = cfg!(target_arch = "powerpc64");
pub const ARCH_CPU_PPC64_FAMILY: bool = ARCH_CPU_PPC64;
pub const ARCH_CPU_ARMEL: bool = cfg!(target_arch = "arm");
pub const ARCH_CPU_ARM64: bool = cfg!(target_arch = "aarch64");
pub const ARCH_CPU_ARM_FAMILY: bool = ARCH_CPU_ARMEL || ARCH_CPU_ARM64;
pub const ARCH_CPU_MIPS: bool = cfg!(target_arch = "mips");
pub const ARCH_CPU_MIPS64: bool = cfg!(target_arch = "mips64");
pub const ARCH_CPU_MIPSEL: bool = false;
pub const ARCH_CPU_MIPS64EL: bool = false;
pub const ARCH_CPU_MIPS_FAMILY: bool =
    ARCH_CPU_MIPS || ARCH_CPU_MIPS64 || ARCH_CPU_MIPSEL || ARCH_CPU_MIPS64EL;
pub const ARCH_CPU_RISCV32: bool = cfg!(target_arch = "riscv32");
pub const ARCH_CPU_RISCV64: bool = cfg!(target_arch = "riscv64");
pub const ARCH_CPU_RISCV128: bool = false;
pub const ARCH_CPU_RISCV_FAMILY: bool =
    ARCH_CPU_RISCV32 || ARCH_CPU_RISCV64 || ARCH_CPU_RISCV128;
pub const ARCH_CPU_LOONG64: bool = cfg!(target_arch = "loongarch64");
pub const ARCH_CPU_LOONG_FAMILY: bool = ARCH_CPU_LOONG64;

pub const ARCH_CPU_31_BITS: bool = ARCH_CPU_S390;
pub const ARCH_CPU_32_BITS: bool = cfg!(target_pointer_width = "32");
pub const ARCH_CPU_64_BITS: bool = cfg!(target_pointer_width = "64");
pub const ARCH_CPU_128_BITS: bool = ARCH_CPU_RISCV128;
pub const ARCH_CPU_LITTLE_ENDIAN: bool = cfg!(target_endian = "little");
pub const ARCH_CPU_BIG_ENDIAN: bool = cfg!(target_endian = "big");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invariants() {
        assert_ne!(ARCH_CPU_LITTLE_ENDIAN, ARCH_CPU_BIG_ENDIAN);
        assert_eq!([ARCH_CPU_32_BITS, ARCH_CPU_64_BITS].iter().filter(|b| **b).count(), 1);
        if OS_LINUX || OS_MAC || OS_ANDROID {
            assert!(OS_POSIX);
        }
        assert!(!OS_WINDOWS || !OS_POSIX);
    }
}

//! Build configuration: OS, compiler, architecture and endianness detection.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv/build/build_config.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/build/build_config.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 413;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: exhaustive OS/compiler/arch macro lattice reduced to cfg-based detection of the same families; inactive symbols explicitly false as upstream requires";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Os{Linux,MacOs,Ios,Windows,Android,FreeBsd,NetBsd,OpenBsd,Solaris,
 Aix,Haiku,HpUx,Irix,Qnx,Fuchsia,Nacl,AsmJs,Unknown}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Compiler{Clang,Gcc,Msvc,MinGw,Unknown}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Arch{X86,X86_64,Arm,Arm64,Mips,Ppc64,S390,RiscV,Loong,Unknown}
pub const fn current_os()->Os{
 #[cfg(target_os="linux")] {return Os::Linux;}
 #[cfg(target_os="macos")] {return Os::MacOs;}
 #[cfg(target_os="ios")] {return Os::Ios;}
 #[cfg(target_os="windows")] {return Os::Windows;}
 #[cfg(target_os="android")] {return Os::Android;}
 #[cfg(target_os="freebsd")] {return Os::FreeBsd;}
 #[cfg(target_os="netbsd")] {return Os::NetBsd;}
 #[cfg(target_os="openbsd")] {return Os::OpenBsd;}
 #[cfg(not(any(target_os="linux",target_os="macos",target_os="ios",
   target_os="windows",target_os="android",target_os="freebsd",
   target_os="netbsd",target_os="openbsd")))] {return Os::Unknown;}}
pub const OS_LINUX:bool=matches!(current_os(),Os::Linux);
pub const OS_MACOSX:bool=matches!(current_os(),Os::MacOs);
pub const OS_WIN:bool=matches!(current_os(),Os::Windows);
pub const OS_ANDROID:bool=matches!(current_os(),Os::Android);
pub const OS_POSIX:bool=!OS_WIN;
pub const ARCH_CPU_64_BITS:bool=cfg!(target_pointer_width="64");
pub const ARCH_CPU_32_BITS:bool=cfg!(target_pointer_width="32");
pub const ARCH_CPU_LITTLE_ENDIAN:bool=cfg!(target_endian="little");
pub const ARCH_CPU_BIG_ENDIAN:bool=cfg!(target_endian="big");
pub const ARCH_CPU_X86_FAMILY:bool=cfg!(any(target_arch="x86",target_arch="x86_64"));
pub const ARCH_CPU_ARM_FAMILY:bool=cfg!(any(target_arch="arm",target_arch="aarch64"));
pub const ARCH_CPU_RISCV_FAMILY:bool=cfg!(target_arch="riscv64");
pub fn current_arch()->Arch{
 #[cfg(target_arch="x86_64")] {return Arch::X86_64;}
 #[cfg(target_arch="x86")] {return Arch::X86;}
 #[cfg(target_arch="aarch64")] {return Arch::Arm64;}
 #[cfg(target_arch="arm")] {return Arch::Arm;}
 #[cfg(target_arch="riscv64")] {return Arch::RiscV;}
 #[cfg(not(any(target_arch="x86_64",target_arch="x86",target_arch="aarch64",
   target_arch="arm",target_arch="riscv64")))] {return Arch::Unknown;}}
pub fn pointer_bits()->u32{if ARCH_CPU_64_BITS{64}else{32}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn exactly_one_endian(){assert_ne!(ARCH_CPU_LITTLE_ENDIAN,ARCH_CPU_BIG_ENDIAN);
  assert_ne!(ARCH_CPU_64_BITS,ARCH_CPU_32_BITS);
  assert!(pointer_bits()==32||pointer_bits()==64);
  let _=current_os();let _=current_arch();}}

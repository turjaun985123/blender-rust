//! Rust equivalent of upstream `source/blender/imbuf/movie/tests/ffmpeg_cpu_flags.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/tests/ffmpeg_cpu_flags.cc";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: flags come from a supplied mask, no libavutil call";

/// libavutil CPU flag bits relevant to the upstream assertion.
pub mod av_cpu_flag {
    pub const SSE2: i32 = 1 << 1;
    pub const SSE4: i32 = 1 << 13;
    pub const SSE42: i32 = 1 << 14;
    pub const ARMV8: i32 = 1 << 0;
    pub const NEON: i32 = 1 << 1;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch { X86_64, Aarch64, Other }
pub fn host_arch() -> Arch {
    if cfg!(target_arch = "x86_64") { Arch::X86_64 }
    else if cfg!(target_arch = "aarch64") { Arch::Aarch64 }
    else { Arch::Other }
}
/// Flags the upstream test requires on each architecture.
pub fn required_flags(arch: Arch) -> i32 {
    match arch {
        Arch::X86_64 => av_cpu_flag::SSE2 | av_cpu_flag::SSE4 | av_cpu_flag::SSE42,
        Arch::Aarch64 => av_cpu_flag::ARMV8 | av_cpu_flag::NEON,
        Arch::Other => 0,
    }
}
pub fn cpu_flags_correct(flags: i32, arch: Arch) -> bool {
    let req = required_flags(arch);
    flags & req == req
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn required_masks() {
        assert!(cpu_flags_correct(required_flags(Arch::X86_64), Arch::X86_64));
        assert!(!cpu_flags_correct(av_cpu_flag::SSE2, Arch::X86_64));
        assert!(cpu_flags_correct(0, Arch::Other));
    }
}

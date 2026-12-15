// Rust port of upstream Blender file `source/blender/blenlib/intern/system.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/system.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 290;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// CPU feature/brand queries (CPUID), backtrace, hostname, addressable
// memory, max-open-files. Omissions: execinfo backtrace symbols become
// `std::backtrace`; ARM64-Windows registry brand string; raising
// RLIMIT_NOFILE (no libc) — limit is checked and reported instead.

// System queries declarations (implementation in `intern/system.cc`,
// Windows crash handling in `intern/system_win32.cc`).
//
// Omissions: `BLI_SYSTEM_PID_H` include-macro has no Rust equivalent;
// Windows-only exception dialog/message are declared in the win32 port.

use std::io::Write;

pub fn bli_cpu_support_sse2() -> i32 {
    #[cfg(target_arch = "x86_64")]
    {
        1 // x86_64 always has SSE2
    }
    #[cfg(target_arch = "x86")]
    {
        std::is_x86_feature_detected!("sse2") as i32
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
    {
        0
    }
}
pub fn bli_cpu_support_sse42() -> i32 {
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    {
        std::is_x86_feature_detected!("sse4.2") as i32
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
    {
        0
    }
}
pub fn bli_cpu_support_avx2() -> i32 {
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    {
        // std detection also checks OS XSAVE state, like upstream.
        std::is_x86_feature_detected!("avx2") as i32
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
    {
        0
    }
}

/// Write a backtrace to `fp` where supported.
pub fn bli_system_backtrace(fp: &mut dyn Write) {
    let bt = std::backtrace::Backtrace::force_capture();
    let _ = writeln!(fp, "{bt}");
}
pub fn bli_system_backtrace_with_os_info(fp: &mut dyn Write, _os_info: Option<&std::ffi::c_void>) {
    bli_system_backtrace(fp);
}

/// CPU brand string, if the platform exposes one.
pub fn bli_cpu_brand_string() -> Option<String> {
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: __cpuid is available on x86/x86_64; leaves checked first.
        unsafe {
            use std::arch::x86_64::__cpuid;
            if __cpuid(0x8000_0000).eax < 0x8000_0004 {
                return None;
            }
            let mut buf = [0u8; 48];
            for (i, leaf) in [0x8000_0002u32, 0x8000_0003, 0x8000_0004].iter().enumerate() {
                let r = __cpuid(*leaf);
                for (j, v) in [r.eax, r.ebx, r.ecx, r.edx].iter().enumerate() {
                    buf[i * 16 + j * 4..i * 16 + j * 4 + 4].copy_from_slice(&v.to_le_bytes());
                }
            }
            let s = String::from_utf8_lossy(&buf).trim_end_matches('\0').to_string();
            return Some(s);
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    None
}

/// Hostname for identification only (no DNS), "-unknown-" on failure.
pub fn bli_hostname_get() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .unwrap_or_else(|| "-unknown-".to_string())
}

/// Maximum addressable memory in megabytes (upstream's shift arithmetic:
/// half the address space, doubled back).
pub fn bli_system_memory_max_in_megabytes() -> usize {
    let limit_bytes_half = 1usize << (std::mem::size_of::<usize>() * 8 - 1);
    (limit_bytes_half >> 20) * 2
}
pub fn bli_system_memory_max_in_megabytes_int() -> i32 {
    bli_system_memory_max_in_megabytes().min(i32::MAX as usize) as i32
}

/// Ensure the process can open at least 8192 files; call once at startup
/// (not thread-safe upstream). Without libc bindings the current limit is
/// read from /proc and raising is left to the platform layer.
pub fn bli_system_max_open_files_ensure() {
    const MAX_OPEN_FILES: u64 = 8192;
    if let Ok(limits) = std::fs::read_to_string("/proc/self/limits") {
        for line in limits.lines() {
            if line.starts_with("Max open files") {
                let fields: Vec<&str> = line.split_whitespace().collect();
                // "Max open files  <soft>  <hard>  files"
                if let Some(soft) = fields.get(3).and_then(|s| s.parse::<u64>().ok()) {
                    if soft < MAX_OPEN_FILES {
                        eprintln!(
                            "Failed to ensure max open files is at least {MAX_OPEN_FILES}: soft limit is {soft}"
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queries() {
        assert!(bli_system_memory_max_in_megabytes() > 0);
        // _int is the MB value clamped to i32 (MB itself is 2^44 on 64-bit;
        // narrowing it with `as i32` would truncate to 0)
        assert_eq!(bli_system_memory_max_in_megabytes_int(), bli_system_memory_max_in_megabytes().min(i32::MAX as usize) as i32);
        assert!(!bli_hostname_get().is_empty());
    }
}

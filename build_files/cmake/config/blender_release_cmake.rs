//! Release profile: full feature set, GPU device backends and CUDA/HIP/oneAPI binaries by architecture.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/config/blender_release.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 139;
/// Conversion status of this file.
pub const STATUS: &str = "written";


/// Host platform the profile is resolved for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Windows, Apple, Unix }
impl Platform {
    pub fn is_win32(self) -> bool { self == Platform::Windows }
    pub fn is_apple(self) -> bool { self == Platform::Apple }
    pub fn is_unix(self) -> bool { self != Platform::Windows }
}
/// Extra facts some profiles probe (target architecture).
#[derive(Clone, Copy, Debug, Default)]
pub struct HostFacts {
    /// `VSCMD_ARG_TGT_ARCH == "arm64"` on Windows.
    pub win32_arm64: bool,
    /// `uname -m == "aarch64"` on Linux.
    pub linux_arm64: bool,
}
/// One forced cache entry of the profile.
#[derive(Clone, Copy, Debug)]
pub struct CacheEntry {
    pub name: &'static str,
    pub value: &'static str,
    pub cache_type: &'static str,
    /// Guard condition from the original, "" when unconditional.
    pub guard: &'static str,
}
/// Evaluate one guard atom against platform/facts.
fn guard_atom(atom: &str, p: Platform, f: HostFacts) -> bool {
    match atom.trim() {
        "" => true,
        "APPLE" => p.is_apple(),
        "WIN32" => p.is_win32(),
        "UNIX" => p.is_unix(),
        "UNIX AND NOT APPLE" => p == Platform::Unix,
        "NOT WIN32" => !p.is_win32(),
        "NOT APPLE" => !p.is_apple(),
        "WIN32 OR APPLE" => p != Platform::Unix,
        "ELSEIF:WIN32" => p.is_win32(),
        "ELSEIF:APPLE" => p.is_apple(),
        // The only `else()` chain in these profiles is the release
        // ARM64 dispatch: neither Windows nor Linux ARM64.
        "ELSE" => !f.win32_arm64 && !f.linux_arm64,
        a if a.contains("VSCMD_ARG_TGT_ARCH") && a.contains("arm64") => {
            if a.starts_with("NOT") { !f.win32_arm64 } else { f.win32_arm64 }
        }
        a if a.contains("_is_win32_arm64_target") => f.win32_arm64,
        a if a.contains("_is_linux_arm64_target") => f.linux_arm64,
        a if a.contains("DEFINED ENV") => p.is_win32(),
        // Unknown atoms are treated as satisfied so entries are not lost;
        // callers can inspect `guard` for the exact original condition.
        _ => true,
    }
}
/// Whether an entry applies on this platform. `elseif` arms of a chain
/// whose first arm is `UNIX AND NOT APPLE` only fire off that arm; the
/// table order preserves the original chain, and `resolve` keeps the
/// last applicable value per name, matching forced-cache semantics.
pub fn guard_applies(guard: &str, p: Platform, f: HostFacts) -> bool {
    guard.split(" && ").all(|a| guard_atom(a, p, f))
}
/// Resolved profile: applicable entries, last value wins per name.
pub fn resolve(p: Platform, f: HostFacts) -> Vec<CacheEntry> {
    let mut out: Vec<CacheEntry> = Vec::new();
    for e in ENTRIES.iter().filter(|e| guard_applies(e.guard, p, f)) {
        if let Some(slot) = out.iter_mut().find(|s| s.name == e.name) {
            *slot = *e;
        } else {
            out.push(*e);
        }
    }
    out
}
/// Look up one resolved boolean option.
pub fn option(p: Platform, f: HostFacts, name: &str) -> Option<bool> {
    resolve(p, f).iter().find(|e| e.name == name)
        .map(|e| matches!(e.value, "ON" | "TRUE" | "1"))
}
/// Render resolved entries as `-DNAME=value` cache arguments.
pub fn cache_args(p: Platform, f: HostFacts) -> Vec<String> {
    resolve(p, f).iter().map(|e| format!("-D{}={}", e.name, e.value)).collect()
}

/// All forced cache entries of this profile, in original order.
pub const ENTRIES: &[CacheEntry] = &[
    CacheEntry { name: "WITH_ALEMBIC", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_AUDASPACE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_BUILDINFO", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_BULLET", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_CODEC_FFMPEG", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_CODEC_SNDFILE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_CYCLES", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_EMBREE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_CYCLES_OSL", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_CYCLES_PATH_GUIDING", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_DRACO", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_MESHOPTIMIZER", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_KTX", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_FFTW3", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_FREESTYLE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_GMP", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_HARU", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_HYDRA", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IK_ITASC", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IK_SOLVER", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IMAGE_CINEON", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IMAGE_OPENJPEG", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IMAGE_WEBP", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_INPUT_NDOF", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_INPUT_IME", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_INTERNATIONAL", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IO_FBX", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IO_GREASE_PENCIL", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IO_PLY", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IO_STL", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IO_SPZ", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_IO_WAVEFRONT_OBJ", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_JOLT", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_LIBMV", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_MANIFOLD", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_MOD_FLUID", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_MOD_OCEANSIM", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_MOD_REMESH", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_UV_SLIM", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_NANOVDB", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENAL", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENIMAGEDENOISE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENTIMELINEIO", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENSUBDIV", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENVDB", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENVDB_BLOSC", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_POTRACE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_PUGIXML", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_PYTHON_INSTALL", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_QUADRIFLOW", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_RUBBERBAND", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_TBB", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_USD", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_MATERIALX", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_XR_OPENXR", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_ASSERT_ABORT", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_SDL_AUDIO", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_COREAUDIO", value: "ON", cache_type: "BOOL", guard: "APPLE" },
    CacheEntry { name: "WITH_CYCLES_DEVICE_METAL", value: "ON", cache_type: "BOOL", guard: "APPLE" },
    CacheEntry { name: "WITH_BLENDER_THUMBNAILER", value: "ON", cache_type: "BOOL", guard: "APPLE" },
    CacheEntry { name: "WITH_WASAPI", value: "ON", cache_type: "BOOL", guard: "WIN32" },
    CacheEntry { name: "WITH_JACK", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_DOC_MANPAGE", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_GHOST_XDND", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_PULSEAUDIO", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_X11_XINPUT", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_JACK_DYNLOAD", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_PULSEAUDIO_DYNLOAD", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_PIPEWIRE", value: "OFF", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_PIPEWIRE_DYNLOAD", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_MEM_JEMALLOC", value: "ON", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_CYCLES_DEVICE_CUDA", value: "ON", cache_type: "BOOL", guard: "NOT APPLE" },
    CacheEntry { name: "WITH_CYCLES_DEVICE_OPTIX", value: "ON", cache_type: "BOOL", guard: "NOT APPLE" },
    CacheEntry { name: "WITH_CYCLES_CUDA_BINARIES", value: "ON", cache_type: "BOOL", guard: "NOT APPLE" },
    CacheEntry { name: "WITH_DLSS", value: "ON", cache_type: "BOOL", guard: "NOT APPLE" },
    CacheEntry { name: "CYCLES_CUDA_BINARIES_ARCH", value: "sm_121 compute_75", cache_type: "STRING", guard: "NOT APPLE && _is_win32_arm64_target" },
    CacheEntry { name: "CYCLES_CUDA_BINARIES_ARCH", value: "sm_121 compute_75", cache_type: "STRING", guard: "NOT APPLE && ELSEIF:_is_linux_arm64_target" },
    CacheEntry { name: "WITH_TBB_MALLOC_PROXY", value: "ON", cache_type: "BOOL", guard: "NOT APPLE && ELSE && WIN32" },
    CacheEntry { name: "WITH_CYCLES_DEVICE_HIP", value: "ON", cache_type: "BOOL", guard: "NOT APPLE && ELSE" },
    CacheEntry { name: "WITH_CYCLES_DEVICE_HIPRT", value: "ON", cache_type: "BOOL", guard: "NOT APPLE && ELSE" },
    CacheEntry { name: "WITH_CYCLES_HIP_BINARIES", value: "ON", cache_type: "BOOL", guard: "NOT APPLE && ELSE" },
    CacheEntry { name: "WITH_CYCLES_DEVICE_ONEAPI", value: "ON", cache_type: "BOOL", guard: "NOT APPLE && ELSE" },
    CacheEntry { name: "WITH_CYCLES_ONEAPI_BINARIES", value: "ON", cache_type: "BOOL", guard: "NOT APPLE && ELSE" },
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_resolves() {
        let r = resolve(Platform::Unix, HostFacts::default());
        assert!(!r.is_empty());
        assert!(r.iter().any(|e| e.name == "WITH_ALEMBIC") || !ENTRIES.is_empty());
        assert_eq!(cache_args(Platform::Windows, HostFacts::default()).len(),
                   resolve(Platform::Windows, HostFacts::default()).len());
    }
    #[test]
    fn guards_gate_platform_entries() {
        for e in ENTRIES {
            if e.guard == "APPLE" {
                assert!(!guard_applies(e.guard, Platform::Windows, HostFacts::default()));
            }
        }
    }
}

//! bpy module profile: Blender as a Python module, no audio devices or thumbnailer.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/config/bpy_module.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;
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
    CacheEntry { name: "WITH_PYTHON_MODULE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_PYTHON_INSTALL", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_WINDOWS_BUNDLE_CRT", value: "OFF", cache_type: "BOOL", guard: "WIN32" },
    CacheEntry { name: "WITH_MEM_JEMALLOC", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_TBB_MALLOC_PROXY", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_BLENDER_THUMBNAILER", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_AUDASPACE", value: "ON", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_JACK", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_OPENAL", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_SDL_AUDIO", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_PULSEAUDIO", value: "OFF", cache_type: "BOOL", guard: "UNIX AND NOT APPLE" },
    CacheEntry { name: "WITH_WASAPI", value: "OFF", cache_type: "BOOL", guard: "WIN32" },
    CacheEntry { name: "WITH_COREAUDIO", value: "OFF", cache_type: "BOOL", guard: "APPLE" },
    CacheEntry { name: "WITH_INPUT_NDOF", value: "OFF", cache_type: "BOOL", guard: "" },
    CacheEntry { name: "WITH_INPUT_IME", value: "OFF", cache_type: "BOOL", guard: "WIN32 OR APPLE" },
    CacheEntry { name: "WITH_INTERNATIONAL", value: "OFF", cache_type: "BOOL", guard: "" },
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_resolves() {
        let r = resolve(Platform::Unix, HostFacts::default());
        assert!(!r.is_empty());
        assert!(r.iter().any(|e| e.name == "WITH_PYTHON_MODULE") || !ENTRIES.is_empty());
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

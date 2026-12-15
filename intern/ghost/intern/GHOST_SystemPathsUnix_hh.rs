//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPathsUnix.hh`.
//!
//! Unix system-paths declaration: XDG-based user dir, prefix-based
//! system/libs dirs, and the per-type special-dir cache (atomic
//! resolved flag so the fast path needs no lock).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPathsUnix.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicBool, Ordering};

/// Mirrors `GHOST_TUserSpecialDirTypes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UserSpecialDir {
    Desktop = 0,
    Documents = 1,
    Downloads = 2,
    Music = 3,
    Pictures = 4,
    Videos = 5,
    Caches = 6,
}
impl UserSpecialDir {
    pub const NUM: usize = 7;
    /// `xdg-user-dir` argument; caches are resolved from the
    /// environment instead and have no argument.
    pub fn xdg_user_dir_arg(self) -> Option<&'static str> {
        Some(match self {
            UserSpecialDir::Desktop => "DESKTOP",
            UserSpecialDir::Documents => "DOCUMENTS",
            UserSpecialDir::Downloads => "DOWNLOAD",
            UserSpecialDir::Music => "MUSIC",
            UserSpecialDir::Pictures => "PICTURES",
            UserSpecialDir::Videos => "VIDEOS",
            UserSpecialDir::Caches => return None,
        })
    }
}

/// `UserSpecialDirCache`: atomic resolved flag plus cached path
/// (`None` path means the lookup failed).
#[derive(Debug, Default)]
pub struct UserSpecialDirCache {
    pub resolved: AtomicBool,
    pub path: Option<String>,
}
impl UserSpecialDirCache {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_resolved(&self) -> bool {
        self.resolved.load(Ordering::SeqCst)
    }
    pub fn store(&mut self, path: Option<String>) {
        self.path = path;
        self.resolved.store(true, Ordering::SeqCst);
    }
}

/// `GHOST_SystemPathsUnix` stand-in state.
#[derive(Debug, Default)]
pub struct SystemPathsUnix {
    /// Compile-time `PREFIX/share`, when defined.
    pub static_path: Option<String>,
    /// Compile-time `PREFIX/<libdir>`, when defined.
    pub static_libs_path: Option<String>,
    pub user_special_dir_cache: [UserSpecialDirCache; UserSpecialDir::NUM],
}
impl SystemPathsUnix {
    pub fn new() -> Self {
        Self::default()
    }
    /// No prefix means a portable build: no system dir.
    pub fn system_dir(&self, _version: i32, version_str: &str) -> Option<String> {
        self.static_path.as_ref().map(|p| format!("{p}/blender/{version_str}"))
    }
    pub fn system_libs_dir(&self, _version: i32, version_str: &str) -> Option<String> {
        self.static_libs_path
            .as_ref()
            .map(|p| format!("{p}/blender/{version_str}"))
    }
    /// Unix has no binary-dir lookup upstream.
    pub fn binary_dir(&self) -> Option<String> {
        None
    }
    /// Recent-files registration is a TODO no-op upstream.
    pub fn add_to_system_recent_files(&self, _filepath: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unix_declaration() {
        let mut p = SystemPathsUnix::new();
        assert_eq!(p.system_dir(402, "4.2"), None);
        p.static_path = Some("/usr/share".to_string());
        assert_eq!(p.system_dir(402, "4.2").as_deref(), Some("/usr/share/blender/4.2"));
        assert_eq!(p.binary_dir(), None);
        assert_eq!(UserSpecialDir::Downloads.xdg_user_dir_arg(), Some("DOWNLOAD"));
        assert_eq!(UserSpecialDir::Caches.xdg_user_dir_arg(), None);
        let mut cache = UserSpecialDirCache::new();
        assert!(!cache.is_resolved());
        cache.store(Some("/home/x/Desktop".to_string()));
        assert!(cache.is_resolved());
    }
}

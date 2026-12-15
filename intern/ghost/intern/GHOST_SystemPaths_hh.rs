//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPaths.hh`.
//!
//! Abstract system-paths interface shared by the Cocoa/Unix/Win32
//! implementations. Construction/destruction are protected upstream
//! (singleton via `GHOST_ISystemPaths::create/dispose`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPaths.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written";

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
    /// `GHOST_kUserSpecialDirType_Num`.
    pub const NUM: usize = 7;
    pub const ALL: [UserSpecialDir; 7] = [
        UserSpecialDir::Desktop,
        UserSpecialDir::Documents,
        UserSpecialDir::Downloads,
        UserSpecialDir::Music,
        UserSpecialDir::Pictures,
        UserSpecialDir::Videos,
        UserSpecialDir::Caches,
    ];
    pub fn from_raw(raw: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|d| *d as i32 == raw)
    }
}

/// Recorded OS action (recent-files registration).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathsAction {
    AddToRecentFiles(String),
}

/// `GHOST_SystemPaths` as a trait. `None` mirrors a null `const char*`.
pub trait SystemPaths {
    /// Shared-resource base directory, versioned
    /// (e.g. `/usr/share/blender/<versionstr>`).
    fn system_dir(&self, version: i32, version_str: &str) -> Option<String>;
    /// User configuration base directory, versioned; may create it.
    fn user_dir(&self, version: i32, version_str: &str) -> Option<String>;
    /// Well-known user directory (Desktop/Documents/...).
    fn user_special_dir(&self, kind: UserSpecialDir) -> Option<String> {
        let _ = kind;
        None
    }
    /// System libraries directory; only Unix overrides it upstream.
    fn system_libs_dir(&self, version: i32, version_str: &str) -> Option<String> {
        let _ = (version, version_str);
        None
    }
    /// Directory of the current binary.
    fn binary_dir(&self) -> Option<String>;
    /// Add a file to the OS most-recently-used list.
    fn add_to_system_recent_files(&mut self, filepath: &str);
}

/// Join with a single separator, as the upstream string concatenation
/// does when the base has no trailing slash.
pub fn join_path(base: &str, leaf: &str) -> String {
    if base.ends_with('/') || base.ends_with('\\') {
        format!("{base}{leaf}")
    } else {
        format!("{base}/{leaf}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Dummy {
        actions: Vec<PathsAction>,
    }
    impl SystemPaths for Dummy {
        fn system_dir(&self, _v: i32, vs: &str) -> Option<String> {
            Some(format!("/usr/share/blender/{vs}"))
        }
        fn user_dir(&self, _v: i32, vs: &str) -> Option<String> {
            Some(format!("/home/user/.config/blender/{vs}"))
        }
        fn binary_dir(&self) -> Option<String> {
            None
        }
        fn add_to_system_recent_files(&mut self, filepath: &str) {
            self.actions.push(PathsAction::AddToRecentFiles(filepath.to_string()));
        }
    }
    #[test]
    fn trait_defaults() {
        let mut d = Dummy { actions: Vec::new() };
        assert_eq!(d.system_dir(402, "4.2").as_deref(), Some("/usr/share/blender/4.2"));
        assert_eq!(d.user_special_dir(UserSpecialDir::Desktop), None);
        assert_eq!(d.system_libs_dir(402, "4.2"), None);
        d.add_to_system_recent_files("/tmp/a.blend");
        assert_eq!(d.actions.len(), 1);
        assert_eq!(UserSpecialDir::from_raw(6), Some(UserSpecialDir::Caches));
        assert_eq!(UserSpecialDir::from_raw(7), None);
        assert_eq!(join_path("/a/", "b"), "/a/b");
        assert_eq!(join_path("/a", "b"), "/a/b");
    }
}

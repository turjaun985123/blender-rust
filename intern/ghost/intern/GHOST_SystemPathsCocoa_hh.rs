//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPathsCocoa.hh`.
//!
//! macOS system-paths declaration (Application Support based).
//! Apple-only upstream (`#error` elsewhere).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPathsCocoa.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;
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

/// `NSSearchPathDirectory` stand-in values for the special dirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NsSearchPathDirectory {
    Desktop,
    Document,
    Downloads,
    Music,
    Pictures,
    Movies,
    Caches,
}
impl UserSpecialDir {
    pub fn ns_directory(self) -> NsSearchPathDirectory {
        match self {
            UserSpecialDir::Desktop => NsSearchPathDirectory::Desktop,
            UserSpecialDir::Documents => NsSearchPathDirectory::Document,
            UserSpecialDir::Downloads => NsSearchPathDirectory::Downloads,
            UserSpecialDir::Music => NsSearchPathDirectory::Music,
            UserSpecialDir::Pictures => NsSearchPathDirectory::Pictures,
            // Videos maps to the Movies directory upstream.
            UserSpecialDir::Videos => NsSearchPathDirectory::Movies,
            UserSpecialDir::Caches => NsSearchPathDirectory::Caches,
        }
    }
}

/// `NSSearchPathDomainMask` stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NsDomainMask {
    User,
    Local,
}

/// Recorded Foundation actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CocoaPathsAction {
    SearchPath { directory: NsSearchPathDirectory, domain: NsDomainMask },
    ApplicationSupport { domain: NsDomainMask },
    BundlePath,
    NoteRecentDocument(String),
}

/// `GHOST_SystemPathsCocoa` stand-in: resolved base paths are inputs
/// (Foundation lookups recorded, not performed).
#[derive(Clone, Debug, Default)]
pub struct SystemPathsCocoa {
    pub local_app_support: Option<String>,
    pub user_app_support: Option<String>,
    pub bundle_path: Option<String>,
    pub special_dirs: Vec<(UserSpecialDir, String)>,
    pub actions: Vec<CocoaPathsAction>,
}
impl SystemPathsCocoa {
    pub fn new() -> Self {
        Self::default()
    }
    /// `<ApplicationSupport>/Blender/<versionstr>` in the given domain.
    fn application_support_dir(
        &mut self,
        domain: NsDomainMask,
        version_str: &str,
    ) -> Option<String> {
        self.actions.push(CocoaPathsAction::ApplicationSupport { domain });
        let base = match domain {
            NsDomainMask::Local => self.local_app_support.clone(),
            NsDomainMask::User => self.user_app_support.clone(),
        }?;
        Some(format!("{base}/Blender/{version_str}"))
    }
    pub fn system_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        self.application_support_dir(NsDomainMask::Local, version_str)
    }
    pub fn user_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        self.application_support_dir(NsDomainMask::User, version_str)
    }
    pub fn user_special_dir(&mut self, kind: UserSpecialDir) -> Option<String> {
        self.actions.push(CocoaPathsAction::SearchPath {
            directory: kind.ns_directory(),
            domain: NsDomainMask::User,
        });
        self.special_dirs
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, path)| path.clone())
            .filter(|path| !path.is_empty())
    }
    pub fn binary_dir(&mut self) -> Option<String> {
        self.actions.push(CocoaPathsAction::BundlePath);
        self.bundle_path.clone()
    }
    pub fn add_to_system_recent_files(&mut self, filepath: &str) {
        self.actions.push(CocoaPathsAction::NoteRecentDocument(filepath.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cocoa_paths() {
        let mut p = SystemPathsCocoa {
            local_app_support: Some("/Library/Application Support".to_string()),
            user_app_support: Some("/Users/x/Library/Application Support".to_string()),
            bundle_path: Some("/Applications/Blender.app".to_string()),
            ..Default::default()
        };
        assert_eq!(
            p.system_dir(402, "4.2").as_deref(),
            Some("/Library/Application Support/Blender/4.2")
        );
        assert_eq!(
            p.user_dir(402, "4.2").as_deref(),
            Some("/Users/x/Library/Application Support/Blender/4.2")
        );
        assert_eq!(p.binary_dir().as_deref(), Some("/Applications/Blender.app"));
        assert_eq!(UserSpecialDir::Videos.ns_directory(), NsSearchPathDirectory::Movies);
    }
}

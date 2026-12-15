//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPathsCocoa.mm`.
//!
//! macOS paths via Foundation search paths: Application Support for
//! system/user dirs, search-path directories for special dirs, bundle
//! path for the binary dir, document-controller recent files. The
//! 512-byte static buffers (with ASCII conversion and truncation) are
//! modelled; Foundation calls are recorded actions over stand-in
//! search results.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPathsCocoa.mm";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 134;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: NSSearchPath/NSBundle/NSDocumentController calls are recorded stand-ins; path composition and 512-byte truncation converted";

/// Static buffer size upstream (`tempPath[512]`).
pub const TEMP_PATH_SIZE: usize = 512;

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
    pub fn from_raw(raw: i32) -> Option<Self> {
        [
            Self::Desktop, Self::Documents, Self::Downloads, Self::Music,
            Self::Pictures, Self::Videos, Self::Caches,
        ]
        .into_iter()
        .find(|d| *d as i32 == raw)
    }
    /// `NSSearchPathDirectory` name.
    pub fn ns_directory_name(self) -> &'static str {
        match self {
            Self::Desktop => "NSDesktopDirectory",
            Self::Documents => "NSDocumentDirectory",
            Self::Downloads => "NSDownloadsDirectory",
            Self::Music => "NSMusicDirectory",
            Self::Pictures => "NSPicturesDirectory",
            Self::Videos => "NSMoviesDirectory",
            Self::Caches => "NSCachesDirectory",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NsDomainMask {
    User,
    Local,
}

/// Truncate to fit the static buffer with its NUL terminator, as the
/// `MIN(len, sizeof(tempPath) - 1)` copies upstream do.
pub fn truncate_to_buffer(path: &str) -> String {
    path.chars().take(TEMP_PATH_SIZE - 1).collect()
}

/// Recorded Foundation actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CocoaPathsAction {
    SearchApplicationSupport(NsDomainMask),
    SearchSpecialDir(&'static str),
    BundlePath,
    NoteRecentDocument(String),
}

/// Stand-in search results (first entry of each search-path array).
#[derive(Clone, Debug, Default)]
pub struct CocoaSearchResults {
    pub local_app_support: Option<String>,
    pub user_app_support: Option<String>,
    pub special: Vec<(UserSpecialDir, String)>,
    pub bundle_path: Option<String>,
}

/// `GHOST_SystemPathsCocoa` implementation model. Static buffers are
/// per-function upstream, so system/user/binary results do not
/// overwrite each other; that separation is kept here.
#[derive(Clone, Debug, Default)]
pub struct SystemPathsCocoa {
    pub results: CocoaSearchResults,
    pub actions: Vec<CocoaPathsAction>,
}
impl SystemPathsCocoa {
    pub fn new(results: CocoaSearchResults) -> Self {
        Self { results, actions: Vec::new() }
    }

    /// `GetApplicationSupportDir`: `<base>/Blender/<versionstr>`,
    /// formatted into the 512-byte buffer (snprintf truncation).
    fn application_support_dir(
        &mut self,
        domain: NsDomainMask,
        version_str: &str,
    ) -> Option<String> {
        self.actions.push(CocoaPathsAction::SearchApplicationSupport(domain));
        let base = match domain {
            NsDomainMask::Local => self.results.local_app_support.clone(),
            NsDomainMask::User => self.results.user_app_support.clone(),
        }?;
        Some(truncate_to_buffer(&format!("{base}/Blender/{version_str}")))
    }

    pub fn system_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        self.application_support_dir(NsDomainMask::Local, version_str)
    }
    pub fn user_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        self.application_support_dir(NsDomainMask::User, version_str)
    }

    /// Invalid enum values assert and return nullopt upstream.
    pub fn user_special_dir_raw(&mut self, raw: i32) -> Option<String> {
        let kind = UserSpecialDir::from_raw(raw)?;
        self.user_special_dir(kind)
    }
    pub fn user_special_dir(&mut self, kind: UserSpecialDir) -> Option<String> {
        self.actions.push(CocoaPathsAction::SearchSpecialDir(kind.ns_directory_name()));
        let path = self
            .results
            .special
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, path)| truncate_to_buffer(path))?;
        if path.is_empty() {
            None
        } else {
            Some(path)
        }
    }

    pub fn binary_dir(&mut self) -> Option<String> {
        self.actions.push(CocoaPathsAction::BundlePath);
        self.results.bundle_path.clone().map(|p| truncate_to_buffer(&p))
    }

    pub fn add_to_system_recent_files(&mut self, filepath: &str) {
        self.actions.push(CocoaPathsAction::NoteRecentDocument(filepath.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cocoa_paths_impl() {
        let mut p = SystemPathsCocoa::new(CocoaSearchResults {
            local_app_support: Some("/Library/Application Support".to_string()),
            user_app_support: None,
            special: vec![(UserSpecialDir::Documents, "/Users/x/Documents".to_string())],
            bundle_path: Some("/Applications/Blender.app".to_string()),
        });
        assert_eq!(
            p.system_dir(402, "4.2").as_deref(),
            Some("/Library/Application Support/Blender/4.2")
        );
        assert_eq!(p.user_dir(402, "4.2"), None);
        assert_eq!(
            p.user_special_dir(UserSpecialDir::Documents).as_deref(),
            Some("/Users/x/Documents")
        );
        assert_eq!(p.user_special_dir_raw(99), None);
        assert_eq!(truncate_to_buffer(&"a".repeat(600)).len(), TEMP_PATH_SIZE - 1);
        p.add_to_system_recent_files("/tmp/a.blend");
        assert_eq!(p.actions.len(), 5);
    }
}

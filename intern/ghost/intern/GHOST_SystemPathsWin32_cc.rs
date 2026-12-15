//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPathsWin32.cc`.
//!
//! Windows paths via known folders: ProgramData (system) and
//! RoamingAppData (user) under `Blender Foundation\Blender\<version>`,
//! known-folder special dirs, module file name as binary dir, and
//! shell recent-docs with the Blender app id. Shell/COM calls are
//! recorded actions; UTF-16 to UTF-8 conversion and buffer sizing
//! (`MAX_PATH * 3`, three UTF-8 bytes per UTF-16 unit worst case)
//! are modelled.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPathsWin32.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 152;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: SHGetKnownFolderPath/GetModuleFileName/SHAddToRecentDocs and COM init are recorded stand-ins; path composition converted";

pub const MAX_PATH: usize = 260;
/// Static known-path buffer size upstream.
pub const KNOWN_PATH_BUFFER: usize = MAX_PATH * 3 + 128;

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
    pub fn folder_id_name(self) -> &'static str {
        match self {
            Self::Desktop => "FOLDERID_Desktop",
            Self::Documents => "FOLDERID_Documents",
            Self::Downloads => "FOLDERID_Downloads",
            Self::Music => "FOLDERID_Music",
            Self::Pictures => "FOLDERID_Pictures",
            Self::Videos => "FOLDERID_Videos",
            Self::Caches => "FOLDERID_LocalAppData",
        }
    }
}

/// Recorded shell actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Win32PathsAction {
    GetKnownFolderPath(&'static str),
    CoTaskMemFree,
    GetModuleFileName,
    CoInitializeEx,
    CreateItemFromParsingName(String),
    AddToRecentDocs { filepath: String, app_id: &'static str },
    CoUninitialize,
}

/// Stand-in known-folder results (UTF-16 as the shell returns).
#[derive(Clone, Debug, Default)]
pub struct KnownFolderResults {
    pub program_data: Option<Vec<u16>>,
    pub roaming_app_data: Option<Vec<u16>>,
    pub special: Vec<(UserSpecialDir, Vec<u16>)>,
    pub module_file_name: Option<Vec<u16>>,
    pub com_init_succeeds: bool,
    pub shell_item_succeeds: bool,
}

fn utf16_to_utf8(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// `GHOST_SystemPathsWin32` implementation model.
#[derive(Clone, Debug, Default)]
pub struct SystemPathsWin32 {
    pub results: KnownFolderResults,
    pub actions: Vec<Win32PathsAction>,
}
impl SystemPathsWin32 {
    pub fn new(results: KnownFolderResults) -> Self {
        Self { results, actions: Vec::new() }
    }

    fn blender_foundation_dir(
        &mut self,
        folder_name: &'static str,
        base: Option<Vec<u16>>,
        version_str: &str,
    ) -> Option<String> {
        self.actions.push(Win32PathsAction::GetKnownFolderPath(folder_name));
        let result = base.map(|units| {
            format!(
                "{}\\Blender Foundation\\Blender\\{version_str}",
                utf16_to_utf8(&units)
            )
        });
        self.actions.push(Win32PathsAction::CoTaskMemFree);
        result
    }

    pub fn system_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        let base = self.results.program_data.clone();
        self.blender_foundation_dir("FOLDERID_ProgramData", base, version_str)
    }
    pub fn user_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        let base = self.results.roaming_app_data.clone();
        self.blender_foundation_dir("FOLDERID_RoamingAppData", base, version_str)
    }

    /// Invalid enum values assert and return nullopt upstream. Note
    /// the upstream early return on empty result skips CoTaskMemFree;
    /// preserved in the action log.
    pub fn user_special_dir_raw(&mut self, raw: i32) -> Option<String> {
        let kind = UserSpecialDir::from_raw(raw)?;
        self.user_special_dir(kind)
    }
    pub fn user_special_dir(&mut self, kind: UserSpecialDir) -> Option<String> {
        self.actions.push(Win32PathsAction::GetKnownFolderPath(kind.folder_id_name()));
        let path = self
            .results
            .special
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, units)| utf16_to_utf8(units));
        match path {
            Some(path) if !path.is_empty() => {
                self.actions.push(Win32PathsAction::CoTaskMemFree);
                Some(path)
            }
            _ => None,
        }
    }

    /// Full module path (upstream returns the file name, despite the
    /// "binary dir" name).
    pub fn binary_dir(&mut self) -> Option<String> {
        self.actions.push(Win32PathsAction::GetModuleFileName);
        self.results.module_file_name.clone().map(|u| utf16_to_utf8(&u))
    }

    /// Recent docs with app id; COM apartment init must succeed first,
    /// and uninit runs even when shell-item creation fails.
    pub fn add_to_system_recent_files(&mut self, filepath: &str) {
        self.actions.push(Win32PathsAction::CoInitializeEx);
        if !self.results.com_init_succeeds {
            return;
        }
        self.actions.push(Win32PathsAction::CreateItemFromParsingName(
            filepath.to_string(),
        ));
        if self.results.shell_item_succeeds {
            self.actions.push(Win32PathsAction::AddToRecentDocs {
                filepath: filepath.to_string(),
                app_id: "BLENDER_WIN_APPID",
            });
        }
        self.actions.push(Win32PathsAction::CoUninitialize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    #[test]
    fn win32_paths_impl() {
        let mut p = SystemPathsWin32::new(KnownFolderResults {
            program_data: Some(utf16("C:\\ProgramData")),
            roaming_app_data: Some(utf16("C:\\Users\\x\\AppData\\Roaming")),
            special: vec![(UserSpecialDir::Desktop, utf16("C:\\Users\\x\\Desktop"))],
            module_file_name: Some(utf16("C:\\Blender\\blender.exe")),
            com_init_succeeds: true,
            shell_item_succeeds: true,
        });
        assert_eq!(
            p.system_dir(402, "4.2").as_deref(),
            Some("C:\\ProgramData\\Blender Foundation\\Blender\\4.2")
        );
        assert_eq!(
            p.user_special_dir(UserSpecialDir::Desktop).as_deref(),
            Some("C:\\Users\\x\\Desktop")
        );
        assert_eq!(p.user_special_dir_raw(99), None);
        assert_eq!(p.binary_dir().as_deref(), Some("C:\\Blender\\blender.exe"));
        p.add_to_system_recent_files("C:\\a.blend");
        assert!(matches!(
            p.actions.last(),
            Some(Win32PathsAction::CoUninitialize)
        ));
        assert_eq!(KNOWN_PATH_BUFFER, MAX_PATH * 3 + 128);
    }
}

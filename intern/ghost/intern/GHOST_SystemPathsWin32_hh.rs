//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPathsWin32.hh`.
//!
//! Windows system-paths declaration (known-folder based).
//! Win32-only upstream (`#error` elsewhere).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPathsWin32.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;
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

/// `FOLDERID_*` known-folder stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownFolder {
    ProgramData,
    RoamingAppData,
    Desktop,
    Documents,
    Downloads,
    Music,
    Pictures,
    Videos,
    LocalAppData,
}
impl UserSpecialDir {
    pub fn known_folder(self) -> KnownFolder {
        match self {
            UserSpecialDir::Desktop => KnownFolder::Desktop,
            UserSpecialDir::Documents => KnownFolder::Documents,
            UserSpecialDir::Downloads => KnownFolder::Downloads,
            UserSpecialDir::Music => KnownFolder::Music,
            UserSpecialDir::Pictures => KnownFolder::Pictures,
            UserSpecialDir::Videos => KnownFolder::Videos,
            // Caches live under LocalAppData upstream.
            UserSpecialDir::Caches => KnownFolder::LocalAppData,
        }
    }
}

/// Recorded shell actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Win32PathsAction {
    GetKnownFolderPath(KnownFolder),
    GetModuleFileName,
    AddToRecentDocs(String),
}

/// `GHOST_SystemPathsWin32` stand-in: resolved known folders are
/// inputs (shell lookups recorded, not performed).
#[derive(Clone, Debug, Default)]
pub struct SystemPathsWin32 {
    pub known_folders: Vec<(KnownFolder, String)>,
    pub module_file_name: Option<String>,
    pub actions: Vec<Win32PathsAction>,
}
impl SystemPathsWin32 {
    pub fn new() -> Self {
        Self::default()
    }
    fn known_folder_path(&mut self, folder: KnownFolder) -> Option<String> {
        self.actions.push(Win32PathsAction::GetKnownFolderPath(folder));
        self.known_folders
            .iter()
            .find(|(f, _)| *f == folder)
            .map(|(_, path)| path.clone())
    }
    /// `<ProgramData>\Blender Foundation\Blender\<versionstr>`.
    pub fn system_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        self.known_folder_path(KnownFolder::ProgramData)
            .map(|base| format!("{base}\\Blender Foundation\\Blender\\{version_str}"))
    }
    /// `<RoamingAppData>\Blender Foundation\Blender\<versionstr>`.
    pub fn user_dir(&mut self, _version: i32, version_str: &str) -> Option<String> {
        self.known_folder_path(KnownFolder::RoamingAppData)
            .map(|base| format!("{base}\\Blender Foundation\\Blender\\{version_str}"))
    }
    pub fn user_special_dir(&mut self, kind: UserSpecialDir) -> Option<String> {
        self.known_folder_path(kind.known_folder())
            .filter(|path| !path.is_empty())
    }
    /// Full module path upstream (not just the directory).
    pub fn binary_dir(&mut self) -> Option<String> {
        self.actions.push(Win32PathsAction::GetModuleFileName);
        self.module_file_name.clone()
    }
    pub fn add_to_system_recent_files(&mut self, filepath: &str) {
        self.actions.push(Win32PathsAction::AddToRecentDocs(filepath.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn win32_paths() {
        let mut p = SystemPathsWin32 {
            known_folders: vec![
                (KnownFolder::ProgramData, "C:\\ProgramData".to_string()),
                (KnownFolder::RoamingAppData, "C:\\Users\\x\\AppData\\Roaming".to_string()),
            ],
            ..Default::default()
        };
        assert_eq!(
            p.system_dir(402, "4.2").as_deref(),
            Some("C:\\ProgramData\\Blender Foundation\\Blender\\4.2")
        );
        assert_eq!(
            p.user_dir(402, "4.2").as_deref(),
            Some("C:\\Users\\x\\AppData\\Roaming\\Blender Foundation\\Blender\\4.2")
        );
        assert_eq!(UserSpecialDir::Caches.known_folder(), KnownFolder::LocalAppData);
    }
}

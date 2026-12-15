//! Conversion of upstream Blender file `intern/ghost/GHOST_ISystemPaths.hh`.
//!
//! Singleton interface for system/user/binary directories, well-known user
//! dirs and the OS recent-files list. Ghost convention: path logic over
//! stand-in roots; directory creation / recent-files are recorded actions,
//! never executed.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_ISystemPaths.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Success {
    Failure = 0,
    Success = 1,
}
impl Success {
    pub fn is_success(self) -> bool { self == Success::Success }
}

/// `GHOST_TUserSpecialDirTypes` (verified order; `_Num` = last + 1 = 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
pub const USER_SPECIAL_DIR_NUM: i32 = UserSpecialDir::Caches as i32 + 1;
impl UserSpecialDir {
    pub fn from_i32(v: i32) -> Option<Self> {
        use UserSpecialDir::*;
        Some(match v {
            0 => Desktop, 1 => Documents, 2 => Downloads, 3 => Music,
            4 => Pictures, 5 => Videos, 6 => Caches, _ => return None,
        })
    }
    pub fn folder_name(self) -> &'static str {
        match self {
            UserSpecialDir::Desktop => "Desktop",
            UserSpecialDir::Documents => "Documents",
            UserSpecialDir::Downloads => "Downloads",
            UserSpecialDir::Music => "Music",
            UserSpecialDir::Pictures => "Pictures",
            UserSpecialDir::Videos => "Videos",
            UserSpecialDir::Caches => ".cache",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathsAction {
    CreateDir(String),
    AddRecentFile(String),
}

/// `GHOST_ISystemPaths` interface. Upstream returns borrowed `const char *`
/// (or `std::optional<std::string>` for special dirs); owned `String` /
/// `Option<String>` here.
pub trait ISystemPaths {
    /// Shared-resources base dir, versioned (e.g. `/usr/share/blender/`).
    fn system_dir(&self, version: i32, version_str: &str) -> String;
    /// Arch-dependent libs dir; default upstream implementation: none
    /// (portable builds always return null).
    fn system_libs_dir(&self, _version: i32, _version_str: &str) -> Option<String> {
        None
    }
    /// User config base dir, versioned; created if needed (recorded).
    fn user_dir(&mut self, version: i32, version_str: &str) -> String;
    fn user_special_dir(&self, ty: UserSpecialDir) -> Option<String>;
    fn binary_dir(&self) -> String;
    fn add_to_system_recent_files(&mut self, filepath: &str);
}

/// Singleton holder stand-in (`create` / `dispose` / `get` upstream statics
/// over `system_paths_`).
#[derive(Debug, Default)]
pub struct SystemPathsSingleton<T> {
    instance: Option<T>,
}
impl<T> SystemPathsSingleton<T> {
    pub fn create(&mut self, instance: T) -> Success {
        if self.instance.is_some() {
            return Success::Failure;
        }
        self.instance = Some(instance);
        Success::Success
    }
    pub fn dispose(&mut self) -> Success {
        if self.instance.take().is_some() { Success::Success } else { Success::Failure }
    }
    pub fn get(&self) -> Option<&T> { self.instance.as_ref() }
    pub fn get_mut(&mut self) -> Option<&mut T> { self.instance.as_mut() }
}

/// Stand-in paths rooted at configurable prefixes.
#[derive(Clone, Debug)]
pub struct FakeSystemPaths {
    pub system_root: String,
    pub libs_root: Option<String>,
    pub home: String,
    pub binary: String,
    pub actions: Vec<PathsAction>,
}
impl Default for FakeSystemPaths {
    fn default() -> Self {
        Self {
            system_root: "/usr/share/blender".into(),
            libs_root: None,
            home: "/home/user".into(),
            binary: "/usr/bin".into(),
            actions: Vec::new(),
        }
    }
}
fn versioned(root: &str, version_str: &str) -> String {
    if version_str.is_empty() {
        root.to_string()
    } else {
        format!("{root}/{version_str}")
    }
}
impl ISystemPaths for FakeSystemPaths {
    fn system_dir(&self, _version: i32, version_str: &str) -> String {
        versioned(&self.system_root, version_str)
    }
    fn system_libs_dir(&self, _version: i32, version_str: &str) -> Option<String> {
        self.libs_root.as_ref().map(|r| versioned(r, version_str))
    }
    fn user_dir(&mut self, _version: i32, version_str: &str) -> String {
        let dir = versioned(&format!("{}/.config/blender", self.home), version_str);
        self.actions.push(PathsAction::CreateDir(dir.clone()));
        dir
    }
    fn user_special_dir(&self, ty: UserSpecialDir) -> Option<String> {
        Some(format!("{}/{}", self.home, ty.folder_name()))
    }
    fn binary_dir(&self) -> String { self.binary.clone() }
    fn add_to_system_recent_files(&mut self, filepath: &str) {
        self.actions.push(PathsAction::AddRecentFile(filepath.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirs_and_singleton() {
        assert_eq!(USER_SPECIAL_DIR_NUM, 7);
        assert_eq!(UserSpecialDir::from_i32(2), Some(UserSpecialDir::Downloads));
        assert_eq!(UserSpecialDir::from_i32(7), None);
        let mut single: SystemPathsSingleton<FakeSystemPaths> = Default::default();
        assert_eq!(single.create(FakeSystemPaths::default()), Success::Success);
        assert_eq!(single.create(FakeSystemPaths::default()), Success::Failure);
        let paths = single.get_mut().unwrap();
        assert_eq!(paths.system_dir(401, "4.1"), "/usr/share/blender/4.1");
        assert_eq!(paths.system_libs_dir(401, "4.1"), None); // portable default
        assert_eq!(paths.user_dir(401, "4.1"), "/home/user/.config/blender/4.1");
        assert_eq!(paths.user_special_dir(UserSpecialDir::Documents).unwrap(),
                   "/home/user/Documents");
        assert_eq!(paths.binary_dir(), "/usr/bin");
        paths.add_to_system_recent_files("/tmp/a.blend");
        assert_eq!(paths.actions.len(), 2);
        assert_eq!(single.dispose(), Success::Success);
        assert_eq!(single.dispose(), Success::Failure);
        assert!(single.get().is_none());
    }
}

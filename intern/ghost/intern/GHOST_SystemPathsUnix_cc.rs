//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemPathsUnix.cc`.
//!
//! Unix paths: prefix-based system/libs dirs, XDG user dir with the
//! pre-2.64 `~/.blender` migration path, `xdg-user-dir` special dirs
//! with a resolved-cache, and no-op binary/recent-files. Environment,
//! passwd lookup and the `xdg-user-dir` subprocess are stand-in inputs;
//! caching and path composition are converted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemPathsUnix.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: getenv/getpwuid and xdg-user-dir popen are stand-in inputs; XDG composition, version caching and special-dir cache converted";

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
    pub fn from_raw(raw: i32) -> Option<Self> {
        [
            Self::Desktop, Self::Documents, Self::Downloads, Self::Music,
            Self::Pictures, Self::Videos, Self::Caches,
        ]
        .into_iter()
        .find(|d| *d as i32 == raw)
    }
    pub fn xdg_arg(self) -> Option<&'static str> {
        Some(match self {
            Self::Desktop => "DESKTOP",
            Self::Documents => "DOCUMENTS",
            Self::Downloads => "DOWNLOAD",
            Self::Music => "MUSIC",
            Self::Pictures => "PICTURES",
            Self::Videos => "VIDEOS",
            Self::Caches => return None,
        })
    }
}

/// Stand-in process environment.
#[derive(Clone, Debug, Default)]
pub struct UnixEnv {
    pub home: Option<String>,
    /// `pw_dir` from `getpwuid(getuid())`.
    pub passwd_home: Option<String>,
    pub xdg_config_home: Option<String>,
    pub xdg_cache_home: Option<String>,
    /// Captured `xdg-user-dir <ARG>` stdout per argument; `None`
    /// models popen/pclose failure.
    pub xdg_user_dir_output: Vec<(&'static str, Option<String>)>,
}
impl UnixEnv {
    /// `home_dir_get`: `$HOME`, else passwd entry.
    pub fn home_dir(&self) -> Option<&str> {
        self.home.as_deref().or(self.passwd_home.as_deref())
    }
}

/// Recorded subprocess actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnixPathsAction {
    XdgUserDir(String),
}

/// `GHOST_SystemPathsUnix` implementation model, including the static
/// user-path cache keyed by requested version.
#[derive(Clone, Debug, Default)]
pub struct SystemPathsUnix {
    /// `PREFIX/share` when compiled in.
    pub static_path: Option<String>,
    /// `PREFIX/<install-libdir>` when compiled in.
    pub static_libs_path: Option<String>,
    user_path_cache: String,
    last_version: i32,
    special_cache: [Option<Option<String>>; UserSpecialDir::NUM],
    pub actions: Vec<UnixPathsAction>,
}
impl SystemPathsUnix {
    pub fn new(static_path: Option<String>, static_libs_path: Option<String>) -> Self {
        Self { static_path, static_libs_path, ..Self::default() }
    }

    /// No prefix: portable build, bundled scripts only, null result.
    pub fn system_dir(&self, _version: i32, version_str: &str) -> Option<String> {
        self.static_path.as_ref().map(|p| format!("{p}/blender/{version_str}"))
    }
    pub fn system_libs_dir(&self, _version: i32, version_str: &str) -> Option<String> {
        self.static_libs_path
            .as_ref()
            .map(|p| format!("{p}/blender/{version_str}"))
    }

    /// `getUserDir`: before 2.64, `~/.blender/<version>`; from 2.64,
    /// `$XDG_CONFIG_HOME/blender/<version>` or
    /// `~/.config/blender/<version>`. Cached per version; note the
    /// shared cache means alternating versions recompute, and a
    /// failed lookup still records `last_version` upstream.
    pub fn user_dir(
        &mut self,
        version: i32,
        version_str: &str,
        env: &UnixEnv,
    ) -> Option<String> {
        if version < 264 {
            if self.user_path_cache.is_empty() || self.last_version != version {
                self.last_version = version;
                let home = env.home_dir()?;
                self.user_path_cache = format!("{home}/.blender/{version_str}");
            }
            return Some(self.user_path_cache.clone());
        }
        if self.user_path_cache.is_empty() || self.last_version != version {
            self.last_version = version;
            if let Some(config) = &env.xdg_config_home {
                self.user_path_cache = format!("{config}/blender/{version_str}");
            } else {
                let home = env.home_dir()?;
                self.user_path_cache = format!("{home}/.config/blender/{version_str}");
            }
        }
        Some(self.user_path_cache.clone())
    }

    fn special_dir_query(&mut self, kind: UserSpecialDir, env: &UnixEnv) -> Option<String> {
        if kind == UserSpecialDir::Caches {
            if let Some(cache) = &env.xdg_cache_home {
                return Some(cache.clone());
            }
            let home = env.home_dir()?;
            return Some(format!("{home}/.cache"));
        }
        let arg = kind.xdg_arg()?;
        // stderr is piped to /dev/null upstream.
        self.actions.push(UnixPathsAction::XdgUserDir(format!("xdg-user-dir {arg} 2> /dev/null")));
        let output = env
            .xdg_user_dir_output
            .iter()
            .find(|(a, _)| *a == arg)
            .and_then(|(_, out)| out.clone())?;
        // Reading stops at the first newline.
        let path = output.lines().next().unwrap_or("").to_string();
        if path.is_empty() {
            None
        } else {
            Some(path)
        }
    }

    /// Cached special-dir lookup: the subprocess runs at most once
    /// per type, including for failures.
    pub fn user_special_dir(
        &mut self,
        kind: UserSpecialDir,
        env: &UnixEnv,
    ) -> Option<String> {
        let index = kind as usize;
        if self.special_cache[index].is_none() {
            let resolved = self.special_dir_query(kind, env);
            self.special_cache[index] = Some(resolved);
        }
        self.special_cache[index].clone().flatten()
    }

    pub fn binary_dir(&self) -> Option<String> {
        None
    }
    /// TODO upstream: no-op.
    pub fn add_to_system_recent_files(&self, _filepath: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn env() -> UnixEnv {
        UnixEnv {
            home: Some("/home/x".to_string()),
            xdg_user_dir_output: vec![("DESKTOP", Some("/home/x/Desktop\n".to_string()))],
            ..Default::default()
        }
    }
    #[test]
    fn user_dir_versions() {
        let mut p = SystemPathsUnix::new(None, None);
        assert_eq!(p.system_dir(402, "4.2"), None);
        assert_eq!(p.user_dir(263, "2.63", &env()).as_deref(), Some("/home/x/.blender/2.63"));
        assert_eq!(
            p.user_dir(402, "4.2", &env()).as_deref(),
            Some("/home/x/.config/blender/4.2")
        );
        let mut e = env();
        e.xdg_config_home = Some("/xdg".to_string());
        assert_eq!(p.user_dir(403, "4.3", &e).as_deref(), Some("/xdg/blender/4.3"));
        let no_home = UnixEnv::default();
        assert_eq!(p.user_dir(404, "4.4", &no_home), None);
    }
    #[test]
    fn special_dir_cache() {
        let mut p = SystemPathsUnix::new(Some("/usr/share".to_string()), None);
        assert_eq!(
            p.user_special_dir(UserSpecialDir::Desktop, &env()).as_deref(),
            Some("/home/x/Desktop")
        );
        assert_eq!(
            p.user_special_dir(UserSpecialDir::Desktop, &env()).as_deref(),
            Some("/home/x/Desktop")
        );
        assert_eq!(p.actions.len(), 1);
        assert_eq!(
            p.user_special_dir(UserSpecialDir::Caches, &env()).as_deref(),
            Some("/home/x/.cache")
        );
        assert_eq!(p.binary_dir(), None);
    }
}

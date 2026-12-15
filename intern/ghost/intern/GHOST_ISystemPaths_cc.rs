//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ISystemPaths.cc`.
//!
//! Singleton lifetime for the platform system-paths object. The concrete
//! Cocoa/Unix/Win32 object is a stand-in tag; creation/disposal are recorded
//! as actions instead of allocating through the OS layer.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ISystemPaths.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 67;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Mirrors `GHOST_TSuccess` (`GHOST_kFailure = 0`, `GHOST_kSuccess = 1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success {
    #[default]
    Failure = 0,
    Success = 1,
}
impl Success {
    pub fn is_success(self) -> bool {
        self == Success::Success
    }
}

/// Which concrete `GHOST_SystemPaths*` the build would instantiate:
/// Win32 on Windows, Cocoa on Apple, Unix everywhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathsBackend {
    Win32,
    Cocoa,
    Unix,
}
impl PathsBackend {
    pub const fn for_build(win32: bool, apple: bool) -> Self {
        if win32 {
            PathsBackend::Win32
        } else if apple {
            PathsBackend::Cocoa
        } else {
            PathsBackend::Unix
        }
    }
}

/// Recorded stand-in for allocation/deletion of the singleton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathsAction {
    Created(PathsBackend),
    Disposed(PathsBackend),
}

/// Model of the `system_paths_` static plus its create/dispose/get trio.
#[derive(Clone, Debug, Default)]
pub struct SystemPathsSingleton {
    current: Option<PathsBackend>,
    pub actions: Vec<PathsAction>,
}
impl SystemPathsSingleton {
    pub fn new() -> Self {
        Self::default()
    }
    /// `create()`: fails when an instance already exists.
    pub fn create(&mut self, backend: PathsBackend) -> Success {
        if self.current.is_some() {
            return Success::Failure;
        }
        self.current = Some(backend);
        self.actions.push(PathsAction::Created(backend));
        Success::Success
    }
    /// `dispose()`: disposing nothing is a failure upstream.
    pub fn dispose(&mut self) -> Success {
        match self.current.take() {
            Some(backend) => {
                self.actions.push(PathsAction::Disposed(backend));
                Success::Success
            }
            None => Success::Failure,
        }
    }
    /// `get()`: lazily creates the singleton on first use.
    pub fn get(&mut self, backend: PathsBackend) -> PathsBackend {
        if self.current.is_none() {
            self.create(backend);
        }
        self.current.expect("created above")
    }
    pub fn peek(&self) -> Option<PathsBackend> {
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_matches_upstream() {
        let mut s = SystemPathsSingleton::new();
        assert_eq!(s.dispose(), Success::Failure);
        assert_eq!(s.get(PathsBackend::Unix), PathsBackend::Unix);
        assert_eq!(s.create(PathsBackend::Cocoa), Success::Failure);
        assert_eq!(s.dispose(), Success::Success);
        assert_eq!(s.peek(), None);
        assert_eq!(PathsBackend::for_build(true, true), PathsBackend::Win32);
        assert_eq!(PathsBackend::for_build(false, true), PathsBackend::Cocoa);
        assert_eq!(PathsBackend::for_build(false, false), PathsBackend::Unix);
    }
}

//! Rust port of upstream Blender file `source/blender/gpu/GPU_compilation_subprocess.hh`.
//! Upstream commit: 7d892b4e. Entry point for the out-of-process shader compilation helper.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_compilation_subprocess.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: actual subprocess entry loop and shader compile requests over IPC omitted";

/// Whether this build could host the helper at all: upstream gates it on
/// the OpenGL backend plus subprocess support. Recorded, not probed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubprocessSupport {
    pub opengl_backend: bool,
    pub subprocess_support: bool,
}
impl SubprocessSupport {
    pub fn entry_point_available(self) -> bool {
        self.opengl_backend && self.subprocess_support
    }
}

/// One recorded request the helper would service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubprocessAction {
    /// Enter the helper loop under this process name (argv identity).
    Run { subprocess_name: String },
    /// Refused because the build lacks the required support.
    Refused { subprocess_name: String },
}

/// CPU stand-in for the helper entry point: validates the name and
/// records the launch instead of taking over the process.
#[derive(Clone, Debug, Default)]
pub struct CompilationSubprocess {
    pub support: Option<SubprocessSupport>,
    pub actions: Vec<SubprocessAction>,
}
impl CompilationSubprocess {
    pub fn new(support: SubprocessSupport) -> Self {
        Self { support: Some(support), actions: Vec::new() }
    }
    /// Mirror of the single upstream entry point. Returns false when the
    /// name is empty or the build cannot host the helper.
    pub fn run(&mut self, subprocess_name: &str) -> bool {
        let ok = !subprocess_name.is_empty()
            && self.support.map(|s| s.entry_point_available()).unwrap_or(false);
        self.actions.push(if ok {
            SubprocessAction::Run { subprocess_name: subprocess_name.to_string() }
        } else {
            SubprocessAction::Refused { subprocess_name: subprocess_name.to_string() }
        });
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gating() {
        let mut sp = CompilationSubprocess::new(SubprocessSupport {
            opengl_backend: true, subprocess_support: false });
        assert!(!sp.run("helper"));
        let mut sp = CompilationSubprocess::new(SubprocessSupport {
            opengl_backend: true, subprocess_support: true });
        assert!(sp.run("helper"));
        assert!(!sp.run(""));
    }
}

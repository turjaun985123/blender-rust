//! Rust counterpart of upstream Blender file
//! `intern/renderdoc_dynload/include/renderdoc_api.hh`.
//!
//! Declaration of the `renderdoc::api::Renderdoc` wrapper class: a
//! lazily-loaded handle to the RenderDoc in-application API with
//! frame-capture entry points. The load state machine and public
//! surface are expressed here over stand-in handle types (the real
//! `RENDERDOC_API_1_6_0` struct comes from the extern
//! `renderdoc_app.h`); the loading logic lives in the counterpart
//! of `renderdoc_api.cc`. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/renderdoc_dynload/include/renderdoc_api.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 48;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Namespace of the wrapper class in the original.
pub const NAMESPACE: &str = "renderdoc::api";

/// API struct version the wrapper holds (`RENDERDOC_API_1_6_0`).
pub const API_STRUCT_VERSION: &str = "RENDERDOC_API_1_6_0";

/// Load state (`State` enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Initial state: hasn't checked whether RenderDoc is findable.
    Uninitialized,
    /// Looked for RenderDoc and couldn't find it: not available on
    /// the platform, or not registered correctly.
    NotFound,
    /// RenderDoc symbols are loaded.
    Loaded,
}

impl State {
    /// Whether a capture call may proceed in this state without
    /// first attempting a load. Only `Loaded` proceeds; the other
    /// states go through `check_loaded` (which loads once from
    /// `Uninitialized` and short-circuits from `NotFound`).
    pub fn capture_ready(&self) -> bool {
        matches!(self, State::Loaded)
    }

    /// Whether entering a capture call should attempt the one-time
    /// load.
    pub fn needs_load_attempt(&self) -> bool {
        matches!(self, State::Uninitialized)
    }
}

/// Stand-in for `RENDERDOC_DevicePointer` (opaque device handle).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DevicePointer(pub usize);

/// Stand-in for `RENDERDOC_WindowHandle` (opaque window handle).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowHandle(pub usize);

/// The null device/window pair RenderDoc accepts for "current"
/// device and window.
pub const NULL_DEVICE: DevicePointer = DevicePointer(0);
/// See [`NULL_DEVICE`].
pub const NULL_WINDOW: WindowHandle = WindowHandle(0);

/// One public method of the wrapper class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Method {
    pub name: &'static str,
    pub return_type: &'static str,
    /// RenderDoc API function it forwards to once loaded.
    pub forwards_to: &'static str,
}

/// Public methods in declaration order.
pub const PUBLIC_METHODS: &[Method] = &[
    Method {
        name: "start_frame_capture",
        return_type: "bool",
        forwards_to: "StartFrameCapture",
    },
    Method {
        name: "end_frame_capture",
        return_type: "void",
        forwards_to: "EndFrameCapture",
    },
    Method {
        name: "set_frame_capture_title",
        return_type: "void",
        forwards_to: "SetCaptureTitle",
    },
];

/// Private helper methods: `check_loaded` (load-once gate) and
/// `load` (platform symbol lookup).
pub const PRIVATE_METHODS: &[&str] = &["check_loaded", "load"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_machine_predicates() {
        assert!(State::Loaded.capture_ready());
        assert!(!State::Uninitialized.capture_ready());
        assert!(!State::NotFound.capture_ready());
        assert!(State::Uninitialized.needs_load_attempt());
        assert!(!State::NotFound.needs_load_attempt());
        assert!(!State::Loaded.needs_load_attempt());
    }

    #[test]
    fn method_table() {
        assert_eq!(PUBLIC_METHODS.len(), 3);
        assert_eq!(PUBLIC_METHODS[0].name, "start_frame_capture");
        assert_eq!(PUBLIC_METHODS[0].return_type, "bool");
        assert_eq!(PRIVATE_METHODS, ["check_loaded", "load"]);
    }
}

//! Rust counterpart of upstream Blender file
//! `intern/renderdoc_dynload/intern/renderdoc_api.cc`.
//!
//! Lazy RenderDoc loading: the first capture call looks for the
//! already-loaded RenderDoc module (`GetModuleHandleA("renderdoc.dll")`
//! on Windows, `dlopen("librenderdoc.so", RTLD_NOW | RTLD_NOLOAD)`
//! elsewhere — note `RTLD_NOLOAD`: RenderDoc must already be injected,
//! it is never loaded from disk here), resolves `RENDERDOC_GetAPI`
//! and requests API version 1.1.2 into the 1.6.0 struct. The attempt
//! happens exactly once; failure is sticky (`NOT_FOUND`). Those OS /
//! external calls are recorded as [`LoadAction`]s over a stand-in
//! loader; the state machine and forwarding logic are expressed in
//! full. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/renderdoc_dynload/intern/renderdoc_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: GetModuleHandleA/dlopen/dlsym and RENDERDOC_GetAPI calls recorded as actions over stand-in loader";

/// Module name looked up on Windows.
pub const WINDOWS_MODULE: &str = "renderdoc.dll";

/// Library name looked up on non-Windows platforms.
pub const POSIX_LIBRARY: &str = "librenderdoc.so";

/// Symbol resolved from the module.
pub const GET_API_SYMBOL: &str = "RENDERDOC_GetAPI";

/// API version requested from `RENDERDOC_GetAPI`
/// (`eRENDERDOC_API_Version_1_1_2`), stored in the 1.6.0 struct.
pub const REQUESTED_API_VERSION: &str = "eRENDERDOC_API_Version_1_1_2";

/// Platform the load path branches on (`#ifdef _WIN32`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Windows,
    Posix,
}

/// Load state, mirroring the header's `State` enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    Uninitialized,
    NotFound,
    Loaded,
}

/// External OS / RenderDoc operations the original performs,
/// recorded instead of executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadAction {
    /// `GetModuleHandleA("renderdoc.dll")` (Windows).
    GetModuleHandle { module: &'static str },
    /// `GetProcAddress(mod, "RENDERDOC_GetAPI")` (Windows).
    GetProcAddress { symbol: &'static str },
    /// `dlopen("librenderdoc.so", RTLD_NOW | RTLD_NOLOAD)` (POSIX).
    DlopenNoLoad { library: &'static str },
    /// `dlsym(mod, "RENDERDOC_GetAPI")` (POSIX).
    Dlsym { symbol: &'static str },
    /// `RENDERDOC_GetAPI(eRENDERDOC_API_Version_1_1_2, &api)`.
    GetApi { version: &'static str },
    /// `renderdoc_api_->StartFrameCapture(device, window)`.
    StartFrameCapture { device: usize, window: usize },
    /// `renderdoc_api_->EndFrameCapture(device, window)`.
    EndFrameCapture { device: usize, window: usize },
    /// `renderdoc_api_->SetCaptureTitle(title)`.
    SetCaptureTitle { title: String },
}

/// Stand-in for the platform module lookup + `RENDERDOC_GetAPI`:
/// reports whether the module is present and whether the API struct
/// was filled in.
pub trait RenderdocLoader {
    /// Whether the RenderDoc module handle was found.
    fn module_present(&mut self, platform: Platform) -> bool;
    /// Whether `RENDERDOC_GetAPI` produced a non-null API pointer.
    fn get_api(&mut self) -> bool;
}

/// Default stand-in loader: RenderDoc not injected (the common
/// case), so loading ends in `NOT_FOUND`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AbsentLoader;

impl RenderdocLoader for AbsentLoader {
    fn module_present(&mut self, _platform: Platform) -> bool {
        false
    }
    fn get_api(&mut self) -> bool {
        false
    }
}

/// Loader stand-in for a process RenderDoc was injected into.
#[derive(Debug, Default, Clone, Copy)]
pub struct PresentLoader;

impl RenderdocLoader for PresentLoader {
    fn module_present(&mut self, _platform: Platform) -> bool {
        true
    }
    fn get_api(&mut self) -> bool {
        true
    }
}

/// The wrapper (`renderdoc::api::Renderdoc`) over a stand-in loader.
#[derive(Debug)]
pub struct Renderdoc<L: RenderdocLoader> {
    state: State,
    /// Whether `renderdoc_api_` is non-null.
    api_present: bool,
    platform: Platform,
    loader: L,
    pub actions: Vec<LoadAction>,
}

impl<L: RenderdocLoader> Renderdoc<L> {
    pub fn new(platform: Platform, loader: L) -> Self {
        Renderdoc {
            state: State::Uninitialized,
            api_present: false,
            platform,
            loader,
            actions: Vec::new(),
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// `start_frame_capture`: false when RenderDoc isn't loaded.
    pub fn start_frame_capture(&mut self, device: usize, window: usize) -> bool {
        if !self.check_loaded() {
            return false;
        }
        self.actions
            .push(LoadAction::StartFrameCapture { device, window });
        true
    }

    /// `end_frame_capture`: no-op when RenderDoc isn't loaded.
    pub fn end_frame_capture(&mut self, device: usize, window: usize) {
        if !self.check_loaded() {
            return;
        }
        self.actions
            .push(LoadAction::EndFrameCapture { device, window });
    }

    /// `set_frame_capture_title`: no-op when RenderDoc isn't loaded.
    pub fn set_frame_capture_title(&mut self, title: &str) {
        if !self.check_loaded() {
            return;
        }
        self.actions.push(LoadAction::SetCaptureTitle {
            title: title.to_string(),
        });
    }

    /// `check_loaded`: load once from `Uninitialized`, sticky
    /// answers afterwards.
    fn check_loaded(&mut self) -> bool {
        match self.state {
            State::Uninitialized => {
                self.load();
                self.api_present
            }
            State::NotFound => false,
            State::Loaded => true,
        }
    }

    /// `load`: platform module lookup, symbol resolution, API
    /// request; final state from whether the API pointer is set.
    fn load(&mut self) {
        match self.platform {
            Platform::Windows => {
                self.actions.push(LoadAction::GetModuleHandle {
                    module: WINDOWS_MODULE,
                });
                if self.loader.module_present(self.platform) {
                    self.actions.push(LoadAction::GetProcAddress {
                        symbol: GET_API_SYMBOL,
                    });
                    self.actions.push(LoadAction::GetApi {
                        version: REQUESTED_API_VERSION,
                    });
                    self.api_present = self.loader.get_api();
                }
            }
            Platform::Posix => {
                self.actions.push(LoadAction::DlopenNoLoad {
                    library: POSIX_LIBRARY,
                });
                if self.loader.module_present(self.platform) {
                    self.actions.push(LoadAction::Dlsym {
                        symbol: GET_API_SYMBOL,
                    });
                    self.actions.push(LoadAction::GetApi {
                        version: REQUESTED_API_VERSION,
                    });
                    self.api_present = self.loader.get_api();
                }
            }
        }
        self.state = if self.api_present {
            State::Loaded
        } else {
            State::NotFound
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_renderdoc_is_sticky_not_found() {
        let mut api = Renderdoc::new(Platform::Posix, AbsentLoader);
        assert_eq!(api.state(), State::Uninitialized);
        assert!(!api.start_frame_capture(0, 0));
        assert_eq!(api.state(), State::NotFound);
        // Second call does not retry the load.
        let actions_after_first = api.actions.len();
        api.end_frame_capture(0, 0);
        api.set_frame_capture_title("frame");
        assert_eq!(api.actions.len(), actions_after_first);
        assert_eq!(
            api.actions,
            vec![LoadAction::DlopenNoLoad {
                library: "librenderdoc.so"
            }]
        );
    }

    #[test]
    fn present_renderdoc_loads_once_and_forwards() {
        let mut api = Renderdoc::new(Platform::Windows, PresentLoader);
        assert!(api.start_frame_capture(1, 2));
        assert_eq!(api.state(), State::Loaded);
        api.set_frame_capture_title("capture");
        api.end_frame_capture(1, 2);
        assert_eq!(
            api.actions,
            vec![
                LoadAction::GetModuleHandle {
                    module: "renderdoc.dll"
                },
                LoadAction::GetProcAddress {
                    symbol: "RENDERDOC_GetAPI"
                },
                LoadAction::GetApi {
                    version: "eRENDERDOC_API_Version_1_1_2"
                },
                LoadAction::StartFrameCapture {
                    device: 1,
                    window: 2
                },
                LoadAction::SetCaptureTitle {
                    title: "capture".to_string()
                },
                LoadAction::EndFrameCapture {
                    device: 1,
                    window: 2
                },
            ]
        );
    }
}

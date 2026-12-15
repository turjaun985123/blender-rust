//! Rust mirror of `extern/renderdoc/include/renderdoc_app.h`
//! (Blender, commit 7d892b4e).
//!
//! RenderDoc in-application API: an application that finds RenderDoc
//! injected into its process asks `RENDERDOC_GetAPI` for a struct of
//! function pointers (`RENDERDOC_API_1_6_0`) to control captures,
//! overlay, keys and the replay UI. This module is declarations
//! only, like the header: enums, constants and FFI function-pointer
//! types. No function is implemented or called here.
//!
//! License: MIT, Copyright (c) 2019-2023 Baldur Karlsson (header);
//! project Copyright (c) 2015-2024 Baldur Karlsson, (c) 2014 Crytek.
//! API documentation: https://renderdoc.org/docs/in_application_api.html
//!
//! The `unsafe extern "C" fn` pointer types are the one place
//! `unsafe` appears: they describe a foreign C ABI (RENDERDOC_CC is
//! `__cdecl` on Windows, the platform default elsewhere, which is
//! what `extern "C"` selects), so calling through them is inherently
//! unsafe. There are no `unsafe` blocks.

use std::ffi::{c_char, c_int, c_void};

pub const ORIGINAL_PATH: &str = "extern/renderdoc/include/renderdoc_app.h";
pub const ORIGINAL_LINES: u32 = 723;
pub const STATUS: &str = "written";

/// GUID/magic identifying shader debug info for a stripped shader,
/// as a struct initializer `{0xeab25520, 0x6670, 0x4865, 0x84, ...}`:
/// (u32, u16, u16, then 8 bytes).
pub const RENDERDOC_SHADER_DEBUG_MAGIC_VALUE_STRUCT: (u32, u16, u16, [u8; 8]) =
    (0xeab2_5520, 0x6670, 0x4865, [0x84, 0x29, 0x6c, 0x08, 0x51, 0x54, 0x00, 0xff]);
/// The same magic as a byte array (x86 endianness).
pub const RENDERDOC_SHADER_DEBUG_MAGIC_VALUE_BYTEARRAY: [u8; 16] = [
    0x20, 0x55, 0xb2, 0xea, 0x70, 0x66, 0x65, 0x48, 0x84, 0x29, 0x6c, 0x08, 0x51, 0x54, 0x00,
    0xff,
];
/// Truncated magic for when only a `u64` is available (Vulkan tags).
pub const RENDERDOC_SHADER_DEBUG_MAGIC_VALUE_TRUNCATED: u64 = 0x4865_6670_eab2_5520;

/// Capture options (`RENDERDOC_CaptureOption`). Values are set with
/// `SetCaptureOptionU32`/`F32`; most are boolean 1/0.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderdocCaptureOption {
    AllowVSync = 0,
    AllowFullscreen = 1,
    ApiValidation = 2,
    CaptureCallstacks = 3,
    CaptureCallstacksOnlyDraws = 4,
    DelayForDebugger = 5,
    VerifyBufferAccess = 6,
    HookIntoChildren = 7,
    RefAllResources = 8,
    /// Deprecated since RenderDoc 1.1; setting/getting is ignored.
    SaveAllInitials = 9,
    CaptureAllCmdLists = 10,
    DebugOutputMute = 11,
    AllowUnsupportedVendorExtensions = 12,
}

/// Deprecated alias of `ApiValidation`.
pub const E_RENDERDOC_OPTION_DEBUG_DEVICE_MODE: RenderdocCaptureOption =
    RenderdocCaptureOption::ApiValidation;
/// Alias of `CaptureCallstacksOnlyDraws`.
pub const E_RENDERDOC_OPTION_CAPTURE_CALLSTACKS_ONLY_ACTIONS: RenderdocCaptureOption =
    RenderdocCaptureOption::CaptureCallstacksOnlyDraws;
/// Old name of `VerifyBufferAccess`.
pub const E_RENDERDOC_OPTION_VERIFY_MAP_WRITES: RenderdocCaptureOption =
    RenderdocCaptureOption::VerifyBufferAccess;

pub type PRenderdocSetCaptureOptionU32 =
    unsafe extern "C" fn(opt: RenderdocCaptureOption, val: u32) -> c_int;
pub type PRenderdocSetCaptureOptionF32 =
    unsafe extern "C" fn(opt: RenderdocCaptureOption, val: f32) -> c_int;
pub type PRenderdocGetCaptureOptionU32 = unsafe extern "C" fn(opt: RenderdocCaptureOption) -> u32;
pub type PRenderdocGetCaptureOptionF32 = unsafe extern "C" fn(opt: RenderdocCaptureOption) -> f32;

/// Keys usable as focus-toggle / capture keys (`RENDERDOC_InputButton`).
/// Printable keys use their ASCII codes; the rest follow from 0x100.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderdocInputButton {
    Key0 = 0x30,
    Key1 = 0x31,
    Key2 = 0x32,
    Key3 = 0x33,
    Key4 = 0x34,
    Key5 = 0x35,
    Key6 = 0x36,
    Key7 = 0x37,
    Key8 = 0x38,
    Key9 = 0x39,
    KeyA = 0x41,
    KeyB = 0x42,
    KeyC = 0x43,
    KeyD = 0x44,
    KeyE = 0x45,
    KeyF = 0x46,
    KeyG = 0x47,
    KeyH = 0x48,
    KeyI = 0x49,
    KeyJ = 0x4a,
    KeyK = 0x4b,
    KeyL = 0x4c,
    KeyM = 0x4d,
    KeyN = 0x4e,
    KeyO = 0x4f,
    KeyP = 0x50,
    KeyQ = 0x51,
    KeyR = 0x52,
    KeyS = 0x53,
    KeyT = 0x54,
    KeyU = 0x55,
    KeyV = 0x56,
    KeyW = 0x57,
    KeyX = 0x58,
    KeyY = 0x59,
    KeyZ = 0x5a,
    KeyNonPrintable = 0x100,
    KeyDivide,
    KeyMultiply,
    KeySubtract,
    KeyPlus,
    KeyF1,
    KeyF2,
    KeyF3,
    KeyF4,
    KeyF5,
    KeyF6,
    KeyF7,
    KeyF8,
    KeyF9,
    KeyF10,
    KeyF11,
    KeyF12,
    KeyHome,
    KeyEnd,
    KeyInsert,
    KeyDelete,
    KeyPageUp,
    KeyPageDn,
    KeyBackspace,
    KeyTab,
    KeyPrtScrn,
    KeyPause,
    KeyMax,
}

pub type PRenderdocSetFocusToggleKeys =
    unsafe extern "C" fn(keys: *mut RenderdocInputButton, num: c_int);
pub type PRenderdocSetCaptureKeys =
    unsafe extern "C" fn(keys: *mut RenderdocInputButton, num: c_int);

/// Overlay bits (`RENDERDOC_OverlayBits`), combined as a bitmask.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderdocOverlayBits {
    Enabled = 0x1,
    FrameRate = 0x2,
    FrameNumber = 0x4,
    CaptureList = 0x8,
    Default = 0x1 | 0x2 | 0x4 | 0x8,
    /// `~0U` in C, i.e. all bits set.
    All = -1,
    None = 0,
}

pub type PRenderdocGetOverlayBits = unsafe extern "C" fn() -> u32;
pub type PRenderdocMaskOverlayBits = unsafe extern "C" fn(and: u32, or: u32);
pub type PRenderdocRemoveHooks = unsafe extern "C" fn();
/// Alias of `PRenderdocRemoveHooks`.
pub type PRenderdocShutdown = PRenderdocRemoveHooks;
pub type PRenderdocUnloadCrashHandler = unsafe extern "C" fn();
pub type PRenderdocSetCaptureFilePathTemplate = unsafe extern "C" fn(pathtemplate: *const c_char);
pub type PRenderdocGetCaptureFilePathTemplate = unsafe extern "C" fn() -> *const c_char;
/// Deprecated aliases of the capture-file-path-template functions.
pub type PRenderdocSetLogFilePathTemplate = PRenderdocSetCaptureFilePathTemplate;
pub type PRenderdocGetLogFilePathTemplate = PRenderdocGetCaptureFilePathTemplate;
pub type PRenderdocGetNumCaptures = unsafe extern "C" fn() -> u32;
pub type PRenderdocGetCapture = unsafe extern "C" fn(
    idx: u32,
    filename: *mut c_char,
    pathlength: *mut u32,
    timestamp: *mut u64,
) -> u32;
pub type PRenderdocSetCaptureFileComments =
    unsafe extern "C" fn(file_path: *const c_char, comments: *const c_char);
pub type PRenderdocIsTargetControlConnected = unsafe extern "C" fn() -> u32;
/// Pre-1.1.1 name of `PRenderdocIsTargetControlConnected`.
pub type PRenderdocIsRemoteAccessConnected = PRenderdocIsTargetControlConnected;
pub type PRenderdocLaunchReplayUi =
    unsafe extern "C" fn(connect_target_control: u32, cmdline: *const c_char) -> u32;
pub type PRenderdocGetApiVersion =
    unsafe extern "C" fn(major: *mut c_int, minor: *mut c_int, patch: *mut c_int);
pub type PRenderdocShowReplayUi = unsafe extern "C" fn() -> u32;

/// Opaque graphics-device pointer / window handle (`void *` in C).
pub type RenderdocDevicePointer = *mut c_void;
pub type RenderdocWindowHandle = *mut c_void;

pub type PRenderdocSetActiveWindow =
    unsafe extern "C" fn(device: RenderdocDevicePointer, wnd_handle: RenderdocWindowHandle);
pub type PRenderdocTriggerCapture = unsafe extern "C" fn();
pub type PRenderdocTriggerMultiFrameCapture = unsafe extern "C" fn(num_frames: u32);
pub type PRenderdocStartFrameCapture =
    unsafe extern "C" fn(device: RenderdocDevicePointer, wnd_handle: RenderdocWindowHandle);
pub type PRenderdocIsFrameCapturing = unsafe extern "C" fn() -> u32;
pub type PRenderdocEndFrameCapture =
    unsafe extern "C" fn(device: RenderdocDevicePointer, wnd_handle: RenderdocWindowHandle) -> u32;
pub type PRenderdocDiscardFrameCapture =
    unsafe extern "C" fn(device: RenderdocDevicePointer, wnd_handle: RenderdocWindowHandle) -> u32;
pub type PRenderdocSetCaptureTitle = unsafe extern "C" fn(title: *const c_char);

/// API versions (`RENDERDOC_Version`), encoded `major*10000 + minor*100 + patch`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RenderdocVersion {
    ApiVersion100 = 10000,
    ApiVersion101 = 10001,
    ApiVersion102 = 10002,
    ApiVersion110 = 10100,
    ApiVersion111 = 10101,
    ApiVersion112 = 10102,
    ApiVersion120 = 10200,
    ApiVersion130 = 10300,
    ApiVersion140 = 10400,
    ApiVersion141 = 10401,
    ApiVersion142 = 10402,
    ApiVersion150 = 10500,
    ApiVersion160 = 10600,
}

/// The API struct filled in by `RENDERDOC_GetAPI`. Field order is
/// the C layout and must not change; new functions are only ever
/// appended. Where C has a union of an old and a new name for one
/// slot, the field carries the new name and an accessor method
/// exposes the old one.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RenderdocApi160 {
    pub get_api_version: Option<PRenderdocGetApiVersion>,
    pub set_capture_option_u32: Option<PRenderdocSetCaptureOptionU32>,
    pub set_capture_option_f32: Option<PRenderdocSetCaptureOptionF32>,
    pub get_capture_option_u32: Option<PRenderdocGetCaptureOptionU32>,
    pub get_capture_option_f32: Option<PRenderdocGetCaptureOptionF32>,
    pub set_focus_toggle_keys: Option<PRenderdocSetFocusToggleKeys>,
    pub set_capture_keys: Option<PRenderdocSetCaptureKeys>,
    pub get_overlay_bits: Option<PRenderdocGetOverlayBits>,
    pub mask_overlay_bits: Option<PRenderdocMaskOverlayBits>,
    /// Union slot: `Shutdown` / `RemoveHooks`.
    pub shutdown: Option<PRenderdocShutdown>,
    pub unload_crash_handler: Option<PRenderdocUnloadCrashHandler>,
    /// Union slot: `SetLogFilePathTemplate` / `SetCaptureFilePathTemplate`.
    pub set_capture_file_path_template: Option<PRenderdocSetCaptureFilePathTemplate>,
    /// Union slot: `GetLogFilePathTemplate` / `GetCaptureFilePathTemplate`.
    pub get_capture_file_path_template: Option<PRenderdocGetCaptureFilePathTemplate>,
    pub get_num_captures: Option<PRenderdocGetNumCaptures>,
    pub get_capture: Option<PRenderdocGetCapture>,
    pub trigger_capture: Option<PRenderdocTriggerCapture>,
    /// Union slot: `IsRemoteAccessConnected` / `IsTargetControlConnected`.
    pub is_target_control_connected: Option<PRenderdocIsTargetControlConnected>,
    pub launch_replay_ui: Option<PRenderdocLaunchReplayUi>,
    pub set_active_window: Option<PRenderdocSetActiveWindow>,
    pub start_frame_capture: Option<PRenderdocStartFrameCapture>,
    pub is_frame_capturing: Option<PRenderdocIsFrameCapturing>,
    pub end_frame_capture: Option<PRenderdocEndFrameCapture>,
    pub trigger_multi_frame_capture: Option<PRenderdocTriggerMultiFrameCapture>,
    pub set_capture_file_comments: Option<PRenderdocSetCaptureFileComments>,
    pub discard_frame_capture: Option<PRenderdocDiscardFrameCapture>,
    pub show_replay_ui: Option<PRenderdocShowReplayUi>,
    pub set_capture_title: Option<PRenderdocSetCaptureTitle>,
}

impl RenderdocApi160 {
    /// Old name of the `shutdown` slot.
    pub fn remove_hooks(&self) -> Option<PRenderdocRemoveHooks> {
        self.shutdown
    }
    /// Old name of the `set_capture_file_path_template` slot.
    pub fn set_log_file_path_template(&self) -> Option<PRenderdocSetLogFilePathTemplate> {
        self.set_capture_file_path_template
    }
    /// Old name of the `get_capture_file_path_template` slot.
    pub fn get_log_file_path_template(&self) -> Option<PRenderdocGetLogFilePathTemplate> {
        self.get_capture_file_path_template
    }
    /// Old name of the `is_target_control_connected` slot.
    pub fn is_remote_access_connected(&self) -> Option<PRenderdocIsRemoteAccessConnected> {
        self.is_target_control_connected
    }
}

/// Every older API version is the same struct layout in the header.
pub type RenderdocApi100 = RenderdocApi160;
pub type RenderdocApi101 = RenderdocApi160;
pub type RenderdocApi102 = RenderdocApi160;
pub type RenderdocApi110 = RenderdocApi160;
pub type RenderdocApi111 = RenderdocApi160;
pub type RenderdocApi112 = RenderdocApi160;
pub type RenderdocApi120 = RenderdocApi160;
pub type RenderdocApi130 = RenderdocApi160;
pub type RenderdocApi140 = RenderdocApi160;
pub type RenderdocApi141 = RenderdocApi160;
pub type RenderdocApi142 = RenderdocApi160;
pub type RenderdocApi150 = RenderdocApi160;

/// `RENDERDOC_GetAPI`: fills `out_api_pointers` with a pointer to
/// the requested version's struct; returns 1 on success. The
/// exported symbol has this same name.
pub type PRenderdocGetApi =
    unsafe extern "C" fn(version: RenderdocVersion, out_api_pointers: *mut *mut c_void) -> c_int;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_option_values() {
        assert_eq!(RenderdocCaptureOption::AllowVSync as i32, 0);
        assert_eq!(RenderdocCaptureOption::ApiValidation as i32, 2);
        assert_eq!(E_RENDERDOC_OPTION_DEBUG_DEVICE_MODE as i32, 2);
        assert_eq!(RenderdocCaptureOption::VerifyBufferAccess as i32, 6);
        assert_eq!(E_RENDERDOC_OPTION_VERIFY_MAP_WRITES as i32, 6);
        assert_eq!(RenderdocCaptureOption::AllowUnsupportedVendorExtensions as i32, 12);
    }

    #[test]
    fn input_button_values() {
        assert_eq!(RenderdocInputButton::Key0 as i32, 0x30);
        assert_eq!(RenderdocInputButton::Key9 as i32, 0x39);
        assert_eq!(RenderdocInputButton::KeyA as i32, 0x41);
        assert_eq!(RenderdocInputButton::KeyZ as i32, 0x5a);
        assert_eq!(RenderdocInputButton::KeyNonPrintable as i32, 0x100);
        assert_eq!(RenderdocInputButton::KeyDivide as i32, 0x101);
        assert_eq!(RenderdocInputButton::KeyF1 as i32, 0x105);
        assert_eq!(RenderdocInputButton::KeyF12 as i32, 0x110);
        assert_eq!(RenderdocInputButton::KeyPause as i32, 0x11a);
        assert_eq!(RenderdocInputButton::KeyMax as i32, 0x11b);
    }

    #[test]
    fn overlay_and_version_values() {
        assert_eq!(RenderdocOverlayBits::Default as i32, 0xf);
        assert_eq!(RenderdocOverlayBits::All as i32, -1);
        assert_eq!(RenderdocOverlayBits::None as i32, 0);
        assert_eq!(RenderdocVersion::ApiVersion100 as i32, 10000);
        assert_eq!(RenderdocVersion::ApiVersion160 as i32, 10600);
    }

    #[test]
    fn shader_debug_magic() {
        assert_eq!(RENDERDOC_SHADER_DEBUG_MAGIC_VALUE_TRUNCATED, 0x4865_6670_eab2_5520);
        assert_eq!(RENDERDOC_SHADER_DEBUG_MAGIC_VALUE_BYTEARRAY[0], 0x20);
        assert_eq!(RENDERDOC_SHADER_DEBUG_MAGIC_VALUE_STRUCT.0, 0xeab2_5520);
        // 27 function-pointer slots, pointer-sized each.
        assert_eq!(
            std::mem::size_of::<RenderdocApi160>(),
            27 * std::mem::size_of::<usize>()
        );
    }
}

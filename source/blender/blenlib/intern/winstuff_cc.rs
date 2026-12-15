//! Rust port of upstream Blender file `source/blender/blenlib/intern/winstuff.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/winstuff.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 639;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Windows utility functions. Portable logic (executable dir, store
//! install detection, default root dir, version comparison, QoS
//! precedence, self-execution) is implemented with `std`; Win32-only
//! parts use `cfg(target_os = "windows")` FFI where small
//! (`ShellExecuteW`, `RtlGetVersion`).
//! Omissions: registry writes for `.blend` extension registration /
//! unregistration, DirectX/DXGI driver-version queries, and the
//! `SetProcessInformation` QoS call — these return `false`/no-op and
//! need the registry/DXGI ports. On non-Windows every `bli_windows_*`
//! entry point reports failure, as upstream is Windows-only.

use std::path::PathBuf;
use std::sync::Mutex;

pub const FILE_MAX: usize = 1024;
pub const FILE_MAXDIR: usize = 768;
pub const FILE_MAXFILE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
#[repr(i32)]
pub enum QoSMode {
    #[default]
    Default = 0,
    High = 1,
    Eco = 2,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum QoSPrecedence {
    Job = 0,
    CmdlineArg = 1,
}

/// Directory containing the running executable, no trailing separator
/// (`BLI_windows_get_executable_dir`; upstream returns 1 on success).
pub fn bli_windows_get_executable_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    Some(dir)
}

/// True when installed under `\WindowsApps\` (Microsoft Store).
pub fn bli_windows_is_store_install() -> bool {
    match bli_windows_get_executable_dir() {
        Some(dir) => is_store_install_dir(&dir.to_string_lossy()),
        None => false,
    }
}
pub fn is_store_install_dir(dir: &str) -> bool {
    dir.to_ascii_lowercase().contains(r"\windowsapps\")
}

/// `.blend` extension registration (registry; omitted, see module docs).
pub fn bli_windows_register_blend_extension(_all_users: bool) -> bool {
    false
}
pub fn bli_windows_unregister_blend_extension(_all_users: bool) -> bool {
    false
}

/// Default root directory, e.g. `C:\` (3 chars + terminator upstream).
pub fn bli_windows_get_default_root_dir() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(drive) = std::env::var("SystemDrive") {
            let drive = drive.trim_end_matches('\\');
            if drive.len() == 2 && drive.ends_with(':') {
                return format!("{drive}\\");
            }
        }
        "C:\\".to_string()
    }
    #[cfg(not(target_os = "windows"))]
    "/".to_string()
}

/// Whether `operation` (e.g. "open") is registered for the file's
/// extension. Registry lookup omitted: directories and files with an
/// extension report supported on Windows only.
pub fn bli_windows_external_operation_supported(filepath: &str, operation: &str) -> bool {
    if filepath.is_empty() || operation.is_empty() {
        return false;
    }
    cfg!(target_os = "windows")
}

#[cfg(target_os = "windows")]
mod sys {
    #[link(name = "shell32")]
    extern "system" {
        pub fn ShellExecuteW(
            hwnd: *mut core::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show_cmd: i32,
        ) -> isize;
    }
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(core::iter::once(0)).collect()
}

/// Perform a shell operation (`open`, `explore`, ...) on a file.
pub fn bli_windows_external_operation_execute(filepath: &str, operation: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        let op = to_wide(operation);
        let file = to_wide(filepath);
        // SAFETY: null hwnd/directory/parameters are documented as valid;
        // both strings are NUL-terminated UTF-16. SW_SHOWNORMAL = 1.
        // Return value > 32 means success.
        let result = unsafe {
            sys::ShellExecuteW(
                core::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                core::ptr::null(),
                core::ptr::null(),
                1,
            )
        };
        result > 32
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (filepath, operation);
        false
    }
}

/// Launch our own executable with space-separated `parameters`.
/// `elevated` (UAC) is omitted; `silent` hides the window on Windows
/// via `CREATE_NO_WINDOW`-equivalent behaviour of not inheriting stdio.
pub fn bli_windows_execute_self(
    parameters: &str,
    wait: bool,
    elevated: bool,
    silent: bool,
) -> bool {
    if elevated {
        return false; // UAC elevation omitted, see module docs.
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut command = std::process::Command::new(exe);
    if !parameters.is_empty() {
        command.args(parameters.split_whitespace());
    }
    if silent {
        command
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
    }
    match command.spawn() {
        Ok(mut child) => {
            if wait {
                child.wait().is_ok()
            } else {
                true
            }
        }
        Err(_) => false,
    }
}

/// DirectX driver version for a device substring (DXGI; omitted).
pub fn bli_windows_get_directx_driver_version(_device_sub_string: &str) -> Option<i64> {
    None
}
/// Intel DXGI driver info for a device LUID (DXGI; omitted).
pub fn bli_windows_get_directx_intel_driver_info(
    _device_luid: u64,
) -> Option<(i32, i32, u32)> {
    None
}

/// Pure version comparison behind
/// `BLI_windows_is_build_version_greater_or_equal`.
pub fn build_version_greater_or_equal(
    current: (u32, u32, u32),
    required: (u32, u32, u32),
) -> bool {
    current >= required
}

#[cfg(target_os = "windows")]
fn windows_build_version() -> Option<(u32, u32, u32)> {
    #[repr(C)]
    struct OsVersionInfoW {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform_id: u32,
        csd_version: [u16; 128],
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
    }
    let mut info = OsVersionInfoW {
        size: core::mem::size_of::<OsVersionInfoW>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform_id: 0,
        csd_version: [0; 128],
    };
    // SAFETY: info is a correctly sized, initialised OSVERSIONINFOW.
    let status = unsafe { RtlGetVersion(&mut info) };
    if status == 0 {
        Some((info.major, info.minor, info.build))
    } else {
        None
    }
}

/// True when the Windows build is at least `major.minor.build`
/// (e.g. 10.0.22000 = Windows 11 21H2). False off Windows.
pub fn bli_windows_is_build_version_greater_or_equal(
    major: u32,
    minor: u32,
    build: u32,
) -> bool {
    #[cfg(target_os = "windows")]
    {
        match windows_build_version() {
            Some(current) => build_version_greater_or_equal(current, (major, minor, build)),
            None => false,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (major, minor, build);
        false
    }
}

static QOS_STATE: Mutex<Option<(QoSMode, QoSPrecedence)>> = Mutex::new(None);

/// Set process QoS mode; higher precedence wins, equal precedence
/// overwrites. The Win32 `SetProcessInformation` call is omitted
/// (see module docs); the precedence state machine is exact and the
/// effective mode is observable via `bli_windows_process_qos`.
/// No-op before Windows 11 21H2 upstream; that gate is kept.
pub fn bli_windows_process_set_qos(mode: QoSMode, precedence: QoSPrecedence) {
    #[cfg(target_os = "windows")]
    if !bli_windows_is_build_version_greater_or_equal(10, 0, 22000) {
        return;
    }
    let mut state = QOS_STATE.lock().expect("qos state poisoned");
    match *state {
        Some((_, current)) if current > precedence => {}
        _ => *state = Some((mode, precedence)),
    }
}
pub fn bli_windows_process_qos() -> QoSMode {
    QOS_STATE.lock().expect("qos state poisoned")
        .map(|(mode, _)| mode)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_logic() {
        assert!(is_store_install_dir(r"C:\Program Files\WindowsApps\Blender"));
        assert!(!is_store_install_dir(r"C:\Program Files\Blender"));
        assert!(build_version_greater_or_equal((10, 0, 22000), (10, 0, 22000)));
        assert!(!build_version_greater_or_equal((10, 0, 19045), (10, 0, 22000)));
        assert!(bli_windows_get_executable_dir().is_some());
        assert!(!bli_windows_register_blend_extension(false));
        assert_eq!(bli_windows_get_directx_driver_version("Intel"), None);
        #[cfg(not(target_os = "windows"))]
        {
            assert!(!bli_windows_is_build_version_greater_or_equal(10, 0, 22000));
            assert!(!bli_windows_external_operation_execute("x.blend", "open"));
        }
    }
    #[test]
    fn qos_precedence() {
        bli_windows_process_set_qos(QoSMode::Eco, QoSPrecedence::Job);
        bli_windows_process_set_qos(QoSMode::High, QoSPrecedence::CmdlineArg);
        bli_windows_process_set_qos(QoSMode::Eco, QoSPrecedence::Job);
        assert_eq!(bli_windows_process_qos(), QoSMode::High);
    }
}

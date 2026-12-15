//! Rust port of upstream Blender file `source/blender/blenlib/intern/system_win32.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/system_win32.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 707;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Windows crash reporting: exception description/record formatting,
//! stack/module/thread traces, symbol loading, OS info, and the crash
//! dialog (restart / report bug / view log / close).
//!
//! Omissions: all Win32/DbgHelp calls (StackWalk64, SymFromAddr,
//! Toolhelp snapshots, TaskDialogIndirect, ShellExecuteW, GetVersionEx)
//! have no std equivalent; the formatting, code tables, URL building and
//! dialog decision logic are ported as pure functions over plain data
//! that a platform layer would fill from those APIs.

use std::fmt::Write as _;

/// `EXCEPTION_*` codes used upstream.
pub mod exception_code {
    pub const EXCEPTION_ACCESS_VIOLATION: u32 = 0xC000_0005;
    pub const EXCEPTION_ARRAY_BOUNDS_EXCEEDED: u32 = 0xC000_008C;
    pub const EXCEPTION_BREAKPOINT: u32 = 0x8000_0003;
    pub const EXCEPTION_DATATYPE_MISALIGNMENT: u32 = 0x8000_0002;
    pub const EXCEPTION_FLT_DENORMAL_OPERAND: u32 = 0xC000_008D;
    pub const EXCEPTION_FLT_DIVIDE_BY_ZERO: u32 = 0xC000_008E;
    pub const EXCEPTION_FLT_INEXACT_RESULT: u32 = 0xC000_008F;
    pub const EXCEPTION_FLT_INVALID_OPERATION: u32 = 0xC000_0090;
    pub const EXCEPTION_FLT_OVERFLOW: u32 = 0xC000_0091;
    pub const EXCEPTION_FLT_STACK_CHECK: u32 = 0xC000_0092;
    pub const EXCEPTION_FLT_UNDERFLOW: u32 = 0xC000_0093;
    pub const EXCEPTION_ILLEGAL_INSTRUCTION: u32 = 0xC000_001D;
    pub const EXCEPTION_IN_PAGE_ERROR: u32 = 0xC000_0006;
    pub const EXCEPTION_INT_DIVIDE_BY_ZERO: u32 = 0xC000_0094;
    pub const EXCEPTION_INT_OVERFLOW: u32 = 0xC000_0095;
    pub const EXCEPTION_INVALID_DISPOSITION: u32 = 0xC000_0026;
    pub const EXCEPTION_NONCONTINUABLE_EXCEPTION: u32 = 0xC000_0025;
    pub const EXCEPTION_PRIV_INSTRUCTION: u32 = 0xC000_0096;
    pub const EXCEPTION_SINGLE_STEP: u32 = 0x8000_0004;
    pub const EXCEPTION_STACK_OVERFLOW: u32 = 0xC000_00FD;
    /// MSVC runtime uncaught C++ exception (no named define upstream).
    pub const MSVC_CPP_EXCEPTION: u32 = 0xE06D_7363;
}

pub fn windows_get_exception_description(code: u32) -> &'static str {
    use exception_code::*;
    match code {
        EXCEPTION_ACCESS_VIOLATION => "EXCEPTION_ACCESS_VIOLATION",
        EXCEPTION_ARRAY_BOUNDS_EXCEEDED => "EXCEPTION_ARRAY_BOUNDS_EXCEEDED",
        EXCEPTION_BREAKPOINT => "EXCEPTION_BREAKPOINT",
        EXCEPTION_DATATYPE_MISALIGNMENT => "EXCEPTION_DATATYPE_MISALIGNMENT",
        EXCEPTION_FLT_DENORMAL_OPERAND => "EXCEPTION_FLT_DENORMAL_OPERAND",
        EXCEPTION_FLT_DIVIDE_BY_ZERO => "EXCEPTION_FLT_DIVIDE_BY_ZERO",
        EXCEPTION_FLT_INEXACT_RESULT => "EXCEPTION_FLT_INEXACT_RESULT",
        EXCEPTION_FLT_INVALID_OPERATION => "EXCEPTION_FLT_INVALID_OPERATION",
        EXCEPTION_FLT_OVERFLOW => "EXCEPTION_FLT_OVERFLOW",
        EXCEPTION_FLT_STACK_CHECK => "EXCEPTION_FLT_STACK_CHECK",
        EXCEPTION_FLT_UNDERFLOW => "EXCEPTION_FLT_UNDERFLOW",
        EXCEPTION_ILLEGAL_INSTRUCTION => "EXCEPTION_ILLEGAL_INSTRUCTION",
        EXCEPTION_IN_PAGE_ERROR => "EXCEPTION_IN_PAGE_ERROR",
        EXCEPTION_INT_DIVIDE_BY_ZERO => "EXCEPTION_INT_DIVIDE_BY_ZERO",
        EXCEPTION_INT_OVERFLOW => "EXCEPTION_INT_OVERFLOW",
        EXCEPTION_INVALID_DISPOSITION => "EXCEPTION_INVALID_DISPOSITION",
        EXCEPTION_NONCONTINUABLE_EXCEPTION => "EXCEPTION_NONCONTINUABLE_EXCEPTION",
        EXCEPTION_PRIV_INSTRUCTION => "EXCEPTION_PRIV_INSTRUCTION",
        EXCEPTION_SINGLE_STEP => "EXCEPTION_SINGLE_STEP",
        EXCEPTION_STACK_OVERFLOW => "EXCEPTION_STACK_OVERFLOW",
        MSVC_CPP_EXCEPTION => "Microsoft C++ Exception",
        _ => "UNKNOWN EXCEPTION",
    }
}

/// Plain-data mirror of `EXCEPTION_RECORD` (+ resolved module name).
#[derive(Clone, Debug, Default)]
pub struct ExceptionRecord {
    pub code: u32,
    pub address: usize,
    pub module: String,
    pub flags: u32,
    pub parameters: Vec<usize>,
    pub nested: Option<Box<ExceptionRecord>>,
}

pub fn format_exception_record(record: &ExceptionRecord) -> String {
    let mut out = String::from("Exception Record:\n\n");
    let _ = writeln!(
        out,
        "ExceptionCode         : {} (0x{:08x})",
        windows_get_exception_description(record.code),
        record.code
    );
    let _ = writeln!(out, "Exception Address     : 0x{:p}", record.address as *const ());
    let _ = writeln!(out, "Exception Module      : {}", record.module);
    let _ = writeln!(out, "Exception Flags       : 0x{:08x}", record.flags);
    let _ = writeln!(out, "Exception Parameters  : 0x{:x}", record.parameters.len());
    if record.code == exception_code::EXCEPTION_ACCESS_VIOLATION && record.parameters.len() == 2 {
        let action = match record.parameters[0] {
            0 => "read",
            1 => "write",
            8 => "execute",
            _ => "unknown",
        };
        let _ = writeln!(
            out,
            "\tParameters[0] (action)  : 0x{:p} ({action})",
            record.parameters[0] as *const ()
        );
        let _ = writeln!(
            out,
            "\tParameters[1] (address) : 0x{:p}",
            record.parameters[1] as *const ()
        );
    } else {
        for (idx, param) in record.parameters.iter().enumerate() {
            let _ = writeln!(out, "\tParameters[{idx}] : 0x{:p}", *param as *const ());
        }
    }
    if let Some(nested) = &record.nested {
        out.push_str("Nested ");
        out.push_str(&format_exception_record(nested));
    }
    out.push_str("\n\n");
    out
}

/// One stack frame as resolved by DbgHelp upstream.
#[derive(Clone, Debug)]
pub struct StackFrameInfo {
    pub module: String,
    pub address: usize,
    pub symbol: Option<String>,
    pub file_line: Option<(String, u32)>,
}
pub fn format_stack_trace(frames: &[StackFrameInfo]) -> String {
    let mut out = String::from("Stack trace:\n");
    for frame in frames {
        match &frame.symbol {
            Some(symbol) => {
                let _ = write!(out, "{:<20}:0x{:p}  {}", frame.module, frame.address as *const (), symbol);
                if let Some((file, line)) = &frame.file_line {
                    let _ = write!(out, " {file}:{line}");
                }
                out.push('\n');
            }
            None => {
                let _ = writeln!(
                    out,
                    "{:<20}:0x{:p}  Symbols not available",
                    frame.module, frame.address as *const ()
                );
                break; // upstream stops the trace when symbols are missing
            }
        }
    }
    out.push_str("\n\n");
    out
}

/// Loaded-module line data (Toolhelp + SymGetModuleInfo64 upstream).
#[derive(Clone, Debug)]
pub struct ModuleInfo {
    pub base: usize,
    pub version: String,
    pub name: String,
    pub pdb_name: Option<String>,
    pub pdb_unmatched: bool,
}
pub fn format_modules(modules: &[ModuleInfo]) -> String {
    let mut out = String::from("Loaded Modules :\n");
    for m in modules {
        match &m.pdb_name {
            Some(pdb) => {
                let _ = writeln!(
                    out,
                    "0x{:p} {:<20} {} {} {}",
                    m.base as *const (),
                    m.version,
                    m.name,
                    pdb,
                    if m.pdb_unmatched { "[unmatched]" } else { "" }
                );
            }
            None => {
                let _ = writeln!(out, "0x{:p} {:<20} {}", m.base as *const (), m.version, m.name);
            }
        }
    }
    out
}

/// `VS_FIXEDFILEINFO` version formatting (signature 0xFEEF04BD upstream).
pub fn format_module_version(file_version_ms: u32, file_version_ls: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        (file_version_ms >> 16) & 0xffff,
        file_version_ms & 0xffff,
        (file_version_ls >> 16) & 0xffff,
        file_version_ls & 0xffff
    )
}

/// Short exception message printed to stderr upstream.
pub fn format_exception_message(record: &ExceptionRecord, thread_id: u32) -> String {
    format!(
        "Error   : {}\nAddress : 0x{:p}\nModule  : {}\nThread  : {:08x}\n",
        windows_get_exception_description(record.code),
        record.address as *const (),
        record.module,
        thread_id
    )
}

/// OS info string for the bug-report URL. Note upstream duplicates the
/// major version (`Windows-<major>-<major>.<minor>.<build>-SP<sp>`);
/// preserved for URL compatibility.
pub fn format_os_info(
    major: u32,
    minor: u32,
    build: u32,
    service_pack_major: u16,
    processor_architecture: u16,
) -> String {
    let architecture = match processor_architecture {
        9 => "64 Bits",       // PROCESSOR_ARCHITECTURE_AMD64
        0 => "32 Bits",       // PROCESSOR_ARCHITECTURE_INTEL
        5 => "ARM Architecture",
        12 => "ARM64 Architecture",
        13 => "ARM32 on Windows 64-bit",
        14 => "IA32 on Windows 64-bit",
        _ => "Unknown Architecture",
    };
    format!("Windows-{major}-{major}.{minor}.{build}-SP{service_pack_major} {architecture}")
}

/// Percent-encode for the bug-report URL (upstream `url_encode`).
pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

pub fn bug_report_url(os_info: &str, gpu_name: &str, build_version: &str) -> String {
    format!(
        "https://redirect.blender.org/?type=bug_report&project=blender&os={}&gpu={}&broken_version={}&utm_content=crash_dialog",
        url_encode(os_info),
        url_encode(gpu_name),
        url_encode(build_version)
    )
}

/// Crash dialog buttons (TaskDialog ids upstream: IDRETRY/IDOK/IDHELP/IDCLOSE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrashDialogButton {
    Restart,
    ReportBug,
    ViewCrashLog,
    Close,
}
pub const CRASH_DIALOG_BUTTONS: [(CrashDialogButton, &str); 4] = [
    (CrashDialogButton::Restart, "Restart"),
    (CrashDialogButton::ReportBug, "Report a Bug"),
    (CrashDialogButton::ViewCrashLog, "View Crash Log"),
    (CrashDialogButton::Close, "Close"),
];
pub const CRASH_DIALOG_TITLE: &str = "Blender";
pub const CRASH_DIALOG_INSTRUCTION: &str = "Blender has stopped working";

pub fn crash_dialog_message(filepath_crashlog: &str) -> String {
    format!(
        "A problem has caused the program to stop functioning correctly. If you know the steps to \
         reproduce this issue, please submit a bug report.\n\nThe crash log can be found at:\n{filepath_crashlog}"
    )
}

/// What the dialog callback does per button; `keep_open` mirrors returning
/// S_FALSE (dialog stays) vs S_OK (dialog closes) upstream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrashDialogAction {
    Close,
    Relaunch { quoted_relaunch_path: Option<String> },
    OpenCrashLog,
    OpenBugReport,
}
pub fn crash_dialog_action(
    button: CrashDialogButton,
    filepath_relaunch: &str,
) -> (CrashDialogAction, bool) {
    match button {
        CrashDialogButton::Close => (CrashDialogAction::Close, false),
        CrashDialogButton::Restart => (
            CrashDialogAction::Relaunch {
                quoted_relaunch_path: if filepath_relaunch.is_empty() {
                    None
                } else {
                    Some(format!("\"{filepath_relaunch}\""))
                },
            },
            false,
        ),
        CrashDialogButton::ViewCrashLog => (CrashDialogAction::OpenCrashLog, true),
        CrashDialogButton::ReportBug => (CrashDialogAction::OpenBugReport, true),
    }
}

/// Prefer `blender-launcher.exe` next to the executable when it exists
/// (upstream `bli_executable_path_get` decision logic).
pub fn executable_path_prefer_launcher(
    executable_path: &str,
    launcher_exists: bool,
) -> Option<String> {
    if executable_path.is_empty() {
        return None;
    }
    if !launcher_exists {
        return Some(executable_path.to_string());
    }
    let dir_end = executable_path.rfind(['\\', '/']);
    match dir_end {
        Some(idx) => Some(format!("{}blender-launcher.exe", &executable_path[..=idx])),
        None => Some("blender-launcher.exe".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptions_and_record() {
        assert_eq!(windows_get_exception_description(0xC000_0005), "EXCEPTION_ACCESS_VIOLATION");
        assert_eq!(windows_get_exception_description(0xE06D_7363), "Microsoft C++ Exception");
        assert_eq!(windows_get_exception_description(0x1234), "UNKNOWN EXCEPTION");
        let record = ExceptionRecord {
            code: exception_code::EXCEPTION_ACCESS_VIOLATION,
            address: 0x1000,
            module: "blender.exe".into(),
            flags: 0,
            parameters: vec![1, 0x2000],
            nested: None,
        };
        let text = format_exception_record(&record);
        assert!(text.contains("(write)"));
        assert!(text.contains("blender.exe"));
    }
    #[test]
    fn os_info_and_url() {
        assert_eq!(format_os_info(10, 0, 22631, 0, 9), "Windows-10-10.0.22631-SP0 64 Bits");
        let url = bug_report_url("Windows 10", "GPU X", "4.2");
        assert!(url.contains("os=Windows%2010"));
        assert!(url.contains("gpu=GPU%20X"));
    }
    #[test]
    fn dialog_actions() {
        assert_eq!(crash_dialog_action(CrashDialogButton::Close, "").1, false);
        assert_eq!(crash_dialog_action(CrashDialogButton::ViewCrashLog, "").1, true);
        let (action, _) = crash_dialog_action(CrashDialogButton::Restart, "C:\\a b.blend");
        assert_eq!(
            action,
            CrashDialogAction::Relaunch { quoted_relaunch_path: Some("\"C:\\a b.blend\"".into()) }
        );
        assert_eq!(
            executable_path_prefer_launcher("C:\\Blender\\blender.exe", true).unwrap(),
            "C:\\Blender\\blender-launcher.exe"
        );
    }
}

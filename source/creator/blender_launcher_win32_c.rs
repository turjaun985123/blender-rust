//! Rust port of upstream Blender file
//! `source/creator/blender_launcher_win32.c`
//! (self-contained stand-ins; no module wiring).
//!
//! `blender-launcher.exe` is the tiny Windows front-end that sits next
//! to `blender.exe`: it locates the real executable in its own
//! directory, re-launches it with the original command line in a new
//! console (hidden start-up window), and normally returns immediately
//! with 0 so the launcher console can close. Two cases make it wait
//! for the child and propagate its exit code instead: a background
//! flag (`-b` / `--background`) on the command line, or being launched
//! by Steam (parent process `steam.exe`), which needs the process it
//! started to stay alive for the whole session.
//!
//! The Win32 calls themselves are recorded as [`LauncherAction`]s; all
//! decision logic — path derivation, command-line assembly, the Steam
//! parent lookup over a process snapshot, background detection and the
//! exit-code rules — is implemented for real over plain data.

pub const ORIGINAL_PATH: &str = "source/creator/blender_launcher_win32.c";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

/// File name of the real executable, expected beside the launcher.
pub const BLENDER_EXE_NAME: &str = "blender.exe";
/// Parent executable name that marks a Steam launch (compared
/// case-insensitively, like `_wcsicmp` in the original).
pub const STEAM_EXE_NAME: &str = "steam.exe";
/// `MAX_PATH`: the fixed wide-char buffer the module path is read into.
pub const MAX_PATH: usize = 260;
/// Return value used for every launcher-side failure.
pub const LAUNCHER_FAILURE: i32 = -1;

// ---------------------------------------------------------------------
// Process snapshot / Steam detection
// ---------------------------------------------------------------------

/// One entry of a Toolhelp process snapshot (`PROCESSENTRY32`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessEntry {
    pub pid: u32,
    pub parent_pid: u32,
    pub exe_file: String,
}

/// `LaunchedFromSteam`: find our own entry to learn the parent pid,
/// then scan again for the parent's executable name (two passes,
/// because the snapshot order is unknown and the parent may precede
/// us). Any failure — no snapshot, empty snapshot, our pid missing,
/// parent missing — answers `false`.
pub fn launched_from_steam(snapshot: Option<&[ProcessEntry]>, our_pid: u32) -> bool {
    let entries = match snapshot {
        Some(entries) if !entries.is_empty() => entries,
        _ => return false,
    };
    let parent_pid = match entries.iter().find(|e| e.pid == our_pid) {
        Some(entry) => entry.parent_pid,
        None => return false,
    };
    // The original initialises parent_pid to -1 (all bits set) and
    // bails out if it is still that value.
    if parent_pid == u32::MAX {
        return false;
    }
    match entries.iter().find(|e| e.pid == parent_pid) {
        Some(parent) => parent.exe_file.eq_ignore_ascii_case(STEAM_EXE_NAME),
        None => false,
    }
}

// ---------------------------------------------------------------------
// Path and command-line construction
// ---------------------------------------------------------------------

/// Why deriving the `blender.exe` path failed; every variant maps to
/// the launcher returning [`LAUNCHER_FAILURE`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    /// `GetModuleFileName` wrote nothing.
    ModulePathEmpty,
    /// The path filled the whole `MAX_PATH` buffer with
    /// `ERROR_SUCCESS` still set: the documented truncation signal.
    ModulePathTruncated,
    /// Removing the file name (`PathCchRemoveFileSpec`) failed.
    RemoveFileSpecFailed,
    /// Joining `blender.exe` (`PathCchCombine`) would overflow.
    CombineFailed,
}

/// Derive the full `blender.exe` path from the launcher's own module
/// path, following the original's checks: empty result and the
/// exact-`MAX_PATH`-with-success truncation case are errors, then the
/// file name is stripped and `blender.exe` appended in its place.
pub fn blender_exe_path(module_path: &str, last_error_success: bool) -> Result<String, PathError> {
    let char_count = module_path.chars().count();
    if char_count == 0 {
        return Err(PathError::ModulePathEmpty);
    }
    if last_error_success && char_count == MAX_PATH {
        return Err(PathError::ModulePathTruncated);
    }
    let dir = remove_file_spec(module_path).ok_or(PathError::RemoveFileSpecFailed)?;
    combine_path(&dir, BLENDER_EXE_NAME).ok_or(PathError::CombineFailed)
}

/// `PathCchRemoveFileSpec`: drop the last path component. Returns
/// `None` when there is no separator to strip back to (a bare file
/// name leaves an empty directory, which the original treats as the
/// current directory only if the call succeeds — with no separator
/// the path becomes empty and combining still works, so an empty
/// directory is returned rather than an error).
pub fn remove_file_spec(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches(['\\', '/']);
    match trimmed.rfind(['\\', '/']) {
        // Keep a root separator (`C:\blender-launcher.exe` -> `C:\`).
        Some(idx) if idx == 2 && trimmed.as_bytes().get(1) == Some(&b':') => {
            Some(trimmed[..=idx].to_string())
        }
        Some(idx) => Some(trimmed[..idx].to_string()),
        None => Some(String::new()),
    }
}

/// `PathCchCombine` into a `MAX_PATH` buffer: join with a separator
/// unless the directory already ends with one (or is empty), failing
/// when the result would not fit including its terminator.
pub fn combine_path(dir: &str, file_name: &str) -> Option<String> {
    let joined = if dir.is_empty() {
        file_name.to_string()
    } else if dir.ends_with(['\\', '/']) {
        format!("{dir}{file_name}")
    } else {
        format!("{dir}\\{file_name}")
    };
    if joined.chars().count() >= MAX_PATH {
        None
    } else {
        Some(joined)
    }
}

/// Size in wide characters of the command-line buffer the original
/// allocates: quoted module path, one space, the original command
/// line, and the terminator (`len + 3 + len + 1`).
pub fn command_line_buffer_chars(exe_path: &str, command_line: &str) -> usize {
    exe_path.chars().count() + 3 + command_line.chars().count() + 1
}

/// The assembled command line: `"<exe path>" <original command line>`.
pub fn build_command_line(exe_path: &str, command_line: &str) -> String {
    format!("\"{exe_path}\" {command_line}")
}

// ---------------------------------------------------------------------
// Wait / exit-code decision
// ---------------------------------------------------------------------

/// Whether the launcher must wait for the child: launched from Steam,
/// or a background flag appears anywhere in the argument list
/// (exact `-b` / `--background` matches only).
pub fn should_wait_for_child(from_steam: bool, argv: &[String]) -> bool {
    from_steam || argv.iter().any(|arg| arg == "-b" || arg == "--background")
}

/// An OS operation the launcher performs, recorded instead of executed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LauncherAction {
    /// `CreateProcess` with `CREATE_NEW_CONSOLE`, inherited handles,
    /// hidden start-up window.
    CreateProcess { exe_path: String, command_line: String },
    /// `WaitForSingleObject(process, INFINITE)`.
    WaitForChild,
    /// `GetExitCodeProcess`.
    ReadChildExitCode,
    /// `CloseHandle` on the thread then process handles (closing them
    /// does not terminate the child).
    CloseChildHandles,
}

/// Inputs to one launcher run, as gathered from the OS.
#[derive(Clone, Debug)]
pub struct LauncherInput {
    /// Result of `GetModuleFileName` for the launcher itself.
    pub module_path: String,
    /// Whether `GetLastError() == ERROR_SUCCESS` after that call.
    pub module_path_error_success: bool,
    /// The raw command line (`pCmdLine`), forwarded unchanged.
    pub command_line: String,
    /// The same command line split into arguments
    /// (`CommandLineToArgvW`), for background-flag detection.
    pub argv: Vec<String>,
    /// Process snapshot for the Steam check (`None` = snapshot failed).
    pub process_snapshot: Option<Vec<ProcessEntry>>,
    pub our_pid: u32,
    /// Whether `CreateProcess` succeeded, and the child's exit code
    /// if it was waited for.
    pub create_process_succeeded: bool,
    pub child_exit_code: u32,
}

/// Outcome of a launcher run: the process return value plus the OS
/// actions performed, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherOutcome {
    pub return_value: i32,
    pub actions: Vec<LauncherAction>,
}

/// `wWinMain` decision flow. Failures before or during process
/// creation return -1; a created child that is not waited for returns
/// 0 immediately; a waited-for child propagates its exit code.
pub fn run_launcher(input: &LauncherInput) -> LauncherOutcome {
    let exe_path = match blender_exe_path(&input.module_path, input.module_path_error_success) {
        Ok(path) => path,
        Err(_) => return LauncherOutcome { return_value: LAUNCHER_FAILURE, actions: Vec::new() },
    };
    let command_line = build_command_line(&exe_path, &input.command_line);
    let mut actions = vec![LauncherAction::CreateProcess {
        exe_path,
        command_line,
    }];
    if !input.create_process_succeeded {
        return LauncherOutcome { return_value: LAUNCHER_FAILURE, actions };
    }
    let from_steam = launched_from_steam(input.process_snapshot.as_deref(), input.our_pid);
    let mut return_value = 0;
    if should_wait_for_child(from_steam, &input.argv) {
        actions.push(LauncherAction::WaitForChild);
        actions.push(LauncherAction::ReadChildExitCode);
        return_value = input.child_exit_code as i32;
    }
    actions.push(LauncherAction::CloseChildHandles);
    LauncherOutcome { return_value, actions }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(pid: u32, parent_pid: u32, exe: &str) -> ProcessEntry {
        ProcessEntry { pid, parent_pid, exe_file: exe.into() }
    }

    fn input() -> LauncherInput {
        LauncherInput {
            module_path: "C:\\Program Files\\Blender\\blender-launcher.exe".into(),
            module_path_error_success: true,
            command_line: "file.blend".into(),
            argv: vec!["file.blend".into()],
            process_snapshot: Some(vec![entry(10, 4, "blender-launcher.exe"), entry(4, 1, "explorer.exe")]),
            our_pid: 10,
            create_process_succeeded: true,
            child_exit_code: 7,
        }
    }

    #[test]
    fn steam_parent_detected_case_insensitively_and_out_of_order() {
        // Parent listed before the child in the snapshot.
        let snap = vec![entry(4, 1, "Steam.EXE"), entry(10, 4, "blender-launcher.exe")];
        assert!(launched_from_steam(Some(&snap), 10));
        assert!(!launched_from_steam(None, 10));
        assert!(!launched_from_steam(Some(&[]), 10));
        assert!(!launched_from_steam(Some(&snap), 99));
        let orphan = vec![entry(10, u32::MAX, "blender-launcher.exe")];
        assert!(!launched_from_steam(Some(&orphan), 10));
    }

    #[test]
    fn exe_path_is_sibling_of_launcher() {
        assert_eq!(
            blender_exe_path("C:\\Blender\\blender-launcher.exe", true).unwrap(),
            "C:\\Blender\\blender.exe"
        );
        assert_eq!(
            blender_exe_path("C:\\blender-launcher.exe", true).unwrap(),
            "C:\\blender.exe"
        );
        assert_eq!(blender_exe_path("", true), Err(PathError::ModulePathEmpty));
        let long = "a".repeat(MAX_PATH);
        assert_eq!(blender_exe_path(&long, true), Err(PathError::ModulePathTruncated));
        // Same length but an error was reported: not the truncation case,
        // yet combining still overflows the buffer.
        assert_eq!(blender_exe_path(&long, false), Err(PathError::CombineFailed));
    }

    #[test]
    fn command_line_quotes_exe_and_forwards_rest() {
        assert_eq!(
            build_command_line("C:\\B\\blender.exe", "-b f.blend"),
            "\"C:\\B\\blender.exe\" -b f.blend"
        );
        assert_eq!(command_line_buffer_chars("ab", "cde"), 2 + 3 + 3 + 1);
    }

    #[test]
    fn gui_launch_returns_zero_without_waiting() {
        let outcome = run_launcher(&input());
        assert_eq!(outcome.return_value, 0);
        assert!(!outcome.actions.contains(&LauncherAction::WaitForChild));
        assert_eq!(outcome.actions.last(), Some(&LauncherAction::CloseChildHandles));
    }

    #[test]
    fn background_flag_waits_and_propagates_exit_code() {
        let mut inp = input();
        inp.argv = vec!["-b".into(), "file.blend".into(), "-f".into(), "1".into()];
        let outcome = run_launcher(&inp);
        assert_eq!(outcome.return_value, 7);
        assert!(outcome.actions.contains(&LauncherAction::WaitForChild));
        // Look-alike flags do not count.
        assert!(!should_wait_for_child(false, &["-background".into()]));
        assert!(should_wait_for_child(false, &["--background".into()]));
        assert!(should_wait_for_child(true, &[]));
    }

    #[test]
    fn steam_launch_waits_even_without_background_flag() {
        let mut inp = input();
        inp.process_snapshot = Some(vec![
            entry(10, 4, "blender-launcher.exe"),
            entry(4, 1, "steam.exe"),
        ]);
        assert_eq!(run_launcher(&inp).return_value, 7);
    }

    #[test]
    fn create_process_failure_returns_minus_one() {
        let mut inp = input();
        inp.create_process_succeeded = false;
        let outcome = run_launcher(&inp);
        assert_eq!(outcome.return_value, LAUNCHER_FAILURE);
        assert_eq!(outcome.actions.len(), 1);
    }
}

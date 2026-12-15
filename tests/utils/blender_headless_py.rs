//! Headless Blender launcher: passthrough and Wayland/Weston backends
//! with environment/ini construction and exit-code forwarding.

pub const ORIGINAL_PATH: &str = "tests/utils/blender_headless.py";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn environ_nonzero(var: &str) -> bool {
    std::env::var(var).unwrap_or_default().trim_start_matches('0') != ""
}
pub fn blender_bin() -> String { std::env::var("BLENDER_BIN").unwrap_or_else(|_| "blender".into()) }
pub fn pass_through() -> bool { environ_nonzero("PASS_THROUGH") }
pub fn verbose() -> bool { environ_nonzero("VERBOSE") }
pub fn use_window() -> bool { environ_nonzero("USE_WINDOW") }
pub fn use_debug() -> bool { environ_nonzero("USE_DEBUG") }

pub fn scantree(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(path) else { return out };
    for entry in entries.flatten() {
        let entry_path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            out.extend(scantree(&entry_path));
        } else {
            out.push(entry_path);
        }
    }
    out
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("blender-headless-{}-{}", tag, std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}
fn base_env() -> BTreeMap<String, String> { std::env::vars().collect() }
fn blender_command(args: &[String]) -> Vec<String> {
    let bin = blender_bin();
    if use_debug() {
        let mut cmd = vec!["gdb".to_string(), bin.clone(), "--ex=run".into(), "--args".into(), bin];
        cmd.extend(args.iter().cloned());
        cmd
    } else {
        let mut cmd = vec![bin];
        cmd.extend(args.iter().cloned());
        cmd
    }
}
fn run_with_env(cmd: &[String], env: &BTreeMap<String, String>) -> i32 {
    if verbose() {
        println!("Env: {:?}", env);
        println!("Run: {:?}", cmd);
    }
    match std::process::Command::new(&cmd[0]).args(&cmd[1..]).env_clear().envs(env).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(_) => 1,
    }
}

pub struct BackendBase;
impl BackendBase {
    pub fn run(args: &[String]) -> i32 {
        eprintln!("No headless back-ends for {:?} with args {:?}", std::env::consts::OS, args);
        1
    }
}

pub struct BackendPassthrough;
impl BackendPassthrough {
    pub fn run(blender_args: &[String]) -> i32 {
        let empty_user_dir = temp_dir("user");
        let mut env = base_env();
        env.insert("BLENDER_USER_RESOURCES".into(), empty_user_dir.to_string_lossy().to_string());
        let cmd = blender_command(blender_args);
        let code = run_with_env(&cmd, &env);
        let _ = std::fs::remove_dir_all(&empty_user_dir);
        code
    }
}

pub struct BackendWayland;
impl BackendWayland {
    pub fn wait_for_wayland_server(socket: &str, timeout_secs: f64) -> bool {
        let time_idle = (timeout_secs / 100.0).min(0.05);
        let xdg_runtime_dir = match std::env::var("XDG_RUNTIME_DIR") {
            Ok(dir) if !dir.is_empty() => dir,
            _ => format!("/var/run/user/{}", unsafe { libc_getuid() }), // SAFETY: getuid(2) takes no arguments and cannot fail.
        };
        let filepath = Path::new(&xdg_runtime_dir).join(socket);
        let start = std::time::Instant::now();
        loop {
            if filepath.exists() { return true; }
            if start.elapsed().as_secs_f64() >= timeout_secs { return false; }
            std::thread::sleep(std::time::Duration::from_secs_f64(time_idle.max(0.001)));
        }
    }
    pub fn weston_env_and_ini_from_portable(
        wayland_root_dir: Option<&str>, weston_root_dir: Option<&str>,
    ) -> Result<(Option<BTreeMap<String, String>>, String), String> {
        let mut weston_env: BTreeMap<String, String> = BTreeMap::new();
        let mut weston_ini: Vec<String> = Vec::new();
        let mut ld_library_paths: Vec<String> = Vec::new();
        match weston_root_dir {
            None => {
                weston_ini.extend(["[shell]", "background-color=0x00000000", "panel-position=none", "background-image="]
                    .iter().map(|s| s.to_string()));
            }
            Some(root) => {
                weston_ini.extend([
                    "[core]".to_string(), String::new(), "[shell]".into(),
                    "background-color=0x00000000".into(),
                    format!("client={}/libexec/weston-desktop-shell", root),
                    "panel-position=none".into(), "background-image=".into(), String::new(),
                    "[keyboard]".into(), "numlock-on=true".into(), String::new(),
                    "[output]".into(), "seat=default".into(), String::new(),
                    "[input-method]".into(), format!("path={}/libexec/weston-keyboard", root),
                ]);
            }
        }
        if let Some(root) = wayland_root_dir {
            ld_library_paths.push(format!("{}/lib64", root));
        }
        if let Some(root) = weston_root_dir {
            let weston_lib_dir = format!("{}/lib", root);
            ld_library_paths.push(weston_lib_dir.clone());
            ld_library_paths.push(format!("{}/weston", weston_lib_dir));
            let mut module_files: BTreeMap<String, String> = [
                "wayland-backend.so", "gl-renderer.so", "headless-backend.so", "desktop-shell.so",
            ].iter().map(|n| (n.to_string(), String::new())).collect();
            for entry in scantree(Path::new(&weston_lib_dir)) {
                if let Some(name) = entry.file_name().map(|n| n.to_string_lossy().to_string()) {
                    if module_files.contains_key(&name) {
                        module_files.insert(name, entry.to_string_lossy().to_string());
                    }
                }
            }
            let mut module_map = Vec::new();
            for (key, value) in &module_files {
                if value.is_empty() {
                    return Err(format!("Failure to find {:?} in {:?}", key, weston_lib_dir));
                }
                module_map.push(format!("{}={}", key, value));
            }
            weston_env.insert("WESTON_MODULE_MAP".into(), module_map.join(";"));
        }
        if !ld_library_paths.is_empty() {
            if let Ok(existing) = std::env::var("LD_LIBRARY_PATH") {
                if !existing.is_empty() {
                    ld_library_paths.insert(0, existing.trim_end_matches(':').to_string());
                }
            }
            weston_env.insert("LD_LIBRARY_PATH".into(), ld_library_paths.join(":"));
        }
        let env = if weston_env.is_empty() { None } else {
            let mut merged = base_env();
            merged.extend(weston_env);
            Some(merged)
        };
        Ok((env, weston_ini.join("\n")))
    }
    pub fn weston_env_and_ini_from_system() -> (Option<BTreeMap<String, String>>, String) {
        (None, ["[shell]", "background-color=0x00000000", "panel-position=none", "background-image="].join("\n"))
    }
    pub fn weston_env_and_ini() -> Result<(Option<BTreeMap<String, String>>, String), String> {
        let wayland_root_dir = std::env::var("WAYLAND_ROOT_DIR").ok().filter(|s| !s.is_empty());
        let weston_root_dir = std::env::var("WESTON_ROOT_DIR").ok().filter(|s| !s.is_empty());
        if wayland_root_dir.is_some() || weston_root_dir.is_some() {
            Self::weston_env_and_ini_from_portable(wayland_root_dir.as_deref(), weston_root_dir.as_deref())
        } else {
            Ok(Self::weston_env_and_ini_from_system())
        }
    }
    pub fn weston_command(weston_bin: &str, socket: &str, use_window: bool) -> Vec<String> {
        let mut cmd = vec![weston_bin.to_string(), format!("--socket={}", socket)];
        if !use_window { cmd.push("--backend=headless".into()); }
        cmd.push("--width=800".into());
        cmd.push("--height=600".into());
        cmd
    }
    pub fn run(blender_args: &[String]) -> i32 {
        let socket = format!("wl-blender-{}", std::process::id());
        let weston_bin = std::env::var("WESTON_BIN").unwrap_or_else(|_| "weston".into());
        if Self::wait_for_wayland_server(&socket, 0.0) {
            eprintln!("Wayland server for socket {:?} already running, exiting!", socket);
            return 1;
        }
        let (weston_env, weston_ini) = match Self::weston_env_and_ini() {
            Ok(pair) => pair,
            Err(message) => { eprintln!("{}", message); return 1; }
        };
        let ini_path = std::env::temp_dir().join(format!("weston_{}.ini", std::process::id()));
        if std::fs::write(&ini_path, &weston_ini).is_err() { return 1; }
        let mut cmd = Self::weston_command(&weston_bin, &socket, use_window());
        cmd.push(format!("--config={}", ini_path.display()));
        if verbose() {
            println!("Env: {:?}", weston_env);
            println!("Run: {:?}", cmd);
        }
        let mut server = std::process::Command::new(&cmd[0]);
        server.args(&cmd[1..]);
        if let Some(env) = &weston_env { server.env_clear().envs(env); }
        if !verbose() {
            server.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        }
        let mut proc_server = match server.spawn() { Ok(p) => p, Err(_) => return 1 };
        if !Self::wait_for_wayland_server(&socket, 1.0) {
            eprintln!("Unable to start wayland server, exiting!");
            send_sigint(&proc_server);
            let _ = proc_server.wait();
            return 1;
        }
        let empty_user_dir = temp_dir("user");
        let mut blender_env = base_env();
        blender_env.insert("WAYLAND_DISPLAY".into(), socket.clone());
        blender_env.insert("BLENDER_USER_RESOURCES".into(), empty_user_dir.to_string_lossy().to_string());
        if let Some(env) = &weston_env {
            if let Some(ld) = env.get("LD_LIBRARY_PATH") {
                blender_env.insert("LD_LIBRARY_PATH".into(), ld.clone());
            }
        }
        let blender_cmd = blender_command(blender_args);
        let blender_exit_code = run_with_env(&blender_cmd, &blender_env);
        let _ = std::fs::remove_dir_all(&empty_user_dir);
        send_sigint(&proc_server);
        let _ = proc_server.wait();
        let _ = std::fs::remove_file(&ini_path);
        blender_exit_code
    }
}

#[cfg(unix)]
fn send_sigint(child: &std::process::Child) {
    // SAFETY: kill(2) with a valid child pid and SIGINT; no memory access.
    unsafe { libc_kill(child.id() as i32, 2); }
}
#[cfg(not(unix))]
fn send_sigint(_child: &std::process::Child) {}

#[cfg(unix)]
extern "C" { fn kill(pid: i32, sig: i32) -> i32; fn getuid() -> u32; }
#[cfg(unix)]
unsafe fn libc_kill(pid: i32, sig: i32) -> i32 { kill(pid, sig) }
#[cfg(unix)]
unsafe fn libc_getuid() -> u32 { getuid() }
#[cfg(not(unix))]
unsafe fn libc_getuid() -> u32 { 0 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Backend { Base, Passthrough, Wayland }
pub fn select_backend(pass_through_flag: bool, platform: &str) -> Backend {
    if pass_through_flag { return Backend::Passthrough; }
    match platform {
        "darwin" | "win32" => Backend::Base,
        _ => Backend::Wayland,
    }
}
pub fn main(argv: &[String]) -> i32 {
    match select_backend(pass_through(), std::env::consts::OS) {
        Backend::Base => BackendBase::run(argv),
        Backend::Passthrough => BackendPassthrough::run(argv),
        Backend::Wayland => BackendWayland::run(argv),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backend_selection() {
        assert_eq!(select_backend(true, "linux"), Backend::Passthrough);
        assert_eq!(select_backend(false, "darwin"), Backend::Base);
        assert_eq!(select_backend(false, "win32"), Backend::Base);
        assert_eq!(select_backend(false, "linux"), Backend::Wayland);
    }
    #[test]
    fn system_ini_removes_panel() {
        let (env, ini) = BackendWayland::weston_env_and_ini_from_system();
        assert!(env.is_none());
        assert!(ini.contains("panel-position=none"));
    }
    #[test]
    fn portable_ini_without_weston_root() {
        let (env, ini) = BackendWayland::weston_env_and_ini_from_portable(Some("/opt/wayland"), None)
            .expect("portable env");
        assert!(ini.contains("[shell]"));
        let env = env.expect("ld path env");
        assert!(env["LD_LIBRARY_PATH"].contains("/opt/wayland/lib64"));
    }
    #[test]
    fn weston_command_headless_by_default() {
        let cmd = BackendWayland::weston_command("weston", "wl-test", false);
        assert!(cmd.iter().any(|a| a == "--backend=headless"));
        let windowed = BackendWayland::weston_command("weston", "wl-test", true);
        assert!(!windowed.iter().any(|a| a == "--backend=headless"));
    }
}

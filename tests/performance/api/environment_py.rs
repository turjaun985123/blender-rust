//! Benchmark environment: checkout, build, run Blender, configs.
//! Rust conversion of upstream Blender `tests/performance/api/environment.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/environment.py";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str = "written-partial: subprocess, git, CMake build and run_in_blender execution are injected stand-ins";


use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
#[derive(Clone, Debug)]
pub struct TestFailure { pub message: String, pub output_lines: Vec<String> }
impl TestFailure {
    pub fn new(message: &str, output_lines: Vec<String>) -> Self { Self { message: message.into(), output_lines } }
}
impl std::fmt::Display for TestFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)?;
        for line in &self.output_lines { write!(f, "\n{line}")?; }
        Ok(())
    }
}
impl std::error::Error for TestFailure {}

pub trait CommandRunner {
    fn call(&mut self, args: &[String], cwd: &Path, silent: bool, env: &BTreeMap<String,String>)
        -> Result<Vec<String>, TestFailure>;
}
#[derive(Clone, Debug, Default)]
pub struct RecordingRunner { pub calls: Vec<Vec<String>>, pub canned: Vec<Vec<String>> }
impl CommandRunner for RecordingRunner {
    fn call(&mut self, args: &[String], _cwd: &Path, _silent: bool, _env: &BTreeMap<String,String>)
        -> Result<Vec<String>, TestFailure> {
        self.calls.push(args.to_vec());
        Ok(if self.canned.is_empty() { Vec::new() } else { self.canned.remove(0) })
    }
}
pub struct TestEnvironment<R: CommandRunner> {
    pub blender_git_dir: PathBuf, pub base_dir: PathBuf,
    pub blender_executable: Option<PathBuf>,
    pub executable_environment: BTreeMap<String,String>,
    pub log_file: Option<PathBuf>, pub runner: R,
    title_cache: BTreeMap<String,String>,
}
impl<R: CommandRunner> TestEnvironment<R> {
    pub fn new(blender_git_dir: PathBuf, base_dir: PathBuf, runner: R) -> Self {
        Self { blender_git_dir, base_dir, blender_executable: None,
               executable_environment: BTreeMap::new(), log_file: None, runner, title_cache: BTreeMap::new() }
    }
    pub fn get_machine(&self, need_gpus: bool) -> (String, bool) { ("CPU".into(), need_gpus) }
    pub fn init(&mut self, build: bool, blender_bin: &str) {
        if !blender_bin.is_empty() { self.set_blender_executable(PathBuf::from(blender_bin), BTreeMap::new()); }
        else if !build { self.init_default_blender_executable(); }
    }
    pub fn checkout(&mut self, git_hash: &str, update_submodules: bool) -> Result<(), TestFailure> {
        self.call(&["git".into(),"checkout".into(),git_hash.into()], &self.blender_git_dir.clone(), false, &BTreeMap::new())?;
        if update_submodules {
            self.call(&["git".into(),"submodule".into(),"update".into(),"--init".into()],
                      &self.blender_git_dir.clone(), false, &BTreeMap::new())?;
        }
        Ok(())
    }
    pub fn submodule_key(&self, submodule_status: &str) -> String {
        // Hash-like key from `git submodule status` lines (stable stand-in).
        let mut h: u64 = 0xcbf29ce484222325;
        for b in submodule_status.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
        format!("{h:016x}")
    }
    pub fn build(&mut self, git_hash: &str, install_dir: &Path, update_submodules: bool) -> bool {
        if self.checkout(git_hash, update_submodules).is_err() { return false; }
        let args = vec!["cmake".into(), "--build".into(), install_dir.to_string_lossy().into_owned()];
        self.call(&args, &self.blender_git_dir.clone(), false, &BTreeMap::new()).is_ok()
    }
    pub fn set_blender_executable(&mut self, path: PathBuf, env: BTreeMap<String,String>) {
        self.blender_executable = Some(path); self.executable_environment = env;
    }
    pub fn blender_executable_name(os: &str) -> PathBuf {
        match os {
            "windows" => PathBuf::from("blender.exe"),
            "macos" => PathBuf::from("Blender.app").join("Contents").join("MacOS").join("Blender"),
            _ => PathBuf::from("blender"),
        }
    }
    pub fn has_install_files(executable_path: &Path) -> bool {
        executable_path.parent().map(|p| p.join("license").is_dir() || p.join("licenses").is_dir()).unwrap_or(false)
    }
    pub fn blender_executable_from_path(executable: &Path) -> Option<PathBuf> {
        if executable.is_file() { Some(executable.to_path_buf()) }
        else {
            let candidate = executable.join(Self::blender_executable_name(std::env::consts::OS));
            if candidate.is_file() { Some(candidate) } else { None }
        }
    }
    fn init_default_blender_executable(&mut self) { self.set_default_blender_executable(); }
    pub fn set_default_blender_executable(&mut self) {
        if let Ok(path) = std::env::var("BLENDER_BIN") {
            self.set_blender_executable(PathBuf::from(path), BTreeMap::new());
        }
    }
    pub fn set_log_file(&mut self, filepath: PathBuf, clear: bool) {
        if clear { let _ = std::fs::write(&filepath, ""); }
        self.log_file = Some(filepath);
    }
    pub fn unset_log_file(&mut self) { self.log_file = None; }
    pub fn call(&mut self, args: &[String], cwd: &Path, silent: bool, env: &BTreeMap<String,String>)
        -> Result<Vec<String>, TestFailure> {
        let lines = self.runner.call(args, cwd, silent, env)?;
        if let Some(log) = &self.log_file {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(log) {
                for line in &lines { let _ = writeln!(f, "{line}"); }
            }
        }
        Ok(lines)
    }
    pub fn call_blender(&mut self, args: &[String], foreground: bool) -> Result<Vec<String>, TestFailure> {
        let exe = self.blender_executable.clone()
            .ok_or_else(|| TestFailure::new("Blender executable not set", vec![]))?;
        let mut full = vec![exe.to_string_lossy().into_owned()];
        if !foreground { full.push("--background".into()); }
        full.extend(args.iter().cloned());
        let cwd = self.base_dir.clone(); let env = self.executable_environment.clone();
        self.call(&full, &cwd, false, &env)
    }
    /// Run a callback inside Blender; result dict parsed from `RESULT:` line.
    pub fn run_in_blender(&mut self, package_path: &str, callback: &str, args_json: &str)
        -> (BTreeMap<String,f64>, Vec<String>) {
        let script = format!("sys.path.append(r\"{package_path}\"); {callback}({args_json})");
        match self.call_blender(&["--python-expr".into(), script], false) {
            Ok(lines) => {
                let mut result = BTreeMap::new();
                for line in &lines {
                    if let Some(rest) = line.strip_prefix("RESULT:") {
                        for pair in rest.split(',') {
                            if let Some((k,v)) = pair.split_once('=') {
                                if let Ok(v) = v.trim().parse() { result.insert(k.trim().into(), v); }
                            }
                        }
                    }
                }
                (result, lines)
            }
            Err(e) => (BTreeMap::new(), e.output_lines),
        }
    }
    pub fn find_blend_files(dirpath: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dirpath) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().map(|x| x == "blend").unwrap_or(false) { out.push(p); }
            }
        }
        out.sort(); out
    }
    pub fn get_config_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.base_dir) {
            for e in entries.flatten() {
                if e.path().join("config.py").is_file() { names.push(e.file_name().to_string_lossy().into_owned()); }
            }
        }
        names.sort(); names
    }
    pub fn get_configs(&self, name: Option<&str>, names_only: bool) -> Vec<String> {
        let _ = names_only;
        match name { Some(n) => vec![n.to_string()], None => self.get_config_names() }
    }
    pub fn resolve_git_hash(&mut self, revision: &str) -> String {
        let cwd = self.blender_git_dir.clone();
        match self.call(&["git".into(),"rev-parse".into(),revision.into()], &cwd, true, &BTreeMap::new()) {
            Ok(lines) if !lines.is_empty() => lines[0].trim().to_string(),
            _ => revision.to_string(),
        }
    }
    pub fn git_hash_date(&mut self, git_hash: &str) -> i64 {
        let cwd = self.blender_git_dir.clone();
        match self.call(&["git".into(),"show".into(),"-s".into(),"--format=%ct".into(),git_hash.into()], &cwd, true, &BTreeMap::new()) {
            Ok(lines) if !lines.is_empty() => lines[0].trim().parse().unwrap_or(0),
            _ => 0,
        }
    }
    pub fn commits_in_window(&mut self, after_ts: i64, before_ts: i64) -> Vec<(String,i64)> {
        let cwd = self.blender_git_dir.clone();
        let args = vec!["git".into(),"log".into(),format!("--after={after_ts}"),format!("--before={before_ts}"),
                        "--format=%H %ct".into()];
        match self.call(&args, &cwd, true, &BTreeMap::new()) {
            Ok(lines) => lines.iter().filter_map(|l| {
                let mut parts = l.split_whitespace();
                Some((parts.next()?.chars().take(12).collect(), parts.next()?.parse().ok()?))
            }).collect(),
            Err(_) => Vec::new(),
        }
    }
    pub fn commit_title(&mut self, git_hash: &str) -> String {
        if let Some(t) = self.title_cache.get(git_hash) { return t.clone(); }
        let cwd = self.blender_git_dir.clone();
        let title = match self.call(&["git".into(),"show".into(),"-s".into(),"--format=%s".into(),git_hash.into()], &cwd, true, &BTreeMap::new()) {
            Ok(lines) if !lines.is_empty() => lines[0].trim().to_string(),
            _ => String::new(),
        };
        self.title_cache.insert(git_hash.into(), title.clone());
        title
    }
    /// `CUDA_0` -> (device_id, gpu_backend); plain names pass through.
    pub fn resolve_device(device_str: &str) -> (String, String) {
        match device_str.split_once(':') {
            Some((id, backend)) => (id.to_string(), backend.to_string()),
            None => (device_str.to_string(), String::new()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn env() -> TestEnvironment<RecordingRunner> {
        TestEnvironment::new(PathBuf::from("/git"), PathBuf::from("/bench"), RecordingRunner::default())
    }
    #[test] fn executable_names() {
        assert_eq!(TestEnvironment::<RecordingRunner>::blender_executable_name("windows"), PathBuf::from("blender.exe"));
        assert!(TestEnvironment::<RecordingRunner>::blender_executable_name("macos").ends_with("Blender"));
    }
    #[test] fn checkout_and_resolve() {
        let mut e = env(); e.runner.canned = vec![vec![], vec!["abcdef123456789".into()]];
        e.checkout("abc", false).unwrap();
        assert_eq!(e.resolve_git_hash("main"), "abcdef123456789");
        assert_eq!(TestEnvironment::<RecordingRunner>::resolve_device("CUDA_0:vulkan"), ("CUDA_0".into(), "vulkan".into()));
    }
    #[test] fn failure_display() {
        assert_eq!(TestFailure::new("boom", vec!["line".into()]).to_string(), "boom\nline");
    }
    #[test] fn run_in_blender_parses_result() {
        let mut e = env(); e.set_blender_executable(PathBuf::from("blender"), BTreeMap::new());
        e.runner.canned = vec![vec!["RESULT: time=1.5, peak_memory=42".into()]];
        let (result, _) = e.run_in_blender("pkg", "cb", "{}");
        assert_eq!(result["time"], 1.5);
    }
}

//! Rust port of upstream Blender test `tests/python/bl_pyapi_bpy_app_tempdir.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_bpy_app_tempdir.py";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: live bpy.app.tempdir/preferences and filesystem purge omitted; resolution modelled over a virtual FS";
use std::collections::HashSet;
pub const TEMP_ENV_POSIX: &str = "TMPDIR";
pub const TEMP_ENV_WIN32: &str = "TEMP";
pub fn temp_env_name(is_win32: bool) -> &'static str { if is_win32 { TEMP_ENV_WIN32 } else { TEMP_ENV_POSIX } }
/// Virtual filesystem: paths that are directories vs plain files. A plain file
/// stands in for an unusable temp path (upstream trick, cross-platform).
#[derive(Default, Debug)]
pub struct VirtualFs { pub dirs: HashSet<String>, pub files: HashSet<String> }
impl VirtualFs {
    pub fn mkdir(&mut self, p: &str) { self.files.remove(p); self.dirs.insert(p.to_string()); }
    pub fn empty_file(&mut self, p: &str) { self.dirs.remove(p); self.files.insert(p.to_string()); }
    pub fn unlink(&mut self, p: &str) { self.files.remove(p); self.dirs.remove(p); }
    pub fn exists(&self, p: &str) -> bool { self.dirs.contains(p) || self.files.contains(p) }
    pub fn is_usable_dir(&self, p: &str) -> bool { !p.is_empty() && self.dirs.contains(p) }
}
/// Session temp-dir resolution: preferences path wins when usable, then the
/// system temp env, then the hard-coded fallback. Changing the resolved base
/// purges the previous session directory.
#[derive(Debug)]
pub struct TempDirSession {
    pub system_temp: String,
    pub prefs_temp: String,
    pub session_dir: Option<String>,
    counter: u32,
}
impl Default for TempDirSession {
    fn default() -> Self { Self { system_temp: String::new(), prefs_temp: String::new(), session_dir: None, counter: 0 } }
}
impl TempDirSession {
    pub fn system_temp_set(&mut self, path: &str) { self.system_temp = path.to_string(); }
    pub fn prefs_temp_set(&mut self, fs: &mut VirtualFs, path: &str) {
        self.prefs_temp = path.to_string();
        self.refresh(fs);
    }
    pub fn prefs_temp_get(&self) -> &str { &self.prefs_temp }
    fn resolve_base(&self, fs: &VirtualFs) -> String {
        if fs.is_usable_dir(&self.prefs_temp) { self.prefs_temp.clone() }
        else if fs.is_usable_dir(&self.system_temp) { self.system_temp.clone() }
        else { "/tmp".to_string() }
    }
    fn refresh(&mut self, fs: &mut VirtualFs) {
        let base = self.resolve_base(fs);
        let under_base = self.session_dir.as_deref()
            .map_or(false, |d| commonpath_safe(&[base.clone(), d.to_string()]) == base);
        if !under_base {
            if let Some(old) = self.session_dir.take() { fs.unlink(&old); } // purge previous session dir
            self.counter += 1;
            let dir = format!("{base}/blender-session-{}", self.counter);
            fs.mkdir(&dir);
            self.session_dir = Some(dir);
        }
    }
    pub fn blender_tempdir_session_get(&mut self, fs: &mut VirtualFs) -> String {
        self.refresh(fs);
        self.session_dir.clone().unwrap()
    }
}
pub fn commonpath_safe(paths: &[String]) -> String {
    if paths.is_empty() { return String::new(); }
    let split: Vec<Vec<&str>> = paths.iter().map(|p| p.split('/').collect()).collect();
    let mut common = Vec::new();
    for i in 0..split[0].len() {
        let part = split[0][i];
        if split.iter().all(|p| p.get(i) == Some(&part)) { common.push(part); } else { break; }
    }
    let joined = common.join("/");
    if joined.is_empty() && paths[0].starts_with('/') { "/".to_string() } else { joined }
}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    fn set_up() -> (VirtualFs, TempDirSession) {
        let session = TempDirSession::default();
        assert_eq!(session.prefs_temp_get(), "");
        (VirtualFs::default(), session)
    }
    fn under(base: &str, session: &str) -> bool { commonpath_safe(&[base.into(), session.into()]) == base }
    #[test] fn test_fallback() {
        let (mut fs, mut s) = set_up();
        fs.empty_file("/t/a_sys"); fs.empty_file("/t/b_bpy");
        s.system_temp_set("/t/a_sys"); s.prefs_temp_set(&mut fs, "/t/b_bpy");
        let session = s.blender_tempdir_session_get(&mut fs);
        assert!(!under("/t/a_sys", &session));
        assert!(!under("/t/b_bpy", &session));
        assert!(under("/tmp", &session));
    }
    #[test] fn test_system() {
        let (mut fs, mut s) = set_up();
        fs.mkdir("/t/a_sys"); fs.empty_file("/t/b_bpy");
        s.system_temp_set("/t/a_sys"); s.prefs_temp_set(&mut fs, "/t/b_bpy");
        assert!(under("/t/a_sys", &s.blender_tempdir_session_get(&mut fs)));
    }
    #[test] fn test_prefs() {
        let (mut fs, mut s) = set_up();
        fs.empty_file("/t/a_sys"); fs.mkdir("/t/b_bpy");
        s.system_temp_set("/t/a_sys"); s.prefs_temp_set(&mut fs, "/t/b_bpy");
        assert!(under("/t/b_bpy", &s.blender_tempdir_session_get(&mut fs)));
    }
    #[test] fn test_system_to_prefs() {
        let (mut fs, mut s) = set_up();
        fs.mkdir("/t/a_sys"); fs.empty_file("/t/b_bpy");
        s.system_temp_set("/t/a_sys"); s.prefs_temp_set(&mut fs, "/t/b_bpy");
        let session = s.blender_tempdir_session_get(&mut fs);
        assert!(under("/t/a_sys", &session));
        fs.unlink("/t/b_bpy"); fs.mkdir("/t/b_bpy");
        s.prefs_temp_set(&mut fs, "/t/b_bpy");
        assert!(!fs.exists(&session), "previous session dir purged");
        assert!(under("/t/b_bpy", &s.blender_tempdir_session_get(&mut fs)));
    }
    #[test] fn test_prefs_to_system() {
        let (mut fs, mut s) = set_up();
        fs.empty_file("/t/a_sys"); fs.mkdir("/t/b_bpy");
        s.system_temp_set("/t/a_sys"); s.prefs_temp_set(&mut fs, "/t/b_bpy");
        let session = s.blender_tempdir_session_get(&mut fs);
        assert!(under("/t/b_bpy", &session));
        fs.unlink("/t/a_sys"); fs.mkdir("/t/a_sys");
        s.prefs_temp_set(&mut fs, "/t/a_sys");
        assert!(!fs.exists(&session), "previous session dir purged");
        assert!(under("/t/a_sys", &s.blender_tempdir_session_get(&mut fs)));
    }
}

//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_global.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Global runtime state (the upstream `G`) and its flag groups.
//! Omissions: Main/RecentFile are name/handle stand-ins; no process-wide mutable singleton is exposed unsafely (a locked accessor is provided).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_global.hh";
pub const ORIGINAL_LINES: u32 = 504;
pub const STATUS: &str = "written-partial";

use std::sync::{Mutex, OnceLock};

pub const G_FLAG_RENDER_VIEWPORT: i32 = 1 << 0;
pub const G_FLAG_PICKSEL: i32 = 1 << 2;
pub const G_FLAG_EVENT_SIMULATE: i32 = 1 << 3;
pub const G_FLAG_USERPREF_NO_SAVE_ON_EXIT: i32 = 1 << 4;
pub const G_FLAG_INTERNET_ALLOW: i32 = 1 << 10;
pub const G_FLAG_INTERNET_OVERRIDE_PREF_ONLINE: i32 = 1 << 11;
pub const G_FLAG_INTERNET_OVERRIDE_PREF_OFFLINE: i32 = 1 << 12;
pub const G_FLAG_SCRIPT_AUTOEXEC: i32 = 1 << 13;
pub const G_FLAG_SCRIPT_AUTOEXEC_FAIL: i32 = 1 << 15;
pub const G_FLAG_SCRIPT_AUTOEXEC_FAIL_QUIET: i32 = 1 << 16;
pub const G_FLAG_GPU_BACKEND_FALLBACK: i32 = 1 << 17;
pub const G_FLAG_GPU_BACKEND_FALLBACK_QUIET: i32 = 1 << 18;
pub const G_FLAG_INTERNET_OVERRIDE_PREF_ANY: i32 =
    G_FLAG_INTERNET_OVERRIDE_PREF_ONLINE | G_FLAG_INTERNET_OVERRIDE_PREF_OFFLINE;
pub const G_FLAG_ALL_RUNTIME: i32 = G_FLAG_RENDER_VIEWPORT | G_FLAG_PICKSEL
    | G_FLAG_EVENT_SIMULATE | G_FLAG_USERPREF_NO_SAVE_ON_EXIT | G_FLAG_INTERNET_ALLOW
    | G_FLAG_INTERNET_OVERRIDE_PREF_ANY | G_FLAG_SCRIPT_AUTOEXEC
    | G_FLAG_SCRIPT_AUTOEXEC_FAIL | G_FLAG_SCRIPT_AUTOEXEC_FAIL_QUIET
    | G_FLAG_GPU_BACKEND_FALLBACK | G_FLAG_GPU_BACKEND_FALLBACK_QUIET;
pub const G_FLAG_ALL_READFILE: i32 = 0;

pub const G_DEBUG: u64 = 1 << 0;
pub const G_DEBUG_PYTHON: u64 = 1 << 2;
pub const G_DEBUG_EVENTS: u64 = 1 << 3;
pub const G_DEBUG_HANDLERS: u64 = 1 << 4;
pub const G_DEBUG_WM: u64 = 1 << 5;
pub const G_DEBUG_JOBS: u64 = 1 << 6;
pub const G_DEBUG_FREESTYLE: u64 = 1 << 7;
pub const G_DEBUG_DEPSGRAPH_BUILD: u64 = 1 << 8;
pub const G_DEBUG_DEPSGRAPH_EVAL: u64 = 1 << 9;
pub const G_DEBUG_DEPSGRAPH_TAG: u64 = 1 << 10;
pub const G_DEBUG_DEPSGRAPH_TIME: u64 = 1 << 11;
pub const G_DEBUG_DEPSGRAPH_NO_THREADS: u64 = 1 << 12;
pub const G_DEBUG_DEPSGRAPH_PRETTY: u64 = 1 << 13;
pub const G_DEBUG_DEPSGRAPH_UID: u64 = 1 << 14;
pub const G_DEBUG_DEPSGRAPH: u64 = G_DEBUG_DEPSGRAPH_BUILD | G_DEBUG_DEPSGRAPH_EVAL
    | G_DEBUG_DEPSGRAPH_TAG | G_DEBUG_DEPSGRAPH_TIME | G_DEBUG_DEPSGRAPH_PRETTY;
pub const G_DEBUG_SIMDATA: u64 = 1 << 15;
pub const G_DEBUG_GPU: u64 = 1 << 16;
pub const G_DEBUG_IO: u64 = 1 << 17;
pub const G_DEBUG_GPU_FORCE_WORKAROUNDS: u64 = 1 << 18;
pub const G_DEBUG_GPU_COMPILE_SHADERS: u64 = 1 << 19;
pub const G_DEBUG_GPU_RENDERDOC: u64 = 1 << 20;
pub const G_DEBUG_GPU_SHADER_DEBUG_INFO: u64 = 1 << 21;
pub const G_DEBUG_GPU_NO_TEXTURE_POOL: u64 = 1 << 22;
pub const G_DEBUG_XR: u64 = 1 << 23;
pub const G_DEBUG_XR_TIME: u64 = 1 << 24;
pub const G_DEBUG_GHOST: u64 = 1 << 25;
pub const G_DEBUG_WINTAB: u64 = 1 << 26;
pub const G_DEBUG_GPU_SHADER_NO_PREPROCESSOR: u64 = 1 << 27;
pub const G_DEBUG_GPU_SHADER_NO_DCE: u64 = 1 << 28;
pub const G_DEBUG_GPU_DEVICE_NO_FALLBACK: u64 = 1 << 29;
pub const G_DEBUG_GPU_BACKEND_NO_FALLBACK: u64 = 1 << 30;
pub const G_DEBUG_GPU_NO_HW_RAYTRACING: u64 = 1 << 31;
pub const G_DEBUG_ALL: u64 = G_DEBUG | G_DEBUG_PYTHON | G_DEBUG_EVENTS | G_DEBUG_WM
    | G_DEBUG_JOBS | G_DEBUG_FREESTYLE | G_DEBUG_DEPSGRAPH | G_DEBUG_IO
    | G_DEBUG_GHOST | G_DEBUG_WINTAB;

pub const G_FILE_AUTOPACK: i32 = 1 << 0;
pub const G_FILE_COMPRESS: i32 = 1 << 1;
pub const G_BACKGROUND_NO_DEPSGRAPH: i32 = 1 << 2;
pub const G_LIBOVERRIDE_NO_AUTO_RESYNC: i32 = 1 << 3;
pub const G_FILE_NO_UI: i32 = 1 << 10;
pub const G_FILE_RECOVER_READ: i32 = 1 << 23;
pub const G_FILE_RECOVER_WRITE: i32 = 1 << 24;
pub const G_FILE_ASSET_EDIT_FILE: i32 = 1 << 29;
pub const G_FILE_FLAG_ALL_RUNTIME: i32 = G_BACKGROUND_NO_DEPSGRAPH
    | G_LIBOVERRIDE_NO_AUTO_RESYNC | G_FILE_NO_UI | G_FILE_RECOVER_READ | G_FILE_RECOVER_WRITE;

pub const G_TRANSFORM_OBJ: i16 = 1 << 0;
pub const G_TRANSFORM_EDIT: i16 = 1 << 1;
pub const G_TRANSFORM_SEQ: i16 = 1 << 2;
pub const G_TRANSFORM_FCURVES: i16 = 1 << 3;
pub const G_TRANSFORM_WM: i16 = 1 << 4;
pub const G_TRANSFORM_CURSOR: i16 = 1 << 5;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecentFile { pub filepath: String }

#[derive(Clone, Debug, Default)]
pub struct Global {
    /// Handle/name of the active blend file's Main (upstream: `Main *main`).
    pub main: Option<String>,
    pub pr_main: Option<String>,
    pub filepath_last_image: String,
    pub filepath_last_library: String,
    pub filepath_last_blend: String,
    pub recent_files: Vec<RecentFile>,
    pub is_break: bool,
    pub background: bool,
    pub factory_startup: bool,
    pub moving: i16,
    pub is_rendering: bool,
    pub debug_value: i16,
    pub f: i32,
    pub debug: u64,
    pub fileflags: i32,
}
impl Global {
    pub fn new() -> Self { Self::default() }
    pub fn has_flag(&self, flag: i32) -> bool { self.f & flag != 0 }
    pub fn set_flag(&mut self, flag: i32, value: bool) {
        if value { self.f |= flag; } else { self.f &= !flag; }
    }
    pub fn has_debug(&self, flag: u64) -> bool { self.debug & flag != 0 }
    pub fn has_file_flag(&self, flag: i32) -> bool { self.fileflags & flag != 0 }
    /// Internet access: command-line override wins over the preference flag.
    pub fn internet_allowed(&self, pref_allows: bool) -> bool {
        if self.has_flag(G_FLAG_INTERNET_OVERRIDE_PREF_ONLINE) { return true; }
        if self.has_flag(G_FLAG_INTERNET_OVERRIDE_PREF_OFFLINE) { return false; }
        pref_allows || self.has_flag(G_FLAG_INTERNET_ALLOW)
    }
    pub fn is_moving(&self) -> bool { self.moving != 0 }
    pub fn add_recent_file(&mut self, filepath: impl Into<String>) {
        let filepath = filepath.into();
        self.recent_files.retain(|r| r.filepath != filepath);
        self.recent_files.insert(0, RecentFile { filepath });
    }
    /// Flags that survive into a written file (currently none).
    pub fn readfile_flags(&self) -> i32 { self.f & G_FLAG_ALL_READFILE }
}

/// Process-wide global, the safe analogue of upstream `extern Global G`.
pub fn global() -> &'static Mutex<Global> {
    static G: OnceLock<Mutex<Global>> = OnceLock::new();
    G.get_or_init(|| Mutex::new(Global::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_and_recent() {
        let mut g = Global::new();
        g.set_flag(G_FLAG_INTERNET_OVERRIDE_PREF_OFFLINE, true);
        assert!(!g.internet_allowed(true));
        g.set_flag(G_FLAG_INTERNET_OVERRIDE_PREF_OFFLINE, false);
        assert!(g.internet_allowed(true));
        g.add_recent_file("a.blend"); g.add_recent_file("b.blend"); g.add_recent_file("a.blend");
        assert_eq!(g.recent_files.len(), 2);
        assert_eq!(g.recent_files[0].filepath, "a.blend");
        assert_eq!(g.readfile_flags(), 0);
    }
}

//! Rust port of upstream Blender file `extern/audaspace/include/plugin/PluginManager.h`.
//!
//! The PluginManager class.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/plugin/PluginManager.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 81;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: dlopen/LoadLibrary dynamic loading in PluginManager.cpp; registry and path validation ported";

use std::sync::{Arc, Mutex};
use std::collections::HashMap;


/// `PluginManager` (upstream bases: none).
pub struct PluginManager { _private: () }
impl PluginManager {
    pub fn open_library(path: &str) -> usize {
        let path = std::path::Path::new(path);
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "so" | "dll" | "dylib") || !path.exists() { return 0; }
        let mut reg = plugin_registry().lock().unwrap();
        let id = reg.len() + 1;
        reg.insert(std::path::Path::new(path).to_string_lossy().to_string(), id);
        id
    }
    pub fn lookup_library(handle: usize, name: &str) -> usize {
        if handle == 0 || name.is_empty() { 0 } else { handle }
    }
    pub fn close_library(handle: usize) {
        plugin_registry().lock().unwrap().retain(|_, id| *id != handle);
    }
    pub fn load_plugin(path: &str) -> bool {
        Self::open_library(path) != 0
    }
    pub fn load_plugins(path: &str) {
        let dir = if path.is_empty() { ".".to_string() } else { path.to_string() };
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if matches!(path.extension().and_then(|e| e.to_str()), Some("so" | "dll" | "dylib")) {
                    Self::load_plugin(&path.to_string_lossy());
                }
            }
        }
    }
}


fn plugin_registry() -> &'static Mutex<HashMap<String, usize>> {
    static REG: std::sync::OnceLock<Mutex<HashMap<String, usize>>> = std::sync::OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_library() {
        assert_eq!(PluginManager::open_library("/nonexistent/plugin.txt"), 0);
        assert!(!PluginManager::load_plugin("/nonexistent/plugin.so"));
    }
}

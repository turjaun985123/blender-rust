//! glog verbose-logging level checks and module patterns.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/include/glog/vlog_is_on.h";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: per-call-site LogSite caching (InitVLOG3__) modelled by VlogSite struct, no global site registry";

use std::sync::atomic::{AtomicI32, Ordering};

pub const K_LOG_SITE_UNINITIALIZED: i32 = -1;
static FLAGS_V: AtomicI32 = AtomicI32::new(0);
pub fn flags_v() -> i32 { FLAGS_V.load(Ordering::SeqCst) }
pub fn set_flags_v(v: i32) { FLAGS_V.store(v, Ordering::SeqCst); }

/// VLOG_IS_ON(verboselevel) in the simple (no per-module) form.
pub fn vlog_is_on(verbose_level: i32) -> bool { flags_v() >= verbose_level }

/// Per-module levels set via SetVLOGLevel("mod=2,other=1").
#[derive(Clone, Debug, Default)]
pub struct VlogLevels { entries: Vec<(String, i32)> }
impl VlogLevels {
    pub fn new() -> Self { Self::default() }
    /// Parse a comma list of pattern=level; returns count applied.
    /// Patterns are filename globs where '*' matches any substring.
    pub fn set_vlog_level(&mut self, module_pattern: &str) -> usize {
        let mut applied = 0;
        for part in module_pattern.split(',') {
            let part = part.trim();
            if part.is_empty() { continue; }
            if let Some((pat, lvl)) = part.rsplit_once('=') {
                if let Ok(level) = lvl.trim().parse::<i32>() {
                    self.entries.retain(|(p, _)| p != pat.trim());
                    self.entries.push((pat.trim().to_string(), level));
                    applied += 1;
                }
            }
        }
        applied
    }
    /// Level for a file: longest matching pattern wins, else FLAGS_v.
    pub fn level_for(&self, filename: &str) -> i32 {
        let base = filename.rsplit('/').next().unwrap_or(filename);
        let stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base);
        let mut best: Option<(usize, i32)> = None;
        for (pat, level) in &self.entries {
            if glob_match(pat, stem) || glob_match(pat, base) {
                if best.map(|(len, _)| pat.len() > len).unwrap_or(true) {
                    best = Some((pat.len(), *level));
                }
            }
        }
        best.map(|(_, l)| l).unwrap_or_else(flags_v)
    }
    pub fn is_on(&self, filename: &str, verbose_level: i32) -> bool {
        self.level_for(filename) >= verbose_level
    }
}
/// '*' wildcard match (whole-string).
pub fn glob_match(pattern: &str, text: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == text,
        Some((head, tail)) => {
            text.starts_with(head) && text.len() >= head.len()
                && glob_match(tail, &text[head.len()..])
                || (text.len() > head.len() && glob_match(pattern, &text[1..]))
        }
    }
}
/// Cached call site (LogSite): level resolved once, then compared.
#[derive(Clone, Debug)]
pub struct VlogSite { pub filename: String, pub level: i32, resolved: Option<i32> }
impl VlogSite {
    pub fn new(filename: &str, level: i32) -> Self {
        Self { filename: filename.into(), level, resolved: None }
    }
    pub fn is_on(&mut self, levels: &VlogLevels) -> bool {
        let resolved = *self.resolved.get_or_insert_with(|| levels.level_for(&self.filename));
        resolved >= self.level
    }
    pub fn invalidate(&mut self) { self.resolved = None; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glob() {
        assert!(glob_match("foo*", "foobar"));
        assert!(glob_match("*bar", "foobar"));
        assert!(glob_match("f*r", "foobar"));
        assert!(!glob_match("baz*", "foobar"));
        assert!(glob_match("exact", "exact"));
    }
    #[test]
    fn module_levels() {
        let mut levels = VlogLevels::new();
        assert_eq!(levels.set_vlog_level("net*=2,net_http=3,bad"), 2);
        assert_eq!(levels.level_for("src/net_http.cc"), 3);
        assert_eq!(levels.level_for("src/net_tcp.cc"), 2);
        assert!(levels.is_on("src/net_tcp.cc", 2));
        assert!(!levels.is_on("src/net_tcp.cc", 3));
    }
}

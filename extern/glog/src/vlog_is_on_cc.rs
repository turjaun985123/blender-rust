//! Rust port of upstream `extern/glog/src/vlog_is_on.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/vlog_is_on.cc";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written-partial: unported C body: global VModuleInfo list mutation under lock, FLAGS_vmodule flag parsing hookup, per-callsite VLOG2Initializer caching";

// VLOG: per-module verbosity. Pattern match is fnmatch-like with '*'
// and '?' but no character classes / escaping (SafeFNMatch_ upstream).
pub fn safe_fn_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    fn go(p: &[char], t: &[char]) -> bool {
        if p.is_empty() { return t.is_empty(); }
        if p[0] == '*' {
            // collapse consecutive stars; try every split
            let rest = &p[p.iter().take_while(|c| **c == '*').count()..];
            if rest.is_empty() { return true; }
            return (0..=t.len()).any(|i| go(rest, &t[i..]));
        }
        if t.is_empty() { return false; }
        (p[0] == '?' || p[0] == t[0]) && go(&p[1..], &t[1..])
    }
    go(&p, &t)
}
#[derive(Clone, Debug)]
pub struct VModuleInfo { pub module_pattern: String, pub vlog_level: i32 }
#[derive(Clone, Debug, Default)]
pub struct VLogState {
    pub flags_v: i32,                 // FLAGS_v default level
    pub modules: Vec<VModuleInfo>,    // FLAGS_vmodule entries, in order
}
impl VLogState {
    pub fn parse_vmodule(&mut self, spec: &str) {
        // "pattern=level,pattern2=level2" ; bare pattern means level 1 upstream-ish
        for part in spec.split(',').filter(|s| !s.trim().is_empty()) {
            let part = part.trim();
            match part.rsplit_once('=') {
                Some((pat, lvl)) => if let Ok(l) = lvl.trim().parse() {
                    self.modules.push(VModuleInfo { module_pattern: pat.trim().into(), vlog_level: l });
                },
                None => self.modules.push(VModuleInfo { module_pattern: part.into(), vlog_level: 1 }),
            }
        }
    }
    /// First matching module wins (upstream list order); else FLAGS_v.
    pub fn level_for(&self, module: &str) -> i32 {
        for m in &self.modules {
            if safe_fn_match(&m.module_pattern, module) { return m.vlog_level; }
        }
        self.flags_v
    }
    pub fn vlog_is_on(&self, module: &str, level: i32) -> bool {
        level <= self.level_for(module)
    }
    /// SetVLOGLevel: returns previous effective level for the pattern.
    pub fn set_vlog_level(&mut self, module_pattern: &str, log_level: i32) -> i32 {
        let prev = self.level_for(module_pattern);
        if let Some(m) = self.modules.iter_mut().find(|m| m.module_pattern == module_pattern) {
            m.vlog_level = log_level;
        } else {
            self.modules.insert(0, VModuleInfo { module_pattern: module_pattern.into(), vlog_level: log_level });
        }
        prev
    }
}
/// Per-callsite cache (VLOG2Initializer): site level + pointer to default.
#[derive(Clone, Debug)]
pub struct VLogSite { pub module: String, pub cached_level: Option<i32> }
impl VLogSite {
    pub fn new(module: &str) -> Self { Self { module: module.into(), cached_level: None } }
    pub fn is_on(&mut self, state: &VLogState, level: i32) -> bool {
        let lvl = *self.cached_level.get_or_insert_with(|| state.level_for(&self.module));
        level <= lvl
    }
    pub fn invalidate(&mut self) { self.cached_level = None; }
}
pub fn module_name_from_file(file: &str) -> &str {
    let base = file.rsplit('/').next().unwrap_or(file);
    base.split('.').next().unwrap_or(base)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fnmatch_and_levels() {
        assert!(safe_fn_match("foo*", "foobar"));
        assert!(safe_fn_match("*bar", "foobar"));
        assert!(safe_fn_match("f?o", "foo"));
        assert!(!safe_fn_match("f?o", "fo"));
        assert!(safe_fn_match("*", ""));
        let mut st = VLogState { flags_v: 0, modules: vec![] };
        st.parse_vmodule("render*=2,io=1");
        assert!(st.vlog_is_on("render_pass", 2));
        assert!(!st.vlog_is_on("render_pass", 3));
        assert!(!st.vlog_is_on("other", 1));
        assert_eq!(st.set_vlog_level("io", 5), 1);
        assert!(st.vlog_is_on("io", 5));
        assert_eq!(module_name_from_file("a/b/render.cc"), "render");
    }
}

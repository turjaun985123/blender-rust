//! Rust port of upstream `extern/glog/src/windows/glog/vlog_is_on.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/glog/vlog_is_on.h";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: unported C body: VLOG/VLOG_IS_ON macro expansion with per-callsite static cache";

pub fn vlog_is_on(module_level: i32, level: i32) -> bool { level <= module_level }
#[derive(Clone, Debug)]
pub struct VLogSite { pub file: String, pub cached_level: Option<i32> }
impl VLogSite {
    pub fn new(file: &str) -> Self { Self { file: file.into(), cached_level: None } }
    pub fn is_on<F: Fn(&str) -> i32>(&mut self, level: i32, lookup: F) -> bool {
        let lvl = *self.cached_level.get_or_insert_with(|| lookup(&self.file));
        vlog_is_on(lvl, level)
    }
}
pub const FLAGS_V: &str = "v";
pub const FLAGS_VMODULE: &str = "vmodule";
pub fn module_from_file(file: &str) -> &str {
    let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
    base.split('.').next().unwrap_or(base)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn vlog() {
        assert!(vlog_is_on(2, 2) && !vlog_is_on(2, 3));
        let mut site = VLogSite::new("src\\render.cc");
        assert!(site.is_on(1, |_| 2));
        assert_eq!(module_from_file("src\\render.cc"), "render");
    }
}

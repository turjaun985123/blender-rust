//! Port of upstream Blender `source/blender/draw/intern/draw_attributes.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_attributes.cc";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

//! Attribute request set operations with the GPU attribute cap.

use std::collections::BTreeSet;

pub type AttributeSet = BTreeSet<String>;
/// Stand-in for GPU_MAX_ATTR; callers pass the real cap where it matters.
pub const GPU_MAX_ATTR: usize = 16;

pub fn drw_attributes_merge(dst: &mut AttributeSet, src: &AttributeSet) {
    for name in src { dst.insert(name.clone()); }
}

/// Return true if all requests in `b` are in `a`.
pub fn drw_attributes_overlap(a: &AttributeSet, b: &AttributeSet) -> bool {
    for req in b {
        if !a.contains(req) { return false; }
    }
    true
}

pub fn drw_attributes_add_request(attrs: &mut AttributeSet, name: &str) {
    if attrs.len() >= GPU_MAX_ATTR { return; }
    attrs.insert(name.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn operations() {
        let mut dst = AttributeSet::new();
        let src: AttributeSet = ["x".to_string(), "y".to_string()].into_iter().collect();
        drw_attributes_merge(&mut dst, &src);
        assert!(drw_attributes_overlap(&dst, &src));
        assert!(!drw_attributes_overlap(&src, &dst) || dst.len() == src.len());
        let mut full: AttributeSet = (0..GPU_MAX_ATTR).map(|i| i.to_string()).collect();
        drw_attributes_add_request(&mut full, "overflow");
        assert_eq!(full.len(), GPU_MAX_ATTR);
    }
}

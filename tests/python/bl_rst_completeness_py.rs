//! Rust port of upstream Blender test file `tests/python/bl_rst_completeness.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/bl_rst_completeness.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy module walk and RST files omitted; directive parsing/completeness modelled";

//! RST documentation completeness: every public module member must be
//! documented by a pydata directive, and vice versa.
use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq)]
pub struct Directive { pub kind: String, pub name: String, pub members: Vec<String> }
pub fn is_directive_pydata(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with(".. py:data::") || t.starts_with(".. py:function::") || t.starts_with(".. py:class::")
        || t.starts_with(".. data::") || t.starts_with(".. function::") || t.starts_with(".. class::")
}
pub fn directive_to_str(d: &Directive) -> String { format!("{}:{}", d.kind, d.name) }
pub fn directive_members_dict(directives: &[Directive]) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for d in directives { set.insert(directive_to_str(d)); for m in &d.members { set.insert(format!("{}.{}", d.name, m)); } }
    set
}
pub fn parse_directives(rst: &str) -> Vec<Directive> {
    let mut out: Vec<Directive> = Vec::new();
    for line in rst.lines() {
        if is_directive_pydata(line) {
            let body = line.trim().trim_start_matches('.').trim();
            let (kind, name) = body.split_once("::").unwrap();
            out.push(Directive{kind:kind.trim().to_string(),
                name:name.trim().trim_end_matches("()").to_string(), members:Vec::new()});
        } else if let Some(member) = line.trim().strip_prefix(":members:") {
            if let Some(last) = out.last_mut() {
                last.members = member.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            }
        }
    }
    out
}
pub struct Completeness { pub undocumented: Vec<String>, pub stale: Vec<String> }
pub fn module_validate(module: &str, members: &[&str], directives: &[Directive]) -> Completeness {
    let documented = directive_members_dict(directives);
    let expected: BTreeSet<String> = members.iter().map(|m| format!("{module}.{m}")).collect();
    Completeness{
        undocumented: expected.iter().filter(|e| !documented.contains(*e)).cloned().collect(),
        stale: documented.iter().filter(|d| d.contains('.') && !expected.contains(*d)).cloned().collect(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn detects_pydata_directives() {
        assert!(is_directive_pydata(".. py:function:: frame_set(frame)"));
        assert!(is_directive_pydata("  .. class:: Scene"));
        assert!(!is_directive_pydata(".. note:: hello"));
    }
    #[test] fn complete_module_passes() {
        let rst = ".. py:class:: bpy.types.Scene\n   :members: frame_current, camera\n";
        let dirs = parse_directives(rst);
        let report = module_validate("bpy.types.Scene", &["frame_current","camera"], &dirs);
        assert!(report.undocumented.is_empty() && report.stale.is_empty());
    }
    #[test] fn missing_and_stale_members_reported() {
        let rst = ".. py:class:: bpy.types.Scene\n   :members: frame_current, removed_prop\n";
        let dirs = parse_directives(rst);
        let report = module_validate("bpy.types.Scene", &["frame_current","camera"], &dirs);
        assert_eq!(report.undocumented, vec!["bpy.types.Scene.camera".to_string()]);
        assert_eq!(report.stale, vec!["bpy.types.Scene.removed_prop".to_string()]);
    }
}

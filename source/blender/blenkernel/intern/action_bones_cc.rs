//! Rust port of upstream Blender file `source/blender/blenkernel/intern/action_bones.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Find action F-Curves that animate pose bones. Omissions: DNA
//! bAction/animrig slot storage; quoted-substring bone extraction and
//! callback iteration ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/action_bones.cc";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial";


pub const MAXBONENAME: usize = 64;
#[derive(Clone, Debug, Default)]
pub struct FCurve { pub rna_path: String, pub array_index: i32 }
impl FCurve { pub fn new(rna_path: &str) -> Self {
    Self { rna_path: rna_path.into(), array_index: 0 } } }
/// Extract the quoted substring after `prefix` (BLI_str_quoted_substr):
/// for `pose.bones["Bone"].location` with prefix `pose.bones[` -> `Bone`.
pub fn str_quoted_substr(s: &str, prefix: &str) -> Option<String> {
    let start = s.find(prefix)? + prefix.len();
    let rest = &s[start..];
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    let name = &rest[..end];
    if name.len() >= MAXBONENAME { return None; }
    Some(name.to_string())
}
pub fn bone_name_from_rna_path(rna_path: &str) -> Option<String> {
    str_quoted_substr(rna_path, "pose.bones[")
}
/// BKE_action_find_fcurves_with_bones (const overload): invoke callback
/// for every F-Curve in the slot whose path targets a pose bone.
pub fn find_fcurves_with_bones<F: FnMut(&FCurve, &str)>(fcurves: &[FCurve], mut callback: F) {
    for fcu in fcurves {
        if let Some(bone_name) = bone_name_from_rna_path(&fcu.rna_path) {
            callback(fcu, &bone_name);
        }
    }
}
/// Mutable overload: same search, callback may mutate the F-Curve.
pub fn find_fcurves_with_bones_mut<F: FnMut(&mut FCurve, &str)>(
    fcurves: &mut [FCurve], mut callback: F) {
    for fcu in fcurves.iter_mut() {
        if let Some(bone_name) = bone_name_from_rna_path(&fcu.rna_path.clone()) {
            callback(fcu, &bone_name);
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn finds_bone_fcurves() {
        let fcurves = vec![
            FCurve::new("pose.bones[\"Spine\"].location"),
            FCurve::new("location"),
            FCurve::new("pose.bones[\"Arm.L\"].rotation_euler"),
        ];
        let mut found = Vec::new();
        find_fcurves_with_bones(&fcurves, |_, bone| found.push(bone.to_string()));
        assert_eq!(found, vec!["Spine".to_string(), "Arm.L".to_string()]);
        assert_eq!(bone_name_from_rna_path("pose.bones[Spine].location"), None);
    }
}

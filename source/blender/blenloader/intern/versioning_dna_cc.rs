//! Rust port of upstream `source/blender/blenloader/intern/versioning_dna.cc`.
//!
//! Apply edits to DNA at load time so old files behave as if written with
//! new struct/member names: the loaded SDNA is patched in place before any
//! struct is reconstructed, so the rest of the loader only sees current
//! names.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_dna.cc";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

/// Stand-in for one SDNA struct definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SdnaStruct {
    pub name: String,
    /// (type name, member name) pairs, as in DNA.
    pub members: Vec<(String, String)>,
}

/// Stand-in for `SDNA` (DNA_sdna_types.h): the struct table read from file.
#[derive(Debug, Clone, Default)]
pub struct Sdna {
    pub structs: Vec<SdnaStruct>,
}

impl Sdna {
    pub fn find_struct_mut(&mut self, name: &str) -> Option<&mut SdnaStruct> {
        self.structs.iter_mut().find(|s| s.name == name)
    }
    pub fn has_struct(&self, name: &str) -> bool {
        self.structs.iter().any(|s| s.name == name)
    }
}

/// `DNA_sdna_patch_struct_by_name`: rename a struct; no-op if absent or if
/// the new name already exists (patching must never create duplicates).
pub fn dna_sdna_patch_struct_by_name(sdna: &mut Sdna, old_name: &str, new_name: &str) -> bool {
    if sdna.has_struct(new_name) {
        return false;
    }
    match sdna.find_struct_mut(old_name) {
        Some(s) => {
            s.name = new_name.to_string();
            // Member types referencing the old struct name follow the rename.
            for st in sdna.structs.iter_mut() {
                for (ty, _) in st.members.iter_mut() {
                    if ty == old_name {
                        *ty = new_name.to_string();
                    }
                }
            }
            true
        }
        None => false,
    }
}

/// `DNA_sdna_patch_struct_member_by_name`: rename one member of a struct.
pub fn dna_sdna_patch_struct_member_by_name(
    sdna: &mut Sdna,
    struct_name: &str,
    old_member: &str,
    new_member: &str,
) -> bool {
    match sdna.find_struct_mut(struct_name) {
        Some(s) => {
            if s.members.iter().any(|(_, m)| m == new_member) {
                return false;
            }
            for (_, m) in s.members.iter_mut() {
                if m == old_member {
                    *m = new_member.to_string();
                    return true;
                }
            }
            false
        }
        None => false,
    }
}

/// `DNA_VERSION_ATLEAST(ver, subver)` from the original.
pub fn dna_version_at_least(versionfile: i32, subversionfile: i32, ver: i32, subver: i32) -> bool {
    versionfile > ver || (versionfile == ver && subversionfile >= subver)
}

/// Struct renames for the experimental closure/bundle nodes renamed before
/// the feature became official (< 500.51). Read-only compatibility: old
/// files load, but nothing is written back under the old names.
const CLOSURE_BUNDLE_RENAMES: &[(&str, &str)] = &[
    ("NodeGeometryClosureInput", "NodeClosureInput"),
    ("NodeGeometryClosureInputItem", "NodeClosureInputItem"),
    ("NodeGeometryClosureOutputItem", "NodeClosureOutputItem"),
    ("NodeGeometryClosureInputItems", "NodeClosureInputItems"),
    ("NodeGeometryClosureOutputItems", "NodeClosureOutputItems"),
    ("NodeGeometryClosureOutput", "NodeClosureOutput"),
    ("NodeGeometryEvaluateClosureInputItem", "NodeEvaluateClosureInputItem"),
    ("NodeGeometryEvaluateClosureOutputItem", "NodeEvaluateClosureOutputItem"),
    ("NodeGeometryEvaluateClosureInputItems", "NodeEvaluateClosureInputItems"),
    ("NodeGeometryEvaluateClosureOutputItems", "NodeEvaluateClosureOutputItems"),
    ("NodeGeometryEvaluateClosure", "NodeEvaluateClosure"),
    ("NodeGeometryCombineBundleItem", "NodeCombineBundleItem"),
    ("NodeGeometryCombineBundle", "NodeCombineBundle"),
    ("NodeGeometrySeparateBundleItem", "NodeSeparateBundleItem"),
    ("NodeGeometrySeparateBundle", "NodeSeparateBundle"),
];

/// `blo_do_versions_dna`: patch the file's SDNA up to current names.
/// Returns the number of patches actually applied (for logging/tests).
pub fn blo_do_versions_dna(sdna: &mut Sdna, versionfile: i32, subversionfile: i32) -> usize {
    let mut applied = 0;
    if !dna_version_at_least(versionfile, subversionfile, 280, 2) {
        // Files from the 'blender2.8' branch, Oct 2016 – Nov 2017
        // (>= 280.0 and < 280.2): SceneLayer became ViewLayer.
        if versionfile >= 280 {
            applied += dna_sdna_patch_struct_by_name(sdna, "SceneLayer", "ViewLayer") as usize;
            for (st, old, new) in [
                ("FileGlobal", "cur_render_layer", "cur_view_layer"),
                ("ParticleEditSettings", "scene_layer", "view_layer"),
                ("Scene", "active_layer", "active_view_layer"),
                ("Scene", "render_layers", "view_layers"),
                ("WorkSpace", "render_layer", "view_layer"),
            ] {
                applied += dna_sdna_patch_struct_member_by_name(sdna, st, old, new) as usize;
            }
        }
    }
    if !dna_version_at_least(versionfile, subversionfile, 500, 51) {
        for (old, new) in CLOSURE_BUNDLE_RENAMES {
            applied += dna_sdna_patch_struct_by_name(sdna, old, new) as usize;
        }
    }
    applied
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sdna_with(names: &[&str]) -> Sdna {
        Sdna {
            structs: names
                .iter()
                .map(|n| SdnaStruct { name: n.to_string(), members: Vec::new() })
                .collect(),
        }
    }

    #[test]
    fn scene_layer_renamed_only_in_branch_window() {
        let mut sdna = sdna_with(&["SceneLayer"]);
        sdna.structs.push(SdnaStruct {
            name: "Scene".into(),
            members: vec![("SceneLayer".into(), "active_layer".into())],
        });
        assert_eq!(blo_do_versions_dna(&mut sdna, 280, 1), 2);
        assert!(sdna.has_struct("ViewLayer"));
        assert_eq!(sdna.structs[1].members[0], ("ViewLayer".into(), "active_view_layer".into()));
        // 279 files never had SceneLayer; 280.2+ already use ViewLayer.
        let mut old = sdna_with(&["SceneLayer"]);
        blo_do_versions_dna(&mut old, 279, 0);
        assert!(old.has_struct("SceneLayer"));
    }

    #[test]
    fn closure_renames_gate_at_500_51() {
        let mut sdna = sdna_with(&["NodeGeometryClosureInput", "NodeGeometrySeparateBundle"]);
        assert_eq!(blo_do_versions_dna(&mut sdna, 500, 50), 2);
        assert!(sdna.has_struct("NodeClosureInput"));
        let mut current = sdna_with(&["NodeGeometryClosureInput"]);
        assert_eq!(blo_do_versions_dna(&mut current, 500, 51), 0);
    }

    #[test]
    fn patch_never_duplicates() {
        let mut sdna = sdna_with(&["SceneLayer", "ViewLayer"]);
        assert!(!dna_sdna_patch_struct_by_name(&mut sdna, "SceneLayer", "ViewLayer"));
    }
}

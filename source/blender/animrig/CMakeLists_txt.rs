//! Rust port of upstream Blender file `source/blender/animrig/CMakeLists.txt` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

// Build description mirrored as data (no build is run from this file).
pub const LIBRARY_NAME:&str="bf_animrig";
pub const LIBRARY_ALIAS:&str="bf::animrig";
pub const INCLUDE_DIRS:&[&str]=&[".","intern","../editors/include","../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS:&[&str]=&[];
pub const SOURCES:&[&str]=&[
    "intern/action.cc","intern/action_iterators.cc","intern/action_legacy.cc",
    "intern/action_runtime.cc","intern/action_selection.cc","intern/anim_rna.cc",
    "intern/animdata.cc","intern/armature.cc","intern/bone_collections.cc",
    "intern/bonecolor.cc","intern/driver.cc","intern/evaluation.cc","intern/fcurve.cc",
    "intern/keyframing.cc","intern/keyframing_auto.cc","intern/keyingsets.cc",
    "intern/nla.cc","intern/pose.cc","intern/versioning.cc","intern/visualkey.cc"];
pub const HEADERS:&[&str]=&[
    "ANIM_action.hh","ANIM_action_iterators.hh","ANIM_action_legacy.hh","ANIM_animdata.hh",
    "ANIM_armature.hh","ANIM_armature_iter.hh","ANIM_bone_collections.hh","ANIM_bonecolor.hh",
    "ANIM_driver.hh","ANIM_evaluation.hh","ANIM_fcurve.hh","ANIM_keyframing.hh",
    "ANIM_keyingsets.hh","ANIM_nla.hh","ANIM_pose.hh","ANIM_rna.hh","ANIM_versioning.hh",
    "ANIM_visualkey.hh","intern/action_runtime.hh","intern/bone_collections_internal.hh",
    "intern/evaluation_internal.hh"];
pub const LINK_LIBRARIES:&[&str]=&["bf::blenkernel","bf::blenlib","bf::blenloader",
    "bf::blentranslation","bf::depsgraph","bf::dna","bf::intern::guardedalloc",
    "bf::intern::clog","bf::windowmanager"];
pub const PRIVATE_LIBRARIES:&[&str]=&["bf::blenkernel","bf::blenloader","bf::blentranslation",
    "bf::depsgraph","bf::intern::guardedalloc","bf::intern::clog","bf::windowmanager"];
pub const TEST_SOURCES:&[&str]=&[
    "intern/action_iterators_test.cc","intern/action_legacy_test.cc","intern/action_test.cc",
    "intern/anim_rna_test.cc","intern/animdata_test.cc","intern/bone_collections_test.cc",
    "intern/evaluation_test.cc","intern/keyframing_test.cc","intern/nla_test.cc",
    "intern/pose_test.cc","intern/versioning_test.cc"];
pub const TEST_LIBRARY_NAME:&str="animrig";
pub fn all_sources()->Vec<&'static str>{
    SOURCES.iter().chain(HEADERS).copied().collect() }
pub fn cmake_lists_text(with_gtests:bool)->String{
    let mut out=String::new();
    out.push_str("set(INC\n");
    for d in INCLUDE_DIRS{out.push_str(&format!("  {d}\n"));}
    out.push_str(")\nset(SRC\n");
    for s in all_sources(){out.push_str(&format!("  {s}\n"));}
    out.push_str(")\nset(LIB\n");
    for l in LINK_LIBRARIES{out.push_str(&format!("  {l}\n"));}
    out.push_str(&format!(")\nblender_add_lib({LIBRARY_NAME} \"${{SRC}}\" \"${{INC}}\" \"\" \"${{LIB}}\")\n"));
    out.push_str(&format!("add_library({LIBRARY_ALIAS} ALIAS {LIBRARY_NAME})\n"));
    if with_gtests{out.push_str("set(TEST_SRC\n");
        for s in TEST_SOURCES{out.push_str(&format!("  {s}\n"));}
        out.push_str(")\n"); }
    out }
#[cfg(test)] mod tests{use super::*;
    #[test] fn manifest_counts(){assert_eq!(SOURCES.len(),20);
        assert_eq!(HEADERS.len(),21); assert_eq!(TEST_SOURCES.len(),11);
        assert!(cmake_lists_text(true).contains("bf::animrig"));}
}


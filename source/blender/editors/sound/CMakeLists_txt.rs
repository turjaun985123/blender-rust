//! Build manifest for the sound editor library `bf_editor_sound`.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sound/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";
pub const LIBRARY: &str = "bf_editor_sound";
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["sound_ops.cc", "sound_intern.hh"];
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::depsgraph", "bf::dna",
    "bf::intern::guardedalloc", "bf::sequencer", "bf::windowmanager",
    "bf::dependencies::optional::audaspace",
];
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
pub fn definitions(with_ffmpeg: bool, with_sndfile: bool) -> Vec<&'static str> {
    let mut v = Vec::new();
    if with_ffmpeg { v.push("WITH_FFMPEG"); }
    if with_sndfile { v.push("WITH_SNDFILE"); }
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn manifest() {
        assert_eq!(SOURCES.len(), 2); assert_eq!(LIBRARIES.len(), 8);
        assert_eq!(definitions(true, false), vec!["WITH_FFMPEG"]);
        assert!(definitions(false, false).is_empty());
    }
}

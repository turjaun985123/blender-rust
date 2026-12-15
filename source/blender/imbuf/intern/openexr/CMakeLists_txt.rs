//! Build description for `bf_imbuf_openexr`, as data.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/openexr/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_imbuf_openexr";
pub const INCLUDE_DIRS: &[&str] = &[".", "..", "../..", "../../../../../intern/utfconv"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["openexr_api.cpp","openexr_api.h"];
pub const LIBRARIES: &[&str] = &["bf::blenkernel","bf::blenlib","bf::dna","bf::intern::guardedalloc","bf::intern::clog","bf::dependencies::openexr"];
#[cfg(test)] mod tests { use super::*;
    #[test] fn manifest(){ assert_eq!(SOURCES.len(),2);
        assert!(LIBRARIES.contains(&"bf::dependencies::openexr")); } }

//! Build description for `bf_imbuf_openimageio`, as data.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/oiio/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "bf_imbuf_openimageio";
pub const INCLUDE_DIRS: &[&str] = &[".", "..", "../..", "../../../../../intern/utfconv"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["openimageio_api.h","openimageio_support.hh","openimageio_api.cpp","openimageio_support.cc"];
pub const LIBRARIES: &[&str] = &["bf::blenkernel","bf::blenlib","bf::dna","bf::intern::guardedalloc","bf::intern::clog","bf::dependencies::openimageio","bf::dependencies::openexr","bf::dependencies::optional::pugixml"];
#[cfg(test)] mod tests { use super::*;
    #[test] fn manifest(){ assert_eq!(SOURCES.len(),4);
        assert!(LIBRARIES.contains(&"bf::dependencies::openimageio")); } }

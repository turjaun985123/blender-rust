//! Rust mirror of upstream `intern/cycles/scene/image_oiio.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_oiio.h";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written-partial: OpenImageIO ImageInput held as path/cache-handle record only";

//! OIIO image loader declaration.
pub const OIIO_CACHE_LIMIT: usize = 128;
/// `OIIOImageLoader` record; the cached `ImageInput` handle is a
/// stand-in flag plus resolved texture-cache path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OiioImageLoader {
    pub original_filepath: String,
    pub texture_cache_filepath: String,
    pub texture_cache_file_handle_open: bool,
    pub texture_cache_file_handle_failed: bool,
}
impl OiioImageLoader {
    pub fn new(filepath: impl Into<String>) -> Self {
        Self { original_filepath: filepath.into(), ..Default::default() }
    }
    /// Effective path: texture-cache file when present, else original.
    pub fn get_filepath(&self) -> &str {
        if self.texture_cache_filepath.is_empty() {
            &self.original_filepath
        } else { &self.texture_cache_filepath }
    }
    pub fn name(&self) -> String { self.original_filepath.clone() }
    pub fn equals(&self, other: &OiioImageLoader) -> bool {
        self.original_filepath == other.original_filepath
    }
    pub fn loader_kind(&self) -> &'static str { "oiio" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filepath_fallback() {
        let mut l = OiioImageLoader::new("/a/b.exr");
        assert_eq!(l.get_filepath(), "/a/b.exr");
        l.texture_cache_filepath = "/cache/b.tx".into();
        assert_eq!(l.get_filepath(), "/cache/b.tx");
        assert!(l.equals(&OiioImageLoader::new("/a/b.exr")));
        assert_eq!(OIIO_CACHE_LIMIT, 128);
    }
}

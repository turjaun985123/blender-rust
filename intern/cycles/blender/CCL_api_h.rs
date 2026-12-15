//! Public C++ API surface between Blender and the Cycles integration.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/CCL_api.h";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

/// Blender `Image` stand-in (DNA type upstream).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Image {
    pub name: String,
    pub filepath: String,
}

/// Opaque handle of the `_cycles` Python module object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PythonModule(pub usize);

pub trait CclApi {
    /// Create the Python module `_cycles` used by the add-on.
    fn ccl_python_module_init(&mut self) -> PythonModule;
    fn ccl_log_init(&mut self);
    fn ccl_implicit_sharing_init(&mut self);
    /// Resolve the `.tx` texture-cache path for an image, if cached.
    /// Returns the resolved path in `r_tx_filepath` on success.
    fn ccl_resolve_texture_cache(&mut self, image: &Image, filepath: &str,
        texture_cache_directory: &str, r_tx_filepath: &mut String) -> bool;
    /// Generate the `.tx` cache; `cancel` is polled when provided.
    fn ccl_generate_texture_cache(&mut self, image: &Image, filepath: &str,
        texture_cache_directory: &str,
        cancel: Option<&dyn Fn() -> bool>) -> bool;
}

impl dyn CclApi {
    /// Default-argument form: empty cache directory, no cancel callback.
    pub fn generate_texture_cache_default(&mut self, image: &Image,
                                          filepath: &str) -> bool {
        self.ccl_generate_texture_cache(image, filepath, "", None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Stub;
    impl CclApi for Stub {
        fn ccl_python_module_init(&mut self) -> PythonModule { PythonModule(1) }
        fn ccl_log_init(&mut self) {}
        fn ccl_implicit_sharing_init(&mut self) {}
        fn ccl_resolve_texture_cache(&mut self, _i: &Image, _f: &str,
            _d: &str, out: &mut String) -> bool { out.push_str("a.tx"); true }
        fn ccl_generate_texture_cache(&mut self, _i: &Image, _f: &str,
            _d: &str, _c: Option<&dyn Fn() -> bool>) -> bool { true }
    }
    #[test]
    fn api_surface() {
        let mut api = Stub;
        assert_eq!(api.ccl_python_module_init(), PythonModule(1));
        let image = Image::default();
        let mut out = String::new();
        assert!(api.ccl_resolve_texture_cache(&image, "a.png", "", &mut out));
        assert_eq!(out, "a.tx");
    }
}

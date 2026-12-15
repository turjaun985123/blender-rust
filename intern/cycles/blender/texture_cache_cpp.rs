//! Texture-cache (.tx) resolution/generation entry points exposed to the
//! host. Own-word mirror: the maketx machinery is a caller-supplied trait.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/texture_cache.cpp";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageAlphaType { #[default] Straight, Premultiplied, ChannelPacked, None }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageFormat { #[default] Plain }

/// Host image stand-in: only colorspace name and alpha mode are consulted.
#[derive(Clone, Debug, Default)]
pub struct Image { pub colorspace_name: String, pub alpha_mode: ImageAlphaType }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: u32, pub height: u32, pub channels: u32,
    pub colorspace: String, pub alpha_type: ImageAlphaType,
}

/// The .tx resolver/generator seam (upstream image_maketx utilities).
pub trait TxBackend {
    /// Returns validity and fills the cache path + metadata when known.
    fn resolve_tx(&self, filepath: &str, cache_dir: &str, colorspace: &str,
                  alpha: ImageAlphaType, format: ImageFormat)
                  -> (bool, String, ImageMetaData);
    fn make_tx(&self, filepath: &str, tx_filepath: &str, colorspace: &str,
               alpha: ImageAlphaType, format: ImageFormat,
               cancel: &dyn Fn() -> bool) -> bool;
}

/// Resolve where the cached texture for `image` lives; true when a valid
/// cache file already exists. The path is returned either way when known.
pub fn ccl_resolve_texture_cache<B: TxBackend>(
    backend: &B, image: &Image, filepath: &str, cache_dir: &str,
    r_tx_filepath: &mut String) -> bool {
    let (valid, path, _meta) = backend.resolve_tx(
        filepath, cache_dir, &image.colorspace_name, image.alpha_mode, ImageFormat::Plain);
    *r_tx_filepath = path;
    valid
}

/// Generate the cache file if needed: already-valid is success, an
/// unresolvable destination is failure, otherwise generation runs with
/// the caller's cancellation probe.
pub fn ccl_generate_texture_cache<B: TxBackend>(
    backend: &B, image: &Image, filepath: &str, cache_dir: &str,
    cancel: &dyn Fn() -> bool) -> bool {
    let (valid, tx_filepath, _meta) = backend.resolve_tx(
        filepath, cache_dir, &image.colorspace_name, image.alpha_mode, ImageFormat::Plain);
    if valid { return true; }
    if tx_filepath.is_empty() { return false; }
    backend.make_tx(filepath, &tx_filepath, &image.colorspace_name,
                    image.alpha_mode, ImageFormat::Plain, cancel)
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Fake { valid: bool, path: String, made: std::cell::Cell<bool> }
    impl TxBackend for Fake {
        fn resolve_tx(&self, _: &str, _: &str, _: &str, _: ImageAlphaType, _: ImageFormat)
            -> (bool, String, ImageMetaData) { (self.valid, self.path.clone(), Default::default()) }
        fn make_tx(&self, _: &str, _: &str, _: &str, _: ImageAlphaType, _: ImageFormat,
                   cancel: &dyn Fn() -> bool) -> bool { self.made.set(true); !cancel() }
    }
    fn img() -> Image { Image { colorspace_name: "sRGB".into(), ..Default::default() } }
    #[test] fn valid_cache_short_circuits() {
        let f = Fake { valid: true, path: "/c/a.tx".into(), made: Default::default() };
        assert!(ccl_generate_texture_cache(&f, &img(), "a.png", "/c", &|| false));
        assert!(!f.made.get());
    }
    #[test] fn empty_destination_fails_and_missing_generates() {
        let f = Fake { valid: false, path: String::new(), made: Default::default() };
        assert!(!ccl_generate_texture_cache(&f, &img(), "a.png", "/c", &|| false));
        let f = Fake { valid: false, path: "/c/a.tx".into(), made: Default::default() };
        assert!(ccl_generate_texture_cache(&f, &img(), "a.png", "/c", &|| false) && f.made.get());
        let mut out = String::new();
        assert!(!ccl_resolve_texture_cache(&f, &img(), "a.png", "/c", &mut out) && out == "/c/a.tx");
    }
}

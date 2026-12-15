//! Rust equivalent of upstream `source/blender/imbuf/IMB_thumbs.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_thumbs.hh";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written-partial: thumbnail generation/IO behind ThumbProvider trait; sizes, cancellation, hashing and path rules implemented (hash is FNV-1a hex, not the spec MD5)";

//! Thumbnail creation/retrieval per the freedesktop Thumbnail Management
//! Standard (except the direct source, which bypasses the standard).
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum ThumbSize { #[default] Normal = 0, Large = 1, Fail = 2 }
impl ThumbSize {
    /// Maximum thumbnail dimension in pixels (128 normal, 256 large).
    pub fn max_dimension(self) -> u32 {
        match self { Self::Normal => 128, Self::Large => 256, Self::Fail => 0 }
    }
    pub fn dir_name(self) -> &'static str {
        match self { Self::Normal => "normal", Self::Large => "large", Self::Fail => "fail" }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum ThumbSource {
    #[default] Image = 0, Movie = 1, Blend = 2, Font = 3, ObjectIo = 4,
    /// Path refers to the thumbnail itself; standard not used.
    Direct = 5,
}

#[derive(Default)]
pub struct ThumbCancellationToken { cancelled: AtomicBool }
impl ThumbCancellationToken {
    pub fn new() -> Self { Self::default() }
    pub fn cancel(&self) { self.cancelled.store(true, Ordering::Release); }
    pub fn reset(&self) { self.cancelled.store(false, Ordering::Release); }
    pub fn is_cancelled(&self) -> bool { self.cancelled.load(Ordering::Acquire) }
}

/// Don't generate thumbs for images bigger than this (100 MB).
pub const THUMB_SIZE_MAX: u64 = 100 * 1024 * 1024;
pub const PREVIEW_RENDER_DEFAULT_HEIGHT: u32 = 128;
pub const PREVIEW_RENDER_LARGE_HEIGHT: u32 = 256;
pub const THUMB_DEFAULT_HASH: &str = "00000000000000000000000000000000";

/// Fit (w, h) inside the thumbnail size, preserving aspect; never upscale.
pub fn thumb_fit_dimensions(w: u32, h: u32, size: ThumbSize) -> (u32, u32) {
    let max = size.max_dimension();
    if w == 0 || h == 0 || max == 0 { return (0, 0); }
    if w <= max && h <= max { return (w, h); }
    if w >= h { (max, ((h as u64 * max as u64) / w as u64).max(1) as u32) }
    else { (((w as u64 * max as u64) / h as u64).max(1) as u32, max) }
}
pub fn thumb_should_generate(file_size: u64) -> bool { file_size <= THUMB_SIZE_MAX }

/// 32-hex-digit hash of a URI for the thumbnail file name.
pub fn thumb_uri_hash(uri: &str) -> String {
    // FNV-1a 128-bit (two seeded 64-bit lanes); deterministic stand-in.
    let mut out = String::with_capacity(32);
    for seed in [0xcbf29ce484222325u64, 0x84222325cbf29ce4u64] {
        let mut hash = seed;
        for byte in uri.bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        out.push_str(&format!("{hash:016x}"));
    }
    out
}
pub fn thumb_file_uri(filepath: &str) -> String {
    if filepath.starts_with("file://") { filepath.to_owned() }
    else { format!("file://{filepath}") }
}
/// Cache path: `<cache_dir>/thumbnails/<size>/<hash>.png`.
pub fn thumb_cache_path(cache_dir: &str, filepath: &str, size: ThumbSize) -> String {
    format!("{}/thumbnails/{}/{}.png", cache_dir.trim_end_matches('/'),
            size.dir_name(), thumb_uri_hash(&thumb_file_uri(filepath)))
}
/// Split a library path `/a/b.blend/Material/MyMaterial` into
/// (file, group, id) when it contains a `.blend/` segment.
pub fn thumb_split_lib_path(path: &str) -> Option<(&str, &str, &str)> {
    let idx = path.find(".blend/")?;
    let file = &path[..idx + 6];
    let rest = &path[idx + 7..];
    let (group, id) = rest.split_once('/')?;
    Some((file, group, id))
}

/// Backend that actually renders/loads thumbnails.
pub trait ThumbProvider {
    type Image;
    fn create(&mut self, filepath: &str, size: ThumbSize, source: ThumbSource)
        -> Option<Self::Image>;
    fn read(&mut self, file_or_lib_path: &str, size: ThumbSize) -> Option<Self::Image>;
    fn delete(&mut self, file_or_lib_path: &str, size: ThumbSize);
    fn load_blend(&mut self, blen_path: &str, group: &str, id: &str)
        -> Option<Self::Image>;
    fn load_font(&mut self, filepath: &str, x: u32, y: u32) -> Option<Self::Image>;
}
/// Create if necessary, honoring cancellation; existing thumb wins.
pub fn imb_thumb_manage<P: ThumbProvider>(provider: &mut P, path: &str,
        size: ThumbSize, source: ThumbSource,
        cancel: Option<&ThumbCancellationToken>) -> Option<P::Image> {
    if let Some(existing) = provider.read(path, size) { return Some(existing); }
    if cancel.map(|c| c.is_cancelled()).unwrap_or(false) { return None; }
    if source == ThumbSource::Direct { return None; }
    provider.create(path, size, source)
}

/// Per-path thumbnail locks.
static THUMB_PATH_LOCKS: Mutex<Option<HashSet<String>>> = Mutex::new(None);
pub fn imb_thumb_path_lock(path: &str) {
    let mut guard = THUMB_PATH_LOCKS.lock().unwrap();
    guard.get_or_insert_with(HashSet::new).insert(path.to_owned());
}
pub fn imb_thumb_path_unlock(path: &str) {
    if let Some(set) = THUMB_PATH_LOCKS.lock().unwrap().as_mut() { set.remove(path); }
}
pub fn imb_thumb_path_is_locked(path: &str) -> bool {
    THUMB_PATH_LOCKS.lock().unwrap().as_ref()
        .map(|s| s.contains(path)).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sizes_and_paths() {
        assert_eq!(thumb_fit_dimensions(512, 256, ThumbSize::Normal), (128, 64));
        assert_eq!(thumb_fit_dimensions(64, 64, ThumbSize::Large), (64, 64));
        assert_eq!(thumb_uri_hash("file:///a.png").len(), 32);
        assert!(thumb_cache_path("/cache", "/a.png", ThumbSize::Large)
            .starts_with("/cache/thumbnails/large/"));
        assert_eq!(thumb_split_lib_path("/a/b.blend/Material/Mat"),
                   Some(("/a/b.blend", "Material", "Mat")));
        let token = ThumbCancellationToken::new();
        token.cancel(); assert!(token.is_cancelled());
        token.reset(); assert!(!token.is_cancelled());
    }
}

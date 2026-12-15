//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KTX2 texture encoding on export.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/ktx.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctypes KTX bridge (bf_intern_ktx_bridge) loading/calls omitted (signature, pixel rescaling and encode policy modelled over plain data)";

pub const LIBRARY_NAME: &str = "bf_intern_ktx_bridge";
pub const LIBRARY_DISPLAY: &str = "KTX";
pub const SETTINGS_KEY: &str = "ktx_encoder";
pub const DEFAULT_QUALITY: i32 = 80;
pub const COMPRESS_MIN: i32 = 0;
pub const COMPRESS_MAX: i32 = 22;

/// encodeToFile(filename, pixels, width, height, channels, quality,
/// is_data, use_uastc, compress) -> ktx_error_code_e.
pub const BRIDGE_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("encodeToFile", "int",
     &["char*", "uint8*", "uint32", "uint32", "uint32", "int", "int",
       "int", "int"]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KtxEncodeOptions {
    pub quality: i32,
    pub is_data: bool,
    /// None follows KHR_texture_basisu guidance: UASTC for data,
    /// ETC1S for colour.
    pub use_uastc: Option<bool>,
    /// Zstd level 0..=22 on top of UASTC; ignored for ETC1S.
    pub compress: i32,
}
impl Default for KtxEncodeOptions {
    fn default() -> Self {
        Self { quality: DEFAULT_QUALITY, is_data: false,
               use_uastc: None, compress: 0 }
    }
}
impl KtxEncodeOptions {
    pub fn effective_use_uastc(&self) -> bool {
        self.use_uastc.unwrap_or(self.is_data)
    }
    pub fn effective_compress(&self) -> i32 {
        if self.effective_use_uastc() { self.compress } else { 0 }
    }
    /// Width/height must be multiples of 4 (KHR_texture_basisu).
    pub fn dimensions_valid(width: u32, height: u32) -> bool {
        width % 4 == 0 && height % 4 == 0
    }
}

/// Float pixels in [0,1] (bottom-to-top rows) rescaled to bytes with
/// rounding, not truncation.
pub fn pixels_to_bytes(pixels: &[f32]) -> Vec<u8> {
    pixels.iter()
        .map(|p| (p * 255.0).round().clamp(0.0, 255.0) as u8)
        .collect()
}

pub fn err_no_library(path: &str) -> String {
    format!("KTX encoder library not found at {path}")
}
pub fn err_load_failed(e: &str) -> String {
    format!("Failed to load KTX encoder library: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uastc_policy() {
        let colour = KtxEncodeOptions::default();
        assert!(!colour.effective_use_uastc());
        let data = KtxEncodeOptions { is_data: true, compress: 5, ..Default::default() };
        assert!(data.effective_use_uastc());
        assert_eq!(data.effective_compress(), 5);
        let etc = KtxEncodeOptions { compress: 5, ..Default::default() };
        assert_eq!(etc.effective_compress(), 0);
    }
    #[test]
    fn pixel_rounding() {
        assert_eq!(pixels_to_bytes(&[0.0, 0.5, 1.0, 2.0]),
                   vec![0, 128, 255, 255]);
        assert!(KtxEncodeOptions::dimensions_valid(64, 32));
        assert!(!KtxEncodeOptions::dimensions_valid(62, 32));
    }
}

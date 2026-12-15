//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KTX2 texture decoding on import.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/imp/gltf2_io_ktx.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 130;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctypes KTX bridge (bf_intern_ktx_bridge) and bpy image creation omitted (signatures, decode plan and error handling modelled over plain data)";

pub const LIBRARY_NAME: &str = "bf_intern_ktx_bridge";
pub const LIBRARY_DISPLAY: &str = "KTX";

pub const BRIDGE_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("decodeFromFile", "int", &["char*", "void**"]),
    ("getImageInfo", "int", &["void*", "uint32*", "uint32*", "size_t*"]),
    ("getImageDataFloat", "int", &["void*", "float*", "size_t"]),
    ("destroyTexture", "void", &["void*"]),
];

#[derive(Debug, Clone, PartialEq)]
pub struct DecodedKtx {
    pub width: u32,
    pub height: u32,
    /// Flat RGBA floats in [0,1], rows bottom-to-top, ready for
    /// Image.pixels.foreach_set.
    pub pixels: Vec<f32>,
}
impl DecodedKtx {
    pub fn expected_float_count(&self) -> usize {
        self.width as usize * self.height as usize * 4
    }
    pub fn image_name(filepath: &str) -> String {
        filepath.rsplit(['/', '\\']).next().unwrap_or(filepath).to_string()
    }
}

/// Decode steps in order; the texture handle is destroyed in a
/// finally block even on error.
pub const DECODE_STEPS: &[&str] = &[
    "decodeFromFile", "getImageInfo", "getImageDataFloat", "destroyTexture",
];

pub fn check_error(step: &str, error_code: i32) -> Result<(), String> {
    if error_code == 0 { return Ok(()); }
    Err(match step {
        "decodeFromFile" =>
            format!("KTX decoding failed with error code {error_code}"),
        "getImageInfo" =>
            format!("Failed to get KTX image info, error code {error_code}"),
        "getImageDataFloat" =>
            format!("Failed to get KTX image data, error code {error_code}"),
        _ => format!("KTX {step} failed with error code {error_code}"),
    })
}

/// One float per source RGBA8 byte: float count equals data size.
pub fn float_count(data_size_bytes: usize) -> usize { data_size_bytes }
pub fn destination_bytes(float_count: usize) -> usize {
    float_count * std::mem::size_of::<f32>()
}

pub fn err_no_library(path: &str) -> String {
    format!("KTX decoder library not found at {path}")
}
pub fn err_load_failed(e: &str) -> String {
    format!("Failed to load KTX decoder library: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn error_messages() {
        assert!(check_error("decodeFromFile", 0).is_ok());
        assert_eq!(check_error("getImageInfo", 3).unwrap_err(),
                   "Failed to get KTX image info, error code 3");
    }
    #[test]
    fn naming_and_sizes() {
        assert_eq!(DecodedKtx::image_name("/a/b/tex.ktx2"), "tex.ktx2");
        assert_eq!(destination_bytes(16), 64);
    }
}

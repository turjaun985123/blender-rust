//! Hydra image caching interface.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/image.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: Main/Scene/Image/ImageUser modeled as stand-in records";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSource { Generated, Packed, File }

#[derive(Debug, Clone, Default)]
pub struct Image {
    pub id_name: String,
    pub source: ImageSource,
    pub filepath: String,
    pub packed_filepaths: Vec<String>,
}
impl Default for ImageSource { fn default() -> Self { Self::File } }

//! Blender image loader declarations (packed / UDIM / sequence images).

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/image.h";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: Blender Image/ImageUser/ImBuf are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageSource { File, Sequence, Movie, Generated, Viewer, Tiled }

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub float_data: Option<Vec<f32>>,
    pub byte_data: Option<Vec<u8>>,
    pub colorspace_is_data: bool,
}

#[derive(Clone, Debug)]
pub struct BlenderImage {
    pub id: u64,
    pub name: String, // without the two-char ID prefix
    pub source: ImageSource,
    pub colorspace_name: String,
    pub has_loaded_ibuf: bool,
    pub update_count: u64,
    pub ibuf: Option<ImBuf>,
    pub cache_freed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageUser {
    pub framenr: i32,
    pub tile: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageDataType { Float, Float4, Half, Half4, Byte4 }

#[derive(Clone, Debug, PartialEq)]
pub struct ImageMetaData {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub data_type: ImageDataType,
    pub colorspace: String,
    pub is_unassociated_alpha: bool,
}

impl Default for ImageMetaData {
    fn default() -> Self {
        Self { width: 0, height: 0, channels: 0, data_type: ImageDataType::Byte4,
            colorspace: String::new(), is_unassociated_alpha: false }
    }
}

impl ImageMetaData {
    pub fn num_pixels(&self) -> usize {
        (self.width.max(0) as usize).saturating_mul(self.height.max(0) as usize)
    }
    /// Conform step upstream clamps/validates pixels in place; stand-in
    /// replaces non-finite floats with zero.
    pub fn conform_float_pixels(&self, pixels: &mut [f32]) {
        for p in pixels.iter_mut() {
            if !p.is_finite() { *p = 0.0; }
        }
    }
}

pub trait ImageLoader {
    fn load_metadata(&mut self, metadata: &mut ImageMetaData) -> bool;
    fn name(&self) -> String;
    fn get_tile_number(&self) -> i32;
}

#[derive(Clone, Debug)]
pub struct BlenderImageLoader {
    pub image: BlenderImage,
    pub iuser: ImageUser,
    pub free_cache: bool,
    pub cached_update_count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conform() {
        let m = ImageMetaData::default();
        let mut px = [1.0, f32::NAN, f32::INFINITY];
        m.conform_float_pixels(&mut px);
        assert_eq!(px, [1.0, 0.0, 0.0]);
    }
}

//! Internal interface shared between the image modules of blenkernel:
//! UDIM texture kind, sentinel indices and the image-cache key.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_intern.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ImageUdimTexture {
    #[default]
    None = 0,
    Atlas = 1,
    TileMapping = 2,
}

pub const IMA_NO_INDEX: i32 = 0x7FEF_EFEF;
pub const IMA_NO_VIEW: i32 = 0x7FEF_EFEF;
pub const IMA_INDEX_MISSING_LAYER: i32 = (1 << 10) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageCacheKey {
    pub udim_type: ImageUdimTexture,
    pub tile_number: i32,
    pub frame: i32,
    pub view: i32,
    pub multi_index: i32,
}

impl Default for ImageCacheKey {
    fn default() -> Self {
        Self { udim_type: ImageUdimTexture::None, tile_number: 0, frame: 0,
               view: IMA_NO_VIEW, multi_index: IMA_NO_INDEX }
    }
}

impl ImageCacheKey {
    pub fn udim(udim_type: ImageUdimTexture) -> Self {
        Self { udim_type, ..Self::default() }
    }
    pub fn hash_value(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.hash(&mut h);
        h.finish()
    }
}

/// Neighbour types duplicated locally until module wiring exists.
#[derive(Clone, Debug, Default)]
pub struct ImBuf { pub width: i32, pub height: i32, pub last_used: i64 }

#[derive(Clone, Debug, Default)]
pub struct Image { pub cache: HashMap<ImageCacheKey, ImBuf> }

pub fn imagecache_put(image: &mut Image, key: ImageCacheKey, ibuf: ImBuf) -> Option<ImBuf> {
    image.cache.insert(key, ibuf)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sentinels() {
        assert_eq!(IMA_NO_INDEX, 0x7FEF_EFEF);
        assert_eq!(IMA_INDEX_MISSING_LAYER, 1023);
    }
    #[test]
    fn default_and_field_sensitivity() {
        let base = ImageCacheKey::default();
        assert_eq!(base.view, IMA_NO_VIEW);
        assert_ne!(base, ImageCacheKey::udim(ImageUdimTexture::Atlas));
        assert_ne!(base, ImageCacheKey { tile_number: 1001, ..base });
        assert_ne!(base, ImageCacheKey { frame: 3, ..base });
        assert_ne!(base, ImageCacheKey { view: 0, ..base });
        assert_ne!(base, ImageCacheKey { multi_index: 0, ..base });
        assert_eq!(base.hash_value(), ImageCacheKey::default().hash_value());
    }
    #[test]
    fn put_replaces() {
        let mut image = Image::default();
        let key = ImageCacheKey::udim(ImageUdimTexture::TileMapping);
        assert!(imagecache_put(&mut image, key, ImBuf { width: 1, height: 1, last_used: 0 }).is_none());
        let old = imagecache_put(&mut image, key, ImBuf { width: 2, height: 2, last_used: 5 });
        assert_eq!(old.unwrap().width, 1);
        assert_eq!(image.cache[&key].width, 2);
    }
}

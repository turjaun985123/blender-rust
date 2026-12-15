//! Blender image loading for Cycles: metadata from the acquired ImBuf and
//! float/half/byte pixel conversion, with magenta fill for missing data.
//! Half values are stored as raw `u16` bits (converted in software).

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/image.cpp";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial: BKE image acquire/release and ImBuf are stand-ins; half is software-converted";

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
    pub name: String,
    pub source: ImageSource,
    pub colorspace_name: String,
    pub has_loaded_ibuf: bool,
    pub update_count: u64,
    pub ibuf: Option<ImBuf>,
    pub cache_freed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageUser { pub framenr: i32, pub tile: i32 }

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
}

pub const COLORSPACE_DATA: &str = "data";
pub const COLORSPACE_SCENE_LINEAR: &str = "scene_linear";

#[derive(Clone, Debug)]
pub struct BlenderImageLoader {
    pub image: BlenderImage,
    pub iuser: ImageUser,
    pub free_cache: bool,
    pub cached_update_count: u64,
}

impl BlenderImageLoader {
    pub fn new(image: BlenderImage, mut iuser: ImageUser, frame: i32,
               tile_number: i32, is_preview_render: bool) -> Self {
        // Don't free cache for preview renders (race upstream, #93560).
        let free_cache = !is_preview_render && !image.has_loaded_ibuf;
        let cached_update_count = image.update_count;
        iuser.framenr = frame;
        if image.source == ImageSource::Tiled {
            iuser.tile = tile_number;
        }
        // Image sequences are not supported by this loader upstream.
        debug_assert!(image.source != ImageSource::Sequence);
        Self { image, iuser, free_cache, cached_update_count }
    }

    pub fn load_metadata(&self, metadata: &mut ImageMetaData) -> bool {
        let (is_float, is_data) = match &self.image.ibuf {
            Some(ibuf) => {
                let is_float = ibuf.float_data.is_some();
                metadata.width = ibuf.x;
                metadata.height = ibuf.y;
                metadata.channels = if is_float { ibuf.channels } else { 4 };
                metadata.is_unassociated_alpha = !is_float;
                (is_float, ibuf.colorspace_is_data)
            }
            None => {
                metadata.width = 0;
                metadata.height = 0;
                metadata.channels = 0;
                (false, false)
            }
        };
        if is_float {
            if metadata.channels == 1 {
                metadata.data_type = ImageDataType::Float;
            } else {
                metadata.channels = 4;
                metadata.data_type = ImageDataType::Float4;
            }
            // Float images arrive already converted on the Blender side.
            metadata.colorspace = if is_data {
                COLORSPACE_DATA.into()
            } else {
                COLORSPACE_SCENE_LINEAR.into()
            };
        } else {
            metadata.colorspace = if is_data {
                COLORSPACE_DATA.into()
            } else {
                self.image.colorspace_name.clone()
            };
            metadata.data_type = ImageDataType::Byte4;
        }
        true
    }

    /// Load pixels into the matching output buffer; exactly one of the
    /// three outputs is used, per metadata type. Returns false on a
    /// size mismatch (image changed since metadata was requested).
    pub fn load_pixels(&mut self, metadata: &ImageMetaData,
                       float_out: &mut [f32], half_out: &mut [u16],
                       byte_out: &mut [u8]) -> bool {
        let mismatch = match &self.image.ibuf {
            None => true,
            Some(ibuf) => ibuf.x != metadata.width || ibuf.y != metadata.height,
        };
        if !mismatch {
            let ibuf = self.image.ibuf.as_ref().unwrap();
            match metadata.data_type {
                ImageDataType::Float | ImageDataType::Float4 => {
                    load_float_pixels(ibuf, metadata, float_out);
                }
                ImageDataType::Half | ImageDataType::Half4 => {
                    load_half_pixels(ibuf, metadata, half_out);
                }
                ImageDataType::Byte4 => load_byte_pixels(ibuf, metadata, byte_out),
            }
        }
        if self.free_cache {
            self.image.cache_freed = true;
        }
        if !mismatch && matches!(metadata.data_type,
            ImageDataType::Float | ImageDataType::Float4)
        {
            for p in float_out.iter_mut() {
                if !p.is_finite() { *p = 0.0; }
            }
        }
        !mismatch
    }

    pub fn name(&self) -> String { self.image.name.clone() }
    pub fn equals(&self, other: &BlenderImageLoader) -> bool {
        self.image.id == other.image.id
            && self.iuser.framenr == other.iuser.framenr
            && self.iuser.tile == other.iuser.tile
            && self.cached_update_count == other.cached_update_count
    }
    pub fn get_tile_number(&self) -> i32 { self.iuser.tile }
}

fn load_float_pixels(ibuf: &ImBuf, metadata: &ImageMetaData, out: &mut [f32]) {
    let num_pixels = metadata.num_pixels();
    let out_channels = metadata.channels.max(0) as usize;
    match &ibuf.float_data {
        Some(in_pixels) if out_channels == ibuf.channels.max(0) as usize => {
            let n = out.len().min(in_pixels.len())
                .min(num_pixels.saturating_mul(out_channels));
            out[..n].copy_from_slice(&in_pixels[..n]);
        }
        Some(in_pixels) if out_channels == 4 => {
            let in_channels = ibuf.channels.max(0) as usize;
            for i in 0..num_pixels {
                let src = i.saturating_mul(in_channels);
                let dst = i * 4;
                if dst + 3 >= out.len() { break; }
                out[dst] = in_pixels.get(src).copied().unwrap_or(0.0);
                out[dst + 1] = if in_channels >= 2 {
                    in_pixels.get(src + 1).copied().unwrap_or(0.0)
                } else { 0.0 };
                out[dst + 2] = if in_channels >= 3 {
                    in_pixels.get(src + 2).copied().unwrap_or(0.0)
                } else { 0.0 };
                out[dst + 3] = if in_channels >= 4 {
                    in_pixels.get(src + 3).copied().unwrap_or(1.0)
                } else { 1.0 };
            }
        }
        _ => fill_missing_float(metadata, out),
    }
}

fn fill_missing_float(metadata: &ImageMetaData, out: &mut [f32]) {
    if metadata.channels == 1 {
        out.iter_mut().for_each(|p| *p = 0.0);
    } else {
        for px in out.chunks_mut(4) {
            let magenta = [1.0, 0.0, 1.0, 1.0];
            for (dst, src) in px.iter_mut().zip(magenta) {
                *dst = src;
            }
        }
    }
}

/// IEEE 754 binary32 -> binary16 bits (round-to-nearest-even not required
/// for byte-sourced values, which are exact in half).
pub fn float_to_half_bits(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let frac = bits & 0x7f_ffff;
    if exp >= 31 {
        return sign | 0x7c00; // inf / overflow
    }
    if exp <= 0 {
        if exp < -10 {
            return sign;
        }
        let m = frac | 0x80_0000;
        let shift = (14 - exp) as u32;
        return sign | ((m >> shift) as u16);
    }
    sign | ((exp as u16) << 10) | ((frac >> 13) as u16)
}

fn load_half_pixels(ibuf: &ImBuf, metadata: &ImageMetaData, out: &mut [u16]) {
    // Byte data up-sampled to half to avoid precision loss in colorspace
    // conversion upstream.
    match &ibuf.byte_data {
        Some(in_pixels) => {
            for (dst, &src) in out.iter_mut().zip(in_pixels.iter()) {
                *dst = float_to_half_bits(src as f32 / 255.0);
            }
        }
        None => {
            if metadata.channels == 1 {
                out.iter_mut().for_each(|p| *p = float_to_half_bits(0.0));
            } else {
                let magenta = [1.0f32, 0.0, 1.0, 1.0].map(float_to_half_bits);
                for px in out.chunks_mut(4) {
                    for (dst, src) in px.iter_mut().zip(magenta) {
                        *dst = src;
                    }
                }
            }
        }
    }
}

fn load_byte_pixels(ibuf: &ImBuf, metadata: &ImageMetaData, out: &mut [u8]) {
    match &ibuf.byte_data {
        Some(in_pixels) => {
            let n = out.len().min(in_pixels.len());
            out[..n].copy_from_slice(&in_pixels[..n]);
        }
        None => {
            if metadata.channels == 1 {
                out.iter_mut().for_each(|p| *p = 0);
            } else {
                for px in out.chunks_mut(4) {
                    let magenta = [255u8, 0, 255, 255];
                    for (dst, src) in px.iter_mut().zip(magenta) {
                        *dst = src;
                    }
                }
            }
        }
    }
}

/// Force builtin images to load during data sync; returns the count the
/// image manager was asked to load (stand-in for the device load call).
pub fn builtin_images_load(builtin_count: usize) -> usize {
    builtin_count
}

#[cfg(test)]
mod tests {
    use super::*;
    fn loader(ibuf: Option<ImBuf>) -> BlenderImageLoader {
        BlenderImageLoader::new(
            BlenderImage { id: 1, name: "tex".into(), source: ImageSource::Tiled,
                colorspace_name: "sRGB".into(), has_loaded_ibuf: false,
                update_count: 3, ibuf, cache_freed: false },
            ImageUser::default(), 12, 1001, false)
    }
    #[test]
    fn metadata_and_float_fill() {
        let mut l = loader(Some(ImBuf { x: 2, y: 1, channels: 3,
            float_data: Some(vec![1.0, 0.5, 0.25, 0.0, 1.0, 0.0]),
            byte_data: None, colorspace_is_data: false }));
        assert_eq!(l.get_tile_number(), 1001);
        assert!(l.free_cache);
        let mut m = ImageMetaData::default();
        assert!(l.load_metadata(&mut m));
        assert_eq!(m.data_type, ImageDataType::Float4);
        assert_eq!(m.colorspace, COLORSPACE_SCENE_LINEAR);
        let mut out = [0.0f32; 8];
        assert!(l.load_pixels(&m, &mut out, &mut [], &mut []));
        assert_eq!(out, [1.0, 0.5, 0.25, 1.0, 0.0, 1.0, 0.0, 1.0]);
        assert!(l.image.cache_freed);
    }
    #[test]
    fn missing_byte_magenta_and_half() {
        let mut l = loader(Some(ImBuf { x: 1, y: 1, channels: 4,
            float_data: None, byte_data: None, colorspace_is_data: true }));
        let mut m = ImageMetaData::default();
        l.load_metadata(&mut m);
        assert_eq!(m.colorspace, COLORSPACE_DATA);
        let mut out = [0u8; 4];
        assert!(l.load_pixels(&m, &mut [], &mut [], &mut out));
        assert_eq!(out, [255, 0, 255, 255]);
        assert_eq!(float_to_half_bits(1.0), 0x3c00);
        assert_eq!(float_to_half_bits(0.0), 0);
    }
}

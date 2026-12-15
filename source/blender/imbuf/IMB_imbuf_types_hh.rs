//! Rust equivalent of upstream `source/blender/imbuf/IMB_imbuf_types.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_imbuf_types.hh";
pub const ORIGINAL_LINES: u32 = 371;
pub const STATUS: &str = "written-partial: GPU texture handle and implicit-sharing internals modeled as opaque ids / Arc; extension tables are the common subset";

//! Core image-buffer types: `ImBuf`, its byte/float/GPU storage, format
//! options and metadata. Pixel storage is `Arc<Vec<..>>` (implicit sharing:
//! clone shares, `*_for_write` copy-on-writes via `Arc::make_mut`).
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

pub type ChangesetId = i64;

// Format-option flag bits (foptions.flag), verified upstream values.
pub const OPENEXR_HALF: i16 = 1 << 8;
pub const OPENEXR_MULTIPART: i16 = 1 << 9;
pub const OPENEXR_CODEC_MASK: i16 = 0xF;
pub const CINEON_LOG: i16 = 1 << 8;
pub const CINEON_16BIT: i16 = 1 << 7;
pub const CINEON_12BIT: i16 = 1 << 6;
pub const CINEON_10BIT: i16 = 1 << 5;
pub const JP2_12BIT: i16 = 1 << 9;
pub const JP2_16BIT: i16 = 1 << 8;
pub const JP2_YCC: i16 = 1 << 7;
pub const JP2_CINE: i16 = 1 << 6;
pub const JP2_CINE_48FPS: i16 = 1 << 5;
pub const JP2_JP2: i16 = 1 << 4;
pub const JP2_J2K: i16 = 1 << 3;
pub const PNG_16BIT: i16 = 1 << 10;
pub const RAWTGA: i16 = 1;
pub const TIF_16BIT: i16 = 1 << 8;
pub const TIF_COMPRESS_NONE: i16 = 1 << 7;
pub const TIF_COMPRESS_DEFLATE: i16 = 1 << 6;
pub const TIF_COMPRESS_LZW: i16 = 1 << 5;
pub const TIF_COMPRESS_PACKBITS: i16 = 1 << 4;
pub const AVIF_10BIT: i16 = 1 << 8;
pub const AVIF_12BIT: i16 = 1 << 9;
pub const DDS_COMPRESSED_DXT1: i16 = 1 << 8;
pub const DDS_COMPRESSED_DXT3: i16 = 1 << 9;
pub const DDS_COMPRESSED_DXT5: i16 = 1 << 10;

/// userflags bits.
pub const IB_BITMAPDIRTY: i32 = 1 << 1;
pub const IB_PERSISTENT: i32 = 1 << 2;
pub const IB_HOST_BUFFER_INVALID: i32 = 1 << 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ImbFormatOptions { pub flag: i16, pub quality: i8, pub compress: i8 }
impl Default for ImbFormatOptions {
    fn default() -> Self { Self { flag: 0, quality: 90, compress: 15 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum ImColorMode { Bw = 8, BwA = 16, Rgb = 24, #[default] Rgba = 32 }
impl ImColorMode {
    pub fn channels(self) -> i32 {
        match self { Self::Bw=>1, Self::BwA=>2, Self::Rgb=>3, Self::Rgba=>4 }
    }
    pub fn can_contain_alpha(self) -> bool { matches!(self, Self::Rgba | Self::BwA) }
}

/// Default color mode for a channel count + channel-id string.
pub fn imb_color_mode_from_channels(channels: i32, chan_id: &str) -> ImColorMode {
    match channels {
        1 => ImColorMode::Bw,
        2 => if imb_chan_id_is_color(chan_id) { ImColorMode::BwA } else { ImColorMode::Rgb },
        3 => ImColorMode::Rgb,
        _ => ImColorMode::Rgba,
    }
}
pub fn imb_chan_id_is_color(chan_id: &str) -> bool {
    matches!(chan_id, "RGB"|"RGBA"|"RA"|"BA"|"GA"|"R"|"G"|"B"|"A")
}

#[derive(Clone, Default)]
pub struct ImBufByteBuffer {
    pub data: Option<Arc<Vec<u8>>>,
    pub colorspace: Option<String>,
}
#[derive(Clone, Default)]
pub struct ImBufFloatBuffer {
    pub data: Option<Arc<Vec<f32>>>,
    pub colorspace: Option<String>,
}

pub const IMB_GPU_LOAD_FAILED: i32 = 1 << 0;

#[derive(Default)]
pub struct ImBufGpu {
    /// Opaque GPU texture id (allocation happens outside imbuf upstream).
    pub texture: Option<u64>,
    pub lastused: i64,
    pub flag: i32,
    pub partial_update_changeset_id: AtomicI64,
}
impl ImBufGpu {
    pub fn new() -> Self {
        Self { texture: None, lastused: 0, flag: 0,
               partial_update_changeset_id: AtomicI64::new(-1) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImBufMetadata {
    /// Pixels per meter; multiply by 0.0254 for DPI.
    pub ppm: [f64; 2],
    pub frs_sec: i32,
    pub frs_sec_base: f32,
}
impl Default for ImBufMetadata {
    fn default() -> Self { Self { ppm: [0.0, 0.0], frs_sec: 0, frs_sec_base: 1.0 } }
}
impl ImBufMetadata {
    pub fn dpi(&self) -> [f64; 2] { [self.ppm[0] * 0.0254, self.ppm[1] * 0.0254] }
    pub fn fps(&self) -> f32 {
        if self.frs_sec_base != 0.0 { self.frs_sec as f32 / self.frs_sec_base } else { 0.0 }
    }
}

/// The image abstraction used by all imbuf operations.
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub display_size: [i32; 2],
    pub data_offset: [i32; 2],
    pub display_offset: [i32; 2],
    /// Channels in float buffer (0 = 4-channel default); byte buffer is
    /// always 4 channels.
    pub channels: i32,
    pub color_mode: ImColorMode,
    pub flags: u32,
    pub byte_buffer: ImBufByteBuffer,
    pub float_buffer: ImBufFloatBuffer,
    pub gpu: ImBufGpu,
    pub full_update_changeset_id: AtomicI64,
    pub meta: ImBufMetadata,
    pub dither: f32,
    pub lastused: i64,
    pub userflags: i32,
    pub metadata: Option<Vec<(String, String)>>,
    /// File type to save as (eImbFileType value).
    pub ftype: i8,
    pub foptions: ImbFormatOptions,
    pub filepath: String,
    pub fileframe: i32,
    pub refcounter: i32,
}
impl Default for ImBuf {
    fn default() -> Self {
        Self { x: 0, y: 0, display_size: [0; 2], data_offset: [0; 2],
            display_offset: [0; 2], channels: 0, color_mode: ImColorMode::Rgba,
            flags: 0, byte_buffer: ImBufByteBuffer::default(),
            float_buffer: ImBufFloatBuffer::default(), gpu: ImBufGpu::new(),
            full_update_changeset_id: AtomicI64::new(-1),
            meta: ImBufMetadata::default(), dither: 0.0, lastused: 0,
            userflags: 0, metadata: None, ftype: 0,
            foptions: ImbFormatOptions::default(), filepath: String::new(),
            fileframe: 0, refcounter: 0 }
    }
}
impl ImBuf {
    pub fn byte_data(&self) -> Option<&[u8]> {
        self.byte_buffer.data.as_deref().map(|v| v.as_slice())
    }
    pub fn float_data(&self) -> Option<&[f32]> {
        self.float_buffer.data.as_deref().map(|v| v.as_slice())
    }
    /// Copy-on-write mutable access (implicit-sharing semantics).
    pub fn byte_data_for_write(&mut self) -> Option<&mut [u8]> {
        self.byte_buffer.data.as_mut().map(|a| Arc::make_mut(a).as_mut_slice())
    }
    pub fn float_data_for_write(&mut self) -> Option<&mut [f32]> {
        self.float_buffer.data.as_mut().map(|a| Arc::make_mut(a).as_mut_slice())
    }
    pub fn assign_byte_data(&mut self, data: Vec<u8>) {
        self.byte_buffer.data = Some(Arc::new(data));
    }
    pub fn assign_float_data(&mut self, data: Vec<f32>) {
        self.float_buffer.data = Some(Arc::new(data));
    }
    pub fn pixel_count(&self) -> usize {
        (self.x.max(0) as usize).saturating_mul(self.y.max(0) as usize)
    }
    pub fn effective_channels(&self) -> i32 {
        if self.channels == 0 { 4 } else { self.channels }
    }
    pub fn can_contain_alpha(&self) -> bool { self.color_mode.can_contain_alpha() }
    pub fn color_mode_channels_get(&self) -> i32 { self.color_mode.channels() }
    pub fn colorspace_is_data(&self) -> bool {
        let name = if self.float_buffer.data.is_some() {
            self.float_buffer.colorspace.as_deref()
        } else { self.byte_buffer.colorspace.as_deref() };
        matches!(name, Some("Non-Color") | Some("Raw") | Some("Data"))
    }
    pub fn mark_dirty(&mut self) { self.userflags |= IB_BITMAPDIRTY; }
    pub fn changeset(&self) -> ChangesetId {
        self.full_update_changeset_id.load(Ordering::Relaxed)
    }
}

pub const IMB_EXT_IMAGE: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".tga", ".bmp", ".exr", ".hdr", ".tif", ".tiff",
    ".jp2", ".j2k", ".cin", ".dpx", ".dds", ".psd", ".webp", ".avif", ".svg",
];
pub const IMB_EXT_MOVIE: &[&str] = &[
    ".mp4", ".mov", ".avi", ".mkv", ".webm", ".mpg", ".mpeg", ".m4v", ".wmv",
];
pub const IMB_EXT_AUDIO: &[&str] = &[
    ".wav", ".mp3", ".ogg", ".flac", ".aac", ".aif", ".aiff", ".m4a",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_modes() {
        let mut ib = ImBuf::default();
        assert_eq!(ib.color_mode, ImColorMode::Rgba);
        assert_eq!(ib.foptions.quality, 90);
        assert_eq!(imb_color_mode_from_channels(2, "RA"), ImColorMode::BwA);
        assert_eq!(imb_color_mode_from_channels(2, "Z"), ImColorMode::Rgb);
        ib.x = 2; ib.y = 3;
        assert_eq!(ib.pixel_count(), 6);
        ib.assign_byte_data(vec![0u8; 24]);
        ib.byte_data_for_write().unwrap()[0] = 9;
        assert_eq!(ib.byte_data().unwrap()[0], 9);
    }
}

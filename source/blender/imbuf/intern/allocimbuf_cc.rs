//! Rust equivalent of upstream `source/blender/imbuf/intern/allocimbuf.cc` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/allocimbuf.cc";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str = "written-partial: pixel pool is limit accounting only (no pooled reuse); GPU host-buffer readback behind GpuReadbackProvider trait";

//! ImBuf allocation: overflow-checked pixel buffers, copy-on-write sharing,
//! reference counting, duplication, size accounting, channel-mode rules.
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Arc;

pub const IMB_DPI_DEFAULT: f64 = 72.0;
pub const IB_BITMAPDIRTY: i32 = 1 << 1;
pub const IB_PERSISTENT: i32 = 1 << 2;
pub const IB_HOST_BUFFER_INVALID: i32 = 1 << 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags {
    pub const ZERO: Self = Self(0);
    pub const BYTE_DATA: Self = Self(1 << 0);
    pub const FLOAT_DATA: Self = Self(1 << 5);
    pub const UNINITIALIZED_PIXELS: Self = Self(1 << 10);
    pub const POOL_PIXELS: Self = Self(1 << 19);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for ImBufFlags { type Output=Self; fn bitor(self,r:Self)->Self{Self(self.0|r.0)} }
impl std::ops::BitAnd for ImBufFlags { type Output=Self; fn bitand(self,r:Self)->Self{Self(self.0&r.0)} }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum ImColorMode { Bw = 8, BwA = 16, Rgb = 24, #[default] Rgba = 32 }

#[derive(Clone, Debug, Default)]
pub struct ImBufMetadata { pub ppm: [f64; 2], pub frs_sec: i32, pub frs_sec_base: f32 }

pub struct ImBuf {
    pub x: i32, pub y: i32,
    pub display_size: [i32; 2], pub data_offset: [i32; 2],
    pub display_offset: [i32; 2],
    pub channels: i32,
    pub color_mode: ImColorMode,
    pub flags: ImBufFlags,
    pub byte_buffer: Option<Arc<Vec<u8>>>,
    pub byte_colorspace: Option<String>,
    pub float_buffer: Option<Arc<Vec<f32>>>,
    pub float_colorspace: Option<String>,
    pub gpu_texture: Option<u64>,
    pub full_update_changeset_id: AtomicI64,
    pub meta: ImBufMetadata,
    pub dither: f32,
    pub lastused: i64,
    pub userflags: i32,
    pub metadata: Option<Vec<(String, String)>>,
    pub ftype: i8,
    pub foptions_flag: i16, pub foptions_quality: i8, pub foptions_compress: i8,
    pub filepath: String,
    pub fileframe: i32,
    pub refcounter: i32,
}
impl Default for ImBuf {
    fn default() -> Self {
        Self { x: 0, y: 0, display_size: [0; 2], data_offset: [0; 2],
            display_offset: [0; 2], channels: 0, color_mode: ImColorMode::Rgba,
            flags: ImBufFlags::ZERO, byte_buffer: None, byte_colorspace: None,
            float_buffer: None, float_colorspace: None, gpu_texture: None,
            full_update_changeset_id: AtomicI64::new(-1),
            meta: ImBufMetadata { ppm: [0.0, 0.0], frs_sec: 0, frs_sec_base: 1.0 },
            dither: 0.0, lastused: 0, userflags: 0, metadata: None, ftype: 0,
            foptions_flag: 0, foptions_quality: 90, foptions_compress: 15,
            filepath: String::new(), fileframe: 0, refcounter: 0 }
    }
}
impl ImBuf {
    pub fn byte_data(&self) -> Option<&[u8]> {
        self.byte_buffer.as_deref().map(|v| v.as_slice())
    }
    pub fn float_data(&self) -> Option<&[f32]> {
        self.float_buffer.as_deref().map(|v| v.as_slice())
    }
    /// Mutable access; copies first when the buffer is shared.
    pub fn byte_data_for_write(&mut self) -> Option<&mut [u8]> {
        self.byte_buffer.as_mut().map(|a| Arc::make_mut(a).as_mut_slice())
    }
    pub fn float_data_for_write(&mut self) -> Option<&mut [f32]> {
        self.float_buffer.as_mut().map(|a| Arc::make_mut(a).as_mut_slice())
    }
    pub fn assign_byte_data(&mut self, data: Vec<u8>) {
        self.byte_buffer = Some(Arc::new(data));
    }
    pub fn assign_float_data(&mut self, data: Vec<f32>) {
        self.float_buffer = Some(Arc::new(data));
    }
    pub fn colorspace_is_data(&self) -> bool {
        let name = if self.float_buffer.is_some() {
            self.float_colorspace.as_deref()
        } else { self.byte_colorspace.as_deref() };
        matches!(name, Some("Non-Color") | Some("Raw") | Some("Data"))
    }
    pub fn byte_colorspace_name(&self) -> &str {
        self.byte_colorspace.as_deref().unwrap_or("sRGB")
    }
    pub fn float_colorspace_name(&self) -> &str {
        self.float_colorspace.as_deref().unwrap_or("Linear Rec.709")
    }
}

/// Overflow guard shared by all pixel allocations:
/// channels != 0 and x*y < SIZE_MAX / (channels * type_size).
pub fn imb_alloc_size_ok(x: u32, y: u32, channels: u32, type_size: usize) -> bool {
    channels != 0
        && (x as u64) * (y as u64) < (usize::MAX / (channels as usize * type_size)) as u64
}
pub fn imb_alloc_pixels(x: u32, y: u32, channels: u32, type_size: usize) -> Option<usize> {
    if !(x as u64 * y as u64
         < (usize::MAX / (channels.max(1) as usize * type_size)) as u64) {
        return None;
    }
    Some(x as usize * y as usize * channels as usize * type_size)
}

// Pixel-pool limit accounting.
static POOL_LIMIT: AtomicUsize = AtomicUsize::new(0);
static POOL_UNUSED: AtomicUsize = AtomicUsize::new(0);
pub fn imb_pixel_pool_set_limit(limit: usize) { POOL_LIMIT.store(limit, Ordering::Relaxed); }
pub fn imb_pixel_pool_limit() -> usize { POOL_LIMIT.load(Ordering::Relaxed) }
pub fn imb_pixel_pool_clear() { POOL_UNUSED.store(0, Ordering::Relaxed); }
pub fn imb_pixel_pool_trim(max_unused_bytes: usize) {
    let unused = POOL_UNUSED.load(Ordering::Relaxed);
    if unused > max_unused_bytes {
        POOL_UNUSED.store(max_unused_bytes, Ordering::Relaxed);
    }
}
pub fn imb_pixel_pool_unused_bytes_get() -> usize { POOL_UNUSED.load(Ordering::Relaxed) }
fn pool_note_freed(bytes: usize, pooled: bool) {
    if pooled {
        let limit = POOL_LIMIT.load(Ordering::Relaxed);
        let unused = POOL_UNUSED.load(Ordering::Relaxed);
        POOL_UNUSED.store((unused + bytes).min(limit.max(unused)), Ordering::Relaxed);
    }
}

pub fn imb_alloc_float_pixels(ibuf: &mut ImBuf, channels: u32,
                              initialize_pixels: bool) -> bool {
    imb_free_float_pixels(ibuf);
    if !imb_alloc_size_ok(ibuf.x.max(0) as u32, ibuf.y.max(0) as u32, channels, 4) {
        return false;
    }
    let count = ibuf.x.max(0) as usize * ibuf.y.max(0) as usize * channels as usize;
    let data = if initialize_pixels { vec![0.0f32; count] }
               else { vec![0.0f32; count] }; // uninitialized == zeroed in safe Rust
    ibuf.float_buffer = Some(Arc::new(data));
    ibuf.channels = channels as i32;
    true
}
pub fn imb_alloc_byte_pixels(ibuf: &mut ImBuf, initialize_pixels: bool) -> bool {
    imb_free_byte_pixels(ibuf);
    if !imb_alloc_size_ok(ibuf.x.max(0) as u32, ibuf.y.max(0) as u32, 4, 1) {
        return false;
    }
    let count = ibuf.x.max(0) as usize * ibuf.y.max(0) as usize * 4;
    let _ = initialize_pixels;
    ibuf.byte_buffer = Some(Arc::new(vec![0u8; count]));
    true
}
pub fn imb_free_float_pixels(ibuf: &mut ImBuf) {
    if let Some(buf) = ibuf.float_buffer.take() {
        pool_note_freed(buf.len() * 4, ibuf.flags.contains(ImBufFlags::POOL_PIXELS));
    }
}
pub fn imb_free_byte_pixels(ibuf: &mut ImBuf) {
    if let Some(buf) = ibuf.byte_buffer.take() {
        pool_note_freed(buf.len(), ibuf.flags.contains(ImBufFlags::POOL_PIXELS));
    }
}
pub fn imb_free_all_data(ibuf: &mut ImBuf) {
    imb_free_byte_pixels(ibuf);
    imb_free_float_pixels(ibuf);
}
pub fn imb_free_gpu_textures(ibuf: &mut ImBuf) { ibuf.gpu_texture = None; }

static NEXT_CHANGESET: AtomicI64 = AtomicI64::new(0);
pub fn next_changeset_id() -> i64 { NEXT_CHANGESET.fetch_add(1, Ordering::SeqCst) + 1 }

pub fn imb_init_imbuf(ibuf: &mut ImBuf, x: u32, y: u32, flags: ImBufFlags) -> bool {
    *ibuf = ImBuf::default();
    ibuf.x = x as i32;
    ibuf.y = y as i32;
    ibuf.flags = flags & ImBufFlags::POOL_PIXELS;
    ibuf.color_mode = ImColorMode::Rgba;
    ibuf.ftype = 1; // PNG default
    ibuf.channels = 4;
    ibuf.meta.ppm = [IMB_DPI_DEFAULT / 0.0254; 2];
    ibuf.full_update_changeset_id = AtomicI64::new(next_changeset_id());
    let init_pixels = !flags.contains(ImBufFlags::UNINITIALIZED_PIXELS);
    if flags.contains(ImBufFlags::BYTE_DATA)
        && !imb_alloc_byte_pixels(ibuf, init_pixels) { return false; }
    if flags.contains(ImBufFlags::FLOAT_DATA)
        && !imb_alloc_float_pixels(ibuf, ibuf.channels as u32, init_pixels) {
        return false;
    }
    // Default spaces (role resolution lives in colormanagement).
    ibuf.byte_colorspace = Some("sRGB".to_owned());
    ibuf.float_colorspace = Some("Linear Rec.709".to_owned());
    true
}
pub fn imb_alloc_imbuf(x: u32, y: u32, flags: ImBufFlags) -> Option<Box<ImBuf>> {
    let mut ibuf = Box::new(ImBuf::default());
    if imb_init_imbuf(&mut ibuf, x, y, flags) { Some(ibuf) } else { None }
}
/// Take ownership of existing buffers (must be 4-channel sized).
pub fn imb_alloc_from_buffer_own(byte_buffer: Option<Vec<u8>>,
        float_buffer: Option<Vec<f32>>, w: u32, h: u32, channels: u32)
        -> Option<Box<ImBuf>> {
    if byte_buffer.is_none() && float_buffer.is_none() { return None; }
    let mut ibuf = imb_alloc_imbuf(w, h, ImBufFlags::ZERO)?;
    ibuf.channels = channels as i32;
    if let Some(f) = float_buffer { ibuf.assign_float_data(f); }
    if let Some(b) = byte_buffer { ibuf.assign_byte_data(b); }
    Some(ibuf)
}
/// Copy existing buffers into a new ImBuf.
pub fn imb_alloc_from_buffer(byte_buffer: Option<&[u8]>, float_buffer: Option<&[f32]>,
        w: u32, h: u32, channels: u32) -> Option<Box<ImBuf>> {
    imb_alloc_from_buffer_own(byte_buffer.map(|b| b.to_vec()),
                              float_buffer.map(|f| f.to_vec()), w, h, channels)
}

pub fn imb_ref_imbuf(ibuf: &mut ImBuf) { ibuf.refcounter += 1; }
/// Decrement refcount; true when the caller should drop the buffer
/// (upstream frees when the count goes below zero).
pub fn imb_free_imbuf(ibuf: &mut ImBuf) -> bool {
    ibuf.refcounter -= 1;
    if ibuf.refcounter < 0 {
        debug_assert!(!ibuf.filepath.starts_with("//"),
                      "blend-relative // must not be used in ImBuf");
        imb_free_all_data(ibuf);
        imb_free_gpu_textures(ibuf);
        true
    } else { false }
}
pub fn imb_dup_imbuf(src: &ImBuf) -> Option<Box<ImBuf>> {
    let mut dst = imb_alloc_imbuf(src.x.max(0) as u32, src.y.max(0) as u32,
                                  ImBufFlags::ZERO)?;
    dst.display_size = src.display_size;
    dst.data_offset = src.data_offset;
    dst.display_offset = src.display_offset;
    dst.color_mode = src.color_mode;
    dst.channels = src.channels;
    dst.flags = src.flags;
    dst.byte_buffer = src.byte_buffer.clone();   // shared until written
    dst.byte_colorspace = src.byte_colorspace.clone();
    dst.float_buffer = src.float_buffer.clone();
    dst.float_colorspace = src.float_colorspace.clone();
    dst.gpu_texture = None;
    dst.meta = src.meta.clone();
    dst.dither = src.dither;
    dst.userflags = src.userflags;
    dst.metadata = src.metadata.clone();
    dst.ftype = src.ftype;
    dst.foptions_flag = src.foptions_flag;
    dst.foptions_quality = src.foptions_quality;
    dst.foptions_compress = src.foptions_compress;
    dst.filepath = src.filepath.clone();
    dst.fileframe = src.fileframe;
    dst.refcounter = 0;
    Some(dst)
}
/// Single-user copy when shared (refcounter > 0), else the buffer itself.
pub fn imb_make_single_user(ibuf: Box<ImBuf>) -> Option<Box<ImBuf>> {
    if ibuf.refcounter == 0 { Some(ibuf) } else { imb_dup_imbuf(&ibuf) }
}

pub fn imb_get_pixel_count(ibuf: &ImBuf) -> usize {
    ibuf.x.max(0) as usize * ibuf.y.max(0) as usize
}
pub fn imb_get_size_in_memory(ibuf: &ImBuf) -> usize {
    let mut channel_size = 0usize;
    if ibuf.byte_data().is_some() { channel_size += 1; }
    if ibuf.float_data().is_some() { channel_size += 4; }
    std::mem::size_of::<ImBuf>()
        + channel_size * imb_get_pixel_count(ibuf) * ibuf.channels.max(0) as usize
}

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

/// GPU readback backend for host-buffer synchronization.
pub trait GpuReadbackProvider {
    fn read_texture_float(&mut self, texture: u64) -> Option<Vec<f32>>;
}
pub fn imb_ensure_host_buffer<P: GpuReadbackProvider>(ibuf: &mut ImBuf, gpu: &mut P) {
    let Some(texture) = ibuf.gpu_texture else { return };
    if ibuf.userflags & IB_HOST_BUFFER_INVALID == 0 { return; }
    ibuf.userflags &= !IB_HOST_BUFFER_INVALID;
    if let Some(data) = gpu.read_texture_float(texture) {
        ibuf.assign_float_data(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn alloc_and_dup() {
        let mut ib = imb_alloc_imbuf(4, 2, ImBufFlags::BYTE_DATA | ImBufFlags::FLOAT_DATA)
            .unwrap();
        assert_eq!(ib.byte_data().unwrap().len(), 32);
        assert_eq!(ib.float_data().unwrap().len(), 32);
        assert_eq!(ib.ftype, 1);
        assert!((ib.meta.ppm[0] - 72.0 / 0.0254).abs() < 1e-9);
        ib.byte_data_for_write().unwrap()[0] = 7;
        let mut dup = imb_dup_imbuf(&ib).unwrap();
        dup.byte_data_for_write().unwrap()[0] = 9; // copy-on-write
        assert_eq!(ib.byte_data().unwrap()[0], 7);
        assert_eq!(imb_get_pixel_count(&ib), 8);
        assert!(imb_get_size_in_memory(&ib) > 8 * 4 * 5);
        assert!(!imb_alloc_size_ok(u32::MAX, u32::MAX, 4, 4));
        assert_eq!(imb_color_mode_from_channels(2, "GA"), ImColorMode::BwA);
    }
    #[test] fn refcount() {
        let mut ib = imb_alloc_imbuf(1, 1, ImBufFlags::ZERO).unwrap();
        imb_ref_imbuf(&mut ib);
        assert!(!imb_free_imbuf(&mut ib));
        assert!(imb_free_imbuf(&mut ib));
    }
}

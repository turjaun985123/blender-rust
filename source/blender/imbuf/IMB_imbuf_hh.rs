//! Rust equivalent of upstream `source/blender/imbuf/IMB_imbuf.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_imbuf.hh";
pub const ORIGINAL_LINES: u32 = 717;
pub const STATUS: &str = "written-partial: file IO, GPU textures and stereo behind ImBufIoProvider/GpuTextureProvider traits; buffer ops (blend/copy/crop/flip/rotate/scale/convert) implemented";

//! Public ImBuf API: load/save dispatch, allocation entry points, rect
//! operations, scaling, alpha handling, transforms, stereo dimensions.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags {
    pub const ZERO: Self = Self(0);
    pub const BYTE_DATA: Self = Self(1 << 0);
    pub const TEST: Self = Self(1 << 1);
    pub const FLOAT_DATA: Self = Self(1 << 5);
    pub const MULTI_LAYER: Self = Self(1 << 7);
    pub const ALPHA_PREMUL: Self = Self(1 << 12);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for ImBufFlags { type Output=Self; fn bitor(self,r:Self)->Self{Self(self.0|r.0)} }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum ImbFileType {
    #[default] None = 0, Png = 1, Tga = 2, Jpg = 3, Bmp = 4, OpenExr = 5,
    Iris = 6, Psd = 7, Jp2 = 8, RadHdr = 9, Tif = 10, Cineon = 11,
    Dpx = 12, Dds = 13, Webp = 14, Avif = 15,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImbThumbLoadFlags(pub u32);
impl ImbThumbLoadFlags {
    pub const ZERO: Self = Self(0);
    pub const LOAD_LARGE_FILES: Self = Self(1 << 0);
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ImbScaleFilter { #[default] Nearest, Bilinear, Box }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum ImbTransformMode {
    #[default] Regular = 0, CropSrc = 1, WrapRepeat = 2,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GpuTextureCreateFlags(pub u8);
impl GpuTextureCreateFlags {
    pub const HIGH_BIT_DEPTH: Self = Self(1 << 0);
    pub const PREMULTIPLIED: Self = Self(1 << 1);
    pub const LIMIT_SIZE: Self = Self(1 << 2);
    pub const ENABLE_MIPMAPS: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for GpuTextureCreateFlags { type Output=Self; fn bitor(self,r:Self)->Self{Self(self.0|r.0)} }

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32, pub y: i32, pub channels: i32,
    pub color_mode: i8, // 8 BW, 16 BW_A, 24 RGB, 32 RGBA
    pub flags: ImBufFlags,
    pub ftype: ImbFileType,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
    pub dither: f32,
}
impl ImBuf {
    pub fn new(x: i32, y: i32, flags: ImBufFlags) -> Self {
        let mut ib = Self { x, y, channels: 4, color_mode: 32, flags,
            ftype: ImbFileType::Png, ..Default::default() };
        if flags.contains(ImBufFlags::BYTE_DATA) {
            ib.byte_data = Some(vec![0; (x.max(0) * y.max(0) * 4) as usize]);
        }
        if flags.contains(ImBufFlags::FLOAT_DATA) {
            ib.float_data = Some(vec![0.0; (x.max(0) * y.max(0) * 4) as usize]);
        }
        ib
    }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn alpha_affects_rgb(&self) -> bool {
        self.color_mode == 32 || self.color_mode == 16
    }
}

/// File IO + GPU backends.
pub trait ImBufIoProvider {
    fn load_from_memory(&mut self, mem: &[u8], flags: ImBufFlags,
                        filepath: Option<&str>) -> Option<ImBuf>;
    fn load_from_filepath(&mut self, filepath: &str, flags: ImBufFlags)
        -> Option<ImBuf>;
    fn save_image(&mut self, ibuf: &ImBuf, filepath: &str, flags: ImBufFlags) -> bool;
    fn save_image_to_buffer(&mut self, ibuf: &ImBuf, flags: ImBufFlags) -> Vec<u8>;
    fn test_image_type(&mut self, filepath: &str) -> ImbFileType;
}
pub trait GpuTextureProvider {
    fn create_texture(&mut self, name: &str, ibuf: &ImBuf,
                      flags: GpuTextureCreateFlags) -> Option<u64>;
    fn free_texture(&mut self, texture: u64);
}

pub fn imb_ftype_is_supported(ftype: ImbFileType) -> bool { ftype != ImbFileType::None }
pub fn imb_ftype_to_id(ftype: ImbFileType) -> &'static str {
    use ImbFileType::*;
    match ftype { None=>"NONE",Png=>"PNG",Tga=>"TARGA",Jpg=>"JPEG",Bmp=>"BMP",
        OpenExr=>"OPEN_EXR",Iris=>"IRIS",Psd=>"PSD",Jp2=>"JPEG2000",RadHdr=>"HDR",
        Tif=>"TIFF",Cineon=>"CINEON",Dpx=>"DPX",Dds=>"DDS",Webp=>"WEBP",
        Avif=>"AVIF" }
}
pub fn imb_ftype_file_extensions(ftype: ImbFileType) -> &'static [&'static str] {
    use ImbFileType::*;
    match ftype {
        Png=>&[".png"], Tga=>&[".tga"], Jpg=>&[".jpg",".jpeg"], Bmp=>&[".bmp"],
        OpenExr=>&[".exr"], Iris=>&[".rgb",".sgi",".bw"], Psd=>&[".psd"],
        Jp2=>&[".jp2",".j2k"], RadHdr=>&[".hdr"], Tif=>&[".tif",".tiff"],
        Cineon=>&[".cin"], Dpx=>&[".dpx"], Dds=>&[".dds"], Webp=>&[".webp"],
        Avif=>&[".avif"], None=>&[],
    }
}

// ---- Rect operations -------------------------------------------------------
/// Alpha-over blend of one byte pixel (premultiplied math).
pub fn imb_blend_color_byte(dst: &mut [u8; 4], src: &[u8; 4]) {
    let a = src[3] as u32;
    if a == 0 { return; }
    if a == 255 { *dst = *src; return; }
    for c in 0..3 {
        dst[c] = ((src[c] as u32 * a + dst[c] as u32 * (255 - a) + 127) / 255) as u8;
    }
    dst[3] = (a + dst[3] as u32 * (255 - a) / 255) as u8;
}
pub fn imb_blend_color_float(dst: &mut [f32; 4], src: &[f32; 4]) {
    let a = src[3].clamp(0.0, 1.0);
    for c in 0..3 { dst[c] = src[c] * a + dst[c] * (1.0 - a); }
    dst[3] = a + dst[3] * (1.0 - a);
}
/// Copy a rect between float buffers with independent strides (pixels).
#[allow(clippy::too_many_arguments)]
pub fn imb_copy_rect_float(dst: &mut [f32], dst_w: usize, dst_x: usize, dst_y: usize,
        src: &[f32], src_w: usize, src_x: usize, src_y: usize,
        w: usize, h: usize, channels: usize) {
    for row in 0..h {
        let s = ((src_y + row) * src_w + src_x) * channels;
        let d = ((dst_y + row) * dst_w + dst_x) * channels;
        if s + w * channels <= src.len() && d + w * channels <= dst.len() {
            dst[d..d + w * channels].copy_from_slice(&src[s..s + w * channels]);
        }
    }
}
pub fn imb_crop(ibuf: &mut ImBuf, rect_pos: [i32; 2], rect_size: [i32; 2]) {
    let (w, h) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    let (nw, nh) = (rect_size[0].max(0) as usize, rect_size[1].max(0) as usize);
    if let Some(data) = ibuf.byte_data.take() {
        let mut out = vec![0u8; nw * nh * 4];
        for row in 0..nh {
            let sy = rect_pos[1] + row as i32;
            if sy < 0 || sy as usize >= h { continue; }
            for col in 0..nw {
                let sx = rect_pos[0] + col as i32;
                if sx < 0 || sx as usize >= w { continue; }
                let s = (sy as usize * w + sx as usize) * 4;
                let d = (row * nw + col) * 4;
                out[d..d + 4].copy_from_slice(&data[s..s + 4]);
            }
        }
        ibuf.byte_data = Some(out);
    }
    if let Some(data) = ibuf.float_data.take() {
        let ch = ibuf.channels.max(1) as usize;
        let mut out = vec![0.0f32; nw * nh * ch];
        for row in 0..nh {
            let sy = rect_pos[1] + row as i32;
            if sy < 0 || sy as usize >= h { continue; }
            for col in 0..nw {
                let sx = rect_pos[0] + col as i32;
                if sx < 0 || sx as usize >= w { continue; }
                let s = (sy as usize * w + sx as usize) * ch;
                let d = (row * nw + col) * ch;
                out[d..d + ch].copy_from_slice(&data[s..s + ch]);
            }
        }
        ibuf.float_data = Some(out);
    }
    ibuf.x = rect_size[0];
    ibuf.y = rect_size[1];
}
pub fn imb_flipx(ibuf: &mut ImBuf) {
    let (w, h) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    if let Some(d) = ibuf.byte_data.as_mut() {
        for y in 0..h { for x in 0..w / 2 {
            let (a, b) = ((y * w + x) * 4, (y * w + w - 1 - x) * 4);
            for c in 0..4 { d.swap(a + c, b + c); }
        } }
    }
    let ch = ibuf.channels.max(1) as usize;
    if let Some(d) = ibuf.float_data.as_mut() {
        for y in 0..h { for x in 0..w / 2 {
            let (a, b) = ((y * w + x) * ch, (y * w + w - 1 - x) * ch);
            for c in 0..ch { d.swap(a + c, b + c); }
        } }
    }
}
pub fn imb_flipy(ibuf: &mut ImBuf) {
    let (w, h) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    if let Some(d) = ibuf.byte_data.as_mut() {
        for y in 0..h / 2 {
            let (a, b) = (y * w * 4, (h - 1 - y) * w * 4);
            for i in 0..w * 4 { d.swap(a + i, b + i); }
        }
    }
    let ch = ibuf.channels.max(1) as usize;
    if let Some(d) = ibuf.float_data.as_mut() {
        for y in 0..h / 2 {
            let (a, b) = (y * w * ch, (h - 1 - y) * w * ch);
            for i in 0..w * ch { d.swap(a + i, b + i); }
        }
    }
}
/// Rotate by a multiple of 90 degrees. Returns false otherwise.
pub fn imb_rotate_orthogonal(ibuf: &mut ImBuf, degrees: i32) -> bool {
    let turns = ((degrees % 360) + 360) % 360;
    if turns % 90 != 0 { return false; }
    for _ in 0..turns / 90 {
        let (w, h) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
        if let Some(d) = ibuf.byte_data.take() {
            let mut out = vec![0u8; d.len()];
            for y in 0..h { for x in 0..w {
                let s = (y * w + x) * 4;
                let (nx, ny) = (h - 1 - y, x);
                let t = (ny * h + nx) * 4;
                out[t..t + 4].copy_from_slice(&d[s..s + 4]);
            } }
            ibuf.byte_data = Some(out);
        }
        let ch = ibuf.channels.max(1) as usize;
        if let Some(d) = ibuf.float_data.take() {
            let mut out = vec![0.0f32; d.len()];
            for y in 0..h { for x in 0..w {
                let s = (y * w + x) * ch;
                let t = (x * h + (h - 1 - y)) * ch;
                out[t..t + ch].copy_from_slice(&d[s..s + ch]);
            } }
            ibuf.float_data = Some(out);
        }
        std::mem::swap(&mut ibuf.x, &mut ibuf.y);
    }
    true
}
pub fn imb_rectfill(ibuf: &mut ImBuf, col: [f32; 4]) {
    if let Some(d) = ibuf.float_data.as_mut() {
        for px in d.chunks_exact_mut(4) { px.copy_from_slice(&col); }
    }
    if let Some(d) = ibuf.byte_data.as_mut() {
        let byte_col = col.map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        for px in d.chunks_exact_mut(4) { px.copy_from_slice(&byte_col); }
    }
}
pub fn imb_rectfill_alpha(ibuf: &mut ImBuf, value: f32) {
    if let Some(d) = ibuf.float_data.as_mut() {
        for px in d.chunks_exact_mut(4) { px[3] = value; }
    }
    if let Some(d) = ibuf.byte_data.as_mut() {
        let v = (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        for px in d.chunks_exact_mut(4) { px[3] = v; }
    }
}

// ---- Conversions -----------------------------------------------------------
pub fn imb_buffer_float_from_byte(dst: &mut [f32], src: &[u8]) {
    for (d, s) in dst.iter_mut().zip(src.iter()) { *d = *s as f32 / 255.0; }
}
pub fn imb_buffer_byte_from_float(dst: &mut [u8], src: &[f32], dither: f32) {
    for (i, (d, s)) in dst.iter_mut().zip(src.iter()).enumerate() {
        // Deterministic hash dither in [-0.5, 0.5] * dither.
        let hash = ((i as u32).wrapping_mul(2654435761) >> 24) as f32 / 255.0 - 0.5;
        *d = ((s.clamp(0.0, 1.0) + hash * dither / 255.0) * 255.0 + 0.5)
            .clamp(0.0, 255.0) as u8;
    }
}
pub fn imb_float_from_byte(ibuf: &mut ImBuf) {
    if let Some(bytes) = &ibuf.byte_data {
        let mut floats = vec![0.0f32; bytes.len()];
        imb_buffer_float_from_byte(&mut floats, bytes);
        ibuf.float_data = Some(floats);
        ibuf.channels = 4;
    }
}
pub fn imb_byte_from_float(ibuf: &mut ImBuf) {
    if let Some(floats) = &ibuf.float_data {
        let mut bytes = vec![0u8; floats.len()];
        imb_buffer_byte_from_float(&mut bytes, floats, ibuf.dither);
        ibuf.byte_data = Some(bytes);
    }
}
pub fn imb_color_to_bw(ibuf: &mut ImBuf) {
    // Rec.709 luma coefficients.
    if let Some(d) = ibuf.float_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            let l = 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];
            px[0] = l; px[1] = l; px[2] = l;
        }
    }
    if let Some(d) = ibuf.byte_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            let l = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32
                     + 0.0722 * px[2] as f32 + 0.5) as u8;
            px[0] = l; px[1] = l; px[2] = l;
        }
    }
    ibuf.color_mode = if ibuf.alpha_affects_rgb() { 16 } else { 8 };
}
pub fn imb_saturation(ibuf: &mut ImBuf, sat: f32) {
    if let Some(d) = ibuf.float_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            let l = 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];
            for c in 0..3 { px[c] = l + (px[c] - l) * sat; }
        }
    }
}
pub fn imb_premultiply_alpha(ibuf: &mut ImBuf) {
    if let Some(d) = ibuf.float_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            let a = px[3];
            for c in 0..3 { px[c] *= a; }
        }
    }
    if let Some(d) = ibuf.byte_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            let a = px[3] as u32;
            for c in 0..3 { px[c] = ((px[c] as u32 * a + 127) / 255) as u8; }
        }
    }
    ibuf.flags = ibuf.flags | ImBufFlags::ALPHA_PREMUL;
}
pub fn imb_unpremultiply_alpha(ibuf: &mut ImBuf) {
    if let Some(d) = ibuf.float_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            if px[3] != 0.0 { for c in 0..3 { px[c] /= px[3]; } }
        }
    }
    if let Some(d) = ibuf.byte_data.as_mut() {
        for px in d.chunks_exact_mut(4) {
            let a = px[3] as u32;
            if a != 0 && a != 255 {
                for c in 0..3 {
                    px[c] = (((px[c] as u32 * 255) + a / 2) / a).min(255) as u8;
                }
            }
        }
    }
}
/// Composite float rect over a solid background color.
pub fn imb_alpha_under_color_float(rect: &mut [f32], backcol: [f32; 3]) {
    for px in rect.chunks_exact_mut(4) {
        let a = px[3].clamp(0.0, 1.0);
        for c in 0..3 { px[c] = px[c] * a + backcol[c] * (1.0 - a); }
        px[3] = 1.0;
    }
}

// ---- Scaling ---------------------------------------------------------------
/// Box-filter downscale (area average) for float data.
pub fn imb_scale_box_float(src: &[f32], src_size: [usize; 2], channels: usize,
                           dst_size: [usize; 2]) -> Vec<f32> {
    let mut dst = vec![0.0f32; dst_size[0] * dst_size[1] * channels];
    if src_size[0] == 0 || src_size[1] == 0 { return dst; }
    for dy in 0..dst_size[1] {
        let y0 = dy * src_size[1] / dst_size[1].max(1);
        let y1 = ((dy + 1) * src_size[1] / dst_size[1].max(1)).max(y0 + 1)
            .min(src_size[1]);
        for dx in 0..dst_size[0] {
            let x0 = dx * src_size[0] / dst_size[0].max(1);
            let x1 = ((dx + 1) * src_size[0] / dst_size[0].max(1)).max(x0 + 1)
                .min(src_size[0]);
            let count = ((x1 - x0) * (y1 - y0)) as f32;
            for sy in y0..y1 { for sx in x0..x1 {
                let s = (sy * src_size[0] + sx) * channels;
                let d = (dy * dst_size[0] + dx) * channels;
                for c in 0..channels { dst[d + c] += src[s + c] / count; }
            } }
        }
    }
    dst
}
pub fn imb_scale(ibuf: &mut ImBuf, new_size: [i32; 2], filter: ImbScaleFilter) -> bool {
    if new_size[0] <= 0 || new_size[1] <= 0 { return false; }
    let (sw, sh) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    let (dw, dh) = (new_size[0] as usize, new_size[1] as usize);
    if let Some(data) = ibuf.float_data.take() {
        let ch = ibuf.channels.max(1) as usize;
        ibuf.float_data = Some(match filter {
            ImbScaleFilter::Box => imb_scale_box_float(&data, [sw, sh], ch, [dw, dh]),
            _ => scale_generic(&data, sw, sh, ch, dw, dh,
                               filter == ImbScaleFilter::Bilinear),
        });
    }
    if let Some(data) = ibuf.byte_data.take() {
        let floats: Vec<f32> = data.iter().map(|b| *b as f32 / 255.0).collect();
        let scaled = match filter {
            ImbScaleFilter::Box => imb_scale_box_float(&floats, [sw, sh], 4, [dw, dh]),
            _ => scale_generic(&floats, sw, sh, 4, dw, dh,
                               filter == ImbScaleFilter::Bilinear),
        };
        ibuf.byte_data = Some(scaled.iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8).collect());
    }
    ibuf.x = new_size[0];
    ibuf.y = new_size[1];
    true
}
fn scale_generic(src: &[f32], sw: usize, sh: usize, ch: usize,
                 dw: usize, dh: usize, bilinear: bool) -> Vec<f32> {
    let mut dst = vec![0.0f32; dw * dh * ch];
    if sw == 0 || sh == 0 { return dst; }
    for dy in 0..dh {
        let v = (dy as f32 + 0.5) * sh as f32 / dh as f32 - 0.5;
        for dx in 0..dw {
            let u = (dx as f32 + 0.5) * sw as f32 / dw as f32 - 0.5;
            let d = (dy * dw + dx) * ch;
            if bilinear {
                let x0 = u.floor() as i32; let y0 = v.floor() as i32;
                let fx = u - x0 as f32; let fy = v - y0 as f32;
                for (ox, oy, wgt) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),
                                      (0,1,(1.0-fx)*fy),(1,1,fx*fy)] {
                    let sx = (x0 + ox).clamp(0, sw as i32 - 1) as usize;
                    let sy = (y0 + oy).clamp(0, sh as i32 - 1) as usize;
                    let s = (sy * sw + sx) * ch;
                    for c in 0..ch { dst[d + c] += src[s + c] * wgt; }
                }
            } else {
                let sx = (u.round() as i32).clamp(0, sw as i32 - 1) as usize;
                let sy = (v.round() as i32).clamp(0, sh as i32 - 1) as usize;
                let s = (sy * sw + sx) * ch;
                dst[d..d + ch].copy_from_slice(&src[s..s + ch]);
            }
        }
    }
    dst
}
pub fn imb_scale_into_new(ibuf: &ImBuf, new_size: [i32; 2],
                          filter: ImbScaleFilter) -> Option<ImBuf> {
    let mut copy = ibuf.clone();
    if imb_scale(&mut copy, new_size, filter) { Some(copy) } else { None }
}

// ---- Stereo ----------------------------------------------------------------
/// Side-by-side / top-bottom stereo dimensions (mode: 's' side-by-side,
/// 't' top-bottom, 'a' anaglyph/single).
pub fn imb_stereo3d_write_dimensions(mode: u8, is_squeezed: bool,
        width: usize, height: usize) -> (usize, usize) {
    match mode {
        b's' => if is_squeezed { (width, height) } else { (width * 2, height) },
        b't' => if is_squeezed { (width, height) } else { (width, height * 2) },
        _ => (width, height),
    }
}
pub fn imb_stereo3d_read_dimensions(mode: u8, is_squeezed: bool,
        width: usize, height: usize) -> (usize, usize) {
    match mode {
        b's' => if is_squeezed { (width / 2, height) } else { (width, height) },
        b't' => if is_squeezed { (width, height / 2) } else { (width, height) },
        _ => (width, height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ops() {
        let mut ib = ImBuf::new(2, 2, ImBufFlags::BYTE_DATA);
        imb_rectfill(&mut ib, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(ib.byte_data.as_ref().unwrap()[0], 255);
        imb_float_from_byte(&mut ib);
        imb_color_to_bw(&mut ib);
        assert_eq!(ib.color_mode, 16);
        assert!(imb_scale(&mut ib, [1, 1], ImbScaleFilter::Box));
        assert_eq!((ib.x, ib.y), (1, 1));
        let mut dst = [0u8, 0, 0, 255];
        imb_blend_color_byte(&mut dst, &[255, 255, 255, 128]);
        assert_eq!(dst[0], 128);
        assert_eq!(imb_stereo3d_write_dimensions(b's', false, 100, 50), (200, 50));
        assert_eq!(imb_stereo3d_read_dimensions(b't', true, 100, 50), (100, 25));
    }
    #[test] fn rotate_flip_crop() {
        let mut ib = ImBuf::new(2, 1, ImBufFlags::BYTE_DATA);
        ib.byte_data = Some(vec![255,0,0,255, 0,255,0,255]);
        assert!(imb_rotate_orthogonal(&mut ib, 90));
        assert_eq!((ib.x, ib.y), (1, 2));
        assert!(!imb_rotate_orthogonal(&mut ib, 45));
        imb_flipy(&mut ib);
        imb_crop(&mut ib, [0, 0], [1, 1]);
        assert_eq!(ib.byte_data.unwrap().len(), 4);
    }
}

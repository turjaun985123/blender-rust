//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/cineon_dpx.cc` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/cineon_dpx.cc";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written-partial: DPX shares the Cineon log path as upstream (no separate DPX header); ImBuf modeled locally";

//! Cineon/DPX load/save glue: float RGBA <-> 10-bit log, with vertical
//! flip (Cineon rows are top-first, ImBuf rows bottom-first).

pub const CINEON_FILE_MAGIC: u32 = 0x802A_5FD7;
pub const CINEON_UNDEFINED_U32: u32 = 0xFFFF_FFFF;
pub const CINEON_MAIN_HEADER_SIZE: usize = 2048;
pub mod transfer { pub const PRINTING_DENSITY: i32 = 1; pub const LINEAR: i32 = 2; }
pub mod descriptor {
    pub const RED: i32 = 1; pub const GREEN: i32 = 2; pub const BLUE: i32 = 3;
    pub const LUMINANCE: i32 = 6; pub const RGB: i32 = 50;
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LogImageElement {
    pub depth: i32, pub bits_per_sample: i32, pub data_offset: i32,
    pub packing: i32, pub transfer: i32, pub descriptor: i32,
    pub ref_low_data: u32, pub ref_high_data: u32,
    pub ref_low_quantity: f32, pub ref_high_quantity: f32, pub max_value: f32,
}
#[derive(Clone, Debug)]
pub struct LogImageFile {
    pub width: i32, pub height: i32, pub num_elements: i32, pub depth: i32,
    pub element: [LogImageElement; 8],
    pub reference_black: f32, pub reference_white: f32, pub gamma: f32,
    pub mem_buffer: Vec<u8>, pub mem_cursor: usize, pub is_msb: bool,
}
impl Default for LogImageFile {
    fn default() -> Self {
        Self { width: 0, height: 0, num_elements: 0, depth: 0,
            element: [LogImageElement::default(); 8],
            reference_black: 95.0, reference_white: 685.0, gamma: 1.7,
            mem_buffer: Vec::new(), mem_cursor: 0, is_msb: true }
    }
}
pub fn get_row_length(width: usize, element: &LogImageElement) -> usize {
    let depth = element.depth.max(0) as usize;
    match element.bits_per_sample {
        1 => ((width * depth).saturating_sub(1) / 32 + 1) * 4,
        8 => ((width * depth).saturating_sub(1) / 4 + 1) * 4,
        10 => match element.packing {
            0 => ((width * depth * 10).saturating_sub(1) / 32 + 1) * 4,
            1 | 2 => ((width * depth).saturating_sub(1) / 3 + 1) * 4,
            _ => 0,
        },
        12 => match element.packing {
            0 => ((width * depth * 12).saturating_sub(1) / 32 + 1) * 4,
            1 | 2 => width * depth * 2,
            _ => 0,
        },
        16 => width * depth * 2,
        _ => 0,
    }
}
fn rd_u32(buf: &[u8], pos: usize, msb: bool) -> u32 {
    let b = [buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]];
    if msb { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) }
}
fn rd_f32(buf: &[u8], pos: usize, msb: bool) -> f32 { f32::from_bits(rd_u32(buf, pos, msb)) }
fn wr_u32(buf: &mut [u8], pos: usize, v: u32, msb: bool) {
    let b = if msb { v.to_be_bytes() } else { v.to_le_bytes() };
    buf[pos..pos + 4].copy_from_slice(&b);
}
fn wr_f32(buf: &mut [u8], pos: usize, v: f32, msb: bool) { wr_u32(buf, pos, v.to_bits(), msb); }
fn copy_cstr(dst: &mut [u8], src: &str) {
    dst.fill(0);
    let n = src.len().min(dst.len().saturating_sub(1));
    dst[..n].copy_from_slice(&src.as_bytes()[..n]);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags {
    pub const FLOAT_DATA: Self = Self(1 << 5);
    pub const TEST: Self = Self(1 << 1);
    pub const ALPHA_PREMUL: Self = Self(1 << 12);
    pub const ALPHA_DETECT: Self = Self(1 << 13);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for ImBufFlags { type Output=Self; fn bitor(self,r:Self)->Self{Self(self.0|r.0)} }

pub const IMB_FTYPE_CINEON: i8 = 11;

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32, pub y: i32,
    pub channels: i32,
    /// 24 = RGB, 32 = RGBA (ImColorMode values).
    pub color_mode: i8,
    pub flags: ImBufFlags,
    pub ftype: i8,
    pub float_data: Option<Vec<f32>>,
    pub byte_data: Option<Vec<u8>>,
}
#[derive(Clone, Debug, Default)]
pub struct ImFileColorSpace {
    pub metadata_colorspace: String,
    pub is_hdr_float: bool,
}

pub fn imb_is_a_cineon(mem: &[u8]) -> bool {
    if mem.len() < 4 { return false; }
    let be = u32::from_be_bytes([mem[0], mem[1], mem[2], mem[3]]);
    let le = u32::from_le_bytes([mem[0], mem[1], mem[2], mem[3]]);
    be == CINEON_FILE_MAGIC || le == CINEON_FILE_MAGIC
}
pub fn imb_is_a_dpx(mem: &[u8]) -> bool {
    // DPX magic "SDPX" (big-endian) or "XPDS" (little-endian).
    mem.len() >= 4 && (&mem[..4] == b"SDPX" || &mem[..4] == b"XPDS")
}

fn float_uint(value: f32, max: u32) -> u32 {
    if value < 0.0 { return 0; }
    if value > 1.0 - 0.5 / max as f32 { return max; }
    (max as f32 * value + 0.5) as u32
}
const NEGATIVE_FILM_GAMMA: f32 = 0.6;
fn log_to_lin_lut(image: &LogImageFile, e: &LogImageElement) -> Vec<f32> {
    let step = e.ref_high_quantity / e.max_value;
    let gain = e.max_value / (1.0 - 10f32.powf(
        (image.reference_black - image.reference_white) * step
            / NEGATIVE_FILM_GAMMA * image.gamma / 1.7));
    let offset = gain - e.max_value;
    (0..=e.max_value as usize).map(|i| {
        if (i as f32) < image.reference_black { 0.0 }
        else { (10f32.powf((i as f32 - image.reference_white) * step
                    / NEGATIVE_FILM_GAMMA * image.gamma / 1.7) * gain - offset)
                / e.max_value }
    }).collect()
}
fn lin_to_log_lut(image: &LogImageFile, e: &LogImageElement) -> Vec<f32> {
    let step = e.ref_high_quantity / e.max_value;
    let gain = e.max_value / (1.0 - 10f32.powf(
        (image.reference_black - image.reference_white) * step
            / NEGATIVE_FILM_GAMMA * image.gamma / 1.7));
    let offset = gain - e.max_value;
    (0..=e.max_value as usize).map(|i| {
        (image.reference_white
            + ((i as f32 + offset) / gain).powf(1.7 / image.gamma).log10()
                / (step / NEGATIVE_FILM_GAMMA)) / e.max_value
    }).collect()
}
fn srgb_to_lin(v: f32) -> f32 {
    if v < 0.04045 { v.max(0.0) / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn lin_to_srgb(v: f32) -> f32 {
    if v < 0.0031308 { v.max(0.0) * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// Minimal header parse (same rules as cineonlib) for the load path.
fn parse_header(mem: &[u8]) -> Option<LogImageFile> {
    if mem.len() < CINEON_MAIN_HEADER_SIZE { return None; }
    let is_msb = if rd_u32(mem, 0, true) == CINEON_FILE_MAGIC { true }
        else if rd_u32(mem, 0, false) == CINEON_FILE_MAGIC { false }
        else { return None; };
    let mut image = LogImageFile { is_msb, mem_buffer: mem.to_vec(), ..Default::default() };
    image.width = rd_u32(mem, 200, is_msb) as i32;
    image.height = rd_u32(mem, 204, is_msb) as i32;
    if image.width == 0 || image.height == 0 { return None; }
    image.depth = mem[193] as i32;
    image.num_elements = match mem[684] { 0 => 1, 2 => image.depth, _ => return None };
    match image.depth {
        1 => { image.element[0].descriptor = descriptor::LUMINANCE;
               image.element[0].transfer = transfer::LINEAR;
               image.element[0].depth = 1; }
        3 if image.num_elements == 1 => {
            image.element[0].descriptor = descriptor::RGB;
            image.element[0].transfer = transfer::PRINTING_DENSITY;
            image.element[0].depth = 3; }
        3 if image.num_elements == 3 => {
            for (i, d) in [descriptor::RED, descriptor::GREEN, descriptor::BLUE]
                    .iter().enumerate() {
                image.element[i].descriptor = *d;
                image.element[i].transfer = transfer::PRINTING_DENSITY;
                image.element[i].depth = 1;
            } }
        _ => return None,
    }
    let mut data_offset = rd_u32(mem, 4, is_msb) as i32;
    for i in 0..image.num_elements as usize {
        let base = 196 + i * 28;
        let e = &mut image.element[i];
        e.bits_per_sample = mem[base + 2] as i32;
        e.max_value = (1u64 << e.bits_per_sample.max(0)) as f32 - 1.0;
        e.ref_low_data = rd_u32(mem, base + 12, is_msb);
        e.ref_low_quantity = rd_f32(mem, base + 16, is_msb);
        e.ref_high_data = rd_u32(mem, base + 20, is_msb);
        e.ref_high_quantity = rd_f32(mem, base + 24, is_msb);
        e.packing = match mem[685] { 0 => 0, 5 => 1, 6 => 2, _ => return None };
        if e.ref_low_data == CINEON_UNDEFINED_U32 { e.ref_low_data = 0; }
        if e.ref_high_data == CINEON_UNDEFINED_U32 { e.ref_high_data = e.max_value as u32; }
        if e.ref_low_quantity.is_nan() { e.ref_low_quantity = 0.0; }
        if e.ref_high_quantity.is_nan() {
            e.ref_high_quantity = if e.transfer == transfer::PRINTING_DENSITY {
                2.048 } else { e.max_value };
        }
        e.data_offset = data_offset;
        data_offset += image.height * get_row_length(image.width as usize, e) as i32;
    }
    image.reference_black = 95.0 / 1023.0 * image.element[0].max_value;
    image.reference_white = 685.0 / 1023.0 * image.element[0].max_value;
    image.gamma = 1.7;
    Some(image)
}

/// Extract normalized samples of one element (10-bit packed/unpacked,
/// 8/16-bit; other depths unsupported here).
fn element_samples(image: &LogImageFile, e: &LogImageElement) -> Option<Vec<f32>> {
    let w = image.width as usize; let h = image.height as usize;
    let depth = e.depth.max(0) as usize;
    let per_row = w * depth;
    let buf = &image.mem_buffer;
    let base = e.data_offset.max(0) as usize;
    let mut data = vec![0.0f32; per_row * h];
    match e.bits_per_sample {
        10 if e.packing == 1 || e.packing == 2 => {
            let start = if e.packing == 1 { 22 } else { 20 };
            let mut pos = base;
            for y in 0..h {
                let mut offset = -1i32; let mut pixel = 0u32;
                for x in 0..per_row {
                    if offset < 0 {
                        offset = start;
                        if pos + 4 > buf.len() { return None; }
                        pixel = rd_u32(buf, pos, image.is_msb); pos += 4;
                    }
                    data[y * per_row + x] = ((pixel >> offset) & 0x3FF) as f32 / 1023.0;
                    offset -= 10;
                }
            }
        }
        8 => {
            let row_len = get_row_length(w, e);
            for y in 0..h { for x in 0..per_row {
                data[y * per_row + x] = *buf.get(base + y * row_len + x)? as f32 / 255.0;
            } }
        }
        16 => {
            for i in 0..per_row * h {
                let p = base + i * 2;
                if p + 2 > buf.len() { return None; }
                let v = if image.is_msb { u16::from_be_bytes([buf[p], buf[p + 1]]) }
                        else { u16::from_le_bytes([buf[p], buf[p + 1]]) };
                data[i] = v as f32 / 65535.0;
            }
        }
        _ => return None,
    }
    Some(data)
}

pub fn imb_load_cineon(mem: &[u8], flags: ImBufFlags,
                       r_colorspace: &mut ImFileColorSpace) -> Option<ImBuf> {
    if !imb_is_a_cineon(mem) { return None; }
    imb_load_dpx_cineon(mem, flags, r_colorspace)
}
fn imb_load_dpx_cineon(mem: &[u8], flags: ImBufFlags,
                       r_colorspace: &mut ImFileColorSpace) -> Option<ImBuf> {
    let image = parse_header(mem)?;
    let mut ibuf = ImBuf { x: image.width, y: image.height, channels: 4,
        color_mode: 32, flags: ImBufFlags::FLOAT_DATA | flags,
        ftype: IMB_FTYPE_CINEON, ..Default::default() };
    if !flags.contains(ImBufFlags::TEST) {
        let pixels = (image.width * image.height) as usize;
        let mut rgba = vec![0.0f32; pixels * 4];
        if image.num_elements == 1 && image.element[0].descriptor == descriptor::RGB {
            let samples = element_samples(&image, &image.element[0])?;
            let lut = log_to_lin_lut(&image, &image.element[0]);
            for i in 0..pixels {
                for c in 0..3 {
                    let v = lut[float_uint(samples[i * 3 + c], 1023) as usize];
                    rgba[i * 4 + c] = srgb_to_lin(v);
                }
                rgba[i * 4 + 3] = 1.0;
            }
        } else if image.num_elements == 3 {
            let lut = log_to_lin_lut(&image, &image.element[0]);
            for c in 0..3 {
                let samples = element_samples(&image, &image.element[c])?;
                for i in 0..pixels {
                    rgba[i * 4 + c] =
                        srgb_to_lin(lut[float_uint(samples[i], 1023) as usize]);
                }
            }
            for i in 0..pixels { rgba[i * 4 + 3] = 1.0; }
        } else if image.element[0].descriptor == descriptor::LUMINANCE {
            let samples = element_samples(&image, &image.element[0])?;
            let e = &image.element[0];
            let hi = e.ref_high_data as f32 / e.max_value;
            let lo = e.ref_low_data as f32 / e.max_value;
            for i in 0..pixels {
                let v = ((samples[i] - lo) / (hi - lo)).clamp(0.0, 1.0);
                rgba[i * 4] = v; rgba[i * 4 + 1] = v; rgba[i * 4 + 2] = v;
                rgba[i * 4 + 3] = 1.0;
            }
        } else { return None; }
        flip_y_rgba(&mut rgba, image.width as usize, image.height as usize);
        ibuf.float_data = Some(rgba);
    }
    if flags.contains(ImBufFlags::ALPHA_DETECT) {
        ibuf.flags = ibuf.flags | ImBufFlags::ALPHA_PREMUL;
    }
    r_colorspace.is_hdr_float = true;
    Some(ibuf)
}
fn flip_y_rgba(data: &mut [f32], w: usize, h: usize) {
    let row = w * 4;
    for y in 0..h / 2 {
        let (top, bottom) = (y * row, (h - 1 - y) * row);
        for i in 0..row { data.swap(top + i, bottom + i); }
    }
}

/// Save as 10-bit log Cineon; returns the encoded bytes (file write is the
/// caller's). Only RGB/RGBA color modes are supported.
pub fn imb_save_cineon(ibuf: &ImBuf, filepath: &str) -> Option<Vec<u8>> {
    if ibuf.color_mode != 24 && ibuf.color_mode != 32 { return None; }
    let has_alpha = ibuf.color_mode == 32;
    let (w, h) = (ibuf.x.max(0) as usize, ibuf.y.max(0) as usize);
    if w == 0 || h == 0 { return None; }
    // Gather RGBA floats, flipping vertically; byte data is sRGB-encoded
    // (data_is_linear = false), float data is linear.
    let mut rgba = vec![0.0f32; w * h * 4];
    let data_is_linear;
    if let Some(floats) = &ibuf.float_data {
        if floats.len() < w * h * 4 { return None; }
        for y in 0..h {
            let src = y * w * 4;
            let dst = (h - 1 - y) * w * 4;
            rgba[dst..dst + w * 4].copy_from_slice(&floats[src..src + w * 4]);
        }
        data_is_linear = true;
    } else if let Some(bytes) = &ibuf.byte_data {
        if bytes.len() < w * h * 4 { return None; }
        for y in 0..h {
            for x in 0..w {
                let src = (y * w + x) * 4;
                let dst = ((h - 1 - y) * w + x) * 4;
                for c in 0..3 { rgba[dst + c] = bytes[src + c] as f32 / 255.0; }
                rgba[dst + 3] = if has_alpha { bytes[src + 3] as f32 / 255.0 } else { 1.0 };
            }
        }
        data_is_linear = false;
    } else { return None; }

    let mut image = LogImageFile { width: ibuf.x, height: ibuf.y, depth: 3,
        num_elements: 1, is_msb: true, reference_black: 95.0,
        reference_white: 685.0, gamma: 1.7, ..Default::default() };
    image.element[0] = LogImageElement {
        depth: 3, bits_per_sample: 10, data_offset: CINEON_MAIN_HEADER_SIZE as i32,
        packing: 1, transfer: transfer::PRINTING_DENSITY,
        descriptor: descriptor::RGB, ref_low_data: 0, ref_high_data: 1023,
        ref_low_quantity: 0.0, ref_high_quantity: 2.048, max_value: 1023.0 };
    let lut = lin_to_log_lut(&image, &image.element[0]);
    let mut out = vec![0u8; CINEON_MAIN_HEADER_SIZE];
    wr_u32(&mut out, 0, CINEON_FILE_MAGIC, true);
    wr_u32(&mut out, 4, CINEON_MAIN_HEADER_SIZE as u32, true);
    wr_u32(&mut out, 8, 192 + 520 + 312, true);
    let row_len = get_row_length(w, &image.element[0]);
    wr_u32(&mut out, 20, (CINEON_MAIN_HEADER_SIZE + h * row_len) as u32, true);
    copy_cstr(&mut out[24..32], "v4.5");
    let short = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    copy_cstr(&mut out[32..132], short);
    out[193] = 3;
    for i in 0..3 {
        let base = 196 + i * 28;
        out[base + 1] = i as u8;
        out[base + 2] = 10;
        wr_u32(&mut out, base + 4, ibuf.x as u32, true);
        wr_u32(&mut out, base + 8, ibuf.y as u32, true);
        wr_u32(&mut out, base + 20, 1023, true);
        wr_f32(&mut out, base + 24, 2.048, true);
    }
    copy_cstr(&mut out[456..656], "Blender");
    out[685] = 5; // packing: three 10-bit samples per word
    for y in 0..h {
        let mut row = vec![0u8; row_len];
        let mut offset = 22i32; let mut index = 0usize; let mut pixel = 0u32;
        for x in 0..w * 3 {
            let mut v = rgba[y * w * 4 + (x / 3) * 4 + x % 3];
            if data_is_linear { v = lin_to_srgb(v); }
            let log_v = lut[float_uint(v, 1023) as usize];
            pixel |= float_uint(log_v, 1023) << offset;
            offset -= 10;
            if offset < 0 {
                wr_u32(&mut row, index * 4, pixel, true);
                index += 1; pixel = 0; offset = 22;
            }
        }
        if pixel != 0 && index * 4 + 4 <= row_len {
            wr_u32(&mut row, index * 4, pixel, true);
        }
        out.extend_from_slice(&row);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn save_load_round_trip() {
        let ibuf = ImBuf { x: 2, y: 2, channels: 4, color_mode: 32,
            float_data: Some(vec![
                0.0,0.0,0.0,1.0, 1.0,1.0,1.0,1.0,
                0.18,0.18,0.18,1.0, 0.5,0.25,0.125,1.0]),
            ..Default::default() };
        let bytes = imb_save_cineon(&ibuf, "/tmp/x.cin").unwrap();
        assert!(imb_is_a_cineon(&bytes));
        let mut cs = ImFileColorSpace::default();
        let loaded = imb_load_cineon(&bytes, ImBufFlags::ALPHA_DETECT, &mut cs).unwrap();
        assert_eq!((loaded.x, loaded.y), (2, 2));
        assert!(cs.is_hdr_float);
        let data = loaded.float_data.unwrap();
        // Bottom row of source is first after flip handling round-trip.
        assert!((data[0] - 0.0).abs() < 0.02);
        assert!((data[4] - 1.0).abs() < 0.05);
        assert!((data[8] - 0.18).abs() < 0.02);
    }
}

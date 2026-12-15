//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/cineonlib.cc` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/cineonlib.cc";
pub const ORIGINAL_LINES: u32 = 399;
pub const STATUS: &str = "written-partial: creation writes header to an in-memory sink instead of a FILE; date/time fields caller-supplied";

//! Cineon open/create: header parsing with undefined-field defaults,
//! reference black/white scaling, and 10-bit RGB header generation.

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

static VERBOSE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub fn cineon_set_verbose(verbosity: i32) {
    VERBOSE.store(verbosity, std::sync::atomic::Ordering::Relaxed);
}

// Header field offsets (main header layout, 2048 bytes total).
const OFF_MAGIC: usize = 0;
const OFF_DATA_OFFSET: usize = 4;
const OFF_ELEMENTS_PER_IMAGE: usize = 193;
const OFF_ELEMENT0: usize = 196;
const ELEMENT_STRIDE: usize = 28;
const OFF_LABEL: usize = 456;
const OFF_INTERLEAVE: usize = 684;
const OFF_PACKING: usize = 685;

/// Fill a 2048-byte main header for a 10-bit RGB image.
pub fn fill_cineon_main_header(image: &LogImageFile, filepath: &str, creator: &str,
                               creation_date: &str, creation_time: &str)
        -> [u8; CINEON_MAIN_HEADER_SIZE] {
    let msb = image.is_msb;
    let mut h = [0u8; CINEON_MAIN_HEADER_SIZE];
    wr_u32(&mut h, OFF_MAGIC, CINEON_FILE_MAGIC, msb);
    wr_u32(&mut h, OFF_DATA_OFFSET, image.element[0].data_offset as u32, msb);
    // gen_hdr_size = file(192) + image(520) + origination(312).
    wr_u32(&mut h, 8, 192 + 520 + 312, msb);
    let file_size = image.element[0].data_offset as usize
        + image.height.max(0) as usize
            * get_row_length(image.width.max(0) as usize, &image.element[0]);
    wr_u32(&mut h, 20, file_size as u32, msb);
    copy_cstr(&mut h[24..32], "v4.5");
    copy_cstr(&mut h[32..132], filepath);
    copy_cstr(&mut h[132..144], creation_date);
    copy_cstr(&mut h[144..156], creation_time);
    h[192] = 0; // orientation
    h[OFF_ELEMENTS_PER_IMAGE] = image.depth as u8;
    for i in 0..3 {
        let base = OFF_ELEMENT0 + i * ELEMENT_STRIDE;
        h[base] = 0;                 // descriptor1
        h[base + 1] = i as u8;       // descriptor2
        h[base + 2] = image.element[0].bits_per_sample as u8;
        wr_u32(&mut h, base + 4, image.width as u32, msb);
        wr_u32(&mut h, base + 8, image.height as u32, msb);
        wr_u32(&mut h, base + 12, image.element[0].ref_low_data, msb);
        wr_f32(&mut h, base + 16, image.element[0].ref_low_quantity, msb);
        wr_u32(&mut h, base + 20, image.element[0].ref_high_data, msb);
        wr_f32(&mut h, base + 24, image.element[0].ref_high_quantity, msb);
    }
    copy_cstr(&mut h[OFF_LABEL..OFF_LABEL + 200], creator);
    h[OFF_INTERLEAVE] = 0;
    h[OFF_PACKING] = match image.element[0].packing { 0 => 0, 1 => 5, 2 => 6, _ => 0 };
    h[686] = 0; // data_sign
    h[687] = 0; // sense
    h
}

/// Parse a Cineon image from memory. Returns None on bad magic, zero
/// dimensions, unsupported interleave/depth/packing, or short header.
pub fn cineon_open(buffer: &[u8]) -> Option<LogImageFile> {
    if buffer.len() < CINEON_MAIN_HEADER_SIZE { return None; }
    let is_msb = if rd_u32(buffer, OFF_MAGIC, true) == CINEON_FILE_MAGIC { true }
        else if rd_u32(buffer, OFF_MAGIC, false) == CINEON_FILE_MAGIC { false }
        else { return None; };
    let mut image = LogImageFile { is_msb, mem_buffer: buffer.to_vec(),
                                   ..Default::default() };
    image.width = rd_u32(buffer, OFF_ELEMENT0 + 4, is_msb) as i32;
    image.height = rd_u32(buffer, OFF_ELEMENT0 + 8, is_msb) as i32;
    if image.width == 0 || image.height == 0 { return None; }
    image.depth = buffer[OFF_ELEMENTS_PER_IMAGE] as i32;
    let interleave = buffer[OFF_INTERLEAVE];
    image.num_elements = match interleave {
        0 => 1,
        2 => image.depth,
        _ => return None,
    };
    match image.depth {
        1 => {
            image.element[0].descriptor = descriptor::LUMINANCE;
            image.element[0].transfer = transfer::LINEAR;
            image.element[0].depth = 1;
        }
        3 if image.num_elements == 1 => {
            image.element[0].descriptor = descriptor::RGB;
            image.element[0].transfer = transfer::PRINTING_DENSITY;
            image.element[0].depth = 3;
        }
        3 if image.num_elements == 3 => {
            for (i, desc) in [descriptor::RED, descriptor::GREEN, descriptor::BLUE]
                    .iter().enumerate() {
                image.element[i].descriptor = *desc;
                image.element[i].transfer = transfer::PRINTING_DENSITY;
                image.element[i].depth = 1;
            }
        }
        _ => return None,
    }
    let mut data_offset = rd_u32(buffer, OFF_DATA_OFFSET, is_msb) as i32;
    for i in 0..image.num_elements as usize {
        let base = OFF_ELEMENT0 + i * ELEMENT_STRIDE;
        let e = &mut image.element[i];
        e.bits_per_sample = buffer[base + 2] as i32;
        e.max_value = (1u64 << e.bits_per_sample.max(0)) as f32 - 1.0;
        e.ref_low_data = rd_u32(buffer, base + 12, is_msb);
        e.ref_low_quantity = rd_f32(buffer, base + 16, is_msb);
        e.ref_high_data = rd_u32(buffer, base + 20, is_msb);
        e.ref_high_quantity = rd_f32(buffer, base + 24, is_msb);
        e.packing = match buffer[OFF_PACKING] {
            0 => 0, 5 => 1, 6 => 2,
            _ => return None,
        };
        if e.ref_low_data == CINEON_UNDEFINED_U32 { e.ref_low_data = 0; }
        if e.ref_high_data == CINEON_UNDEFINED_U32 {
            e.ref_high_data = e.max_value as u32;
        }
        if e.ref_low_quantity.to_bits() == 0x7F80_0000 || e.ref_low_quantity.is_nan() {
            e.ref_low_quantity = 0.0;
        }
        if e.ref_high_quantity.to_bits() == 0x7F80_0000 || e.ref_high_quantity.is_nan() {
            e.ref_high_quantity = if e.transfer == transfer::PRINTING_DENSITY {
                2.048
            } else { e.max_value };
        }
        e.data_offset = data_offset;
        data_offset += image.height
            * get_row_length(image.width as usize, e) as i32;
    }
    image.reference_black = 95.0 / 1023.0 * image.element[0].max_value;
    image.reference_white = 685.0 / 1023.0 * image.element[0].max_value;
    image.gamma = 1.7;
    Some(image)
}

/// Create a 10-bit RGB Cineon image sink with header already written.
pub fn cineon_create(filepath: &str, width: i32, height: i32, creator: &str)
        -> Option<LogImageFile> {
    if width <= 0 || height <= 0 { return None; }
    let mut image = LogImageFile { width, height, depth: 3, num_elements: 1,
        is_msb: true, reference_white: 685.0, reference_black: 95.0,
        gamma: 1.7, ..Default::default() };
    image.element[0] = LogImageElement {
        depth: 3, bits_per_sample: 10,
        data_offset: CINEON_MAIN_HEADER_SIZE as i32, packing: 1,
        transfer: transfer::PRINTING_DENSITY, descriptor: descriptor::RGB,
        ref_low_data: 0, ref_high_data: 1023, ref_low_quantity: 0.0,
        ref_high_quantity: 2.048, max_value: 1023.0 };
    let short_name = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    let header = fill_cineon_main_header(&image, short_name, creator, "", "");
    image.mem_buffer = header.to_vec();
    image.mem_cursor = image.mem_buffer.len();
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn create_then_open() {
        let created = cineon_create("/tmp/test.cin", 64, 32, "Blender").unwrap();
        assert_eq!(created.mem_buffer.len(), 2048);
        let opened = cineon_open(&created.mem_buffer).unwrap();
        assert_eq!((opened.width, opened.height, opened.depth), (64, 32, 3));
        assert!(opened.is_msb);
        assert_eq!(opened.element[0].packing, 1);
        assert_eq!(opened.element[0].ref_high_quantity, 2.048);
        assert_eq!(opened.reference_black, 95.0);
        assert_eq!(opened.reference_white, 685.0);
        assert!(cineon_open(&[0u8; 2048]).is_none());
    }
}

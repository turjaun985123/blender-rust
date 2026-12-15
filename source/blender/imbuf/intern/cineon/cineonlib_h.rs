//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/cineonlib.h` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/cineonlib.h";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

//! Cineon file-format header definitions and (de)serialization.
//! The main header is exactly 2048 bytes: file 192 + image 520 +
//! origination 312 + film 1024.

pub const CINEON_FILE_MAGIC: u32 = 0x802A_5FD7;
pub const CINEON_UNDEFINED_U8: u8 = 0xFF;
pub const CINEON_UNDEFINED_U16: u16 = 0xFFFF;
pub const CINEON_UNDEFINED_U32: u32 = 0xFFFF_FFFF;
pub const CINEON_UNDEFINED_R32_BITS: u32 = 0x7F80_0000;
pub const CINEON_UNDEFINED_CHAR: u8 = 0;
pub const CINEON_MAIN_HEADER_SIZE: usize = 2048;

#[derive(Clone, Debug, PartialEq)]
pub struct CineonFileHeader {
    pub magic_num: u32,
    pub offset: u32,
    pub gen_hdr_size: u32,
    pub ind_hdr_size: u32,
    pub user_data_size: u32,
    pub file_size: u32,
    pub version: [u8; 8],
    pub file_name: [u8; 100],
    pub creation_date: [u8; 12],
    pub creation_time: [u8; 12],
    pub reserved: [u8; 36],
}
impl Default for CineonFileHeader {
    fn default() -> Self {
        Self { magic_num: 0, offset: 0, gen_hdr_size: 0, ind_hdr_size: 0,
            user_data_size: 0, file_size: 0, version: [0; 8],
            file_name: [0; 100], creation_date: [0; 12],
            creation_time: [0; 12], reserved: [0; 36] }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CineonElementHeader {
    pub descriptor1: u8,
    pub descriptor2: u8,
    pub bits_per_sample: u8,
    pub filler: u8,
    pub pixels_per_line: u32,
    pub lines_per_image: u32,
    pub ref_low_data: u32,
    pub ref_low_quantity: f32,
    pub ref_high_data: u32,
    pub ref_high_quantity: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CineonImageHeader {
    pub orientation: u8,
    pub elements_per_image: u8,
    pub filler: u16,
    pub element: [CineonElementHeader; 8],
    pub white_point: [f32; 2],
    pub red_primary: [f32; 2],
    pub green_primary: [f32; 2],
    pub blue_primary: [f32; 2],
    pub label: [u8; 200],
    pub reserved: [u8; 28],
    pub interleave: u8,
    pub packing: u8,
    pub data_sign: u8,
    pub sense: u8,
    pub line_padding: u32,
    pub element_padding: u32,
    pub reserved2: [u8; 20],
}
impl Default for CineonImageHeader {
    fn default() -> Self {
        Self { orientation: 0, elements_per_image: 0, filler: 0,
            element: [CineonElementHeader::default(); 8],
            white_point: [0.0; 2], red_primary: [0.0; 2],
            green_primary: [0.0; 2], blue_primary: [0.0; 2],
            label: [0; 200], reserved: [0; 28], interleave: 0, packing: 0,
            data_sign: 0, sense: 0, line_padding: 0, element_padding: 0,
            reserved2: [0; 20] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CineonOriginationHeader {
    pub x_offset: i32,
    pub y_offset: i32,
    pub file_name: [u8; 100],
    pub creation_date: [u8; 12],
    pub creation_time: [u8; 12],
    pub input_device: [u8; 64],
    pub model_number: [u8; 32],
    pub input_serial_number: [u8; 32],
    pub x_input_samples_per_mm: f32,
    pub y_input_samples_per_mm: f32,
    pub input_device_gamma: f32,
    pub reserved: [u8; 40],
}
impl Default for CineonOriginationHeader {
    fn default() -> Self {
        Self { x_offset: 0, y_offset: 0, file_name: [0; 100],
            creation_date: [0; 12], creation_time: [0; 12],
            input_device: [0; 64], model_number: [0; 32],
            input_serial_number: [0; 32], x_input_samples_per_mm: 0.0,
            y_input_samples_per_mm: 0.0, input_device_gamma: 0.0,
            reserved: [0; 40] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CineonFilmHeader {
    pub film_code: u8,
    pub film_type: u8,
    pub edge_code_perforation_offset: u8,
    pub filler: u8,
    pub prefix: u32,
    pub count: u32,
    pub format: [u8; 32],
    pub frame_position: u32,
    pub frame_rate: f32,
    pub attribute: [u8; 32],
    pub slate: [u8; 200],
    pub reserved: [u8; 740],
}
impl Default for CineonFilmHeader {
    fn default() -> Self {
        Self { film_code: 0, film_type: 0, edge_code_perforation_offset: 0,
            filler: 0, prefix: 0, count: 0, format: [0; 32],
            frame_position: 0, frame_rate: 0.0, attribute: [0; 32],
            slate: [0; 200], reserved: [0; 740] }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CineonMainHeader {
    pub file_header: CineonFileHeader,
    pub image_header: CineonImageHeader,
    pub origination_header: CineonOriginationHeader,
    pub film_header: CineonFilmHeader,
}

struct Writer<'a> { buf: &'a mut [u8], pos: usize, msb: bool }
impl Writer<'_> {
    fn u8(&mut self, v: u8) { self.buf[self.pos] = v; self.pos += 1; }
    fn u16(&mut self, v: u16) {
        let b = if self.msb { v.to_be_bytes() } else { v.to_le_bytes() };
        self.buf[self.pos..self.pos + 2].copy_from_slice(&b); self.pos += 2;
    }
    fn u32(&mut self, v: u32) {
        let b = if self.msb { v.to_be_bytes() } else { v.to_le_bytes() };
        self.buf[self.pos..self.pos + 4].copy_from_slice(&b); self.pos += 4;
    }
    fn f32(&mut self, v: f32) { self.u32(v.to_bits()); }
    fn bytes(&mut self, v: &[u8]) {
        self.buf[self.pos..self.pos + v.len()].copy_from_slice(v);
        self.pos += v.len();
    }
}
struct Reader<'a> { buf: &'a [u8], pos: usize, msb: bool }
impl Reader<'_> {
    fn u8(&mut self) -> u8 { let v = self.buf[self.pos]; self.pos += 1; v }
    fn u16(&mut self) -> u16 {
        let b = [self.buf[self.pos], self.buf[self.pos + 1]]; self.pos += 2;
        if self.msb { u16::from_be_bytes(b) } else { u16::from_le_bytes(b) }
    }
    fn u32(&mut self) -> u32 {
        let b = [self.buf[self.pos], self.buf[self.pos + 1],
                 self.buf[self.pos + 2], self.buf[self.pos + 3]];
        self.pos += 4;
        if self.msb { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) }
    }
    fn f32(&mut self) -> f32 { f32::from_bits(self.u32()) }
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut out = [0u8; N];
        out.copy_from_slice(&self.buf[self.pos..self.pos + N]);
        self.pos += N;
        out
    }
}

impl CineonMainHeader {
    pub fn to_bytes(&self, msb: bool) -> [u8; CINEON_MAIN_HEADER_SIZE] {
        let mut buf = [0u8; CINEON_MAIN_HEADER_SIZE];
        let mut w = Writer { buf: &mut buf, pos: 0, msb };
        let f = &self.file_header;
        w.u32(f.magic_num); w.u32(f.offset); w.u32(f.gen_hdr_size);
        w.u32(f.ind_hdr_size); w.u32(f.user_data_size); w.u32(f.file_size);
        w.bytes(&f.version); w.bytes(&f.file_name);
        w.bytes(&f.creation_date); w.bytes(&f.creation_time);
        w.bytes(&f.reserved);
        let im = &self.image_header;
        w.u8(im.orientation); w.u8(im.elements_per_image); w.u16(im.filler);
        for e in &im.element {
            w.u8(e.descriptor1); w.u8(e.descriptor2);
            w.u8(e.bits_per_sample); w.u8(e.filler);
            w.u32(e.pixels_per_line); w.u32(e.lines_per_image);
            w.u32(e.ref_low_data); w.f32(e.ref_low_quantity);
            w.u32(e.ref_high_data); w.f32(e.ref_high_quantity);
        }
        for v in [im.white_point, im.red_primary, im.green_primary, im.blue_primary] {
            w.f32(v[0]); w.f32(v[1]);
        }
        w.bytes(&im.label); w.bytes(&im.reserved);
        w.u8(im.interleave); w.u8(im.packing); w.u8(im.data_sign); w.u8(im.sense);
        w.u32(im.line_padding); w.u32(im.element_padding); w.bytes(&im.reserved2);
        let o = &self.origination_header;
        w.u32(o.x_offset as u32); w.u32(o.y_offset as u32);
        w.bytes(&o.file_name); w.bytes(&o.creation_date); w.bytes(&o.creation_time);
        w.bytes(&o.input_device); w.bytes(&o.model_number);
        w.bytes(&o.input_serial_number);
        w.f32(o.x_input_samples_per_mm); w.f32(o.y_input_samples_per_mm);
        w.f32(o.input_device_gamma); w.bytes(&o.reserved);
        let fi = &self.film_header;
        w.u8(fi.film_code); w.u8(fi.film_type);
        w.u8(fi.edge_code_perforation_offset); w.u8(fi.filler);
        w.u32(fi.prefix); w.u32(fi.count); w.bytes(&fi.format);
        w.u32(fi.frame_position); w.f32(fi.frame_rate);
        w.bytes(&fi.attribute); w.bytes(&fi.slate); w.bytes(&fi.reserved);
        debug_assert_eq!(w.pos, CINEON_MAIN_HEADER_SIZE);
        buf
    }
    pub fn from_bytes(buf: &[u8], msb: bool) -> Option<Self> {
        if buf.len() < CINEON_MAIN_HEADER_SIZE { return None; }
        let mut r = Reader { buf, pos: 0, msb };
        let mut h = CineonMainHeader::default();
        h.file_header.magic_num = r.u32();
        h.file_header.offset = r.u32();
        h.file_header.gen_hdr_size = r.u32();
        h.file_header.ind_hdr_size = r.u32();
        h.file_header.user_data_size = r.u32();
        h.file_header.file_size = r.u32();
        h.file_header.version = r.bytes();
        h.file_header.file_name = r.bytes();
        h.file_header.creation_date = r.bytes();
        h.file_header.creation_time = r.bytes();
        h.file_header.reserved = r.bytes();
        h.image_header.orientation = r.u8();
        h.image_header.elements_per_image = r.u8();
        h.image_header.filler = r.u16();
        for e in &mut h.image_header.element {
            e.descriptor1 = r.u8(); e.descriptor2 = r.u8();
            e.bits_per_sample = r.u8(); e.filler = r.u8();
            e.pixels_per_line = r.u32(); e.lines_per_image = r.u32();
            e.ref_low_data = r.u32(); e.ref_low_quantity = r.f32();
            e.ref_high_data = r.u32(); e.ref_high_quantity = r.f32();
        }
        h.image_header.white_point = [r.f32(), r.f32()];
        h.image_header.red_primary = [r.f32(), r.f32()];
        h.image_header.green_primary = [r.f32(), r.f32()];
        h.image_header.blue_primary = [r.f32(), r.f32()];
        h.image_header.label = r.bytes();
        h.image_header.reserved = r.bytes();
        h.image_header.interleave = r.u8();
        h.image_header.packing = r.u8();
        h.image_header.data_sign = r.u8();
        h.image_header.sense = r.u8();
        h.image_header.line_padding = r.u32();
        h.image_header.element_padding = r.u32();
        h.image_header.reserved2 = r.bytes();
        h.origination_header.x_offset = r.u32() as i32;
        h.origination_header.y_offset = r.u32() as i32;
        h.origination_header.file_name = r.bytes();
        h.origination_header.creation_date = r.bytes();
        h.origination_header.creation_time = r.bytes();
        h.origination_header.input_device = r.bytes();
        h.origination_header.model_number = r.bytes();
        h.origination_header.input_serial_number = r.bytes();
        h.origination_header.x_input_samples_per_mm = r.f32();
        h.origination_header.y_input_samples_per_mm = r.f32();
        h.origination_header.input_device_gamma = r.f32();
        h.origination_header.reserved = r.bytes();
        h.film_header.film_code = r.u8();
        h.film_header.film_type = r.u8();
        h.film_header.edge_code_perforation_offset = r.u8();
        h.film_header.filler = r.u8();
        h.film_header.prefix = r.u32();
        h.film_header.count = r.u32();
        h.film_header.format = r.bytes();
        h.film_header.frame_position = r.u32();
        h.film_header.frame_rate = r.f32();
        h.film_header.attribute = r.bytes();
        h.film_header.slate = r.bytes();
        h.film_header.reserved = r.bytes();
        debug_assert_eq!(r.pos, CINEON_MAIN_HEADER_SIZE);
        Some(h)
    }
    /// Detect byte order from the magic number: Some(true)=MSB, Some(false)=LSB.
    pub fn detect_msb(buf: &[u8]) -> Option<bool> {
        if buf.len() < 4 { return None; }
        let be = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
        let le = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        if be == CINEON_FILE_MAGIC { Some(true) }
        else if le == CINEON_FILE_MAGIC { Some(false) }
        else { None }
    }
}

pub fn copy_cstr(dst: &mut [u8], src: &str) {
    dst.fill(0);
    let n = src.len().min(dst.len().saturating_sub(1));
    dst[..n].copy_from_slice(&src.as_bytes()[..n]);
}
pub fn read_cstr(src: &[u8]) -> String {
    let end = src.iter().position(|b| *b == 0).unwrap_or(src.len());
    String::from_utf8_lossy(&src[..end]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn header_round_trip() {
        let mut h = CineonMainHeader::default();
        h.file_header.magic_num = CINEON_FILE_MAGIC;
        h.file_header.offset = 2048;
        h.image_header.elements_per_image = 3;
        h.image_header.element[0].pixels_per_line = 1920;
        h.image_header.element[0].ref_high_quantity = 2.048;
        copy_cstr(&mut h.file_header.version, "v4.5");
        let bytes = h.to_bytes(true);
        assert_eq!(CineonMainHeader::detect_msb(&bytes), Some(true));
        let back = CineonMainHeader::from_bytes(&bytes, true).unwrap();
        assert_eq!(back, h);
        assert_eq!(read_cstr(&back.file_header.version), "v4.5");
    }
}

//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/logImageCore.h` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/logImageCore.h";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written";

//! Log-image core types: elements, file state, transfer/descriptor enums,
//! endian swapping and quantization helpers.

#[cfg(windows)]
pub const PATHSEP_CHAR: char = '\\';
#[cfg(not(windows))]
pub const PATHSEP_CHAR: char = '/';

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LogImageElement {
    pub depth: i32,
    pub bits_per_sample: i32,
    pub data_offset: i32,
    pub packing: i32,
    pub transfer: i32,
    pub descriptor: i32,
    pub ref_low_data: u32,
    pub ref_high_data: u32,
    pub ref_low_quantity: f32,
    pub ref_high_quantity: f32,
    /// 2^bits_per_sample - 1 (internal, not from the header).
    pub max_value: f32,
}
impl LogImageElement {
    pub fn new(bits_per_sample: i32, depth: i32) -> Self {
        Self { depth, bits_per_sample,
               max_value: (1u64 << bits_per_sample.max(0)) as f32 - 1.0,
               ..Default::default() }
    }
}

#[derive(Clone, Debug)]
pub struct LogImageFile {
    pub width: i32,
    pub height: i32,
    pub num_elements: i32,
    pub depth: i32,
    pub element: [LogImageElement; 8],
    pub reference_black: f32,
    pub reference_white: f32,
    pub gamma: f32,
    /// Source bytes when reading from memory; sink when writing.
    pub mem_buffer: Vec<u8>,
    pub mem_cursor: usize,
    pub is_msb: bool,
}
impl Default for LogImageFile {
    fn default() -> Self {
        Self { width: 0, height: 0, num_elements: 0, depth: 0,
            element: [LogImageElement::default(); 8],
            reference_black: 95.0, reference_white: 685.0, gamma: 1.7,
            mem_buffer: Vec::new(), mem_cursor: 0, is_msb: true }
    }
}
impl LogImageFile {
    pub fn size(&self) -> (i32, i32, i32) { (self.width, self.height, self.depth) }
}

/// Transfer characteristics (SMPTE).
pub mod transfer {
    pub const PRINTING_DENSITY: i32 = 1;
    pub const LINEAR: i32 = 2;
}
/// Element descriptors (SMPTE).
pub mod descriptor {
    pub const RED: i32 = 1;
    pub const GREEN: i32 = 2;
    pub const BLUE: i32 = 3;
    pub const LUMINANCE: i32 = 6;
    pub const RGB: i32 = 50;
}

pub fn swap_ushort(x: u16, swap: bool) -> u16 { if swap { x.swap_bytes() } else { x } }
pub fn swap_uint(x: u32, swap: bool) -> u32 { if swap { x.swap_bytes() } else { x } }
pub fn swap_float(x: f32, swap: bool) -> f32 {
    if swap { f32::from_bits(x.to_bits().swap_bytes()) } else { x }
}
pub fn clamp_float(x: f32, low: f32, high: f32) -> f32 {
    if x > high { high } else if x < low { low } else { x }
}
/// Quantize 0..1 float to 0..=max with rounding, saturating at both ends.
pub fn float_uint(value: f32, max: u32) -> u32 {
    if value < 0.0 { return 0; }
    if value > 1.0 - 0.5 / max as f32 { return max; }
    (max as f32 * value + 0.5) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn helpers() {
        assert_eq!(swap_uint(0x802A5FD7, true), 0xD75F2A80);
        assert_eq!(swap_ushort(0x1234, false), 0x1234);
        assert_eq!(float_uint(0.5, 1023), 512);
        assert_eq!(float_uint(2.0, 1023), 1023);
        assert_eq!(float_uint(-1.0, 1023), 0);
        assert_eq!(LogImageElement::new(10, 3).max_value, 1023.0);
        assert_eq!(descriptor::RGB, 50);
    }
}

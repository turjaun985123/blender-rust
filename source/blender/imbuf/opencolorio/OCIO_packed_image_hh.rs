//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_packed_image.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_packed_image.hh";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitDepth { Unknown, F32 }
impl BitDepth {
    /// OCIO enum values: UNKNOWN=0, F32 is the float depth used here.
    pub fn to_ocio(self) -> i32 { match self { BitDepth::Unknown => 0, BitDepth::F32 => 1 } }
    pub fn from_ocio(v: i32) -> Self { if v == 1 { BitDepth::F32 } else { BitDepth::Unknown } }
    pub fn bytes_per_channel(self) -> usize { match self { BitDepth::F32 => 4, _ => 0 } }
}
/// Packed image descriptor over a mutable float buffer, with byte strides.
#[derive(Debug)]
pub struct PackedImage<'a> {
    pub data: &'a mut [f32],
    pub width: usize, pub height: usize, pub num_channels: usize,
    pub bit_depth: BitDepth,
    pub chan_stride_bytes: usize, pub x_stride_bytes: usize, pub y_stride_bytes: usize,
}
impl<'a> PackedImage<'a> {
    /// Tightly packed RGB(A) float image.
    pub fn new(data: &'a mut [f32], width: usize, height: usize, num_channels: usize) -> Self {
        Self { data, width, height, num_channels, bit_depth: BitDepth::F32,
               chan_stride_bytes: 4, x_stride_bytes: 4 * num_channels,
               y_stride_bytes: 4 * num_channels * width }
    }
    pub fn pixel_count(&self) -> usize { self.width * self.height }
    pub fn is_valid(&self) -> bool {
        self.bit_depth == BitDepth::F32
            && self.data.len() >= self.pixel_count() * self.num_channels
    }
    pub fn pixel_mut(&mut self, x: usize, y: usize) -> Option<&mut [f32]> {
        if x >= self.width || y >= self.height { return None; }
        let start = (y * self.width + x) * self.num_channels;
        self.data.get_mut(start..start + self.num_channels)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn packed() {
        let mut buf = vec![0.0f32; 2 * 2 * 4];
        let mut img = PackedImage::new(&mut buf, 2, 2, 4);
        assert!(img.is_valid());
        assert_eq!(img.y_stride_bytes, 32);
        img.pixel_mut(1, 1).unwrap()[0] = 1.0;
        assert_eq!(img.data[12], 1.0);
        assert_eq!(BitDepth::from_ocio(99), BitDepth::Unknown);
    }
}

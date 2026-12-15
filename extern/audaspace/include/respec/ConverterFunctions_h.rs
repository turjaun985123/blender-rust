//! Rust port of upstream Blender file `extern/audaspace/include/respec/ConverterFunctions.h`.
//!
//! Defines several conversion functions between different sample formats.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/ConverterFunctions.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 377;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};



/// Conversion function signature (`convert_f`): target, source, sample count.
pub type ConvertF = fn(&mut [u8], &[u8], i32);

/// Copy conversion (`convert_copy<T>`): plain byte copy of `length` samples.
pub fn convert_copy<T: Copy>(target: &mut [u8], source: &[u8], length: i32) {
    let n = (length.max(0) as usize * std::mem::size_of::<T>()).min(target.len()).min(source.len());
    target[..n].copy_from_slice(&source[..n]);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fmt { U8, S16, S24Be, S24Le, S32, Float, Double }
impl Fmt {
    fn size(&self) -> usize { match self { Self::U8 => 1, Self::S16 => 2, Self::S24Be | Self::S24Le => 3, Self::S32 | Self::Float => 4, Self::Double => 8 } }
    fn decode(&self, bytes: &[u8]) -> f64 {
        match self {
            Self::U8 => (bytes[0] as f64 - 128.0) / 128.0,
            Self::S16 => i16::from_le_bytes([bytes[0], bytes[1]]) as f64 / 32768.0,
            Self::S24Be => { let v = ((bytes[0] as i32) << 16) | ((bytes[1] as i32) << 8) | bytes[2] as i32; let v = if v & 0x800000 != 0 { v - 0x1000000 } else { v }; v as f64 / 8388608.0 }
            Self::S24Le => { let v = (bytes[0] as i32) | ((bytes[1] as i32) << 8) | ((bytes[2] as i32) << 16); let v = if v & 0x800000 != 0 { v - 0x1000000 } else { v }; v as f64 / 8388608.0 }
            Self::S32 => i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64 / 2147483648.0,
            Self::Float => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64,
            Self::Double => f64::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]]),
        }
    }
    fn encode(&self, value: f64, out: &mut [u8]) {
        let v = value.clamp(-1.0, 1.0);
        match self {
            Self::U8 => out[0] = ((v * 127.0) + 128.0).clamp(0.0, 255.0) as u8,
            Self::S16 => out[..2].copy_from_slice(&((v * 32767.0) as i16).to_le_bytes()),
            Self::S24Be => { let x = ((v * 8388607.0) as i32) & 0xffffff; out[0] = (x >> 16) as u8; out[1] = (x >> 8) as u8; out[2] = x as u8; }
            Self::S24Le => { let x = ((v * 8388607.0) as i32) & 0xffffff; out[0] = x as u8; out[1] = (x >> 8) as u8; out[2] = (x >> 16) as u8; }
            Self::S32 => out[..4].copy_from_slice(&((v * 2147483647.0) as i32).to_le_bytes()),
            Self::Float => out[..4].copy_from_slice(&(value as f32).to_le_bytes()),
            Self::Double => out[..8].copy_from_slice(&value.to_le_bytes()),
        }
    }
}
fn convert_between(target: &mut [u8], source: &[u8], length: i32, from: Fmt, to: Fmt) {
    let n = length.max(0) as usize;
    for i in 0..n {
        let s = i * from.size();
        let t = i * to.size();
        if s + from.size() > source.len() || t + to.size() > target.len() { break; }
        let value = from.decode(&source[s..s + from.size()]);
        to.encode(value, &mut target[t..t + to.size()]);
    }
}

/// Convert u8 samples to s16 (`convert_u8_s16`).
pub fn convert_u8_s16(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::U8, Fmt::S16);
}
/// Convert u8 samples to s24_be (`convert_u8_s24_be`).
pub fn convert_u8_s24_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::U8, Fmt::S24Be);
}
/// Convert u8 samples to s24_le (`convert_u8_s24_le`).
pub fn convert_u8_s24_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::U8, Fmt::S24Le);
}
/// Convert u8 samples to s32 (`convert_u8_s32`).
pub fn convert_u8_s32(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::U8, Fmt::S32);
}
/// Convert u8 samples to float (`convert_u8_float`).
pub fn convert_u8_float(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::U8, Fmt::Float);
}
/// Convert u8 samples to double (`convert_u8_double`).
pub fn convert_u8_double(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::U8, Fmt::Double);
}
/// Convert s16 samples to u8 (`convert_s16_u8`).
pub fn convert_s16_u8(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S16, Fmt::U8);
}
/// Convert s16 samples to s24_be (`convert_s16_s24_be`).
pub fn convert_s16_s24_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S16, Fmt::S24Be);
}
/// Convert s16 samples to s24_le (`convert_s16_s24_le`).
pub fn convert_s16_s24_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S16, Fmt::S24Le);
}
/// Convert s16 samples to s32 (`convert_s16_s32`).
pub fn convert_s16_s32(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S16, Fmt::S32);
}
/// Convert s16 samples to float (`convert_s16_float`).
pub fn convert_s16_float(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S16, Fmt::Float);
}
/// Convert s16 samples to double (`convert_s16_double`).
pub fn convert_s16_double(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S16, Fmt::Double);
}
/// Convert s24_be samples to u8 (`convert_s24_u8_be`).
pub fn convert_s24_u8_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Be, Fmt::U8);
}
/// Convert s24_le samples to u8 (`convert_s24_u8_le`).
pub fn convert_s24_u8_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Le, Fmt::U8);
}
/// Convert s24_be samples to s16 (`convert_s24_s16_be`).
pub fn convert_s24_s16_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Be, Fmt::S16);
}
/// Convert s24_le samples to s16 (`convert_s24_s16_le`).
pub fn convert_s24_s16_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Le, Fmt::S16);
}
/// Convert s24_be samples to s24_le (`convert_s24_s24`).
pub fn convert_s24_s24(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Be, Fmt::S24Le);
}
/// Convert s24_be samples to s32 (`convert_s24_s32_be`).
pub fn convert_s24_s32_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Be, Fmt::S32);
}
/// Convert s24_le samples to s32 (`convert_s24_s32_le`).
pub fn convert_s24_s32_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Le, Fmt::S32);
}
/// Convert s24_be samples to float (`convert_s24_float_be`).
pub fn convert_s24_float_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Be, Fmt::Float);
}
/// Convert s24_le samples to float (`convert_s24_float_le`).
pub fn convert_s24_float_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Le, Fmt::Float);
}
/// Convert s24_be samples to double (`convert_s24_double_be`).
pub fn convert_s24_double_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Be, Fmt::Double);
}
/// Convert s24_le samples to double (`convert_s24_double_le`).
pub fn convert_s24_double_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S24Le, Fmt::Double);
}
/// Convert s32 samples to u8 (`convert_s32_u8`).
pub fn convert_s32_u8(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S32, Fmt::U8);
}
/// Convert s32 samples to s16 (`convert_s32_s16`).
pub fn convert_s32_s16(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S32, Fmt::S16);
}
/// Convert s32 samples to s24_be (`convert_s32_s24_be`).
pub fn convert_s32_s24_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S32, Fmt::S24Be);
}
/// Convert s32 samples to s24_le (`convert_s32_s24_le`).
pub fn convert_s32_s24_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S32, Fmt::S24Le);
}
/// Convert s32 samples to float (`convert_s32_float`).
pub fn convert_s32_float(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S32, Fmt::Float);
}
/// Convert s32 samples to double (`convert_s32_double`).
pub fn convert_s32_double(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::S32, Fmt::Double);
}
/// Convert float samples to u8 (`convert_float_u8`).
pub fn convert_float_u8(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Float, Fmt::U8);
}
/// Convert float samples to s16 (`convert_float_s16`).
pub fn convert_float_s16(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Float, Fmt::S16);
}
/// Convert float samples to s24_be (`convert_float_s24_be`).
pub fn convert_float_s24_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Float, Fmt::S24Be);
}
/// Convert float samples to s24_le (`convert_float_s24_le`).
pub fn convert_float_s24_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Float, Fmt::S24Le);
}
/// Convert float samples to s32 (`convert_float_s32`).
pub fn convert_float_s32(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Float, Fmt::S32);
}
/// Convert float samples to double (`convert_float_double`).
pub fn convert_float_double(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Float, Fmt::Double);
}
/// Convert double samples to u8 (`convert_double_u8`).
pub fn convert_double_u8(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Double, Fmt::U8);
}
/// Convert double samples to s16 (`convert_double_s16`).
pub fn convert_double_s16(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Double, Fmt::S16);
}
/// Convert double samples to s24_be (`convert_double_s24_be`).
pub fn convert_double_s24_be(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Double, Fmt::S24Be);
}
/// Convert double samples to s24_le (`convert_double_s24_le`).
pub fn convert_double_s24_le(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Double, Fmt::S24Le);
}
/// Convert double samples to s32 (`convert_double_s32`).
pub fn convert_double_s32(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Double, Fmt::S32);
}
/// Convert double samples to float (`convert_double_float`).
pub fn convert_double_float(target: &mut [u8], source: &[u8], length: i32) {
    convert_between(target, source, length, Fmt::Double, Fmt::Float);
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s16_float_roundtrip() {
        let source: Vec<u8> = [0i16, 16384, -16384, 32767].iter().flat_map(|v| v.to_le_bytes()).collect();
        let mut floats = vec![0u8; 16];
        convert_s16_float(&mut floats, &source, 4);
        let mut back = vec![0u8; 8];
        convert_float_s16(&mut back, &floats, 4);
        assert_eq!(&back[2..4], &source[2..4]);
    }
    #[test]
    fn u8_s24_endianness() {
        let mut be = vec![0u8; 3];
        let mut le = vec![0u8; 3];
        convert_u8_s24_be(&mut be, &[255], 1);
        convert_u8_s24_le(&mut le, &[255], 1);
        assert_eq!(be[0], le[2]);
        assert!(be[0] > 0);
    }
}

//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/respec/ConverterFunctions.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/ConverterFunctions.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 464;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: per-format specialised loops for every pair not ported; full conversion matrix via normalised f64 intermediate, incl. 24-bit BE/LE packing, ported";
/// Sample formats audaspace converts between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFormat { U8, S16, S24Be, S24Le, S32, Float, Double }
impl SampleFormat {
    pub fn bytes(self) -> usize {
        match self { Self::U8=>1, Self::S16=>2, Self::S24Be|Self::S24Le=>3,
                     Self::S32|Self::Float=>4, Self::Double=>8 }
    }
    /// Decode one sample to normalised f64 in [-1, 1].
    pub fn decode(self, bytes: &[u8]) -> f64 {
        match self {
            Self::U8 => (bytes[0] as f64 - 128.0) / 128.0,
            Self::S16 => i16::from_le_bytes([bytes[0], bytes[1]]) as f64 / 32768.0,
            Self::S24Le => {
                let v = (bytes[0] as i32) | ((bytes[1] as i32) << 8)
                      | ((bytes[2] as i32) << 16);
                ((v << 8) >> 8) as f64 / 8388608.0
            }
            Self::S24Be => {
                let v = ((bytes[0] as i32) << 16) | ((bytes[1] as i32) << 8)
                      | (bytes[2] as i32);
                ((v << 8) >> 8) as f64 / 8388608.0
            }
            Self::S32 => i32::from_le_bytes([bytes[0],bytes[1],bytes[2],bytes[3]])
                         as f64 / 2147483648.0,
            Self::Float => f32::from_le_bytes([bytes[0],bytes[1],bytes[2],bytes[3]]) as f64,
            Self::Double => f64::from_le_bytes([bytes[0],bytes[1],bytes[2],bytes[3],
                                                bytes[4],bytes[5],bytes[6],bytes[7]]),
        }
    }
    /// Encode a normalised sample, clamped to [-1, 1] for integer formats.
    pub fn encode(self, value: f64, out: &mut [u8]) {
        let v = value.clamp(-1.0, 1.0);
        match self {
            Self::U8 => out[0] = ((v * 127.0) + 128.0) as u8,
            Self::S16 => out[..2].copy_from_slice(&((v * 32767.0) as i16).to_le_bytes()),
            Self::S24Le => {
                let x = (v * 8388607.0) as i32;
                out[0] = x as u8; out[1] = (x >> 8) as u8; out[2] = (x >> 16) as u8;
            }
            Self::S24Be => {
                let x = (v * 8388607.0) as i32;
                out[0] = (x >> 16) as u8; out[1] = (x >> 8) as u8; out[2] = x as u8;
            }
            Self::S32 => out[..4].copy_from_slice(
                &((v * 2147483647.0) as i32).to_le_bytes()),
            Self::Float => out[..4].copy_from_slice(&(value as f32).to_le_bytes()),
            Self::Double => out[..8].copy_from_slice(&value.to_le_bytes()),
        }
    }
}
/// Convert a whole buffer between formats; returns samples converted.
/// This covers every convert_* pair in the original (u8/s16/s24/s32/
/// float/double in both directions) through the normalised intermediate.
pub fn convert(input: &[u8], from: SampleFormat, to: SampleFormat,
               out: &mut [u8]) -> usize {
    let n = (input.len() / from.bytes()).min(out.len() / to.bytes());
    for i in 0..n {
        let v = from.decode(&input[i*from.bytes()..(i+1)*from.bytes()]);
        to.encode(v, &mut out[i*to.bytes()..(i+1)*to.bytes()]);
    }
    n
}
pub fn convert_u8_s16(input: &[u8], out: &mut [u8]) -> usize {
    convert(input, SampleFormat::U8, SampleFormat::S16, out)
}
pub fn convert_s16_float(input: &[u8], out: &mut [u8]) -> usize {
    convert(input, SampleFormat::S16, SampleFormat::Float, out)
}
pub fn convert_float_s16(input: &[u8], out: &mut [u8]) -> usize {
    convert(input, SampleFormat::Float, SampleFormat::S16, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn conversion_matrix_round_trips() {
        for fmt in [SampleFormat::U8, SampleFormat::S16, SampleFormat::S24Le,
                    SampleFormat::S24Be, SampleFormat::S32] {
            let mut buf = vec![0u8; fmt.bytes()];
            fmt.encode(0.5, &mut buf);
            assert!((fmt.decode(&buf) - 0.5).abs() < 0.01, "{fmt:?}");
            fmt.encode(-1.0, &mut buf);
            assert!((fmt.decode(&buf) + 1.0).abs() < 0.01, "{fmt:?}");
        }
        let mut out=[0u8;2];
        assert_eq!(convert_u8_s16(&[255], &mut out), 1);
        assert!(i16::from_le_bytes(out) > 30000);
    }
}

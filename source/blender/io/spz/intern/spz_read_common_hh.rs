//! Shared SPZ attribute decoders: 24-bit fixed positions, alphas, DC colors, log scales, v2/v3 rotations and SH coefficients.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_read_common.hh";
pub const ORIGINAL_LINES: u32 = 245;
pub const STATUS: &str = "written";

/// Sequential byte reader over a decompressed attribute stream.
#[derive(Debug, Clone)]
pub struct ByteReader<'a> { data: &'a [u8], pos: usize }
impl<'a> ByteReader<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    pub fn remaining(&self) -> usize { self.data.len() - self.pos }
    pub fn read_buffer(&mut self, out: &mut [u8]) -> bool {
        if self.remaining() < out.len() { return false; }
        out.copy_from_slice(&self.data[self.pos..self.pos + out.len()]);
        self.pos += out.len();
        true
    }
    pub fn read_u8(&mut self) -> Option<u8> {
        let mut b = [0u8; 1];
        if self.read_buffer(&mut b) { Some(b[0]) } else { None }
    }
}

pub fn inv_sigmoid(x: f32) -> f32 { (x / (1.0 - x)).ln() }
pub fn decode_opacity(x: f32) -> f32 { 1.0 / (1.0 + (-x).exp()) }
pub fn decode_scale(v: [f32; 3]) -> [f32; 3] { [v[0].exp(), v[1].exp(), v[2].exp()] }

fn read_single_position_as_fixed(reader: &mut ByteReader) -> Option<[i32; 3]> {
    let mut packed = [[0u8; 3]; 3];
    for component in packed.iter_mut() {
        if !reader.read_buffer(component) { return None; }
    }
    let mut fixed = [0i32; 3];
    for i in 0..3 {
        let mut v = packed[i][0] as i32
            | (packed[i][1] as i32) << 8
            | (packed[i][2] as i32) << 16;
        if v & 0x80_0000 != 0 { v |= 0xff00_0000u32 as i32; }
        fixed[i] = v;
    }
    Some(fixed)
}

/// Positions: (x,y,z), each a 24-bit fixed-point signed integer with
/// `fractional_bits` fractional bits.
pub fn read_positions(reader: &mut ByteReader, fractional_bits: i32,
                      positions: &mut [[f32; 3]]) -> bool {
    debug_assert!((0..24).contains(&fractional_bits));
    let scale = 1.0f32 / (1i32 << fractional_bits) as f32;
    for position in positions.iter_mut() {
        let Some(fixed) = read_single_position_as_fixed(reader) else { return false; };
        *position = [fixed[0] as f32 * scale, fixed[1] as f32 * scale,
                     fixed[2] as f32 * scale];
    }
    true
}

pub fn read_alphas(reader: &mut ByteReader, radiance_base: &mut [[f32; 4]]) -> bool {
    for base in radiance_base.iter_mut() {
        let Some(alpha) = reader.read_u8() else { return false; };
        // inv_sigmoid and decode_opacity would cancel; store directly.
        base[3] = alpha as f32 / 255.0;
    }
    true
}

pub const COLOR_SCALE: f32 = 0.15;

pub fn read_colors(reader: &mut ByteReader, radiance_base: &mut [[f32; 4]]) -> bool {
    let inv_color_scale = 1.0 / COLOR_SCALE;
    for base in radiance_base.iter_mut() {
        let mut color = [0u8; 3];
        if !reader.read_buffer(&mut color) { return false; }
        for i in 0..3 {
            base[i] = ((color[i] as f32 / 255.0) - 0.5) * inv_color_scale;
        }
    }
    true
}

/// Scales: 8-bit log-encoded integers, decoded through exp.
pub fn read_scales(reader: &mut ByteReader, scales: &mut [[f32; 3]]) -> bool {
    for scale in scales.iter_mut() {
        let mut encoded = [0u8; 3];
        if !reader.read_buffer(&mut encoded) { return false; }
        let raw = [encoded[0] as f32 / 16.0 - 10.0,
                   encoded[1] as f32 / 16.0 - 10.0,
                   encoded[2] as f32 / 16.0 - 10.0];
        *scale = decode_scale(raw);
    }
    true
}

/// Rotations as (w,x,y,z). v2 stores (x,y,z) as 8-bit signed; v3+ stores
/// the smallest three components as 10-bit signed plus a 2-bit largest index.
pub fn read_rotations(reader: &mut ByteReader, version: u32,
                      rotations: &mut [[f32; 4]]) -> bool {
    if version == 2 {
        for rotation in rotations.iter_mut() {
            let mut packed = [0u8; 3];
            if !reader.read_buffer(&mut packed) { return false; }
            let first3 = [packed[0] as f32 / 127.5 - 1.0,
                          packed[1] as f32 / 127.5 - 1.0,
                          packed[2] as f32 / 127.5 - 1.0];
            let dot: f32 = first3.iter().map(|c| c * c).sum();
            *rotation = [(1.0 - dot).max(0.0).sqrt(), first3[0], first3[1], first3[2]];
        }
        return true;
    }
    if version >= 3 {
        const COMPONENT_MASK: u32 = (1 << 9) - 1;
        for rotation in rotations.iter_mut() {
            let mut packed_bytes = [0u8; 4];
            if !reader.read_buffer(&mut packed_bytes) { return false; }
            let mut packed = u32::from_le_bytes(packed_bytes);
            let largest_index = (packed >> 30) as usize;
            let mut spz_rotation = [0.0f32; 4];
            let mut sum_sq = 0.0f32;
            for i in (0..4usize).rev() {
                if i == largest_index { continue; }
                let mag = packed & COMPONENT_MASK;
                let sign = if (packed >> 9) & 0x1 == 1 { -1.0 } else { 1.0 };
                spz_rotation[i] = std::f32::consts::FRAC_1_SQRT_2
                    * mag as f32 / COMPONENT_MASK as f32 * sign;
                sum_sq += spz_rotation[i] * spz_rotation[i];
                packed >>= 10;
            }
            spz_rotation[largest_index] = (1.0 - sum_sq).max(0.0).sqrt();
            // Convert SPZ (x,y,z,w) order to (w,x,y,z).
            *rotation = [spz_rotation[3], spz_rotation[0],
                         spz_rotation[1], spz_rotation[2]];
        }
        return true;
    }
    false
}

/// SH coefficients: channel is the inner axis, coefficient the outer;
/// each an 8-bit signed integer mapped by (v - 128) / 128.
pub fn read_sh(reader: &mut ByteReader, sh: &mut [Vec<[f32; 3]>]) -> bool {
    if sh.is_empty() { return true; }
    let num_points = sh[0].len();
    let num_coefficients = sh.len();
    let mut packed = vec![0u8; 3 * num_coefficients];
    for point in 0..num_points {
        if !reader.read_buffer(&mut packed) { return false; }
        for coefficient in 0..num_coefficients {
            sh[coefficient][point] = [
                (packed[3 * coefficient] as f32 - 128.0) / 128.0,
                (packed[3 * coefficient + 1] as f32 - 128.0) / 128.0,
                (packed[3 * coefficient + 2] as f32 - 128.0) / 128.0,
            ];
        }
    }
    true
}

pub fn sh_coefficient_count(degree: u8) -> usize {
    let d = degree as usize;
    (d + 1) * (d + 1) - 1
}

/// Axis conversion is implemented in the companion .cc counterpart.
pub const CONVERT_AXIS_DECLARED: bool = true;

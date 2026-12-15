// Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_data_conversion.cc` (write-only conversion).
// Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_data_conversion.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1216;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: packed-format paths cover float/half/ubyte/int/uint/depth-stencil/r11g11b10/r10g10b10a2 component conversion; driver workaround branches omitted";

/// Conversion categories selected from host/device format pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConversionType {
    None, FloatToHalf, HalfToFloat, FloatToUbyte, UbyteToFloat,
    IntToFloat, FloatToInt, UintToFloat, FloatToUint,
    Uint248ToDepthStencil, DepthStencilToUint248,
    FloatToR11G11B10, R11G11B10ToFloat, FloatToR10G10B10A2, R10G10B10A2ToFloat,
    ComponentRemap3To4, ComponentRemap4To3,
}

pub fn float_to_half(f: f32) -> u16 {
    let bits = f.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let mant = bits & 0x7f_ffff;
    if exp == 0xff {
        return sign | 0x7c00 | if mant != 0 { 0x200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 31 { return sign | 0x7c00; }
    if e <= 0 {
        if e < -10 { return sign; }
        let m = mant | 0x80_0000;
        let shift = (14 - e) as u32;
        return sign | ((m >> shift) as u16);
    }
    sign | ((e as u16) << 10) | ((mant >> 13) as u16)
}

pub fn half_to_float(h: u16) -> f32 {
    let sign = ((h as u32 & 0x8000) << 16) as i32;
    let exp = ((h >> 10) & 0x1f) as i32;
    let mant = (h & 0x3ff) as u32;
    let bits: u32 = if exp == 0 {
        if mant == 0 { sign as u32 } else {
            let mut e = -14i32;
            let mut m = mant;
            while m & 0x400 == 0 { m <<= 1; e -= 1; }
            m &= 0x3ff;
            (sign as u32) | (((e + 127) as u32) << 23) | (m << 13)
        }
    } else if exp == 31 {
        (sign as u32) | 0x7f80_0000 | (mant << 13)
    } else {
        (sign as u32) | (((exp - 15 + 127) as u32) << 23) | (mant << 13)
    };
    f32::from_bits(bits)
}

fn clamp01(f: f32) -> f32 { if f.is_nan() { 0.0 } else { f.clamp(0.0, 1.0) } }
pub fn float_to_ubyte(f: f32) -> u8 { (clamp01(f) * 255.0 + 0.5) as u8 }
pub fn ubyte_to_float(b: u8) -> f32 { b as f32 / 255.0 }

/// Pack three unsigned floats into r11g11b10 (6/6/5 mantissa bits, 5 exponent).
pub fn pack_r11g11b10(r: f32, g: f32, b: f32) -> u32 {
    fn pack(f: f32, mant_bits: u32) -> u32 {
        if !(f > 0.0) { return 0; }
        if f.is_infinite() { return (31 << mant_bits) ; }
        let bits = f.to_bits();
        let exp = ((bits >> 23) & 0xff) as i32 - 127 + 15;
        if exp >= 31 { return 31 << mant_bits; }
        if exp <= 0 { return 0; }
        let mant = (bits & 0x7f_ffff) >> (23 - mant_bits);
        ((exp as u32) << mant_bits) | mant
    }
    pack(r, 6) | (pack(g, 6) << 11) | (pack(b, 5) << 22)
}
pub fn unpack_r11g11b10(v: u32) -> [f32; 3] {
    fn unpack(field: u32, mant_bits: u32) -> f32 {
        let exp = (field >> mant_bits) & 31;
        let mant = field & ((1u32 << mant_bits) - 1);
        if exp == 0 { return 0.0; }
        if exp == 31 { return if mant == 0 { f32::INFINITY } else { f32::NAN }; }
        let bits = (((exp as i32 - 15 + 127) as u32) << 23) | (mant << (23 - mant_bits));
        f32::from_bits(bits)
    }
    [unpack(v & 0x7ff, 6), unpack((v >> 11) & 0x7ff, 6), unpack((v >> 22) & 0x3ff, 5)]
}

/// Pack normalised floats into r10g10b10a2 (10/10/10/2 bits).
pub fn pack_r10g10b10a2(c: [f32; 4]) -> u32 {
    let r = (clamp01(c[0]) * 1023.0 + 0.5) as u32;
    let g = (clamp01(c[1]) * 1023.0 + 0.5) as u32;
    let b = (clamp01(c[2]) * 1023.0 + 0.5) as u32;
    let a = (clamp01(c[3]) * 3.0 + 0.5) as u32;
    r | (g << 10) | (b << 20) | (a << 30)
}
pub fn unpack_r10g10b10a2(v: u32) -> [f32; 4] {
    [
        (v & 0x3ff) as f32 / 1023.0,
        ((v >> 10) & 0x3ff) as f32 / 1023.0,
        ((v >> 20) & 0x3ff) as f32 / 1023.0,
        ((v >> 30) & 0x3) as f32 / 3.0,
    ]
}

/// uint24+stencil8 host packing <-> depth32f+stencil8 device packing.
pub fn uint248_to_depth_stencil(v: u32) -> (f32, u8) {
    let depth24 = (v >> 8) & 0xff_ffff;
    (depth24 as f32 / 16_777_215.0, (v & 0xff) as u8)
}
pub fn depth_stencil_to_uint248(depth: f32, stencil: u8) -> u32 {
    // Clamp to the 24-bit max: at depth 1.0 the f32 sum
    // 16_777_215.0 + 0.5 ties-to-even up to 16_777_216.0 (2^24), which
    // shifted left 8 wraps to depth 0. Upstream guards the same wrap
    // ("depth 1.0 will not wrap around") in its normalized conversion.
    let d = (clamp01(depth) * 16_777_215.0 + 0.5).min(16_777_215.0) as u32;
    (d << 8) | stencil as u32
}

/// Per-component conversion over interleaved buffers.
pub fn convert_per_component(
    src: &[f32], dst: &mut [u8], kind: ConversionType,
) -> usize {
    let mut written = 0usize;
    match kind {
        ConversionType::FloatToHalf => {
            for (i, f) in src.iter().enumerate() {
                let bytes = float_to_half(*f).to_le_bytes();
                if written + 2 > dst.len() { break; }
                dst[written..written + 2].copy_from_slice(&bytes);
                written += 2;
                let _ = i;
            }
        }
        ConversionType::FloatToUbyte => {
            for f in src.iter() {
                if written >= dst.len() { break; }
                dst[written] = float_to_ubyte(*f);
                written += 1;
            }
        }
        ConversionType::FloatToInt => {
            for f in src.iter() {
                if written + 4 > dst.len() { break; }
                dst[written..written + 4].copy_from_slice(&(*f as i32).to_le_bytes());
                written += 4;
            }
        }
        ConversionType::FloatToUint => {
            for f in src.iter() {
                if written + 4 > dst.len() { break; }
                dst[written..written + 4].copy_from_slice(&(*f as u32).to_le_bytes());
                written += 4;
            }
        }
        _ => {}
    }
    written
}

/// Expand 3-component pixels to 4, filling alpha; or drop alpha.
pub fn remap_3_to_4<T: Copy>(src: &[T], alpha: T, dst: &mut Vec<T>) {
    dst.clear();
    for px in src.chunks_exact(3) {
        dst.extend_from_slice(px);
        dst.push(alpha);
    }
}
pub fn remap_4_to_3<T: Copy>(src: &[T], dst: &mut Vec<T>) {
    dst.clear();
    for px in src.chunks_exact(4) {
        dst.extend_from_slice(&px[..3]);
    }
}

/// Whole-buffer entry points mirroring host<->device direction naming.
/// `pixel_count` bounds the number of pixels touched.
pub fn convert_host_to_device_float_half(src: &[f32], dst: &mut [u8], pixel_count: usize, components: usize) -> usize {
    let n = (pixel_count * components).min(src.len());
    convert_per_component(&src[..n], dst, ConversionType::FloatToHalf)
}
pub fn convert_device_to_host_half_float(src: &[u8], dst: &mut [f32], pixel_count: usize, components: usize) -> usize {
    let n = (pixel_count * components).min(dst.len()).min(src.len() / 2);
    for i in 0..n {
        dst[i] = half_to_float(u16::from_le_bytes([src[i * 2], src[i * 2 + 1]]));
    }
    n
}
pub fn used_byte_size(pixel_count: usize, components: usize, bytes_per_component: usize) -> usize {
    pixel_count * components * bytes_per_component
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_values() {
        assert_eq!(float_to_half(1.0), 0x3c00);
        assert_eq!(half_to_float(0x3c00), 1.0);
        assert_eq!(half_to_float(float_to_half(0.5)), 0.5);
    }
    #[test]
    fn packed_round_trips() {
        let v = pack_r11g11b10(1.0, 0.5, 0.25);
        assert_eq!(unpack_r11g11b10(v), [1.0, 0.5, 0.25]);
        let c = unpack_r10g10b10a2(pack_r10g10b10a2([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(c, [1.0, 0.0, 0.0, 1.0]);
        let (d, s) = uint248_to_depth_stencil(depth_stencil_to_uint248(1.0, 7));
        assert_eq!((d, s), (1.0, 7));
    }
    #[test]
    fn remap() {
        let mut out = Vec::new();
        remap_3_to_4(&[1u8, 2, 3, 4, 5, 6], 255, &mut out);
        assert_eq!(out, vec![1, 2, 3, 255, 4, 5, 6, 255]);
    }
}

//! Float-format conversion tests: generic sign/mantissa/exponent format
//! conversion (clamping, infinities, NaN) and RGB<->RGBA half/float
//! texture pixel conversion over local stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/tests/vk_data_conversion_test.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

/// Bit layout of a floating point format.
pub struct FloatingPointFormat<const HAS_SIGN: bool, const MANTISSA: u8, const EXPONENT: u8>;
impl<const HAS_SIGN: bool, const MANTISSA: u8, const EXPONENT: u8>
    FloatingPointFormat<HAS_SIGN, MANTISSA, EXPONENT>
{
    pub const SIGN_SHIFT: u32 = MANTISSA as u32 + EXPONENT as u32;
    pub const EXPONENT_SHIFT: u32 = MANTISSA as u32;
    pub const MANTISSA_MASK: u32 = (1u32 << MANTISSA) - 1;
    pub const EXPONENT_MASK: u32 = (1u32 << EXPONENT) - 1;
    pub const BIAS: i32 = (1i32 << (EXPONENT - 1)) - 1;
}
pub type F32Format = FloatingPointFormat<true, 23, 8>;
pub type F11Format = FloatingPointFormat<false, 6, 5>;
pub type F10Format = FloatingPointFormat<false, 5, 5>;

/// Convert a raw float bit pattern between formats. When the destination
/// has no sign bit and `CLAMP_NEGATIVE` is set, negative values become
/// zero; otherwise the sign is dropped (absolute value). NaN and infinity
/// keep their class; overflow saturates, underflow flushes to zero, and
/// mantissa conversion truncates.
pub fn convert_float_formats<
    const DST_SIGN: bool,
    const DST_MANTISSA: u8,
    const DST_EXPONENT: u8,
    const SRC_SIGN: bool,
    const SRC_MANTISSA: u8,
    const SRC_EXPONENT: u8,
    const CLAMP_NEGATIVE: bool,
>(
    value: u32,
) -> u32 {
    let src_mantissa_mask = (1u32 << SRC_MANTISSA) - 1;
    let src_exponent_mask = (1u32 << SRC_EXPONENT) - 1;
    let src_bias = (1i32 << (SRC_EXPONENT - 1)) - 1;
    let dst_mantissa_mask = (1u32 << DST_MANTISSA) - 1;
    let dst_exponent_special = (1u32 << DST_EXPONENT) - 1;
    let dst_bias = (1i32 << (DST_EXPONENT - 1)) - 1;

    let sign = SRC_SIGN && (value >> (SRC_MANTISSA as u32 + SRC_EXPONENT as u32)) & 1 != 0;
    let exponent_field = (value >> SRC_MANTISSA) & src_exponent_mask;
    let mantissa = value & src_mantissa_mask;
    let is_nan = exponent_field == src_exponent_mask && mantissa != 0;
    let is_inf = exponent_field == src_exponent_mask && mantissa == 0;
    let is_zero = exponent_field == 0 && mantissa == 0;

    if !DST_SIGN && CLAMP_NEGATIVE && sign && !is_nan {
        return 0;
    }
    if is_zero {
        return 0;
    }
    let mut result = 0u32;
    if DST_SIGN && sign {
        result |= 1 << (DST_MANTISSA as u32 + DST_EXPONENT as u32);
    }
    if is_inf {
        return result | (dst_exponent_special << DST_MANTISSA);
    }
    if is_nan {
        return result | (dst_exponent_special << DST_MANTISSA) | dst_mantissa_mask;
    }
    let shift = |mantissa: u32| -> u32 {
        if SRC_MANTISSA > DST_MANTISSA {
            mantissa >> (SRC_MANTISSA - DST_MANTISSA)
        } else {
            mantissa << (DST_MANTISSA - SRC_MANTISSA)
        }
    };
    let mut exponent = exponent_field as i32 - src_bias;
    if SRC_EXPONENT > DST_EXPONENT {
        if exponent > dst_bias {
            // Saturate near the largest finite destination value.
            exponent = 0;
            result |= ((exponent + dst_bias) as u32) << DST_MANTISSA;
            result |= shift(src_mantissa_mask);
            return result;
        }
        if exponent < -dst_bias {
            return 0;
        }
    }
    result |= ((exponent + dst_bias) as u32) << DST_MANTISSA;
    result |= shift(mantissa);
    result
}

pub fn f32_to_f16(value: f32) -> u16 {
    convert_float_formats::<true, 10, 5, true, 23, 8, false>(value.to_bits()) as u16
}
pub fn f16_to_f32(bits: u16) -> f32 {
    f32::from_bits(convert_float_formats::<true, 23, 8, true, 10, 5, false>(bits as u32))
}

/// Host RGB float pixels to device RGBA half pixels (alpha = 1).
pub fn rgb32f_to_rgba16f(host: &[[f32; 3]]) -> Vec<u64> {
    host.iter()
        .map(|pixel| {
            f32_to_f16(pixel[0]) as u64
                | (f32_to_f16(pixel[1]) as u64) << 16
                | (f32_to_f16(pixel[2]) as u64) << 32
                | (f32_to_f16(1.0) as u64) << 48
        })
        .collect()
}
pub fn rgba16f_to_rgb32f(device: &[u64]) -> Vec<[f32; 3]> {
    device
        .iter()
        .map(|pixel| {
            [
                f16_to_f32((pixel & 0xffff) as u16),
                f16_to_f32(((pixel >> 16) & 0xffff) as u16),
                f16_to_f32(((pixel >> 32) & 0xffff) as u16),
            ]
        })
        .collect()
}
pub fn rgb32f_to_rgba32f(host: &[[f32; 3]]) -> Vec<[f32; 4]> {
    host.iter().map(|p| [p[0], p[1], p[2], 1.0]).collect()
}
pub fn rgba32f_to_rgb32f(device: &[[f32; 4]]) -> Vec<[f32; 3]> {
    device.iter().map(|p| [p[0], p[1], p[2]]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEG_TWO: u32 = 0b1100_0000_0000_0000_0000_0000_0000_0000;
    const NEG_INF: u32 = 0b1111_1111_1000_0000_0000_0000_0000_0000;
    const POS_INF: u32 = 0b0111_1111_1000_0000_0000_0000_0000_0000;
    const NAN: u32 = 0xffff_ffff;

    #[test]
    fn clamp_negative_to_zero() {
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, true>(NEG_TWO), 0);
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, true>(NEG_INF), 0);
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, true>(POS_INF), 0b11111_000000);
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, true>(NAN), 0b11111_111111);
        // Without clamping the sign is dropped (absolute value).
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, false>(NEG_TWO), 0b10000_000000);
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, false>(NEG_INF), 0b11111_000000);
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, false>(POS_INF), 0b11111_000000);
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, false>(NAN), 0b11111_111111);
    }

    #[test]
    fn infinity_upper() {
        assert_eq!(convert_float_formats::<false, 6, 5, true, 23, 8, true>(POS_INF), 0b11111_000000);
        assert_eq!(convert_float_formats::<false, 5, 5, true, 23, 8, true>(POS_INF), 0b11111_00000);
    }

    fn assert_pixels_near(input: &[[f32; 3]], output: &[[f32; 3]]) {
        assert_eq!(input.len(), output.len());
        for (expected, actual) in input.iter().zip(output) {
            for component in 0..3 {
                assert!((expected[component] - actual[component]).abs() < 0.01);
            }
        }
    }

    #[test]
    fn texture_rgb16f_as_floats_to_rgba16f() {
        let input = [[1.0, 0.5, 0.2], [0.2, 1.0, 0.3], [0.4, 0.2, 1.0], [1.0, 1.0, 1.0]];
        let output = rgba16f_to_rgb32f(&rgb32f_to_rgba16f(&input));
        assert_pixels_near(&input, &output);
    }

    #[test]
    fn texture_rgb32f_as_floats_to_rgba32f() {
        let input = [[1.0, 0.5, 0.2], [0.2, 1.0, 0.3], [0.4, 0.2, 1.0], [1.0, 1.0, 1.0]];
        let output = rgba32f_to_rgb32f(&rgb32f_to_rgba32f(&input));
        assert_pixels_near(&input, &output);
    }
}

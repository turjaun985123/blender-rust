//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_data_conversion.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_data_conversion.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 240;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Host-side data formats relevant to upload/download conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuDataFormat { Float, HalfFloat, Int, Uint, Ubyte, Uint248, R11G11B10, R10G10B10A2 }

/// Texture formats (subset) distinguished by conversion needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    R8, Rg8, Rgba8, R16F, Rg16F, Rgba16F, R32F, Rg32F, Rgba32F,
    R32I, Rgba32I, R32U, Rgba32U, Depth32FStencil8, R11G11B10F, Rgb10A2,
}
impl TextureFormat {
    pub fn component_count(self) -> usize {
        match self {
            Self::R8 | Self::R16F | Self::R32F | Self::R32I | Self::R32U => 1,
            Self::Rg8 | Self::Rg16F | Self::Rg32F => 2,
            Self::R11G11B10F => 3,
            _ => 4,
        }
    }
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::R8 => 1, Self::Rg8 => 2, Self::Rgba8 | Self::R16F | Self::R11G11B10F
            | Self::Rgb10A2 | Self::R32F | Self::R32I | Self::R32U => 4,
            Self::Rg16F => 4, Self::Rgba16F | Self::Rg32F | Self::Depth32FStencil8 => 8,
            Self::Rgba32F | Self::Rgba32I | Self::Rgba32U => 16,
        }
    }
}

/// Whether a host buffer needs repacking before it matches the device format.
pub fn needs_conversion(host: GpuDataFormat, host_tex: TextureFormat, device: TextureFormat) -> bool {
    if host_tex != device { return true; }
    match host {
        GpuDataFormat::Float => !matches!(device, TextureFormat::R32F | TextureFormat::Rg32F | TextureFormat::Rgba32F),
        GpuDataFormat::HalfFloat => !matches!(device, TextureFormat::R16F | TextureFormat::Rg16F | TextureFormat::Rgba16F),
        GpuDataFormat::Ubyte => !matches!(device, TextureFormat::R8 | TextureFormat::Rg8 | TextureFormat::Rgba8),
        GpuDataFormat::Int => !matches!(device, TextureFormat::R32I | TextureFormat::Rgba32I),
        GpuDataFormat::Uint => !matches!(device, TextureFormat::R32U | TextureFormat::Rgba32U),
        GpuDataFormat::Uint248 => device != TextureFormat::Depth32FStencil8,
        GpuDataFormat::R11G11B10 => device != TextureFormat::R11G11B10F,
        GpuDataFormat::R10G10B10A2 => device != TextureFormat::Rgb10A2,
    }
}

/// Description of an IEEE-754-like floating point layout packed in a u32.
/// Const parameters mirror the upstream template parameters.
pub struct FloatingPointFormat<const HAS_SIGN: bool, const MANTISSA_LEN: u8, const EXPONENT_LEN: u8>;
impl<const HAS_SIGN: bool, const MANTISSA_LEN: u8, const EXPONENT_LEN: u8>
    FloatingPointFormat<HAS_SIGN, MANTISSA_LEN, EXPONENT_LEN>
{
    pub const SIGN_SHIFT: u8 = MANTISSA_LEN + EXPONENT_LEN;
    pub const SIGN_MASK: u32 = if HAS_SIGN { 1 } else { 0 };
    pub const MANTISSA_MASK: u32 = (1u32 << MANTISSA_LEN) - 1;
    pub const EXPONENT_SHIFT: u8 = MANTISSA_LEN;
    pub const EXPONENT_MASK: u32 = (1u32 << EXPONENT_LEN) - 1;
    pub const EXPONENT_BIAS: i32 = (1i32 << (EXPONENT_LEN - 1)) - 1;

    pub fn get_mantissa(v: u32) -> u32 { v & Self::MANTISSA_MASK }
    pub fn clear_mantissa(v: u32) -> u32 { v & !Self::MANTISSA_MASK }
    pub fn set_mantissa(m: u32, v: u32) -> u32 { Self::clear_mantissa(v) | (m & Self::MANTISSA_MASK) }
    pub fn get_exponent(v: u32) -> u32 { (v >> Self::EXPONENT_SHIFT) & Self::EXPONENT_MASK }
    pub fn clear_exponent(v: u32) -> u32 { v & !(Self::EXPONENT_MASK << Self::EXPONENT_SHIFT) }
    pub fn set_exponent(e: u32, v: u32) -> u32 {
        Self::clear_exponent(v) | ((e & Self::EXPONENT_MASK) << Self::EXPONENT_SHIFT)
    }
    pub fn is_signed(v: u32) -> bool { HAS_SIGN && (v >> Self::SIGN_SHIFT) & 1 == 1 }
    pub fn clear_sign(v: u32) -> u32 { v & !(Self::SIGN_MASK << Self::SIGN_SHIFT) }
    pub fn set_sign(sign: bool, v: u32) -> u32 {
        let cleared = Self::clear_sign(v);
        if sign && HAS_SIGN { cleared | (1u32 << Self::SIGN_SHIFT) } else { cleared }
    }
    pub fn is_nan(v: u32) -> bool {
        Self::get_exponent(v) == Self::EXPONENT_MASK && Self::get_mantissa(v) != 0
    }
    pub fn is_infinite(v: u32) -> bool {
        Self::get_exponent(v) == Self::EXPONENT_MASK && Self::get_mantissa(v) == 0
    }
}

/// Convert a packed value between two floating point layouts, handling
/// zero, subnormal flushing, infinity/NaN and overflow-to-infinity.
pub fn convert_float<
    const S_SIGN: bool, const S_MANT: u8, const S_EXP: u8,
    const D_SIGN: bool, const D_MANT: u8, const D_EXP: u8,
>(value: u32) -> u32 {
    type Src<const A: bool, const B: u8, const C: u8> = FloatingPointFormat<A, B, C>;
    let sign = Src::<S_SIGN, S_MANT, S_EXP>::is_signed(value);
    let exp = Src::<S_SIGN, S_MANT, S_EXP>::get_exponent(value);
    let mant = Src::<S_SIGN, S_MANT, S_EXP>::get_mantissa(value);
    type Dst<const A: bool, const B: u8, const C: u8> = FloatingPointFormat<A, B, C>;
    let mut result = Dst::<D_SIGN, D_MANT, D_EXP>::set_sign(sign && D_SIGN, 0);
    if exp == Src::<S_SIGN, S_MANT, S_EXP>::EXPONENT_MASK {
        result = Dst::<D_SIGN, D_MANT, D_EXP>::set_exponent(Dst::<D_SIGN, D_MANT, D_EXP>::EXPONENT_MASK, result);
        if mant != 0 {
            result = Dst::<D_SIGN, D_MANT, D_EXP>::set_mantissa(1u32 << (D_MANT - 1), result);
        }
        return result;
    }
    if exp == 0 {
        // Zero or subnormal source: flush subnormals to signed zero.
        return result;
    }
    let unbiased = exp as i32 - Src::<S_SIGN, S_MANT, S_EXP>::EXPONENT_BIAS;
    let dst_exp = unbiased + Dst::<D_SIGN, D_MANT, D_EXP>::EXPONENT_BIAS;
    if dst_exp >= Dst::<D_SIGN, D_MANT, D_EXP>::EXPONENT_MASK as i32 {
        return Dst::<D_SIGN, D_MANT, D_EXP>::set_exponent(
            Dst::<D_SIGN, D_MANT, D_EXP>::EXPONENT_MASK, result);
    }
    if dst_exp <= 0 {
        return result;
    }
    let shifted_mant = if S_MANT > D_MANT {
        mant >> (S_MANT - D_MANT)
    } else {
        mant << (D_MANT - S_MANT)
    };
    result = Dst::<D_SIGN, D_MANT, D_EXP>::set_exponent(dst_exp as u32, result);
    Dst::<D_SIGN, D_MANT, D_EXP>::set_mantissa(shifted_mant, result)
}

pub type HalfFormat = FloatingPointFormat<true, 10, 5>;
pub type FloatFormat = FloatingPointFormat<true, 23, 8>;
pub type R11Format = FloatingPointFormat<false, 6, 5>;
pub type G11Format = FloatingPointFormat<false, 6, 5>;
pub type B10Format = FloatingPointFormat<false, 5, 5>;

pub fn half_to_float(h: u16) -> f32 {
    f32::from_bits(convert_float::<true, 10, 5, true, 23, 8>(h as u32))
}
pub fn float_to_half(f: f32) -> u16 {
    convert_float::<true, 23, 8, true, 10, 5>(f.to_bits()) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn half_round_trip() {
        assert_eq!(half_to_float(0x3c00), 1.0);
        assert_eq!(float_to_half(1.0), 0x3c00);
        assert_eq!(float_to_half(-2.0), 0xc000);
        assert!(half_to_float(0x7e00).is_nan());
    }
    #[test]
    fn conversion_need() {
        assert!(!needs_conversion(GpuDataFormat::Float, TextureFormat::Rgba32F, TextureFormat::Rgba32F));
        assert!(needs_conversion(GpuDataFormat::Float, TextureFormat::Rgba32F, TextureFormat::Rgba16F));
    }
}

//! Rust mirror of Blender's `GPU_attribute_convert.hh`: packing a float
//! normal into the compact integer attribute formats the GPU backends
//! accept. Two target formats exist upstream — a 10/10/10/2 signed
//! normalised word and four signed 16-bit lanes — and this module keeps
//! both conversions as pure CPU mirrors of the packing arithmetic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_attribute_convert.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// A three-component float vector, the input normal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3(pub [f32; 3]);

impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z])
    }
}

/// Signed-normalised 10/10/10/2 packed word. The three 10-bit fields hold
/// the normal components, the 2-bit field is written as zero upstream
/// (the source is widened with a zero fourth component).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Int1010102Norm(pub u32);

impl Int1010102Norm {
    /// Largest magnitude a signed 10-bit normalised field represents.
    const SCALE: f32 = 511.0;

    fn pack_component(value: f32) -> u32 {
        let clamped = value.clamp(-1.0, 1.0);
        // Round to nearest, matching normalised-integer conversion.
        let quantised = (clamped * Self::SCALE).round() as i32;
        (quantised as u32) & 0x3ff
    }

    fn unpack_component(field: u32) -> f32 {
        // Sign-extend the 10-bit field, then renormalise; -512 maps to -1.
        let signed = ((field << 22) as i32) >> 22;
        (signed as f32 / Self::SCALE).clamp(-1.0, 1.0)
    }

    pub fn to_float3(self) -> Float3 {
        Float3([
            Self::unpack_component(self.0 & 0x3ff),
            Self::unpack_component((self.0 >> 10) & 0x3ff),
            Self::unpack_component((self.0 >> 20) & 0x3ff),
        ])
    }

    /// The unused 2-bit tail field, always zero for converted normals.
    pub const fn tail(self) -> u32 {
        self.0 >> 30
    }
}

/// Four signed 16-bit lanes; the fourth lane is zero for normals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Short4(pub [i16; 4]);

impl Short4 {
    pub fn to_float3(self) -> Float3 {
        let scale = f32::from(i16::MAX);
        Float3([
            f32::from(self.0[0]) / scale,
            f32::from(self.0[1]) / scale,
            f32::from(self.0[2]) / scale,
        ])
    }
}

/// A GPU attribute format a float normal can be converted into. This is
/// the trait form of the upstream function-template specialisations.
pub trait ConvertNormal: Sized {
    fn convert_normal(src: Float3) -> Self;
}

impl ConvertNormal for Int1010102Norm {
    fn convert_normal(src: Float3) -> Self {
        let [x, y, z] = src.0;
        Self(
            Self::pack_component(x)
                | (Self::pack_component(y) << 10)
                | (Self::pack_component(z) << 20),
        )
    }
}

impl ConvertNormal for Short4 {
    fn convert_normal(src: Float3) -> Self {
        // Upstream scales by i16::MAX and truncates toward zero through
        // the float-to-integer cast; inputs are unit normals, so no
        // clamping is applied there and none is added here beyond what
        // the saturating cast itself does.
        let scale = f32::from(i16::MAX);
        let [x, y, z] = src.0;
        Self([
            (x * scale) as i16,
            (y * scale) as i16,
            (z * scale) as i16,
            0,
        ])
    }
}

/// Convert one normal into the requested format.
pub fn convert_normal<T: ConvertNormal>(src: Float3) -> T {
    T::convert_normal(src)
}

/// Convert a span of normals into a span of packed attributes. The two
/// spans must have equal length, as upstream.
pub fn convert_normals<T: ConvertNormal>(src: &[Float3], dst: &mut [T]) {
    assert_eq!(
        src.len(),
        dst.len(),
        "convert_normals: source and destination spans differ in length"
    );
    for (s, d) in src.iter().zip(dst.iter_mut()) {
        *d = T::convert_normal(*s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_axes_round_trip() {
        let packed = convert_normal::<Int1010102Norm>(Float3::new(1.0, 0.0, -1.0));
        assert_eq!(packed.tail(), 0);
        let back = packed.to_float3();
        assert!((back.0[0] - 1.0).abs() < 0.01);
        assert_eq!(back.0[1], 0.0);
        assert!((back.0[2] + 1.0).abs() < 0.01);
    }

    #[test]
    fn packed_components_clamp_out_of_range() {
        let packed = convert_normal::<Int1010102Norm>(Float3::new(2.0, -2.0, 0.5));
        let back = packed.to_float3();
        assert!((back.0[0] - 1.0).abs() < 0.01);
        assert!((back.0[1] + 1.0).abs() < 0.01);
        assert!((back.0[2] - 0.5).abs() < 0.01);
    }

    #[test]
    fn short4_scales_by_i16_max_with_zero_tail() {
        let packed = convert_normal::<Short4>(Float3::new(1.0, -1.0, 0.0));
        assert_eq!(packed.0, [i16::MAX, -i16::MAX, 0, 0]);
    }

    #[test]
    fn span_conversion_covers_every_element() {
        let src = [Float3::new(0.0, 1.0, 0.0), Float3::new(0.0, 0.0, 1.0)];
        let mut dst = [Short4::default(); 2];
        convert_normals(&src, &mut dst);
        assert_eq!(dst[0].0[1], i16::MAX);
        assert_eq!(dst[1].0[2], i16::MAX);
    }
}

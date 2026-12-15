//! Rust port of upstream Blender file `intern/cycles/test/util_half_test.h` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_half_test.h";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: F16C native path replaced by scalar fallback; flush-to-zero mode not toggled";

//! Half conversion tests (shared by plain and AVX2 variants), with the
//! scalar fallback converter as the code under test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Half(pub u16);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedHalf3 { pub x: Half, pub y: Half, pub z: Half }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Half4 { pub x: Half, pub y: Half, pub z: Half, pub w: Half }
pub fn fallback_half_to_float(h: Half) -> f32 {
    let bits = h.0 as u32;
    let s = (bits & 0x8000) << 16;
    let em = ((bits & 0x7fff) << 13) as i32;
    let normal = f32::from_bits((em + (112 << 23)) as u32);
    let denorm = f32::from_bits((em + (113 << 23)) as u32)
        - f32::from_bits((113 << 23) as u32);
    let f = if em < (1 << 23) { denorm } else { normal };
    f32::from_bits(f.to_bits() | s)
}
pub fn fallback_float_to_half(f: f32) -> Half {
    let f_i = f.to_bits();
    let sign = f_i & 0x8000_0000;
    let abs_i = (f_i ^ sign) as i32;
    let res: u16 = if abs_i >= (127 + 16) << 23 {
        0x7c00
    } else if abs_i < (127 - 14) << 23 {
        let magic = ((127 - 15) + 14) << 23;
        let d = f32::from_bits(abs_i as u32) + f32::from_bits(magic as u32);
        (d.to_bits() as i32 - magic) as u16
    } else {
        let mant_odd = ((abs_i as u32 >> 13) & 1) as i32;
        ((abs_i + (0xfff - ((127 - 15) << 23)) + mant_odd) >> 13) as u16
    };
    Half(res | (sign >> 16) as u16)
}
pub fn half_to_float(h: Half) -> f32 { fallback_half_to_float(h) }
pub fn float_to_half(f: f32) -> Half { fallback_float_to_half(f) }
pub fn fallback_half4_to_float4(h: Half4) -> [f32; 4] {
    [fallback_half_to_float(h.x), fallback_half_to_float(h.y),
     fallback_half_to_float(h.z), fallback_half_to_float(h.w)]
}
pub fn fallback_float4_to_half4(f: [f32; 4]) -> Half4 {
    Half4 { x: fallback_float_to_half(f[0]), y: fallback_float_to_half(f[1]),
            z: fallback_float_to_half(f[2]), w: fallback_float_to_half(f[3]) }
}
pub fn half4_to_float4(h: Half4) -> [f32; 4] { fallback_half4_to_float4(h) }
pub fn float4_to_half4(f: [f32; 4]) -> Half4 { fallback_float4_to_half4(f) }
pub fn fallback_float3_to_packed_half3(f: [f32; 3]) -> PackedHalf3 {
    PackedHalf3 { x: fallback_float_to_half(f[0]), y: fallback_float_to_half(f[1]),
                  z: fallback_float_to_half(f[2]) }
}
pub fn fallback_packed_half3_to_float3(h: PackedHalf3) -> [f32; 3] {
    [fallback_half_to_float(h.x), fallback_half_to_float(h.y), fallback_half_to_float(h.z)]
}
pub fn float3_to_packed_half3(f: [f32; 3]) -> PackedHalf3 { fallback_float3_to_packed_half3(f) }
pub fn packed_half3_to_float3(h: PackedHalf3) -> [f32; 3] { fallback_packed_half3_to_float3(h) }
/// EXPECT_HALF_EQ: sign of zero is ignored.
pub fn half_eq(a: u16, b: u16) -> bool {
    (a & 0x7fff) == 0 && (b & 0x7fff) == 0 || a == b
}
pub const TEST_VALUES: [(f32, u16); 13] = [
    (0.0, 0x0000), (-0.0, 0x8000), (1.0, 0x3c00), (2.0, 0x4000),
    (10.0, 0x4900), (100.0, 0x5640), (0.0999755859375, 0x2e66),
    (-0.0999755859375, 0xae66), (-0.5, 0xb800), (-1.0, 0xbc00),
    (6.103515625e-5, 0x0400), (6.0975551605e-5, 0x03ff),
    (5.9604644775e-8, 0x0001),
];
pub fn validate_cpu_capabilities() -> bool { true }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn float_to_half_cases() {
        for (f, h) in TEST_VALUES {
            assert!(half_eq(float_to_half(f).0, h), "{f}");
            assert_eq!(half_to_float(Half(h)), f);
        }
    }
    #[test] fn float3_to_packed_half3_cases() {
        for i in 0..TEST_VALUES.len() {
            let idx = [i, (i + 1) % 13, (i + 2) % 13];
            let input = idx.map(|j| TEST_VALUES[j].0);
            let h = float3_to_packed_half3(input);
            assert_eq!(packed_half3_to_float3(h), input);
            assert!(half_eq(h.x.0, TEST_VALUES[idx[0]].1));
            assert!(half_eq(h.y.0, TEST_VALUES[idx[1]].1));
            assert!(half_eq(h.z.0, TEST_VALUES[idx[2]].1));
        }
    }
    #[test] fn float4_to_half4_cases() {
        for i in (0..TEST_VALUES.len()).step_by(4) {
            let idx = [i, (i + 1) % 13, (i + 2) % 13, (i + 3) % 13];
            let input = idx.map(|j| TEST_VALUES[j].0);
            let h = float4_to_half4(input);
            assert_eq!(half4_to_float4(h), input);
            assert!(half_eq(h.w.0, TEST_VALUES[idx[3]].1));
        }
    }
    #[test] fn fallback_cases() {
        for (f, h) in TEST_VALUES {
            assert!(half_eq(fallback_float_to_half(f).0, h));
            assert_eq!(fallback_half_to_float(Half(h)), f);
        }
        for i in 0..TEST_VALUES.len() {
            let idx = [i, (i + 1) % 13, (i + 2) % 13];
            let input = idx.map(|j| TEST_VALUES[j].0);
            assert_eq!(fallback_packed_half3_to_float3(
                fallback_float3_to_packed_half3(input)), input);
        }
        for i in (0..TEST_VALUES.len()).step_by(4) {
            let idx = [i, (i + 1) % 13, (i + 2) % 13, (i + 3) % 13];
            let input = idx.map(|j| TEST_VALUES[j].0);
            assert_eq!(fallback_half4_to_float4(fallback_float4_to_half4(input)), input);
        }
    }
    #[test] fn half_to_float_flush_to_zero() {
        // ScopedFlushToZero upstream: denormal halves must still decode,
        // which the bias-trick fallback guarantees without denormal floats.
        for i in (0..TEST_VALUES.len()).step_by(4) {
            let idx = [i, (i + 1) % 13, (i + 2) % 13, (i + 3) % 13];
            let h = Half4 { x: Half(TEST_VALUES[idx[0]].1), y: Half(TEST_VALUES[idx[1]].1),
                            z: Half(TEST_VALUES[idx[2]].1), w: Half(TEST_VALUES[idx[3]].1) };
            assert_eq!(half4_to_float4(h), idx.map(|j| TEST_VALUES[j].0));
            assert_eq!(fallback_half4_to_float4(h), idx.map(|j| TEST_VALUES[j].0));
        }
        for (f, h) in TEST_VALUES {
            assert_eq!(half_to_float(Half(h)), f);
            assert_eq!(fallback_half_to_float(Half(h)), f);
        }
    }
}

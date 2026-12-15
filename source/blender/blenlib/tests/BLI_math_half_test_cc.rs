//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_math_half_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_half_test.cc";
pub const ORIGINAL_LINES: u32 = 417;
pub const STATUS: &str = "written";

// ---- local subject: IEEE 754 binary16 <-> binary32 ----
pub fn half_to_float(h: u16) -> f32 {
    let sign = ((h >> 15) & 1) as u32;
    let exp = ((h >> 10) & 0x1f) as i32;
    let frac = (h & 0x3ff) as u32;
    let bits: u32 = if exp == 0 {
        if frac == 0 { sign << 31 }
        else {
            // subnormal half -> normalized float
            let mut e = -14i32; let mut f = frac;
            while f & 0x400 == 0 { f <<= 1; e -= 1; }
            f &= 0x3ff;
            (sign << 31) | (((e + 127) as u32) << 23) | (f << 13)
        }
    } else if exp == 31 {
        (sign << 31) | (0xff << 23) | (frac << 13)
    } else {
        (sign << 31) | (((exp - 15 + 127) as u32) << 23) | (frac << 13)
    };
    f32::from_bits(bits)
}
pub fn float_to_half(f: f32) -> u16 {
    let bits = f.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = bits & 0x7f_ffff;
    if exp == 0xff {
        return if frac != 0 { sign | 0x7e00 } else { sign | 0x7c00 };
    }
    let e = exp - 127 + 15;
    if e >= 31 { return sign | 0x7c00; }
    if e <= 0 {
        if e < -10 { return sign; }
        let m = frac | 0x80_0000;
        let shift = (14 - e) as u32;
        let mut half_frac = m >> shift;
        let rem = m & ((1u32 << shift) - 1);
        let halfway = 1u32 << (shift - 1);
        if rem > halfway || (rem == halfway && half_frac & 1 == 1) { half_frac += 1; }
        return sign | half_frac as u16;
    }
    let mut half = sign | ((e as u16) << 10) | (frac >> 13) as u16;
    let rem = frac & 0x1fff;
    if rem > 0x1000 || (rem == 0x1000 && half & 1 == 1) { half += 1; }
    half
}
pub fn float_to_half_make_finite(f: f32) -> u16 {
    if f.is_nan() { return if f.is_sign_negative() { 0x8000 } else { 0 }; }
    let h = float_to_half(f);
    if h & 0x7c00 == 0x7c00 { (h & 0x8000) | 0x7bff } else { h }
}
pub fn half_to_float_array(src: &[u16], dst: &mut [f32]) {
    for (d, &s) in dst.iter_mut().zip(src) { *d = half_to_float(s); }
}
pub fn float_to_half_array(src: &[f32], dst: &mut [u16]) {
    for (d, &s) in dst.iter_mut().zip(src) { *d = float_to_half(s); }
}
pub fn float_to_half_clamp_array(src: &[f32], dst: &mut [u16], lo: f32, hi: f32) {
    for (d, &s) in dst.iter_mut().zip(src) {
        *d = if s.is_nan() { 0 } else { float_to_half(s.clamp(lo, hi)) };
    }
}
pub fn float_to_half_make_finite_array(src: &[f32], dst: &mut [u16]) {
    for (d, &s) in dst.iter_mut().zip(src) { *d = float_to_half_make_finite(s); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn half_to_float_scalar() {
        assert_eq!(half_to_float(0), 0.0f32);
        assert_eq!(half_to_float(1), 5.960464478e-08f32);
        assert_eq!(half_to_float(32), 1.907348633e-06f32);
        assert_eq!(half_to_float(37), 2.205371857e-06f32);
        assert_eq!(half_to_float(511), 3.045797348e-05f32);
        assert_eq!(half_to_float(999), 5.954504013e-05f32);
        assert_eq!(half_to_float(1024), 6.103515625e-05f32);
        assert_eq!(half_to_float(1357), 8.088350296e-05f32);
        assert_eq!(half_to_float(6789), 0.003183364868f32);
        assert_eq!(half_to_float(16383), 1.999023438f32);
        assert_eq!(half_to_float(16384), 2.0f32);
        assert_eq!(half_to_float(31743), 65504.0f32);
        assert_eq!(half_to_float(31744), f32::INFINITY);
        assert!(half_to_float(31746).is_nan());
        assert!(half_to_float(32767).is_nan());
        assert_eq!(half_to_float(32768), -0.0f32);
        assert_eq!(half_to_float(32769), -5.960464478e-08f32);
        assert_eq!(half_to_float(46765), -0.4172363281f32);
        assert_eq!(half_to_float(54501), -78.3125f32);
        assert_eq!(half_to_float(64511), -65504.0f32);
        assert_eq!(half_to_float(64512), -f32::INFINITY);
        assert!(half_to_float(64513).is_nan());
        assert!(half_to_float(65535).is_nan());
    }
    #[test] fn float_to_half_scalar() {
        assert_eq!(float_to_half(0.0f32), 0);
        assert_eq!(float_to_half(f32::MIN_POSITIVE), 0);
        assert_eq!(float_to_half(5.960464478e-08f32), 1);
        assert_eq!(float_to_half(1.907348633e-06f32), 32);
        assert_eq!(float_to_half(2.205371857e-06f32), 37);
        assert_eq!(float_to_half(3.045797348e-05f32), 511);
        assert_eq!(float_to_half(5.954504013e-05f32), 999);
        assert_eq!(float_to_half(6.103515625e-05f32), 1024);
        assert_eq!(float_to_half(8.088350296e-05f32), 1357);
        assert_eq!(float_to_half(0.003183364868f32), 6789);
        assert_eq!(float_to_half(0.1f32), 11878);
        assert_eq!(float_to_half(1.0f32), 15360);
        assert_eq!(float_to_half(1.999023438f32), 16383);
        assert_eq!(float_to_half(1.999523438f32), 16384);
        assert_eq!(float_to_half(2.0f32), 16384);
        assert_eq!(float_to_half(11.0f32), 18816);
        assert_eq!(float_to_half(65504.0f32), 31743);
        assert_eq!(float_to_half(65535.0f32), 31744); /* FP16 inf */
        assert_eq!(float_to_half(1.0e6f32), 31744);   /* FP16 inf */
        assert_eq!(float_to_half(f32::INFINITY), 31744);
        assert_eq!(float_to_half(f32::MAX), 31744);
        assert_eq!(float_to_half(f32::NAN), 32256);
        assert_eq!(float_to_half(-0.0f32), 32768);
        assert_eq!(float_to_half(-5.960464478e-08f32), 32769);
        assert_eq!(float_to_half(-0.4172363281f32), 46765);
        assert_eq!(float_to_half(-1.0f32), 48128);
        assert_eq!(float_to_half(-78.3125f32), 54501);
        assert_eq!(float_to_half(-123.5f32), 55224);
        assert_eq!(float_to_half(-65504.0f32), 64511);
        assert_eq!(float_to_half(-65536.0f32), 64512); /* FP16 -inf */
        assert_eq!(float_to_half(-1.0e6f32), 64512);   /* FP16 -inf */
        assert_eq!(float_to_half(-f32::INFINITY), 64512);
    }
    #[test] fn float_to_half_make_finite_scalar() {
        assert_eq!(float_to_half_make_finite(0.0f32), 0);
        assert_eq!(float_to_half_make_finite(f32::MIN_POSITIVE), 0);
        assert_eq!(float_to_half_make_finite(5.960464478e-08f32), 1);
        assert_eq!(float_to_half_make_finite(1.907348633e-06f32), 32);
        assert_eq!(float_to_half_make_finite(2.205371857e-06f32), 37);
        assert_eq!(float_to_half_make_finite(3.045797348e-05f32), 511);
        assert_eq!(float_to_half_make_finite(5.954504013e-05f32), 999);
        assert_eq!(float_to_half_make_finite(6.103515625e-05f32), 1024);
        assert_eq!(float_to_half_make_finite(8.088350296e-05f32), 1357);
        assert_eq!(float_to_half_make_finite(0.003183364868f32), 6789);
        assert_eq!(float_to_half_make_finite(0.1f32), 11878);
        assert_eq!(float_to_half_make_finite(1.0f32), 15360);
        assert_eq!(float_to_half_make_finite(1.999023438f32), 16383);
        assert_eq!(float_to_half_make_finite(1.999523438f32), 16384);
        assert_eq!(float_to_half_make_finite(2.0f32), 16384);
        assert_eq!(float_to_half_make_finite(11.0f32), 18816);
        assert_eq!(float_to_half_make_finite(65504.0f32), 31743);
        assert_eq!(float_to_half_make_finite(65535.0f32), 31743);
        assert_eq!(float_to_half_make_finite(1.0e6f32), 31743);
        assert_eq!(float_to_half_make_finite(f32::INFINITY), 31743);
        assert_eq!(float_to_half_make_finite(f32::MAX), 31743);
        assert_eq!(float_to_half_make_finite(f32::NAN), 0);
        assert_eq!(float_to_half_make_finite(f32::from_bits(0x7f80_0001)), 0);
        assert_eq!(float_to_half_make_finite(-0.0f32), 32768);
        assert_eq!(float_to_half_make_finite(-5.960464478e-08f32), 32769);
        assert_eq!(float_to_half_make_finite(-0.4172363281f32), 46765);
        assert_eq!(float_to_half_make_finite(-1.0f32), 48128);
        assert_eq!(float_to_half_make_finite(-78.3125f32), 54501);
        assert_eq!(float_to_half_make_finite(-123.5f32), 55224);
        assert_eq!(float_to_half_make_finite(-65504.0f32), 64511);
        assert_eq!(float_to_half_make_finite(-65536.0f32), 64511);
        assert_eq!(float_to_half_make_finite(-1.0e6f32), 64511);
        assert_eq!(float_to_half_make_finite(-f32::INFINITY), 64511);
        assert_eq!(float_to_half_make_finite(-f32::NAN), 32768);
        assert_eq!(float_to_half_make_finite(-f32::from_bits(0x7f80_0001)), 32768);
    }
    #[test] fn half_to_float_array_test() {
        let src: [u16; 13] = [0, 1, 6789, 16383, 16384, 31743, 31744, 32768, 32769, 46765, 54501, 64511, 64512];
        let exp: [f32; 14] = [0.0, 5.960464478e-08, 0.003183364868, 1.999023438, 2.0, 65504.0,
            f32::INFINITY, -0.0, -5.960464478e-08, -0.4172363281, -78.3125, -65504.0,
            f32::NEG_INFINITY, 1.2345];
        let mut dst = [0.0f32; 14]; dst[13] = 1.2345;
        half_to_float_array(&src, &mut dst);
        assert_eq!(dst, exp);
    }
    #[test] fn half_to_float_array_flush_to_zero() {
        // Rust has no FTZ/DAZ toggle here; subnormal halves must still convert
        // exactly (the upstream point), which the bit-exact subject guarantees.
        let src: [u16; 8] = [0, 1, 32, 511, 1023, 1024, 32769, 33791];
        let exp: [f32; 8] = [0.0, 5.960464478e-08, 1.907348633e-06, 3.045797348e-05,
            6.097555160e-05, 6.103515625e-05, -5.960464478e-08, -6.097555160e-05];
        let mut dst = [0.0f32; 8];
        half_to_float_array(&src, &mut dst);
        assert_eq!(dst, exp);
    }
    #[test] fn float_to_half_array_test() {
        let src: [f32; 13] = [0.0, 5.960464478e-08, 0.003183364868, 1.999023438, 2.0, 65504.0,
            f32::INFINITY, -0.0, -5.960464478e-08, -0.4172363281, -78.3125, -65504.0, f32::NEG_INFINITY];
        let exp: [u16; 14] = [0, 1, 6789, 16383, 16384, 31743, 31744, 32768, 32769, 46765, 54501, 64511, 64512, 12345];
        let mut dst = [0u16; 14]; dst[13] = 12345;
        float_to_half_array(&src, &mut dst);
        assert_eq!(dst, exp);
    }
    #[test] fn float_to_half_clamp_array_test() {
        let src: [f32; 17] = [0.0, 5.960464478e-08, 0.003183364868, 1.999023438, 2.0, 65504.0,
            f32::INFINITY, -0.0, -5.960464478e-08, -0.4172363281, -78.3125, -65504.0,
            f32::NEG_INFINITY, 100000.0, -100000.0, f32::NAN, -f32::NAN];
        let exp: [u16; 18] = [0, 1, 6789, 16383, 16384, 25552, 25552, 32768, 32769, 46765,
            51456, 51456, 51456, 25552, 51456, 0, 0, 12345];
        let mut dst = [0u16; 18]; dst[17] = 12345;
        float_to_half_clamp_array(&src, &mut dst, -10.0, 1000.0);
        assert_eq!(dst, exp);
    }
    #[test] fn float_to_half_make_finite_array_test() {
        let src: [f32; 17] = [0.0, 5.960464478e-08, 0.003183364868, 1.999023438, 2.0, 65504.0,
            f32::INFINITY, -0.0, -5.960464478e-08, -0.4172363281, -78.3125, -65504.0,
            f32::NEG_INFINITY, 100000.0, -100000.0, f32::NAN, -f32::NAN];
        let exp: [u16; 18] = [0, 1, 6789, 16383, 16384, 31743, 31743, 32768, 32769, 46765,
            54501, 64511, 64511, 31743, 64511, 0, 32768, 12345];
        let mut dst = [0u16; 18]; dst[17] = 12345;
        float_to_half_make_finite_array(&src, &mut dst);
        assert_eq!(dst, exp);
    }
    // Perf cases are #ifdef DO_PERF_TESTS (off) upstream; ported as ignored.
    #[test] #[ignore] fn perf_half_to_float_scalar() {
        let mut sum: usize = 0;
        for i in 0..100_000_000usize { sum += half_to_float((i & 0xffff) as u16).to_bits() as usize; }
        println!("- FP16->FP32 scalar: sum {sum}");
    }
    #[test] #[ignore] fn perf_half_to_float_array() {
        let n = 100_000_000usize;
        let src: Vec<u16> = (0..n).map(|i| (i & 0xffff) as u16).collect();
        let mut dst = vec![0.0f32; n];
        half_to_float_array(&src, &mut dst);
        let sum: usize = dst.iter().map(|f| f.to_bits() as usize).sum();
        println!("- FP16->FP32 array : sum {sum}");
    }
    #[test] #[ignore] fn perf_float_to_half_scalar() {
        let mut sum: u32 = 0;
        for i in 0..100_000_000i32 {
            sum += float_to_half(((i & 0xffff) - 0x8000) as f32 + 0.1) as u32;
        }
        println!("- FP32->FP16 scalar: sum {sum}");
    }
    #[test] #[ignore] fn perf_float_to_half_array() {
        let n = 100_000_000usize;
        let src: Vec<f32> = (0..n).map(|i| ((i & 0xffff) as i32 - 0x8000) as f32 + 0.1).collect();
        let mut dst = vec![0u16; n];
        float_to_half_array(&src, &mut dst);
        let sum: u32 = dst.iter().map(|&h| h as u32).sum();
        println!("- FP32->FP16 array : sum {sum}");
    }
    #[test] #[ignore] fn perf_float_to_half_make_finite_array() {
        let n = 100_000_000usize;
        let src: Vec<f32> = (0..n).map(|i| ((i & 0xffff) as i32 - 0x8000) as f32 + 0.1).collect();
        let mut dst = vec![0u16; n];
        float_to_half_make_finite_array(&src, &mut dst);
        let sum: u32 = dst.iter().map(|&h| h as u32).sum();
        println!("- FP32->FP16 finite array : sum {sum}");
    }
}

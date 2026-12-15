//! SPZ axis conversion RUB to Blender RFU, including analytic SH band rotation matrices for R_x(+pi/2), bands 1..4.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/intern/spz_read_common.cc";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written-partial: threading/EnumerableThreadSpecific modeled as a serial loop with identical math";

type Float3 = [f32; 3];
fn add(a: Float3, b: Float3) -> Float3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Float3, b: Float3) -> Float3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn neg(a: Float3) -> Float3 { [-a[0], -a[1], -a[2]] }
fn mul(a: Float3, s: f32) -> Float3 { [a[0] * s, a[1] * s, a[2] * s] }

/// Analytic SH rotation matrices for R_x(+pi/2), one per band l = 1..4,
/// operating on the 2l+1 coefficients of the band.
fn rotate_band(band: usize, p: &mut [Float3]) {
    match band {
        0 => {
            debug_assert_eq!(p.len(), 3);
            let (t0, t1, t2) = (p[0], p[1], p[2]);
            p[0] = t1; p[1] = neg(t0); p[2] = t2;
        }
        1 => {
            debug_assert_eq!(p.len(), 5);
            let s: [Float3; 5] = p.try_into().unwrap();
            let s3 = 3.0f32.sqrt();
            p[0] = s[3];
            p[1] = neg(s[1]);
            p[2] = sub(mul(s[2], -0.5), mul(s[4], s3 / 2.0));
            p[3] = neg(s[0]);
            p[4] = add(mul(s[2], -(s3 / 2.0)), mul(s[4], 0.5));
        }
        2 => {
            debug_assert_eq!(p.len(), 7);
            let s: [Float3; 7] = p.try_into().unwrap();
            let s15 = 15.0f32.sqrt();
            let a = (5.0f32 / 8.0).sqrt();
            let b = (3.0f32 / 8.0).sqrt();
            p[0] = add(mul(s[3], -a), mul(s[5], b));
            p[1] = neg(s[1]);
            p[2] = sub(mul(s[3], -b), mul(s[5], a));
            p[3] = add(mul(s[0], a), mul(s[2], b));
            p[4] = sub(mul(s[4], -0.25), mul(s[6], s15 / 4.0));
            p[5] = add(mul(s[0], -b), mul(s[2], a));
            p[6] = add(mul(s[4], -(s15 / 4.0)), mul(s[6], 0.25));
        }
        _ => {
            debug_assert_eq!(p.len(), 9);
            let s: [Float3; 9] = p.try_into().unwrap();
            let s2 = 2.0f32.sqrt();
            let s5 = 5.0f32.sqrt();
            let s7 = 7.0f32.sqrt();
            let s14 = 14.0f32.sqrt();
            let s35 = 35.0f32.sqrt();
            p[0] = add(mul(s[5], -(s14 / 4.0)), mul(s[7], s2 / 4.0));
            p[1] = add(mul(s[1], -0.75), mul(s[3], s7 / 4.0));
            p[2] = sub(mul(s[5], -(s2 / 4.0)), mul(s[7], s14 / 4.0));
            p[3] = add(mul(s[1], s7 / 4.0), mul(s[3], 0.75));
            p[4] = add(add(mul(s[4], 3.0 / 8.0), mul(s[6], s5 / 4.0)),
                       mul(s[8], s35 / 8.0));
            p[5] = add(mul(s[0], s14 / 4.0), mul(s[2], s2 / 4.0));
            p[6] = sub(add(mul(s[4], s5 / 4.0), mul(s[6], 0.5)),
                       mul(s[8], s7 / 4.0));
            p[7] = add(mul(s[0], -(s2 / 4.0)), mul(s[2], s14 / 4.0));
            p[8] = add(sub(mul(s[4], s35 / 8.0), mul(s[6], s7 / 4.0)),
                       mul(s[8], 0.125));
        }
    }
}

pub fn degree_for_dimension(num_coefficients: usize) -> usize {
    match num_coefficients { 0 => 0, 3 => 1, 8 => 2, 15 => 3, 24 => 4, _ => 0 }
}

/// SPZ stores RUB (right, up, back); Blender is RFU (right, forward, up).
/// Rotates positions, orientations and SH bands by +pi/2 about X.
pub fn convert_axis_to_blender(
    positions: &mut [[f32; 3]],
    rotations: &mut [[f32; 4]],
    sh_attrs: &mut [Vec<[f32; 3]>],
) {
    let sh_degrees = degree_for_dimension(sh_attrs.len());
    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    for i in 0..positions.len() {
        let p = positions[i];
        positions[i] = [p[0], -p[2], p[1]];
        let [w, x, y, z] = rotations[i];
        rotations[i] = [
            inv_sqrt2 * (w - x),
            inv_sqrt2 * (x + w),
            inv_sqrt2 * (y - z),
            inv_sqrt2 * (z + y),
        ];
        if sh_degrees == 0 { continue; }
        let mut sh_data: Vec<Float3> = sh_attrs.iter().map(|attr| attr[i]).collect();
        for band in 0..sh_degrees {
            let start = band * (band + 2);
            let len = 2 * (band + 1) + 1;
            rotate_band(band, &mut sh_data[start..start + len]);
        }
        for (attr, value) in sh_attrs.iter_mut().zip(sh_data) {
            attr[i] = value;
        }
    }
}

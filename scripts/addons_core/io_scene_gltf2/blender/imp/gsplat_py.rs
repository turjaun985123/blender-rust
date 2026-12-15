//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Gaussian-splat spherical-harmonics coefficient conversion, Y-up to Z-up.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/gsplat.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Coefficient batches are per-coefficient arrays (one entry per splat);
// the conversion is a fixed linear map applied elementwise, so it is
// modelled here on slices of equal length.
pub const SQRT3: f64 = 1.7320508075688772;
pub const SQRT6: f64 = 2.449489742783178;
pub const SQRT10: f64 = 3.1622776601683795;
pub const SQRT15: f64 = 3.872983346207417;

fn zip_map(inputs: &[&[f64]], coeffs: &[&[f64]]) -> Vec<Vec<f64>> {
    let n = inputs.first().map_or(0, |s| s.len());
    coeffs.iter().map(|row| {
        (0..n).map(|i| row.iter().zip(inputs).map(|(c, s)| c * s[i]).sum()).collect()
    }).collect()
}

/// Degree 1: (c0, c1, c2) -> (c1, -c0, c2).
pub fn convert_sh_d1_batch(c0: &[f64], c1: &[f64], c2: &[f64])
    -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let out = zip_map(&[c0, c1, c2], &[&[0.0, 1.0, 0.0], &[-1.0, 0.0, 0.0], &[0.0, 0.0, 1.0]]);
    (out[0].clone(), out[1].clone(), out[2].clone())
}

/// Degree 2: five coefficients.
pub fn convert_sh_d2_batch(c: [&[f64]; 5]) -> [Vec<f64>; 5] {
    let h = SQRT3 / 2.0;
    let out = zip_map(&c, &[
        &[0.0, 0.0, 0.0, 1.0, 0.0],
        &[0.0, -1.0, 0.0, 0.0, 0.0],
        &[0.0, 0.0, -0.5, 0.0, -h],
        &[-1.0, 0.0, 0.0, 0.0, 0.0],
        &[0.0, 0.0, -h, 0.0, 0.5],
    ]);
    [out[0].clone(), out[1].clone(), out[2].clone(), out[3].clone(), out[4].clone()]
}

/// Degree 3: seven coefficients.
pub fn convert_sh_d3_batch(c: [&[f64]; 7]) -> [Vec<f64>; 7] {
    let (a, b, d) = (SQRT10 / 4.0, SQRT6 / 4.0, SQRT15 / 4.0);
    let z = [0.0; 7];
    let mut rows: Vec<[f64; 7]> = vec![z; 7];
    rows[0][3] = -a; rows[0][5] = b;
    rows[1][1] = -1.0;
    rows[2][3] = -b; rows[2][5] = -a;
    rows[3][2] = b;  rows[3][0] = a;
    rows[4][4] = -0.25; rows[4][6] = -d;
    rows[5][2] = a;  rows[5][0] = -b;
    rows[6][4] = -d; rows[6][6] = 0.25;
    let refs: Vec<&[f64]> = rows.iter().map(|r| &r[..]).collect();
    let out = zip_map(&c, &refs);
    [out[0].clone(), out[1].clone(), out[2].clone(), out[3].clone(),
     out[4].clone(), out[5].clone(), out[6].clone()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn d1_swaps_and_negates() {
        let (a, b, c) = convert_sh_d1_batch(&[1.0], &[2.0], &[3.0]);
        assert_eq!((a, b, c), (vec![2.0], vec![-1.0], vec![3.0]));
    }
    #[test]
    fn d2_is_orthogonal() {
        // Unit input on c2: output norm stays 1.
        let out = convert_sh_d2_batch([&[0.0], &[0.0], &[1.0], &[0.0], &[0.0]]);
        let norm: f64 = out.iter().map(|v| v[0] * v[0]).sum::<f64>().sqrt();
        assert!((norm - 1.0).abs() < 1e-12);
    }
    #[test]
    fn d3_is_orthogonal() {
        let out = convert_sh_d3_batch([&[0.0], &[0.0], &[0.0], &[1.0], &[0.0], &[0.0], &[0.0]]);
        let norm: f64 = out.iter().map(|v| v[0] * v[0]).sum::<f64>().sqrt();
        assert!((norm - 1.0).abs() < 1e-12);
    }
}

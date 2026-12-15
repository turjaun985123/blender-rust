//! Fisheye lens-polynomial generators (reference utilities).
//! Least-squares fitting replaces NumPy `polyfit`/`lstsq`.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/camera.py";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

/// Fit to match the default projective camera: focal length 50,
/// sensor width 36. Coefficients are constant term first.
pub const DEFAULT_FISHEYE_POLYNOMIAL: [f64; 5] = [
    -1.1735143712967577e-05,
    -0.019988736953434998,
    -3.3525322965709175e-06,
    3.099275275886036e-06,
    -2.6064646454854524e-08,
];

/// Radial distances over a 100x100 sensor grid, centred at the origin.
/// `sensor_height` defaults to a 16:9 aspect from the width.
pub fn create_grid(sensor_height: Option<f64>, sensor_width: f64) -> Vec<f64> {
    let height = sensor_height.unwrap_or(sensor_width / (16.0 / 9.0));
    let mut rr = Vec::with_capacity(100 * 100);
    for j in 0..100 {
        let vv = (j as f64 / 99.0 - 0.5) * height;
        for i in 0..100 {
            let uu = (i as f64 / 99.0 - 0.5) * sensor_width;
            rr.push((uu * uu + vv * vv).sqrt());
        }
    }
    rr
}

/// Solve a small dense linear system by Gaussian elimination.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for col in 0..n {
        let pivot = (col..n).max_by(|&x, &y| {
            a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap()
        }).unwrap();
        a.swap(col, pivot); b.swap(col, pivot);
        let diag = a[col][col];
        for row in 0..n {
            if row != col && diag != 0.0 {
                let factor = a[row][col] / diag;
                for k in col..n { a[row][k] -= factor * a[col][k]; }
                b[row] -= factor * b[col];
            }
        }
    }
    (0..n).map(|i| if a[i][i] != 0.0 { b[i] / a[i][i] } else { 0.0 }).collect()
}

/// Least-squares fit of `y ~= sum_k c[k] * basis[k](x)`.
fn lstsq(xs: &[f64], ys: &[f64], basis: &[fn(f64) -> f64]) -> Vec<f64> {
    let n = basis.len();
    let mut ata = vec![vec![0.0; n]; n];
    let mut atb = vec![0.0; n];
    for (x, y) in xs.iter().zip(ys) {
        let row: Vec<f64> = basis.iter().map(|f| f(*x)).collect();
        for i in 0..n {
            atb[i] += row[i] * y;
            for j in 0..n { ata[i][j] += row[i] * row[j]; }
        }
    }
    solve(ata, atb)
}

/// Degree-4 polynomial fit, constant term first (NumPy returns the
/// reverse order; the original reverses it back).
fn polyfit4(xs: &[f64], ys: &[f64]) -> [f64; 5] {
    let basis: [fn(f64) -> f64; 5] = [|_| 1.0, |x| x, |x| x * x,
        |x| x * x * x, |x| x * x * x * x];
    let c = lstsq(xs, ys, &basis);
    [c[0], c[1], c[2], c[3], c[4]]
}

pub fn fisheye_lens_polynomial_from_projective(
    focal_length: f64, sensor_width: f64, sensor_height: Option<f64>,
) -> [f64; 5] {
    let rr = create_grid(sensor_height, sensor_width);
    let ys: Vec<f64> = rr.iter().map(|r| -(r / focal_length).atan()).collect();
    polyfit4(&rr, &ys)
}

pub fn fisheye_lens_polynomial_from_projective_fov(
    fov: f64, sensor_width: f64, sensor_height: Option<f64>,
) -> [f64; 5] {
    let f = sensor_width / 2.0 / (fov / 2.0).tan();
    fisheye_lens_polynomial_from_projective(f, sensor_width, sensor_height)
}

pub fn fisheye_lens_polynomial_from_equisolid(
    lens: f64, sensor_width: f64, sensor_height: Option<f64>,
) -> [f64; 5] {
    let rr = create_grid(sensor_height, sensor_width);
    let ys: Vec<f64> = rr.iter()
        .map(|r| -2.0 * (r / (2.0 * lens)).clamp(-1.0, 1.0).asin()).collect();
    let basis: [fn(f64) -> f64; 4] = [|x| x, |x| x * x, |x| x * x * x,
        |x| x * x * x * x];
    let c = lstsq(&rr, &ys, &basis);
    [0.0, c[0], c[1], c[2], c[3]]
}

pub fn fisheye_lens_polynomial_from_equidistant(
    fov_degrees: f64, sensor_width: f64, _sensor_height: Option<f64>,
) -> [f64; 5] {
    [0.0, -fov_degrees.to_radians() / sensor_width, 0.0, 0.0, 0.0]
}

pub fn fisheye_lens_polynomial_from_distorted_projective_polynomial(
    k1: f64, k2: f64, k3: f64, focal_length: f64,
    sensor_width: f64, sensor_height: Option<f64>,
) -> [f64; 5] {
    let rr = create_grid(sensor_height, sensor_width);
    let ys: Vec<f64> = rr.iter().map(|r| {
        let r2 = (r / focal_length).powi(2);
        let coeff = 1.0 + k1 * r2 + k2 * r2 * r2 + k3 * r2 * r2 * r2;
        -(r / focal_length * coeff).atan()
    }).collect();
    polyfit4(&rr, &ys)
}

pub fn fisheye_lens_polynomial_from_distorted_projective_divisions(
    k1: f64, k2: f64, focal_length: f64,
    sensor_width: f64, sensor_height: Option<f64>,
) -> [f64; 5] {
    let rr = create_grid(sensor_height, sensor_width);
    let ys: Vec<f64> = rr.iter().map(|r| {
        let r2 = (r / focal_length).powi(2);
        let coeff = 1.0 + k1 * r2 + k2 * r2 * r2;
        -(r / focal_length / coeff).atan()
    }).collect();
    polyfit4(&rr, &ys)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_polynomial_reproduced() {
        let poly = fisheye_lens_polynomial_from_projective(50.0, 36.0, None);
        for (got, want) in poly.iter().zip(DEFAULT_FISHEYE_POLYNOMIAL) {
            assert!((got - want).abs() < 1e-6, "{got} vs {want}");
        }
    }
    #[test]
    fn equidistant_and_equisolid() {
        let poly = fisheye_lens_polynomial_from_equidistant(180.0, 36.0, None);
        assert!((poly[1] + std::f64::consts::PI / 36.0).abs() < 1e-12);
        let poly = fisheye_lens_polynomial_from_equisolid(10.5, 36.0, None);
        assert_eq!(poly[0], 0.0);
        assert!(poly[1] < 0.0);
    }
}

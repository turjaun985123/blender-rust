//! Rust equivalent of `mathutils_interpolate.cc` (`mathutils.interpolate`):
//! barycentric-style weights of a point over a polygon (`poly_3d_calc`).
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_interpolate.cc";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }

/// Weights for a point over a polygon, one per vertex, summing to 1.
///
/// Mirrors the upstream behaviour: exact barycentric weights for a
/// triangle, and mean-value coordinates (projected onto the polygon plane)
/// for larger polygons, which reproduce linear functions and stay smooth
/// for concave shapes. A point coinciding with a vertex gets weight 1
/// there; degenerate input falls back to equal weights.
pub fn interp_weights_poly_v3(verts: &[Vec3], pt: Vec3) -> Vec<f32> {
    let n = verts.len();
    match n {
        0 => Vec::new(),
        1 => vec![1.0],
        2 => {
            let ab = sub(verts[1], verts[0]);
            let denom = dot(ab, ab);
            if denom <= f32::EPSILON {
                return vec![0.5, 0.5];
            }
            let t = (dot(sub(pt, verts[0]), ab) / denom).clamp(0.0, 1.0);
            vec![1.0 - t, t]
        }
        3 => barycentric_tri(verts[0], verts[1], verts[2], pt),
        _ => mean_value_weights(verts, pt),
    }
}

fn barycentric_tri(a: Vec3, b: Vec3, c: Vec3, p: Vec3) -> Vec<f32> {
    let v0 = sub(b, a);
    let v1 = sub(c, a);
    let v2 = sub(p, a);
    let d00 = dot(v0, v0);
    let d01 = dot(v0, v1);
    let d11 = dot(v1, v1);
    let d20 = dot(v2, v0);
    let d21 = dot(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() <= f32::EPSILON {
        return vec![1.0 / 3.0; 3];
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    vec![1.0 - v - w, v, w]
}

fn mean_value_weights(verts: &[Vec3], pt: Vec3) -> Vec<f32> {
    let n = verts.len();
    // Polygon normal via Newell's method; build a 2D basis on its plane.
    let mut normal = [0.0f32; 3];
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let nl = len(normal);
    if nl <= f32::EPSILON {
        return vec![1.0 / n as f32; n];
    }
    let normal = [normal[0] / nl, normal[1] / nl, normal[2] / nl];
    let seed = if normal[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u_raw = cross(normal, seed);
    let ul = len(u_raw);
    let u = [u_raw[0] / ul, u_raw[1] / ul, u_raw[2] / ul];
    let v = cross(normal, u);

    // Project relative to the point: s_i = vertex i in point-centred 2D.
    let s: Vec<[f32; 2]> = verts
        .iter()
        .map(|&vert| {
            let d = sub(vert, pt);
            [dot(d, u), dot(d, v)]
        })
        .collect();
    for (i, si) in s.iter().enumerate() {
        if si[0] * si[0] + si[1] * si[1] < 1e-12 {
            let mut w = vec![0.0; n];
            w[i] = 1.0;
            return w;
        }
    }
    let mut weights = vec![0.0f32; n];
    for i in 0..n {
        let prev = s[(i + n - 1) % n];
        let cur = s[i];
        let next = s[(i + 1) % n];
        let tan_half = |a: [f32; 2], b: [f32; 2]| -> f32 {
            // tan(angle(a,b)/2) via sin/(1+cos)
            let la = (a[0] * a[0] + a[1] * a[1]).sqrt();
            let lb = (b[0] * b[0] + b[1] * b[1]).sqrt();
            let cos = ((a[0] * b[0] + a[1] * b[1]) / (la * lb)).clamp(-1.0, 1.0);
            let sin = (a[0] * b[1] - a[1] * b[0]).abs() / (la * lb);
            if 1.0 + cos < 1e-9 { 0.0 } else { sin / (1.0 + cos) }
        };
        let dist = (cur[0] * cur[0] + cur[1] * cur[1]).sqrt();
        weights[i] = (tan_half(prev, cur) + tan_half(cur, next)) / dist;
    }
    let sum: f32 = weights.iter().sum();
    if sum.abs() <= f32::EPSILON {
        return vec![1.0 / n as f32; n];
    }
    for w in &mut weights {
        *w /= sum;
    }
    weights
}

/// `poly_3d_calc(veclist, pt)`: point may be 2D (z treated as 0) or 3D.
pub fn poly_3d_calc(veclist: &[Vec3], pt: &[f32]) -> Result<Vec<f32>, String> {
    if !(2..=3).contains(&pt.len()) {
        return Err("pt must be a 2-3 dimensional vector".to_string());
    }
    let p = [pt[0], pt[1], if pt.len() == 3 { pt[2] } else { 0.0 }];
    Ok(interp_weights_poly_v3(veclist, p))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub doc: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_interpolate() -> ModuleDef {
    ModuleDef {
        name: "mathutils.interpolate",
        doc: "The Blender interpolate module.",
        methods: &["poly_3d_calc"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangle_centroid() {
        let w = poly_3d_calc(
            &[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0]],
            &[1.0, 1.0],
        )
        .unwrap();
        for x in &w {
            assert!((x - 1.0 / 3.0).abs() < 1e-6);
        }
    }
    #[test]
    fn quad_center_and_corner() {
        let quad = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
        let w = poly_3d_calc(&quad, &[0.5, 0.5, 0.0]).unwrap();
        for x in &w {
            assert!((x - 0.25).abs() < 1e-5);
        }
        let w = poly_3d_calc(&quad, &[0.0, 0.0, 0.0]).unwrap();
        assert!((w[0] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn empty_and_bad_point() {
        assert!(poly_3d_calc(&[], &[0.0, 0.0]).unwrap().is_empty());
        assert!(poly_3d_calc(&[[0.0; 3]], &[0.0]).is_err());
    }
}

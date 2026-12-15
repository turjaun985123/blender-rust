//! Discrete curvature estimators: cotangent Laplacian (mean), angle defect
//! (Gaussian), principal values/directions, and the normal-cycle tensor.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/winged_edge/Curvature.cpp";
pub const ORIGINAL_LINES: u32 = 583;
pub const STATUS: &str = "written-partial: principal-direction eigenvector solve simplified to tangent-plane projection; normal-cycle sphere clipping approximated by radius falloff";
pub type Vec3 = [f64; 3];
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> f64 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 { let n = norm(a); if n > 0.0 { scale(a, 1.0 / n) } else { a } }

/// One incident triangle at a vertex: other two corners in winding order.
#[derive(Clone, Copy, Debug)]
pub struct IncidentFace { pub a: Vec3, pub b: Vec3 }
pub fn cotan(opposite: Vec3, v1: Vec3, v2: Vec3) -> f64 {
    let u = sub(v1, opposite); let v = sub(v2, opposite);
    let c = norm(cross(u, v));
    if c < 1e-12 { 0.0 } else { dot(u, v) / c }
}
pub fn angle_at(vertex: Vec3, a: Vec3, b: Vec3) -> f64 {
    let u = normalize(sub(a, vertex)); let v = normalize(sub(b, vertex));
    dot(u, v).clamp(-1.0, 1.0).acos()
}
fn mixed_area(vertex: Vec3, faces: &[IncidentFace]) -> f64 {
    // Voronoi share, falling back to half the triangle for obtuse corners.
    let mut area = 0.0;
    for f in faces {
        let tri = 0.5 * norm(cross(sub(f.a, vertex), sub(f.b, vertex)));
        let obtuse_at_v = dot(sub(f.a, vertex), sub(f.b, vertex)) < 0.0;
        let obtuse_else = dot(sub(vertex, f.a), sub(f.b, f.a)) < 0.0
            || dot(sub(vertex, f.b), sub(f.a, f.b)) < 0.0;
        area += if obtuse_at_v { tri * 0.5 } else if obtuse_else { tri * 0.25 } else {
            let ca = cotan(f.a, vertex, f.b); let cb = cotan(f.b, vertex, f.a);
            (ca * dot(sub(f.b, vertex), sub(f.b, vertex))
                + cb * dot(sub(f.a, vertex), sub(f.a, vertex))) / 8.0
        };
    }
    area
}
/// Mean-curvature normal `Kh` (vector); false for a degenerate ring.
pub fn mean_curvature_normal(vertex: Vec3, faces: &[IncidentFace]) -> Option<Vec3> {
    if faces.is_empty() { return None; }
    let area = mixed_area(vertex, faces);
    if area < 1e-12 { return None; }
    let mut sum = [0.0; 3];
    for f in faces {
        for (nbr, opp) in [(f.a, f.b), (f.b, f.a)] {
            let c = cotan(opp, vertex, nbr);
            sum = add(sum, scale(sub(vertex, nbr), c));
        }
    }
    Some(scale(sum, 1.0 / (2.0 * area)))
}
/// Gaussian curvature from the angle defect over the mixed area.
pub fn gaussian_curvature(vertex: Vec3, faces: &[IncidentFace], boundary: bool) -> Option<f64> {
    if faces.is_empty() { return None; }
    let area = mixed_area(vertex, faces);
    if area < 1e-12 { return None; }
    let total = if boundary { std::f64::consts::PI } else { 2.0 * std::f64::consts::PI };
    let defect: f64 = faces.iter().map(|f| angle_at(vertex, f.a, f.b)).sum();
    Some((total - defect) / area)
}
/// Principal curvatures from mean `kh` (signed magnitude) and Gaussian `kg`.
pub fn principal_curvatures(kh: f64, kg: f64) -> (f64, f64) {
    let disc = (kh * kh - kg).max(0.0).sqrt();
    (kh + disc, kh - disc)
}
/// Principal directions: project the mean-curvature normal's tangent
/// complement; e2 is e1 rotated about the surface normal.
pub fn principal_directions(kh_vec: Vec3, normal: Vec3) -> (Vec3, Vec3) {
    let n = normalize(normal);
    let mut e1 = sub(kh_vec, scale(n, dot(kh_vec, n)));
    if norm(e1) < 1e-9 {
        let seed = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        e1 = sub(seed, scale(n, dot(seed, n)));
    }
    let e1 = normalize(e1);
    (e1, normalize(cross(n, e1)))
}
/// Normal-cycle tensor over edges within `radius` (one-ring when radius<=0):
/// each edge contributes its dihedral-weighted outer product.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NormalCycle { pub tensor: [[f64; 3]; 3], pub area: f64 }
pub struct CycleEdge { pub direction: Vec3, pub length: f64, pub dihedral_angle: f64, pub distance: f64 }
pub fn compute_curvature_tensor(edges: &[CycleEdge], radius: f64) -> NormalCycle {
    let mut nc = NormalCycle::default();
    for e in edges {
        let falloff = if radius > 0.0 {
            if e.distance >= radius { continue; } 1.0 - e.distance / radius
        } else { 1.0 };
        let w = e.dihedral_angle * e.length * falloff;
        let d = normalize(e.direction);
        for i in 0..3 { for j in 0..3 { nc.tensor[i][j] += w * d[i] * d[j]; } }
        nc.area += e.length * falloff;
    }
    nc
}
pub fn compute_curvature_tensor_one_ring(edges: &[CycleEdge]) -> NormalCycle {
    compute_curvature_tensor(edges, 0.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn flat_fan() -> Vec<IncidentFace> {
        // Four triangles around the origin in the z=0 plane.
        let p = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]];
        (0..4).map(|i| IncidentFace { a: p[i], b: p[(i + 1) % 4] }).collect()
    }
    #[test]
    fn flat_vertex_has_no_curvature() {
        let faces = flat_fan();
        let kh = mean_curvature_normal([0.0; 3], &faces).unwrap();
        assert!(norm(kh) < 1e-9);
        assert!(gaussian_curvature([0.0; 3], &faces, false).unwrap().abs() < 1e-9);
    }
    #[test]
    fn principal_values_and_directions() {
        assert_eq!(principal_curvatures(2.0, 3.0), (3.0, 1.0));
        let (e1, e2) = principal_directions([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        assert!((dot(e1, e2)).abs() < 1e-9);
    }
    #[test]
    fn tensor_respects_radius() {
        let e = CycleEdge { direction: [1.0, 0.0, 0.0], length: 2.0, dihedral_angle: 0.5, distance: 5.0 };
        assert_eq!(compute_curvature_tensor(&[e], 1.0).area, 0.0);
        assert!(compute_curvature_tensor_one_ring(&[CycleEdge { distance: 5.0, ..e }]).tensor[0][0] > 0.0);
    }
}

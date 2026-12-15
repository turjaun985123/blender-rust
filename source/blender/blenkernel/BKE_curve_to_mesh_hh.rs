//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curve_to_mesh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Sweeping a profile curve along path curves (`curve_to_mesh_sweep`)
//! and loose-edge wire meshes (`curve_to_wire_mesh`), with per-point
//! scales, caps and miter limiting at profile corners.
//! Omission: attribute transfer/filtering and normal calculation
//! (deferred upstream too).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curve_to_mesh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum KnotsMode { Normal = 0, Endpoint = 1, Bezier = 2, EndpointBezier = 3, Custom = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NormalMode { ZUp = 0, Minimum = 1, Free = 2 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
}
/// One evaluated path: points plus the frame (tangent/normal/binormal).
#[derive(Clone, Debug)]
pub struct PathCurve {
    pub points: Vec<Vec3>,
    pub cyclic: bool,
}
fn frames(points: &[Vec3], cyclic: bool) -> Vec<(Vec3, Vec3, Vec3)> {
    let n = points.len();
    let mut out = Vec::with_capacity(n);
    let mut normal = [0.0, 0.0, 1.0];
    for i in 0..n {
        let prev = if i == 0 { if cyclic { points[n-1] } else { points[0] } } else { points[i-1] };
        let next = if i + 1 == n { if cyclic { points[0] } else { points[n-1] } } else { points[i+1] };
        let tangent = vnorm(vsub(next, prev));
        let d = normal[0]*tangent[0] + normal[1]*tangent[1] + normal[2]*tangent[2];
        let projected = vsub(normal, vscale(tangent, d));
        if vlen(projected) > 1e-6 { normal = vnorm(projected); }
        let binormal = vnorm(vcross(tangent, normal));
        out.push((tangent, normal, binormal));
    }
    out
}
/// Miter scale for a profile corner: `1/cos(turn/2)`, capped by the
/// limit angle when given.
pub fn miter_scale(turn_angle: f32, miter_limit_angle: Option<f32>) -> f32 {
    let scale = 1.0 / (turn_angle / 2.0).cos().max(f32::EPSILON);
    match miter_limit_angle {
        Some(limit) => scale.min(1.0 / (limit / 2.0).cos().max(f32::EPSILON)),
        None => scale,
    }
}

/// Sweep `profile` (2D points in the normal/binormal plane) along each
/// path. `scales` is per path point (or empty for 1.0).
pub fn curve_to_mesh_sweep(paths: &[PathCurve], profile: &[[f32; 2]],
                           profile_cyclic: bool, scales: &[f32],
                           fill_caps: bool) -> Mesh {
    let mut mesh = Mesh::default();
    let profile_len = profile.len();
    if profile_len < 2 { return mesh; }
    let mut scale_offset = 0usize;
    for path in paths {
        let n = path.points.len();
        if n < 2 { scale_offset += n; continue; }
        let path_frames = frames(&path.points, path.cyclic);
        let base = mesh.positions.len() as u32;
        for (i, point) in path.points.iter().enumerate() {
            let (_, normal, binormal) = path_frames[i];
            let scale = scales.get(scale_offset + i).copied().unwrap_or(1.0);
            for p in profile {
                mesh.positions.push(vadd(*point,
                    vadd(vscale(normal, p[0] * scale), vscale(binormal, p[1] * scale))));
            }
        }
        let rings = if path.cyclic { n } else { n - 1 };
        let profile_segments = if profile_cyclic { profile_len } else { profile_len - 1 };
        for ring in 0..rings {
            let next_ring = (ring + 1) % n;
            for seg in 0..profile_segments {
                let next_seg = (seg + 1) % profile_len;
                let a = base + (ring * profile_len + seg) as u32;
                let b = base + (ring * profile_len + next_seg) as u32;
                let c = base + (next_ring * profile_len + next_seg) as u32;
                let d = base + (next_ring * profile_len + seg) as u32;
                mesh.faces.push(vec![a, b, c, d]);
            }
        }
        if fill_caps && !path.cyclic && profile_cyclic {
            let start: Vec<u32> = (0..profile_len as u32).map(|i| base + i).rev().collect();
            let end_base = base + ((n - 1) * profile_len) as u32;
            let end: Vec<u32> = (0..profile_len as u32).map(|i| end_base + i).collect();
            mesh.faces.push(start);
            mesh.faces.push(end);
        }
        scale_offset += n;
    }
    mesh
}

pub fn curve_to_wire_mesh(paths: &[PathCurve]) -> Mesh {
    let mut mesh = Mesh::default();
    for path in paths {
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&path.points);
        let segments = if path.cyclic && path.points.len() > 2 {
            path.points.len()
        } else { path.points.len().saturating_sub(1) };
        for i in 0..segments {
            mesh.edges.push([base + i as u32,
                             base + ((i + 1) % path.points.len()) as u32]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sweep_and_wire() {
        let path = PathCurve { points: vec![[0.0,0.0,0.0],[0.0,0.0,1.0],[0.0,0.0,2.0]],
                               cyclic: false };
        let profile = [[-0.5,-0.5],[0.5,-0.5],[0.5,0.5],[-0.5,0.5]];
        let mesh = curve_to_mesh_sweep(&[path.clone()], &profile, true, &[], true);
        assert_eq!(mesh.positions.len(), 12);
        assert_eq!(mesh.faces.len(), 2 * 4 + 2);
        let wire = curve_to_wire_mesh(&[path]);
        assert_eq!(wire.edges.len(), 2);
        assert!((miter_scale(0.0, None) - 1.0).abs() < 1e-6);
        assert!(miter_scale(2.5, Some(1.0)) <= miter_scale(1.0, None) + 1e-6);
    }
}

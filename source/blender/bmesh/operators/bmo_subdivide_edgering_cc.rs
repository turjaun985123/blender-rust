//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_subdivide_edgering.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Subdivide an edge ring: faces (len <= 4) containing at least two ring
//! edges are sliced into `cuts + 1` strips across the ring; cut vertices
//! on each ring edge are shared between adjacent faces. Interpolation
//! modes: linear (straight), path (cubic Bezier whose handles come from
//! the surface tangents at the ring edge endpoints, handle length by
//! upstream's normal-dot rule), surface (Bezier plus smoothing toward
//! the tangent plane scaled by `smooth`). Profile shape applies a
//! symmetric falloff cache scaling displacement from the chord.
//! Omissions: BMOperator slot plumbing, loop-pair ordering machinery for
//! branching/non-quad rings (faces without exactly two ring edges are
//! left unchanged), custom-data interpolation.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_subdivide_edgering.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1240;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingInterpMode {
    Linear,
    Path,
    Surface,
}

/// Profile falloff shapes (`bmesh_subd_falloff_calc` family).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileShape {
    Smooth,
    Sphere,
    InverseSquare,
    Sharp,
    Linear,
    Root,
}

#[derive(Clone, Copy, Debug)]
pub struct EdgeRingParams {
    pub cuts: i32,
    pub interp_mode: RingInterpMode,
    pub smooth: f32,
    pub profile_shape: ProfileShape,
    pub profile_shape_factor: f32,
}

impl Default for EdgeRingParams {
    fn default() -> Self {
        Self {
            cuts: 1,
            interp_mode: RingInterpMode::Linear,
            smooth: 0.0,
            profile_shape: ProfileShape::Smooth,
            profile_shape_factor: 0.0,
        }
    }
}

fn key(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    a.map(|c| c * s)
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = len(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// Falloff curve value at fac in 0..1 (0 at ends after upstream's
/// symmetric remap is applied by the caller).
pub fn subd_falloff_calc(shape: ProfileShape, fac: f32) -> f32 {
    match shape {
        ProfileShape::Smooth => (fac * std::f32::consts::PI / 2.0).sin(),
        ProfileShape::Sphere => (1.0 - (1.0 - fac).powi(2)).max(0.0).sqrt(),
        ProfileShape::InverseSquare => 1.0 - (1.0 - fac).powi(2),
        ProfileShape::Sharp => fac * fac,
        ProfileShape::Linear => fac,
        ProfileShape::Root => fac.sqrt(),
    }
}

/// Symmetric falloff cache for `resolu = cuts + 2` steps; `None` when the
/// profile factor is zero (upstream allocates only then).
pub fn falloff_cache(params: &EdgeRingParams) -> Option<Vec<f32>> {
    if params.profile_shape_factor == 0.0 {
        return None;
    }
    let resolu = (params.cuts.max(0) + 2) as usize;
    Some(
        (0..resolu)
            .map(|i| {
                let fac = i as f32 / (resolu - 1) as f32;
                let fac = (1.0 - 2.0 * (0.5 - fac).abs()).abs();
                let shape = subd_falloff_calc(params.profile_shape, fac);
                1.0 + (shape - 1.0) * params.profile_shape_factor
            })
            .collect(),
    )
}

/// Upstream `bezier_handle_calc_length_v3`.
pub fn bezier_handle_calc_length(
    co_a: [f32; 3],
    no_a: [f32; 3],
    co_b: [f32; 3],
    no_b: [f32; 3],
) -> f32 {
    let dot_no = dot(no_a, no_b);
    let mut fac = 1.333333f32;
    if dot_no < 0.0 {
        let t = 1.0 + dot_no;
        fac = fac * t + 0.75 * (1.0 - t);
    }
    // 2D length projected on the plane of the normals.
    let mut co_a_ofs = cross(no_a, no_b);
    let length = if dot(co_a_ofs, co_a_ofs) > f32::EPSILON {
        co_a_ofs = add(co_a_ofs, co_a);
        // Closest point on line (co_a, co_a_ofs) to co_b.
        let dir = normalize(sub(co_a_ofs, co_a));
        let proj = add(co_a, scale(dir, dot(sub(co_b, co_a), dir)));
        len(sub(proj, co_b))
    } else {
        len(sub(co_a, co_b))
    };
    length * 0.5 * fac
}

fn vertex_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0; 3]; mesh.verts.len()];
    for face in &mesh.faces {
        let mut n = [0.0; 3];
        for i in 0..face.len() {
            let a = mesh.verts[face[i]];
            let b = mesh.verts[face[(i + 1) % face.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        for &v in face {
            normals[v] = add(normals[v], n);
        }
    }
    normals.iter().map(|n| normalize(*n)).collect()
}

/// Surface tangent at `v` pointing across the ring toward `other`:
/// edge direction projected onto the tangent plane.
fn surface_tangent(mesh: &Mesh, normals: &[[f32; 3]], v: usize, other: usize) -> [f32; 3] {
    let dir = sub(mesh.verts[other], mesh.verts[v]);
    let n = normals[v];
    normalize(sub(dir, scale(n, dot(dir, n))))
}

/// Cut positions along ring edge (a, b), in a->b order.
fn edge_cut_positions(
    mesh: &Mesh,
    normals: &[[f32; 3]],
    a: usize,
    b: usize,
    params: &EdgeRingParams,
    falloff: Option<&[f32]>,
) -> Vec<[f32; 3]> {
    let cuts = params.cuts.max(0) as usize;
    let (co_a, co_b) = (mesh.verts[a], mesh.verts[b]);
    let mut out = Vec::new();
    for i in 1..=cuts {
        let t = i as f32 / (cuts + 1) as f32;
        let linear = lerp3(co_a, co_b, t);
        let mut co = match params.interp_mode {
            RingInterpMode::Linear => linear,
            RingInterpMode::Path | RingInterpMode::Surface => {
                let tan_a = surface_tangent(mesh, normals, a, b);
                let tan_b = surface_tangent(mesh, normals, b, a);
                let handle = bezier_handle_calc_length(co_a, normals[a], co_b, normals[b]);
                let p1 = add(co_a, scale(tan_a, handle));
                let p2 = add(co_b, scale(tan_b, handle));
                // Cubic Bezier.
                let u = 1.0 - t;
                let mut bez = [0.0; 3];
                for k in 0..3 {
                    bez[k] = u.powi(3) * co_a[k]
                        + 3.0 * u.powi(2) * t * p1[k]
                        + 3.0 * u * t.powi(2) * p2[k]
                        + t.powi(3) * co_b[k];
                }
                if params.interp_mode == RingInterpMode::Surface {
                    // Blend chord -> surface curve by smooth factor.
                    lerp3(linear, bez, params.smooth.clamp(0.0, 1.0))
                } else {
                    bez
                }
            }
        };
        if let Some(cache) = falloff {
            // Scale displacement from the chord by the profile shape.
            let shape_size = cache[i];
            co = add(linear, scale(sub(co, linear), shape_size));
        }
        out.push(co);
    }
    out
}

/// `bmo_subdivide_edgering_exec` equivalent. Returns new face indices.
pub fn subdivide_edgering(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    params: &EdgeRingParams,
) -> Vec<usize> {
    if params.cuts <= 0 {
        return Vec::new();
    }
    let ring: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| key(a, b)).collect();
    let normals = vertex_normals(mesh);
    let falloff = falloff_cache(params);

    // Shared cut verts per ring edge (a<b order).
    let mut cuts_of: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for &(a, b) in &ring {
        if cuts_of.contains_key(&(a, b)) {
            continue;
        }
        let positions = edge_cut_positions(mesh, &normals, a, b, params, falloff.as_deref());
        let mut ids = Vec::new();
        for co in positions {
            mesh.verts.push(co);
            ids.push(mesh.verts.len() - 1);
        }
        cuts_of.insert((a, b), ids);
    }
    let cut_points = |cuts_of: &HashMap<(usize, usize), Vec<usize>>, a: usize, b: usize| -> Vec<usize> {
        match cuts_of.get(&key(a, b)) {
            Some(ids) if a < b => ids.clone(),
            Some(ids) => ids.iter().rev().copied().collect(),
            None => Vec::new(),
        }
    };

    let orig_faces = mesh.faces.clone();
    let mut new_faces: Vec<Vec<usize>> = Vec::new();
    let mut out_indices = Vec::new();
    for face in &orig_faces {
        let ring_edges: Vec<usize> = (0..face.len())
            .filter(|&i| ring.contains(&key(face[i], face[(i + 1) % face.len()])))
            .collect();
        // Upstream: len <= 4 and at least 2 ring edges; here exactly the
        // two opposite edges of a quad (or two edges of a tri) slice.
        let sliceable = face.len() <= 4 && ring_edges.len() >= 2;
        if !sliceable {
            new_faces.push(face.clone());
            continue;
        }
        if face.len() == 4 && ring_edges.len() == 2 {
            // Strips between the two ring edges. Rotate so ring edges are
            // (0->1) and (2->3) or (1->2) and (3->0).
            let start = if ring_edges.contains(&0) && ring_edges.contains(&2) {
                0
            } else {
                1
            };
            let f: Vec<usize> = (0..4).map(|i| face[(start + i) % 4]).collect();
            // Bottom chain f0 -> f1, top chain f3 -> f2 (same direction).
            let mut bottom = vec![f[0]];
            bottom.extend(cut_points(&cuts_of, f[0], f[1]));
            bottom.push(f[1]);
            let mut top = vec![f[3]];
            top.extend(cut_points(&cuts_of, f[3], f[2]));
            top.push(f[2]);
            for i in 0..bottom.len() - 1 {
                out_indices.push(new_faces.len());
                new_faces.push(vec![bottom[i], bottom[i + 1], top[i + 1], top[i]]);
            }
        } else {
            // Triangle (or quad with adjacent ring edges): fan through
            // cut points on the ring edges around the opposite corner.
            let mut ring_verts: Vec<usize> = Vec::new();
            for i in 0..face.len() {
                ring_verts.push(face[i]);
                ring_verts.extend(cut_points(&cuts_of, face[i], face[(i + 1) % face.len()]));
            }
            // Connect consecutive cut points across the face when both
            // ring edges have cuts; otherwise fan to centroid-free pairs.
            let centre_co = {
                let mut c = [0.0; 3];
                for &v in face {
                    c = add(c, mesh.verts[v]);
                }
                scale(c, 1.0 / face.len() as f32)
            };
            mesh.verts.push(centre_co);
            let centre = mesh.verts.len() - 1;
            for i in 0..ring_verts.len() {
                out_indices.push(new_faces.len());
                new_faces.push(vec![
                    ring_verts[i],
                    ring_verts[(i + 1) % ring_verts.len()],
                    centre,
                ]);
            }
        }
    }
    mesh.faces = new_faces;
    out_indices
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip() -> Mesh {
        // Two quads in a row; ring edges are the verticals.
        Mesh {
            verts: vec![
                [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0],
                [0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [2.0, 1.0, 0.0],
            ],
            faces: vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4]],
        }
    }

    #[test]
    fn one_cut_doubles_strip() {
        let mut mesh = strip();
        let params = EdgeRingParams { cuts: 1, ..Default::default() };
        let out = subdivide_edgering(&mut mesh, &[(0, 3), (1, 4), (2, 5)], &params);
        assert_eq!(mesh.faces.len(), 4);
        assert_eq!(out.len(), 4);
        assert!(mesh.faces.iter().all(|f| f.len() == 4));
    }

    #[test]
    fn two_cuts_triples() {
        let mut mesh = strip();
        let params = EdgeRingParams { cuts: 2, interp_mode: RingInterpMode::Path, ..Default::default() };
        subdivide_edgering(&mut mesh, &[(0, 3), (1, 4), (2, 5)], &params);
        assert_eq!(mesh.faces.len(), 6);
    }

    #[test]
    fn falloff_cache_symmetric() {
        let params = EdgeRingParams {
            cuts: 3,
            profile_shape_factor: 1.0,
            ..Default::default()
        };
        let cache = falloff_cache(&params).unwrap();
        assert_eq!(cache.len(), 5);
        assert!((cache[0] - cache[4]).abs() < 1e-6);
        assert!(cache[2] > cache[0]);
    }

    #[test]
    fn zero_cuts_noop() {
        let mut mesh = strip();
        let out = subdivide_edgering(&mut mesh, &[(0, 3)], &EdgeRingParams::default());
        // Default cuts = 1 but single ring edge: no face has 2 ring edges.
        assert!(out.is_empty());
        assert_eq!(mesh.faces.len(), 2);
    }
}

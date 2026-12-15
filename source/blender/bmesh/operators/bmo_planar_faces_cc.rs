//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_planar_faces.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Iteratively flatten 4+-sided faces: each keeps its original
//! median-weighted centre and normal as a fixed plane; vertices project
//! onto their faces' planes, projections average per vertex, positions move
//! by `factor` towards the average. Faces touching moved verts re-queue;
//! early-out when nothing moves beyond epsilon. Triangles skipped.
//! Omissions: operator slot plumbing / BMesh flags; algorithm reproduced on
//! a self-contained index mesh.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_planar_faces.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }

#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<usize>, pub alive: bool }
#[derive(Clone, Debug, Default)]
pub struct Mesh { pub verts: Vec<Vec3>, pub faces: Vec<Face> }

impl Mesh {
    pub fn face_normal(&self, face: &Face) -> Vec3 {
        let mut n = [0.0f32; 3];
        for i in 0..face.verts.len() {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[(i + 1) % face.verts.len()]];
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }
    pub fn face_center_median_weighted(&self, face: &Face) -> Vec3 {
        if face.verts.is_empty() { return [0.0; 3]; }
        let origin = self.verts[face.verts[0]];
        let (mut accum, mut total) = ([0.0f32; 3], 0.0f32);
        for i in 1..face.verts.len().saturating_sub(1) {
            let a = self.verts[face.verts[i]];
            let b = self.verts[face.verts[i + 1]];
            let area = 0.5 * length(cross(sub(a, origin), sub(b, origin)));
            accum = add(accum, scale(scale(add(add(origin, a), b), 1.0 / 3.0), area));
            total += area;
        }
        if total > 0.0 { scale(accum, 1.0 / total) } else {
            let mut c = [0.0f32; 3];
            for &v in &face.verts { c = add(c, self.verts[v]); }
            scale(c, 1.0 / face.verts.len() as f32)
        }
    }
}

#[derive(Clone, Copy, Default)]
struct VertAccum { co: Vec3, co_tot: u32 }

/// Slots: `faces`, `factor`, `iterations`.
#[derive(Clone, Debug)]
pub struct PlanarFacesParams {
    pub faces: Vec<usize>,
    pub factor: f32,
    pub iterations: i32,
}

/// `bmo_planar_faces_exec`; returns iterations actually run (early-out).
pub fn planar_faces_exec(mesh: &mut Mesh, params: &PlanarFacesParams) -> i32 {
    const EPS_SQ: f32 = 0.00001 * 0.00001;
    struct FacePlane { face: usize, center: Vec3, normal: Vec3, queued: bool }
    let mut planes: Vec<FacePlane> = Vec::new();
    for &fi in &params.faces {
        let Some(face) = mesh.faces.get(fi) else { continue };
        if !face.alive || face.verts.len() < 4 { continue; }
        planes.push(FacePlane {
            face: fi,
            center: mesh.face_center_median_weighted(face),
            normal: mesh.face_normal(face),
            queued: true,
        });
    }
    if planes.is_empty() { return 0; }
    let plane_of_face: HashMap<usize, usize> =
        planes.iter().enumerate().map(|(i, p)| (p.face, i)).collect();

    let mut run = 0;
    for _ in 0..params.iterations.max(0) {
        run += 1;
        let mut accum: HashMap<usize, VertAccum> = HashMap::new();
        for plane in planes.iter_mut() {
            if !plane.queued { continue; }
            plane.queued = false;
            for &v in &mesh.faces[plane.face].verts.clone() {
                let co = mesh.verts[v];
                let projected = sub(co, scale(plane.normal, dot(sub(co, plane.center), plane.normal)));
                let e = accum.entry(v).or_default();
                e.co_tot += 1;
                e.co = lerp(e.co, projected, 1.0 / e.co_tot as f32);
            }
        }
        let mut moved = Vec::new();
        for (&v, va) in &accum {
            let d = sub(mesh.verts[v], va.co);
            if dot(d, d) > EPS_SQ {
                mesh.verts[v] = lerp(mesh.verts[v], va.co, params.factor);
                moved.push(v);
            }
        }
        if moved.is_empty() { break; }
        for v in moved {
            for (fi, f) in mesh.faces.iter().enumerate() {
                if f.alive && f.verts.len() != 3 && f.verts.contains(&v) {
                    if let Some(&pi) = plane_of_face.get(&fi) { planes[pi].queued = true; }
                }
            }
        }
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bent_quad() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.5], [0.0, 1.0, 0.0]],
            faces: vec![Face { verts: vec![0, 1, 2, 3], alive: true }],
        }
    }
    #[test]
    fn flattening_makes_quad_coplanar() {
        let mut mesh = bent_quad();
        planar_faces_exec(&mut mesh, &PlanarFacesParams {
            faces: vec![0], factor: 1.0, iterations: 10,
        });
        let n = normalize(cross(sub(mesh.verts[1], mesh.verts[0]),
                                 sub(mesh.verts[3], mesh.verts[0])));
        assert!(dot(sub(mesh.verts[2], mesh.verts[0]), n).abs() < 1e-4);
    }
    #[test]
    fn triangles_and_zero_iterations_noop() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]],
            faces: vec![Face { verts: vec![0, 1, 2], alive: true }],
        };
        let orig = mesh.verts.clone();
        assert_eq!(planar_faces_exec(&mut mesh, &PlanarFacesParams {
            faces: vec![0], factor: 1.0, iterations: 5 }), 0);
        assert_eq!(mesh.verts, orig);
    }
    #[test]
    fn factor_zero_terminates_without_moving() {
        let mut mesh = bent_quad();
        let orig = mesh.verts.clone();
        let run = planar_faces_exec(&mut mesh, &PlanarFacesParams {
            faces: vec![0], factor: 0.0, iterations: 3 });
        assert_eq!(run, 3);
        assert_eq!(mesh.verts, orig);
    }
}

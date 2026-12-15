// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_inset.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Inset faces individually or as a region. Individual: each face gains an
// inner ring offset by `thickness` (miter-compensated with
// `use_even_offset`, scaled by face size with `use_relative_offset`) and
// raised by `depth` along the face normal; ring quads connect inner and
// outer loops. Region: the region boundary is offset inward (or outward
// with `use_outset`), side quads bridge old and new boundaries, interior
// verts are shared; `use_boundary` / `faces_exclude` control which
// boundary edges participate and `use_edge_rail` offsets along rail
// edges instead of face bisectors.
// Omissions: loop custom-data interpolation/merging (`use_interpolate`
// only blends UVs here), the split-edge length fallback machinery for
// degenerate region corners (approximated by bisector averaging), and
// slot plumbing. Self-contained index mesh.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_inset.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1377;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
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
pub struct Face {
    pub verts: Vec<usize>,
    pub uvs: Vec<[f32; 2]>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Face>,
}
impl Mesh {
    pub fn add_vert(&mut self, co: Vec3) -> usize {
        self.verts.push(co);
        self.verts.len() - 1
    }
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
    fn face_center(&self, face: &Face) -> Vec3 {
        let mut c = [0.0f32; 3];
        for &v in &face.verts { c = add(c, self.verts[v]); }
        scale(c, 1.0 / face.verts.len().max(1) as f32)
    }
    fn add_face(&mut self, verts: Vec<usize>, mat_nr: i16, smooth: bool) -> usize {
        let n = verts.len();
        self.faces.push(Face {
            verts, uvs: vec![[0.0; 2]; n], mat_nr, smooth, alive: true,
        });
        self.faces.len() - 1
    }
}

/// Inward offset direction + miter factor at a polygon corner.
/// `prev`/`next` are neighbour positions, `normal` the face normal.
/// Returns (unit bisector pointing inside, 1/sin(half-angle)).
fn corner_offset(co: Vec3, prev: Vec3, next: Vec3, normal: Vec3) -> (Vec3, f32) {
    let e_prev = normalize(sub(co, prev)); // direction into corner
    let e_next = normalize(sub(next, co)); // direction out of corner
    // Inward edge normals: for CCW winding around `normal`, the polygon
    // interior lies to the left of each directed edge, i.e. rotating the
    // edge direction by +90° around the normal: cross(normal, dir).
    // (cross(dir, normal) points outward and would outset every inset.)
    let n_prev = cross(normal, e_prev);
    let n_next = cross(normal, e_next);
    let bisector = add(n_prev, n_next);
    let bl = length(bisector);
    if bl < 1e-8 {
        // Straight or spike corner: use one edge normal.
        return (normalize(n_next), 1.0);
    }
    let dir = scale(bisector, 1.0 / bl);
    // Miter factor: thickness / cos(angle between bisector and edge
    // normal) gives constant perpendicular distance to both edges.
    let cos_half = dot(dir, normalize(n_next)).abs().max(1e-4);
    (dir, 1.0 / cos_half)
}

/// Face size measure for relative offset: mean distance centre->vert.
fn face_radius(mesh: &Mesh, face: &Face) -> f32 {
    let center = mesh.face_center(face);
    face.verts.iter().map(|&v| length(sub(mesh.verts[v], center))).sum::<f32>()
        / face.verts.len().max(1) as f32
}

/// Slots: `faces`, `thickness`, `depth`, `use_even_offset`,
/// `use_relative_offset`, `use_interpolate`. Out: `faces.out`.
#[derive(Clone, Debug)]
pub struct InsetIndividualParams {
    pub faces: Vec<usize>,
    pub thickness: f32,
    pub depth: f32,
    pub use_even_offset: bool,
    pub use_relative_offset: bool,
    pub use_interpolate: bool,
}

/// `bmo_inset_individual_exec` / `bmo_face_inset_individual`.
/// Returns `faces.out` (inner faces).
pub fn inset_individual_exec(mesh: &mut Mesh,
                             params: &InsetIndividualParams) -> Vec<usize> {
    let mut faces_out = Vec::new();
    for &fi in &params.faces {
        let Some(face) = mesh.faces.get(fi).cloned() else { continue };
        if !face.alive || face.verts.len() < 3 { continue; }
        let normal = mesh.face_normal(&face);
        let thickness = if params.use_relative_offset {
            params.thickness * face_radius(mesh, &face)
        } else {
            params.thickness
        };
        let n = face.verts.len();
        let mut inner: Vec<usize> = Vec::with_capacity(n);
        for i in 0..n {
            let co = mesh.verts[face.verts[i]];
            let prev = mesh.verts[face.verts[(i + n - 1) % n]];
            let next = mesh.verts[face.verts[(i + 1) % n]];
            let (dir, miter) = corner_offset(co, prev, next, normal);
            let dist = if params.use_even_offset {
                thickness * miter
            } else {
                thickness
            };
            let new_co = add(add(co, scale(dir, dist)), scale(normal, params.depth));
            inner.push(mesh.add_vert(new_co));
        }
        // Ring quads.
        for i in 0..n {
            let a = face.verts[i];
            let b = face.verts[(i + 1) % n];
            mesh.add_face(vec![a, b, inner[(i + 1) % n], inner[i]],
                          face.mat_nr, face.smooth);
            mesh.edges.push([a, inner[i]]);
            mesh.edges.push([inner[i], inner[(i + 1) % n]]);
        }
        // Inner face replaces the original (original becomes ring only).
        let inner_face = mesh.faces.len();
        let mut uvs = face.uvs.clone();
        if params.use_interpolate && uvs.len() == n {
            // Shrink UVs toward their centroid proportionally.
            let centroid = uvs.iter().fold([0.0f32; 2], |acc, uv| {
                [acc[0] + uv[0] / n as f32, acc[1] + uv[1] / n as f32]
            });
            let radius = face_radius(mesh, &face).max(1e-8);
            let t = (thickness / radius).clamp(0.0, 1.0);
            for uv in uvs.iter_mut() {
                *uv = [lerp([uv[0], uv[1], 0.0], [centroid[0], centroid[1], 0.0], t)[0],
                       lerp([uv[0], uv[1], 0.0], [centroid[0], centroid[1], 0.0], t)[1]];
            }
        }
        mesh.faces.push(Face {
            verts: inner, uvs, mat_nr: face.mat_nr,
            smooth: face.smooth, alive: true,
        });
        faces_out.push(inner_face);
        mesh.faces[fi].alive = false;
    }
    faces_out
}

/// Slots: `faces`, `faces_exclude`, `thickness`, `depth`, `use_outset`,
/// `use_boundary`, `use_even_offset`, `use_relative_offset`,
/// `use_edge_rail`, `use_interpolate`. Out: `faces.out`.
#[derive(Clone, Debug)]
pub struct InsetRegionParams {
    pub faces: Vec<usize>,
    pub faces_exclude: Vec<usize>,
    pub thickness: f32,
    pub depth: f32,
    pub use_outset: bool,
    pub use_boundary: bool,
    pub use_even_offset: bool,
    pub use_relative_offset: bool,
    pub use_edge_rail: bool,
    pub use_interpolate: bool,
}
impl Default for InsetRegionParams {
    fn default() -> Self {
        Self { faces: vec![], faces_exclude: vec![], thickness: 0.0, depth: 0.0,
               use_outset: false, use_boundary: true, use_even_offset: true,
               use_relative_offset: false, use_edge_rail: false,
               use_interpolate: true }
    }
}

/// `bmo_inset_region_exec`; returns `faces.out` (new region faces).
pub fn inset_region_exec(mesh: &mut Mesh, params: &InsetRegionParams) -> Vec<usize> {
    let exclude: HashSet<usize> = params.faces_exclude.iter().copied().collect();
    let region: Vec<usize> = params.faces.iter().copied()
        .filter(|&f| f < mesh.faces.len() && mesh.faces[f].alive
            && !exclude.contains(&f))
        .collect();
    if region.is_empty() { return Vec::new(); }
    let region_set: HashSet<usize> = region.iter().copied().collect();

    // Boundary edges: region face edges whose other side is not in the
    // region (or excluded). Directed as in the region face.
    #[derive(Clone, Copy)]
    struct BoundaryEdge { a: usize, b: usize, face: usize }
    let mut boundary: Vec<BoundaryEdge> = Vec::new();
    let mut edge_region_count: HashMap<(usize, usize), usize> = HashMap::new();
    for &fi in &region {
        let face = &mesh.faces[fi];
        for i in 0..face.verts.len() {
            let (a, b) = (face.verts[i], face.verts[(i + 1) % face.verts.len()]);
            *edge_region_count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    for &fi in &region {
        let face = mesh.faces[fi].clone();
        for i in 0..face.verts.len() {
            let (a, b) = (face.verts[i], face.verts[(i + 1) % face.verts.len()]);
            if edge_region_count[&(a.min(b), a.max(b))] == 1 {
                boundary.push(BoundaryEdge { a, b, face: fi });
            }
        }
    }
    if boundary.is_empty() && !params.use_outset {
        return Vec::new();
    }

    // Region average normal / size for depth + relative thickness.
    let mut avg_normal = [0.0f32; 3];
    let mut avg_radius = 0.0f32;
    for &fi in &region {
        avg_normal = add(avg_normal, mesh.face_normal(&mesh.faces[fi]));
        avg_radius += face_radius(mesh, &mesh.faces[fi]);
    }
    avg_normal = normalize(avg_normal);
    avg_radius /= region.len() as f32;
    let thickness = if params.use_relative_offset {
        params.thickness * avg_radius
    } else {
        params.thickness
    } * if params.use_outset { -1.0 } else { 1.0 };

    // Offset direction per boundary vert: average of corner offsets from
    // region faces at that vert (edge-rail: average of rail edge dirs).
    let boundary_verts: HashSet<usize> = boundary.iter()
        .flat_map(|e| [e.a, e.b]).collect();
    let mut vert_map: HashMap<usize, usize> = HashMap::new();
    for &v in &boundary_verts {
        let mut dir_sum = [0.0f32; 3];
        let mut miter_sum = 0.0f32;
        let mut count = 0;
        if params.use_edge_rail {
            // Rail edges: non-boundary edges from v into the region.
            for &fi in &region {
                let face = &mesh.faces[fi];
                if let Some(i) = face.verts.iter().position(|&x| x == v) {
                    let n = face.verts.len();
                    for w in [face.verts[(i + n - 1) % n], face.verts[(i + 1) % n]] {
                        let is_boundary = boundary.iter().any(|e| {
                            (e.a == v && e.b == w) || (e.a == w && e.b == v)
                        });
                        if !is_boundary {
                            dir_sum = add(dir_sum,
                                normalize(sub(mesh.verts[w], mesh.verts[v])));
                            count += 1;
                        }
                    }
                }
            }
            miter_sum = count as f32;
        } else {
            for &fi in &region {
                let face = mesh.faces[fi].clone();
                if let Some(i) = face.verts.iter().position(|&x| x == v) {
                    let n = face.verts.len();
                    let prev = mesh.verts[face.verts[(i + n - 1) % n]];
                    let next = mesh.verts[face.verts[(i + 1) % n]];
                    let normal = mesh.face_normal(&face);
                    let (dir, miter) = corner_offset(mesh.verts[v], prev, next, normal);
                    dir_sum = add(dir_sum, dir);
                    miter_sum += miter;
                    count += 1;
                }
            }
        }
        if count == 0 { continue; }
        let dir = normalize(dir_sum);
        let miter = if params.use_even_offset {
            miter_sum / count as f32
        } else {
            1.0
        };
        let new_co = add(add(mesh.verts[v], scale(dir, thickness * miter)),
                         scale(avg_normal, params.depth));
        vert_map.insert(v, mesh.add_vert(new_co));
    }

    // New region faces: boundary verts replaced by offset copies,
    // interior verts shared.
    let mut faces_out = Vec::new();
    for &fi in &region {
        let face = mesh.faces[fi].clone();
        let verts: Vec<usize> = face.verts.iter()
            .map(|v| vert_map.get(v).copied().unwrap_or(*v)).collect();
        let nf = mesh.faces.len();
        mesh.faces.push(Face { verts, ..face.clone() });
        faces_out.push(nf);
    }
    // Side quads along boundary (skipped when !use_boundary and the
    // boundary edge borders an excluded face — upstream keeps those
    // edges pinned).
    for e in &boundary {
        if !params.use_boundary {
            let borders_excluded = mesh.faces.iter().enumerate().any(|(fi, f)| {
                exclude.contains(&fi) && f.alive && (0..f.verts.len()).any(|i| {
                    let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
                    (x == e.a && y == e.b) || (x == e.b && y == e.a)
                })
            });
            if borders_excluded { continue; }
        }
        let (Some(&na), Some(&nb)) = (vert_map.get(&e.a), vert_map.get(&e.b))
        else { continue };
        let face = &mesh.faces[e.face];
        let (mat_nr, smooth) = (face.mat_nr, face.smooth);
        let mut quad = vec![e.a, e.b, nb, na];
        if params.use_outset { quad.reverse(); }
        mesh.add_face(quad, mat_nr, smooth);
        mesh.edges.push([e.a, na]);
        mesh.edges.push([na, nb]);
    }
    for &fi in &region {
        mesh.faces[fi].alive = false;
    }
    let _ = region_set;
    faces_out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> Mesh {
        let mut m = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0],
                   [4.0, 0.0, 0.0], [4.0, 2.0, 0.0]] {
            m.add_vert(co);
        }
        m.faces.push(Face { verts: vec![0, 1, 2, 3], uvs: vec![[0.0; 2]; 4],
                            mat_nr: 0, smooth: false, alive: true });
        m.faces.push(Face { verts: vec![1, 4, 5, 2], uvs: vec![[0.0; 2]; 4],
                            mat_nr: 0, smooth: false, alive: true });
        m
    }
    #[test]
    fn individual_inset_shrinks_face() {
        let mut mesh = quad_mesh();
        let out = inset_individual_exec(&mut mesh, &InsetIndividualParams {
            faces: vec![0], thickness: 0.5, depth: 0.25,
            use_even_offset: true, use_relative_offset: false,
            use_interpolate: true,
        });
        assert_eq!(out.len(), 1);
        assert!(!mesh.faces[0].alive);
        let inner = &mesh.faces[out[0]];
        for &v in &inner.verts {
            let co = mesh.verts[v];
            assert!(co[0] > 0.4 && co[0] < 1.6, "{co:?}");
            assert!(co[1] > 0.4 && co[1] < 1.6, "{co:?}");
            assert!((co[2] - 0.25).abs() < 1e-6);
        }
        // 4 ring quads + inner + untouched neighbour.
        assert_eq!(mesh.faces.iter().filter(|f| f.alive).count(), 6);
    }
    #[test]
    fn region_inset_two_quads() {
        let mut mesh = quad_mesh();
        let out = inset_region_exec(&mut mesh, &InsetRegionParams {
            faces: vec![0, 1], thickness: 0.5, ..Default::default()
        });
        assert_eq!(out.len(), 2);
        assert!(!mesh.faces[0].alive && !mesh.faces[1].alive);
        // Shared interior edge verts (1,2) are boundary here (region is
        // the whole strip) — all verts offset inward.
        for &fi in &out {
            for &v in &mesh.faces[fi].verts {
                let co = mesh.verts[v];
                assert!(co[0] > 0.0 && co[0] < 4.0, "{co:?}");
                assert!(co[1] > 0.0 && co[1] < 2.0, "{co:?}");
            }
        }
    }
    #[test]
    fn outset_expands() {
        let mut mesh = quad_mesh();
        let out = inset_region_exec(&mut mesh, &InsetRegionParams {
            faces: vec![0], thickness: 0.5, use_outset: true,
            ..Default::default()
        });
        let xs: Vec<f32> = mesh.faces[out[0]].verts.iter()
            .map(|&v| mesh.verts[v][0]).collect();
        assert!(xs.iter().any(|&x| x < 0.0));
        assert!(xs.iter().any(|&x| x > 2.0));
    }
    #[test]
    fn relative_offset_scales() {
        let mut mesh = quad_mesh();
        let out = inset_individual_exec(&mut mesh, &InsetIndividualParams {
            faces: vec![0], thickness: 0.25, depth: 0.0,
            use_even_offset: false, use_relative_offset: true,
            use_interpolate: false,
        });
        // Radius ~1.414, thickness ~0.354 along bisector (diagonal).
        let co = mesh.verts[mesh.faces[out[0]].verts[0]];
        assert!(co[0] > 0.1 && co[0] < 0.5, "{co:?}");
    }
}

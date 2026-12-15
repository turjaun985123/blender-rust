//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_hull.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Convex hull operator: hull triangles over the input verts become faces
//! (`geom.out`); input elements inside the hull are `geom_interior.out`,
//! input elements not used by the hull are `geom_unused.out`, and input
//! boundary edges spanning hull verts but absent from the hull are
//! `geom_holes.out`. With `use_existing_faces`, input faces matching a
//! hull triangle are reused instead of duplicated.
//! Omissions: upstream delegates hull construction to the Bullet physics
//! library; this port computes the hull itself (supporting-plane search
//! with coplanar-face merging — exact for the same convex hull, but
//! O(n^4) worst case and triangle orientation on coplanar faces may
//! differ from Bullet's). Custom-data copy and slot plumbing omitted.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_hull.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 606;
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

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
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

#[derive(Clone, Debug, Default)]
pub struct Geom {
    pub verts: Vec<usize>,
    pub edges: Vec<usize>,
    pub faces: Vec<usize>,
}

/// One hull triangle over input-vert indices (mesh vert indices).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HullTriangle(pub [usize; 3]);

/// Supporting-plane hull: a triple is a hull face when every other point
/// lies on one side of its plane. Coplanar triples are merged into one
/// polygon (fan-triangulated) so cube faces come out as quads' two tris
/// sharing the face plane, not four overlapping tris.
pub fn convex_hull_triangles(points: &[(usize, Vec3)]) -> Vec<HullTriangle> {
    let n = points.len();
    if n < 4 { return Vec::new(); }
    // Centroid for orientation.
    let mut centroid = [0.0f32; 3];
    for (_, p) in points { centroid = add(centroid, *p); }
    centroid = scale(centroid, 1.0 / n as f32);

    // Group supporting triples by plane (quantised normal + offset).
    #[derive(PartialEq, Eq, Hash)]
    struct PlaneKey([i64; 4]);
    let mut planes: HashMap<PlaneKey, (Vec3, f32, HashSet<usize>)> = HashMap::new();
    let eps = 1e-6;
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let (a, b, c) = (points[i].1, points[j].1, points[k].1);
                let normal_raw = cross(sub(b, a), sub(c, a));
                if length(normal_raw) < eps { continue; }
                let mut normal = normalize(normal_raw);
                // Orient outward (away from centroid).
                if dot(normal, sub(a, centroid)) < 0.0 {
                    normal = scale(normal, -1.0);
                }
                let offset = dot(normal, a);
                let supporting = points.iter().all(|(_, p)| {
                    dot(normal, *p) <= offset + 1e-5
                });
                if !supporting { continue; }
                let key = PlaneKey([
                    (normal[0] * 1e4).round() as i64,
                    (normal[1] * 1e4).round() as i64,
                    (normal[2] * 1e4).round() as i64,
                    (offset * 1e4).round() as i64,
                ]);
                let entry = planes.entry(key).or_insert((normal, offset, HashSet::new()));
                entry.2.insert(points[i].0);
                entry.2.insert(points[j].0);
                entry.2.insert(points[k].0);
            }
        }
    }

    let pos_of: HashMap<usize, Vec3> = points.iter().copied().collect();
    let mut triangles = Vec::new();
    for (_, (normal, _, verts)) in planes {
        let mut verts: Vec<usize> = verts.into_iter().collect();
        if verts.len() < 3 { continue; }
        // Order polygon around its centroid in the plane basis.
        let mut center = [0.0f32; 3];
        for &v in &verts { center = add(center, pos_of[&v]); }
        center = scale(center, 1.0 / verts.len() as f32);
        let helper = if normal[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let u = normalize(cross(normal, helper));
        let w = cross(normal, u);
        verts.sort_by(|&a, &b| {
            let pa = sub(pos_of[&a], center);
            let pb = sub(pos_of[&b], center);
            dot(pa, w).atan2(dot(pa, u))
                .partial_cmp(&dot(pb, w).atan2(dot(pb, u)))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        // Ensure CCW around outward normal.
        let tri_normal = cross(sub(pos_of[&verts[1]], pos_of[&verts[0]]),
                               sub(pos_of[&verts[2]], pos_of[&verts[0]]));
        if dot(tri_normal, normal) < 0.0 {
            verts.reverse();
        }
        for i in 1..verts.len() - 1 {
            triangles.push(HullTriangle([verts[0], verts[i], verts[i + 1]]));
        }
    }
    triangles
}

/// Slots: `input` (geom), `use_existing_faces`.
/// Out: `geom.out`, `geom_interior.out`, `geom_unused.out`, `geom_holes.out`.
#[derive(Clone, Debug)]
pub struct ConvexHullParams {
    pub input: Geom,
    pub use_existing_faces: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ConvexHullOutput {
    pub geom_out: Geom,
    pub geom_interior_out: Geom,
    pub geom_unused_out: Geom,
    pub geom_holes_out: Geom,
}

/// `hull_num_input_verts_is_ok`: need at least 4 distinct input verts
/// (upstream also rejects when Bullet cannot form a hull).
fn hull_input_ok(points: &[(usize, Vec3)]) -> bool {
    if points.len() < 4 { return false; }
    // Not all coplanar / collinear: volume of some tetrahedron > eps.
    let a = points[0].1;
    points.iter().skip(1).any(|(_, b)| {
        points.iter().skip(1).any(|(_, c)| {
            points.iter().skip(1).any(|(_, d)| {
                dot(sub(*b, a), cross(sub(*c, a), sub(*d, a))).abs() > 1e-9
            })
        })
    })
}

/// `bmo_convex_hull_exec`.
pub fn convex_hull_exec(mesh: &mut Mesh, params: &ConvexHullParams) -> ConvexHullOutput {
    let mut out = ConvexHullOutput::default();
    // Input verts: listed plus those of listed edges/faces, deduped by
    // position (coincident verts: first wins, rest are unused).
    let mut input_verts: Vec<usize> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    for &v in &params.input.verts {
        if seen.insert(v) { input_verts.push(v); }
    }
    for &e in &params.input.edges {
        if let Some(edge) = mesh.edges.get(e) {
            for v in edge {
                if seen.insert(*v) { input_verts.push(*v); }
            }
        }
    }
    for &f in &params.input.faces {
        if let Some(face) = mesh.faces.get(f) {
            for &v in &face.verts {
                if seen.insert(v) { input_verts.push(v); }
            }
        }
    }
    let mut points: Vec<(usize, Vec3)> = Vec::new();
    let mut coincident: Vec<usize> = Vec::new();
    for v in input_verts.iter().copied() {
        if v >= mesh.verts.len() { continue; }
        if points.iter().any(|(_, p)| *p == mesh.verts[v]) {
            coincident.push(v);
        } else {
            points.push((v, mesh.verts[v]));
        }
    }
    if !hull_input_ok(&points) {
        return out;
    }

    let triangles = convex_hull_triangles(&points);
    if triangles.is_empty() { return out; }
    let hull_verts: HashSet<usize> = triangles.iter()
        .flat_map(|t| t.0).collect();
    let hull_edges: HashSet<(usize, usize)> = triangles.iter().flat_map(|t| {
        [(t.0[0], t.0[1]), (t.0[1], t.0[2]), (t.0[2], t.0[0])]
            .map(|(a, b)| (a.min(b), a.max(b)))
    }).collect();

    // Create (or reuse) hull faces.
    let mut reused_faces: HashSet<usize> = HashSet::new();
    for tri in &triangles {
        let mut reused = None;
        if params.use_existing_faces {
            for &fi in &params.input.faces {
                if reused_faces.contains(&fi) { continue; }
                if let Some(face) = mesh.faces.get(fi) {
                    if face.alive && face.verts.len() == 3
                        && tri.0.iter().all(|v| face.verts.contains(v))
                    {
                        reused = Some(fi);
                        break;
                    }
                }
            }
        }
        let fi = match reused {
            Some(fi) => {
                reused_faces.insert(fi);
                fi
            }
            None => {
                // Inherit material/smooth from an example adjacent face.
                let example = params.input.faces.iter()
                    .filter_map(|&f| mesh.faces.get(f))
                    .find(|f| f.alive && f.verts.iter().any(|v| tri.0.contains(v)));
                let (mat_nr, smooth) = example
                    .map(|f| (f.mat_nr, f.smooth)).unwrap_or((0, false));
                let fi = mesh.faces.len();
                mesh.faces.push(Face {
                    verts: tri.0.to_vec(), mat_nr, smooth, alive: true,
                });
                fi
            }
        };
        out.geom_out.faces.push(fi);
    }
    out.geom_out.verts = hull_verts.iter().copied().collect();
    out.geom_out.verts.sort_unstable();
    for (ei, e) in mesh.edges.iter().enumerate() {
        if hull_edges.contains(&(e[0].min(e[1]), e[0].max(e[1]))) {
            out.geom_out.edges.push(ei);
        }
    }

    // Interior: input elements entirely inside the hull (no hull vert),
    // or faces not reused whose verts are all interior/on hull but the
    // face itself is not part of the hull surface.
    let interior_verts: HashSet<usize> = points.iter().map(|(v, _)| *v)
        .filter(|v| !hull_verts.contains(v)).collect();
    out.geom_interior_out.verts = interior_verts.iter().copied().collect();
    out.geom_interior_out.verts.sort_unstable();
    for &ei in &params.input.edges {
        if let Some(e) = mesh.edges.get(ei) {
            if interior_verts.contains(&e[0]) && interior_verts.contains(&e[1]) {
                out.geom_interior_out.edges.push(ei);
            }
        }
    }
    for &fi in &params.input.faces {
        if reused_faces.contains(&fi) { continue; }
        if let Some(face) = mesh.faces.get(fi) {
            if face.alive && face.verts.iter().all(|v| interior_verts.contains(v)) {
                out.geom_interior_out.faces.push(fi);
            }
        }
    }

    // Unused: input elements not in hull/interior outputs.
    let used_faces: HashSet<usize> = out.geom_out.faces.iter().copied()
        .chain(out.geom_interior_out.faces.iter().copied()).collect();
    for &fi in &params.input.faces {
        if !used_faces.contains(&fi) {
            out.geom_unused_out.faces.push(fi);
        }
    }
    let used_edges: HashSet<usize> = out.geom_out.edges.iter().copied()
        .chain(out.geom_interior_out.edges.iter().copied()).collect();
    for &ei in &params.input.edges {
        if !used_edges.contains(&ei) {
            out.geom_unused_out.edges.push(ei);
        }
    }
    out.geom_unused_out.verts = coincident;
    for &v in &params.input.verts {
        if !hull_verts.contains(&v) && !interior_verts.contains(&v)
            && !out.geom_unused_out.verts.contains(&v)
        {
            out.geom_unused_out.verts.push(v);
        }
    }

    // Holes: input boundary edges between hull verts that are not hull
    // edges (they span a hole in the input surface over the hull).
    for &ei in &params.input.edges {
        if let Some(e) = mesh.edges.get(ei) {
            let key = (e[0].min(e[1]), e[0].max(e[1]));
            if hull_verts.contains(&e[0]) && hull_verts.contains(&e[1])
                && !hull_edges.contains(&key)
            {
                let face_count = mesh.faces.iter().filter(|f| f.alive).filter(|f| {
                    (0..f.verts.len()).any(|i| {
                        let (x, y) = (f.verts[i], f.verts[(i + 1) % f.verts.len()]);
                        (x == e[0] && y == e[1]) || (x == e[1] && y == e[0])
                    })
                }).count();
                if face_count <= 1 {
                    out.geom_holes_out.edges.push(ei);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube_plus_center() -> Mesh {
        let mut verts = Vec::new();
        for z in [0.0, 1.0] {
            for y in [0.0, 1.0] {
                for x in [0.0, 1.0] {
                    verts.push([x, y, z]);
                }
            }
        }
        verts.push([0.5, 0.5, 0.5]); // interior, index 8
        Mesh { verts, edges: vec![], faces: vec![] }
    }
    #[test]
    fn cube_hull_twelve_tris_center_interior() {
        let mut mesh = cube_plus_center();
        let out = convex_hull_exec(&mut mesh, &ConvexHullParams {
            input: Geom { verts: (0..9).collect(), edges: vec![], faces: vec![] },
            use_existing_faces: false,
        });
        assert_eq!(out.geom_out.faces.len(), 12);
        assert_eq!(out.geom_out.verts.len(), 8);
        assert_eq!(out.geom_interior_out.verts, vec![8]);
        // All hull faces point outward.
        for &fi in &out.geom_out.faces {
            let f = &mesh.faces[fi];
            let n = normalize(cross(sub(mesh.verts[f.verts[1]], mesh.verts[f.verts[0]]),
                                    sub(mesh.verts[f.verts[2]], mesh.verts[f.verts[0]])));
            let c = scale(add(add(mesh.verts[f.verts[0]], mesh.verts[f.verts[1]]),
                              mesh.verts[f.verts[2]]), 1.0 / 3.0);
            assert!(dot(n, sub(c, [0.5, 0.5, 0.5])) > 0.0);
        }
    }
    #[test]
    fn tetrahedron_and_degenerate_inputs() {
        let mut mesh = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            edges: vec![], faces: vec![],
        };
        let out = convex_hull_exec(&mut mesh, &ConvexHullParams {
            input: Geom { verts: vec![0, 1, 2, 3], edges: vec![], faces: vec![] },
            use_existing_faces: false,
        });
        assert_eq!(out.geom_out.faces.len(), 4);

        let mut flat = Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![], faces: vec![],
        };
        let out = convex_hull_exec(&mut flat, &ConvexHullParams {
            input: Geom { verts: vec![0, 1, 2, 3], edges: vec![], faces: vec![] },
            use_existing_faces: false,
        });
        assert!(out.geom_out.faces.is_empty());
    }
    #[test]
    fn existing_face_reused() {
        let mut mesh = cube_plus_center();
        // One existing hull triangle on the bottom face (z=0): verts
        // 0:(0,0,0) 1:(1,0,0) 3:(1,1,0) in this ordering.
        mesh.faces.push(Face { verts: vec![0, 1, 3], mat_nr: 5, smooth: false, alive: true });
        let out = convex_hull_exec(&mut mesh, &ConvexHullParams {
            input: Geom { verts: (0..8).collect(), edges: vec![], faces: vec![0] },
            use_existing_faces: true,
        });
        assert!(out.geom_out.faces.contains(&0));
        assert_eq!(out.geom_out.faces.len(), 12);
    }
}

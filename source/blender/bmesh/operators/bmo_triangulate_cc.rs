//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_triangulate.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `bmo_triangulate_exec` delegates to `BM_mesh_triangulate` upstream; here
//! selected faces are triangulated directly: quads by beauty / fixed /
//! fixed-alternate / shortest-diagonal, n-gons by ear clipping in the
//! dominant-axis projection (beauty method then flips interior diagonals
//! while the area/perimeter score improves). Face map output records the
//! source face of each triangle. `bmo_triangle_fill_exec`: boundary edges
//! are ordered into loops and ear-clipped, with upstream's normal
//! estimation (largest cross product first, sign-aligned accumulation,
//! vertex-normal fallback, +Z last resort), winding votes from existing
//! boundary faces, optional beautify and dissolve of new interior edges.
//! Omissions: BMOperator slot plumbing, scanfill holes/loose geometry,
//! custom-data interpolation, exact `BM_mesh_triangulate` ngon clip mode.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_triangulate.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 293;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub vert_normals: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadMethod {
    Beauty,
    Fixed,
    FixedAlternate,
    ShortestDiagonal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NgonMethod {
    Beauty,
    EarClip,
    Clip,
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    if l > 0.0 { [a[0] / l, a[1] / l, a[2] / l] } else { [0.0; 3] }
}
fn face_normal(mesh: &Mesh, face: &[usize]) -> [f32; 3] {
    let mut n = [0.0; 3];
    for i in 0..face.len() {
        let a = mesh.verts[face[i]];
        let b = mesh.verts[face[(i + 1) % face.len()]];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize(n)
}

/// Project polygon to 2D dropping the dominant normal axis, preserving
/// orientation sign.
fn project(mesh: &Mesh, face: &[usize], normal: [f32; 3]) -> Vec<[f32; 2]> {
    let axis = (0..3).max_by(|&i, &j| normal[i].abs().partial_cmp(&normal[j].abs()).unwrap()).unwrap();
    let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
    let flip = if normal[axis] < 0.0 { -1.0 } else { 1.0 };
    face.iter().map(|&v| [mesh.verts[v][u], flip * mesh.verts[v][w]]).collect()
}

fn cross_2d(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_in_tri(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let (d1, d2, d3) = (cross_2d(a, b, p), cross_2d(b, c, p), cross_2d(c, a, p));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Ear-clip a simple polygon (indices into `face`, projected `pts`).
fn ear_clip(face: &[usize], pts: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let n = face.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[face[0], face[1], face[2]]];
    }
    // Signed area decides winding in projection.
    let area2: f32 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let sign = if area2 >= 0.0 { 1.0 } else { -1.0 };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n * 4 {
            break; // degenerate polygon: fall through to fan
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ip, ic, inx) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            if cross_2d(pts[ip], pts[ic], pts[inx]) * sign <= 0.0 {
                continue; // reflex or degenerate
            }
            let contains = idx.iter().any(|&j| {
                j != ip && j != ic && j != inx
                    && point_in_tri(pts[j], pts[ip], pts[ic], pts[inx])
            });
            if !contains {
                tris.push([face[ip], face[ic], face[inx]]);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([face[idx[0]], face[idx[1]], face[idx[2]]]);
    } else {
        // Fan fallback for degenerate input.
        for i in 1..idx.len().saturating_sub(1) {
            tris.push([face[idx[0]], face[idx[i]], face[idx[i + 1]]]);
        }
    }
    tris
}

/// Area/perimeter beauty score of a diagonal choice (higher is better).
fn tri_score(mesh: &Mesh, t: [usize; 3]) -> f32 {
    let (a, b, c) = (mesh.verts[t[0]], mesh.verts[t[1]], mesh.verts[t[2]]);
    let area = dot(cross(sub(b, a), sub(c, a)), cross(sub(b, a), sub(c, a))).sqrt() / 2.0;
    let perim = [sub(b, a), sub(c, b), sub(a, c)]
        .iter()
        .map(|d| dot(*d, *d).sqrt())
        .sum::<f32>();
    if perim > 0.0 { area / perim } else { 0.0 }
}

fn triangulate_quad(mesh: &Mesh, f: &[usize], method: QuadMethod) -> Vec<[usize; 3]> {
    let diag02 = vec![[f[0], f[1], f[2]], [f[0], f[2], f[3]]];
    let diag13 = vec![[f[1], f[2], f[3]], [f[1], f[3], f[0]]];
    match method {
        QuadMethod::Fixed => diag02,
        QuadMethod::FixedAlternate => diag13,
        QuadMethod::ShortestDiagonal => {
            let d02 = dot(sub(mesh.verts[f[2]], mesh.verts[f[0]]), sub(mesh.verts[f[2]], mesh.verts[f[0]]));
            let d13 = dot(sub(mesh.verts[f[3]], mesh.verts[f[1]]), sub(mesh.verts[f[3]], mesh.verts[f[1]]));
            if d02 <= d13 { diag02 } else { diag13 }
        }
        QuadMethod::Beauty => {
            let s02: f32 = diag02.iter().map(|t| tri_score(mesh, *t)).sum();
            let s13: f32 = diag13.iter().map(|t| tri_score(mesh, *t)).sum();
            if s13 > s02 { diag13 } else { diag02 }
        }
    }
}

/// Flip interior diagonals of a triangle set while beauty improves
/// (local stand-in for beautify_fill on the new triangles).
fn beautify_tris(mesh: &Mesh, tris: &mut [[usize; 3]]) {
    loop {
        let mut flipped = false;
        'outer: for i in 0..tris.len() {
            for j in (i + 1)..tris.len() {
                let shared: Vec<usize> =
                    tris[i].iter().filter(|v| tris[j].contains(v)).copied().collect();
                if shared.len() != 2 {
                    continue;
                }
                let oa = *tris[i].iter().find(|v| !shared.contains(v)).unwrap();
                let ob = *tris[j].iter().find(|v| !shared.contains(v)).unwrap();
                if oa == ob {
                    continue;
                }
                let current = tri_score(mesh, tris[i]) + tri_score(mesh, tris[j]);
                let cand_a = [shared[0], oa, ob];
                let cand_b = [shared[1], ob, oa];
                // Only flip when the quad is convex enough that both new
                // tris keep the original orientation sign in projection.
                let quad = [shared[0], oa, shared[1], ob];
                let normal = face_normal(mesh, &quad);
                let pts = project(mesh, &quad, normal);
                let convex = (0..4).all(|k| {
                    cross_2d(pts[k], pts[(k + 1) % 4], pts[(k + 2) % 4]) >= 0.0
                }) || (0..4).all(|k| {
                    cross_2d(pts[k], pts[(k + 1) % 4], pts[(k + 2) % 4]) <= 0.0
                });
                if convex
                    && tri_score(mesh, cand_a) + tri_score(mesh, cand_b) > current + 1e-9
                {
                    // Preserve winding of the pair.
                    let orient = |t: [usize; 3]| {
                        let n = cross(
                            sub(mesh.verts[t[1]], mesh.verts[t[0]]),
                            sub(mesh.verts[t[2]], mesh.verts[t[0]]),
                        );
                        if dot(n, normal) < 0.0 { [t[0], t[2], t[1]] } else { t }
                    };
                    tris[i] = orient(cand_a);
                    tris[j] = orient(cand_b);
                    flipped = true;
                    break 'outer;
                }
            }
        }
        if !flipped {
            break;
        }
    }
}

pub struct TriangulateResult {
    pub new_edges: Vec<(usize, usize)>,
    /// Source face index per output triangle, in face order.
    pub face_map: Vec<usize>,
}

/// `bmo_triangulate_exec` equivalent over selected face indices.
pub fn triangulate(
    mesh: &mut Mesh,
    faces: &[usize],
    quad_method: QuadMethod,
    ngon_method: NgonMethod,
) -> TriangulateResult {
    let selected: Vec<usize> = faces.iter().copied().filter(|&f| f < mesh.faces.len()).collect();
    let mut face_map = Vec::new();
    let mut new_faces: Vec<Vec<usize>> = Vec::new();
    let mut new_edges: Vec<(usize, usize)> = Vec::new();
    for (fi, face) in mesh.faces.iter().enumerate() {
        if !selected.contains(&fi) || face.len() <= 3 {
            new_faces.push(face.clone());
            face_map.push(fi);
            continue;
        }
        let mut tris = if face.len() == 4 {
            triangulate_quad(mesh, face, quad_method)
        } else {
            let normal = face_normal(mesh, face);
            let pts = project(mesh, face, normal);
            let mut tris = ear_clip(face, &pts);
            if ngon_method == NgonMethod::Beauty {
                beautify_tris(mesh, &mut tris);
            }
            tris
        };
        if face.len() == 4 && quad_method == QuadMethod::Beauty {
            beautify_tris(mesh, &mut tris);
        }
        for tri in tris {
            for i in 0..3 {
                let e = (tri[i], tri[(i + 1) % 3]);
                let in_orig = (0..face.len())
                    .any(|k| (face[k], face[(k + 1) % face.len()]) == e
                        || (face[(k + 1) % face.len()], face[k]) == e);
                let key = if e.0 < e.1 { e } else { (e.1, e.0) };
                if !in_orig && !new_edges.contains(&key) {
                    new_edges.push(key);
                }
            }
            new_faces.push(tri.to_vec());
            face_map.push(fi);
        }
    }
    mesh.faces = new_faces;
    TriangulateResult { new_edges, face_map }
}

struct SortNormal {
    value: f32,
    no: [f32; 3],
}

/// Upstream normal estimation for triangle fill when none is supplied.
fn estimate_fill_normal(mesh: &Mesh, edges: &[(usize, usize)]) -> [f32; 3] {
    let mut verts: Vec<usize> = Vec::new();
    for &(a, b) in edges {
        for v in [a, b] {
            if !verts.contains(&v) {
                verts.push(v);
            }
        }
    }
    let mut normal = [0.0; 3];
    let mut nors: Vec<SortNormal> = Vec::new();
    let mut is_degenerate = true;
    for &v in &verts {
        let vn = mesh.vert_normals.get(v).copied().unwrap_or([0.0; 3]);
        for k in 0..3 {
            normal[k] += vn[k];
        }
        let incident: Vec<(usize, usize)> =
            edges.iter().copied().filter(|e| e.0 == v || e.1 == v).collect();
        let mut entry = SortNormal { value: -1.0, no: [0.0; 3] };
        if incident.len() == 2 {
            is_degenerate = false;
            let other = |e: (usize, usize)| if e.0 == v { e.1 } else { e.0 };
            let dir_a = sub(mesh.verts[v], mesh.verts[other(incident[0])]);
            let dir_b = sub(mesh.verts[v], mesh.verts[other(incident[1])]);
            entry.no = cross(dir_a, dir_b);
            entry.value = dot(entry.no, entry.no);
            if dot(dir_a, dir_a) > dot(dir_b, dir_b) {
                entry.no = entry.no.map(|x| -x);
            }
        }
        nors.push(entry);
    }
    if !is_degenerate {
        nors.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal));
        normal = nors[0].no;
        for entry in &nors {
            if entry.value == -1.0 {
                break;
            }
            let signed = if dot(normal, entry.no) < 0.0 {
                entry.no.map(|x| -x)
            } else {
                entry.no
            };
            for k in 0..3 {
                normal[k] += signed[k];
            }
        }
        normal = normalize(normal);
    }
    if dot(normal, normal) == 0.0 {
        normal = [0.0, 0.0, 1.0];
    }
    normalize(normal)
}

/// Order boundary edges into loops (each vertex degree 2 in the loop).
fn edge_loops(edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut remaining: Vec<(usize, usize)> = edges.to_vec();
    let mut loops = Vec::new();
    while let Some(first) = remaining.pop() {
        let mut loop_verts = vec![first.0, first.1];
        loop {
            let cur = *loop_verts.last().unwrap();
            if cur == loop_verts[0] && loop_verts.len() > 2 {
                loop_verts.pop();
                break;
            }
            let Some(pos) = remaining.iter().position(|e| e.0 == cur || e.1 == cur) else {
                break;
            };
            let e = remaining.remove(pos);
            loop_verts.push(if e.0 == cur { e.1 } else { e.0 });
        }
        if loop_verts.len() >= 3 {
            loops.push(loop_verts);
        }
    }
    loops
}

/// `bmo_triangle_fill_exec` equivalent. Returns indices of new faces.
pub fn triangle_fill(
    mesh: &mut Mesh,
    edges: &[(usize, usize)],
    normal_in: [f32; 3],
    use_beauty: bool,
    use_dissolve: bool,
) -> Vec<usize> {
    let calc_winding = dot(normal_in, normal_in) == 0.0
        && edges.iter().any(|&e| {
            mesh.faces
                .iter()
                .filter(|f| {
                    (0..f.len()).any(|i| {
                        let fe = (f[i], f[(i + 1) % f.len()]);
                        fe == e || fe == (e.1, e.0)
                    })
                })
                .count()
                == 1
        });
    let normal = if dot(normal_in, normal_in) == 0.0 {
        estimate_fill_normal(mesh, edges)
    } else {
        normalize(normal_in)
    };

    let mut tris: Vec<[usize; 3]> = Vec::new();
    for loop_verts in edge_loops(edges) {
        let pts = project(mesh, &loop_verts, normal);
        tris.extend(ear_clip(&loop_verts, &pts));
    }
    // Orient tris toward the normal.
    for tri in &mut tris {
        let n = cross(
            sub(mesh.verts[tri[1]], mesh.verts[tri[0]]),
            sub(mesh.verts[tri[2]], mesh.verts[tri[0]]),
        );
        if dot(n, normal) < 0.0 {
            tri.swap(1, 2);
        }
    }
    if calc_winding {
        // Vote against existing boundary face winding.
        let mut votes = 0i32;
        for tri in &tris {
            for i in 0..3 {
                let (a, b) = (tri[i], tri[(i + 2) % 3]);
                for face in &mesh.faces {
                    for k in 0..face.len() {
                        if (face[k], face[(k + 1) % face.len()]) == (a, b) {
                            votes += 1;
                        } else if (face[k], face[(k + 1) % face.len()]) == (b, a) {
                            votes -= 1;
                        }
                    }
                }
            }
        }
        if votes < 0 {
            for tri in &mut tris {
                tri.swap(1, 2);
            }
        }
    }
    if use_beauty {
        beautify_tris(mesh, &mut tris);
    }

    let start = mesh.faces.len();
    if use_dissolve {
        // Join triangle pairs sharing a new interior edge into quads.
        let boundary: Vec<(usize, usize)> =
            edges.iter().map(|&(a, b)| if a < b { (a, b) } else { (b, a) }).collect();
        let mut faces: Vec<Vec<usize>> = tris.iter().map(|t| t.to_vec()).collect();
        let mut i = 0;
        while i < faces.len() {
            let mut joined = false;
            for j in (i + 1)..faces.len() {
                let shared: Vec<usize> =
                    faces[i].iter().filter(|v| faces[j].contains(v)).copied().collect();
                if shared.len() == 2 {
                    let key = if shared[0] < shared[1] {
                        (shared[0], shared[1])
                    } else {
                        (shared[1], shared[0])
                    };
                    if !boundary.contains(&key) {
                        // Quad cycle: walk both tris around the shared edge.
                        let oa = *faces[i].iter().find(|v| !shared.contains(v)).unwrap();
                        let ob = *faces[j].iter().find(|v| !shared.contains(v)).unwrap();
                        faces[i] = vec![shared[0], oa, shared[1], ob];
                        faces.remove(j);
                        joined = true;
                        break;
                    }
                }
            }
            if !joined {
                i += 1;
            }
        }
        mesh.faces.extend(faces);
    } else {
        mesh.faces.extend(tris.iter().map(|t| t.to_vec()));
    }
    (start..mesh.faces.len()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            vert_normals: vec![[0.0, 0.0, 1.0]; 4],
            faces: vec![vec![0, 1, 2, 3]],
        }
    }

    #[test]
    fn quad_methods() {
        let mut mesh = quad_mesh();
        let r = triangulate(&mut mesh, &[0], QuadMethod::Fixed, NgonMethod::EarClip);
        assert_eq!(mesh.faces.len(), 2);
        assert_eq!(r.new_edges, vec![(0, 2)]);
        assert_eq!(r.face_map, vec![0, 0]);
        let mut mesh = quad_mesh();
        triangulate(&mut mesh, &[0], QuadMethod::FixedAlternate, NgonMethod::EarClip);
        assert!(mesh.faces.iter().all(|f| f.contains(&1) && f.contains(&3)));
    }

    #[test]
    fn ngon_ear_clip() {
        // Concave pentagon.
        let mut mesh = Mesh {
            verts: vec![
                [0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0],
                [1.0, 1.0, 0.0], [0.0, 2.0, 0.0],
            ],
            vert_normals: vec![[0.0, 0.0, 1.0]; 5],
            faces: vec![vec![0, 1, 2, 3, 4]],
        };
        triangulate(&mut mesh, &[0], QuadMethod::Beauty, NgonMethod::EarClip);
        assert_eq!(mesh.faces.len(), 3);
    }

    #[test]
    fn triangle_fill_square_hole() {
        let mut mesh = quad_mesh();
        mesh.faces.clear();
        let out = triangle_fill(
            &mut mesh,
            &[(0, 1), (1, 2), (2, 3), (3, 0)],
            [0.0; 3],
            false,
            false,
        );
        assert_eq!(out.len(), 2);
        let mut mesh = quad_mesh();
        mesh.faces.clear();
        let out = triangle_fill(
            &mut mesh,
            &[(0, 1), (1, 2), (2, 3), (3, 0)],
            [0.0, 0.0, 1.0],
            true,
            true,
        );
        assert_eq!(out.len(), 1); // dissolved back to a quad
        assert_eq!(mesh.faces[0].len(), 4);
    }
}

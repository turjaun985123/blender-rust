// Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_triangulate.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//
// Triangulates every face with at least `min_vertices` corners
// (optionally only tagged faces), either reporting an operator-style
// face map or silently removing duplicate triangles.
//
// Omissions / model differences: self-contained minimal mesh instead
// of the real BMesh (no edges/loops/custom data, no multires
// interpolation, no loop-normal handling). The per-face work upstream
// delegates to `BM_face_triangulate` / `BLI_polyfill_*` is implemented
// here: quad diagonals follow the same method rules, n-gons are
// ear-clipped on the dominant-axis projection, and the beauty n-gon
// method improves the fill by diagonal flips instead of upstream's
// heap-driven polyfill beautify, so exact triangle choice can differ
// on complex n-gons. The polyfill arena/heap allocations have no
// counterpart. As upstream, the source face stays alive holding one
// of its triangles and the remaining triangles are appended.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_triangulate.cc";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial";

/// How a quad's diagonal is chosen (`MOD_TRIANGULATE_QUAD_*` codes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum QuadMethod {
    Beauty = 0,
    Fixed = 1,
    Alternate = 2,
    #[default]
    ShortEdge = 3,
    LongEdge = 4,
}

impl QuadMethod {
    pub fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Fixed,
            2 => Self::Alternate,
            3 => Self::ShortEdge,
            4 => Self::LongEdge,
            _ => Self::Beauty,
        }
    }
}

/// How an n-gon is filled (`MOD_TRIANGULATE_NGON_*` codes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum NgonMethod {
    #[default]
    Beauty = 0,
    EarClip = 1,
}

impl NgonMethod {
    pub fn from_code(code: i32) -> Self {
        if code == 1 {
            Self::EarClip
        } else {
            Self::Beauty
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vert {
    pub co: [f32; 3],
    pub tag: bool,
}

impl Vert {
    pub fn new(co: [f32; 3]) -> Self {
        Self { co, tag: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub verts: Vec<usize>,
    pub tag: bool,
    /// False once killed (duplicate removal); indices stay stable.
    pub alive: bool,
}

impl Face {
    pub fn new(verts: Vec<usize>) -> Self {
        Self {
            verts,
            tag: false,
            alive: true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub faces: Vec<Face>,
}

/// Operator face-map output: `(triangle, source_face)` pairs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TriangulateFaceMap {
    pub facemap: Vec<(usize, usize)>,
    pub facemap_double: Vec<(usize, usize)>,
}

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len_sq(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b))
}

/// Newell normal (unnormalised) of a polygon given by positions.
fn polygon_normal(cos: &[V3]) -> V3 {
    let mut n = [0.0f32; 3];
    for i in 0..cos.len() {
        let a = cos[i];
        let b = cos[(i + 1) % cos.len()];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}

/// Smallest interior angle of a triangle; the beauty criterion.
fn tri_min_angle(cos: &[V3; 3]) -> f32 {
    let mut best = f32::MAX;
    for i in 0..3 {
        let u = sub(cos[(i + 1) % 3], cos[i]);
        let v = sub(cos[(i + 2) % 3], cos[i]);
        let denom = (dot(u, u) * dot(v, v)).sqrt();
        if denom <= 0.0 {
            return 0.0;
        }
        best = best.min((dot(u, v) / denom).clamp(-1.0, 1.0).acos());
    }
    best
}

/// True when corner `i` of the projected polygon is reflex.
fn is_reflex_2d(pts: &[[f32; 2]], prev: usize, i: usize, next: usize, orient: f32) -> bool {
    let a = pts[prev];
    let b = pts[i];
    let c = pts[next];
    let z = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
    z * orient < 0.0
}

/// Project positions onto the plane facing the dominant normal axis,
/// the same projection upstream feeds the polyfill.
fn project_dominant(cos: &[V3]) -> Vec<[f32; 2]> {
    let n = polygon_normal(cos);
    let axis = (0..3)
        .max_by(|&a, &b| n[a].abs().partial_cmp(&n[b].abs()).unwrap())
        .unwrap();
    let (u, v) = match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    // Flip one axis when the normal points down the dominant axis so
    // the projected winding matches the face orientation.
    let flip = if n[axis] < 0.0 { -1.0 } else { 1.0 };
    cos.iter().map(|c| [c[u] * flip, c[v]]).collect()
}

/// Choose a quad diagonal: `true` splits corner 0-2, `false` splits 1-3.
fn quad_split_02(cos: &[V3; 4], method: QuadMethod) -> bool {
    match method {
        QuadMethod::Fixed => true,
        QuadMethod::Alternate => false,
        QuadMethod::ShortEdge => len_sq(cos[0], cos[2]) <= len_sq(cos[1], cos[3]),
        QuadMethod::LongEdge => len_sq(cos[0], cos[2]) >= len_sq(cos[1], cos[3]),
        QuadMethod::Beauty => {
            // A diagonal outside a concave quad is never chosen:
            // corner i reflex forbids the diagonal not touching it.
            let pts = project_dominant(cos);
            let area2: f32 = (0..4)
                .map(|i| {
                    let a = pts[i];
                    let b = pts[(i + 1) % 4];
                    a[0] * b[1] - b[0] * a[1]
                })
                .sum();
            let orient = if area2 < 0.0 { -1.0 } else { 1.0 };
            let reflex: Vec<bool> = (0..4)
                .map(|i| is_reflex_2d(&pts, (i + 3) % 4, i, (i + 1) % 4, orient))
                .collect();
            if reflex[0] || reflex[2] {
                return true;
            }
            if reflex[1] || reflex[3] {
                return false;
            }
            let score_02 = tri_min_angle(&[cos[0], cos[1], cos[2]])
                .min(tri_min_angle(&[cos[0], cos[2], cos[3]]));
            let score_13 = tri_min_angle(&[cos[1], cos[2], cos[3]])
                .min(tri_min_angle(&[cos[1], cos[3], cos[0]]));
            score_02 >= score_13
        }
    }
}

/// Ear-clip a simple polygon (positions in winding order), returning
/// triangles as corner-index triples into `cos`.
fn ear_clip(cos: &[V3]) -> Vec<[usize; 3]> {
    let n = cos.len();
    let pts = project_dominant(cos);
    let area2: f32 = (0..n)
        .map(|i| {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let orient = if area2 < 0.0 { -1.0 } else { 1.0 };
    let cross_z = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])) * orient
    };
    let mut ring: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n.saturating_sub(2));
    // Bounded passes: a degenerate ring falls back to a fan rather
    // than looping forever.
    let mut guard = n * n + 1;
    while ring.len() > 3 && guard > 0 {
        guard -= 1;
        let m = ring.len();
        let mut clipped = false;
        for k in 0..m {
            let (ip, i, inx) = (ring[(k + m - 1) % m], ring[k], ring[(k + 1) % m]);
            if cross_z(pts[ip], pts[i], pts[inx]) <= 0.0 {
                continue; // reflex or collinear: not an ear tip
            }
            // A vertex strictly inside blocks the ear, and so does a
            // vertex lying on the ear diagonal ip-inx: clipping then
            // covers area outside the polygon (e.g. the reflex notch
            // vertex on the diagonal of a chevron). Strict-inside
            // alone misses the collinear case.
            let contains = ring.iter().any(|&j| {
                if j == ip || j == i || j == inx {
                    return false;
                }
                let inside = cross_z(pts[ip], pts[i], pts[j]) > 0.0
                    && cross_z(pts[i], pts[inx], pts[j]) > 0.0
                    && cross_z(pts[inx], pts[ip], pts[j]) > 0.0;
                let on_diagonal = cross_z(pts[inx], pts[ip], pts[j]) == 0.0
                    && (pts[j][0] - pts[ip][0]) * (pts[j][0] - pts[inx][0])
                        + (pts[j][1] - pts[ip][1]) * (pts[j][1] - pts[inx][1])
                        <= 0.0;
                inside || on_diagonal
            });
            if !contains {
                tris.push([ip, i, inx]);
                ring.remove(k);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if ring.len() == 3 {
        tris.push([ring[0], ring[1], ring[2]]);
    } else if ring.len() > 3 {
        for k in 1..ring.len() - 1 {
            tris.push([ring[0], ring[k], ring[k + 1]]);
        }
    }
    tris
}

/// Beauty pass: flip interior diagonals while that raises the smaller
/// minimum angle of the two triangles sharing the diagonal.
fn beautify(cos: &[V3], tris: &mut [[usize; 3]]) {
    for _ in 0..tris.len() * tris.len() {
        let mut flipped = false;
        'outer: for a in 0..tris.len() {
            for b in a + 1..tris.len() {
                let shared: Vec<usize> =
                    tris[a].iter().copied().filter(|v| tris[b].contains(v)).collect();
                if shared.len() != 2 {
                    continue;
                }
                let (s0, s1) = (shared[0], shared[1]);
                let oa = *tris[a].iter().find(|v| **v != s0 && **v != s1).unwrap();
                let ob = *tris[b].iter().find(|v| **v != s0 && **v != s1).unwrap();
                // The quad oa-s0-ob-s1 must be convex for a flip; test
                // both new triangles keep the original orientation.
                let n_old = polygon_normal(&[cos[tris[a][0]], cos[tris[a][1]], cos[tris[a][2]]]);
                let mut cand_a = [oa, ob, s0];
                let mut cand_b = [ob, oa, s1];
                let signs: Vec<f32> = [cand_a, cand_b]
                    .iter()
                    .map(|t| dot(polygon_normal(&[cos[t[0]], cos[t[1]], cos[t[2]]]), n_old))
                    .collect();
                if signs[0] == 0.0 || signs[1] == 0.0 || (signs[0] > 0.0) != (signs[1] > 0.0) {
                    continue; // concave quad: the flip would fold over
                }
                if signs[0] < 0.0 {
                    cand_a.swap(1, 2);
                    cand_b.swap(1, 2);
                }
                let score = |t: &[usize; 3]| tri_min_angle(&[cos[t[0]], cos[t[1]], cos[t[2]]]);
                if score(&cand_a).min(score(&cand_b)) > score(&tris[a]).min(score(&tris[b])) + 1e-6
                {
                    tris[a] = cand_a;
                    tris[b] = cand_b;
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

/// Triangles (corner triples) for one face, per the method rules.
fn face_triangles(cos: &[V3], quad: QuadMethod, ngon: NgonMethod) -> Vec<[usize; 3]> {
    if cos.len() == 4 {
        let c: [V3; 4] = [cos[0], cos[1], cos[2], cos[3]];
        if quad_split_02(&c, quad) {
            vec![[0, 1, 2], [0, 2, 3]]
        } else {
            vec![[1, 2, 3], [1, 3, 0]]
        }
    } else {
        let mut tris = ear_clip(cos);
        if ngon == NgonMethod::Beauty {
            beautify(cos, &mut tris);
        }
        tris
    }
}

fn same_vertex_set(a: &[usize], b: &[usize]) -> bool {
    a.len() == b.len() && a.iter().all(|v| b.contains(v))
}

/// Core of `BM_mesh_triangulate`; `mapped` selects the face-map path.
/// Returns the map (empty pairs when not mapped, but duplicates are
/// then killed instead of reported).
fn triangulate(
    mesh: &mut Mesh,
    quad_method: QuadMethod,
    ngon_method: NgonMethod,
    min_vertices: usize,
    tag_only: bool,
    mapped: bool,
) -> TriangulateFaceMap {
    let mut out = TriangulateFaceMap::default();
    let mut doubles: Vec<usize> = Vec::new();
    // Snapshot: faces appended while triangulating are not revisited,
    // matching upstream iteration over the pre-existing faces (new
    // triangles have 3 corners and would be skipped anyway).
    let orig_faces = mesh.faces.len();
    for fi in 0..orig_faces {
        let face = &mesh.faces[fi];
        if !face.alive || face.verts.len() < min_vertices.max(4) {
            continue;
        }
        if tag_only && !face.tag {
            continue;
        }
        let corners = face.verts.clone();
        let cos: Vec<V3> = corners.iter().map(|&vi| mesh.verts[vi].co).collect();
        let tris = face_triangles(&cos, quad_method, ngon_method);
        if tris.is_empty() {
            continue;
        }
        // Materialise: source face keeps the last triangle (upstream
        // swaps it in), earlier triangles become new faces. New faces
        // inherit the tag when `tag_only`, as upstream tags them.
        let mut produced: Vec<usize> = Vec::with_capacity(tris.len());
        for tri in &tris[..tris.len() - 1] {
            let verts: Vec<usize> = tri.iter().map(|&c| corners[c]).collect();
            mesh.faces.push(Face {
                verts,
                tag: tag_only,
                alive: true,
            });
            produced.push(mesh.faces.len() - 1);
        }
        let last = tris[tris.len() - 1];
        mesh.faces[fi].verts = last.iter().map(|&c| corners[c]).collect();
        produced.push(fi);

        // A produced triangle duplicating another live triangle is a
        // "double": reported when mapped, killed otherwise.
        for &pi in &produced {
            let dup = (0..mesh.faces.len()).any(|oi| {
                oi != pi
                    && mesh.faces[oi].alive
                    && mesh.faces[oi].verts.len() == 3
                    && same_vertex_set(&mesh.faces[oi].verts, &mesh.faces[pi].verts)
            });
            if dup {
                if mapped {
                    out.facemap_double.push((pi, fi));
                } else {
                    doubles.push(pi);
                }
            }
        }
        if mapped {
            // Upstream inserts the source face first, then the new
            // faces; here in production order with source last in
            // `produced`, so emit source first to match.
            out.facemap.push((fi, fi));
            for &pi in &produced[..produced.len() - 1] {
                out.facemap.push((pi, fi));
            }
        }
    }
    for pi in doubles {
        mesh.faces[pi].alive = false;
    }
    out
}

/// `BM_mesh_triangulate` without operator slots: duplicate triangles
/// produced along the way are removed.
pub fn bm_mesh_triangulate(
    mesh: &mut Mesh,
    quad_method: QuadMethod,
    ngon_method: NgonMethod,
    min_vertices: usize,
    tag_only: bool,
) {
    triangulate(mesh, quad_method, ngon_method, min_vertices, tag_only, false);
}

/// `BM_mesh_triangulate` with face-map slots: duplicates are reported
/// in `facemap_double` and left in the mesh for the caller to resolve.
pub fn bm_mesh_triangulate_mapped(
    mesh: &mut Mesh,
    quad_method: QuadMethod,
    ngon_method: NgonMethod,
    min_vertices: usize,
    tag_only: bool,
) -> TriangulateFaceMap {
    triangulate(mesh, quad_method, ngon_method, min_vertices, tag_only, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh(cos: &[[f32; 3]], faces: Vec<Vec<usize>>) -> Mesh {
        Mesh {
            verts: cos.iter().map(|&c| Vert::new(c)).collect(),
            faces: faces.into_iter().map(Face::new).collect(),
        }
    }

    fn live_tris(mesh: &Mesh) -> Vec<Vec<usize>> {
        mesh.faces
            .iter()
            .filter(|f| f.alive)
            .map(|f| f.verts.clone())
            .collect()
    }

    #[test]
    fn quad_fixed_and_alternate_diagonals() {
        let cos = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3]]);
        bm_mesh_triangulate(&mut m, QuadMethod::Fixed, NgonMethod::EarClip, 4, false);
        // Source face holds the last triangle; new face appended first.
        assert_eq!(live_tris(&m), vec![vec![0, 2, 3], vec![0, 1, 2]]);

        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3]]);
        bm_mesh_triangulate(&mut m, QuadMethod::Alternate, NgonMethod::EarClip, 4, false);
        assert_eq!(live_tris(&m), vec![vec![1, 3, 0], vec![1, 2, 3]]);
    }

    #[test]
    fn quad_short_and_long_edge() {
        // Skinny quad: diagonal 1-3 is much shorter than 0-2.
        let cos = [
            [0.0, 0.0, 0.0],
            [2.0, 0.1, 0.0],
            [4.0, 0.0, 0.0],
            [2.0, -0.1, 0.0],
        ];
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3]]);
        bm_mesh_triangulate(&mut m, QuadMethod::ShortEdge, NgonMethod::EarClip, 4, false);
        assert!(live_tris(&m).contains(&vec![1, 2, 3]));

        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3]]);
        bm_mesh_triangulate(&mut m, QuadMethod::LongEdge, NgonMethod::EarClip, 4, false);
        assert!(live_tris(&m).contains(&vec![0, 1, 2]));
    }

    #[test]
    fn concave_quad_beauty_avoids_outside_diagonal() {
        // Dart: corner 2 reflex, only diagonal 0-2 stays inside.
        let cos = [
            [0.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [0.5, 1.0, 0.0],
            [0.0, 2.0, 0.0],
        ];
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3]]);
        bm_mesh_triangulate(&mut m, QuadMethod::Beauty, NgonMethod::Beauty, 4, false);
        assert_eq!(live_tris(&m), vec![vec![0, 2, 3], vec![0, 1, 2]]);
    }

    #[test]
    fn pentagon_becomes_three_triangles_covering_area() {
        let cos: Vec<[f32; 3]> = (0..5)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                [a.cos(), a.sin(), 0.0]
            })
            .collect();
        for method in [NgonMethod::EarClip, NgonMethod::Beauty] {
            let mut m = mesh(&cos, vec![vec![0, 1, 2, 3, 4]]);
            let map = bm_mesh_triangulate_mapped(&mut m, QuadMethod::Beauty, method, 4, false);
            assert_eq!(live_tris(&m).len(), 3);
            assert!(live_tris(&m).iter().all(|t| t.len() == 3));
            assert_eq!(map.facemap.len(), 3);
            assert!(map.facemap.iter().all(|&(_, src)| src == 0));
            assert!(map.facemap_double.is_empty());
            let area: f32 = live_tris(&m)
                .iter()
                .map(|t| {
                    let n = polygon_normal(&[cos[t[0]], cos[t[1]], cos[t[2]]]);
                    0.5 * dot(n, n).sqrt()
                })
                .sum();
            let expect = 2.5 * (std::f32::consts::TAU / 5.0).sin();
            assert!((area - expect).abs() < 1e-5, "{area} vs {expect}");
        }
    }

    #[test]
    fn concave_ngon_earclips_inside() {
        // Arrow/chevron hexagon, area 3 (2x2 square minus notch 1).
        let cos = [
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 2.0, 0.0],
        ];
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3, 4]]);
        bm_mesh_triangulate(&mut m, QuadMethod::Beauty, NgonMethod::EarClip, 4, false);
        let area: f32 = live_tris(&m)
            .iter()
            .map(|t| 0.5 * polygon_normal(&[cos[t[0]], cos[t[1]], cos[t[2]]])[2].abs())
            .sum();
        assert!((area - 3.0).abs() < 1e-6, "{area}");
    }

    #[test]
    fn min_vertices_and_tag_only_filter() {
        let cos = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
        ];
        // min_vertices 5 leaves quads alone.
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3]]);
        bm_mesh_triangulate(&mut m, QuadMethod::Fixed, NgonMethod::Beauty, 5, false);
        assert_eq!(live_tris(&m), vec![vec![0, 1, 2, 3]]);

        // tag_only: only the tagged quad splits, new face tagged too.
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]]);
        m.faces[1].tag = true;
        bm_mesh_triangulate(&mut m, QuadMethod::Fixed, NgonMethod::Beauty, 4, true);
        assert_eq!(m.faces[0].verts.len(), 4);
        assert_eq!(m.faces[1].verts.len(), 3);
        assert_eq!(m.faces.len(), 3);
        assert!(m.faces[2].tag);
    }

    #[test]
    fn duplicate_triangle_killed_unmapped_reported_mapped() {
        // Quad plus a pre-existing triangle equal to one half of it.
        let cos = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3], vec![0, 1, 2]]);
        bm_mesh_triangulate(&mut m, QuadMethod::Fixed, NgonMethod::Beauty, 4, false);
        // The produced copy dies; the pre-existing triangle stays.
        assert_eq!(live_tris(&m), vec![vec![0, 2, 3], vec![0, 1, 2]]);

        let mut m = mesh(&cos, vec![vec![0, 1, 2, 3], vec![0, 1, 2]]);
        let map = bm_mesh_triangulate_mapped(&mut m, QuadMethod::Fixed, NgonMethod::Beauty, 4, false);
        assert_eq!(map.facemap_double.len(), 1);
        assert_eq!(map.facemap_double[0].1, 0);
        assert_eq!(live_tris(&m).len(), 3);
    }
}

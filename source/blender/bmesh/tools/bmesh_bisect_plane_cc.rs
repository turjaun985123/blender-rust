// Rust port of upstream Blender file
// `source/blender/bmesh/tools/bmesh_bisect_plane.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Cut geometry in half with a plane. Following the upstream strategy:
// first split every (tagged, if requested) edge whose endpoints lie on
// opposite sides of the plane, creating on-plane vertices; then split
// each affected face along its on-plane vertices. The only complex
// case is an n-gon crossing the plane several times, handled by
// sorting the on-plane vertices across the face and cutting between
// alternate pairs (see `bm_face_bisect_verts`).
//
// The mesh here is a self-contained index-based model (verts, edges,
// polygon faces) standing in for `BMesh`; element tags and operator
// flags (`oflag`) are fields instead of header bits. Unlike upstream,
// which reuses the tag bit as scratch space (center/stack/cut marks)
// and clobbers caller tags, this port keeps scratch state in hash sets
// and preserves tags.
//
// Omissions (hence `written-partial`): loop custom-data interpolation
// (UVs etc.) on split edges/faces — new elements inherit material, tag
// and flags from their parent only; there is no custom-data layer model
// in this file.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_bisect_plane.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 558;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

/// Plane `[a, b, c, d]`, unit normal assumed (as upstream).
pub type Plane = [f32; 4];

#[derive(Clone, Copy, Debug, Default)]
pub struct Vert {
    pub co: [f32; 3],
    pub tag: bool,
    pub hidden: bool,
    /// Operator flags (`BMO_vert_flag_*`).
    pub oflag: i16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Edge {
    pub v: [usize; 2],
    pub tag: bool,
    pub oflag: i16,
}

#[derive(Clone, Debug, Default)]
pub struct Face {
    pub verts: Vec<usize>,
    pub tag: bool,
    pub hidden: bool,
    pub oflag: i16,
    pub mat: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

impl Mesh {
    pub fn add_vert(&mut self, co: [f32; 3]) -> usize {
        self.verts.push(Vert { co, ..Default::default() });
        self.verts.len() - 1
    }

    /// Add a face, creating any missing edges.
    pub fn add_face(&mut self, verts: &[usize]) -> usize {
        for i in 0..verts.len() {
            self.ensure_edge(verts[i], verts[(i + 1) % verts.len()]);
        }
        self.faces.push(Face { verts: verts.to_vec(), ..Default::default() });
        self.faces.len() - 1
    }

    pub fn edge_index(&self, a: usize, b: usize) -> Option<usize> {
        self.edges.iter().position(|e| (e.v[0] == a && e.v[1] == b) || (e.v[0] == b && e.v[1] == a))
    }

    pub fn ensure_edge(&mut self, a: usize, b: usize) -> usize {
        if let Some(i) = self.edge_index(a, b) {
            return i;
        }
        self.edges.push(Edge { v: [a, b], ..Default::default() });
        self.edges.len() - 1
    }

    /// Newell normal (not normalized; magnitude is twice the area).
    pub fn face_normal(&self, face: usize) -> [f32; 3] {
        let verts = &self.faces[face].verts;
        let mut n = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = self.verts[verts[i]].co;
            let b = self.verts[verts[(i + 1) % verts.len()]].co;
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        n
    }

    /// Signed volume enclosed by the faces (positive for outward
    /// winding of a closed mesh).
    pub fn signed_volume(&self) -> f64 {
        let mut vol = 0.0f64;
        for face in &self.faces {
            for i in 1..face.verts.len().saturating_sub(1) {
                let a = self.verts[face.verts[0]].co;
                let b = self.verts[face.verts[i]].co;
                let c = self.verts[face.verts[i + 1]].co;
                vol += (a[0] as f64 * (b[1] as f64 * c[2] as f64 - b[2] as f64 * c[1] as f64)
                    - a[1] as f64 * (b[0] as f64 * c[2] as f64 - b[2] as f64 * c[0] as f64)
                    + a[2] as f64 * (b[0] as f64 * c[1] as f64 - b[1] as f64 * c[0] as f64))
                    / 6.0;
            }
        }
        vol
    }
}

/// Which side of the plane a point is on, with an epsilon band:
/// -1, 0 (on the plane), or 1. Also returns the signed distance.
/// (`plane_point_test_v3`)
pub fn plane_point_test_v3(plane: &Plane, co: [f32; 3], eps: f32) -> (i32, f32) {
    let f = plane[0] * co[0] + plane[1] * co[1] + plane[2] * co[2] + plane[3];
    let side = if f <= -eps {
        -1
    } else if f >= eps {
        1
    } else {
        0
    };
    (side, f)
}

/* Flag accessors mirroring the upstream wrappers, which hide that one
 * tag bit is reused with different meanings per element type. The
 * algorithm below keeps its scratch state in sets instead, but the
 * accessors are kept as the documented flag semantics. */

/// Mark a vertex as an on-plane ("center") vertex.
pub fn vert_is_center_enable(v: &mut Vert) {
    v.tag = true;
}
pub fn vert_is_center_disable(v: &mut Vert) {
    v.tag = false;
}
pub fn vert_is_center_test(v: &Vert) -> bool {
    v.tag
}

/// Whether two on-plane verts are neighbours in the original face loop
/// (positions `pos_a`/`pos_b` in a loop of length `f_len_orig`).
pub fn vert_pair_adjacent_in_orig_face(pos_a: usize, pos_b: usize, f_len_orig: usize) -> bool {
    let delta = pos_a.abs_diff(pos_b);
    delta == 1 || (f_len_orig > 0 && delta == f_len_orig - 1)
}

/// Mark an edge as eligible for cutting.
pub fn edge_is_cut_enable(e: &mut Edge) {
    e.tag = true;
}
pub fn edge_is_cut_disable(e: &mut Edge) {
    e.tag = false;
}
pub fn edge_is_cut_test(e: &Edge) -> bool {
    e.tag
}

/// Face stack membership uses the tag bit inverted upstream: a face is
/// "in the stack" when its tag is *clear*.
pub fn face_in_stack_enable(f: &mut Face) {
    f.tag = false;
}
pub fn face_in_stack_disable(f: &mut Face) {
    f.tag = true;
}
pub fn face_in_stack_test(f: &Face) -> bool {
    !f.tag
}

/// Parameters of [`bm_mesh_bisect_plane`] (upstream argument order).
#[derive(Clone, Copy, Debug)]
pub struct BisectParams {
    pub plane: Plane,
    pub use_snap_center: bool,
    pub use_tag: bool,
    pub oflag_center: i16,
    pub oflag_new: i16,
    pub eps: f32,
}

/// What a bisect did, for callers/tests (upstream returns void).
#[derive(Clone, Debug, Default)]
pub struct BisectResult {
    /// Vertices created on the plane by edge splits.
    pub new_verts: Vec<usize>,
    /// Faces created by face splits.
    pub new_faces: Vec<usize>,
    /// Edges created along the plane by face splits.
    pub cut_edges: Vec<usize>,
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Split a polygon loop at positions `i < j` into the two sub-loops.
/// Returns `None` when either side would have fewer than 3 verts
/// (adjacent split verts: nothing to cut).
fn split_polygon(verts: &[usize], i: usize, j: usize) -> Option<(Vec<usize>, Vec<usize>)> {
    debug_assert!(i < j && j < verts.len());
    let part_a: Vec<usize> = verts[i..=j].to_vec();
    let mut part_b: Vec<usize> = verts[j..].to_vec();
    part_b.extend_from_slice(&verts[..=i]);
    if part_a.len() < 3 || part_b.len() < 3 {
        return None;
    }
    Some((part_a, part_b))
}

/// Split face `face_idx` between verts `a` and `b` if both are in it and
/// not adjacent there. On success the original face keeps one part, a
/// new face (recorded in `result`) gets the other, and the cut edge is
/// flagged. Returns the new face index.
fn split_face_between(
    mesh: &mut Mesh,
    face_idx: usize,
    a: usize,
    b: usize,
    params: &BisectParams,
    result: &mut BisectResult,
) -> Option<usize> {
    let verts = mesh.faces[face_idx].verts.clone();
    let pos_a = verts.iter().position(|&v| v == a)?;
    let pos_b = verts.iter().position(|&v| v == b)?;
    if pos_a == pos_b {
        return None;
    }
    let (i, j) = if pos_a < pos_b { (pos_a, pos_b) } else { (pos_b, pos_a) };
    let (part_a, part_b) = split_polygon(&verts, i, j)?;
    let parent = mesh.faces[face_idx].clone();
    mesh.faces[face_idx].verts = part_a;
    let mut new_face = parent;
    new_face.verts = part_b;
    if params.oflag_new != 0 {
        new_face.oflag |= params.oflag_new;
    }
    mesh.faces.push(new_face);
    let new_idx = mesh.faces.len() - 1;
    result.new_faces.push(new_idx);
    let e = mesh.ensure_edge(a, b);
    let flags = params.oflag_center | params.oflag_new;
    if flags != 0 {
        mesh.edges[e].oflag |= flags;
    }
    if !result.cut_edges.contains(&e) {
        result.cut_edges.push(e);
    }
    Some(new_idx)
}

/// Split one face along its on-plane ("center") vertices
/// (`bm_face_bisect_verts`). `center` is the set of on-plane verts that
/// were touched by cut edges; `dir_of` gives the plane side of any vert.
fn bm_face_bisect_verts(
    mesh: &mut Mesh,
    face_idx: usize,
    center: &HashSet<usize>,
    dir_of: &dyn Fn(&Mesh, usize) -> i32,
    params: &BisectParams,
    result: &mut BisectResult,
) {
    let verts = mesh.faces[face_idx].verts.clone();
    let f_len_orig = verts.len();
    if f_len_orig < 3 {
        return;
    }
    let dirs: Vec<i32> = verts.iter().map(|&v| dir_of(mesh, v)).collect();
    let mut use_dirs = [false; 3];
    for &d in &dirs {
        use_dirs[(d + 1) as usize] = true;
    }
    // On-plane verts in loop order, with their loop positions.
    let mut split_verts: Vec<usize> = Vec::new();
    let mut pos_of: HashMap<usize, usize> = HashMap::new();
    let mut face_has_center_edge = false;
    for (i, &v) in verts.iter().enumerate() {
        if center.contains(&v) {
            split_verts.push(v);
            pos_of.entry(v).or_insert(i);
            if center.contains(&verts[(i + f_len_orig - 1) % f_len_orig]) {
                face_has_center_edge = true;
            }
        }
    }
    if split_verts.len() <= 1 || !(use_dirs[0] && use_dirs[2]) {
        return;
    }

    if split_verts.len() == 2 {
        // Common case: one cut across the face.
        split_face_between(mesh, face_idx, split_verts[0], split_verts[1], params, result);
        return;
    }

    // Complicated case: the face crosses the plane several times.
    // A center vert is "skipped" (does not toggle inside/outside) when
    // the loop enters and leaves it on the same side.
    let mut skip: HashMap<usize, bool> = HashMap::new();
    for (i, &v) in verts.iter().enumerate() {
        if center.contains(&v) {
            let prev = dirs[(i + f_len_orig - 1) % f_len_orig];
            let next = dirs[(i + 1) % f_len_orig];
            skip.insert(v, (prev ^ next) == 0);
        }
    }
    if face_has_center_edge {
        // Contiguous spans of center verts: if the non-center verts
        // bracketing a span are on the same side, the whole span is
        // skipped (the face only touches the plane there).
        let start = (0..f_len_orig)
            .find(|&i| !center.contains(&verts[i]))
            .unwrap_or(0);
        let mut step = 0;
        while step < f_len_orig {
            let i = (start + step) % f_len_orig;
            let next = (i + 1) % f_len_orig;
            if center.contains(&verts[i]) || !center.contains(&verts[next]) {
                step += 1;
                continue;
            }
            // Span of center verts starts at `next`; find its end.
            let mut end = next;
            while center.contains(&verts[(end + 1) % f_len_orig]) {
                end = (end + 1) % f_len_orig;
            }
            let after = (end + 1) % f_len_orig;
            if (dirs[i] ^ dirs[after]) == 0 {
                let mut k = next;
                loop {
                    skip.insert(verts[k], true);
                    if k == end {
                        break;
                    }
                    k = (k + 1) % f_len_orig;
                }
            }
            step += (end + f_len_orig - i) % f_len_orig + 1;
        }
    }

    // Sort center verts across the face: direction perpendicular to
    // both the face normal and the plane normal.
    let face_no = mesh.face_normal(face_idx);
    let plane_no = [params.plane[0], params.plane[1], params.plane[2]];
    let mut sort_dir = cross(face_no, plane_no);
    let len = dot(sort_dir, sort_dir).sqrt();
    if len <= 0.0 {
        // Face parallel to plane (degenerate here): fall back to the
        // direction between two distinct center verts.
        let co0 = mesh.verts[split_verts[0]].co;
        let mut found = false;
        for &v in &split_verts[1..] {
            let co = mesh.verts[v].co;
            if co != co0 {
                sort_dir = [co0[0] - co[0], co0[1] - co[1], co0[2] - co[2]];
                found = true;
                break;
            }
        }
        if !found {
            return; // No area to speak of; bail out like upstream.
        }
    } else {
        sort_dir = [sort_dir[0] / len, sort_dir[1] / len, sort_dir[2] / len];
    }
    split_verts.sort_by(|&a, &b| {
        let da = dot(sort_dir, mesh.verts[a].co);
        let db = dot(sort_dir, mesh.verts[b].co);
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });

    // Cut between alternate consecutive pairs along the sorted order;
    // `is_inside` tracks whether the segment between a pair lies inside
    // the face.
    let mut face_parts: Vec<usize> = vec![face_idx];
    let mut is_inside = false;
    for pair in split_verts.windows(2) {
        let (va, vb) = (pair[0], pair[1]);
        if face_has_center_edge
            && vert_pair_adjacent_in_orig_face(pos_of[&va], pos_of[&vb], f_len_orig)
        {
            continue;
        }
        if !skip.get(&va).copied().unwrap_or(false) {
            is_inside = !is_inside;
        }
        if !is_inside {
            continue;
        }
        // Find which current part contains both verts.
        let part = face_parts.iter().copied().find(|&f| {
            let vs = &mesh.faces[f].verts;
            vs.contains(&va) && vs.contains(&vb)
        });
        if let Some(part) = part {
            if let Some(new_face) = split_face_between(mesh, part, va, vb, params, result) {
                face_parts.push(new_face);
            }
        }
    }
}

/// Bisect the mesh with a plane (`BM_mesh_bisect_plane`).
pub fn bm_mesh_bisect_plane(mesh: &mut Mesh, params: &BisectParams) -> BisectResult {
    let mut result = BisectResult::default();
    let plane = &params.plane;

    // Edges eligible for cutting, and (for use_tag) the verts they touch
    // plus caller-tagged verts (loose verts).
    let cut_edges: Vec<usize> = mesh
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| !params.use_tag || edge_is_cut_test(e))
        .map(|(i, _)| i)
        .collect();
    let mut considered: HashSet<usize> = HashSet::new();
    if params.use_tag {
        for (i, v) in mesh.verts.iter().enumerate() {
            if v.tag {
                considered.insert(i);
            }
        }
        for &ei in &cut_edges {
            considered.insert(mesh.edges[ei].v[0]);
            considered.insert(mesh.edges[ei].v[1]);
        }
    } else {
        considered.extend(0..mesh.verts.len());
    }

    // Side and distance per considered vert; snap center verts.
    let mut dir: HashMap<usize, i32> = HashMap::new();
    let mut dist: HashMap<usize, f32> = HashMap::new();
    for &vi in &considered {
        let (side, d) = plane_point_test_v3(plane, mesh.verts[vi].co, params.eps);
        dir.insert(vi, side);
        dist.insert(vi, d);
        if side == 0 {
            if params.oflag_center != 0 {
                mesh.verts[vi].oflag |= params.oflag_center;
            }
            if params.use_snap_center {
                let co = mesh.verts[vi].co;
                mesh.verts[vi].co = [
                    co[0] - plane[0] * d,
                    co[1] - plane[1] * d,
                    co[2] - plane[2] * d,
                ];
            }
        }
    }
    let mut center: HashSet<usize> = HashSet::new();
    let mut face_stack: Vec<usize> = Vec::new();
    let mut in_stack: HashSet<usize> = HashSet::new();
    let push_faces_of_vert = |mesh: &Mesh, v: usize, stack: &mut Vec<usize>, seen: &mut HashSet<usize>| {
        for (fi, f) in mesh.faces.iter().enumerate() {
            if f.verts.contains(&v) && seen.insert(fi) {
                stack.push(fi);
            }
        }
    };

    for &ei in &cut_edges {
        let [v0, v1] = mesh.edges[ei].v;
        let side = [dir.get(&v0).copied().unwrap_or(0), dir.get(&v1).copied().unwrap_or(0)];
        if side[0] != 0 && side[1] != 0 && side[0] != side[1] {
            // Edge spans the plane: split it at the crossing.
            let d0 = dist[&v0];
            let d1 = dist[&v1];
            let fac = d0 / (d0 - d1);
            let co0 = mesh.verts[v0].co;
            let co1 = mesh.verts[v1].co;
            let co = [
                co0[0] + fac * (co1[0] - co0[0]),
                co0[1] + fac * (co1[1] - co0[1]),
                co0[2] + fac * (co1[2] - co0[2]),
            ];
            // Faces using this edge need splitting afterwards.
            for (fi, f) in mesh.faces.iter().enumerate() {
                let n = f.verts.len();
                let uses = (0..n).any(|i| {
                    let (a, b) = (f.verts[i], f.verts[(i + 1) % n]);
                    (a == v0 && b == v1) || (a == v1 && b == v0)
                });
                if uses && in_stack.insert(fi) {
                    face_stack.push(fi);
                }
            }
            let v_new = mesh.add_vert(co);
            mesh.verts[v_new].oflag |= params.oflag_new | params.oflag_center;
            // Insert the new vert into every face loop using the edge.
            for f in mesh.faces.iter_mut() {
                let n = f.verts.len();
                for i in 0..n {
                    let (a, b) = (f.verts[i], f.verts[(i + 1) % n]);
                    if (a == v0 && b == v1) || (a == v1 && b == v0) {
                        f.verts.insert(i + 1, v_new);
                        break;
                    }
                }
            }
            // Replace the edge with two; the second half is "new".
            mesh.edges[ei].v = [v0, v_new];
            mesh.edges.push(Edge { v: [v_new, v1], tag: false, oflag: params.oflag_new });
            center.insert(v_new);
            dir.insert(v_new, 0);
            dist.insert(v_new, 0.0);
            result.new_verts.push(v_new);
        } else if side[0] == 0 || side[1] == 0 {
            // An endpoint is on the plane: its faces may need splitting.
            for (k, &v) in [v0, v1].iter().enumerate() {
                if side[k] == 0 && considered.contains(&v) && center.insert(v) {
                    push_faces_of_vert(mesh, v, &mut face_stack, &mut in_stack);
                }
            }
            if side[0] == 0 && side[1] == 0 && params.oflag_center != 0 {
                mesh.edges[ei].oflag |= params.oflag_center;
            }
        }
    }

    // Defined after the cut loop: the loop inserts new center verts
    // into `dir`, which this closure borrows immutably.
    let dir_of = |mesh: &Mesh, v: usize| -> i32 {
        // New split verts are on the plane; anything not precomputed
        // (untagged verts of a tagged face) is tested on demand.
        if let Some(&d) = dir.get(&v) {
            d
        } else {
            plane_point_test_v3(plane, mesh.verts[v].co, params.eps).0
        }
    };
    while let Some(fi) = face_stack.pop() {
        bm_face_bisect_verts(mesh, fi, &center, &dir_of, params, &mut result);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube() -> Mesh {
        let mut m = Mesh::default();
        for co in [
            [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0],
        ] {
            m.add_vert(co);
        }
        for f in [
            [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
            [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7],
        ] {
            m.add_face(&f);
        }
        m
    }

    fn params(plane: Plane) -> BisectParams {
        BisectParams {
            plane,
            use_snap_center: false,
            use_tag: false,
            oflag_center: 1,
            oflag_new: 2,
            eps: 1e-6,
        }
    }

    #[test]
    fn cube_bisect_x0() {
        let mut m = cube();
        let r = bm_mesh_bisect_plane(&mut m, &params([1.0, 0.0, 0.0, 0.0]));
        assert_eq!(r.new_verts.len(), 4);
        assert_eq!(m.verts.len(), 12);
        // 4 side faces split; the x = +/-1 faces are untouched.
        assert_eq!(m.faces.len(), 10);
        assert!((m.signed_volume() - 8.0).abs() < 1e-5);
        for &v in &r.new_verts {
            assert!(m.verts[v].co[0].abs() < 1e-6);
            assert_eq!(m.verts[v].oflag, 3);
        }
        // Watertight: every directed edge has its reverse.
        let mut directed: HashMap<(usize, usize), i32> = HashMap::new();
        for f in &m.faces {
            for i in 0..f.verts.len() {
                *directed.entry((f.verts[i], f.verts[(i + 1) % f.verts.len()])).or_default() += 1;
            }
        }
        for (&(a, b), &n) in &directed {
            assert_eq!(directed.get(&(b, a)), Some(&n), "edge {a}->{b}");
        }
    }

    #[test]
    fn ngon_crossing_plane_repeatedly() {
        // Concave serpentine outline crosses x = 0 four times; the
        // plane is inside the face for y in [-2, -1] and [0, 1] only.
        let mut m = Mesh::default();
        for co in [
            [-2.0, -2.0, 0.0], [2.0, -2.0, 0.0], [2.0, -1.0, 0.0], [-1.0, -1.0, 0.0],
            [-1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0], [-2.0, 1.0, 0.0],
        ] {
            m.add_vert(co);
        }
        m.add_face(&[0, 1, 2, 3, 4, 5, 6, 7]);
        let area_before = {
            let n = m.face_normal(0);
            0.5 * dot(n, n).sqrt()
        };
        bm_mesh_bisect_plane(&mut m, &params([1.0, 0.0, 0.0, 0.0]));
        assert!(m.faces.len() > 1);
        let mut area_after = 0.0;
        for fi in 0..m.faces.len() {
            let n = m.face_normal(fi);
            area_after += 0.5 * dot(n, n).sqrt();
            // No resulting face spans the plane.
            let signs: Vec<i32> = m.faces[fi]
                .verts
                .iter()
                .map(|&v| plane_point_test_v3(&[1.0, 0.0, 0.0, 0.0], m.verts[v].co, 1e-6).0)
                .collect();
            assert!(!(signs.contains(&-1) && signs.contains(&1)), "face {fi} spans plane");
        }
        assert!((area_after - area_before).abs() < 1e-4);
    }

    #[test]
    fn snap_center_and_use_tag() {
        let mut m = cube();
        m.verts[1].co[0] = 1e-7; // within eps of x = 0? no: move near plane
        m.verts[1].co = [0.000_000_5, -1.0, -1.0];
        let mut p = params([1.0, 0.0, 0.0, 0.0]);
        p.use_snap_center = true;
        bm_mesh_bisect_plane(&mut m, &p);
        assert_eq!(m.verts[1].co[0], 0.0);

        // With use_tag and nothing tagged, nothing is cut.
        let mut m = cube();
        let mut p = params([1.0, 0.0, 0.0, 0.0]);
        p.use_tag = true;
        let r = bm_mesh_bisect_plane(&mut m, &p);
        assert!(r.new_verts.is_empty());
        assert_eq!(m.faces.len(), 6);
    }

    #[test]
    fn flag_accessors() {
        let mut v = Vert::default();
        vert_is_center_enable(&mut v);
        assert!(vert_is_center_test(&v));
        vert_is_center_disable(&mut v);
        assert!(!vert_is_center_test(&v));
        let mut f = Face::default();
        face_in_stack_disable(&mut f);
        assert!(!face_in_stack_test(&f));
        face_in_stack_enable(&mut f);
        assert!(face_in_stack_test(&f));
        assert!(vert_pair_adjacent_in_orig_face(0, 4, 5));
        assert!(!vert_pair_adjacent_in_orig_face(0, 2, 5));
    }
}

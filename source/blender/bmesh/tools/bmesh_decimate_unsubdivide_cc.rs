//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_decimate_unsubdivide.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Grid un-subdivide: classify vertices by topology (interior/boundary
//! fan, interior/wire chain), tag an alternating checkerboard of the
//! eligible ones by flood fill, and dissolve the tagged set. Each
//! iteration roughly halves grid density. Duplicate-face checks guard
//! fan dissolves; they run at dissolve time, not when tagging, since
//! topology changes as neighbours dissolve.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_decimate_unsubdivide.cc";
pub const ORIGINAL_LINES: u32 = 573;
pub const STATUS: &str = "written";

/// Vertices with more connected edges than this are never dissolved.
pub const VERT_DISSOLVE_MAX: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertDissolveMethod {
    /// 3/4 manifold edges: clip ears of connected faces, then join.
    InteriorFan,
    /// 2 manifold edges sharing the same 2 faces: join the edges.
    InteriorChain,
    /// 1 manifold + 2 boundary edges: clip ears, then join.
    BoundaryFan,
    /// 2 wire edges: join them.
    WireChain,
}

#[derive(Clone, Debug)]
pub struct Vert {
    pub co: [f32; 3],
    pub tag: bool,
    pub alive: bool,
}
impl Default for Vert {
    fn default() -> Self {
        Self { co: [0.0; 3], tag: false, alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub v: [usize; 2],
    pub alive: bool,
}
impl Default for Edge {
    fn default() -> Self {
        Self { v: [0, 0], alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub alive: bool,
}
impl Default for Face {
    fn default() -> Self {
        Self { verts: Vec::new(), alive: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

impl Mesh {
    fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && e.v.contains(&v))
            .map(|(ei, _)| ei)
            .collect()
    }

    fn edge_face_count(&self, e: usize) -> usize {
        let [a, b] = self.edges[e].v;
        self.faces
            .iter()
            .filter(|f| {
                f.alive && {
                    let n = f.verts.len();
                    (0..n).any(|i| {
                        let (x, y) = (f.verts[i], f.verts[(i + 1) % n]);
                        (x == a && y == b) || (x == b && y == a)
                    })
                }
            })
            .count()
    }

    fn other_vert(&self, e: usize, v: usize) -> usize {
        if self.edges[e].v[0] == v {
            self.edges[e].v[1]
        } else {
            self.edges[e].v[0]
        }
    }

    fn edge_exists(&self, a: usize, b: usize) -> Option<usize> {
        self.edges
            .iter()
            .enumerate()
            .find(|(_, e)| e.alive && (e.v == [a, b] || e.v == [b, a]))
            .map(|(ei, _)| ei)
    }

    /// Faces around `v`, as `(face, corner)` pairs (one per face).
    fn vert_loops(&self, v: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            if f.alive {
                if let Some(ci) = f.verts.iter().position(|&x| x == v) {
                    out.push((fi, ci));
                }
            }
        }
        out
    }

    fn face_exists_with_verts(&self, verts: &[usize]) -> bool {
        let mut want = verts.to_vec();
        want.sort_unstable();
        self.faces.iter().any(|f| {
            if !f.alive || f.verts.len() != want.len() {
                return false;
            }
            let mut have = f.verts.clone();
            have.sort_unstable();
            have == want
        })
    }

    /// The corners around `v` already form a whole face.
    fn fan_makes_double_whole_face(&self, v: usize, loops: &[(usize, usize)]) -> bool {
        let mut ear_edges: Vec<[usize; 2]> = Vec::new();
        for &(fi, ci) in loops {
            let face = &self.faces[fi];
            let n = face.verts.len();
            let prev = face.verts[(ci + n - 1) % n];
            let next = face.verts[(ci + 1) % n];
            if n > 3 {
                if self.edge_exists(prev, next).is_none() {
                    return false;
                }
                if ear_edges.len() == VERT_DISSOLVE_MAX {
                    return false;
                }
                ear_edges.push([prev, next]);
            } else {
                ear_edges.push([next, face.verts[(ci + 2) % n]]);
            }
        }
        if ear_edges.len() >= 3 {
            // A face using exactly these edges already exists?
            let mut verts: Vec<usize> = ear_edges.iter().flatten().copied().collect();
            verts.sort_unstable();
            verts.dedup();
            if verts.len() == ear_edges.len() && self.face_exists_with_verts(&verts) {
                let _ = v;
                return true;
            }
        }
        false
    }

    /// Splitting an ear would duplicate an existing face.
    fn fan_makes_double_with_existing(&self, loops: &[(usize, usize)]) -> bool {
        for &(fi, ci) in loops {
            let face = &self.faces[fi];
            let n = face.verts.len();
            if n > 3 {
                let ear = [
                    face.verts[(ci + n - 1) % n],
                    face.verts[ci],
                    face.verts[(ci + 1) % n],
                ];
                // The ear triangle already exists as a face, or the
                // remainder would duplicate one.
                let remainder: Vec<usize> = face
                    .verts
                    .iter()
                    .copied()
                    .filter(|&x| x != face.verts[ci])
                    .collect();
                if self.face_exists_with_verts(&ear)
                    || (remainder.len() >= 3 && self.face_exists_with_verts(&remainder))
                {
                    return true;
                }
            }
        }
        false
    }

    /// Faces around `v` would collapse onto each other.
    fn fan_makes_double_with_self(&self, loops: &[(usize, usize)]) -> bool {
        let mut big: Vec<(usize, usize)> = loops
            .iter()
            .copied()
            .filter(|&(fi, _)| self.faces[fi].verts.len() > 3)
            .collect();
        if big.len() < 2 {
            return false;
        }
        big.sort_by_key(|&(fi, _)| self.faces[fi].verts.len());
        // Canonical form of a face with `v` removed: rotate to the
        // smallest vertex, direction by the smaller neighbour.
        let canonical = |fi: usize, ci: usize| -> Vec<usize> {
            let face = &self.faces[fi];
            let n = face.verts.len();
            let verts: Vec<usize> =
                (1..n).map(|k| face.verts[(ci + k) % n]).collect();
            let m = verts.len();
            let i_min = (0..m).min_by_key(|&i| verts[i]).unwrap();
            let step = if verts[(i_min + 1) % m] < verts[(i_min + m - 1) % m] {
                1isize
            } else {
                -1
            };
            (0..m)
                .map(|k| {
                    verts[(i_min as isize + step * k as isize).rem_euclid(m as isize)
                        as usize]
                })
                .collect()
        };
        for i in 0..big.len() {
            for j in i + 1..big.len() {
                if self.faces[big[i].0].verts.len() == self.faces[big[j].0].verts.len()
                    && canonical(big[i].0, big[i].1) == canonical(big[j].0, big[j].1)
                {
                    return true;
                }
            }
        }
        false
    }

    /// Classify `v`; with `check_for_duplicates`, also run the
    /// duplicate-face guards and return the surrounding loops.
    fn dissolve_test(
        &self,
        v: usize,
        check_for_duplicates: bool,
    ) -> Option<(VertDissolveMethod, Vec<(usize, usize)>)> {
        let edges = self.vert_edges(v);
        let (mut boundary, mut manifold, mut wire) = (0, 0, 0);
        let mut boundary_edges: Vec<usize> = Vec::new();
        for &e in &edges {
            match self.edge_face_count(e) {
                1 => {
                    boundary += 1;
                    boundary_edges.push(e);
                }
                2 => manifold += 1,
                0 => wire += 1,
                _ => return None,
            }
            if edges.len() > VERT_DISSOLVE_MAX {
                return None;
            }
        }
        let tot = edges.len();
        if (tot == 4 && boundary == 0 && manifold == 4)
            || (tot == 3 && boundary == 0 && manifold == 3)
        {
            let loops = self.vert_loops(v);
            if check_for_duplicates
                && (self.fan_makes_double_whole_face(v, &loops)
                    || self.fan_makes_double_with_existing(&loops)
                    || self.fan_makes_double_with_self(&loops))
            {
                return None;
            }
            return Some((VertDissolveMethod::InteriorFan, loops));
        }
        if tot == 3 && boundary == 2 && manifold == 1 {
            let loops = self.vert_loops(v);
            if check_for_duplicates {
                // A spanning edge with a face would let the dissolve
                // remove other vertices; reject (upstream does too).
                let a = self.other_vert(boundary_edges[0], v);
                let b = self.other_vert(boundary_edges[1], v);
                if let Some(e_span) = self.edge_exists(a, b) {
                    if self.edge_face_count(e_span) > 0 {
                        return None;
                    }
                }
                if self.fan_makes_double_with_existing(&loops)
                    || self.fan_makes_double_with_self(&loops)
                {
                    return None;
                }
            }
            return Some((VertDissolveMethod::BoundaryFan, loops));
        }
        if tot == 2 && wire == 2 {
            return Some((VertDissolveMethod::WireChain, Vec::new()));
        }
        if tot == 2 && manifold == 2 {
            return Some((VertDissolveMethod::InteriorChain, Vec::new()));
        }
        None
    }

    fn vert_collapse_edge(&mut self, v: usize) -> bool {
        let edges = self.vert_edges(v);
        if edges.len() != 2 {
            return false;
        }
        let ends = [self.other_vert(edges[0], v), self.other_vert(edges[1], v)];
        if ends[0] == ends[1] {
            return false;
        }
        for face in &mut self.faces {
            if face.alive {
                if let Some(pos) = face.verts.iter().position(|&x| x == v) {
                    face.verts.remove(pos);
                    if face.verts.len() < 3 {
                        face.alive = false;
                    }
                }
            }
        }
        self.edges[edges[0]].alive = false;
        self.edges[edges[1]].alive = false;
        self.verts[v].alive = false;
        if self.edge_exists(ends[0], ends[1]).is_none() {
            self.edges.push(Edge { v: ends, alive: true });
        }
        true
    }

    /// Dissolve `v` (and only `v`), re-testing first.
    fn dissolve_fan_or_chain(&mut self, v: usize) -> bool {
        let Some((method, loops)) = self.dissolve_test(v, true) else {
            return false;
        };
        match method {
            VertDissolveMethod::WireChain | VertDissolveMethod::InteriorChain => {
                self.vert_collapse_edge(v)
            }
            VertDissolveMethod::BoundaryFan | VertDissolveMethod::InteriorFan => {
                // Clip ears: each face with >3 sides splits into the
                // ear triangle at `v` and the remainder without `v`.
                let mut ear_faces: Vec<usize> = Vec::new();
                for (fi, ci) in loops {
                    let face = self.faces[fi].clone();
                    let n = face.verts.len();
                    if n > 3 {
                        let ear = vec![
                            face.verts[(ci + n - 1) % n],
                            v,
                            face.verts[(ci + 1) % n],
                        ];
                        let remainder: Vec<usize> =
                            face.verts.iter().copied().filter(|&x| x != v).collect();
                        self.faces[fi].verts = remainder;
                        self.faces.push(Face { verts: ear, alive: true });
                        ear_faces.push(self.faces.len() - 1);
                    } else {
                        ear_faces.push(fi);
                    }
                }
                // Join the ear triangles around `v` into one face of
                // neighbour vertices, in fan order.
                let mut ring: Vec<usize> = Vec::new();
                if let Some(&first) = ear_faces.first() {
                    let face = &self.faces[first];
                    let ci = face.verts.iter().position(|&x| x == v).unwrap();
                    let n = face.verts.len();
                    ring.push(face.verts[(ci + n - 1) % n]);
                    let mut current = face.verts[(ci + n - 1) % n];
                    loop {
                        // Face whose prev-corner is `current` gives next.
                        let mut next = None;
                        for &fi in &ear_faces {
                            let f = &self.faces[fi];
                            let m = f.verts.len();
                            if let Some(c) = f.verts.iter().position(|&x| x == v) {
                                if f.verts[(c + m - 1) % m] == current {
                                    next = Some(f.verts[(c + 1) % m]);
                                    break;
                                }
                            }
                        }
                        match next {
                            Some(nx) if nx != ring[0] && !ring.contains(&nx) => {
                                ring.push(nx);
                                current = nx;
                            }
                            _ => break,
                        }
                        if ring.len() > ear_faces.len() + 1 {
                            break;
                        }
                    }
                }
                for fi in ear_faces {
                    self.faces[fi].alive = false;
                }
                // Edges incident to `v` die with it; ring edges are
                // created where missing.
                for e in self.vert_edges(v) {
                    self.edges[e].alive = false;
                }
                self.verts[v].alive = false;
                if ring.len() >= 3 {
                    let n = ring.len();
                    for i in 0..n {
                        let (a, b) = (ring[i], ring[(i + 1) % n]);
                        if self.edge_exists(a, b).is_none() {
                            self.edges.push(Edge { v: [a, b], alive: true });
                        }
                    }
                    self.faces.push(Face { verts: ring, alive: true });
                }
                true
            }
        }
    }

    /// `BM_mesh_decimate_unsubdivide_ex`. With `tag_only`, only
    /// caller-tagged vertices are eligible; otherwise all are.
    /// Returns vertices dissolved per iteration.
    pub fn decimate_unsubdivide_ex(
        &mut self,
        iterations: i32,
        tag_only: bool,
    ) -> Vec<usize> {
        if !tag_only {
            for v in &mut self.verts {
                v.tag = true;
            }
        }
        // Tag values in the element index upstream.
        const DO_COLLAPSE: i32 = -1;
        const INIT: i32 = 0;
        const IGNORE: i32 = 1;

        let mut dissolved_per_iter = Vec::new();
        for _ in 0..iterations {
            let mut index = vec![IGNORE; self.verts.len()];
            for v in 0..self.verts.len() {
                if self.verts[v].alive
                    && self.verts[v].tag
                    && self.dissolve_test(v, false).is_some()
                {
                    index[v] = INIT;
                }
            }
            let mut marked = false;
            for v in 0..self.verts.len() {
                if index[v] != INIT {
                    continue;
                }
                index[v] = IGNORE;
                let mut ignore = vec![v];
                loop {
                    let collapse =
                        tag_untagged_neighbors(self, &ignore, DO_COLLAPSE, &mut index);
                    if collapse.is_empty() {
                        break;
                    }
                    marked = true;
                    ignore =
                        tag_untagged_neighbors(self, &collapse, IGNORE, &mut index);
                    if ignore.is_empty() {
                        break;
                    }
                }
            }
            if !marked {
                break;
            }
            let mut dissolved = 0;
            for v in 0..index.len() {
                if index[v] == DO_COLLAPSE && self.verts[v].alive {
                    if self.dissolve_fan_or_chain(v) {
                        dissolved += 1;
                    }
                }
            }
            dissolved_per_iter.push(dissolved);
        }
        dissolved_per_iter
    }

    /// `BM_mesh_decimate_unsubdivide`.
    pub fn decimate_unsubdivide(&mut self, iterations: i32) -> Vec<usize> {
        self.decimate_unsubdivide_ex(iterations, false)
    }

    pub fn alive_faces(&self) -> usize {
        self.faces.iter().filter(|f| f.alive).count()
    }
    pub fn alive_verts(&self) -> usize {
        self.verts.iter().filter(|v| v.alive).count()
    }
}

/// Tag untagged neighbours of `start` with `desired` (the opposite
/// sign of the start verts' tag), returning the newly tagged.
fn tag_untagged_neighbors(
    mesh: &Mesh,
    start: &[usize],
    desired: i32,
    index: &mut [i32],
) -> Vec<usize> {
    let mut tagged = Vec::new();
    for &v in start {
        debug_assert_eq!(index[v], -desired);
        for e in mesh.vert_edges(v) {
            let other = mesh.other_vert(e, v);
            if index[other] == 0 {
                index[other] = desired;
                tagged.push(other);
            }
        }
    }
    tagged
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(n: usize) -> Mesh {
        // (n+1)x(n+1) vertex grid of quads.
        let mut mesh = Mesh::default();
        for y in 0..=n {
            for x in 0..=n {
                mesh.verts.push(Vert {
                    co: [x as f32, y as f32, 0.0],
                    ..Default::default()
                });
            }
        }
        let w = n + 1;
        for y in 0..n {
            for x in 0..n {
                let a = y * w + x;
                mesh.faces.push(Face {
                    verts: vec![a, a + 1, a + w + 1, a + w],
                    alive: true,
                });
            }
        }
        for f in &mesh.faces.clone() {
            for i in 0..4 {
                let e = [f.verts[i], f.verts[(i + 1) % 4]];
                if mesh.edge_exists(e[0], e[1]).is_none() {
                    mesh.edges.push(Edge { v: e, alive: true });
                }
            }
        }
        mesh
    }

    #[test]
    fn unsubdivide_reduces_grid() {
        let mut mesh = grid(4);
        let (verts_before, faces_before) = (mesh.alive_verts(), mesh.alive_faces());
        let dissolved = mesh.decimate_unsubdivide(1);
        assert_eq!(dissolved.len(), 1);
        assert!(dissolved[0] > 0);
        assert!(mesh.alive_verts() < verts_before);
        assert!(mesh.alive_faces() < faces_before);
    }

    #[test]
    fn single_quad_untouched() {
        let mut mesh = grid(1);
        let dissolved = mesh.decimate_unsubdivide(1);
        assert!(dissolved.is_empty() || dissolved[0] == 0);
        assert_eq!(mesh.alive_faces(), 1);
    }
}

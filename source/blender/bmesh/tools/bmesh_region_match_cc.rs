// Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_region_match.cc`.
// Upstream commit: 7d892b4e. Status: written (written, unverified).
// Given a contiguous face region, find topologically matching
// regions elsewhere in the mesh. A pivot edge near the region's
// topological center seeds two lock-step "UID walks" (source region
// isolated by tags, candidate anywhere); vertices/faces get
// order-independent connectivity hashes that are rehashed each pass,
// and face groups with equal UIDs advance together. A fast per-vertex
// hash pre-filters candidate pivot edges.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_region_match.cc";
pub const ORIGINAL_LINES: u32 = 1410;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

type Uid = usize;
const PRIME_VERT_INIT: Uid = 100_003;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_count: usize,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<usize>>,
}

impl Mesh {
    fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.contains(&v))
            .map(|(ei, _)| ei)
            .collect()
    }

    fn other_vert(&self, e: usize, v: usize) -> usize {
        if self.edges[e][0] == v {
            self.edges[e][1]
        } else {
            self.edges[e][0]
        }
    }

    fn edge_faces(&self, e: usize) -> Vec<usize> {
        let [a, b] = self.edges[e];
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                let n = f.len();
                (0..n).any(|i| {
                    let (x, y) = (f[i], f[(i + 1) % n]);
                    (x == a && y == b) || (x == b && y == a)
                })
            })
            .map(|(fi, _)| fi)
            .collect()
    }

    fn vert_faces(&self, v: usize) -> Vec<usize> {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.contains(&v))
            .map(|(fi, _)| fi)
            .collect()
    }

    fn face_edge_neighbours(&self, f: usize) -> Vec<usize> {
        let face = &self.faces[f];
        let n = face.len();
        let mut out = Vec::new();
        for i in 0..n {
            let (a, b) = (face[i], face[(i + 1) % n]);
            for (fi, other) in self.faces.iter().enumerate() {
                if fi == f {
                    continue;
                }
                let m = other.len();
                if (0..m).any(|j| {
                    let (x, y) = (other[j], other[(j + 1) % m]);
                    (x == a && y == b) || (x == b && y == a)
                }) {
                    out.push(fi);
                }
            }
        }
        out
    }
}

/// One lock-step walker over a region candidate.
struct UidWalk<'a> {
    mesh: &'a Mesh,
    /// Stack of face-step groups (front = most recent).
    faces_step: Vec<Vec<usize>>,
    verts_uid: HashMap<usize, Uid>,
    faces_uid: HashMap<usize, Uid>,
    /// Isolate search to tagged faces (source region).
    use_face_isolate: bool,
    face_tag: &'a HashSet<usize>,
    pass: Uid,
}

impl<'a> UidWalk<'a> {
    fn new(mesh: &'a Mesh, face_tag: &'a HashSet<usize>) -> Self {
        Self {
            mesh,
            faces_step: Vec::new(),
            verts_uid: HashMap::new(),
            faces_uid: HashMap::new(),
            use_face_isolate: false,
            face_tag,
            pass: 1,
        }
    }

    fn clear(&mut self) {
        self.faces_step.clear();
        self.verts_uid.clear();
        self.faces_uid.clear();
        self.use_face_isolate = false;
        self.pass = 1;
    }

    fn face_test(&self, f: usize) -> bool {
        !self.use_face_isolate || self.face_tag.contains(&f)
    }

    fn calc_vert_uid(&self, v: usize) -> Uid {
        let mut uid = self.pass.wrapping_mul(1031);
        let mut tot = 0usize;
        for e in self.mesh.vert_edges(v) {
            let other = self.mesh.other_vert(e, v);
            if let Some(&uid_other) = self.verts_uid.get(&other) {
                uid ^= uid_other.wrapping_mul(7);
                tot += 1;
            }
        }
        uid ^= tot.wrapping_mul(43);
        let mut tot = 0usize;
        for f in self.mesh.vert_faces(v) {
            if let Some(&uid_other) = self.faces_uid.get(&f) {
                uid ^= uid_other.wrapping_mul(13);
                tot += 1;
            }
        }
        uid ^= tot.wrapping_mul(53);
        uid
    }

    fn calc_face_uid(&self, f: usize) -> Uid {
        let mut uid = self
            .pass
            .wrapping_mul(self.mesh.faces[f].len())
            .wrapping_mul(1013);
        for &v in &self.mesh.faces[f] {
            if let Some(&uid_other) = self.verts_uid.get(&v) {
                uid ^= uid_other.wrapping_mul(11);
            }
        }
        for other in self.mesh.face_edge_neighbours(f) {
            if let Some(&uid_other) = self.faces_uid.get(&other) {
                uid ^= uid_other.wrapping_mul(17);
            }
        }
        uid
    }

    /// Rehash all known verts/faces, delaying updates to avoid a
    /// feedback loop within the pass.
    fn rehash(&mut self) {
        let verts: Vec<usize> = self.verts_uid.keys().copied().collect();
        let new_uids: Vec<Uid> = verts.iter().map(|&v| self.calc_vert_uid(v)).collect();
        for (v, uid) in verts.into_iter().zip(new_uids) {
            self.verts_uid.insert(v, uid);
        }
        let faces: Vec<usize> = self.faces_uid.keys().copied().collect();
        let new_uids: Vec<Uid> = faces.iter().map(|&f| self.calc_face_uid(f)).collect();
        for (f, uid) in faces.into_iter().zip(new_uids) {
            self.faces_uid.insert(f, uid);
        }
    }

    fn rehash_facelinks(&mut self, faces: &[usize], is_init: bool) {
        let uids: Vec<Uid> = faces.iter().map(|&f| self.calc_face_uid(f)).collect();
        for (&f, uid) in faces.iter().zip(uids) {
            if is_init {
                self.faces_uid.insert(f, uid);
            } else if let Some(slot) = self.faces_uid.get_mut(&f) {
                *slot = uid;
            }
        }
    }

    fn vert_is_uid_connect(&self, v: usize) -> bool {
        self.mesh
            .vert_edges(v)
            .iter()
            .any(|&e| self.verts_uid.contains_key(&self.mesh.other_vert(e, v)))
    }

    /// Add a pass of faces: register them, discover new verts and the
    /// next face-step group.
    fn pass_add(&mut self, faces_pass: &[usize]) {
        self.rehash_facelinks(faces_pass, true);
        let mut verts_new: HashMap<usize, Uid> = HashMap::new();
        let mut faces_next: Vec<usize> = Vec::new();
        for &f in faces_pass {
            for &v in &self.mesh.faces[f] {
                if !self.verts_uid.contains_key(&v)
                    && !verts_new.contains_key(&v)
                    && self.vert_is_uid_connect(v)
                {
                    let uid = self.calc_vert_uid(v);
                    verts_new.insert(v, uid);
                }
            }
            for other in self.mesh.face_edge_neighbours(f) {
                if !self.faces_uid.contains_key(&other)
                    && !faces_next.contains(&other)
                    && self.face_test(other)
                {
                    faces_next.push(other);
                }
            }
        }
        self.faces_step.push(faces_next);
        self.verts_uid.extend(verts_new);
        self.rehash_facelinks(faces_pass, false);
        self.pass += 1;
    }

    /// Seed from an edge: its faces, grouped by length, become the
    /// first passes. Returns the number of passes.
    fn init_from_edge(&mut self, e: usize) -> usize {
        let mut faces: Vec<usize> = self
            .mesh
            .edge_faces(e)
            .into_iter()
            .filter(|&f| self.face_test(f))
            .collect();
        faces.sort_by_key(|&f| self.mesh.faces[f].len());
        let [v1, v2] = self.mesh.edges[e];
        self.verts_uid.insert(v1, PRIME_VERT_INIT);
        self.verts_uid.insert(v2, PRIME_VERT_INIT);
        let mut passes = 0;
        let mut i = 0;
        while i < faces.len() {
            let len = self.mesh.faces[faces[i]].len();
            let start = i;
            while i < faces.len() && self.mesh.faces[faces[i]].len() == len {
                i += 1;
            }
            self.pass_add(&faces[start..i]);
            passes += 1;
        }
        passes
    }

    /// Group a face-step's faces by current UID, sorted by UID.
    /// Faces already absorbed by another pass are dropped.
    fn facestep_begin(&self, step: &[usize]) -> Vec<(Uid, Vec<usize>)> {
        let mut by_uid: HashMap<Uid, Vec<usize>> = HashMap::new();
        for &f in step {
            if !self.faces_uid.contains_key(&f) {
                by_uid.entry(self.calc_face_uid(f)).or_default().push(f);
            }
        }
        let mut items: Vec<(Uid, Vec<usize>)> = by_uid.into_iter().collect();
        items.sort_by_key(|(uid, _)| *uid);
        items
    }
}

/// Match a candidate region starting at `e_dst` against the source
/// region starting at `e_src`. Returns the matched faces.
fn region_match_pair(
    mesh: &Mesh,
    face_tag: &HashSet<usize>,
    e_src: usize,
    e_dst: usize,
    faces_src_len: usize,
) -> Option<Vec<usize>> {
    debug_assert_ne!(e_src, e_dst);
    let mut w_src = UidWalk::new(mesh, face_tag);
    let mut w_dst = UidWalk::new(mesh, face_tag);
    w_src.use_face_isolate = true;
    if w_src.init_from_edge(e_src) != w_dst.init_from_edge(e_dst) {
        return None;
    }

    let mut found = w_dst.faces_uid.len() == faces_src_len;
    while !found {
        let mut ok = false;
        // Lock-step over face-step groups (most recent first, as
        // upstream's list head). Groups are consumed from the front
        // of each walker's stack; new groups push onto the end and
        // are handled next round.
        let src_steps = std::mem::take(&mut w_src.faces_step);
        let dst_steps = std::mem::take(&mut w_dst.faces_step);
        debug_assert_eq!(src_steps.len(), dst_steps.len());
        for (step_src, step_dst) in src_steps.iter().zip(dst_steps.iter()) {
            if step_src.is_empty() {
                continue;
            }
            let items_src = w_src.facestep_begin(step_src);
            let items_dst = w_dst.facestep_begin(step_dst);
            if items_src.is_empty() || items_dst.is_empty() {
                continue;
            }
            let mut dst_iter = items_dst.iter().peekable();
            for (uid_src, list_src) in &items_src {
                while let Some((uid_dst, _)) = dst_iter.peek() {
                    if uid_dst < uid_src {
                        dst_iter.next();
                    } else {
                        break;
                    }
                }
                match dst_iter.peek() {
                    Some((uid_dst, list_dst))
                        if uid_dst == uid_src && list_src.len() <= list_dst.len() =>
                    {
                        if list_src.len() == list_dst.len() {
                            w_src.pass_add(list_src);
                            w_dst.pass_add(list_dst);
                            ok = true;
                        }
                    }
                    _ => {
                        // Target has fewer faces than source here:
                        // the regions don't match.
                        ok = false;
                        break;
                    }
                }
            }
        }
        if !ok {
            break;
        }
        found = w_dst.faces_uid.len() == faces_src_len;
        if !found {
            w_src.rehash();
            w_dst.rehash();
        }
    }

    if found {
        Some(w_dst.faces_uid.keys().copied().collect())
    } else {
        None
    }
}

/// Tag region elements as visited; returns vertex count when asked.
fn face_array_visit(
    mesh: &Mesh,
    faces: &[usize],
    vert_tag: &mut HashSet<usize>,
    edge_tag: &mut HashSet<usize>,
    face_tag: Option<&mut HashSet<usize>>,
) -> usize {
    let mut verts_len = 0;
    for &f in faces {
        let face = &mesh.faces[f];
        let n = face.len();
        for i in 0..n {
            if vert_tag.insert(face[i]) {
                verts_len += 1;
            }
            if let Some(e) = mesh
                .edges
                .iter()
                .position(|e| {
                    *e == [face[i], face[(i + 1) % n]]
                        || *e == [face[(i + 1) % n], face[i]]
                })
            {
                edge_tag.insert(e);
            }
        }
    }
    if let Some(face_tag) = face_tag {
        for &f in faces {
            face_tag.insert(f);
        }
    }
    verts_len
}

fn edge_is_region_boundary(mesh: &Mesh, e: usize, face_tag: &HashSet<usize>) -> bool {
    let faces = mesh.edge_faces(e);
    if faces.len() > 1 {
        faces.iter().any(|f| !face_tag.contains(f))
    } else {
        true
    }
}

fn vert_boundary_id(mesh: &Mesh, v: usize, face_tag: &HashSet<usize>) -> i64 {
    let mut id: i64 = 103;
    let mut tot = 0i64;
    for f in mesh.vert_faces(v) {
        let face = &mesh.faces[f];
        let n = face.len();
        let ci = face.iter().position(|&x| x == v).unwrap();
        let edge_of = |a: usize, b: usize| {
            mesh.edges
                .iter()
                .position(|e| *e == [a, b] || *e == [b, a])
        };
        let is_boundary = [face[(ci + n - 1) % n], face[(ci + 1) % n]]
            .iter()
            .any(|&other| {
                edge_of(v, other)
                    .map(|e| edge_is_region_boundary(mesh, e, face_tag))
                    .unwrap_or(true)
            });
        id ^= face.len() as i64 * if is_boundary { 7 } else { 13 };
        tot += 1;
    }
    id ^= tot * 131;
    if id == 0 {
        1
    } else {
        id.abs()
    }
}

fn vert_pass_id(
    mesh: &Mesh,
    gh: &HashMap<usize, i64>,
    v: usize,
    vert_tag: &HashSet<usize>,
    edge_tag: &HashSet<usize>,
    face_tag: &HashSet<usize>,
) -> i64 {
    let (mut tot, mut sum_face_len, mut sum_id) = (0i64, 0i64, 0i64);
    for e in mesh.vert_edges(v) {
        if !edge_tag.contains(&e) {
            continue;
        }
        let other = mesh.other_vert(e, v);
        if !vert_tag.contains(&other) {
            continue;
        }
        let other_id = gh.get(&other).copied().unwrap_or(0);
        if other_id > 0 {
            sum_id += other_id;
            tot += 1;
            for f in mesh.edge_faces(e) {
                if face_tag.contains(&f) {
                    sum_face_len += mesh.faces[f].len() as i64;
                }
            }
        }
    }
    let mut id = tot * 23;
    id ^= sum_face_len * 31;
    id ^= sum_id;
    if id == 0 {
        id = 1;
    }
    id.abs()
}

/// Find the innermost edge of the region (pivot), and its depth from
/// the boundary. Region verts/edges/faces must be tagged.
fn pivot_edge_find(
    mesh: &Mesh,
    faces_region: &[usize],
    verts_region_len: usize,
    vert_tag: &HashSet<usize>,
    edge_tag: &HashSet<usize>,
    face_tag: &HashSet<usize>,
) -> (Option<usize>, usize) {
    let mut gh: HashMap<usize, i64> = HashMap::new();
    let mut queue_prev: Vec<usize> = Vec::new();
    let mut queue_next: Vec<usize> = Vec::new();
    let mut used = 0usize;
    let mut fallback = None;

    for &f in faces_region {
        let face = &mesh.faces[f];
        let n = face.len();
        for i in 0..n {
            let (a, b) = (face[i], face[(i + 1) % n]);
            let Some(e) = mesh
                .edges
                .iter()
                .position(|e| *e == [a, b] || *e == [b, a])
            else {
                continue;
            };
            if edge_is_region_boundary(mesh, e, face_tag) {
                for v in [a, b] {
                    if !gh.contains_key(&v) {
                        gh.insert(v, vert_boundary_id(mesh, v, face_tag));
                        queue_prev.push(v);
                        used += 1;
                    }
                }
            } else {
                fallback = Some(e);
            }
        }
    }

    let mut pass = 0usize;
    while !queue_prev.is_empty() {
        while let Some(v) = queue_prev.pop() {
            for e in mesh.vert_edges(v) {
                if !edge_tag.contains(&e) {
                    continue;
                }
                let other = mesh.other_vert(e, v);
                if vert_tag.contains(&other) && !gh.contains_key(&other) {
                    let id = -vert_pass_id(mesh, &gh, other, vert_tag, edge_tag, face_tag);
                    gh.insert(other, id);
                    queue_next.push(other);
                    used += 1;
                }
            }
        }
        for &v in &queue_next {
            if let Some(id) = gh.get_mut(&v) {
                *id = -*id;
            }
        }
        std::mem::swap(&mut queue_prev, &mut queue_next);
        pass += 1;
        if used == verts_region_len {
            break;
        }
    }

    let use_best = |gh: &HashMap<usize, i64>,
                    e_test: usize,
                    best: &mut Option<usize>,
                    best_id: &mut [i64; 2]| {
        let mut test_id = [
            gh.get(&mesh.edges[e_test][0]).copied().unwrap_or(0),
            gh.get(&mesh.edges[e_test][1]).copied().unwrap_or(0),
        ];
        test_id.sort_unstable();
        if best.is_none()
            || (best_id[0], best_id[1]) < (test_id[0], test_id[1])
        {
            *best_id = test_id;
            *best = Some(e_test);
        }
    };

    let mut pivot = None;
    if queue_prev.len() >= 2 {
        // Interior verts of the last pass: best edge between them.
        let last_pass: HashSet<usize> = queue_prev.iter().copied().collect();
        let mut best = None;
        let mut best_id = [0i64; 2];
        for &v in &queue_prev {
            for e in mesh.vert_edges(v) {
                if edge_tag.contains(&e)
                    && last_pass.contains(&mesh.other_vert(e, v))
                {
                    use_best(&gh, e, &mut best, &mut best_id);
                }
            }
        }
        pivot = best;
    }
    if pivot.is_none() && !queue_prev.is_empty() {
        // Best single edge from the last pass, stepping back a pass.
        pass = pass.saturating_sub(1);
        let mut best = None;
        let mut best_id = [0i64; 2];
        for &v in &queue_prev {
            for e in mesh.vert_edges(v) {
                if edge_tag.contains(&e)
                    && vert_tag.contains(&mesh.other_vert(e, v))
                {
                    use_best(&gh, e, &mut best, &mut best_id);
                }
            }
        }
        pivot = best;
    }
    if pivot.is_none() {
        pivot = fallback;
        pass = 0;
    }
    (pivot, pass)
}

/// Fast per-vertex connectivity hash, diffused `depth` passes.
fn vert_fasthash_create(mesh: &Mesh, depth: usize) -> Vec<usize> {
    let single = |v: usize| -> usize {
        let (mut e_num, mut f_num, mut l_num) = (0usize, 0usize, 0usize);
        for e in mesh.vert_edges(v) {
            let faces = mesh.edge_faces(e);
            if !faces.is_empty() {
                e_num += 1;
                for f in faces {
                    f_num += 1;
                    l_num += mesh.faces[f].len();
                }
            }
        }
        (e_num * 7) ^ ((f_num * 31).wrapping_mul(l_num * 61))
    };
    let mut id_prev: Vec<usize> = (0..mesh.vert_count).map(single).collect();
    for _ in 0..depth {
        let mut id_curr = id_prev.clone();
        for e in &mesh.edges {
            if !mesh.edge_faces(mesh.edges.iter().position(|x| x == e).unwrap()).is_empty() {
                id_curr[e[0]] = id_curr[e[0]].wrapping_add(id_prev[e[1]]);
                id_curr[e[1]] = id_curr[e[1]].wrapping_add(id_prev[e[0]]);
            }
        }
        id_prev = id_curr;
    }
    id_prev
}

fn fasthash_edge_is_match(fm: &[usize], mesh: &Mesh, e_a: usize, e_b: usize) -> bool {
    let order = |e: usize| {
        let mut pair = [fm[mesh.edges[e][0]], fm[mesh.edges[e][1]]];
        pair.sort_unstable();
        pair
    };
    order(e_a) == order(e_b)
}

impl Mesh {
    /// `BM_mesh_region_match`: matching regions for `faces_region`.
    pub fn mesh_region_match(&self, faces_region: &[usize]) -> Vec<Vec<usize>> {
        let mut vert_tag: HashSet<usize> = HashSet::new();
        let mut edge_tag: HashSet<usize> = HashSet::new();
        let mut face_tag: HashSet<usize> = HashSet::new();
        let verts_region_len = face_array_visit(
            self,
            faces_region,
            &mut vert_tag,
            &mut edge_tag,
            Some(&mut face_tag),
        );

        let (e_src, depth) = pivot_edge_find(
            self,
            faces_region,
            verts_region_len,
            &vert_tag,
            &edge_tag,
            &face_tag,
        );
        let Some(e_src) = e_src else {
            return Vec::new();
        };
        let fm = if depth > 0 {
            Some(vert_fasthash_create(self, depth))
        } else {
            None
        };

        let mut results = Vec::new();
        for e_dst in 0..self.edges.len() {
            if edge_tag.contains(&e_dst) || self.edge_faces(e_dst).is_empty() {
                continue;
            }
            if let Some(fm) = &fm {
                if !fasthash_edge_is_match(fm, self, e_src, e_dst) {
                    continue;
                }
            }
            if let Some(faces_result) =
                region_match_pair(self, &face_tag, e_src, e_dst, faces_region.len())
            {
                face_array_visit(
                    self,
                    &faces_result,
                    &mut vert_tag,
                    &mut edge_tag,
                    None,
                );
                results.push(faces_result);
            }
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_patches() -> Mesh {
        // Two separate 2x2 quad patches.
        let mut mesh = Mesh { vert_count: 18, ..Default::default() };
        for patch in 0..2 {
            let base = patch * 9;
            for y in 0..2 {
                for x in 0..2 {
                    let a = base + y * 3 + x;
                    mesh.faces.push(vec![a, a + 1, a + 4, a + 3]);
                }
            }
        }
        for f in &mesh.faces.clone() {
            for i in 0..4 {
                let e = [f[i], f[(i + 1) % 4]];
                if !mesh.edges.iter().any(|x| *x == e || *x == [e[1], e[0]]) {
                    mesh.edges.push(e);
                }
            }
        }
        mesh
    }

    #[test]
    fn finds_matching_patch() {
        let mesh = two_patches();
        let region: Vec<usize> = (0..4).collect();
        let matches = mesh.mesh_region_match(&region);
        assert_eq!(matches.len(), 1);
        let mut faces = matches[0].clone();
        faces.sort_unstable();
        assert_eq!(faces, vec![4, 5, 6, 7]);
    }

    #[test]
    fn single_face_region_has_no_pivot() {
        // Upstream `bm_face_region_pivot_edge_find` finds no pivot
        // for a single-face region: every vert is a boundary vert
        // (queue empties with no interior pass) and there is no
        // non-boundary fallback edge, so `BM_mesh_region_match`
        // returns 0 ("Couldn't find 'e_src'"). The earlier
        // expectation that every other quad matches was wrong
        // against upstream, however reasonable it sounds.
        let mesh = two_patches();
        let matches = mesh.mesh_region_match(&[0]);
        assert!(matches.is_empty());
    }
}

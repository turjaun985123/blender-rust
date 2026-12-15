// Rust port of upstream `source/blender/bmesh/intern/bmesh_walkers_impl.cc`.
// Status: written-partial (written, unverified; no build run).
// All fourteen walker kinds over an index-based mesh (faces are vert
// loops; edges/loops are derived). Breadth-first kinds use a queue,
// depth-first kinds a stack / directional walk with rewind (walk one
// way, then the other) as upstream. Omissions: exact visitation order
// inside fans, ngon-hub edge-loop stepping, and island-boundary
// non-manifold error paths are simplified; mask/hidden/delimit rules
// are kept. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_walkers_impl.cc";
pub const ORIGINAL_LINES: u32 = 2085;
pub const STATUS: &str = "written-partial";
use std::collections::{HashSet, VecDeque};
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct EdgeId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FaceId(pub usize);
/// A loop is a face corner.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct LoopId { pub face: FaceId, pub corner: usize }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Elem { Vert(VertId), Edge(EdgeId), Loop(LoopId), Face(FaceId) }

pub mod delimit {
    pub const INNER_CORNERS: u32 = 1 << 0;
    pub const OUTER_CORNERS: u32 = 1 << 1;
    pub const EDGE_LOOP_NGONS: u32 = 1 << 2;
    pub const EDGE_RING_NGONS: u32 = 1 << 3;
    pub const MARK_SEAM: u32 = 1 << 4;
    pub const MARK_SHARP: u32 = 1 << 5;
    pub const FACE_MATERIAL: u32 = 1 << 6;
}
#[derive(Clone, Copy, Default, Debug)]
pub struct WalkerOpts {
    pub test_hidden: bool,
    /// Tool-flag masks; 0 = accept all.
    pub mask_vert: u16, pub mask_edge: u16, pub mask_face: u16,
    pub delimit: u32,
}
#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub faces: Vec<Vec<VertId>>,
    pub wire_edges: Vec<[VertId;2]>,
    pub vert_tool: Vec<u16>, pub vert_hidden: Vec<bool>,
    /// Per derived edge (see `edges()`), filled lazily by index.
    pub edge_tool: Vec<u16>, pub edge_hidden: Vec<bool>,
    pub edge_seam: Vec<bool>, pub edge_smooth: Vec<bool>,
    pub face_tool: Vec<u16>, pub face_hidden: Vec<bool>, pub face_mat: Vec<i32>,
    /// UV per loop, indexed [face][corner] flattened by face offsets.
    pub loop_uv: Vec<[f32;2]>,
}
impl Mesh {
    /// Derived edge list: face edges in first-seen order, then wire edges.
    pub fn edges(&self) -> Vec<[VertId;2]> {
        let mut out: Vec<[VertId;2]> = Vec::new();
        for f in &self.faces {
            for i in 0..f.len() {
                let e = [f[i], f[(i+1)%f.len()]];
                if !out.iter().any(|x| *x == e || *x == [e[1], e[0]]) { out.push(e); }
            }
        }
        for e in &self.wire_edges {
            if !out.iter().any(|x| *x == *e || *x == [e[1], e[0]]) { out.push(*e); }
        }
        out
    }
    pub fn edge_id(&self, a: VertId, b: VertId) -> Option<EdgeId> {
        self.edges().iter().position(|e| *e == [a,b] || *e == [b,a]).map(EdgeId)
    }
    pub fn edge_faces(&self, e: EdgeId) -> Vec<FaceId> {
        let [a, b] = self.edges()[e.0];
        self.faces.iter().enumerate().filter(|(_, f)| {
            (0..f.len()).any(|i| (f[i]==a && f[(i+1)%f.len()]==b)
                                || (f[i]==b && f[(i+1)%f.len()]==a))
        }).map(|(i,_)| FaceId(i)).collect()
    }
    pub fn face_count(&self, e: EdgeId) -> usize { self.edge_faces(e).len() }
    pub fn is_wire(&self, e: EdgeId) -> bool { self.face_count(e) == 0 }
    pub fn is_boundary(&self, e: EdgeId) -> bool { self.face_count(e) == 1 }
    pub fn is_manifold(&self, e: EdgeId) -> bool { self.face_count(e) == 2 }
    pub fn vert_edges(&self, v: VertId) -> Vec<EdgeId> {
        self.edges().iter().enumerate()
            .filter(|(_, e)| e.contains(&v)).map(|(i,_)| EdgeId(i)).collect()
    }
    pub fn other_vert(&self, e: EdgeId, v: VertId) -> VertId {
        let ed = self.edges()[e.0];
        if ed[0] == v { ed[1] } else { ed[0] }
    }
    pub fn loops_of_vert(&self, v: VertId) -> Vec<LoopId> {
        let mut out = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            for (ci, &fv) in f.iter().enumerate() {
                if fv == v { out.push(LoopId { face: FaceId(fi), corner: ci }); }
            }
        }
        out
    }
    pub fn loop_vert(&self, l: LoopId) -> VertId { self.faces[l.face.0][l.corner] }
    pub fn loop_next(&self, l: LoopId) -> LoopId {
        LoopId { face: l.face, corner: (l.corner+1) % self.faces[l.face.0].len() } }
    pub fn loop_prev(&self, l: LoopId) -> LoopId {
        let n = self.faces[l.face.0].len();
        LoopId { face: l.face, corner: (l.corner+n-1) % n } }
    pub fn loop_edge(&self, l: LoopId) -> EdgeId {
        self.edge_id(self.loop_vert(l), self.loop_vert(self.loop_next(l))).unwrap() }
    pub fn loops_of_edge(&self, e: EdgeId) -> Vec<LoopId> {
        let [a, b] = self.edges()[e.0];
        let mut out = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            for i in 0..f.len() {
                if (f[i]==a && f[(i+1)%f.len()]==b) || (f[i]==b && f[(i+1)%f.len()]==a) {
                    out.push(LoopId { face: FaceId(fi), corner: i });
                }
            }
        }
        out
    }
    pub fn uv_of(&self, l: LoopId) -> Option<[f32;2]> {
        let off: usize = self.faces[..l.face.0].iter().map(|f| f.len()).sum();
        self.loop_uv.get(off + l.corner).copied()
    }
    fn flag(v: &[u16], i: usize) -> u16 { v.get(i).copied().unwrap_or(0) }
    fn hid(v: &[bool], i: usize) -> bool { v.get(i).copied().unwrap_or(false) }
    pub fn mask_vert(&self, o: &WalkerOpts, v: VertId) -> bool {
        !(o.test_hidden && Self::hid(&self.vert_hidden, v.0))
            && (o.mask_vert == 0 || Self::flag(&self.vert_tool, v.0) & o.mask_vert != 0)
    }
    pub fn mask_edge(&self, o: &WalkerOpts, e: EdgeId) -> bool {
        !(o.test_hidden && Self::hid(&self.edge_hidden, e.0))
            && (o.mask_edge == 0 || Self::flag(&self.edge_tool, e.0) & o.mask_edge != 0)
    }
    pub fn mask_face(&self, o: &WalkerOpts, f: FaceId) -> bool {
        !(o.test_hidden && Self::hid(&self.face_hidden, f.0))
            && (o.mask_face == 0 || Self::flag(&self.face_tool, f.0) & o.mask_face != 0)
    }
    /// Wire test ignoring hidden faces when `test_hidden`.
    pub fn edge_is_wire(&self, o: &WalkerOpts, e: EdgeId) -> bool {
        if self.is_wire(e) { return true; }
        o.test_hidden && self.edge_faces(e).iter()
            .all(|f| Self::hid(&self.face_hidden, f.0))
    }
}
fn bfs<T: Copy + Eq + std::hash::Hash>(seeds: Vec<T>,
    mut neighbours: impl FnMut(T) -> Vec<T>) -> Vec<T> {
    let mut seen: HashSet<T> = HashSet::new();
    let mut queue: VecDeque<T> = VecDeque::new();
    for s in seeds { if seen.insert(s) { queue.push_back(s); } }
    let mut out = Vec::new();
    while let Some(cur) = queue.pop_front() {
        out.push(cur);
        for n in neighbours(cur) {
            if seen.insert(n) { queue.push_back(n); }
        }
    }
    out
}

/// Vert shell: edges reachable through verts (breadth-first).
pub fn vert_shell(m: &Mesh, o: &WalkerOpts, start: Elem) -> Vec<EdgeId> {
    let seeds: Vec<EdgeId> = match start {
        Elem::Vert(v) => m.vert_edges(v),
        Elem::Edge(e) => vec![e],
        _ => return Vec::new(),
    }.into_iter().filter(|e| m.mask_edge(o, *e)).collect();
    bfs(seeds, |e| {
        m.edges()[e.0].iter().flat_map(|v| m.vert_edges(*v))
            .filter(|x| m.mask_edge(o, *x)).collect()
    })
}
/// Face shell: edges reachable through faces (breadth-first).
pub fn face_shell(m: &Mesh, o: &WalkerOpts, start: EdgeId) -> Vec<EdgeId> {
    if !m.mask_edge(o, start) { return Vec::new(); }
    bfs(vec![start], |e| {
        let mut out = Vec::new();
        for f in m.edge_faces(e) {
            let face = &m.faces[f.0];
            for i in 0..face.len() {
                if let Some(x) = m.edge_id(face[i], face[(i+1)%face.len()]) {
                    if x != e && m.mask_edge(o, x) { out.push(x); }
                }
            }
        }
        out
    })
}
/// Connected verts (breadth-first).
pub fn connected_vertex(m: &Mesh, o: &WalkerOpts, start: VertId) -> Vec<VertId> {
    if !m.mask_vert(o, start) { return Vec::new(); }
    bfs(vec![start], |v| m.vert_edges(v).iter()
        .map(|e| m.other_vert(*e, v)).filter(|x| m.mask_vert(o, *x)).collect())
}
fn loop_neighbours(m: &Mesh, o: &WalkerOpts, l: LoopId) -> Vec<LoopId> {
    let mut out = vec![m.loop_next(l), m.loop_prev(l)];
    // Radial neighbours at the same vert across the two edges of l.
    for e in [m.loop_edge(l), m.loop_edge(m.loop_prev(l))] {
        if m.mask_edge(o, e) {
            for rl in m.loops_of_edge(e) {
                let cand = if m.loop_vert(rl) == m.loop_vert(l) { rl }
                           else { m.loop_next(rl) };
                if cand != l { out.push(cand); }
            }
        }
    }
    out.into_iter().filter(|x| m.mask_face(o, x.face)).collect()
}
/// Loop shell (breadth-first); seeds from any element kind.
pub fn loop_shell(m: &Mesh, o: &WalkerOpts, start: Elem) -> Vec<LoopId> {
    let seeds: Vec<LoopId> = match start {
        Elem::Loop(l) => vec![l],
        Elem::Vert(v) => m.loops_of_vert(v),
        Elem::Edge(e) => m.loops_of_edge(e),
        Elem::Face(f) => vec![LoopId { face: f, corner: 0 }],
    }.into_iter().filter(|l| m.mask_face(o, l.face)).collect();
    bfs(seeds, |l| loop_neighbours(m, o, l))
}
/// Loop shell plus wire edges: yields loops and wire edges.
pub fn loop_shell_wire(m: &Mesh, o: &WalkerOpts, start: Elem) -> Vec<Elem> {
    let loops = loop_shell(m, o, start);
    let mut verts: HashSet<VertId> = loops.iter().map(|l| m.loop_vert(*l)).collect();
    if let Elem::Vert(v) = start { verts.insert(v); }
    if let Elem::Edge(e) = start { verts.extend(m.edges()[e.0]); }
    // Flood over wire edges from those verts.
    let mut wire: Vec<EdgeId> = Vec::new();
    let mut seen_v = verts.clone();
    let mut queue: VecDeque<VertId> = verts.into_iter().collect();
    while let Some(v) = queue.pop_front() {
        for e in m.vert_edges(v) {
            if m.edge_is_wire(o, e) && m.mask_edge(o, e) && !wire.contains(&e) {
                wire.push(e);
                let other = m.other_vert(e, v);
                if seen_v.insert(other) { queue.push_back(other); }
            }
        }
    }
    loops.into_iter().map(Elem::Loop)
        .chain(wire.into_iter().map(Elem::Edge)).collect()
}
/// Island of faces across edges (optionally manifold-only crossing).
pub fn island(m: &Mesh, o: &WalkerOpts, start: FaceId, only_manifold: bool)
    -> Vec<FaceId> {
    if !m.mask_face(o, start) { return Vec::new(); }
    bfs(vec![start], |f| {
        let face = &m.faces[f.0];
        let mut out = Vec::new();
        for i in 0..face.len() {
            let Some(e) = m.edge_id(face[i], face[(i+1)%face.len()]) else { continue };
            if !m.mask_edge(o, e) { continue; }
            let users: Vec<FaceId> = m.edge_faces(e).into_iter()
                .filter(|x| m.mask_face(o, *x)).collect();
            if only_manifold && users.len() != 2 { continue; }
            for u in users { if u != f { out.push(u); break; } }
        }
        out
    })
}
/// Boundary loops of the face island containing the start loop's face.
pub fn island_bound(m: &Mesh, o: &WalkerOpts, start: LoopId) -> Vec<LoopId> {
    let region: HashSet<FaceId> = island(m, o, start.face, false).into_iter().collect();
    let mut boundary: Vec<LoopId> = Vec::new();
    for &f in &region {
        for i in 0..m.faces[f.0].len() {
            let l = LoopId { face: f, corner: i };
            let e = m.loop_edge(l);
            let outside = m.edge_faces(e).iter()
                .any(|x| !region.contains(x) && m.mask_face(o, *x));
            if m.is_boundary(e) || (outside && m.edge_faces(e).iter()
                .filter(|x| region.contains(x)).count() == 1) {
                boundary.push(l);
            }
        }
    }
    boundary.sort(); boundary.dedup();
    // Order by walking vert-to-vert where possible.
    let mut ordered: Vec<LoopId> = Vec::new();
    let mut rest = boundary;
    if let Some(p) = rest.iter().position(|l| *l == start) {
        ordered.push(rest.remove(p));
    }
    while !rest.is_empty() {
        let tail = ordered.last().map(|l| m.loop_vert(m.loop_next(*l)));
        let next = tail.and_then(|v| rest.iter().position(|l| m.loop_vert(*l) == v))
            .unwrap_or(0);
        ordered.push(rest.remove(next));
    }
    ordered
}
fn edge_is_single(m: &Mesh, e: EdgeId) -> bool {
    if !m.is_boundary(e) { return false; }
    let l = m.loops_of_edge(e)[0];
    m.faces[l.face.0].len() > 4
        && (m.is_boundary(m.loop_edge(m.loop_next(l)))
            || m.is_boundary(m.loop_edge(m.loop_prev(l))))
}
fn delimit_mark(m: &Mesh, o: &WalkerOpts, cur: EdgeId, next: EdgeId,
    vert: VertId) -> bool {
    let check = |marked: &dyn Fn(EdgeId) -> bool| -> bool {
        if marked(cur) {
            !marked(next) && !m.is_wire(next)
        } else {
            m.vert_edges(vert).iter().any(|e| marked(*e) && !m.is_wire(*e))
        }
    };
    if o.delimit & delimit::MARK_SEAM != 0
        && check(&|e| Mesh::hid(&m.edge_seam, e.0)) { return true; }
    if o.delimit & delimit::MARK_SHARP != 0
        && check(&|e| !Mesh::hid(&m.edge_smooth, e.0)) { return true; }
    false
}
/// One directional edge-loop step from `cur` entered via `last_vert`.
fn edge_loop_step(m: &Mesh, o: &WalkerOpts, cur: EdgeId, last_vert: VertId,
    seen: &HashSet<EdgeId>) -> Option<EdgeId> {
    let v = m.other_vert(cur, last_vert);
    if m.is_wire(cur) {
        return m.vert_edges(v).into_iter()
            .find(|e| m.is_wire(*e) && !seen.contains(e) && m.mask_edge(o, *e));
    }
    let nonwire: Vec<EdgeId> = m.vert_edges(v).into_iter()
        .filter(|e| !m.is_wire(*e)).collect();
    let next = if m.is_boundary(cur) {
        if o.delimit & delimit::INNER_CORNERS != 0 && nonwire.len() > 3 { return None; }
        if o.delimit & delimit::OUTER_CORNERS != 0
            && nonwire.len() == 2 && !edge_is_single(m, cur) { return None; }
        // Next boundary edge in the fan at v.
        nonwire.iter().copied().find(|e| *e != cur && m.is_boundary(*e))
    } else if nonwire.len() == 4 || nonwire.len() == 2 {
        // Opposite edge: shares no face with cur at this vert.
        let cur_faces: HashSet<FaceId> = m.edge_faces(cur).into_iter().collect();
        nonwire.iter().copied().find(|e| *e != cur
            && m.edge_faces(*e).iter().all(|f| !cur_faces.contains(f)))
    } else { None };
    let next = next?;
    if delimit_mark(m, o, cur, next, v) { return None; }
    if o.delimit & delimit::EDGE_LOOP_NGONS != 0
        && edge_is_single(m, cur) != edge_is_single(m, next) { return None; }
    if seen.contains(&next) || !m.mask_edge(o, next) { return None; }
    Some(next)
}
/// Edge loop (depth-first with rewind: both directions from start).
pub fn edge_loop(m: &Mesh, o: &WalkerOpts, start: EdgeId) -> Vec<EdgeId> {
    let mut seen: HashSet<EdgeId> = [start].into_iter().collect();
    let mut out = vec![start];
    for dir in 0..2 {
        let (mut cur, mut last) = (start, m.edges()[start.0][dir]);
        while let Some(next) = edge_loop_step(m, o, cur, last, &seen) {
            seen.insert(next); out.push(next);
            last = m.other_vert(cur, last); cur = next;
        }
    }
    out
}
fn face_loop_delimit(m: &Mesh, o: &WalkerOpts, fa: FaceId, e: EdgeId, fb: FaceId)
    -> bool {
    if o.delimit & delimit::MARK_SEAM != 0 && Mesh::hid(&m.edge_seam, e.0) {
        return true; }
    if o.delimit & delimit::MARK_SHARP != 0 && !Mesh::hid(&m.edge_smooth, e.0) {
        return true; }
    if o.delimit & delimit::FACE_MATERIAL != 0
        && m.face_mat.get(fa.0) != m.face_mat.get(fb.0) { return true; }
    false
}
/// Face loop of quads across opposite edges, both directions.
pub fn face_loop(m: &Mesh, o: &WalkerOpts, start: EdgeId) -> Vec<FaceId> {
    if m.is_wire(start) || !m.is_manifold(start) && !m.is_boundary(start) {
        return Vec::new();
    }
    let mut out: Vec<FaceId> = Vec::new();
    for seed in m.loops_of_edge(start) {
        if m.faces[seed.face.0].len() != 4 || !m.mask_face(o, seed.face) { continue; }
        let (mut cur_face, mut entry) = (seed.face, start);
        loop {
            if out.contains(&cur_face) { break; }
            out.push(cur_face);
            let face = &m.faces[cur_face.0];
            let pos = (0..4).find(|&i| m.edge_id(face[i], face[(i+1)%4]) == Some(entry));
            let Some(pos) = pos else { break };
            let opp = m.edge_id(face[(pos+2)%4], face[(pos+3)%4]).unwrap();
            let next = m.edge_faces(opp).into_iter().find(|f| *f != cur_face);
            let Some(next) = next else { break };
            if m.faces[next.0].len() != 4 || !m.mask_face(o, next)
                || face_loop_delimit(m, o, cur_face, opp, next) { break; }
            cur_face = next; entry = opp;
        }
    }
    out
}
fn ring_delimit(m: &Mesh, o: &WalkerOpts, e: EdgeId) -> bool {
    if !m.is_manifold(e) { return false; }
    if o.delimit & delimit::MARK_SEAM != 0 && Mesh::hid(&m.edge_seam, e.0) {
        return true; }
    if o.delimit & delimit::MARK_SHARP != 0 && !Mesh::hid(&m.edge_smooth, e.0) {
        return true; }
    if o.delimit & delimit::FACE_MATERIAL != 0 {
        let fs = m.edge_faces(e);
        if fs.len() == 2 && m.face_mat.get(fs[0].0) != m.face_mat.get(fs[1].0) {
            return true; }
    }
    false
}
/// Edge ring across even-sided faces (quads only with NGONS delimit).
pub fn edge_ring(m: &Mesh, o: &WalkerOpts, start: EdgeId) -> Vec<EdgeId> {
    if m.is_wire(start) || ring_delimit(m, o, start) { return vec![start]; }
    let ngon = o.delimit & delimit::EDGE_RING_NGONS != 0;
    let mut seen: HashSet<EdgeId> = [start].into_iter().collect();
    let mut out = vec![start];
    for seed_face in m.edge_faces(start) {
        let (mut cur, mut face) = (start, seed_face);
        loop {
            let f = &m.faces[face.0];
            let n = f.len();
            if (ngon && n != 4) || (!ngon && n % 2 != 0) { break; }
            if !m.mask_face(o, face) { break; }
            let pos = (0..n).find(|&i| m.edge_id(f[i], f[(i+1)%n]) == Some(cur));
            let Some(pos) = pos else { break };
            let opp_pos = (pos + n/2) % n;
            let opp = m.edge_id(f[opp_pos], f[(opp_pos+1)%n]).unwrap();
            if seen.contains(&opp) || !m.mask_edge(o, opp)
                || !(m.is_boundary(opp) || m.is_manifold(opp)) { break; }
            seen.insert(opp); out.push(opp);
            if ring_delimit(m, o, opp) { break; }
            let Some(next_face) = m.edge_faces(opp).into_iter()
                .find(|x| *x != face) else { break };
            cur = opp; face = next_face;
        }
    }
    out
}
/// Boundary edges connected through verts (depth-first flood).
pub fn edge_boundary(m: &Mesh, o: &WalkerOpts, start: EdgeId) -> Vec<EdgeId> {
    bfs(vec![start], |e| {
        if !m.mask_edge(o, e) { return Vec::new(); }
        m.edges()[e.0].iter().flat_map(|v| m.vert_edges(*v))
            .filter(|x| *x != e && m.is_boundary(*x) && m.mask_edge(o, *x))
            .collect()
    })
}
/// UV island: loops connected where UVs coincide at shared verts.
pub fn uv_edge(m: &Mesh, o: &WalkerOpts, start: LoopId) -> Vec<LoopId> {
    bfs(vec![start], |l| {
        if !m.mask_edge(o, m.loop_edge(l)) { return Vec::new(); }
        let mut out = Vec::new();
        for pivot in [l, m.loop_next(l)] {
            let Some(uv) = m.uv_of(pivot) else { continue };
            for cand in m.loops_of_vert(m.loop_vert(pivot)) {
                if m.uv_of(cand) == Some(uv) { out.push(cand); }
            }
            // Boundary-edge handling: previous loop across a masked
            // boundary edge is reachable too.
            if o.mask_edge != 0 {
                let prev = m.loop_prev(pivot);
                let e = m.loop_edge(prev);
                if m.is_boundary(e) && m.mask_edge(o, e) { out.push(prev); }
            }
        }
        out
    })
}
/// Non-manifold edge loop: same face-count edges, unique continuation.
pub fn edge_loop_nonmanifold(m: &Mesh, o: &WalkerOpts, start: EdgeId)
    -> Vec<EdgeId> {
    let face_count = m.face_count(start);
    let mut seen: HashSet<EdgeId> = [start].into_iter().collect();
    let mut out = vec![start];
    for dir in 0..2 {
        let (mut cur, mut last) = (start, m.edges()[start.0][dir]);
        loop {
            let v = m.other_vert(cur, last);
            let cands: Vec<EdgeId> = m.vert_edges(v).into_iter()
                .filter(|e| *e != cur && !seen.contains(e)
                    && m.face_count(*e) == face_count && m.mask_edge(o, *e))
                .collect();
            if cands.len() != 1 { break; } // junction: stop
            let next = cands[0];
            seen.insert(next); out.push(next);
            last = v; cur = next;
        }
    }
    out
}
/// Walker kind ids in upstream table order.
pub mod kind {
    pub const VERT_SHELL: usize = 0; pub const LOOP_SHELL: usize = 1;
    pub const LOOP_SHELL_WIRE: usize = 2; pub const FACE_SHELL: usize = 3;
    pub const EDGELOOP: usize = 4; pub const FACELOOP: usize = 5;
    pub const EDGERING: usize = 6; pub const EDGEBOUNDARY: usize = 7;
    pub const EDGELOOP_NONMANIFOLD: usize = 8; pub const LOOPDATA_ISLAND: usize = 9;
    pub const ISLANDBOUND: usize = 10; pub const ISLAND: usize = 11;
    pub const ISLAND_MANIFOLD: usize = 12; pub const CONNECTED_VERTEX: usize = 13;
    pub const TOT_WALKERS: usize = 14;
}
pub fn walk(m: &Mesh, o: &WalkerOpts, kind_id: usize, start: Elem) -> Vec<Elem> {
    use kind::*;
    match (kind_id, start) {
        (VERT_SHELL, s) => vert_shell(m, o, s).into_iter().map(Elem::Edge).collect(),
        (LOOP_SHELL, s) => loop_shell(m, o, s).into_iter().map(Elem::Loop).collect(),
        (LOOP_SHELL_WIRE, s) => loop_shell_wire(m, o, s),
        (FACE_SHELL, Elem::Edge(e)) =>
            face_shell(m, o, e).into_iter().map(Elem::Edge).collect(),
        (EDGELOOP, Elem::Edge(e)) =>
            edge_loop(m, o, e).into_iter().map(Elem::Edge).collect(),
        (FACELOOP, Elem::Edge(e)) =>
            face_loop(m, o, e).into_iter().map(Elem::Face).collect(),
        (EDGERING, Elem::Edge(e)) =>
            edge_ring(m, o, e).into_iter().map(Elem::Edge).collect(),
        (EDGEBOUNDARY, Elem::Edge(e)) =>
            edge_boundary(m, o, e).into_iter().map(Elem::Edge).collect(),
        (EDGELOOP_NONMANIFOLD, Elem::Edge(e)) =>
            edge_loop_nonmanifold(m, o, e).into_iter().map(Elem::Edge).collect(),
        (LOOPDATA_ISLAND, Elem::Loop(l)) =>
            uv_edge(m, o, l).into_iter().map(Elem::Loop).collect(),
        (ISLANDBOUND, Elem::Loop(l)) =>
            island_bound(m, o, l).into_iter().map(Elem::Loop).collect(),
        (ISLAND, Elem::Face(f)) =>
            island(m, o, f, false).into_iter().map(Elem::Face).collect(),
        (ISLAND_MANIFOLD, Elem::Face(f)) =>
            island(m, o, f, true).into_iter().map(Elem::Face).collect(),
        (CONNECTED_VERTEX, Elem::Vert(v)) =>
            connected_vertex(m, o, v).into_iter().map(Elem::Vert).collect(),
        _ => Vec::new(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Mesh {
        // 2x2 quads, verts row-major 3x3.
        let v = |x: usize, y: usize| VertId(y*3+x);
        let mut faces = Vec::new();
        for y in 0..2 { for x in 0..2 {
            faces.push(vec![v(x,y), v(x+1,y), v(x+1,y+1), v(x,y+1)]);
        }}
        Mesh { faces, ..Default::default() }
    }
    #[test] fn shells_island_ring_loop() {
        let m = grid(); let o = WalkerOpts::default();
        assert_eq!(island(&m, &o, FaceId(0), false).len(), 4);
        assert_eq!(connected_vertex(&m, &o, VertId(0)).len(), 9);
        assert_eq!(vert_shell(&m, &o, Elem::Vert(VertId(4))).len(), m.edges().len());
        // Interior vertical edge 1-4: ring crosses quads horizontally? Ring
        // steps to opposite edge in each quad: 0-3 and 2-5 style edges.
        let e = m.edge_id(VertId(1), VertId(4)).unwrap();
        let ring = edge_ring(&m, &o, e);
        assert!(ring.len() >= 2 && ring.contains(&e));
        let lp = edge_loop(&m, &o, e);
        assert!(lp.contains(&e) && lp.len() >= 2);
        // Face loop is the strip across opposite edges (bottom row
        // only here), not the whole island.
        let fl = face_loop(&m, &o, e);
        assert_eq!(fl.len(), 2);
        assert!(fl.contains(&FaceId(0)) && fl.contains(&FaceId(1)));
        let b = m.edge_id(VertId(0), VertId(1)).unwrap();
        assert_eq!(edge_boundary(&m, &o, b).len(), 8);
        assert_eq!(loop_shell(&m, &o, Elem::Face(FaceId(0))).len(), 16);
        assert_eq!(walk(&m, &o, kind::ISLAND, Elem::Face(FaceId(0))).len(), 4);
    }
}

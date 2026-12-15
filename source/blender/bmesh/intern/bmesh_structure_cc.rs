//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_structure.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Lowest-level cycle surgery: the disk cycle (edges around a vertex), the
//! radial cycle (loops around an edge) and the loop cycle (loops around a
//! face). Upstream pointers become indices into [`Mesh`] arenas; `None`
//! is a null link. The three cycles are maintained exactly as upstream:
//! disk/radial order is unspecified, loop-cycle direction is face winding.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_structure.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 573;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
/// Arbitrary cap avoiding eternal loops on a corrupt radial cycle.
pub const BM_LOOP_RADIAL_MAX: i32 = 10000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
}
impl Header {
    fn new(htype: u8) -> Self {
        Self { index: -1, htype, hflag: 0, api_flag: 0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskLink {
    pub next: Option<EdgeId>,
    pub prev: Option<EdgeId>,
}

#[derive(Clone, Debug)]
pub struct Vert {
    pub head: Header,
    pub co: [f32; 3],
    pub no: [f32; 3],
    /// Any edge using this vertex (disk-cycle head).
    pub edge: Option<EdgeId>,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub head: Header,
    pub v1: VertId,
    pub v2: VertId,
    /// Any loop using this edge (radial-cycle head).
    pub loop_: Option<LoopId>,
    /// Disk links for `v1` and `v2` respectively.
    pub disk: [DiskLink; 2],
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct Loop {
    pub head: Header,
    pub v: VertId,
    pub e: Option<EdgeId>,
    pub f: FaceId,
    pub next: LoopId,
    pub prev: LoopId,
    pub radial_next: Option<LoopId>,
    pub radial_prev: Option<LoopId>,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct Face {
    pub head: Header,
    pub loop_first: Option<LoopId>,
    pub len: usize,
    pub no: [f32; 3],
    pub mat_nr: i16,
    pub alive: bool,
}

/// Element arenas plus the cycle operations of this file.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub loops: Vec<Loop>,
    pub faces: Vec<Face>,
}

impl Mesh {
    pub fn add_vert(&mut self, co: [f32; 3]) -> VertId {
        self.verts.push(Vert { head: Header::new(BM_VERT), co, no: [0.0; 3], edge: None, alive: true });
        self.verts.len() - 1
    }

    /// Create an edge and link it into both endpoints' disk cycles.
    pub fn add_edge(&mut self, v1: VertId, v2: VertId) -> EdgeId {
        self.edges.push(Edge {
            head: Header::new(BM_EDGE),
            v1,
            v2,
            loop_: None,
            disk: [DiskLink::default(), DiskLink::default()],
            alive: true,
        });
        let e = self.edges.len() - 1;
        bmesh_disk_edge_append(self, e, v1);
        bmesh_disk_edge_append(self, e, v2);
        e
    }

    /// Create a face over `verts` in winding order, reusing/creating the
    /// boundary edges and linking each loop into its edge's radial cycle.
    pub fn add_face(&mut self, verts: &[VertId]) -> FaceId {
        let n = verts.len();
        assert!(n >= 3);
        self.faces.push(Face {
            head: Header::new(BM_FACE),
            loop_first: None,
            len: n,
            no: [0.0; 3],
            mat_nr: 0,
            alive: true,
        });
        let f = self.faces.len() - 1;
        let base = self.loops.len();
        for i in 0..n {
            self.loops.push(Loop {
                head: Header::new(BM_LOOP),
                v: verts[i],
                e: None,
                f,
                next: base + (i + 1) % n,
                prev: base + (i + n - 1) % n,
                radial_next: None,
                radial_prev: None,
                alive: true,
            });
        }
        self.faces[f].loop_first = Some(base);
        for i in 0..n {
            let (a, b) = (verts[i], verts[(i + 1) % n]);
            let e = bmesh_disk_edge_exists(self, a, b).unwrap_or_else(|| self.add_edge(a, b));
            bmesh_radial_loop_append(self, e, base + i);
        }
        f
    }

    pub fn face_loops(&self, f: FaceId) -> Vec<LoopId> {
        let mut out = Vec::with_capacity(self.faces[f].len);
        if let Some(first) = self.faces[f].loop_first {
            let mut l = first;
            loop {
                out.push(l);
                l = self.loops[l].next;
                if l == first || out.len() > self.loops.len() {
                    break;
                }
            }
        }
        out
    }

    fn disk_slot(&self, e: EdgeId, v: VertId) -> usize {
        debug_assert!(self.edges[e].v1 == v || self.edges[e].v2 == v);
        usize::from(self.edges[e].v2 == v)
    }
    pub fn disk_next(&self, e: EdgeId, v: VertId) -> EdgeId {
        self.edges[e].disk[self.disk_slot(e, v)].next.expect("disk cycle not linked")
    }
    pub fn disk_prev(&self, e: EdgeId, v: VertId) -> EdgeId {
        self.edges[e].disk[self.disk_slot(e, v)].prev.expect("disk cycle not linked")
    }
    /// Edges around `v`, in disk-cycle order.
    pub fn disk_edges(&self, v: VertId) -> Vec<EdgeId> {
        let mut out = Vec::new();
        if let Some(first) = self.verts[v].edge {
            let mut e = first;
            loop {
                out.push(e);
                e = self.disk_next(e, v);
                if e == first || out.len() > self.edges.len() {
                    break;
                }
            }
        }
        out
    }
    /// Loops around `e`, in radial-cycle order.
    pub fn radial_loops(&self, e: EdgeId) -> Vec<LoopId> {
        let mut out = Vec::new();
        if let Some(first) = self.edges[e].loop_ {
            let mut l = first;
            loop {
                out.push(l);
                match self.loops[l].radial_next {
                    Some(next) if next != first && out.len() <= self.loops.len() => l = next,
                    _ => break,
                }
            }
        }
        out
    }
}

/* ------------------------------------------------------------------ */
/* Disk cycle                                                          */

/// `bmesh_disk_vert_swap`: point `e` at `v_dst` instead of `v_src`,
/// clearing that endpoint's disk link. Caller re-links the cycle.
pub fn bmesh_disk_vert_swap(mesh: &mut Mesh, e: EdgeId, v_dst: VertId, v_src: VertId) {
    let edge = &mut mesh.edges[e];
    if edge.v1 == v_src {
        edge.v1 = v_dst;
        edge.disk[0] = DiskLink::default();
    } else if edge.v2 == v_src {
        edge.v2 = v_dst;
        edge.disk[1] = DiskLink::default();
    } else {
        debug_assert!(false, "v_src is not an endpoint");
    }
}

/// `bmesh_edge_vert_swap`: swap `v_src` for `v_dst` in the edge, its loops
/// and the disk cycles. Assumes the caller set up a consistent state.
pub fn bmesh_edge_vert_swap(mesh: &mut Mesh, e: EdgeId, v_dst: VertId, v_src: VertId) {
    for l in mesh.radial_loops(e) {
        if mesh.loops[l].v == v_src {
            mesh.loops[l].v = v_dst;
        } else {
            let next = mesh.loops[l].next;
            if mesh.loops[next].v == v_src {
                mesh.loops[next].v = v_dst;
            } else {
                let prev = mesh.loops[l].prev;
                debug_assert_ne!(mesh.loops[prev].v, v_src);
            }
        }
    }
    bmesh_disk_vert_replace(mesh, e, v_dst, v_src);
}

/// `bmesh_disk_vert_replace`: move `e` from `v_src`'s disk cycle to `v_dst`'s.
pub fn bmesh_disk_vert_replace(mesh: &mut Mesh, e: EdgeId, v_dst: VertId, v_src: VertId) {
    debug_assert!(mesh.edges[e].v1 == v_src || mesh.edges[e].v2 == v_src);
    bmesh_disk_edge_remove(mesh, e, v_src);
    bmesh_disk_vert_swap(mesh, e, v_dst, v_src);
    bmesh_disk_edge_append(mesh, e, v_dst);
    debug_assert_ne!(mesh.edges[e].v1, mesh.edges[e].v2);
}

/// `bmesh_disk_edge_append`: insert `e` into `v`'s disk cycle, just before
/// the cycle head (order is unspecified upstream).
pub fn bmesh_disk_edge_append(mesh: &mut Mesh, e: EdgeId, v: VertId) {
    let slot = mesh.disk_slot(e, v);
    match mesh.verts[v].edge {
        None => {
            mesh.verts[v].edge = Some(e);
            mesh.edges[e].disk[slot] = DiskLink { next: Some(e), prev: Some(e) };
        }
        Some(head) => {
            let head_slot = mesh.disk_slot(head, v);
            let prev = mesh.edges[head].disk[head_slot].prev;
            mesh.edges[e].disk[slot] = DiskLink { next: Some(head), prev };
            mesh.edges[head].disk[head_slot].prev = Some(e);
            if let Some(prev) = prev {
                let prev_slot = mesh.disk_slot(prev, v);
                mesh.edges[prev].disk[prev_slot].next = Some(e);
            }
        }
    }
}

/// `bmesh_disk_edge_remove`: unlink `e` from `v`'s disk cycle.
pub fn bmesh_disk_edge_remove(mesh: &mut Mesh, e: EdgeId, v: VertId) {
    let slot = mesh.disk_slot(e, v);
    let link = mesh.edges[e].disk[slot];
    if let Some(prev) = link.prev {
        let s = mesh.disk_slot(prev, v);
        mesh.edges[prev].disk[s].next = link.next;
    }
    if let Some(next) = link.next {
        let s = mesh.disk_slot(next, v);
        mesh.edges[next].disk[s].prev = link.prev;
    }
    if mesh.verts[v].edge == Some(e) {
        mesh.verts[v].edge = match link.next {
            Some(next) if next != e => Some(next),
            _ => None,
        };
    }
    mesh.edges[e].disk[slot] = DiskLink::default();
}

/// `bmesh_disk_edge_exists`: first edge joining `v1` and `v2`, if any.
pub fn bmesh_disk_edge_exists(mesh: &Mesh, v1: VertId, v2: VertId) -> Option<EdgeId> {
    mesh.disk_edges(v1)
        .into_iter()
        .find(|&e| (mesh.edges[e].v1 == v1 && mesh.edges[e].v2 == v2)
            || (mesh.edges[e].v1 == v2 && mesh.edges[e].v2 == v1))
}

/// `bmesh_disk_count`: edges incident on `v`.
pub fn bmesh_disk_count(mesh: &Mesh, v: VertId) -> i32 {
    mesh.disk_edges(v).len() as i32
}

/// `bmesh_disk_count_at_most`: incident edges, stopping at `count_max`.
pub fn bmesh_disk_count_at_most(mesh: &Mesh, v: VertId, count_max: i32) -> i32 {
    let mut count = 0;
    if let Some(first) = mesh.verts[v].edge {
        let mut e = first;
        loop {
            count += 1;
            if count == count_max {
                break;
            }
            e = mesh.disk_next(e, v);
            if e == first {
                break;
            }
        }
    }
    count
}

/// `bmesh_disk_validate`: cycle through `e` around `v` has length `len`
/// and no self-links (unless it is a single edge).
pub fn bmesh_disk_validate(mesh: &Mesh, len: i32, e: EdgeId, v: VertId) -> bool {
    if mesh.edges[e].v1 != v && mesh.edges[e].v2 != v {
        return false;
    }
    if len == 0 || bmesh_disk_count_at_most(mesh, v, len + 1) != len {
        return false;
    }
    let mut iter = e;
    loop {
        if len != 1 && mesh.disk_prev(iter, v) == iter {
            return false;
        }
        iter = mesh.disk_next(iter, v);
        if iter == e {
            return true;
        }
    }
}

/// `bmesh_disk_facevert_count`: loops using `v` (faces incident on `v`).
pub fn bmesh_disk_facevert_count(mesh: &Mesh, v: VertId) -> i32 {
    mesh.disk_edges(v)
        .iter()
        .filter_map(|&e| mesh.edges[e].loop_)
        .map(|l| bmesh_radial_facevert_count(mesh, l, v))
        .sum()
}

/// `bmesh_disk_facevert_count_at_most`: as above, capped at `count_max`.
pub fn bmesh_disk_facevert_count_at_most(mesh: &Mesh, v: VertId, count_max: i32) -> i32 {
    let mut count = 0;
    for e in mesh.disk_edges(v) {
        if let Some(l) = mesh.edges[e].loop_ {
            count += bmesh_radial_facevert_count_at_most(mesh, l, v, count_max - count);
            if count == count_max {
                break;
            }
        }
    }
    count
}

/// `bmesh_disk_faceedge_find_first`: first disk edge from `e` that has a
/// loop of `v`, returned as the edge that loop uses.
pub fn bmesh_disk_faceedge_find_first(mesh: &Mesh, e: EdgeId, v: VertId) -> Option<EdgeId> {
    let mut iter = e;
    loop {
        if let Some(l) = mesh.edges[iter].loop_ {
            return Some(if mesh.loops[l].v == v { iter } else { mesh.loops[mesh.loops[l].next].e? });
        }
        iter = mesh.disk_next(iter, v);
        if iter == e {
            return None;
        }
    }
}

/// `bmesh_disk_faceloop_find_first`: first loop of `v` reachable from `e`.
pub fn bmesh_disk_faceloop_find_first(mesh: &Mesh, e: EdgeId, v: VertId) -> Option<LoopId> {
    let mut iter = e;
    loop {
        if let Some(l) = mesh.edges[iter].loop_ {
            return Some(if mesh.loops[l].v == v { l } else { mesh.loops[l].next });
        }
        iter = mesh.disk_next(iter, v);
        if iter == e {
            return None;
        }
    }
}

/// `bmesh_disk_faceloop_find_first_visible`: as above, skipping hidden
/// edges and faces.
pub fn bmesh_disk_faceloop_find_first_visible(mesh: &Mesh, e: EdgeId, v: VertId) -> Option<LoopId> {
    let mut iter = e;
    loop {
        if mesh.edges[iter].head.hflag & BM_ELEM_HIDDEN == 0 {
            for l in mesh.radial_loops(iter) {
                if mesh.faces[mesh.loops[l].f].head.hflag & BM_ELEM_HIDDEN == 0 {
                    return Some(if mesh.loops[l].v == v { l } else { mesh.loops[l].next });
                }
            }
        }
        iter = mesh.disk_next(iter, v);
        if iter == e {
            return None;
        }
    }
}

/// `bmesh_disk_faceedge_find_next`: next disk edge after `e` whose radial
/// cycle contains a loop of `v`; `e` itself when there is no other.
pub fn bmesh_disk_faceedge_find_next(mesh: &Mesh, e: EdgeId, v: VertId) -> EdgeId {
    let mut find = mesh.disk_next(e, v);
    loop {
        if let Some(l) = mesh.edges[find].loop_ {
            if bmesh_radial_facevert_check(mesh, l, v) {
                return find;
            }
        }
        find = mesh.disk_next(find, v);
        if find == e {
            return e;
        }
    }
}

/* ------------------------------------------------------------------ */
/* Radial cycle                                                        */

/// `bmesh_radial_validate`: radial cycle through `l` has length `radlen`,
/// one shared edge, and loop verts among that edge's endpoints.
pub fn bmesh_radial_validate(mesh: &Mesh, radlen: i32, l: LoopId) -> bool {
    if bmesh_radial_length(mesh, Some(l)) != radlen {
        return false;
    }
    let edge = mesh.loops[l].e;
    let mut iter = l;
    let mut i = 0;
    loop {
        if mesh.loops[iter].e != edge {
            return false;
        }
        if let Some(e) = edge {
            let lv = mesh.loops[iter].v;
            if lv != mesh.edges[e].v1 && lv != mesh.edges[e].v2 {
                return false;
            }
        }
        if i > BM_LOOP_RADIAL_MAX {
            return false;
        }
        i += 1;
        match mesh.loops[iter].radial_next {
            Some(next) if next != l => iter = next,
            Some(_) => return true,
            None => return false,
        }
    }
}

/// `bmesh_radial_loop_append`: link `l` into `e`'s radial cycle (it becomes
/// the cycle head) and point it back at `e`.
pub fn bmesh_radial_loop_append(mesh: &mut Mesh, e: EdgeId, l: LoopId) {
    match mesh.edges[e].loop_ {
        None => {
            mesh.edges[e].loop_ = Some(l);
            mesh.loops[l].radial_next = Some(l);
            mesh.loops[l].radial_prev = Some(l);
        }
        Some(head) => {
            let next = mesh.loops[head].radial_next.expect("radial cycle not linked");
            mesh.loops[l].radial_prev = Some(head);
            mesh.loops[l].radial_next = Some(next);
            mesh.loops[next].radial_prev = Some(l);
            mesh.loops[head].radial_next = Some(l);
            mesh.edges[e].loop_ = Some(l);
        }
    }
    debug_assert!(mesh.loops[l].e.is_none() || mesh.loops[l].e == Some(e));
    mesh.loops[l].e = Some(e);
}

/// `bmesh_radial_loop_remove`: unlink `l` from `e`'s radial cycle, moving
/// the cycle head if needed; `l` ends with no edge.
pub fn bmesh_radial_loop_remove(mesh: &mut Mesh, e: EdgeId, l: LoopId) {
    debug_assert_eq!(mesh.loops[l].e, Some(e));
    if mesh.loops[l].radial_next != Some(l) {
        if mesh.edges[e].loop_ == Some(l) {
            mesh.edges[e].loop_ = mesh.loops[l].radial_next;
        }
        let (next, prev) = (mesh.loops[l].radial_next, mesh.loops[l].radial_prev);
        if let Some(next) = next {
            mesh.loops[next].radial_prev = prev;
        }
        if let Some(prev) = prev {
            mesh.loops[prev].radial_next = next;
        }
    } else if mesh.edges[e].loop_ == Some(l) {
        mesh.edges[e].loop_ = None;
    } else {
        debug_assert!(false, "single radial loop is not the cycle head");
    }
    mesh.loops[l].radial_next = None;
    mesh.loops[l].radial_prev = None;
    mesh.loops[l].e = None;
}

/// `bmesh_radial_loop_unlink`: radial unlink only, leaving the edge's head
/// pointer untouched (caller fixes it up).
pub fn bmesh_radial_loop_unlink(mesh: &mut Mesh, l: LoopId) {
    if mesh.loops[l].radial_next != Some(l) {
        let (next, prev) = (mesh.loops[l].radial_next, mesh.loops[l].radial_prev);
        if let Some(next) = next {
            mesh.loops[next].radial_prev = prev;
        }
        if let Some(prev) = prev {
            mesh.loops[prev].radial_next = next;
        }
    }
    mesh.loops[l].radial_next = None;
    mesh.loops[l].radial_prev = None;
    mesh.loops[l].e = None;
}

/// `bmesh_radial_faceloop_find_first`: first loop of `v` in the radial
/// cycle through `l`.
pub fn bmesh_radial_faceloop_find_first(mesh: &Mesh, l: LoopId, v: VertId) -> Option<LoopId> {
    mesh.radial_loops_of_loop(l).into_iter().find(|&iter| mesh.loops[iter].v == v)
}

/// `bmesh_radial_faceloop_find_next`: next loop of `v` after `l` in its
/// radial cycle; `l` itself when it is the only one.
pub fn bmesh_radial_faceloop_find_next(mesh: &Mesh, l: LoopId, v: VertId) -> LoopId {
    let mut iter = mesh.loops[l].radial_next.expect("radial cycle not linked");
    loop {
        if mesh.loops[iter].v == v {
            return iter;
        }
        iter = mesh.loops[iter].radial_next.expect("radial cycle not linked");
        if iter == l {
            return l;
        }
    }
}

/// `bmesh_radial_length`: loops in the radial cycle; 0 for no loop,
/// -1 when the cycle exceeds [`BM_LOOP_RADIAL_MAX`] (corrupt).
pub fn bmesh_radial_length(mesh: &Mesh, l: Option<LoopId>) -> i32 {
    let Some(first) = l else { return 0 };
    let mut iter = first;
    let mut i = 0;
    loop {
        i += 1;
        if i >= BM_LOOP_RADIAL_MAX {
            return -1;
        }
        match mesh.loops[iter].radial_next {
            Some(next) if next != first => iter = next,
            Some(_) => return i,
            None => return 0,
        }
    }
}

/// `bmesh_radial_facevert_count`: times `v` appears in the radial cycle.
pub fn bmesh_radial_facevert_count(mesh: &Mesh, l: LoopId, v: VertId) -> i32 {
    mesh.radial_loops_of_loop(l).iter().filter(|&&iter| mesh.loops[iter].v == v).count() as i32
}

/// `bmesh_radial_facevert_count_at_most`: as above, capped at `count_max`.
pub fn bmesh_radial_facevert_count_at_most(mesh: &Mesh, l: LoopId, v: VertId, count_max: i32) -> i32 {
    let mut count = 0;
    for iter in mesh.radial_loops_of_loop(l) {
        if mesh.loops[iter].v == v {
            count += 1;
            if count == count_max {
                break;
            }
        }
    }
    count
}

/// `bmesh_radial_facevert_check`: does `v` appear in the radial cycle?
pub fn bmesh_radial_facevert_check(mesh: &Mesh, l: LoopId, v: VertId) -> bool {
    mesh.radial_loops_of_loop(l).iter().any(|&iter| mesh.loops[iter].v == v)
}

impl Mesh {
    fn radial_loops_of_loop(&self, first: LoopId) -> Vec<LoopId> {
        let mut out = vec![first];
        let mut iter = first;
        while let Some(next) = self.loops[iter].radial_next {
            if next == first || out.len() > self.loops.len() {
                break;
            }
            out.push(next);
            iter = next;
        }
        out
    }
}

/* ------------------------------------------------------------------ */
/* Loop cycle                                                          */

/// `bmesh_loop_validate`: both directions of `f`'s loop cycle close after
/// exactly `f.len` steps and every loop points back at `f`.
pub fn bmesh_loop_validate(mesh: &Mesh, f: FaceId) -> bool {
    let len = mesh.faces[f].len;
    let Some(first) = mesh.faces[f].loop_first else { return false };
    let mut iter = first;
    for _ in 1..len {
        iter = mesh.loops[iter].next;
        if mesh.loops[iter].f != f || iter == first {
            return false;
        }
    }
    if mesh.loops[iter].next != first {
        return false;
    }
    let mut iter = first;
    for _ in 1..len {
        iter = mesh.loops[iter].prev;
        if iter == first {
            return false;
        }
    }
    mesh.loops[iter].prev == first
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two quads sharing an edge: verts 0..5, faces (0,1,2,3) and (1,4,5,2).
    fn two_quads() -> (Mesh, FaceId, FaceId) {
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0],
                   [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f1 = mesh.add_face(&[0, 1, 2, 3]);
        let f2 = mesh.add_face(&[1, 4, 5, 2]);
        (mesh, f1, f2)
    }

    #[test]
    fn disk_cycle_counts_and_exists() {
        let (mesh, _, _) = two_quads();
        assert_eq!(bmesh_disk_count(&mesh, 1), 3);
        assert_eq!(bmesh_disk_count_at_most(&mesh, 1, 2), 2);
        assert_eq!(bmesh_disk_count(&mesh, 0), 2);
        assert!(bmesh_disk_edge_exists(&mesh, 1, 2).is_some());
        assert!(bmesh_disk_edge_exists(&mesh, 0, 5).is_none());
        let e = bmesh_disk_edge_exists(&mesh, 1, 2).unwrap();
        assert!(bmesh_disk_validate(&mesh, 3, e, 1));
        assert!(!bmesh_disk_validate(&mesh, 2, e, 1));
    }

    #[test]
    fn radial_cycle_on_shared_edge() {
        let (mesh, f1, f2) = two_quads();
        let e = bmesh_disk_edge_exists(&mesh, 1, 2).unwrap();
        let head = mesh.edges[e].loop_.unwrap();
        assert_eq!(bmesh_radial_length(&mesh, Some(head)), 2);
        assert_eq!(bmesh_radial_length(&mesh, None), 0);
        assert!(bmesh_radial_validate(&mesh, 2, head));
        assert_eq!(bmesh_radial_facevert_count(&mesh, head, 1), 1);
        assert!(bmesh_radial_facevert_check(&mesh, head, 2));
        assert!(!bmesh_radial_facevert_check(&mesh, head, 0));
        let first = bmesh_radial_faceloop_find_first(&mesh, head, 1).unwrap();
        assert_eq!(mesh.loops[first].f, f1);
        // Next loop of vert 2 after the f2 loop wraps to itself (only one).
        let l2 = mesh.face_loops(f2).into_iter().find(|&l| mesh.loops[l].v == 2).unwrap();
        assert_eq!(bmesh_radial_faceloop_find_next(&mesh, l2, 2), l2);
    }

    #[test]
    fn facevert_counts_and_find_first() {
        let (mesh, _, _) = two_quads();
        assert_eq!(bmesh_disk_facevert_count(&mesh, 1), 2);
        assert_eq!(bmesh_disk_facevert_count_at_most(&mesh, 1, 1), 1);
        assert_eq!(bmesh_disk_facevert_count(&mesh, 0), 1);
        let e = mesh.verts[1].edge.unwrap();
        let l = bmesh_disk_faceloop_find_first(&mesh, e, 1).unwrap();
        assert_eq!(mesh.loops[l].v, 1);
        assert!(bmesh_disk_faceedge_find_first(&mesh, e, 1).is_some());
        // Disk order around vert 1 is 0-1, 1-2, 1-4 (append-before-head).
        assert_eq!(
            bmesh_disk_faceedge_find_next(&mesh, e, 1),
            bmesh_disk_edge_exists(&mesh, 1, 2).unwrap()
        );
    }

    #[test]
    fn loop_validate_and_hidden_skip() {
        let (mut mesh, f1, f2) = two_quads();
        assert!(bmesh_loop_validate(&mesh, f1));
        mesh.faces[f1].len = 3;
        assert!(!bmesh_loop_validate(&mesh, f1));
        mesh.faces[f1].len = 4;
        mesh.faces[f1].head.hflag |= BM_ELEM_HIDDEN;
        let e = mesh.verts[1].edge.unwrap();
        let l = bmesh_disk_faceloop_find_first_visible(&mesh, e, 1).unwrap();
        assert_eq!(mesh.loops[l].f, f2);
    }

    #[test]
    fn radial_remove_and_disk_remove() {
        let (mut mesh, f1, _) = two_quads();
        let e = bmesh_disk_edge_exists(&mesh, 1, 2).unwrap();
        let l = mesh.face_loops(f1).into_iter().find(|&l| mesh.loops[l].e == Some(e)).unwrap();
        bmesh_radial_loop_remove(&mut mesh, e, l);
        assert_eq!(mesh.loops[l].e, None);
        assert_eq!(bmesh_radial_length(&mesh, mesh.edges[e].loop_), 1);
        bmesh_disk_edge_remove(&mut mesh, e, 1);
        assert_eq!(bmesh_disk_count(&mesh, 1), 2);
        assert!(mesh.verts[1].edge.is_some());
    }

    #[test]
    fn vert_replace_moves_disk_membership() {
        let (mut mesh, _, _) = two_quads();
        let v_new = mesh.add_vert([1.0, -1.0, 0.0]);
        let e = bmesh_disk_edge_exists(&mesh, 0, 1).unwrap();
        bmesh_disk_vert_replace(&mut mesh, e, v_new, 1);
        assert_eq!(bmesh_disk_count(&mesh, v_new), 1);
        assert_eq!(bmesh_disk_count(&mesh, 1), 2);
        assert!(bmesh_disk_edge_exists(&mesh, 0, v_new).is_some());
    }

    #[test]
    fn edge_vert_swap_updates_loops() {
        let (mut mesh, f1, _) = two_quads();
        let v_new = mesh.add_vert([0.0, -1.0, 0.0]);
        let e = bmesh_disk_edge_exists(&mesh, 0, 1).unwrap();
        bmesh_edge_vert_swap(&mut mesh, e, v_new, 0);
        let verts: Vec<VertId> = mesh.face_loops(f1).iter().map(|&l| mesh.loops[l].v).collect();
        assert!(verts.contains(&v_new));
        assert!(!verts.contains(&0));
    }
}

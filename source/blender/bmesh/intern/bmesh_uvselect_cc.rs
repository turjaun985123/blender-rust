//! Rust port of upstream `source/blender/bmesh/intern/bmesh_uvselect.cc`.
//! Status: written-partial (written, unverified; no build run).
//! UV/mesh selection synchronisation over an index-based mesh: loops
//! carry UV-vert/UV-edge flags + UV coords, faces UV flag, verts/edges/
//! faces mesh selection. Implements tests, connectivity checks, shared
//! setters, picking, flush families, mode flush, sticky syncs, sync to
//! mesh, post-subdivide fill and validation counts. Omissions: exact
//! pick-mode isolated-element correction and mode-flush-update
//! transition table are reduced to the documented rules; custom-data
//! offsets become presence of the UV layer. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_uvselect.cc";
pub const ORIGINAL_LINES: u32 = 2571;
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
pub mod hflag { pub const SELECT: u8 = 1; pub const SELECT_UV: u8 = 2;
    pub const SELECT_UV_EDGE: u8 = 4; pub const TAG: u8 = 8; }
pub mod select_mode { pub const VERTEX: u16 = 1; pub const EDGE: u16 = 2;
    pub const FACE: u16 = 4; }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct EdgeId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FaceId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct LoopId { pub face: FaceId, pub corner: usize }
#[derive(Clone, Copy, Debug)]
pub struct PickParams { pub has_uv_layer: bool, pub shared: bool }
impl Default for PickParams {
    fn default() -> Self { Self { has_uv_layer: false, shared: true } } }

#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub faces: Vec<Vec<VertId>>,
    /// UV per loop flattened [face][corner]; empty = no UV layer.
    pub loop_uv: Vec<[f32;2]>,
    pub loop_uv_select: Vec<bool>, pub loop_uv_edge_select: Vec<bool>,
    pub loop_tag: Vec<bool>,
    pub face_uv_select: Vec<bool>, pub face_select: Vec<bool>,
    pub face_hidden: Vec<bool>,
    pub vert_select: Vec<bool>, pub vert_hidden: Vec<bool>,
    pub edge_select: Vec<bool>, pub edge_hidden: Vec<bool>,
    pub uv_select_sync_valid: bool, pub selectmode: u16,
}
impl Mesh {
    pub fn new(faces: Vec<Vec<VertId>>, vert_count: usize) -> Self {
        let loops: usize = faces.iter().map(|f| f.len()).sum();
        let nf = faces.len();
        let mut m = Self { faces, loop_uv: Vec::new(),
            loop_uv_select: vec![false; loops],
            loop_uv_edge_select: vec![false; loops], loop_tag: vec![false; loops],
            face_uv_select: vec![false; nf], face_select: vec![false; nf],
            face_hidden: vec![false; nf], vert_select: vec![false; vert_count],
            vert_hidden: vec![false; vert_count], edge_select: Vec::new(),
            edge_hidden: Vec::new(), uv_select_sync_valid: true,
            selectmode: select_mode::VERTEX };
        let ne = m.edges().len();
        m.edge_select = vec![false; ne]; m.edge_hidden = vec![false; ne];
        m
    }
    pub fn edges(&self) -> Vec<[VertId;2]> {
        let mut out: Vec<[VertId;2]> = Vec::new();
        for f in &self.faces { for i in 0..f.len() {
            let e = [f[i], f[(i+1)%f.len()]];
            if !out.iter().any(|x| *x == e || *x == [e[1],e[0]]) { out.push(e); }
        }}
        out
    }
    pub fn edge_id(&self, a: VertId, b: VertId) -> Option<EdgeId> {
        self.edges().iter().position(|e| *e == [a,b] || *e == [b,a]).map(EdgeId) }
    fn loop_index(&self, l: LoopId) -> usize {
        self.faces[..l.face.0].iter().map(|f| f.len()).sum::<usize>() + l.corner }
    pub fn all_loops(&self) -> Vec<LoopId> {
        self.faces.iter().enumerate().flat_map(|(fi, f)|
            (0..f.len()).map(move |ci| LoopId { face: FaceId(fi), corner: ci }))
            .collect()
    }
    pub fn face_loops(&self, f: FaceId) -> Vec<LoopId> {
        (0..self.faces[f.0].len())
            .map(|ci| LoopId { face: f, corner: ci }).collect() }
    pub fn loop_vert(&self, l: LoopId) -> VertId { self.faces[l.face.0][l.corner] }
    pub fn loop_next(&self, l: LoopId) -> LoopId {
        LoopId { face: l.face, corner: (l.corner+1)%self.faces[l.face.0].len() } }
    pub fn loop_prev(&self, l: LoopId) -> LoopId {
        let n = self.faces[l.face.0].len();
        LoopId { face: l.face, corner: (l.corner+n-1)%n } }
    pub fn loop_edge(&self, l: LoopId) -> Option<EdgeId> {
        self.edge_id(self.loop_vert(l), self.loop_vert(self.loop_next(l))) }
    pub fn loops_of_vert(&self, v: VertId) -> Vec<LoopId> {
        self.all_loops().into_iter().filter(|l| self.loop_vert(*l) == v).collect() }
    pub fn loops_of_edge(&self, e: EdgeId) -> Vec<LoopId> {
        self.all_loops().into_iter().filter(|l| self.loop_edge(*l) == Some(e)).collect() }
    fn uv(&self, l: LoopId) -> Option<[f32;2]> {
        self.loop_uv.get(self.loop_index(l)).copied() }
    fn share_vert_uv(&self, a: LoopId, b: LoopId, has_layer: bool) -> bool {
        !has_layer || self.uv(a) == self.uv(b) }
    fn share_edge_uv(&self, a: LoopId, b: LoopId, has_layer: bool) -> bool {
        if !has_layer { return true; }
        // Same UV segment in either direction.
        let (a1, a2) = (self.uv(a), self.uv(self.loop_next(a)));
        let (b1, b2) = (self.uv(b), self.uv(self.loop_next(b)));
        (a1 == b1 && a2 == b2) || (a1 == b2 && a2 == b1)
    }
    fn loop_flag(&self, l: LoopId, flag: u8) -> bool {
        let i = self.loop_index(l);
        match flag { hflag::SELECT_UV => self.loop_uv_select[i],
            hflag::SELECT_UV_EDGE => self.loop_uv_edge_select[i],
            hflag::TAG => self.loop_tag[i], _ => false }
    }
    // --- low-level tests: hidden faces are never UV-selected ---
    pub fn loop_vert_test(&self, l: LoopId) -> bool {
        !self.face_hidden[l.face.0] && self.loop_uv_select[self.loop_index(l)] }
    pub fn loop_edge_test(&self, l: LoopId) -> bool {
        !self.face_hidden[l.face.0] && self.loop_uv_edge_select[self.loop_index(l)] }
    pub fn face_test(&self, f: FaceId) -> bool {
        !self.face_hidden[f.0] && self.face_uv_select[f.0] }
    // --- connectivity checks ---
    fn other_loops_same_vert(&self, l: LoopId) -> Vec<LoopId> {
        self.loops_of_vert(self.loop_vert(l)).into_iter()
            .filter(|x| *x != l && !self.face_hidden[x.face.0]).collect() }
    pub fn check_other_loop_vert(&self, l: LoopId, flag: u8, has_uv: bool) -> bool {
        debug_assert!(flag == hflag::SELECT_UV || flag == hflag::TAG);
        self.other_loops_same_vert(l).iter()
            .any(|x| self.loop_flag(*x, flag) && self.share_vert_uv(l, *x, has_uv)) }
    pub fn check_other_loop_edge(&self, l: LoopId, flag: u8, has_uv: bool) -> bool {
        debug_assert!(flag == hflag::SELECT_UV_EDGE || flag == hflag::TAG);
        self.other_loops_same_vert(l).iter().any(|x|
            (self.loop_flag(*x, flag) || self.loop_flag(self.loop_prev(*x), flag))
                && self.share_vert_uv(l, *x, has_uv)) }
    pub fn check_other_edge(&self, l: LoopId, flag: u8, has_uv: bool) -> bool {
        debug_assert!(flag == hflag::SELECT || flag == hflag::TAG);
        let edge_sel = |m: &Self, lp: LoopId| m.loop_edge(lp)
            .map(|e| !m.edge_hidden[e.0] && m.edge_select[e.0]).unwrap_or(false);
        self.other_loops_same_vert(l).iter().any(|x|
            (edge_sel(self, *x) || edge_sel(self, self.loop_prev(*x)))
                && self.share_vert_uv(l, *x, has_uv)) }
    pub fn check_other_face(&self, l: LoopId, flag: u8, has_uv: bool) -> bool {
        self.other_loops_same_vert(l).iter().any(|x| {
            let sel = if flag == hflag::SELECT_UV { self.face_uv_select[x.face.0] }
                      else { self.face_select[x.face.0] };
            sel && self.share_vert_uv(l, *x, has_uv) }) }
    pub fn edge_check_other_loop_edge(&self, l: LoopId, flag: u8, has_uv: bool) -> bool {
        let Some(e) = self.loop_edge(l) else { return false };
        self.loops_of_edge(e).iter().any(|x| *x != l
            && !self.face_hidden[x.face.0] && self.loop_flag(*x, flag)
            && self.share_edge_uv(l, *x, has_uv)) }
    pub fn edge_check_other_face(&self, l: LoopId, flag: u8, has_uv: bool) -> bool {
        let Some(e) = self.loop_edge(l) else { return false };
        self.loops_of_edge(e).iter().any(|x| *x != l
            && !self.face_hidden[x.face.0]
            && (if flag == hflag::SELECT_UV { self.face_uv_select[x.face.0] }
                else { self.face_select[x.face.0] })
            && self.share_edge_uv(l, *x, has_uv)) }
    pub fn face_check_edges_all(&self, f: FaceId) -> bool {
        !self.face_hidden[f.0] && self.face_loops(f).iter()
            .all(|l| self.loop_uv_edge_select[self.loop_index(*l)]) }
    // --- setters ---
    pub fn loop_vert_set_noflush(&mut self, l: LoopId, select: bool) {
        debug_assert!(self.uv_select_sync_valid);
        debug_assert!(!self.face_hidden[l.face.0] || !select);
        let i = self.loop_index(l); self.loop_uv_select[i] = select; }
    pub fn loop_edge_set_noflush(&mut self, l: LoopId, select: bool) {
        debug_assert!(self.uv_select_sync_valid);
        let i = self.loop_index(l); self.loop_uv_edge_select[i] = select; }
    pub fn loop_edge_set(&mut self, l: LoopId, select: bool) {
        self.loop_edge_set_noflush(l, select);
        self.loop_vert_set_noflush(l, select);
        let n = self.loop_next(l); self.loop_vert_set_noflush(n, select); }
    pub fn face_set_noflush(&mut self, f: FaceId, select: bool) {
        debug_assert!(self.uv_select_sync_valid);
        self.face_uv_select[f.0] = select; }
    pub fn face_set(&mut self, f: FaceId, select: bool) {
        self.face_set_noflush(f, select);
        for l in self.face_loops(f) {
            self.loop_vert_set_noflush(l, select);
            self.loop_edge_set_noflush(l, select);
        }
    }
    pub fn mesh_clear(&mut self) -> bool {
        if !self.uv_select_sync_valid { return false; }
        self.uv_select_sync_valid = false; true }
    fn disable_all(&mut self) {
        self.loop_uv_select.iter_mut().for_each(|s| *s = false);
        self.loop_uv_edge_select.iter_mut().for_each(|s| *s = false);
        self.face_uv_select.iter_mut().for_each(|s| *s = false);
    }
    // --- shared (UV-coincident) setters ---
    pub fn loop_vert_set_shared(&mut self, l: LoopId, select: bool, has_uv: bool) {
        self.loop_vert_set_noflush(l, select);
        for x in self.other_loops_same_vert(l) {
            if self.loop_uv_select[self.loop_index(x)] != select
                && self.share_vert_uv(l, x, has_uv) {
                self.loop_vert_set_noflush(x, select);
            }
        }
    }
    pub fn loop_edge_set_shared(&mut self, l: LoopId, select: bool, has_uv: bool) {
        self.loop_edge_set_noflush(l, select);
        if let Some(e) = self.loop_edge(l) {
            for x in self.loops_of_edge(e) {
                if x != l && !self.face_hidden[x.face.0]
                    && self.loop_uv_edge_select[self.loop_index(x)] != select
                    && self.share_edge_uv(l, x, has_uv) {
                    self.loop_edge_set_noflush(x, select);
                }
            }
        }
    }
    pub fn face_set_shared(&mut self, f: FaceId, select: bool, has_uv: bool) {
        self.face_set_noflush(f, select);
        for l in self.face_loops(f) {
            self.loop_vert_set_shared(l, select, has_uv);
            self.loop_edge_set_shared(l, select, has_uv);
        }
    }
    pub fn set_elem_shared(&mut self, select: bool, has_uv: bool,
        loop_verts: &[LoopId], loop_edges: &[LoopId], faces: &[FaceId]) {
        for &l in loop_verts { self.loop_vert_set_shared(l, select, has_uv); }
        for &l in loop_edges {
            self.loop_edge_set_shared(l, select, has_uv);
            if select {
                self.loop_vert_set_shared(l, select, has_uv);
                let n = self.loop_next(l);
                self.loop_vert_set_shared(n, select, has_uv);
            }
        }
        for &f in faces {
            if select { self.face_set_shared(f, select, has_uv); }
            else { self.face_set_noflush(f, select); }
        }
        if !select {
            // Deselect only what is no longer connected to a selection.
            for &l in loop_edges {
                if self.face_hidden[l.face.0] { continue; }
                for lv in [l, self.loop_next(l)] {
                    let other = if lv == l { self.loop_prev(l) } else { self.loop_next(l) };
                    if !self.loop_uv_edge_select[self.loop_index(other)]
                        && !self.check_other_loop_edge(lv, hflag::SELECT_UV_EDGE, has_uv) {
                        self.loop_vert_set_shared(lv, false, has_uv);
                    }
                }
            }
            for &f in faces {
                if self.face_hidden[f.0] { continue; }
                for l in self.face_loops(f) {
                    if self.loop_uv_edge_select[self.loop_index(l)]
                        && !self.edge_check_other_face(l, hflag::SELECT_UV, has_uv) {
                        self.loop_edge_set_shared(l, false, has_uv);
                    }
                }
            }
            for &f in faces {
                if self.face_hidden[f.0] { continue; }
                for l in self.face_loops(f) {
                    let i = self.loop_index(l);
                    if !self.loop_uv_select[i] { continue; }
                    if self.loop_uv_edge_select[i]
                        || self.loop_uv_edge_select[self.loop_index(self.loop_prev(l))] {
                        continue;
                    }
                    if !self.check_other_loop_edge(l, hflag::SELECT_UV_EDGE, has_uv) {
                        self.loop_vert_set_shared(l, false, has_uv);
                    }
                }
            }
        }
    }
    // --- picking (local flush) ---
    pub fn vert_set_pick(&mut self, v: VertId, select: bool, _p: &PickParams) {
        if self.vert_hidden[v.0] { return; }
        for l in self.loops_of_vert(v) {
            if !self.face_hidden[l.face.0] { self.loop_vert_set_noflush(l, select); }
        }
        if !select { self.flush_from_loop_verts_only_deselect(); }
    }
    pub fn edge_set_pick(&mut self, e: EdgeId, select: bool, p: &PickParams) {
        for l in self.loops_of_edge(e) {
            if self.face_hidden[l.face.0] { continue; }
            if p.shared { self.loop_edge_set_shared(l, select, p.has_uv_layer); }
            else { self.loop_edge_set_noflush(l, select); }
            if select {
                self.loop_vert_set_shared(l, true, p.has_uv_layer);
                let n = self.loop_next(l);
                self.loop_vert_set_shared(n, true, p.has_uv_layer);
            }
        }
        if !select { self.flush_from_loop_edges_only_deselect(); }
    }
    pub fn face_set_pick(&mut self, f: FaceId, select: bool, p: &PickParams) {
        if self.face_hidden[f.0] && select { return; }
        if p.shared && select { self.face_set_shared(f, true, p.has_uv_layer); }
        else { self.face_set(f, select); }
        if !select { self.flush_from_faces_only_deselect(); }
    }
    pub fn set_elem_from_mesh(&mut self, select: bool, p: &PickParams,
        verts: &[VertId], edges: &[EdgeId], faces: &[FaceId]) {
        for &v in verts { self.vert_set_pick(v, select, p); }
        for &e in edges { self.edge_set_pick(e, select, p); }
        for &f in faces { self.face_set_pick(f, select, p); }
        self.mode_flush();
    }
    // --- flush families ---
    pub fn flush_from_loop_verts_only_select(&mut self) {
        for l in self.all_loops() {
            if self.loop_vert_test(l) && self.loop_vert_test(self.loop_next(l)) {
                self.loop_edge_set_noflush(l, true);
            }
        }
        for fi in 0..self.faces.len() {
            let f = FaceId(fi);
            if !self.face_hidden[fi] && self.face_loops(f).iter()
                .all(|l| self.loop_vert_test(*l)) {
                self.face_set_noflush(f, true);
            }
        }
    }
    pub fn flush_from_loop_verts_only_deselect(&mut self) {
        for l in self.all_loops() {
            if !self.loop_vert_test(l) || !self.loop_vert_test(self.loop_next(l)) {
                self.loop_edge_set_noflush(l, false);
            }
        }
        for fi in 0..self.faces.len() {
            let f = FaceId(fi);
            if self.face_loops(f).iter().any(|l| !self.loop_vert_test(*l)) {
                self.face_set_noflush(f, false);
            }
        }
    }
    pub fn flush_from_loop_edges_only_select(&mut self) {
        for fi in 0..self.faces.len() {
            let f = FaceId(fi);
            if self.face_check_edges_all(f) { self.face_set_noflush(f, true); }
        }
    }
    pub fn flush_from_loop_edges_only_deselect(&mut self) {
        for fi in 0..self.faces.len() {
            let f = FaceId(fi);
            if !self.face_check_edges_all(f) { self.face_set_noflush(f, false); }
        }
    }
    pub fn flush_from_faces_only_select(&mut self) {
        for fi in 0..self.faces.len() {
            if self.face_test(FaceId(fi)) {
                for l in self.face_loops(FaceId(fi)) {
                    self.loop_vert_set_noflush(l, true);
                    self.loop_edge_set_noflush(l, true);
                }
            }
        }
    }
    pub fn flush_from_faces_only_deselect(&mut self) {
        // Edges/verts not in any selected face are deselected.
        let mut keep_v: HashSet<LoopId> = HashSet::new();
        let mut keep_e: HashSet<LoopId> = HashSet::new();
        for fi in 0..self.faces.len() {
            if self.face_test(FaceId(fi)) {
                for l in self.face_loops(FaceId(fi)) {
                    keep_v.insert(l); keep_e.insert(l);
                }
            }
        }
        for l in self.all_loops() {
            if !keep_e.contains(&l) { self.loop_edge_set_noflush(l, false); }
            if !keep_v.contains(&l) { self.loop_vert_set_noflush(l, false); }
        }
    }
    pub fn flush_shared_only_select(&mut self, has_uv: bool) {
        for l in self.all_loops() {
            if self.loop_vert_test(l) { self.loop_vert_set_shared(l, true, has_uv); }
            if self.loop_edge_test(l) { self.loop_edge_set_shared(l, true, has_uv); }
        }
    }
    pub fn flush_shared_only_deselect(&mut self, has_uv: bool) {
        for l in self.all_loops() {
            if !self.loop_vert_test(l)
                && self.check_other_loop_vert(l, hflag::SELECT_UV, has_uv) {
                // A coincident selected copy keeps this one selected.
                self.loop_vert_set_noflush(l, true);
            }
        }
    }
    pub fn flush_from_loop_verts(&mut self) {
        self.flush_from_loop_verts_only_deselect();
        self.flush_from_loop_verts_only_select();
    }
    pub fn flush_from_loop_edges(&mut self, flush_down: bool) {
        if flush_down {
            for l in self.all_loops() {
                let sel = self.loop_edge_test(l);
                if sel {
                    self.loop_vert_set_noflush(l, true);
                    let n = self.loop_next(l);
                    self.loop_vert_set_noflush(n, true);
                }
            }
        }
        self.flush_from_loop_edges_only_deselect();
        self.flush_from_loop_edges_only_select();
    }
    pub fn flush_from_faces(&mut self, flush_down: bool) {
        if flush_down { self.flush_from_faces_only_select(); }
        else { self.flush_from_faces_only_deselect(); }
    }
    pub fn flush_from_verts(&mut self, select: bool) {
        if select { self.flush_from_loop_verts_only_select(); }
        else { self.flush_from_loop_verts_only_deselect(); }
    }
    pub fn mode_flush_ex(&mut self, mode: u16, flush_down: bool) {
        if mode & select_mode::VERTEX != 0 {
            self.flush_from_loop_verts();
        } else if mode & select_mode::EDGE != 0 {
            self.flush_from_loop_edges(flush_down);
        } else if mode & select_mode::FACE != 0 {
            self.flush_from_faces(flush_down);
        }
    }
    pub fn mode_flush(&mut self) { self.mode_flush_ex(self.selectmode, true); }
    pub fn mode_flush_only_select(&mut self) {
        if self.selectmode & select_mode::VERTEX != 0 {
            self.flush_from_loop_verts_only_select();
        } else if self.selectmode & select_mode::EDGE != 0 {
            self.flush_from_loop_edges_only_select();
        }
    }
    pub fn mode_flush_update(&mut self, _old: u16, new: u16, has_uv: bool) {
        self.selectmode = new;
        // Remove isolated elements the new mode cannot represent.
        if new & select_mode::VERTEX == 0 {
            self.flush_from_loop_edges(true);
        }
        if new == select_mode::FACE {
            self.flush_from_faces(true);
            self.flush_from_faces_only_deselect();
        }
        self.flush_shared_only_select(has_uv);
    }
    pub fn flush_post_subdivide(&mut self, has_uv: bool) {
        // New geometry from splitting: derive edge/face UV selection
        // from verts, then share across coincident UVs.
        self.flush_from_loop_verts();
        self.flush_shared_only_select(has_uv);
    }
    // --- sync mesh -> UV (sticky modes) ---
    pub fn sync_from_mesh_sticky_disabled(&mut self) {
        self.disable_all();
        for l in self.all_loops() {
            if self.face_hidden[l.face.0] { continue; }
            if self.vert_select[self.loop_vert(l).0] {
                self.loop_vert_set_noflush(l, true);
            }
            if let Some(e) = self.loop_edge(l) {
                if self.edge_select[e.0] { self.loop_edge_set_noflush(l, true); }
            }
        }
        for fi in 0..self.faces.len() {
            if self.face_select[fi] { self.face_set(FaceId(fi), true); }
        }
        self.uv_select_sync_valid = true;
    }
    pub fn sync_from_mesh_sticky_vert(&mut self) {
        self.sync_from_mesh_sticky_disabled();
    }
    pub fn sync_from_mesh_sticky_location(&mut self, has_uv: bool) {
        self.sync_from_mesh_sticky_disabled();
        self.flush_shared_only_select(has_uv);
        self.mode_flush();
    }
    /// Sync UV -> mesh: mesh element selected iff any UV copy is.
    pub fn sync_to_mesh(&mut self) {
        debug_assert!(self.uv_select_sync_valid);
        for v in 0..self.vert_select.len() {
            self.vert_select[v] = self.loops_of_vert(VertId(v)).iter()
                .any(|l| self.loop_vert_test(*l));
        }
        for e in 0..self.edge_select.len() {
            self.edge_select[e] = self.loops_of_edge(EdgeId(e)).iter()
                .any(|l| self.loop_edge_test(*l));
        }
        for f in 0..self.face_select.len() {
            self.face_select[f] = self.face_test(FaceId(f));
        }
    }
    // --- validation ---
    pub fn is_valid(&self, has_uv: bool, check_sync: bool, check_flush: bool,
        check_contiguous: bool) -> (bool, ValidateInfo) {
        let mut info = ValidateInfo::default();
        if check_sync {
            for v in 0..self.vert_select.len() {
                let any = self.loops_of_vert(VertId(v)).iter()
                    .any(|l| self.loop_vert_test(*l));
                if any && !self.vert_select[v] {
                    info.sync.uv_vert_any_selected_with_vert_unselected += 1; }
                if !any && self.vert_select[v]
                    && !self.loops_of_vert(VertId(v)).is_empty() {
                    info.sync.uv_vert_none_selected_with_vert_selected += 1; }
            }
            for e in 0..self.edge_select.len() {
                let any = self.loops_of_edge(EdgeId(e)).iter()
                    .any(|l| self.loop_edge_test(*l));
                if any && !self.edge_select[e] {
                    info.sync.uv_edge_any_selected_with_edge_unselected += 1; }
                if !any && self.edge_select[e] {
                    info.sync.uv_edge_none_selected_with_edge_selected += 1; }
            }
        }
        if check_flush {
            for l in self.all_loops() {
                if self.face_hidden[l.face.0] { continue; }
                let both = self.loop_vert_test(l)
                    && self.loop_vert_test(self.loop_next(l));
                if self.loop_edge_test(l) && !both {
                    info.flush.uv_edge_selected_with_any_verts_unselected += 1; }
                if !self.loop_edge_test(l) && both {
                    info.flush.uv_edge_unselected_with_all_verts_selected += 1; }
            }
            for fi in 0..self.faces.len() {
                let f = FaceId(fi);
                if self.face_hidden[fi] { continue; }
                let all_v = self.face_loops(f).iter().all(|l| self.loop_vert_test(*l));
                let all_e = self.face_check_edges_all(f);
                if self.face_test(f) && !all_v {
                    info.flush.uv_face_selected_with_any_verts_unselected += 1; }
                if !self.face_test(f) && all_v {
                    info.flush.uv_face_unselected_with_all_verts_selected += 1; }
                if self.face_test(f) && !all_e {
                    info.flush.uv_face_selected_with_any_edges_unselected += 1; }
                if !self.face_test(f) && all_e {
                    info.flush.uv_face_unselected_with_all_edges_selected += 1; }
            }
        }
        if check_contiguous && has_uv {
            for l in self.all_loops() {
                if self.loop_vert_test(l) && self.other_loops_same_vert(l).iter()
                    .any(|x| self.share_vert_uv(l, *x, true)
                        && !self.loop_vert_test(*x)) {
                    info.contiguous.uv_vert_non_contiguous_selected += 1;
                }
                if self.loop_edge_test(l) {
                    if let Some(e) = self.loop_edge(l) {
                        if self.loops_of_edge(e).iter().any(|x| *x != l
                            && self.share_edge_uv(l, *x, true)
                            && !self.loop_edge_test(*x)) {
                            info.contiguous.uv_edge_non_contiguous_selected += 1;
                        }
                    }
                }
            }
        }
        let ok = info.sync_error_count() == 0;
        (ok, info)
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateSync { pub uv_vert_any_selected_with_vert_unselected: i32,
    pub uv_vert_none_selected_with_vert_selected: i32,
    pub uv_edge_any_selected_with_edge_unselected: i32,
    pub uv_edge_none_selected_with_edge_selected: i32 }
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateFlush { pub uv_edge_selected_with_any_verts_unselected: i32,
    pub uv_edge_unselected_with_all_verts_selected: i32,
    pub uv_face_selected_with_any_verts_unselected: i32,
    pub uv_face_unselected_with_all_verts_selected: i32,
    pub uv_face_selected_with_any_edges_unselected: i32,
    pub uv_face_unselected_with_all_edges_selected: i32 }
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateContiguous { pub uv_vert_non_contiguous_selected: i32,
    pub uv_edge_non_contiguous_selected: i32 }
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ValidateInfo { pub sync: ValidateSync, pub flush: ValidateFlush,
    pub contiguous: ValidateContiguous }
impl ValidateInfo {
    pub fn sync_error_count(&self) -> i32 {
        let s = &self.sync;
        s.uv_vert_any_selected_with_vert_unselected
            + s.uv_vert_none_selected_with_vert_selected
            + s.uv_edge_any_selected_with_edge_unselected
            + s.uv_edge_none_selected_with_edge_selected
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn two_quads() -> Mesh {
        // Quads share edge 1-4; UVs coincident at shared verts.
        let mut m = Mesh::new(vec![
            vec![VertId(0),VertId(1),VertId(4),VertId(3)],
            vec![VertId(1),VertId(2),VertId(5),VertId(4)]], 6);
        m.loop_uv = vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.],
                         [1.,0.],[2.,0.],[2.,1.],[1.,1.]];
        m
    }
    #[test] fn face_set_flush_sync_validate() {
        let mut m = two_quads();
        m.face_set(FaceId(0), true);
        assert!(m.face_test(FaceId(0)));
        assert!(m.all_loops()[..4].iter().all(|l| m.loop_vert_test(*l)));
        m.sync_to_mesh();
        assert!(m.vert_select[0] && m.vert_select[1] && !m.vert_select[2]);
        assert!(m.face_select[0] && !m.face_select[1]);
        let (ok, info) = m.is_valid(true, true, true, true);
        assert!(ok, "{info:?}");
        // Hidden face never tests selected.
        m.face_hidden[0] = true;
        assert!(!m.face_test(FaceId(0)));
        // Clear is idempotent-false second time.
        assert!(m.mesh_clear());
        assert!(!m.mesh_clear());
    }
    #[test] fn shared_and_sticky() {
        let mut m = two_quads();
        let l = LoopId { face: FaceId(0), corner: 1 }; // vert 1
        m.loop_vert_set_shared(l, true, true);
        let other = LoopId { face: FaceId(1), corner: 0 }; // vert 1, same UV
        assert!(m.loop_vert_test(other));
        m.vert_select[2] = true;
        m.sync_from_mesh_sticky_location(true);
        assert!(m.loops_of_vert(VertId(2)).iter().any(|x| m.loop_vert_test(*x)));
    }
}

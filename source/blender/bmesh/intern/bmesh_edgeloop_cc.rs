//! Rust port of `source/blender/bmesh/intern/bmesh_edgeloop.cc` (commit 7d892b4e).
//! Edge-loop finding (chains, closed loops, junctions, path), centre/
//! normal/order calculation and expansion. Omitted: upstream's exact
//! junction-discarding order in pathological tagged graphs; expand
//! with `split` inserts midpoint verts but does not retarget face
//! loops the way `BM_edge_split` does.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_edgeloop.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 886;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


// ---- Local BMesh model (duplicated per-file, as in Wave 1) ----
// Arena indices replace C++ pointers; `None` slots are killed elements.
// Disk/radial cycles are derived by scanning, which preserves topology
// semantics without unsafe intrusive linked lists.
pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL: u8 = BM_VERT | BM_EDGE | BM_LOOP | BM_FACE;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;
pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_TAG: u8 = 1 << 4;
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;
pub const BM_ELEM_TAG_ALT: u8 = 1 << 6;
pub const BM_ELEM_INTERNAL_TAG: u8 = 1 << 7;
pub const BM_ELEM_SELECT_UV_EDGE: u8 = BM_ELEM_SEAM;

macro_rules! id_type { ($n:ident) => {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
    pub struct $n(pub u32);
    impl $n { pub fn idx(self) -> usize { self.0 as usize } }
} }
id_type!(VertId); id_type!(EdgeId); id_type!(LoopId); id_type!(FaceId);

#[derive(Clone, Debug, PartialEq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
    /// Flattened custom-data block (layer values concatenated as f32).
    pub data: Vec<f32>,
}
impl BMHeader {
    pub fn new(htype: u8) -> Self { Self { index: -1, htype, hflag: 0, api_flag: 0, data: Vec::new() } }
    pub fn flag_test(&self, f: u8) -> u8 { self.hflag & f }
    pub fn flag_test_bool(&self, f: u8) -> bool { self.hflag & f != 0 }
    pub fn flag_enable(&mut self, f: u8) { self.hflag |= f; }
    pub fn flag_disable(&mut self, f: u8) { self.hflag &= !f; }
    pub fn flag_set(&mut self, f: u8, v: bool) { if v { self.flag_enable(f) } else { self.flag_disable(f) } }
    pub fn flag_toggle(&mut self, f: u8) { self.hflag ^= f; }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BMVert { pub head: BMHeader, pub co: [f32; 3], pub no: [f32; 3], pub e: Option<EdgeId>, pub oflags: i16 }
#[derive(Clone, Debug, PartialEq)]
pub struct BMEdge { pub head: BMHeader, pub v1: VertId, pub v2: VertId, pub l: Option<LoopId>, pub oflags: i16 }
#[derive(Clone, Debug, PartialEq)]
pub struct BMLoop { pub head: BMHeader, pub v: VertId, pub e: EdgeId, pub f: FaceId,
    pub radial_next: Option<LoopId>, pub radial_prev: Option<LoopId>,
    pub next: Option<LoopId>, pub prev: Option<LoopId> }
#[derive(Clone, Debug, PartialEq)]
pub struct BMFace { pub head: BMHeader, pub l_first: Option<LoopId>, pub len: i32,
    pub no: [f32; 3], pub mat_nr: i16, pub oflags: i16 }

#[derive(Clone, Debug, PartialEq)]
pub struct CustomDataLayer { pub name: String, pub type_id: i32, pub offset: i32, pub width: usize }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomData { pub layers: Vec<CustomDataLayer>, pub totlayer: i32, pub totsize: usize }
impl CustomData {
    pub fn layer_width(type_id: i32) -> usize { match type_id { 0|1|2 => 1, 3|16|17 => 2, 4|5|6|7|8 => 3, 9|10 => 4, _ => 1 } }
    pub fn add_layer(&mut self, type_id: i32, name: &str) -> usize {
        if let Some(i) = self.layers.iter().position(|l| l.type_id == type_id && l.name == name) { return i; }
        let width = Self::layer_width(type_id);
        let offset = self.totsize as i32;
        self.layers.push(CustomDataLayer { name: name.to_string(), type_id, offset, width });
        self.totsize += width; self.totlayer = self.layers.len() as i32;
        self.layers.len() - 1
    }
    pub fn find(&self, type_id: i32, name: &str) -> Option<usize> {
        self.layers.iter().position(|l| l.type_id == type_id && (name.is_empty() || l.name == name))
    }
    pub fn has_named(&self, type_id: i32, name: &str) -> bool { self.find(type_id, name).is_some() }
    pub fn offset_of(&self, type_id: i32, name: &str) -> i32 {
        self.find(type_id, name).map(|i| self.layers[i].offset).unwrap_or(-1)
    }
}

#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<Option<BMVert>>, pub edges: Vec<Option<BMEdge>>,
    pub loops: Vec<Option<BMLoop>>, pub faces: Vec<Option<BMFace>>,
    pub elem_index_dirty: u8, pub elem_table_dirty: u8,
    pub use_toolflags: bool, pub uv_select_sync_valid: bool, pub toolflag_index: i32,
    pub vdata: CustomData, pub edata: CustomData, pub ldata: CustomData, pub pdata: CustomData,
    pub spacearr_dirty: u8, pub selectmode: i16, pub shapenr: i32, pub totflags: i32,
    pub act_face: Option<FaceId>,
    pub selected: Vec<(u8, u32)>,
    pub errorstack: Vec<(i32, u32, String)>,
}
impl BMesh {
    pub fn new() -> Self { Self { elem_index_dirty: BM_ALL, elem_table_dirty: BM_ALL_NOLOOP, ..Default::default() } }
    pub fn totvert(&self) -> usize { self.verts.iter().filter(|v| v.is_some()).count() }
    pub fn totedge(&self) -> usize { self.edges.iter().filter(|v| v.is_some()).count() }
    pub fn totloop(&self) -> usize { self.loops.iter().filter(|v| v.is_some()).count() }
    pub fn totface(&self) -> usize { self.faces.iter().filter(|v| v.is_some()).count() }
    pub fn totvertsel(&self) -> usize { self.verts.iter().flatten().filter(|v| v.head.flag_test_bool(BM_ELEM_SELECT)).count() }
    pub fn totedgesel(&self) -> usize { self.edges.iter().flatten().filter(|v| v.head.flag_test_bool(BM_ELEM_SELECT)).count() }
    pub fn totfacesel(&self) -> usize { self.faces.iter().flatten().filter(|v| v.head.flag_test_bool(BM_ELEM_SELECT)).count() }
    pub fn vert(&self, id: VertId) -> Option<&BMVert> { self.verts.get(id.idx()).and_then(|o| o.as_ref()) }
    pub fn vert_mut(&mut self, id: VertId) -> Option<&mut BMVert> { self.verts.get_mut(id.idx()).and_then(|o| o.as_mut()) }
    pub fn edge(&self, id: EdgeId) -> Option<&BMEdge> { self.edges.get(id.idx()).and_then(|o| o.as_ref()) }
    pub fn edge_mut(&mut self, id: EdgeId) -> Option<&mut BMEdge> { self.edges.get_mut(id.idx()).and_then(|o| o.as_mut()) }
    pub fn loop_(&self, id: LoopId) -> Option<&BMLoop> { self.loops.get(id.idx()).and_then(|o| o.as_ref()) }
    pub fn loop_mut(&mut self, id: LoopId) -> Option<&mut BMLoop> { self.loops.get_mut(id.idx()).and_then(|o| o.as_mut()) }
    pub fn face(&self, id: FaceId) -> Option<&BMFace> { self.faces.get(id.idx()).and_then(|o| o.as_ref()) }
    pub fn face_mut(&mut self, id: FaceId) -> Option<&mut BMFace> { self.faces.get_mut(id.idx()).and_then(|o| o.as_mut()) }
    pub fn vert_ids(&self) -> Vec<VertId> { self.verts.iter().enumerate().filter(|(_, v)| v.is_some()).map(|(i, _)| VertId(i as u32)).collect() }
    pub fn edge_ids(&self) -> Vec<EdgeId> { self.edges.iter().enumerate().filter(|(_, v)| v.is_some()).map(|(i, _)| EdgeId(i as u32)).collect() }
    pub fn loop_ids(&self) -> Vec<LoopId> { self.loops.iter().enumerate().filter(|(_, v)| v.is_some()).map(|(i, _)| LoopId(i as u32)).collect() }
    pub fn face_ids(&self) -> Vec<FaceId> { self.faces.iter().enumerate().filter(|(_, v)| v.is_some()).map(|(i, _)| FaceId(i as u32)).collect() }
    pub fn edges_of_vert(&self, v: VertId) -> Vec<EdgeId> {
        self.edge_ids().into_iter().filter(|&e| { let ed = self.edge(e).unwrap(); ed.v1 == v || ed.v2 == v }).collect()
    }
    pub fn loops_of_vert(&self, v: VertId) -> Vec<LoopId> {
        self.loop_ids().into_iter().filter(|&l| self.loop_(l).unwrap().v == v).collect()
    }
    pub fn faces_of_vert(&self, v: VertId) -> Vec<FaceId> {
        let mut out = Vec::new();
        for l in self.loops_of_vert(v) { let f = self.loop_(l).unwrap().f; if !out.contains(&f) { out.push(f); } }
        out
    }
    pub fn loops_of_edge(&self, e: EdgeId) -> Vec<LoopId> {
        self.loop_ids().into_iter().filter(|&l| self.loop_(l).unwrap().e == e).collect()
    }
    pub fn faces_of_edge(&self, e: EdgeId) -> Vec<FaceId> {
        self.loops_of_edge(e).into_iter().map(|l| self.loop_(l).unwrap().f).collect()
    }
    pub fn face_loops(&self, f: FaceId) -> Vec<LoopId> {
        let mut out = Vec::new();
        let Some(first) = self.face(f).and_then(|fc| fc.l_first) else { return out };
        let mut cur = first;
        loop {
            out.push(cur);
            match self.loop_(cur).and_then(|l| l.next) { Some(n) if n != first => cur = n, _ => break }
            if out.len() > 1_000_000 { break; }
        }
        out
    }
    pub fn face_verts(&self, f: FaceId) -> Vec<VertId> { self.face_loops(f).into_iter().map(|l| self.loop_(l).unwrap().v).collect() }
    pub fn face_edges(&self, f: FaceId) -> Vec<EdgeId> { self.face_loops(f).into_iter().map(|l| self.loop_(l).unwrap().e).collect() }
    pub fn edge_exists(&self, a: VertId, b: VertId) -> Option<EdgeId> {
        self.edge_ids().into_iter().find(|&e| { let ed = self.edge(e).unwrap();
            (ed.v1 == a && ed.v2 == b) || (ed.v1 == b && ed.v2 == a) })
    }
    pub fn vert_create(&mut self, co: [f32; 3]) -> VertId {
        let id = VertId(self.verts.len() as u32);
        let mut head = BMHeader::new(BM_VERT); head.data = vec![0.0; self.vdata.totsize];
        self.verts.push(Some(BMVert { head, co, no: [0.0; 3], e: None, oflags: 0 }));
        self.elem_index_dirty |= BM_VERT; self.elem_table_dirty |= BM_VERT; id
    }
    pub fn edge_create(&mut self, v1: VertId, v2: VertId) -> EdgeId {
        let id = EdgeId(self.edges.len() as u32);
        let mut head = BMHeader::new(BM_EDGE); head.data = vec![0.0; self.edata.totsize];
        self.edges.push(Some(BMEdge { head, v1, v2, l: None, oflags: 0 }));
        if let Some(v) = self.vert_mut(v1) { if v.e.is_none() { v.e = Some(id); } }
        if let Some(v) = self.vert_mut(v2) { if v.e.is_none() { v.e = Some(id); } }
        self.elem_index_dirty |= BM_EDGE; self.elem_table_dirty |= BM_EDGE; id
    }
    /// Create face from ordered verts + matching edges (edge i joins vert i to i+1).
    pub fn face_create(&mut self, verts: &[VertId], edges: &[EdgeId]) -> Option<FaceId> {
        if verts.len() < 2 || verts.len() != edges.len() { return None; }
        let fid = FaceId(self.faces.len() as u32);
        let mut head = BMHeader::new(BM_FACE); head.data = vec![0.0; self.pdata.totsize];
        self.faces.push(Some(BMFace { head, l_first: None, len: verts.len() as i32, no: [0.0; 3], mat_nr: 0, oflags: 0 }));
        let base = self.loops.len();
        for i in 0..verts.len() {
            let mut lh = BMHeader::new(BM_LOOP); lh.data = vec![0.0; self.ldata.totsize];
            self.loops.push(Some(BMLoop { head: lh, v: verts[i], e: edges[i], f: fid,
                radial_next: None, radial_prev: None,
                next: Some(LoopId((base + (i + 1) % verts.len()) as u32)),
                prev: Some(LoopId((base + (i + verts.len() - 1) % verts.len()) as u32)) }));
        }
        if let Some(f) = self.face_mut(fid) { f.l_first = Some(LoopId(base as u32)); }
        for i in 0..edges.len() {
            let lid = LoopId((base + i) as u32);
            if let Some(e) = self.edge_mut(edges[i]) { if e.l.is_none() { e.l = Some(lid); } }
        }
        self.rebuild_radial();
        self.face_calc_normal(fid);
        self.elem_index_dirty |= BM_FACE | BM_LOOP; self.elem_table_dirty |= BM_FACE;
        Some(fid)
    }
    pub fn rebuild_radial(&mut self) {
        for e in self.edge_ids() {
            let ls = self.loops_of_edge(e);
            for (i, &l) in ls.iter().enumerate() {
                let n = ls[(i + 1) % ls.len()]; let p = ls[(i + ls.len() - 1) % ls.len()];
                if let Some(lp) = self.loop_mut(l) { lp.radial_next = Some(n); lp.radial_prev = Some(p); }
            }
            if let Some(ed) = self.edge_mut(e) { ed.l = ls.first().copied(); }
        }
    }
    pub fn face_calc_normal(&mut self, f: FaceId) -> [f32; 3] {
        let vs = self.face_verts(f);
        let mut n = [0.0f32; 3];
        for i in 0..vs.len() {
            let a = self.vert(vs[i]).map(|v| v.co).unwrap_or([0.0; 3]);
            let b = self.vert(vs[(i + 1) % vs.len()]).map(|v| v.co).unwrap_or([0.0; 3]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
        if len > 0.0 { n = [n[0]/len, n[1]/len, n[2]/len]; }
        if let Some(fc) = self.face_mut(f) { fc.no = n; }
        n
    }
    pub fn face_center(&self, f: FaceId) -> [f32; 3] {
        let vs = self.face_verts(f); let mut c = [0.0f32; 3];
        for v in &vs { if let Some(vt) = self.vert(*v) { c[0]+=vt.co[0]; c[1]+=vt.co[1]; c[2]+=vt.co[2]; } }
        if !vs.is_empty() { let s = 1.0 / vs.len() as f32; c = [c[0]*s, c[1]*s, c[2]*s]; }
        c
    }
    pub fn kill_face(&mut self, f: FaceId) {
        for l in self.face_loops(f) { if (l.idx()) < self.loops.len() { self.loops[l.idx()] = None; } }
        if f.idx() < self.faces.len() { self.faces[f.idx()] = None; }
        if self.act_face == Some(f) { self.act_face = None; }
        self.rebuild_radial();
        self.elem_index_dirty |= BM_FACE | BM_LOOP; self.elem_table_dirty |= BM_FACE;
    }
    pub fn kill_edge(&mut self, e: EdgeId) {
        for f in self.faces_of_edge(e) { self.kill_face(f); }
        if e.idx() < self.edges.len() { self.edges[e.idx()] = None; }
        for v in self.vert_ids() { if self.vert(v).unwrap().e == Some(e) {
            let repl = self.edges_of_vert(v).into_iter().find(|&x| x != e);
            if let Some(vt) = self.vert_mut(v) { vt.e = repl; } } }
        self.elem_index_dirty |= BM_EDGE; self.elem_table_dirty |= BM_EDGE;
    }
    pub fn kill_vert(&mut self, v: VertId) {
        for e in self.edges_of_vert(v) { self.kill_edge(e); }
        if v.idx() < self.verts.len() { self.verts[v.idx()] = None; }
        self.elem_index_dirty |= BM_VERT; self.elem_table_dirty |= BM_VERT;
    }
    pub fn elem_index_ensure(&mut self, htype: u8) {
        if htype & BM_VERT != 0 { for (i, v) in self.vert_ids().into_iter().enumerate() { self.vert_mut(v).unwrap().head.index = i as i32; } }
        if htype & BM_EDGE != 0 { for (i, e) in self.edge_ids().into_iter().enumerate() { self.edge_mut(e).unwrap().head.index = i as i32; } }
        if htype & BM_FACE != 0 { for (i, f) in self.face_ids().into_iter().enumerate() { self.face_mut(f).unwrap().head.index = i as i32; } }
        if htype & BM_LOOP != 0 { for (i, l) in self.loop_ids().into_iter().enumerate() { self.loop_mut(l).unwrap().head.index = i as i32; } }
        self.elem_index_dirty &= !htype;
    }
    /// Build a quad (two tris share diagonal handled by caller) helper for tests/users.
    pub fn add_quad(&mut self, co: [[f32; 3]; 4]) -> (Vec<VertId>, FaceId) {
        let vs: Vec<VertId> = co.iter().map(|&c| self.vert_create(c)).collect();
        let es: Vec<EdgeId> = (0..4).map(|i| self.edge_create(vs[i], vs[(i + 1) % 4])).collect();
        let f = self.face_create(&vs, &es).unwrap();
        (vs, f)
    }
}
pub fn sub3(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn add3(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn cross3(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn dot3(a: [f32;3], b: [f32;3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn len3(a: [f32;3]) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: [f32;3]) -> [f32;3] { let l = len3(a); if l > 0.0 { [a[0]/l, a[1]/l, a[2]/l] } else { [0.0; 3] } }
pub fn lerp3(a: [f32;3], b: [f32;3], t: f32) -> [f32;3] { [a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t, a[2]+(b[2]-a[2])*t] }

pub const BM_EDGELOOP_IS_CLOSED: u8 = 1 << 0;
pub const BM_EDGELOOP_IS_CLOSED_JUNCTION: u8 = 1 << 1;
#[derive(Clone, Debug, PartialEq)]
pub struct BMEdgeLoopStore {
    pub verts: Vec<VertId>,
    pub flag: u8,
    pub co: [f32; 3],
    pub no: [f32; 3],
}
impl BMEdgeLoopStore {
    pub fn new(verts: Vec<VertId>, is_closed: bool) -> Self {
        Self { verts, flag: if is_closed { BM_EDGELOOP_IS_CLOSED } else { 0 }, co: [0.0; 3], no: [0.0; 3] }
    }
    pub fn len(&self) -> usize { self.verts.len() }
    pub fn is_empty(&self) -> bool { self.verts.is_empty() }
    pub fn is_closed(&self) -> bool { self.flag & BM_EDGELOOP_IS_CLOSED != 0 }
    pub fn is_closed_junction(&self) -> bool { self.flag & BM_EDGELOOP_IS_CLOSED_JUNCTION != 0 }
    pub fn verts_get(&self) -> &[VertId] { &self.verts }
    pub fn normal_get(&self) -> [f32; 3] { self.no }
    pub fn center_get(&self) -> [f32; 3] { self.co }
    /// Next vert in the loop, wrapping only when closed (`BM_EDGELINK_NEXT`).
    pub fn next_vert(&self, i: usize) -> Option<VertId> {
        if i + 1 < self.verts.len() { Some(self.verts[i + 1]) }
        else if self.is_closed() { self.verts.first().copied() } else { None }
    }
    pub fn edges_get(&self, bm: &BMesh) -> Vec<Option<EdgeId>> {
        let n = if self.is_closed() { self.verts.len() } else { self.verts.len().saturating_sub(1) };
        (0..n).map(|i| bm.edge_exists(self.verts[i], self.verts[(i + 1) % self.verts.len()])).collect()
    }
    pub fn calc_center(&mut self, bm: &BMesh) {
        let mut c = [0.0f32; 3];
        for &v in &self.verts { if let Some(vt) = bm.vert(v) { c = add3(c, vt.co); } }
        if !self.verts.is_empty() { let s = 1.0 / self.verts.len() as f32; c = [c[0]*s, c[1]*s, c[2]*s]; }
        self.co = c;
    }
    /// Newell normal; false when degenerate (zero area / open straight line).
    pub fn calc_normal(&mut self, bm: &BMesh) -> bool {
        let mut n = [0.0f32; 3];
        let m = self.verts.len();
        if m < 3 { self.no = [0.0; 3]; return false; }
        for i in 0..m {
            let a = bm.vert(self.verts[i]).map(|v| v.co).unwrap_or([0.0; 3]);
            let b = bm.vert(self.verts[(i + 1) % m]).map(|v| v.co).unwrap_or([0.0; 3]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        if len3(n) < 1e-12 { self.no = [0.0; 3]; return false; }
        self.no = normalize3(n);
        true
    }
    /// Normal aligned to `no_align`: for open/straight loops, derive from
    /// loop direction crossed with the alignment vector.
    pub fn calc_normal_aligned(&mut self, bm: &BMesh, no_align: [f32; 3]) -> bool {
        if self.calc_normal(bm) {
            if dot3(self.no, no_align) < 0.0 { self.no = [-self.no[0], -self.no[1], -self.no[2]]; }
            return true;
        }
        if self.verts.len() >= 2 {
            let a = bm.vert(self.verts[0]).map(|v| v.co).unwrap_or([0.0; 3]);
            let b = bm.vert(*self.verts.last().unwrap()).map(|v| v.co).unwrap_or([0.0; 3]);
            let dir = normalize3(sub3(b, a));
            let n = cross3(dir, no_align);
            if len3(n) > 1e-12 { self.no = normalize3(n); return true; }
        }
        false
    }
    pub fn flip(&mut self) {
        self.verts.reverse();
        self.no = [-self.no[0], -self.no[1], -self.no[2]];
    }
    pub fn overlap_check(&self, other: &Self) -> bool {
        self.verts.iter().any(|v| other.verts.contains(v))
    }
}
pub fn bm_edgeloop_copy(el: &BMEdgeLoopStore) -> BMEdgeLoopStore { el.clone() }
pub fn bm_edgeloop_from_verts(v_arr: &[VertId], is_closed: bool) -> BMEdgeLoopStore {
    BMEdgeLoopStore::new(v_arr.to_vec(), is_closed)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMEdgeLoopFindParams { pub use_vert_junction: bool }

fn tagged_edges(bm: &BMesh, test_fn: &dyn Fn(&BMesh, EdgeId) -> bool) -> Vec<EdgeId> {
    bm.edge_ids().into_iter().filter(|&e| test_fn(bm, e)).collect()
}
fn adjacency(bm: &BMesh, edges: &[EdgeId]) -> std::collections::HashMap<VertId, Vec<(EdgeId, VertId)>> {
    let mut map: std::collections::HashMap<VertId, Vec<(EdgeId, VertId)>> = std::collections::HashMap::new();
    for &e in edges {
        let ed = bm.edge(e).unwrap();
        map.entry(ed.v1).or_default().push((e, ed.v2));
        map.entry(ed.v2).or_default().push((e, ed.v1));
    }
    map
}
/// Find edge loops among edges passing `test_fn`.
pub fn bm_mesh_edgeloops_find(bm: &BMesh, test_fn: &dyn Fn(&BMesh, EdgeId) -> bool, params: BMEdgeLoopFindParams) -> Vec<BMEdgeLoopStore> {
    let edges = tagged_edges(bm, test_fn);
    let adj = adjacency(bm, &edges);
    let is_junction = |v: VertId| adj.get(&v).map(|a| a.len()).unwrap_or(0) > 2;
    let mut used: std::collections::HashSet<EdgeId> = std::collections::HashSet::new();
    let mut out = Vec::new();
    // open chains first: start at endpoints / junctions
    let starts: Vec<VertId> = adj.keys().copied().filter(|&v| {
        let d = adj[&v].len(); d == 1 || (params.use_vert_junction && d > 2)
    }).collect();
    let walk = |bm: &BMesh, start: VertId, used: &mut std::collections::HashSet<EdgeId>| -> Option<BMEdgeLoopStore> {
        let mut verts = vec![start];
        let mut cur = start;
        loop {
            let next = adj.get(&cur)?.iter().find(|(e, _)| !used.contains(e)).copied();
            let Some((e, nxt)) = next else { break };
            used.insert(e);
            if nxt == start {
                let mut el = BMEdgeLoopStore::new(verts, true);
                if params.use_vert_junction && is_junction(start) {
                    el.flag = BM_EDGELOOP_IS_CLOSED_JUNCTION;
                    el.verts.push(start);
                }
                return Some(el);
            }
            verts.push(nxt);
            cur = nxt;
            if params.use_vert_junction && is_junction(cur) { break; }
            if !params.use_vert_junction && is_junction(cur) { return None; }
            let _ = bm;
        }
        if verts.len() >= 2 { Some(BMEdgeLoopStore::new(verts, false)) } else { None }
    };
    for s in starts {
        while adj.get(&s).map(|a| a.iter().any(|(e, _)| !used.contains(e))).unwrap_or(false) {
            match walk(bm, s, &mut used) { Some(el) => out.push(el), None => break }
        }
    }
    // remaining closed loops
    for &e in &edges {
        if used.contains(&e) { continue; }
        let start = bm.edge(e).unwrap().v1;
        if let Some(el) = walk(bm, start, &mut used) { out.push(el); }
    }
    out
}
/// Shortest path (BFS over tagged edges) from `v_src` to `v_dst` as one loop.
pub fn bm_mesh_edgeloops_find_path(bm: &BMesh, test_fn: &dyn Fn(&BMesh, EdgeId) -> bool, v_src: VertId, v_dst: VertId) -> Option<BMEdgeLoopStore> {
    let edges = tagged_edges(bm, test_fn);
    let adj = adjacency(bm, &edges);
    let mut prev: std::collections::HashMap<VertId, VertId> = std::collections::HashMap::new();
    let mut queue = std::collections::VecDeque::from([v_src]);
    prev.insert(v_src, v_src);
    while let Some(cur) = queue.pop_front() {
        if cur == v_dst { break; }
        if let Some(ns) = adj.get(&cur) {
            for &(_, nxt) in ns {
                if !prev.contains_key(&nxt) { prev.insert(nxt, cur); queue.push_back(nxt); }
            }
        }
    }
    if !prev.contains_key(&v_dst) { return None; }
    let mut path = vec![v_dst];
    let mut cur = v_dst;
    while cur != v_src { cur = prev[&cur]; path.push(cur); }
    path.reverse();
    Some(BMEdgeLoopStore::new(path, false))
}
pub fn bm_mesh_edgeloops_calc_center(bm: &BMesh, eloops: &mut [BMEdgeLoopStore]) {
    for el in eloops.iter_mut() { el.calc_center(bm); }
}
pub fn bm_mesh_edgeloops_calc_normal(bm: &BMesh, eloops: &mut [BMEdgeLoopStore]) {
    for el in eloops.iter_mut() { el.calc_normal(bm); }
}
pub fn bm_mesh_edgeloops_calc_normal_aligned(bm: &BMesh, eloops: &mut [BMEdgeLoopStore], no_align: [f32; 3]) {
    for el in eloops.iter_mut() { el.calc_normal_aligned(bm, no_align); }
}
/// Order loops: start from the furthest from the centroid, then greedily
/// nearest (optionally scaled by normal alignment).
pub fn bm_mesh_edgeloops_calc_order(eloops: &mut Vec<BMEdgeLoopStore>, use_normals: bool) {
    if eloops.len() <= 1 { return; }
    let mut cent = [0.0f32; 3]; let mut tot = 0usize;
    for el in eloops.iter() {
        if el.co.iter().all(|c| c.is_finite()) { cent = add3(cent, el.co); tot += 1; }
    }
    if tot > 0 { let s = 1.0 / tot as f32; cent = [cent[0]*s, cent[1]*s, cent[2]*s]; }
    let dist2 = |a: [f32;3], b: [f32;3]| { let d = sub3(a, b); dot3(d, d) };
    let mut rest: Vec<BMEdgeLoopStore> = std::mem::take(eloops);
    let first = rest.iter().enumerate().max_by(|(_, a), (_, b)| {
        dist2(cent, a.co).partial_cmp(&dist2(cent, b.co)).unwrap_or(std::cmp::Ordering::Equal)
    }).map(|(i, _)| i).unwrap_or(0);
    let mut ordered = vec![rest.remove(first)];
    while !rest.is_empty() {
        let (co, no) = { let last = ordered.last().unwrap(); (last.co, last.no) };
        let best = rest.iter().enumerate().min_by(|(_, a), (_, b)| {
            let score = |el: &BMEdgeLoopStore| {
                if use_normals {
                    let dir = normalize3(sub3(co, el.co));
                    len3(sub3(co, el.co)) * ((1.0 - dot3(dir, no).abs()) + (1.0 - dot3(dir, el.no).abs()))
                } else { dist2(co, el.co) }
            };
            score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal)
        }).map(|(i, _)| i).unwrap_or(0);
        ordered.push(rest.remove(best));
    }
    *eloops = ordered;
}

/// Grow `el` to `target_len` verts by inserting duplicates (or, with
/// `split`, new midpoint verts splitting the loop edges; split edges
/// are collected in `split_edges`).
pub fn bm_edgeloop_expand(bm: &mut BMesh, el: &mut BMEdgeLoopStore, target_len: usize, split: bool, split_edges: &mut Vec<EdgeId>) {
    if target_len <= el.verts.len() || el.verts.is_empty() { return; }
    let mut insert_at = |bm: &mut BMesh, el: &mut BMEdgeLoopStore, i: usize, split_edges: &mut Vec<EdgeId>| {
        let cur = el.verts[i];
        let nxt = el.next_vert(i).unwrap_or(cur);
        let new_v = if split && nxt != cur {
            let co = lerp3(bm.vert(cur).unwrap().co, bm.vert(nxt).unwrap().co, 0.5);
            let nv = bm.vert_create(co);
            if let Some(e) = bm.edge_exists(cur, nxt) {
                if let Some(ed) = bm.edge_mut(e) { ed.v1 = cur; ed.v2 = nv; }
                split_edges.push(bm.edge_create(nv, nxt));
            }
            nv
        } else { cur };
        el.verts.insert(i + 1, new_v);
    };
    // first double until more than half the target size
    while el.verts.len() * 2 < target_len {
        let n = el.verts.len();
        for i in (0..n).rev() { insert_at(bm, el, i, split_edges); }
    }
    // then insert the remainder evenly spread
    let mut i = 0usize;
    while el.verts.len() < target_len {
        let idx = i % el.verts.len();
        insert_at(bm, el, idx, split_edges);
        i += 2;
    }
    debug_assert_eq!(el.verts.len(), target_len);
}
#[cfg(test)]
mod tests {
    use super::*;
    fn two_quads() -> (BMesh, Vec<VertId>) {
        let mut bm = BMesh::new();
        let vs: Vec<VertId> = [[0.,0.,0.],[1.,0.,0.],[2.,0.,0.],[0.,1.,0.],[1.,1.,0.],[2.,1.,0.]]
            .iter().map(|&c| bm.vert_create(c)).collect();
        for idx in [[0,1,4,3],[1,2,5,4]] {
            let v: Vec<VertId> = idx.iter().map(|&i| vs[i]).collect();
            let es: Vec<EdgeId> = (0..4).map(|i| {
                let (a, b) = (v[i], v[(i + 1) % 4]);
                bm.edge_exists(a, b).unwrap_or_else(|| bm.edge_create(a, b))
            }).collect();
            bm.face_create(&v, &es).unwrap();
        }
        (bm, vs)
    }
    #[test] fn find_boundary_loop() {
        let (bm, _vs) = two_quads();
        let loops = bm_mesh_edgeloops_find(&bm, &|bm, e| bm.loops_of_edge(e).len() == 1, BMEdgeLoopFindParams::default());
        assert_eq!(loops.len(), 1);
        assert!(loops[0].is_closed());
        assert_eq!(loops[0].len(), 6);
    }
    #[test] fn find_path_and_expand() {
        let (mut bm, vs) = two_quads();
        let path = bm_mesh_edgeloops_find_path(&bm, &|_, _| true, vs[0], vs[2]).unwrap();
        assert_eq!(path.verts.first(), Some(&vs[0]));
        assert_eq!(path.verts.last(), Some(&vs[2]));
        let mut el = bm_edgeloop_from_verts(&[vs[0], vs[1], vs[2]], false);
        let mut split_edges = Vec::new();
        bm_edgeloop_expand(&mut bm, &mut el, 7, false, &mut split_edges);
        assert_eq!(el.len(), 7);
        let mut el2 = bm_edgeloop_from_verts(&[vs[3], vs[4]], false);
        bm_edgeloop_expand(&mut bm, &mut el2, 4, true, &mut split_edges);
        assert_eq!(el2.len(), 4);
        assert!(!split_edges.is_empty());
    }
    #[test] fn calc_order() {
        let mut loops: Vec<BMEdgeLoopStore> = [0.0f32, 10.0, 3.0].iter().map(|&x| {
            let mut el = BMEdgeLoopStore::new(vec![], true); el.co = [x, 0.0, 0.0]; el
        }).collect();
        bm_mesh_edgeloops_calc_order(&mut loops, false);
        // furthest from centroid first, then nearest-neighbour chain
        assert_eq!(loops[0].co[0], 10.0);
        assert_eq!(loops[1].co[0], 3.0);
        assert_eq!(loops[2].co[0], 0.0);
    }
}

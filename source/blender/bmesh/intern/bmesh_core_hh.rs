//! Rust port of `source/blender/bmesh/intern/bmesh_core.hh` (commit 7d892b4e).
//! Core create/kill/kernel API declarations with working implementations
//! over the local arena model. Omitted: multires (`mdisp`) flip data in
//! loop-reverse, face holes, CustomData copy-map plumbing (data blocks
//! are copied whole).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_core.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 488;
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMCreateFlag(pub u32);
impl BMCreateFlag {
    pub const NOP: Self = Self(0);
    pub const NO_DOUBLE: Self = Self(1 << 1);
    pub const SKIP_CD: Self = Self(1 << 2);
    pub fn contains(&self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl std::ops::BitOr for BMCreateFlag { type Output = Self; fn bitor(self, r: Self) -> Self { Self(self.0 | r.0) } }

pub fn bm_vert_create(bm: &mut BMesh, co: Option<[f32; 3]>, example: Option<VertId>, flag: BMCreateFlag) -> VertId {
    let co = co.unwrap_or_else(|| example.and_then(|v| bm.vert(v)).map(|v| v.co).unwrap_or([0.0; 3]));
    let id = bm.vert_create(co);
    if !flag.contains(BMCreateFlag::SKIP_CD) {
        if let Some(src) = example.and_then(|v| bm.vert(v)).cloned() {
            if let Some(dst) = bm.vert_mut(id) { dst.head.hflag = src.head.hflag; dst.head.data = src.head.data; dst.no = src.no; }
        }
    }
    id
}
pub fn bm_edge_create(bm: &mut BMesh, v1: VertId, v2: VertId, example: Option<EdgeId>, flag: BMCreateFlag) -> EdgeId {
    if flag.contains(BMCreateFlag::NO_DOUBLE) {
        if let Some(e) = bm.edge_exists(v1, v2) { return e; }
    }
    let id = bm.edge_create(v1, v2);
    if !flag.contains(BMCreateFlag::SKIP_CD) {
        if let Some(src) = example.and_then(|e| bm.edge(e)).cloned() {
            if let Some(dst) = bm.edge_mut(id) { dst.head.hflag = src.head.hflag; dst.head.data = src.head.data; }
        }
    }
    id
}
pub fn bm_face_create(bm: &mut BMesh, verts: &[VertId], edges: &[EdgeId], example: Option<FaceId>, flag: BMCreateFlag) -> Option<FaceId> {
    if flag.contains(BMCreateFlag::NO_DOUBLE) {
        for f in bm.face_ids() {
            let fv = bm.face_verts(f);
            if fv.len() == verts.len() && verts.iter().all(|v| fv.contains(v)) { return Some(f); }
        }
    }
    let f = bm.face_create(verts, edges)?;
    if !flag.contains(BMCreateFlag::SKIP_CD) {
        if let Some(src) = example.and_then(|e| bm.face(e)).cloned() {
            if let Some(dst) = bm.face_mut(f) { dst.head.hflag = src.head.hflag; dst.head.data = src.head.data; dst.mat_nr = src.mat_nr; }
        }
    }
    Some(f)
}
pub fn bm_face_create_verts(bm: &mut BMesh, verts: &[VertId], example: Option<FaceId>, flag: BMCreateFlag, create_edges: bool) -> Option<FaceId> {
    let mut edges = Vec::with_capacity(verts.len());
    for i in 0..verts.len() {
        let (a, b) = (verts[i], verts[(i + 1) % verts.len()]);
        match bm.edge_exists(a, b) {
            Some(e) => edges.push(e),
            None if create_edges => edges.push(bm.edge_create(a, b)),
            None => return None,
        }
    }
    bm_face_create(bm, verts, &edges, example, flag)
}
pub fn bm_face_kill(bm: &mut BMesh, f: FaceId) { bm.kill_face(f); }
pub fn bm_edge_kill(bm: &mut BMesh, e: EdgeId) { bm.kill_edge(e); }
pub fn bm_vert_kill(bm: &mut BMesh, v: VertId) { bm.kill_vert(v); }
pub fn bm_face_edges_kill(bm: &mut BMesh, f: FaceId) {
    for e in bm.face_edges(f) { if bm.edge(e).is_some() { bm.kill_edge(e); } }
}
pub fn bm_face_verts_kill(bm: &mut BMesh, f: FaceId) {
    for v in bm.face_verts(f) { if bm.vert(v).is_some() { bm.kill_vert(v); } }
}
/// Kill face, then edges/verts left without connected geometry.
pub fn bm_face_kill_loose(bm: &mut BMesh, f: FaceId) {
    let edges = bm.face_edges(f); let verts = bm.face_verts(f);
    bm.kill_face(f);
    for e in edges { if bm.edge(e).is_some() && bm.loops_of_edge(e).is_empty() { bm.kill_edge(e); } }
    for v in verts { if bm.vert(v).is_some() && bm.edges_of_vert(v).is_empty() { bm.kill_vert(v); } }
}
/// Copy a face; optionally duplicating its verts/edges first.
pub fn bm_face_copy(bm: &mut BMesh, f: FaceId, copy_verts: bool, copy_edges: bool) -> Option<FaceId> {
    let src_verts = bm.face_verts(f);
    let verts: Vec<VertId> = if copy_verts {
        src_verts.iter().map(|&v| { let co = bm.vert(v).unwrap().co; bm_vert_create(bm, Some(co), Some(v), BMCreateFlag::NOP) }).collect()
    } else { src_verts };
    let edges: Vec<EdgeId> = (0..verts.len()).map(|i| {
        let (a, b) = (verts[i], verts[(i + 1) % verts.len()]);
        if copy_edges { bm.edge_create(a, b) }
        else { bm.edge_exists(a, b).unwrap_or_else(|| bm.edge_create(a, b)) }
    }).collect();
    let nf = bm.face_create(&verts, &edges)?;
    // copy loop custom data positionally
    let (src_loops, dst_loops) = (bm.face_loops(f), bm.face_loops(nf));
    for (s, d) in src_loops.into_iter().zip(dst_loops) {
        let data = bm.loop_(s).map(|l| (l.head.hflag, l.head.data.clone()));
        if let (Some((hf, data)), Some(dl)) = (data, bm.loop_mut(d)) { dl.head.hflag = hf; dl.head.data = data; }
    }
    if let Some(src) = bm.face(f).cloned() {
        if let Some(dst) = bm.face_mut(nf) { dst.head.hflag = src.head.hflag; dst.head.data = src.head.data; dst.mat_nr = src.mat_nr; }
    }
    Some(nf)
}
pub fn bmesh_kernel_loop_reverse(bm: &mut BMesh, f: FaceId) {
    let loops = bm.face_loops(f);
    let n = loops.len();
    if n < 2 { return; }
    // Reverse cycle order; each loop keeps its vert, edge becomes the
    // edge joining it to the (new) next vert.
    let verts: Vec<VertId> = loops.iter().map(|&l| bm.loop_(l).unwrap().v).collect();
    let rev: Vec<VertId> = std::iter::once(verts[0]).chain(verts[1..].iter().rev().copied()).collect();
    for (i, &l) in loops.iter().enumerate() {
        let v = rev[i]; let nv = rev[(i + 1) % n];
        let e = bm.edge_exists(v, nv);
        if let Some(lp) = bm.loop_mut(l) {
            lp.v = v;
            if let Some(e) = e { lp.e = e; }
            lp.next = Some(loops[(i + 1) % n]);
            lp.prev = Some(loops[(i + n - 1) % n]);
        }
    }
    bm.rebuild_radial();
    bm.face_calc_normal(f);
}
pub fn bmesh_face_swap_data(bm: &mut BMesh, f_a: FaceId, f_b: FaceId) {
    if f_a == f_b { return; }
    let (la, lb) = (bm.face_loops(f_a), bm.face_loops(f_b));
    for &l in &la { if let Some(lp) = bm.loop_mut(l) { lp.f = f_b; } }
    for &l in &lb { if let Some(lp) = bm.loop_mut(l) { lp.f = f_a; } }
    let (ia, ib) = (f_a.idx(), f_b.idx());
    if ia < bm.faces.len() && ib < bm.faces.len() {
        let (mut a, mut b) = (bm.faces[ia].take(), bm.faces[ib].take());
        if let (Some(fa), Some(fb)) = (&mut a, &mut b) {
            std::mem::swap(&mut fa.l_first, &mut fb.l_first);
            std::mem::swap(&mut fa.len, &mut fb.len);
            std::mem::swap(&mut fa.no, &mut fb.no);
            std::mem::swap(&mut fa.mat_nr, &mut fb.mat_nr);
            std::mem::swap(&mut fa.head, &mut fb.head);
        }
        bm.faces[ia] = a; bm.faces[ib] = b;
    }
}

/// Kernel entry points declared here; full implementations live in the
/// `bmesh_core_cc` port. These wrappers cover the common cases.
pub fn bm_edge_splice(bm: &mut BMesh, e_dst: EdgeId, e_src: EdgeId) -> bool {
    if e_dst == e_src { return false; }
    let (Some(a), Some(b)) = (bm.edge(e_dst).cloned(), bm.edge(e_src).cloned()) else { return false };
    if !((a.v1 == b.v1 && a.v2 == b.v2) || (a.v1 == b.v2 && a.v2 == b.v1)) { return false; }
    for l in bm.loops_of_edge(e_src) { if let Some(lp) = bm.loop_mut(l) { lp.e = e_dst; } }
    bm.edges[e_src.idx()] = None;
    bm.rebuild_radial();
    true
}
pub fn bm_vert_splice(bm: &mut BMesh, v_dst: VertId, v_src: VertId) -> bool {
    if v_dst == v_src || bm.vert(v_dst).is_none() || bm.vert(v_src).is_none() { return false; }
    for e in bm.edges_of_vert(v_src) {
        if let Some(ed) = bm.edge_mut(e) {
            if ed.v1 == v_src { ed.v1 = v_dst; }
            if ed.v2 == v_src { ed.v2 = v_dst; }
        }
    }
    for l in bm.loops_of_vert(v_src) { if let Some(lp) = bm.loop_mut(l) { lp.v = v_dst; } }
    bm.verts[v_src.idx()] = None;
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn create_and_kill() {
        let mut bm = BMesh::new();
        let (vs, f) = bm.add_quad([[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]]);
        let e = bm.edge_exists(vs[0], vs[1]).unwrap();
        assert_eq!(bm_edge_create(&mut bm, vs[0], vs[1], None, BMCreateFlag::NO_DOUBLE), e);
        let f2 = bm_face_copy(&mut bm, f, false, false).unwrap();
        assert_eq!(bm.totface(), 2);
        bm_face_kill_loose(&mut bm, f2);
        assert_eq!(bm.totface(), 1);
        bmesh_kernel_loop_reverse(&mut bm, f);
        assert!(bm.face(f).unwrap().no[2] < 0.0);
        bm_vert_kill(&mut bm, vs[0]);
        assert_eq!(bm.totface(), 0);
    }
    #[test] fn splice() {
        let mut bm = BMesh::new();
        let a = bm.vert_create([0.,0.,0.]); let b = bm.vert_create([1.,0.,0.]); let c = bm.vert_create([1.,0.,0.]);
        let e1 = bm.edge_create(a, b); let e2 = bm.edge_create(a, c);
        assert!(bm_vert_splice(&mut bm, b, c));
        assert!(bm_edge_splice(&mut bm, e1, e2));
        assert_eq!(bm.totedge(), 1);
    }
}

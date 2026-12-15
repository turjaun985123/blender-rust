//! Rust port of `source/blender/bmesh/intern/bmesh_iterators.cc` (commit 7d892b4e).
//! Iterator begin/step implementations for all 13 types plus count/
//! bitmap/array helpers and the parallel entry point. Omitted: live
//! cycle walking under mutation (snapshot order is identical for
//! unmutated meshes) and mempool chunk threading (scoped threads).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_iterators.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 645;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BMIterType {
    VertsOfMesh = 1, EdgesOfMesh = 2, FacesOfMesh = 3,
    EdgesOfVert = 4, FacesOfVert = 5, LoopsOfVert = 6,
    VertsOfEdge = 7, FacesOfEdge = 8,
    VertsOfFace = 9, EdgesOfFace = 10, LoopsOfFace = 11,
    LoopsOfLoop = 12, LoopsOfEdge = 13,
}
pub const BM_ITYPE_MAX: usize = 14;
/// `bm_iter_itype_htype_map`: element htype yielded per iterator type.
pub const BM_ITER_ITYPE_HTYPE_MAP: [u8; BM_ITYPE_MAX] = [
    0, BM_VERT, BM_EDGE, BM_FACE, BM_EDGE, BM_FACE, BM_LOOP,
    BM_VERT, BM_FACE, BM_VERT, BM_EDGE, BM_LOOP, BM_LOOP, BM_LOOP,
];
impl BMIterType {
    pub fn from_u8(v: u8) -> Option<Self> {
        use BMIterType::*;
        Some(match v { 1 => VertsOfMesh, 2 => EdgesOfMesh, 3 => FacesOfMesh,
            4 => EdgesOfVert, 5 => FacesOfVert, 6 => LoopsOfVert, 7 => VertsOfEdge,
            8 => FacesOfEdge, 9 => VertsOfFace, 10 => EdgesOfFace, 11 => LoopsOfFace,
            12 => LoopsOfLoop, 13 => LoopsOfEdge, _ => return None })
    }
    pub fn htype(&self) -> u8 { BM_ITER_ITYPE_HTYPE_MAP[*self as usize] }
    pub fn is_mesh_iter(&self) -> bool { matches!(self, Self::VertsOfMesh | Self::EdgesOfMesh | Self::FacesOfMesh) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BMElem { Vert(VertId), Edge(EdgeId), Loop(LoopId), Face(FaceId) }
impl BMElem {
    pub fn htype(&self) -> u8 { match self { Self::Vert(_) => BM_VERT, Self::Edge(_) => BM_EDGE, Self::Loop(_) => BM_LOOP, Self::Face(_) => BM_FACE } }
    pub fn head<'a>(&self, bm: &'a BMesh) -> Option<&'a BMHeader> {
        match self { Self::Vert(v) => bm.vert(*v).map(|x| &x.head), Self::Edge(e) => bm.edge(*e).map(|x| &x.head),
            Self::Loop(l) => bm.loop_(*l).map(|x| &x.head), Self::Face(f) => bm.face(*f).map(|x| &x.head) }
    }
    pub fn oflags(&self, bm: &BMesh) -> Option<i16> {
        match self { Self::Vert(v) => bm.vert(*v).map(|x| x.oflags), Self::Edge(e) => bm.edge(*e).map(|x| x.oflags),
            Self::Face(f) => bm.face(*f).map(|x| x.oflags), Self::Loop(_) => None }
    }
}
/// Collect all elements an iterator would yield, in upstream order:
/// mesh order for mesh iters, disk order for vert iters, cycle order
/// for face iters, radial order for edge/loop iters.
pub fn bm_iter_collect(bm: &BMesh, itype: BMIterType, data: Option<BMElem>) -> Vec<BMElem> {
    use BMIterType::*;
    match (itype, data) {
        (VertsOfMesh, _) => bm.vert_ids().into_iter().map(BMElem::Vert).collect(),
        (EdgesOfMesh, _) => bm.edge_ids().into_iter().map(BMElem::Edge).collect(),
        (FacesOfMesh, _) => bm.face_ids().into_iter().map(BMElem::Face).collect(),
        (EdgesOfVert, Some(BMElem::Vert(v))) => bm.edges_of_vert(v).into_iter().map(BMElem::Edge).collect(),
        (FacesOfVert, Some(BMElem::Vert(v))) => bm.faces_of_vert(v).into_iter().map(BMElem::Face).collect(),
        (LoopsOfVert, Some(BMElem::Vert(v))) => bm.loops_of_vert(v).into_iter().map(BMElem::Loop).collect(),
        (VertsOfEdge, Some(BMElem::Edge(e))) => bm.edge(e).map(|ed| vec![BMElem::Vert(ed.v1), BMElem::Vert(ed.v2)]).unwrap_or_default(),
        (FacesOfEdge, Some(BMElem::Edge(e))) => bm.faces_of_edge(e).into_iter().map(BMElem::Face).collect(),
        (LoopsOfEdge, Some(BMElem::Edge(e))) => bm.loops_of_edge(e).into_iter().map(BMElem::Loop).collect(),
        (VertsOfFace, Some(BMElem::Face(f))) => bm.face_verts(f).into_iter().map(BMElem::Vert).collect(),
        (EdgesOfFace, Some(BMElem::Face(f))) => bm.face_edges(f).into_iter().map(BMElem::Edge).collect(),
        (LoopsOfFace, Some(BMElem::Face(f))) => bm.face_loops(f).into_iter().map(BMElem::Loop).collect(),
        (LoopsOfLoop, Some(BMElem::Loop(l))) => bm.loop_(l)
            .map(|lp| bm.loops_of_edge(lp.e).into_iter().map(BMElem::Loop).collect()).unwrap_or_default(),
        _ => Vec::new(),
    }
}
/// `BMIter` state: begin/step over a snapshot (upstream walks live
/// cycles; snapshot is the safe equivalent, same order).
#[derive(Clone, Debug)]
pub struct BMIter { pub itype: BMIterType, pub items: Vec<BMElem>, pub pos: usize, pub count: usize }
impl BMIter {
    pub fn new(bm: &BMesh, itype: BMIterType, data: Option<BMElem>) -> Self {
        let items = bm_iter_collect(bm, itype, data);
        let count = items.len();
        Self { itype, items, pos: 0, count }
    }
    pub fn step(&mut self) -> Option<BMElem> {
        let item = self.items.get(self.pos).copied();
        if item.is_some() { self.pos += 1; }
        item
    }
}
impl Iterator for BMIter {
    type Item = BMElem;
    fn next(&mut self) -> Option<BMElem> { self.step() }
}
pub fn bm_iter_at_index(bm: &BMesh, itype: BMIterType, data: Option<BMElem>, index: usize) -> Option<BMElem> {
    bm_iter_collect(bm, itype, data).get(index).copied()
}
pub fn bm_iter_as_array(bm: &BMesh, itype: BMIterType, data: Option<BMElem>, array: &mut [Option<BMElem>]) -> usize {
    let items = bm_iter_collect(bm, itype, data);
    let n = items.len().min(array.len());
    for i in 0..n { array[i] = Some(items[i]); }
    n
}
pub fn bm_iter_as_array_n(bm: &BMesh, itype: BMIterType, data: Option<BMElem>) -> Vec<BMElem> {
    bm_iter_collect(bm, itype, data)
}
pub fn bm_iter_mesh_count(itype: BMIterType, bm: &BMesh) -> usize {
    match itype { BMIterType::VertsOfMesh => bm.totvert(), BMIterType::EdgesOfMesh => bm.totedge(),
        BMIterType::FacesOfMesh => bm.totface(), _ => bm_iter_collect(bm, itype, None).len() }
}
pub fn bm_iter_mesh_count_flag(itype: BMIterType, bm: &BMesh, hflag: u8, value: bool) -> usize {
    bm_iter_collect(bm, itype, None).into_iter()
        .filter(|e| e.head(bm).map(|h| h.flag_test_bool(hflag) == value).unwrap_or(false)).count()
}
pub fn bm_iter_elem_count_flag(bm: &BMesh, itype: BMIterType, data: BMElem, hflag: u8, value: bool) -> usize {
    bm_iter_collect(bm, itype, Some(data)).into_iter()
        .filter(|e| e.head(bm).map(|h| h.flag_test_bool(hflag) == value).unwrap_or(false)).count()
}
pub fn bmo_iter_elem_count_flag(bm: &BMesh, itype: BMIterType, data: BMElem, oflag: i16, value: bool) -> usize {
    bm_iter_collect(bm, itype, Some(data)).into_iter()
        .filter(|e| e.oflags(bm).map(|f| (f & oflag != 0) == value).unwrap_or(false)).count()
}
/// Fill `bitmap` (one bit per mesh element of the iterator type, in
/// index order) from a filter; returns number set.
pub fn bm_iter_mesh_bitmap_from_filter(itype: BMIterType, bm: &BMesh, bitmap: &mut [u64], test_fn: &dyn Fn(&BMesh, BMElem) -> bool) -> usize {
    let items = bm_iter_collect(bm, itype, None);
    let mut count = 0;
    for (i, e) in items.into_iter().enumerate() {
        if test_fn(bm, e) {
            if i / 64 < bitmap.len() { bitmap[i / 64] |= 1u64 << (i % 64); }
            count += 1;
        }
    }
    count
}
/// Tessface variant: bitmap aligned to loops, testing each loop's face.
pub fn bm_iter_mesh_bitmap_from_filter_tessface(bm: &BMesh, bitmap: &mut [u64], test_fn: &dyn Fn(&BMesh, FaceId) -> bool) -> usize {
    let mut count = 0;
    for (i, l) in bm.loop_ids().into_iter().enumerate() {
        let f = bm.loop_(l).unwrap().f;
        if test_fn(bm, f) {
            if i / 64 < bitmap.len() { bitmap[i / 64] |= 1u64 << (i % 64); }
            count += 1;
        }
    }
    count
}
/// Operator slot element buffer iteration (`BMO_iter_as_array`).
pub fn bmo_iter_as_array(buffer: &[BMElem], restrictmask: u8, array: &mut [Option<BMElem>]) -> usize {
    let mut n = 0;
    for &e in buffer {
        if e.htype() & restrictmask != 0 && n < array.len() { array[n] = Some(e); n += 1; }
    }
    n
}

/// Per-type begin/step state machines, mirroring `bmiter__*_begin/step`.
#[derive(Clone, Debug)]
pub struct BMIterState { pub iter: BMIter }
impl BMIterState {
    pub fn begin(bm: &BMesh, itype: BMIterType, data: Option<BMElem>) -> Self {
        Self { iter: BMIter::new(bm, itype, data) }
    }
    pub fn step(&mut self) -> Option<BMElem> { self.iter.step() }
}
macro_rules! iter_state { ($name:ident, $itype:expr) => {
    pub fn $name(bm: &BMesh, data: Option<BMElem>) -> BMIterState { BMIterState::begin(bm, $itype, data) }
} }
iter_state!(bmiter_elem_of_mesh_begin, BMIterType::VertsOfMesh);
iter_state!(bmiter_edge_of_vert_begin, BMIterType::EdgesOfVert);
iter_state!(bmiter_face_of_vert_begin, BMIterType::FacesOfVert);
iter_state!(bmiter_loop_of_vert_begin, BMIterType::LoopsOfVert);
iter_state!(bmiter_loop_of_edge_begin, BMIterType::LoopsOfEdge);
iter_state!(bmiter_loop_of_loop_begin, BMIterType::LoopsOfLoop);
iter_state!(bmiter_face_of_edge_begin, BMIterType::FacesOfEdge);
iter_state!(bmiter_vert_of_edge_begin, BMIterType::VertsOfEdge);
iter_state!(bmiter_vert_of_face_begin, BMIterType::VertsOfFace);
iter_state!(bmiter_edge_of_face_begin, BMIterType::EdgesOfFace);
iter_state!(bmiter_loop_of_face_begin, BMIterType::LoopsOfFace);

/// `BM_iter_parallel`: apply `func` to every vert/edge/face, in
/// parallel chunks when the mesh is large (`BM_THREAD_LIMIT`).
pub fn bm_iter_parallel<F>(bm: &BMesh, itype: BMIterType, func: F)
where F: Fn(BMElem) + Sync {
    let items = bm_iter_collect(bm, itype, None);
    if items.len() < 10000 {
        for e in items { func(e); }
        return;
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let chunk = items.len().div_ceil(threads);
    std::thread::scope(|scope| {
        for part in items.chunks(chunk) {
            let func = &func;
            scope.spawn(move || { for &e in part { func(e); } });
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_iterators_on_quad() {
        let mut bm = BMesh::new();
        let (vs, f) = bm.add_quad([[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]]);
        let e = bm.edge_exists(vs[0], vs[1]).unwrap();
        let l = bm.face_loops(f)[0];
        let cases = [
            (BMIterType::VertsOfMesh, None, 4), (BMIterType::EdgesOfMesh, None, 4),
            (BMIterType::FacesOfMesh, None, 1),
            (BMIterType::EdgesOfVert, Some(BMElem::Vert(vs[0])), 2),
            (BMIterType::FacesOfVert, Some(BMElem::Vert(vs[0])), 1),
            (BMIterType::LoopsOfVert, Some(BMElem::Vert(vs[0])), 1),
            (BMIterType::VertsOfEdge, Some(BMElem::Edge(e)), 2),
            (BMIterType::FacesOfEdge, Some(BMElem::Edge(e)), 1),
            (BMIterType::VertsOfFace, Some(BMElem::Face(f)), 4),
            (BMIterType::EdgesOfFace, Some(BMElem::Face(f)), 4),
            (BMIterType::LoopsOfFace, Some(BMElem::Face(f)), 4),
            (BMIterType::LoopsOfLoop, Some(BMElem::Loop(l)), 1),
            (BMIterType::LoopsOfEdge, Some(BMElem::Edge(e)), 1),
        ];
        for (itype, data, expect) in cases {
            assert_eq!(bm_iter_collect(&bm, itype, data).len(), expect, "{itype:?}");
            assert_eq!(bm_iter_at_index(&bm, itype, data, 0).map(|x| x.htype()), Some(itype.htype()));
        }
        bm.vert_mut(vs[0]).unwrap().head.flag_enable(BM_ELEM_SELECT);
        assert_eq!(bm_iter_mesh_count_flag(BMIterType::VertsOfMesh, &bm, BM_ELEM_SELECT, true), 1);
        let mut bitmap = [0u64; 1];
        let n = bm_iter_mesh_bitmap_from_filter(BMIterType::VertsOfMesh, &bm, &mut bitmap,
            &|bm, e| e.head(bm).unwrap().flag_test_bool(BM_ELEM_SELECT));
        assert_eq!(n, 1);
        assert_eq!(bitmap[0], 1);
    }
}

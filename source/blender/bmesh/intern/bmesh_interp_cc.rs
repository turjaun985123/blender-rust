//! Rust port of `source/blender/bmesh/intern/bmesh_interp.cc` (commit 7d892b4e).
//! Interpolation implementations: data-block lerp, face/loop
//! projection interpolation, layer add/free/copy, UV pin layers,
//! loop-group merging. Omitted: multires mdisp grid resampling and
//! flip equations (approximated by face projection), attribute
//! type-specific interpolation rules beyond numeric lerp.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_interp.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1332;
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
pub enum AttrDomain { Point, Edge, Face, Corner }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Float, Float2, Float3, Int, Bool, Color }
/// CustomData type ids used locally (subset of `CD_*`).
pub mod cd_type {
    pub const PROP_FLOAT: i32 = 0;
    pub const PROP_FLOAT2: i32 = 3;
    pub const PROP_FLOAT3: i32 = 4;
    pub const PROP_INT32: i32 = 1;
    pub const PROP_BOOL: i32 = 2;
    pub const PROP_COLOR: i32 = 9;
    pub const MDISPS: i32 = 20;
}
fn domain_data_mut(bm: &mut BMesh, domain: AttrDomain) -> &mut CustomData {
    match domain { AttrDomain::Point => &mut bm.vdata, AttrDomain::Edge => &mut bm.edata,
        AttrDomain::Face => &mut bm.pdata, AttrDomain::Corner => &mut bm.ldata }
}
fn domain_data(bm: &BMesh, domain: AttrDomain) -> &CustomData {
    match domain { AttrDomain::Point => &bm.vdata, AttrDomain::Edge => &bm.edata,
        AttrDomain::Face => &bm.pdata, AttrDomain::Corner => &bm.ldata }
}
fn resize_elem_data(bm: &mut BMesh, domain: AttrDomain) {
    let size = domain_data(bm, domain).totsize;
    match domain {
        AttrDomain::Point => for v in bm.verts.iter_mut().flatten() { v.head.data.resize(size, 0.0); },
        AttrDomain::Edge => for e in bm.edges.iter_mut().flatten() { e.head.data.resize(size, 0.0); },
        AttrDomain::Face => for f in bm.faces.iter_mut().flatten() { f.head.data.resize(size, 0.0); },
        AttrDomain::Corner => for l in bm.loops.iter_mut().flatten() { l.head.data.resize(size, 0.0); },
    }
}
pub fn bm_data_layer_add(bm: &mut BMesh, domain: AttrDomain, type_id: i32) {
    domain_data_mut(bm, domain).add_layer(type_id, "");
    resize_elem_data(bm, domain);
}
pub fn bm_data_layer_add_named(bm: &mut BMesh, domain: AttrDomain, type_id: i32, name: &str) {
    domain_data_mut(bm, domain).add_layer(type_id, name);
    resize_elem_data(bm, domain);
}
pub fn bm_data_layer_ensure_named(bm: &mut BMesh, domain: AttrDomain, type_id: i32, name: &str) {
    if !domain_data(bm, domain).has_named(type_id, name) { bm_data_layer_add_named(bm, domain, type_id, name); }
}
pub fn bm_data_layer_has_named(bm: &BMesh, domain: AttrDomain, type_id: i32, name: &str) -> bool {
    domain_data(bm, domain).has_named(type_id, name)
}
fn remove_layer(bm: &mut BMesh, domain: AttrDomain, idx: usize) {
    let (offset, width) = { let l = &domain_data(bm, domain).layers[idx]; (l.offset as usize, l.width) };
    let splice = |data: &mut Vec<f32>| {
        if data.len() >= offset + width { data.drain(offset..offset + width); }
    };
    match domain {
        AttrDomain::Point => for v in bm.verts.iter_mut().flatten() { splice(&mut v.head.data); },
        AttrDomain::Edge => for e in bm.edges.iter_mut().flatten() { splice(&mut e.head.data); },
        AttrDomain::Face => for f in bm.faces.iter_mut().flatten() { splice(&mut f.head.data); },
        AttrDomain::Corner => for l in bm.loops.iter_mut().flatten() { splice(&mut l.head.data); },
    }
    let cd = domain_data_mut(bm, domain);
    cd.layers.remove(idx);
    let mut off = 0usize;
    for l in cd.layers.iter_mut() { l.offset = off as i32; off += l.width; }
    cd.totsize = off; cd.totlayer = cd.layers.len() as i32;
}
pub fn bm_data_layer_free(bm: &mut BMesh, domain: AttrDomain, type_id: i32) {
    while let Some(i) = domain_data(bm, domain).layers.iter().position(|l| l.type_id == type_id) {
        remove_layer(bm, domain, i);
    }
}
pub fn bm_data_layer_free_named(bm: &mut BMesh, domain: AttrDomain, name: &str) -> bool {
    match domain_data(bm, domain).layers.iter().position(|l| l.name == name) {
        Some(i) => { remove_layer(bm, domain, i); true }
        None => false,
    }
}
pub fn bm_data_layer_free_n(bm: &mut BMesh, domain: AttrDomain, type_id: i32, n: usize) {
    let idxs: Vec<usize> = domain_data(bm, domain).layers.iter().enumerate()
        .filter(|(_, l)| l.type_id == type_id).map(|(i, _)| i).collect();
    if let Some(&i) = idxs.get(n) { remove_layer(bm, domain, i); }
}
pub fn bm_data_layer_copy(bm: &mut BMesh, domain: AttrDomain, type_id: i32, src_n: usize, dst_n: usize) {
    let layers: Vec<(usize, usize)> = domain_data(bm, domain).layers.iter()
        .filter(|l| l.type_id == type_id).map(|l| (l.offset as usize, l.width)).collect();
    let (Some(&(so, w)), Some(&(do_, _))) = (layers.get(src_n), layers.get(dst_n)) else { return };
    let copy = |data: &mut Vec<f32>| {
        for k in 0..w {
            if so + k < data.len() && do_ + k < data.len() { data[do_ + k] = data[so + k]; }
        }
    };
    match domain {
        AttrDomain::Point => for v in bm.verts.iter_mut().flatten() { copy(&mut v.head.data); },
        AttrDomain::Edge => for e in bm.edges.iter_mut().flatten() { copy(&mut e.head.data); },
        AttrDomain::Face => for f in bm.faces.iter_mut().flatten() { copy(&mut f.head.data); },
        AttrDomain::Corner => for l in bm.loops.iter_mut().flatten() { copy(&mut l.head.data); },
    }
}
/// UV pin layers: a bool corner layer named `<uv>.pin`-style companion.
pub fn bm_uv_map_attr_pin_ensure_named(bm: &mut BMesh, uv_map_name: &str) {
    bm_data_layer_ensure_named(bm, AttrDomain::Corner, cd_type::PROP_BOOL, &format!("{uv_map_name}.pin"));
}
pub fn bm_uv_map_attr_pin_exists(bm: &BMesh, uv_map_name: &str) -> bool {
    bm_data_layer_has_named(bm, AttrDomain::Corner, cd_type::PROP_BOOL, &format!("{uv_map_name}.pin"))
}
pub fn bm_uv_map_attr_pin_ensure_for_all_layers(bm: &mut BMesh) {
    let names: Vec<String> = bm.ldata.layers.iter()
        .filter(|l| l.type_id == cd_type::PROP_FLOAT2).map(|l| l.name.clone()).collect();
    for name in names { bm_uv_map_attr_pin_ensure_named(bm, &name); }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BMDataLayerLookup { pub offset: i32, pub domain: AttrDomain, pub type_id: i32, pub name: String }
impl BMDataLayerLookup { pub fn found(&self) -> bool { self.offset != -1 } }
pub fn bm_data_layer_lookup(bm: &BMesh, name: &str) -> BMDataLayerLookup {
    for domain in [AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face, AttrDomain::Corner] {
        if let Some(l) = domain_data(bm, domain).layers.iter().find(|l| l.name == name) {
            return BMDataLayerLookup { offset: l.offset, domain, type_id: l.type_id, name: l.name.clone() };
        }
    }
    BMDataLayerLookup { offset: -1, domain: AttrDomain::Point, type_id: -1, name: name.to_string() }
}
pub fn bm_elem_float_data_get(data: &[f32], offset: i32) -> f32 {
    if offset < 0 { 0.0 } else { data.get(offset as usize).copied().unwrap_or(0.0) }
}
pub fn bm_elem_float_data_set(data: &mut Vec<f32>, offset: i32, val: f32) {
    if offset < 0 { return; }
    if (offset as usize) >= data.len() { data.resize(offset as usize + 1, 0.0); }
    data[offset as usize] = val;
}
// ---- interpolation of data blocks ----
fn interp_block(dst: &mut [f32], a: &[f32], b: &[f32], fac: f32) {
    for i in 0..dst.len() {
        let (x, y) = (a.get(i).copied().unwrap_or(0.0), b.get(i).copied().unwrap_or(0.0));
        dst[i] = x + (y - x) * fac;
    }
}
pub fn bm_data_interp_from_verts(bm: &mut BMesh, v_src_1: VertId, v_src_2: VertId, v_dst: VertId, fac: f32) {
    let (a, b) = (bm.vert(v_src_1).map(|v| v.head.data.clone()).unwrap_or_default(),
                  bm.vert(v_src_2).map(|v| v.head.data.clone()).unwrap_or_default());
    if let Some(d) = bm.vert_mut(v_dst) { let mut data = d.head.data.clone(); interp_block(&mut data, &a, &b, fac); d.head.data = data; }
}
pub fn bm_data_interp_from_edges(bm: &mut BMesh, e_src_1: EdgeId, e_src_2: EdgeId, e_dst: EdgeId, fac: f32) {
    let (a, b) = (bm.edge(e_src_1).map(|v| v.head.data.clone()).unwrap_or_default(),
                  bm.edge(e_src_2).map(|v| v.head.data.clone()).unwrap_or_default());
    if let Some(d) = bm.edge_mut(e_dst) { let mut data = d.head.data.clone(); interp_block(&mut data, &a, &b, fac); d.head.data = data; }
}
/// Interpolate loop data around edge `e` at new vert `v` between the two
/// source verts' loops.
pub fn bm_data_interp_face_vert_edge(bm: &mut BMesh, v_src_1: VertId, v_src_2: VertId, v: VertId, e: EdgeId, fac: f32) {
    let _ = (v_src_1, v_src_2);
    for l in bm.loops_of_edge(e) {
        if bm.loop_(l).map(|lp| lp.v) != Some(v) { continue; }
        let f = bm.loop_(l).unwrap().f;
        let fl = bm.face_loops(f);
        let pos = fl.iter().position(|&x| x == l).unwrap_or(0);
        let prev = fl[(pos + fl.len() - 1) % fl.len()];
        let next = fl[(pos + 1) % fl.len()];
        let (a, b) = (bm.loop_(prev).unwrap().head.data.clone(), bm.loop_(next).unwrap().head.data.clone());
        if let Some(d) = bm.loop_mut(l) { let mut data = d.head.data.clone(); interp_block(&mut data, &a, &b, fac); d.head.data = data; }
    }
}
pub fn bm_vert_interp_from_face(bm: &mut BMesh, v_dst: VertId, f_src: FaceId) {
    let vs = bm.face_verts(f_src);
    if vs.is_empty() { return; }
    let size = bm.vdata.totsize;
    let mut acc = vec![0.0f32; size];
    for v in &vs {
        if let Some(vt) = bm.vert(*v) {
            for i in 0..size { acc[i] += vt.head.data.get(i).copied().unwrap_or(0.0); }
        }
    }
    for x in acc.iter_mut() { *x /= vs.len() as f32; }
    if let Some(d) = bm.vert_mut(v_dst) { d.head.data = acc; }
}
/// Barycentric weights of point `p` projected on triangle (a,b,c).
fn barycentric(p: [f32;3], a: [f32;3], b: [f32;3], c: [f32;3]) -> [f32; 3] {
    let (v0, v1, v2) = (sub3(b, a), sub3(c, a), sub3(p, a));
    let (d00, d01, d11) = (dot3(v0, v0), dot3(v0, v1), dot3(v1, v1));
    let (d20, d21) = (dot3(v2, v0), dot3(v2, v1));
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-20 { return [1.0, 0.0, 0.0]; }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    [1.0 - v - w, v, w]
}
/// Interpolate loop data for `l_dst` from source face by projecting the
/// loop vert onto the source face's fan triangulation (closest triangle).
pub fn bm_loop_interp_from_face(bm: &mut BMesh, l_dst: LoopId, f_src: FaceId, do_vertex: bool, _do_multires: bool) {
    let Some(lp) = bm.loop_(l_dst).cloned() else { return };
    let p = bm.vert(lp.v).map(|v| v.co).unwrap_or([0.0; 3]);
    let src_loops = bm.face_loops(f_src);
    if src_loops.len() < 3 { return; }
    let co = |bm: &BMesh, l: LoopId| bm.vert(bm.loop_(l).unwrap().v).unwrap().co;
    let mut best: Option<([f32; 3], [LoopId; 3], f32)> = None;
    for i in 1..src_loops.len() - 1 {
        let tri = [src_loops[0], src_loops[i], src_loops[i + 1]];
        let w = barycentric(p, co(bm, tri[0]), co(bm, tri[1]), co(bm, tri[2]));
        // distance to plane point as score, penalise outside weights
        let q = add3(add3([co(bm, tri[0])[0]*w[0], co(bm, tri[0])[1]*w[0], co(bm, tri[0])[2]*w[0]],
                          [co(bm, tri[1])[0]*w[1], co(bm, tri[1])[1]*w[1], co(bm, tri[1])[2]*w[1]]),
                     [co(bm, tri[2])[0]*w[2], co(bm, tri[2])[1]*w[2], co(bm, tri[2])[2]*w[2]]);
        let outside: f32 = w.iter().map(|x| if *x < 0.0 { -x } else { 0.0 }).sum();
        let score = len3(sub3(p, q)) + outside;
        if best.as_ref().map(|(_, _, s)| score < *s).unwrap_or(true) { best = Some((w, tri, score)); }
    }
    let Some((w, tri, _)) = best else { return };
    let size = bm.ldata.totsize;
    let mut acc = vec![0.0f32; size];
    for (k, &sl) in tri.iter().enumerate() {
        let data = bm.loop_(sl).unwrap().head.data.clone();
        for i in 0..size { acc[i] += data.get(i).copied().unwrap_or(0.0) * w[k]; }
    }
    if let Some(d) = bm.loop_mut(l_dst) { d.head.data = acc; }
    if do_vertex { bm_vert_interp_from_face(bm, lp.v, f_src); }
}
pub fn bm_face_interp_from_face(bm: &mut BMesh, f_dst: FaceId, f_src: FaceId, do_vertex: bool) {
    for l in bm.face_loops(f_dst) { bm_loop_interp_from_face(bm, l, f_src, do_vertex, true); }
}
pub fn bm_loop_interp_multires(bm: &mut BMesh, l_dst: LoopId, f_src: FaceId) {
    bm_loop_interp_from_face(bm, l_dst, f_src, false, true);
}
pub fn bm_face_interp_multires(bm: &mut BMesh, f_dst: FaceId, f_src: FaceId) {
    for l in bm.face_loops(f_dst) { bm_loop_interp_multires(bm, l, f_src); }
}
/// Smooth loop data across face boundaries (multires bounds smoothing,
/// approximated as neighbour averaging on shared edges).
pub fn bm_face_multires_bounds_smooth(bm: &mut BMesh, f: FaceId) {
    let updates: Vec<(LoopId, Vec<f32>)> = bm.face_loops(f).into_iter().map(|l| {
        let (e, v) = { let lp = bm.loop_(l).unwrap(); (lp.e, lp.v) };
        let others: Vec<LoopId> = bm.loops_of_edge(e).into_iter()
            .filter(|&ol| ol != l && bm.loop_(ol).map(|x| x.v == v).unwrap_or(false)).collect();
        let mut data = bm.loop_(l).unwrap().head.data.clone();
        if !others.is_empty() {
            for i in 0..data.len() {
                let avg: f32 = others.iter().map(|&ol| bm.loop_(ol).unwrap().head.data.get(i).copied().unwrap_or(0.0)).sum::<f32>() / others.len() as f32;
                data[i] = (data[i] + avg) * 0.5;
            }
        }
        (l, data)
    }).collect();
    for (l, data) in updates { if let Some(d) = bm.loop_mut(l) { d.head.data = data; } }
}
/// Groups of loops around a vert connected through shared edges (fans),
/// with per-loop weights — `BM_vert_loop_groups_data_layer_create`.
pub fn bm_vert_loop_groups_create(bm: &BMesh, v: VertId, loop_weights: Option<&[f32]>) -> Vec<Vec<(LoopId, f32)>> {
    let loops = bm.loops_of_vert(v);
    let weight = |l: LoopId| loop_weights.and_then(|w| loops.iter().position(|&x| x == l).and_then(|i| w.get(i).copied())).unwrap_or(1.0);
    let mut groups: Vec<Vec<(LoopId, f32)>> = Vec::new();
    for &l in &loops {
        let f = bm.loop_(l).unwrap().f;
        let mut placed = false;
        for g in groups.iter_mut() {
            let shares = g.iter().any(|&(ol, _)| {
                let of = bm.loop_(ol).unwrap().f;
                bm.face_edges(f).iter().any(|e| bm.face_edges(of).contains(e))
            });
            if shares { g.push((l, weight(l))); placed = true; break; }
        }
        if !placed { groups.push(vec![(l, weight(l))]); }
    }
    groups
}
/// Merge each fan's loop data at layer `layer_offset` (weighted average).
pub fn bm_vert_loop_groups_merge_weights(bm: &mut BMesh, groups: &[Vec<(LoopId, f32)>], layer_offset: usize, width: usize) {
    for g in groups {
        let total: f32 = g.iter().map(|(_, w)| *w).sum();
        if total == 0.0 { continue; }
        let mut acc = vec![0.0f32; width];
        for &(l, w) in g {
            let data = bm.loop_(l).map(|lp| lp.head.data.clone()).unwrap_or_default();
            for k in 0..width { acc[k] += data.get(layer_offset + k).copied().unwrap_or(0.0) * w; }
        }
        for x in acc.iter_mut() { *x /= total; }
        for &(l, _) in g {
            if let Some(d) = bm.loop_mut(l) {
                for k in 0..width {
                    if layer_offset + k < d.head.data.len() { d.head.data[layer_offset + k] = acc[k]; }
                }
            }
        }
    }
}
pub fn bm_vert_loop_groups_merge(bm: &mut BMesh, groups: &[Vec<(LoopId, f32)>], layer_offset: usize, width: usize) {
    bm_vert_loop_groups_merge_weights(bm, groups, layer_offset, width);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn face_interp_projects_uv() {
        let mut bm = BMesh::new();
        bm_data_layer_add_named(&mut bm, AttrDomain::Corner, cd_type::PROP_FLOAT2, "UVMap");
        let (_vs, f) = bm.add_quad([[0.,0.,0.],[2.,0.,0.],[2.,2.,0.],[0.,2.,0.]]);
        // source UVs = co/2
        for l in bm.face_loops(f) {
            let co = bm.vert(bm.loop_(l).unwrap().v).unwrap().co;
            bm.loop_mut(l).unwrap().head.data = vec![co[0] / 2.0, co[1] / 2.0];
        }
        // destination: smaller quad inside, no UVs set
        let (_vs2, f2) = bm.add_quad([[0.5,0.5,0.],[1.5,0.5,0.],[1.5,1.5,0.],[0.5,1.5,0.]]);
        bm_face_interp_from_face(&mut bm, f2, f, false);
        let l0 = bm.face_loops(f2)[0];
        let uv = &bm.loop_(l0).unwrap().head.data;
        assert!((uv[0] - 0.25).abs() < 1e-5 && (uv[1] - 0.25).abs() < 1e-5, "uv={uv:?}");
    }
    #[test] fn layer_copy_and_free_n() {
        let mut bm = BMesh::new();
        let (vs, _f) = bm.add_quad([[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]]);
        bm_data_layer_add_named(&mut bm, AttrDomain::Point, cd_type::PROP_FLOAT, "a");
        bm_data_layer_add_named(&mut bm, AttrDomain::Point, cd_type::PROP_FLOAT, "b");
        bm.vert_mut(vs[0]).unwrap().head.data[0] = 3.0;
        bm_data_layer_copy(&mut bm, AttrDomain::Point, cd_type::PROP_FLOAT, 0, 1);
        assert_eq!(bm.vert(vs[0]).unwrap().head.data[1], 3.0);
        bm_data_layer_free_n(&mut bm, AttrDomain::Point, cd_type::PROP_FLOAT, 0);
        assert!(!bm_data_layer_has_named(&bm, AttrDomain::Point, cd_type::PROP_FLOAT, "a"));
        assert_eq!(bm.vert(vs[0]).unwrap().head.data[0], 3.0);
    }
    #[test] fn loop_groups_merge() {
        let mut bm = BMesh::new();
        bm_data_layer_add_named(&mut bm, AttrDomain::Corner, cd_type::PROP_FLOAT2, "UVMap");
        let (vs, f) = bm.add_quad([[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]]);
        for (i, l) in bm.face_loops(f).into_iter().enumerate() {
            bm.loop_mut(l).unwrap().head.data = vec![i as f32, 0.0];
        }
        let groups = bm_vert_loop_groups_create(&bm, vs[0], None);
        assert_eq!(groups.len(), 1);
        bm_vert_loop_groups_merge(&mut bm, &groups, 0, 2);
    }
}

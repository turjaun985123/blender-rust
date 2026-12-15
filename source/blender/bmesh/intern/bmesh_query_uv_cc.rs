//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_query_uv.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! UV queries over face loops. Loop custom data is a byte block per loop,
//! addressed by byte offset exactly as upstream (`cd_loop_uv_offset`);
//! the mesh carries the loop-layer table needed to resolve UV map offsets
//! and pin layers. Also implements the three functions declared in
//! `bmesh_query_uv.hh` but defined nowhere upstream at this commit
//! (edge length x2, share-edge-with-limit), with the obvious semantics.
//!
//! Omissions (written-partial): only float2/bool loop layers are modeled;
//! other custom-data types and layer name truncation rules are not.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_query_uv.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 210;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

/// Loop custom-data layer kinds this file resolves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdType {
    Float2,
    Bool,
}

#[derive(Clone, Debug)]
pub struct CdLayer {
    pub name: String,
    pub ty: CdType,
    /// Byte offset into each loop's data block.
    pub offset: i32,
}

/// UV map + pin offsets (`BMUVOffsets`); -1 means absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmUvOffsets {
    pub uv: i32,
    pub pin: i32,
}
pub const BM_UV_OFFSETS_NONE: BmUvOffsets = BmUvOffsets { uv: -1, pin: -1 };

/// Pin layer name for a UV map (`BKE_uv_map_pin_name_get`): the `pn`
/// prefix sits between two dots at the start of the layer name.
pub fn uv_map_pin_name(uv_map_name: &str) -> String {
    format!(".pn.{uv_map_name}")
}

#[derive(Clone, Debug)]
pub struct Vert {
    pub co: [f32; 3],
    pub edge: Option<EdgeId>,
    pub alive: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskLink {
    pub next: Option<EdgeId>,
    pub prev: Option<EdgeId>,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub v1: VertId,
    pub v2: VertId,
    pub loop_: Option<LoopId>,
    pub disk: [DiskLink; 2],
    pub alive: bool,
}
#[derive(Clone, Debug)]
pub struct Loop {
    pub v: VertId,
    pub e: Option<EdgeId>,
    pub f: FaceId,
    pub next: LoopId,
    pub prev: LoopId,
    pub radial_next: Option<LoopId>,
    pub radial_prev: Option<LoopId>,
    /// Custom-data block; UV float2 lives at the layer offset.
    pub data: Vec<u8>,
    pub alive: bool,
}
#[derive(Clone, Debug)]
pub struct Face {
    pub loop_first: Option<LoopId>,
    pub len: usize,
    pub no: [f32; 3],
    pub alive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub loops: Vec<Loop>,
    pub faces: Vec<Face>,
    /// Loop custom-data layers (`bm->ldata` subset).
    pub ldata_layers: Vec<CdLayer>,
    /// Active float2 layer index into `ldata_layers`, -1 for none.
    pub ldata_active_float2: i32,
}

impl Mesh {
    pub fn new() -> Self {
        Self { ldata_active_float2: -1, ..Self::default() }
    }
    pub fn add_vert(&mut self, co: [f32; 3]) -> VertId {
        self.verts.push(Vert { co, edge: None, alive: true });
        self.verts.len() - 1
    }
    fn disk_slot(&self, e: EdgeId, v: VertId) -> usize {
        usize::from(self.edges[e].v2 == v)
    }
    fn disk_append(&mut self, e: EdgeId, v: VertId) {
        let slot = self.disk_slot(e, v);
        match self.verts[v].edge {
            None => {
                self.verts[v].edge = Some(e);
                self.edges[e].disk[slot] = DiskLink { next: Some(e), prev: Some(e) };
            }
            Some(head) => {
                let hs = self.disk_slot(head, v);
                let prev = self.edges[head].disk[hs].prev;
                self.edges[e].disk[slot] = DiskLink { next: Some(head), prev };
                self.edges[head].disk[hs].prev = Some(e);
                if let Some(p) = prev {
                    let ps = self.disk_slot(p, v);
                    self.edges[p].disk[ps].next = Some(e);
                }
            }
        }
    }
    fn disk_next(&self, e: EdgeId, v: VertId) -> EdgeId {
        self.edges[e].disk[self.disk_slot(e, v)].next.expect("disk cycle")
    }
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
    pub fn add_edge(&mut self, v1: VertId, v2: VertId) -> EdgeId {
        self.edges.push(Edge { v1, v2, loop_: None, disk: [DiskLink::default(); 2], alive: true });
        let e = self.edges.len() - 1;
        self.disk_append(e, v1);
        self.disk_append(e, v2);
        e
    }
    pub fn edge_exists(&self, a: VertId, b: VertId) -> Option<EdgeId> {
        self.disk_edges(a).into_iter().find(|&e| {
            (self.edges[e].v1 == a && self.edges[e].v2 == b)
                || (self.edges[e].v1 == b && self.edges[e].v2 == a)
        })
    }
    fn radial_append(&mut self, e: EdgeId, l: LoopId) {
        match self.edges[e].loop_ {
            None => {
                self.edges[e].loop_ = Some(l);
                self.loops[l].radial_next = Some(l);
                self.loops[l].radial_prev = Some(l);
            }
            Some(head) => {
                let next = self.loops[head].radial_next.expect("radial cycle");
                self.loops[l].radial_prev = Some(head);
                self.loops[l].radial_next = Some(next);
                self.loops[next].radial_prev = Some(l);
                self.loops[head].radial_next = Some(l);
                self.edges[e].loop_ = Some(l);
            }
        }
        self.loops[l].e = Some(e);
    }
    pub fn add_face(&mut self, verts: &[VertId]) -> FaceId {
        let n = verts.len();
        assert!(n >= 3);
        self.faces.push(Face { loop_first: None, len: n, no: [0.0, 0.0, 1.0], alive: true });
        let f = self.faces.len() - 1;
        let base = self.loops.len();
        for i in 0..n {
            self.loops.push(Loop {
                v: verts[i], e: None, f,
                next: base + (i + 1) % n, prev: base + (i + n - 1) % n,
                radial_next: None, radial_prev: None, data: Vec::new(), alive: true,
            });
        }
        self.faces[f].loop_first = Some(base);
        for i in 0..n {
            let (a, b) = (verts[i], verts[(i + 1) % n]);
            let e = self.edge_exists(a, b).unwrap_or_else(|| self.add_edge(a, b));
            self.radial_append(e, base + i);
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
    /// Read the UV float2 at `offset` in a loop's data block.
    pub fn loop_uv(&self, l: LoopId, offset: i32) -> [f32; 2] {
        debug_assert!(offset >= 0);
        let data = &self.loops[l].data;
        let at = |i: usize| {
            let start = offset as usize + i * 4;
            f32::from_le_bytes(data[start..start + 4].try_into().unwrap())
        };
        [at(0), at(1)]
    }
    /// Write a UV float2, growing the data block as needed.
    pub fn set_loop_uv(&mut self, l: LoopId, offset: i32, uv: [f32; 2]) {
        let end = offset as usize + 8;
        if self.loops[l].data.len() < end {
            self.loops[l].data.resize(end, 0);
        }
        for i in 0..2 {
            let start = offset as usize + i * 4;
            self.loops[l].data[start..start + 4].copy_from_slice(&uv[i].to_le_bytes());
        }
    }
    fn face_uvs(&self, f: FaceId, offset: i32) -> Vec<[f32; 2]> {
        self.face_loops(f).iter().map(|&l| self.loop_uv(l, offset)).collect()
    }
    fn layer_index_n(&self, ty: CdType, n: i32) -> Option<usize> {
        if n < 0 {
            return None;
        }
        self.ldata_layers
            .iter()
            .enumerate()
            .filter(|(_, layer)| layer.ty == ty)
            .nth(n as usize)
            .map(|(i, _)| i)
    }
    fn offset_named(&self, ty: CdType, name: &str) -> i32 {
        self.ldata_layers
            .iter()
            .find(|layer| layer.ty == ty && layer.name == name)
            .map_or(-1, |layer| layer.offset)
    }

    /// `BM_uv_map_offsets_from_layer`: `layer` counts float2 layers only.
    pub fn bm_uv_map_offsets_from_layer(&self, layer: i32) -> BmUvOffsets {
        let Some(index) = self.layer_index_n(CdType::Float2, layer) else {
            return BM_UV_OFFSETS_NONE;
        };
        let name = self.ldata_layers[index].name.clone();
        BmUvOffsets {
            uv: self.ldata_layers[index].offset,
            pin: self.offset_named(CdType::Bool, &uv_map_pin_name(&name)),
        }
    }
    /// `BM_uv_map_offsets_get`: active UV map.
    pub fn bm_uv_map_offsets_get(&self) -> BmUvOffsets {
        // Active layer is stored as an absolute layer index upstream;
        // convert to the float2-relative index the from_layer form takes.
        if self.ldata_active_float2 < 0 {
            return BM_UV_OFFSETS_NONE;
        }
        let active = self.ldata_active_float2 as usize;
        let relative = self.ldata_layers[..=active]
            .iter()
            .filter(|layer| layer.ty == CdType::Float2)
            .count() as i32
            - 1;
        self.bm_uv_map_offsets_from_layer(relative)
    }

    /// `BM_loop_uv_calc_edge_length_squared` (declared, not defined upstream).
    pub fn bm_loop_uv_calc_edge_length_squared(&self, l: LoopId, offset: i32) -> f32 {
        let a = self.loop_uv(l, offset);
        let b = self.loop_uv(self.loops[l].next, offset);
        (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)
    }
    /// `BM_loop_uv_calc_edge_length` (declared, not defined upstream).
    pub fn bm_loop_uv_calc_edge_length(&self, l: LoopId, offset: i32) -> f32 {
        self.bm_loop_uv_calc_edge_length_squared(l, offset).sqrt()
    }

    /// `BM_face_uv_calc_center_median_weighted`.
    pub fn bm_face_uv_calc_center_median_weighted(
        &self,
        f: FaceId,
        aspect: [f32; 2],
        offset: i32,
    ) -> [f32; 2] {
        let uvs: Vec<[f32; 2]> = self
            .face_uvs(f, offset)
            .iter()
            .map(|uv| uv_aspect(*uv, aspect))
            .collect();
        let n = uvs.len();
        let dist = |a: [f32; 2], b: [f32; 2]| ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let mut center = [0.0; 2];
        let mut totw = 0.0f32;
        let mut w_prev = dist(uvs[n - 1], uvs[0]);
        for i in 0..n {
            let w_curr = dist(uvs[i], uvs[(i + 1) % n]);
            let w = w_curr + w_prev;
            center[0] += uvs[i][0] * w;
            center[1] += uvs[i][1] * w;
            totw += w;
            w_prev = w_curr;
        }
        if totw != 0.0 {
            center = [center[0] / totw, center[1] / totw];
        }
        [center[0] / aspect[0], center[1] / aspect[1]]
    }
    /// `BM_face_uv_calc_center_median`.
    pub fn bm_face_uv_calc_center_median(&self, f: FaceId, offset: i32) -> [f32; 2] {
        let uvs = self.face_uvs(f, offset);
        let sum = uvs.iter().fold([0.0; 2], |acc, uv| [acc[0] + uv[0], acc[1] + uv[1]]);
        [sum[0] / uvs.len() as f32, sum[1] / uvs.len() as f32]
    }
    /// `BM_face_uv_calc_cross`: signed doubled area; sign is the winding.
    pub fn bm_face_uv_calc_cross(&self, f: FaceId, offset: i32) -> f32 {
        let uvs = self.face_uvs(f, offset);
        (0..uvs.len())
            .map(|i| {
                let (a, b) = (uvs[i], uvs[(i + 1) % uvs.len()]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum()
    }
    /// `BM_face_uv_minmax`: grow initialized min/max.
    pub fn bm_face_uv_minmax(&self, f: FaceId, min: &mut [f32; 2], max: &mut [f32; 2], offset: i32) {
        for uv in self.face_uvs(f, offset) {
            for i in 0..2 {
                min[i] = min[i].min(uv[i]);
                max[i] = max[i].max(uv[i]);
            }
        }
    }
    /// `BM_loop_uv_share_edge_check_with_limit` (declared, not defined
    /// upstream): shared-edge UVs equal within per-component `limit`.
    pub fn bm_loop_uv_share_edge_check_with_limit(
        &self,
        l_a: LoopId,
        l_b: LoopId,
        limit: [f32; 2],
        offset: i32,
    ) -> bool {
        debug_assert_eq!(self.loops[l_a].e, self.loops[l_b].e);
        let (a_curr, a_next) = (self.loop_uv(l_a, offset), self.loop_uv(self.loops[l_a].next, offset));
        let (mut b_curr, mut b_next) =
            (self.loop_uv(l_b, offset), self.loop_uv(self.loops[l_b].next, offset));
        if self.loops[l_a].v != self.loops[l_b].v {
            std::mem::swap(&mut b_curr, &mut b_next);
        }
        let close = |a: [f32; 2], b: [f32; 2]| {
            (a[0] - b[0]).abs() <= limit[0] && (a[1] - b[1]).abs() <= limit[1]
        };
        close(a_curr, b_curr) && close(a_next, b_next)
    }
    /// `BM_loop_uv_share_edge_check`.
    pub fn bm_loop_uv_share_edge_check(&self, l_a: LoopId, l_b: LoopId, offset: i32) -> bool {
        self.bm_loop_uv_share_edge_check_with_limit(l_a, l_b, [0.0, 0.0], offset)
    }
    /// `BM_loop_uv_share_vert_check`.
    pub fn bm_loop_uv_share_vert_check(&self, l_a: LoopId, l_b: LoopId, offset: i32) -> bool {
        debug_assert_eq!(self.loops[l_a].v, self.loops[l_b].v);
        self.loop_uv(l_a, offset) == self.loop_uv(l_b, offset)
    }
    /// `BM_edge_uv_share_vert_check`: UVs match at both ends of `e`.
    pub fn bm_edge_uv_share_vert_check(
        &self,
        e: EdgeId,
        l_a: LoopId,
        l_b: LoopId,
        offset: i32,
    ) -> bool {
        debug_assert_eq!(self.loops[l_a].v, self.loops[l_b].v);
        if !self.bm_loop_uv_share_vert_check(l_a, l_b, offset) {
            return false;
        }
        let other_a = self.loop_other_vert_loop_by_edge(l_a, e);
        let other_b = self.loop_other_vert_loop_by_edge(l_b, e);
        self.loop_uv(other_a, offset) == self.loop_uv(other_b, offset)
    }
    fn loop_other_vert_loop_by_edge(&self, l: LoopId, e: EdgeId) -> LoopId {
        if self.loops[l].e == Some(e) {
            self.loops[l].next
        } else {
            debug_assert_eq!(self.loops[self.loops[l].prev].e, Some(e));
            self.loops[l].prev
        }
    }
    /// `BM_face_uv_point_inside_test`.
    pub fn bm_face_uv_point_inside_test(&self, f: FaceId, co: [f32; 2], offset: i32) -> bool {
        let uvs = self.face_uvs(f, offset);
        let mut inside = false;
        for i in 0..uvs.len() {
            let (a, b) = (uvs[i], uvs[(i + 1) % uvs.len()]);
            if (a[1] > co[1]) != (b[1] > co[1]) {
                let x = a[0] + (co[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if co[0] < x {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

/// `uv_aspect`: scale a UV by the aspect ratio.
fn uv_aspect(uv: [f32; 2], aspect: [f32; 2]) -> [f32; 2] {
    [uv[0] * aspect[0], uv[1] * aspect[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two quads sharing edge 1-2, UVs on offset 0 forming a unit square
    /// per face, continuous across the shared edge.
    fn two_quads_uv() -> (Mesh, FaceId, FaceId) {
        let mut mesh = Mesh::new();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0],
                   [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f1 = mesh.add_face(&[0, 1, 2, 3]);
        let f2 = mesh.add_face(&[1, 4, 5, 2]);
        let uv_of = |v: VertId| match v {
            0 => [0.0, 0.0],
            1 => [0.5, 0.0],
            2 => [0.5, 1.0],
            3 => [0.0, 1.0],
            4 => [1.0, 0.0],
            _ => [1.0, 1.0],
        };
        for f in [f1, f2] {
            for l in mesh.face_loops(f) {
                let uv = uv_of(mesh.loops[l].v);
                mesh.set_loop_uv(l, 0, uv);
            }
        }
        mesh.ldata_layers = vec![
            CdLayer { name: "UVMap".into(), ty: CdType::Float2, offset: 0 },
            CdLayer { name: uv_map_pin_name("UVMap"), ty: CdType::Bool, offset: 8 },
            CdLayer { name: "Second".into(), ty: CdType::Float2, offset: 12 },
        ];
        mesh.ldata_active_float2 = 0;
        (mesh, f1, f2)
    }

    #[test]
    fn offsets_from_layer_and_active() {
        let (mesh, _, _) = two_quads_uv();
        assert_eq!(mesh.bm_uv_map_offsets_from_layer(0), BmUvOffsets { uv: 0, pin: 8 });
        assert_eq!(mesh.bm_uv_map_offsets_from_layer(1), BmUvOffsets { uv: 12, pin: -1 });
        assert_eq!(mesh.bm_uv_map_offsets_from_layer(2), BM_UV_OFFSETS_NONE);
        assert_eq!(mesh.bm_uv_map_offsets_get(), BmUvOffsets { uv: 0, pin: 8 });
    }

    #[test]
    fn centers_cross_minmax() {
        let (mesh, f1, _) = two_quads_uv();
        assert_eq!(mesh.bm_face_uv_calc_center_median(f1, 0), [0.25, 0.5]);
        let weighted = mesh.bm_face_uv_calc_center_median_weighted(f1, [1.0, 1.0], 0);
        assert!((weighted[0] - 0.25).abs() < 1e-6 && (weighted[1] - 0.5).abs() < 1e-6);
        // Aspect cancels for a symmetric rectangle.
        let weighted = mesh.bm_face_uv_calc_center_median_weighted(f1, [2.0, 1.0], 0);
        assert!((weighted[0] - 0.25).abs() < 1e-6);
        assert!(mesh.bm_face_uv_calc_cross(f1, 0) > 0.0);
        let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
        mesh.bm_face_uv_minmax(f1, &mut min, &mut max, 0);
        assert_eq!((min, max), ([0.0, 0.0], [0.5, 1.0]));
    }

    #[test]
    fn share_checks_across_shared_edge() {
        let (mut mesh, f1, f2) = two_quads_uv();
        let e = mesh.edge_exists(1, 2).unwrap();
        let l_a = mesh.face_loops(f1).into_iter().find(|&l| mesh.loops[l].v == 1).unwrap();
        let l_b = mesh.face_loops(f2).into_iter().find(|&l| mesh.loops[l].v == 2).unwrap();
        assert!(mesh.bm_loop_uv_share_edge_check(l_a, l_b, 0));
        assert!(mesh.bm_edge_uv_share_vert_check(e, l_a, mesh.face_loops(f2)[0], 0));
        // Break continuity on one side.
        mesh.set_loop_uv(l_b, 0, [0.9, 1.0]);
        assert!(!mesh.bm_loop_uv_share_edge_check(l_a, l_b, 0));
        assert!(mesh.bm_loop_uv_share_edge_check_with_limit(l_a, l_b, [0.5, 0.0], 0));
    }

    #[test]
    fn point_inside_and_edge_length() {
        let (mesh, f1, _) = two_quads_uv();
        assert!(mesh.bm_face_uv_point_inside_test(f1, [0.25, 0.5], 0));
        assert!(!mesh.bm_face_uv_point_inside_test(f1, [0.75, 0.5], 0));
        let l = mesh.face_loops(f1)[0];
        assert!((mesh.bm_loop_uv_calc_edge_length(l, 0) - 0.5).abs() < 1e-6);
        assert!((mesh.bm_loop_uv_calc_edge_length_squared(l, 0) - 0.25).abs() < 1e-6);
    }
}

//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_mesh.cc` (commit 7d892b4e).
//! Self-contained: mesh payload and attribute domains are modelled locally.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_mesh.cc";
pub const ORIGINAL_LINES: u32 = 197;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryOwnershipType { #[default] Owned, ReadOnly }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance, Layer }
/// Minimal mesh payload with the topology/normal arrays this file reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>, pub edges: Vec<[i32; 2]>,
    pub corner_verts: Vec<i32>, pub corner_edges: Vec<i32>,
    /// `faces_num + 1` entries; face i spans `face_offsets[i]..face_offsets[i+1]`.
    pub face_offsets: Vec<i32>,
    pub vert_normals: Vec<[f32; 3]>, pub vert_normals_true: Vec<[f32; 3]>,
    pub face_normals: Vec<[f32; 3]>, pub face_normals_true: Vec<[f32; 3]>,
    pub corner_normals: Vec<[f32; 3]>,
}
impl Mesh {
    pub fn copy_for_eval(&self) -> Self { self.clone() }
    pub fn verts_num(&self) -> usize { self.positions.len() }
    pub fn edges_num(&self) -> usize { self.edges.len() }
    pub fn corners_num(&self) -> usize { self.corner_verts.len() }
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn memory_bytes(&self) -> usize {
        self.positions.len() * 12 + self.edges.len() * 8
            + (self.corner_verts.len() + self.corner_edges.len() + self.face_offsets.len()) * 4
            + (self.vert_normals.len() + self.face_normals.len() + self.corner_normals.len()) * 12 }
    fn pick<'a>(regular: &'a [[f32; 3]], true_n: &'a [[f32; 3]], want_true: bool) -> &'a [[f32; 3]] {
        if want_true && !true_n.is_empty() { true_n } else { regular } }
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 { v } else { [v[0] / len, v[1] / len, v[2] / len] } }
/// Normals for `domain`, restricted to `mask` indices (all when empty).
/// Edge normals are the normalized midpoint of the vertex normals; corner
/// normals fall back to face normals when `no_corner_normals`/`true_normals`.
/// Unsupported domains yield an empty array, as upstream's empty VArray.
pub fn mesh_normals_varray(mesh: &Mesh, mask: &[usize], domain: AttrDomain,
                           no_corner_normals: bool, true_normals: bool) -> Vec<[f32; 3]> {
    let select = |all: &[[f32; 3]]| -> Vec<[f32; 3]> {
        if mask.is_empty() { all.to_vec() }
        else { mask.iter().filter_map(|&i| all.get(i).copied()).collect() } };
    match domain {
        AttrDomain::Face => select(Mesh::pick(&mesh.face_normals, &mesh.face_normals_true, true_normals)),
        AttrDomain::Point => select(Mesh::pick(&mesh.vert_normals, &mesh.vert_normals_true, true_normals)),
        AttrDomain::Edge => {
            let vn = Mesh::pick(&mesh.vert_normals, &mesh.vert_normals_true, true_normals);
            let idx: Vec<usize> = if mask.is_empty() { (0..mesh.edges.len()).collect() } else { mask.to_vec() };
            idx.iter().filter_map(|&i| mesh.edges.get(i)).map(|e| {
                let a = vn.get(e[0] as usize).copied().unwrap_or([0.0; 3]);
                let b = vn.get(e[1] as usize).copied().unwrap_or([0.0; 3]);
                normalize([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5])
            }).collect() }
        AttrDomain::Corner => {
            if no_corner_normals || true_normals {
                let fn_ = Mesh::pick(&mesh.face_normals, &mesh.face_normals_true, true_normals);
                let mut all = Vec::with_capacity(mesh.corners_num());
                for f in 0..mesh.faces_num() {
                    let n = (mesh.face_offsets[f + 1] - mesh.face_offsets[f]).max(0) as usize;
                    all.extend(std::iter::repeat_n(fn_.get(f).copied().unwrap_or([0.0; 3]), n)); }
                select(&all)
            } else { select(&mesh.corner_normals) } }
        _ => Vec::new(),
    }
}
#[derive(Clone, Debug, Default)]
pub struct MeshComponent { data: Option<Mesh>, ownership: GeometryOwnershipType,
                           mutable: bool, expired: bool }
impl MeshComponent {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn with_data(data: Mesh, ownership: GeometryOwnershipType) -> Self {
        Self { data: Some(data), ownership, mutable: true, expired: false } }
    pub fn is_mutable(&self) -> bool { self.mutable }
    pub fn is_expired(&self) -> bool { self.expired }
    pub fn set_mutable(&mut self, v: bool) { self.mutable = v; }
    pub fn set_expired(&mut self, v: bool) { self.expired = v; }
    pub fn copy(&self) -> Self { match &self.data {
        Some(d) => Self::with_data(d.copy_for_eval(), GeometryOwnershipType::Owned),
        None => Self::new() } }
    pub fn clear(&mut self) { debug_assert!(self.mutable || self.expired); self.data = None; }
    pub fn has_mesh(&self) -> bool { self.data.is_some() }
    pub fn replace(&mut self, data: Option<Mesh>, ownership: GeometryOwnershipType) {
        debug_assert!(self.mutable); self.clear(); self.data = data; self.ownership = ownership; }
    pub fn release(&mut self) -> Option<Mesh> { debug_assert!(self.mutable); self.data.take() }
    pub fn get(&self) -> Option<&Mesh> { self.data.as_ref() }
    /// Copy-on-write: a read-only payload is copied before mutable access.
    pub fn get_for_write(&mut self) -> Option<&mut Mesh> {
        debug_assert!(self.mutable);
        if self.ownership == GeometryOwnershipType::ReadOnly {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned; }
        self.data.as_mut() }
    pub fn is_empty(&self) -> bool { self.data.is_none() }
    pub fn owns_direct_data(&self) -> bool { self.ownership == GeometryOwnershipType::Owned }
    pub fn ensure_owns_direct_data(&mut self) {
        debug_assert!(self.mutable);
        if self.ownership != GeometryOwnershipType::Owned {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned; } }
    pub fn count_memory(&self, memory: &mut usize) {
        if let Some(d) = &self.data { *memory += d.memory_bytes(); } }
    pub fn attributes(&self) -> Option<&Mesh> { self.data.as_ref() }
    pub fn attributes_for_write(&mut self) -> Option<&mut Mesh> { self.get_for_write() }
}
#[cfg(test)] mod tests { use super::*;
    fn tri() -> Mesh { Mesh {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        edges: vec![[0, 1], [1, 2], [2, 0]], corner_verts: vec![0, 1, 2],
        corner_edges: vec![0, 1, 2], face_offsets: vec![0, 3],
        vert_normals: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        face_normals: vec![[0.0, 0.0, 1.0]], corner_normals: vec![[0.0, 0.0, 1.0]; 3],
        ..Mesh::default() } }
    #[test] fn component_and_normals() {
        let mut c = MeshComponent::with_data(tri(), GeometryOwnershipType::ReadOnly);
        assert!(c.has_mesh() && !c.owns_direct_data());
        let m = c.get().unwrap();
        let edge = mesh_normals_varray(m, &[0], AttrDomain::Edge, false, false);
        let s = std::f32::consts::FRAC_1_SQRT_2;
        assert!((edge[0][0] - s).abs() < 1e-6 && (edge[0][1] - s).abs() < 1e-6);
        assert_eq!(mesh_normals_varray(m, &[], AttrDomain::Corner, true, false).len(), 3);
        assert!(mesh_normals_varray(m, &[], AttrDomain::Curve, false, false).is_empty());
        c.get_for_write().unwrap().positions.clear();
        assert!(c.owns_direct_data());
        assert!(c.release().is_some() && c.is_empty()); } }

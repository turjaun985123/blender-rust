//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_types.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA Mesh runtime caches (BVH, batch, bounds, edit mesh); wrapper/normal-domain enums and cache containers modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_types.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 321;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum MeshWrapperType { MData=0, BMesh=1, Subd=2 }
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum MeshNormalDomain { Face, Point, Corner }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LooseGeomCache { pub mask:Vec<bool> }
impl LooseGeomCache { pub fn loose_count(&self)->usize{ self.mask.iter().filter(|m|**m).count() } }
/// Normals cache: either recomputed on demand or stored.
#[derive(Clone,Debug,PartialEq)]
pub enum NormalsCacheData { UseTrueCache, Stored(Vec<[f32;3]>) }
#[derive(Clone,Debug,PartialEq)]
pub struct NormalsCache { pub data:NormalsCacheData }
impl Default for NormalsCache { fn default()->Self{ Self{ data:NormalsCacheData::UseTrueCache } } }
impl NormalsCache {
    pub fn ensure_vector_size(&mut self,size:usize){
        if let NormalsCacheData::Stored(v)=&mut self.data{ v.resize(size,[0.0;3]); }
        else { self.data=NormalsCacheData::Stored(vec![[0.0;3];size]); } }
    pub fn store_vector(&mut self,values:Vec<[f32;3]>){ self.data=NormalsCacheData::Stored(values); }
    pub fn get_span(&self)->Option<&[[f32;3]]>{ match &self.data{
        NormalsCacheData::Stored(v)=>Some(v), NormalsCacheData::UseTrueCache=>None } }
    pub fn clear(&mut self){ self.data=NormalsCacheData::UseTrueCache; }
}
/// Corner-triangle cache with freeze support (`TrianglesCache`).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct TrianglesCache { pub data:Option<Vec<[i32;3]>>, pub frozen:Option<Vec<[i32;3]>> }
impl TrianglesCache {
    pub fn freeze(&mut self){ self.frozen=self.data.clone(); }
    pub fn unfreeze(&mut self){ self.frozen=None; }
    pub fn is_frozen(&self)->bool{ self.frozen.is_some() }
    pub fn tag_topology_changed(&mut self){ if self.frozen.is_none(){ self.data=None; } }
    pub fn get(&self)->Option<&[[i32;3]]>{
        self.frozen.as_deref().or(self.data.as_deref()) }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct CornerToFaceMapCache { pub face_ends:Vec<bool>, pub int_offsets:Vec<i32> }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshGroup { pub unique_verts:std::ops::Range<usize>,
    pub faces:std::ops::Range<usize>, pub shared_verts:Vec<i32>,
    pub parent:i32, pub children_offset:i32, pub corners_count:i32 }
/// Runtime-only mesh state (`MeshRuntime`) minus GPU/BVH handles.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshRuntime { pub wrapper_type:Option<MeshWrapperType>,
    pub has_edit_mesh:bool, pub corner_tris_cache:TrianglesCache,
    pub vert_normals:NormalsCache, pub face_normals:NormalsCache,
    pub corner_normals:NormalsCache,
    pub max_material_index:Option<i32>, pub used_material_indices:Vec<i32>,
    pub bounds:Option<([f32;3],[f32;3])> }
impl MeshRuntime {
    pub fn clear_caches(&mut self){ self.corner_tris_cache=TrianglesCache::default();
        self.vert_normals.clear(); self.face_normals.clear(); self.corner_normals.clear();
        self.max_material_index=None; self.used_material_indices.clear(); self.bounds=None; }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn caches(){ let mut t=TrianglesCache{ data:Some(vec![[0,1,2]]), frozen:None };
        t.freeze(); t.tag_topology_changed(); assert!(t.get().is_some());
        t.unfreeze(); t.tag_topology_changed(); assert!(t.get().is_none());
        let mut n=NormalsCache::default(); assert!(n.get_span().is_none());
        n.ensure_vector_size(2); assert_eq!(n.get_span().unwrap().len(),2); } }

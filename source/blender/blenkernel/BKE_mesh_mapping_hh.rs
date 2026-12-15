//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_mapping.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: UV island/element maps and mesh island store allocation; corner/vert maps and UV connectivity modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_mapping.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 323;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
/// Minimal mesh topology model shared by this header's operations.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<[f32;3]>, pub edges:Vec<[u32;2]>,
    pub corner_verts:Vec<u32>, pub face_offsets:Vec<u32> }
impl Mesh {
    pub fn verts_num(&self)->usize{ self.positions.len() }
    pub fn edges_num(&self)->usize{ self.edges.len() }
    pub fn corners_num(&self)->usize{ self.corner_verts.len() }
    pub fn faces_num(&self)->usize{ self.face_offsets.len().saturating_sub(1) }
    pub fn face_corners(&self,face:usize)->std::ops::Range<usize>{
        self.face_offsets[face] as usize..self.face_offsets[face+1] as usize }
    pub fn face_verts(&self,face:usize)->Vec<u32>{
        self.face_corners(face).map(|c|self.corner_verts[c]).collect() }
    pub fn clear_geometry(&mut self){ *self=Self::default(); }
}

use std::collections::HashMap;
pub const STD_UV_CONNECT_LIMIT: f32=0.0001;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct UvMapVert { pub face_index:u32, pub loop_of_face_index:u16, pub separate:bool }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct UvVertMap { pub vert:Vec<Vec<UvMapVert>> }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshElemMap { pub indices:Vec<i32> }
impl MeshElemMap { pub fn count(&self)->usize{ self.indices.len() } }
/// Corner -> face index for every corner (`build_corner_to_face_map`).
pub fn build_corner_to_face_map(mesh:&Mesh)->Vec<i32>{ let mut out=vec![0;mesh.corners_num()];
    for f in 0..mesh.faces_num(){ for c in mesh.face_corners(f){ out[c]=f as i32; } } out }
/// Grouped corner indices per vertex (`build_vert_to_corner_indices`):
/// (offsets, corner indices).
pub fn build_vert_to_corner_indices(mesh:&Mesh)->(Vec<u32>,Vec<u32>){
    let mut counts=vec![0u32;mesh.positions.len()];
    for &v in &mesh.corner_verts{ counts[v as usize]+=1; }
    let mut offsets=vec![0u32;counts.len()+1];
    for i in 0..counts.len(){ offsets[i+1]=offsets[i]+counts[i]; }
    let mut indices=vec![0u32;mesh.corners_num()]; let mut cursor=offsets.clone();
    for (c,&v) in mesh.corner_verts.iter().enumerate(){
        indices[cursor[v as usize] as usize]=c as u32; cursor[v as usize]+=1; }
    (offsets,indices) }
/// UV vert map: corners sharing a vertex, marked separate when their
/// UVs differ beyond `STD_UV_CONNECT_LIMIT`.
pub fn uv_vert_map(mesh:&Mesh,uv_map:&[[f32;2]])->UvVertMap{
    let mut vert:Vec<Vec<UvMapVert>>=vec![Vec::new();mesh.positions.len()];
    let corner_face=build_corner_to_face_map(mesh);
    for (c,&v) in mesh.corner_verts.iter().enumerate(){
        let face=corner_face[c] as usize;
        let separate=vert[v as usize].first().is_some_and(|first|{
            let first_corner=mesh.face_offsets[first.face_index as usize] as usize
                +first.loop_of_face_index as usize;
            let a=uv_map.get(c).copied().unwrap_or([0.0;2]);
            let b=uv_map.get(first_corner).copied().unwrap_or([0.0;2]);
            (a[0]-b[0]).abs()>STD_UV_CONNECT_LIMIT||(a[1]-b[1]).abs()>STD_UV_CONNECT_LIMIT });
        vert[v as usize].push(UvMapVert{ face_index:face as u32,
            loop_of_face_index:(c-mesh.face_offsets[face] as usize) as u16, separate }); }
    UvVertMap{ vert } }
/// Connected face islands through shared edges (`MeshIslandStore` model).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshIslandStore { pub items_to_islands:Vec<i32>, pub islands:Vec<MeshElemMap> }
pub fn mesh_loop_islands(mesh:&Mesh)->MeshIslandStore{
    // Union faces sharing an edge (unordered vert pair).
    let mut parent:Vec<usize>=(0..mesh.faces_num()).collect();
    fn find(p:&mut [usize],mut x:usize)->usize{ while p[x]!=x{ p[x]=p[p[x]]; x=p[x]; } x }
    let mut edge_face:HashMap<(u32,u32),usize>=HashMap::new();
    for f in 0..mesh.faces_num(){ let v=mesh.face_verts(f);
        for i in 0..v.len(){ let e=(v[i].min(v[(i+1)%v.len()]),v[i].max(v[(i+1)%v.len()]));
            if let Some(&other)=edge_face.get(&e){
                let (a,b)=(find(&mut parent,f),find(&mut parent,other));
                if a!=b{ parent[a]=b; } }
            else { edge_face.insert(e,f); } } }
    let mut island_of_root:HashMap<usize,i32>=HashMap::new();
    let mut store=MeshIslandStore::default();
    for f in 0..mesh.faces_num(){ let root=find(&mut parent,f);
        let idx=*island_of_root.entry(root).or_insert_with(||{
            store.islands.push(MeshElemMap::default()); store.islands.len() as i32-1 });
        store.items_to_islands.push(idx);
        store.islands[idx as usize].indices.push(f as i32); }
    store }
#[cfg(test)] mod tests { use super::*;
    #[test] fn maps_and_islands(){ let m=Mesh{ positions:vec![[0.0;3];6],
        corner_verts:vec![0,1,2,3,4,5], face_offsets:vec![0,3,6], ..Default::default() };
        assert_eq!(build_corner_to_face_map(&m),vec![0,0,0,1,1,1]);
        let (off,_)=build_vert_to_corner_indices(&m); assert_eq!(off.len(),7);
        assert_eq!(mesh_loop_islands(&m).islands.len(),2); } }

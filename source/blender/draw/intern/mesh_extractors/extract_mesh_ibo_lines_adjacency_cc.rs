//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines_adjacency.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines_adjacency.cc";
pub const ORIGINAL_LINES: u32 = 269;
pub const STATUS: &str = "written";

pub const ORIGINDEX_NONE:i32=-1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct IndexBuf{pub prim:&'static str,pub indices:Vec<u32>,pub index_max:usize,
                    pub uses_restart:bool}
impl IndexBuf{
    pub fn new(prim:&'static str,indices:Vec<u32>,index_max:usize)->Self{
        Self{prim,indices,index_max,uses_restart:false}}
}
pub fn face_corner_next(face:&std::ops::Range<usize>,corner:usize)->usize{
    if corner+1>=face.end{face.start}else{corner+1}}
pub fn edge_from_corners(face:&std::ops::Range<usize>,corner:usize)->[u32;2]{
    [corner as u32,face_corner_next(face,corner) as u32]}

use std::collections::HashMap;
pub const EDGE_IS_UNSET:i32=i32::MAX;
pub const EDGE_IS_HANDLED:i32=i32::MAX-1;
pub fn edge_is_unset_or_handled(i:i32)->bool{i>=EDGE_IS_HANDLED}

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub corners_num:usize,pub corner_tris_num:usize,pub faces_num:usize,pub verts_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub corner_tris:Vec<[i32;3]>,
    pub hide_poly:Vec<bool>,
    pub bm_looptris:Vec<[i32;3]>,pub bm_looptri_verts:Vec<[i32;3]>,
    pub bm_face_hidden:Vec<bool>,pub bm_looptri_face:Vec<usize>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub num_subdiv_quads:usize,
    pub num_subdiv_verts:usize,pub subdiv_loop_subdiv_vert_index:Vec<i32>}

pub fn rotate_vector(v:&mut [u32;3]){let t=v[0];v[0]=v[2];v[2]=v[1];v[1]=t;}

pub struct AdjacencyBuilder{
    pub vert_to_corner:Vec<i32>,
    pub edge_hash:HashMap<(i32,i32),i32>,
    pub indices:Vec<u32>,
    pub is_manifold:bool,
}
impl AdjacencyBuilder{
    pub fn new(verts_num:usize,capacity:usize)->Self{
        Self{vert_to_corner:vec![0;verts_num],
             edge_hash:HashMap::with_capacity(capacity),
             indices:Vec::new(),is_manifold:true}}
    fn add_line_adj(&mut self,a:u32,b:u32,c:u32,d:u32){
        self.indices.extend([a,b,c,d]);}
    pub fn lines_adjacency_triangle(&mut self,mut vert_tri:[u32;3],mut corner_tri:[u32;3]){
        for _ in 0..3{
            rotate_vector(&mut vert_tri);
            rotate_vector(&mut corner_tri);
            let inv_indices=vert_tri[1]>vert_tri[2];
            let key=(vert_tri[1].min(vert_tri[2]) as i32,
                     vert_tri[1].max(vert_tri[2]) as i32);
            match self.edge_hash.get(&key).copied(){
                None=>{
                    let new_value=corner_tri[0] as i32+1;
                    self.edge_hash.insert(key,if inv_indices{-new_value}else{new_value});
                    self.vert_to_corner[vert_tri[1] as usize]=corner_tri[1] as i32;
                    self.vert_to_corner[vert_tri[2] as usize]=corner_tri[2] as i32;
                }
                Some(v_data) if v_data==EDGE_IS_UNSET=>{
                    let new_value=corner_tri[0] as i32+1;
                    self.edge_hash.insert(key,if inv_indices{-new_value}else{new_value});
                    self.vert_to_corner[vert_tri[1] as usize]=corner_tri[1] as i32;
                    self.vert_to_corner[vert_tri[2] as usize]=corner_tri[2] as i32;
                }
                Some(v_data) if v_data==EDGE_IS_HANDLED=>{
                    self.is_manifold=false;
                }
                Some(v_data)=>{
                    self.edge_hash.insert(key,EDGE_IS_HANDLED);
                    let inv_opposite=v_data<0;
                    let corner_opposite=(v_data.abs()-1) as u32;
                    if inv_opposite==inv_indices{
                        self.add_line_adj(corner_tri[0],corner_tri[1],corner_tri[2],corner_tri[0]);
                        self.add_line_adj(corner_opposite,corner_tri[1],corner_tri[2],corner_opposite);
                        self.is_manifold=false;
                    } else {
                        self.add_line_adj(corner_tri[0],corner_tri[1],corner_tri[2],corner_opposite);
                    }
                }
            }
        }
    }
    pub fn create_lines_for_remaining_edges(&mut self){
        // Deterministic order (upstream hash order is unspecified).
        let mut items:Vec<_>=self.edge_hash.iter().map(|(k,v)|(*k,*v)).collect();
        items.sort();
        for ((v_low,v_high),v_data) in items{
            if edge_is_unset_or_handled(v_data){continue;}
            let (mut v2,mut v3)=(v_low,v_high);
            let l1=(v_data.abs()-1) as u32;
            if v_data<0{std::mem::swap(&mut v2,&mut v3);}
            let l2=self.vert_to_corner[v2 as usize] as u32;
            let l3=self.vert_to_corner[v3 as usize] as u32;
            self.add_line_adj(l1,l2,l3,l1);
            self.is_manifold=false;
        }
    }
}
fn face_triangles_range(offsets:&[i32],face:usize)->std::ops::Range<usize>{
    let corners=offsets[face] as usize;
    let start=corners-2*face;
    let len=(offsets[face+1]-offsets[face]-2).max(0) as usize;
    start..start+len
}
pub fn calc_adjacency_mesh(mr:&MeshRenderData,b:&mut AdjacencyBuilder){
    for face in 0..mr.faces_num{
        if mr.hide_poly.get(face).copied().unwrap_or(false){continue;}
        for t in face_triangles_range(&mr.face_offsets,face){
            let tri=mr.corner_tris[t];
            b.lines_adjacency_triangle(
                [mr.corner_verts[tri[0] as usize] as u32,
                 mr.corner_verts[tri[1] as usize] as u32,
                 mr.corner_verts[tri[2] as usize] as u32],
                [tri[0] as u32,tri[1] as u32,tri[2] as u32]);
        }
    }
}
pub fn calc_adjacency_bmesh(mr:&MeshRenderData,b:&mut AdjacencyBuilder){
    for (i,tri) in mr.bm_looptris.iter().enumerate(){
        let face=mr.bm_looptri_face[i];
        if mr.bm_face_hidden.get(face).copied().unwrap_or(false){continue;}
        let verts=mr.bm_looptri_verts[i];
        b.lines_adjacency_triangle(
            [verts[0] as u32,verts[1] as u32,verts[2] as u32],
            [tri[0] as u32,tri[1] as u32,tri[2] as u32]);
    }
}
pub fn extract_lines_adjacency(mr:&MeshRenderData)->(IndexBuf,bool){
    let tess_edge_len=mr.corners_num+mr.corner_tris_num-mr.faces_num;
    let mut b=AdjacencyBuilder::new(mr.verts_num,tess_edge_len);
    if mr.extract_type==Some(MeshExtractType::Mesh){calc_adjacency_mesh(mr,&mut b);}
    else{calc_adjacency_bmesh(mr,&mut b);}
    b.create_lines_for_remaining_edges();
    (IndexBuf::new("lines_adj",b.indices,mr.corners_num),b.is_manifold)
}
pub fn extract_lines_adjacency_subdiv(cache:&SubdivCache)->(IndexBuf,bool){
    let tess_edge_len=cache.num_subdiv_loops+cache.num_subdiv_quads;
    let mut b=AdjacencyBuilder::new(cache.num_subdiv_verts,tess_edge_len);
    for q in 0..cache.num_subdiv_quads{
        let c=q*4;
        let v=|i:usize|cache.subdiv_loop_subdiv_vert_index[c+i] as u32;
        b.lines_adjacency_triangle([v(0),v(1),v(2)],
            [c as u32,(c+1) as u32,(c+2) as u32]);
        b.lines_adjacency_triangle([v(0),v(2),v(3)],
            [c as u32,(c+2) as u32,(c+3) as u32]);
    }
    b.create_lines_for_remaining_edges();
    (IndexBuf::new("lines_adj",b.indices,cache.num_subdiv_loops),b.is_manifold)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn two_tris_manifold_interior(){
        // Quad split in two: shared diagonal handled, boundary non-manifold.
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            corners_num:4,corner_tris_num:2,faces_num:1,verts_num:4,
            face_offsets:vec![0,4],corner_verts:vec![0,1,2,3],
            corner_tris:vec![[0,1,2],[0,2,3]],..Default::default()};
        let (ibo,manifold)=extract_lines_adjacency(&mr);
        assert_eq!(ibo.indices.len()%4,0);
        assert!(!manifold); // open boundary
    }
    #[test] fn rotate(){
        let mut v=[0,1,2]; rotate_vector(&mut v); assert_eq!(v,[2,0,1]);
    }
}

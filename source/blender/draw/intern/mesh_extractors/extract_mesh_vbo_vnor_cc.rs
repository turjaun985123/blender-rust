//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_vnor.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_vnor.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written-partial: GPU corner gather and subdiv normal shaders are CPU stand-ins";

pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct PackedNormal{pub xyz:[i32;3],pub w:i32}
pub fn convert_normal(n:Float3)->PackedNormal{
    let max=((1i32<<9)-1) as f32;
    PackedNormal{xyz:[0,1,2].map(|i|(n[i].clamp(-1.0,1.0)*max).round() as i32),w:0}
}
pub fn convert_normals(normals:&[Float3],out:&mut [PackedNormal]){
    for (dst,&n) in out.iter_mut().zip(normals){*dst=convert_normal(n);}
}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<PackedNormal>,
                   pub on_device:bool}
pub fn get_vert_normals_format()->(String,String){
    ("vnor".into(),"SNORM_10_10_10_2".into())}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub corners_num:usize,pub loose_indices_num:usize,
    pub vert_normals:Vec<Float3>,pub corner_verts:Vec<i32>,pub edges:Vec<[i32;2]>,
    pub loose_edges:Vec<i32>,pub loose_verts:Vec<i32>,
    pub bm_vert_normals:Vec<Float3>,pub bm_edge_verts:Vec<[usize;2]>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache{pub corner_verts:Option<Vec<i32>>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub full_vbo_size:usize,
    pub subdiv_corner_vert:Vec<i32>,pub subdiv_vert_normal:Vec<Float3>}

pub fn extract_vert_normals_mesh(mr:&MeshRenderData,vert_data:&mut [PackedNormal],
                                 loose_data:&mut [PackedNormal]){
    convert_normals(&mr.vert_normals,vert_data);
    let mut loose_normals=vec![[0.0;3];loose_data.len()];
    let (loose_edge,loose_vert)=loose_normals.split_at_mut(mr.loose_edges.len()*2);
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.edges[i as usize];
        loose_edge[pos*2]=mr.vert_normals[edge[0] as usize];
        loose_edge[pos*2+1]=mr.vert_normals[edge[1] as usize];
    }
    for (pos,&i) in mr.loose_verts.iter().enumerate(){
        loose_vert[pos]=mr.vert_normals[i as usize];
    }
    convert_normals(&loose_normals,loose_data);
}
pub fn extract_vert_normals_bmesh(mr:&MeshRenderData,vert_data:&mut [PackedNormal],
                                  loose_data:&mut [PackedNormal]){
    convert_normals(&mr.bm_vert_normals,vert_data);
    let (loose_edge,loose_vert)=loose_data.split_at_mut(mr.loose_edges.len()*2);
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.bm_edge_verts[i as usize];
        loose_edge[pos*2]=convert_normal(mr.bm_vert_normals[edge[0]]);
        loose_edge[pos*2+1]=convert_normal(mr.bm_vert_normals[edge[1]]);
    }
    for (pos,&i) in mr.loose_verts.iter().enumerate(){
        loose_vert[pos]=convert_normal(mr.bm_vert_normals[i as usize]);
    }
}
pub fn extract_vert_normals(mr:&MeshRenderData,_cache:&mut MeshBufferCache)->VertBuf{
    let (name,attr_type)=get_vert_normals_format();
    let mut vert_data=vec![PackedNormal::default();mr.verts_num];
    let mut loose_data=vec![PackedNormal::default();mr.loose_indices_num];
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_vert_normals_mesh(mr,&mut vert_data,&mut loose_data);
    } else {
        extract_vert_normals_bmesh(mr,&mut vert_data,&mut loose_data);
    }
    let mut vbo=VertBuf{name,attr_type,
        values:vec![PackedNormal::default();mr.corners_num+mr.loose_indices_num],
        on_device:true};
    for (corner,&vert) in mr.corner_verts.iter().enumerate(){
        vbo.values[corner]=vert_data[vert as usize];
    }
    vbo.values[mr.corners_num..].copy_from_slice(&loose_data);
    vbo
}
pub fn extract_vert_normals_subdiv(_mr:&MeshRenderData,cache:&SubdivCache)->VertBuf{
    let (name,attr_type)=get_vert_normals_format();
    let mut vbo=VertBuf{name,attr_type,
        values:vec![PackedNormal::default();cache.full_vbo_size],on_device:true};
    if cache.num_subdiv_loops==0{
        return vbo;
    }
    for corner in 0..cache.num_subdiv_loops{
        let vert=cache.subdiv_corner_vert[corner] as usize;
        vbo.values[corner]=convert_normal(cache.subdiv_vert_normal[vert]);
    }
    // Loose normals zeroed by update_loose_normals upstream.
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn gather_and_loose(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            verts_num:2,corners_num:3,loose_indices_num:1,
            vert_normals:vec![[1.0,0.0,0.0],[0.0,1.0,0.0]],
            corner_verts:vec![0,1,1],loose_verts:vec![0],..Default::default()};
        let mut cache=MeshBufferCache::default();
        let vbo=extract_vert_normals(&mr,&mut cache);
        assert_eq!(vbo.values[1],vbo.values[2]);
        assert_eq!(vbo.values[3],vbo.values[0]);
    }
}

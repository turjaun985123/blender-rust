//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_select_idx.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_select_idx.cc";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<i32>}
pub fn create_vbo(size:usize)->VertBuf{
    VertBuf{name:"index".into(),attr_type:"SINT_32".into(),values:vec![0;size]}}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub edges_num:usize,pub faces_num:usize,pub corners_num:usize,
    pub loose_indices_num:usize,
    pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,pub edges:Vec<[i32;2]>,
    pub face_offsets:Vec<i32>,pub loose_edges:Vec<i32>,pub loose_verts:Vec<i32>,
    pub orig_index_vert:Option<Vec<i32>>,pub orig_index_edge:Option<Vec<i32>>,
    pub orig_index_face:Option<Vec<i32>>,
    pub bm_faces:Vec<BmFace>,pub bm_edge_verts:Vec<[i32;2]>,
}
#[derive(Clone,Debug,Default)]
pub struct BmFace{pub corners:Vec<usize>,pub corner_verts:Vec<i32>,
                  pub corner_edges:Vec<i32>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub verts_per_coarse_edge:usize,
    pub loose_edges_num:usize,
    pub verts_orig_index:Vec<i32>,pub edges_orig_index:Vec<i32>,
    pub subdiv_loop_face_index:Vec<i32>,
}
fn split3<'a>(mr:&MeshRenderData,vbo:&'a mut [i32])
    -> (&'a mut [i32],&'a mut [i32],&'a mut [i32]){
    let (corners,rest)=vbo.split_at_mut(mr.corners_num);
    let (loose_edge,loose_vert)=rest.split_at_mut(mr.loose_edges.len()*2);
    (corners,loose_edge,loose_vert)
}
pub fn extract_vert_index_mesh(mr:&MeshRenderData,vbo_data:&mut [i32]){
    let (corners,loose_edge,loose_vert)=split3(mr,vbo_data);
    if let Some(orig)=&mr.orig_index_vert{
        for (dst,&v) in corners.iter_mut().zip(&mr.corner_verts){*dst=orig[v as usize];}
        for (pos,&i) in mr.loose_edges.iter().enumerate(){
            let edge=mr.edges[i as usize];
            loose_edge[pos*2]=orig[edge[0] as usize];
            loose_edge[pos*2+1]=orig[edge[1] as usize];
        }
        for (dst,&v) in loose_vert.iter_mut().zip(&mr.loose_verts){*dst=orig[v as usize];}
    } else {
        corners.copy_from_slice(&mr.corner_verts);
        for (pos,&i) in mr.loose_edges.iter().enumerate(){
            let edge=mr.edges[i as usize];
            loose_edge[pos*2]=edge[0]; loose_edge[pos*2+1]=edge[1];
        }
        loose_vert.copy_from_slice(&mr.loose_verts);
    }
}
pub fn extract_vert_index_bmesh(mr:&MeshRenderData,vbo_data:&mut [i32]){
    let (corners,loose_edge,loose_vert)=split3(mr,vbo_data);
    for face in &mr.bm_faces{
        for (i,&corner) in face.corners.iter().enumerate(){
            corners[corner]=face.corner_verts[i];
        }
    }
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.bm_edge_verts[i as usize];
        loose_edge[pos*2]=edge[0]; loose_edge[pos*2+1]=edge[1];
    }
    loose_vert.copy_from_slice(&mr.loose_verts);
}
pub fn extract_vert_index(mr:&MeshRenderData)->VertBuf{
    let mut vbo=create_vbo(mr.corners_num+mr.loose_indices_num);
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_vert_index_mesh(mr,&mut vbo.values);
    } else { extract_vert_index_bmesh(mr,&mut vbo.values); }
    vbo
}
pub fn extract_edge_index_mesh(mr:&MeshRenderData,vbo_data:&mut [i32]){
    let (corners,loose_edge)=vbo_data.split_at_mut(mr.corners_num);
    if let Some(orig)=&mr.orig_index_edge{
        for (dst,&e) in corners.iter_mut().zip(&mr.corner_edges){*dst=orig[e as usize];}
        for (pos,&i) in mr.loose_edges.iter().enumerate(){
            loose_edge[pos*2]=orig[i as usize];
            loose_edge[pos*2+1]=orig[i as usize];
        }
    } else {
        corners.copy_from_slice(&mr.corner_edges);
        for (pos,&i) in mr.loose_edges.iter().enumerate(){
            loose_edge[pos*2]=i; loose_edge[pos*2+1]=i;
        }
    }
}
pub fn extract_edge_index_bmesh(mr:&MeshRenderData,vbo_data:&mut [i32]){
    let (corners,loose_edge)=vbo_data.split_at_mut(mr.corners_num);
    for face in &mr.bm_faces{
        for (i,&corner) in face.corners.iter().enumerate(){
            corners[corner]=face.corner_edges[i];
        }
    }
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        loose_edge[pos*2]=i; loose_edge[pos*2+1]=i;
    }
}
pub fn extract_edge_index(mr:&MeshRenderData)->VertBuf{
    let mut vbo=create_vbo(mr.corners_num+mr.loose_edges.len()*2);
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_edge_index_mesh(mr,&mut vbo.values);
    } else { extract_edge_index_bmesh(mr,&mut vbo.values); }
    vbo
}
pub fn extract_face_index_mesh(mr:&MeshRenderData,vbo_data:&mut [i32]){
    if let Some(orig)=&mr.orig_index_face{
        for face in 0..mr.faces_num{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range{vbo_data[corner]=orig[face];}
        }
    } else {
        for face in 0..mr.faces_num{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range{vbo_data[corner]=face as i32;}
        }
    }
}
pub fn extract_face_index_bmesh(mr:&MeshRenderData,vbo_data:&mut [i32]){
    for (face_index,face) in mr.bm_faces.iter().enumerate(){
        for &corner in &face.corners{vbo_data[corner]=face_index as i32;}
    }
}
pub fn extract_face_index(mr:&MeshRenderData)->VertBuf{
    let mut vbo=create_vbo(mr.corners_num);
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_face_index_mesh(mr,&mut vbo.values);
    } else { extract_face_index_bmesh(mr,&mut vbo.values); }
    vbo
}
fn init_origindex_buffer(source:&[i32],loops:usize,loose_len:usize)->VertBuf{
    let mut vbo=create_vbo(loops+loose_len);
    vbo.values[..loops].copy_from_slice(&source[..loops]);
    vbo
}
pub fn extract_vert_index_subdiv(cache:&SubdivCache,mr:&MeshRenderData)->VertBuf{
    let loose_len=cache.loose_edges_num*2+mr.loose_verts.len();
    let mut vbo=init_origindex_buffer(&cache.verts_orig_index,
                                      cache.num_subdiv_loops,loose_len);
    let Some(orig)=&mr.orig_index_vert else {return vbo;};
    for i in 0..cache.num_subdiv_loops{
        if vbo.values[i]!=-1{vbo.values[i]=orig[vbo.values[i] as usize];}
    }
    // Loose geometry.
    let edge_start=cache.num_subdiv_loops;
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.edges[i as usize];
        let data=&mut vbo.values[edge_start+pos*cache.verts_per_coarse_edge
            ..edge_start+(pos+1)*cache.verts_per_coarse_edge];
        data[0]=orig[edge[0] as usize];
        let n=data.len(); data[n-1]=orig[edge[1] as usize];
    }
    let loose_vert_start=vbo.values.len()-mr.loose_verts.len();
    for (dst,&v) in vbo.values[loose_vert_start..].iter_mut().zip(&mr.loose_verts){
        *dst=orig[v as usize];
    }
    vbo
}
pub fn extract_edge_index_subdiv(cache:&SubdivCache,mr:&MeshRenderData)->VertBuf{
    let mut vbo=init_origindex_buffer(&cache.edges_orig_index,
        cache.num_subdiv_loops,cache.loose_edges_num*2);
    for (pos,&edge) in mr.loose_edges.iter().enumerate(){
        let index=mr.orig_index_edge.as_ref().map(|o|o[edge as usize]).unwrap_or(edge);
        let start=cache.num_subdiv_loops+pos*cache.verts_per_coarse_edge;
        for v in &mut vbo.values[start..start+cache.verts_per_coarse_edge]{*v=index;}
    }
    vbo
}
pub fn extract_face_index_subdiv(cache:&SubdivCache,mr:&MeshRenderData)->VertBuf{
    let mut vbo=init_origindex_buffer(&cache.subdiv_loop_face_index,
                                      cache.num_subdiv_loops,0);
    if let Some(orig)=&mr.orig_index_face{
        for i in 0..cache.num_subdiv_loops{
            vbo.values[i]=orig[vbo.values[i] as usize];
        }
    }
    vbo
}
pub fn extract_face_dot_index(mr:&MeshRenderData)->VertBuf{
    let mut vbo=create_vbo(mr.faces_num);
    if mr.extract_type==Some(MeshExtractType::Mesh){
        if let Some(orig)=&mr.orig_index_face{
            vbo.values.copy_from_slice(&orig[..mr.faces_num]);
            return vbo;
        }
    }
    for (i,v) in vbo.values.iter_mut().enumerate(){*v=i as i32;}
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    fn mr()->MeshRenderData{MeshRenderData{
        extract_type:Some(MeshExtractType::Mesh),
        verts_num:3,edges_num:3,faces_num:1,corners_num:3,loose_indices_num:3,
        corner_verts:vec![0,1,2],corner_edges:vec![0,1,2],
        edges:vec![[0,1],[1,2],[2,0]],face_offsets:vec![0,3],
        loose_edges:vec![0],loose_verts:vec![2],
        orig_index_vert:Some(vec![10,11,12]),..Default::default()}}
    #[test] fn vert_index_orig_and_loose(){
        assert_eq!(extract_vert_index(&mr()).values,vec![10,11,12,10,11,12]);
    }
    #[test] fn face_and_fdot_index(){
        assert_eq!(extract_face_index(&mr()).values,vec![0,0,0]);
        assert_eq!(extract_face_dot_index(&mr()).values,vec![0]);
    }
    #[test] fn subdiv_vert_remap(){
        let cache=SubdivCache{num_subdiv_loops:4,verts_per_coarse_edge:2,
            loose_edges_num:1,verts_orig_index:vec![0,1,-1,2],..Default::default()};
        let vbo=extract_vert_index_subdiv(&cache,&mr());
        assert_eq!(&vbo.values[..4],&[10,11,-1,12]);
    }
}

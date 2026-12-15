//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_pos.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_pos.cc";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: GPU corner gather and subdiv position extraction are CPU stand-ins";

pub type Float3=[f32;3];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<Float3>,
                   pub orco_values:Vec<[f32;4]>,pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub corners_num:usize,pub loose_indices_num:usize,
    pub vert_positions:Vec<Float3>,pub corner_verts:Vec<i32>,pub edges:Vec<[i32;2]>,
    pub loose_edges:Vec<i32>,pub loose_verts:Vec<i32>,
    pub bm_vert_coords:Vec<Float3>,pub bm_edge_verts:Vec<[usize;2]>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache{pub corner_verts:Option<Vec<i32>>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub full_vbo_size:usize,pub resolution:usize,
    pub verts_per_coarse_edge:usize,pub edges_per_coarse_edge:usize,
    pub subdiv_positions:Vec<Float3>,pub subdiv_orco:Vec<[f32;4]>,
    pub loose_edge_positions:Vec<Float3>,
}
pub fn pos_format()->(String,String){("pos".into(),"SFLOAT_32_32_32".into())}
fn loose_split<'a>(mr:&MeshRenderData,loose:&'a mut [Float3])
    -> (&'a mut [Float3],&'a mut [Float3]){
    loose.split_at_mut(mr.loose_edges.len()*2)
}
pub fn extract_vert_positions_mesh(mr:&MeshRenderData,vert_data:&mut [Float3],
                                   loose_data:&mut [Float3]){
    vert_data.copy_from_slice(&mr.vert_positions[..vert_data.len()]);
    let (loose_edge,loose_vert)=loose_split(mr,loose_data);
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.edges[i as usize];
        loose_edge[pos*2]=mr.vert_positions[edge[0] as usize];
        loose_edge[pos*2+1]=mr.vert_positions[edge[1] as usize];
    }
    for (pos,&i) in mr.loose_verts.iter().enumerate(){
        loose_vert[pos]=mr.vert_positions[i as usize];
    }
}
pub fn extract_vert_positions_bmesh(mr:&MeshRenderData,vert_data:&mut [Float3],
                                    loose_data:&mut [Float3]){
    vert_data.copy_from_slice(&mr.bm_vert_coords[..vert_data.len()]);
    let (loose_edge,loose_vert)=loose_split(mr,loose_data);
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.bm_edge_verts[i as usize];
        loose_edge[pos*2]=mr.bm_vert_coords[edge[0]];
        loose_edge[pos*2+1]=mr.bm_vert_coords[edge[1]];
    }
    for (pos,&i) in mr.loose_verts.iter().enumerate(){
        loose_vert[pos]=mr.bm_vert_coords[i as usize];
    }
}
pub fn extract_positions(mr:&MeshRenderData,_cache:&mut MeshBufferCache)->VertBuf{
    let (name,attr_type)=pos_format();
    let mut vert_data=vec![[0.0;3];mr.verts_num];
    let mut loose_data=vec![[0.0;3];mr.loose_indices_num];
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_vert_positions_mesh(mr,&mut vert_data,&mut loose_data);
    } else {
        extract_vert_positions_bmesh(mr,&mut vert_data,&mut loose_data);
    }
    let mut vbo=VertBuf{name,attr_type,
        values:vec![[0.0;3];mr.corners_num+mr.loose_indices_num],
        orco_values:Vec::new(),on_device:true};
    for (corner,&vert) in mr.corner_verts.iter().enumerate(){
        vbo.values[corner]=vert_data[vert as usize];
    }
    vbo.values[mr.corners_num..].copy_from_slice(&loose_data);
    vbo
}
pub fn extract_loose_positions_subdiv(cache:&SubdivCache,mr:&MeshRenderData,
                                      vbo:&mut VertBuf){
    if mr.loose_verts.is_empty() && mr.loose_edges.is_empty(){return;}
    let loose_geom_start=cache.num_subdiv_loops;
    for i in 0..mr.loose_edges.len(){
        let edge_offset=loose_geom_start+i*cache.verts_per_coarse_edge;
        let positions=&cache.loose_edge_positions
            [i*cache.resolution..(i+1)*cache.resolution];
        for edge in 0..cache.edges_per_coarse_edge{
            vbo.values[edge_offset+edge*2]=positions[edge];
            vbo.values[edge_offset+edge*2+1]=positions[edge+1];
        }
    }
    let loose_verts_start=loose_geom_start
        +mr.loose_edges.len()*cache.verts_per_coarse_edge;
    for (pos,&i) in mr.loose_verts.iter().enumerate(){
        vbo.values[loose_verts_start+pos]=mr.vert_positions[i as usize];
    }
}
pub fn extract_positions_subdiv(cache:&SubdivCache,mr:&MeshRenderData,
                                want_orco:bool)->(VertBuf,Option<VertBuf>){
    let (name,attr_type)=pos_format();
    let mut vbo=VertBuf{name,attr_type,
        values:vec![[0.0;3];cache.full_vbo_size],
        orco_values:Vec::new(),on_device:true};
    if cache.num_subdiv_loops==0{
        extract_loose_positions_subdiv(cache,mr,&mut vbo);
        return (vbo,None);
    }
    vbo.values[..cache.num_subdiv_loops]
        .copy_from_slice(&cache.subdiv_positions[..cache.num_subdiv_loops]);
    let orco=if want_orco{
        Some(VertBuf{name:"orco".into(),attr_type:"SFLOAT_32_32_32_32".into(),
            values:Vec::new(),orco_values:cache.subdiv_orco.clone(),on_device:true})
    } else {None};
    extract_loose_positions_subdiv(cache,mr,&mut vbo);
    (vbo,orco)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn corners_and_loose(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            verts_num:3,corners_num:3,loose_indices_num:3,
            vert_positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
            corner_verts:vec![0,1,2],edges:vec![[0,1]],
            loose_edges:vec![0],loose_verts:vec![2],..Default::default()};
        let mut cache=MeshBufferCache::default();
        let vbo=extract_positions(&mr,&mut cache);
        assert_eq!(vbo.values[3],[0.0;3]);
        assert_eq!(vbo.values[5],[0.0,1.0,0.0]);
    }
}

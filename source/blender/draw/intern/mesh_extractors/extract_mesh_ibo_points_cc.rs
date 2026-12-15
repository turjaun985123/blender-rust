//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_points.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_points.cc";
pub const ORIGINAL_LINES: u32 = 330;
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

pub const RESTART_INDEX:u32=u32::MAX;
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub corners_num:usize,
    pub corner_verts:Vec<i32>,pub edges:Vec<[i32;2]>,
    pub hide_vert:Vec<bool>,pub orig_index_vert:Option<Vec<i32>>,
    pub loose_edges:Vec<i32>,pub loose_verts:Vec<i32>,
    pub bm_vert_hidden:Vec<bool>,pub bm_vert_first_loop:Vec<Option<i32>>,
    pub bm_edge_verts:Vec<[i32;2]>,pub bm_totvert:usize,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub verts_per_coarse_edge:usize,
    pub verts_orig_index:Vec<i32>,
}
pub fn calc_vert_visibility_mesh(mr:&MeshRenderData,mask:&[usize])->Vec<usize>{
    mask.iter().copied().filter(|&v|{
        if mr.hide_vert.get(v).copied().unwrap_or(false){return false;}
        if let Some(orig)=&mr.orig_index_vert{
            if orig[v]==ORIGINDEX_NONE{return false;}
        }
        true}).collect()
}
pub fn process_ibo_verts_mesh(mr:&MeshRenderData,mut f:impl FnMut(usize,usize)){
    for (corner,&vert) in mr.corner_verts.iter().enumerate(){f(corner,vert as usize);}
    let loose_edges_start=mr.corners_num;
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.edges[i as usize];
        f(loose_edges_start+pos*2,edge[0] as usize);
        f(loose_edges_start+pos*2+1,edge[1] as usize);
    }
    let loose_verts_start=mr.corners_num+mr.loose_edges.len()*2;
    for (pos,&i) in mr.loose_verts.iter().enumerate(){f(loose_verts_start+pos,i as usize);}
}
fn fill_points(mr:&MeshRenderData,visible:&[usize],max_index:usize,
               process:&dyn Fn(&mut dyn FnMut(usize,usize)))->IndexBuf{
    let mut data=vec![0u32;visible.len()];
    if visible.len()==mr.verts_num{
        let mut used=vec![false;mr.verts_num];
        process(&mut |ibo_index,vert|{
            if !used[vert]{used[vert]=true;data[vert]=ibo_index as u32;}
        });
    } else {
        let mut map=vec![-1i32;mr.verts_num];
        for (pos,&v) in visible.iter().enumerate(){map[v]=pos as i32;}
        process(&mut |ibo_index,vert|{
            let index=map[vert];
            if index!=-1{map[vert]=-1;data[index as usize]=ibo_index as u32;}
        });
    }
    IndexBuf::new("points",data,max_index)
}
pub fn extract_points_mesh(mr:&MeshRenderData)->IndexBuf{
    let visible=calc_vert_visibility_mesh(mr,&(0..mr.verts_num).collect::<Vec<_>>());
    let max_index=mr.corners_num+mr.loose_edges.len()*2+mr.loose_verts.len();
    fill_points(mr,&visible,max_index,&|f|process_ibo_verts_mesh(mr,f))
}
pub fn process_ibo_verts_bmesh(mr:&MeshRenderData,mut f:impl FnMut(usize,usize)){
    for i in 0..mr.verts_num{
        if let Some(Some(loop_idx))=mr.bm_vert_first_loop.get(i){f(*loop_idx as usize,i);}
    }
    let loose_edges_start=mr.corners_num;
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.bm_edge_verts[i as usize];
        f(loose_edges_start+pos*2,edge[0] as usize);
        f(loose_edges_start+pos*2+1,edge[1] as usize);
    }
    let loose_verts_start=mr.corners_num+mr.loose_edges.len()*2;
    for (pos,&i) in mr.loose_verts.iter().enumerate(){f(loose_verts_start+pos,i as usize);}
}
pub fn extract_points_bmesh(mr:&MeshRenderData)->IndexBuf{
    let visible:Vec<usize>=(0..mr.bm_totvert)
        .filter(|&i|!mr.bm_vert_hidden.get(i).copied().unwrap_or(false)).collect();
    let max_index=mr.corners_num+mr.loose_edges.len()*2+mr.loose_verts.len();
    if mr.loose_verts.is_empty() && mr.loose_edges.is_empty(){
        let data=visible.iter()
            .map(|&i|mr.bm_vert_first_loop[i].unwrap_or(0) as u32).collect();
        return IndexBuf::new("points",data,max_index);
    }
    fill_points(mr,&visible,max_index,&|f|process_ibo_verts_bmesh(mr,f))
}
pub fn extract_points(mr:&MeshRenderData)->IndexBuf{
    if mr.extract_type==Some(MeshExtractType::Mesh){extract_points_mesh(mr)}
    else{extract_points_bmesh(mr)}
}
fn show_vert_mesh(mr:&MeshRenderData,vert:usize)->bool{
    if mr.hide_vert.get(vert).copied().unwrap_or(false){return false;}
    if let Some(orig)=&mr.orig_index_vert{
        if orig[vert]==ORIGINDEX_NONE{return false;}
    }
    true
}
pub fn extract_points_subdiv_mesh(mr:&MeshRenderData,cache:&SubdivCache)->IndexBuf{
    let verts_per_edge=cache.verts_per_coarse_edge;
    let loose_edge_verts_num=verts_per_edge*mr.loose_edges.len();
    let visible_corners:Vec<usize>=cache.verts_orig_index.iter().enumerate()
        .filter(|&(_, &v)|v!=-1 && show_vert_mesh(mr,v as usize))
        .map(|(i,_)|i).collect();
    let visible_loose:Vec<usize>=mr.loose_verts.iter().enumerate()
        .filter(|&(_,&v)|show_vert_mesh(mr,v as usize)).map(|(pos,_)|pos).collect();
    let max_index=cache.num_subdiv_loops+loose_edge_verts_num+mr.loose_verts.len();
    let mut data:Vec<u32>=visible_corners.iter().map(|&i|i as u32).collect();
    let loose_geom_start=cache.num_subdiv_loops;
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.edges[i as usize];
        let start=loose_geom_start+pos*verts_per_edge;
        let end=start+verts_per_edge-1;
        data.push(if show_vert_mesh(mr,edge[0] as usize){start as u32}else{RESTART_INDEX});
        data.push(if show_vert_mesh(mr,edge[1] as usize){end as u32}else{RESTART_INDEX});
    }
    let loose_verts_start=loose_geom_start+loose_edge_verts_num;
    for &pos in &visible_loose{data.push((loose_verts_start+pos) as u32);}
    let mut ibo=IndexBuf::new("points",data,max_index);
    ibo.uses_restart=true;
    ibo
}
pub fn extract_points_subdiv_bmesh(mr:&MeshRenderData,cache:&SubdivCache)->IndexBuf{
    let verts_per_edge=cache.verts_per_coarse_edge;
    let loose_edge_verts_num=verts_per_edge*mr.loose_edges.len();
    let show=|v:usize|!mr.bm_vert_hidden.get(v).copied().unwrap_or(false);
    let visible_corners:Vec<usize>=cache.verts_orig_index.iter().enumerate()
        .filter(|&(_,&v)|v!=-1 && show(v as usize)).map(|(i,_)|i).collect();
    let visible_loose:Vec<usize>=mr.loose_verts.iter().enumerate()
        .filter(|&(_,&v)|show(v as usize)).map(|(pos,_)|pos).collect();
    let max_index=cache.num_subdiv_loops+loose_edge_verts_num+mr.loose_verts.len();
    let mut data:Vec<u32>=visible_corners.iter().map(|&i|i as u32).collect();
    let loose_geom_start=cache.num_subdiv_loops;
    for (pos,&i) in mr.loose_edges.iter().enumerate(){
        let edge=mr.edges[i as usize];
        let start=loose_geom_start+pos*verts_per_edge;
        let end=start+verts_per_edge-1;
        data.push(if show(edge[0] as usize){start as u32}else{RESTART_INDEX});
        data.push(if show(edge[1] as usize){end as u32}else{RESTART_INDEX});
    }
    let loose_verts_start=loose_geom_start+loose_edge_verts_num;
    for &pos in &visible_loose{data.push((loose_verts_start+pos) as u32);}
    let mut ibo=IndexBuf::new("points",data,max_index);
    ibo.uses_restart=true;
    ibo
}
pub fn extract_points_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->IndexBuf{
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_points_subdiv_mesh(mr,cache)
    } else { extract_points_subdiv_bmesh(mr,cache) }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn mesh_points_dedupe(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            verts_num:3,corners_num:4,corner_verts:vec![0,1,2,1],..Default::default()};
        assert_eq!(extract_points(&mr).indices,vec![0,1,2]);
    }
    #[test] fn hidden_vert_compressed(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            verts_num:3,corners_num:3,corner_verts:vec![0,1,2],
            hide_vert:vec![false,true,false],..Default::default()};
        assert_eq!(extract_points(&mr).indices,vec![0,2]);
    }
    #[test] fn subdiv_restart_for_hidden_loose(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            edges:vec![[0,1]],hide_vert:vec![true,false],loose_edges:vec![0],
            ..Default::default()};
        let cache=SubdivCache{num_subdiv_loops:4,verts_per_coarse_edge:3,
            verts_orig_index:vec![-1;4]};
        let ibo=extract_points_subdiv(&mr,&cache);
        assert_eq!(ibo.indices,vec![RESTART_INDEX,6]);
        assert!(ibo.uses_restart);
    }
}

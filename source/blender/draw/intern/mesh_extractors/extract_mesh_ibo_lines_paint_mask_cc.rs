//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines_paint_mask.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines_paint_mask.cc";
pub const ORIGINAL_LINES: u32 = 162;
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

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub edges_num:usize,pub corners_num:usize,
    pub face_offsets:Vec<i32>,pub corner_edges:Vec<i32>,
    pub select_poly:Vec<bool>,pub hide_edge:Vec<bool>,
    pub orig_index_edge:Option<Vec<i32>>,pub loose_edges:Vec<i32>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_quads:usize,pub num_subdiv_loops:usize,
    pub subdiv_loop_face_index:Vec<i32>,pub subdiv_loop_subdiv_edge_index:Vec<i32>,
    pub edges_per_coarse_edge:usize,
}
pub fn count_selected_faces_per_edge(mr:&MeshRenderData)->Vec<u8>{
    let mut counts=vec![0u8;mr.edges_num];
    for edge in 0..mr.edges_num{
        let hidden=mr.hide_edge.get(edge).copied().unwrap_or(false)
            || mr.orig_index_edge.as_ref().map(|o|o[edge]==ORIGINDEX_NONE).unwrap_or(false);
        counts[edge]=if hidden{2}else{0};
    }
    for &e in &mr.loose_edges{counts[e as usize]=2;}
    if mr.select_poly.is_empty(){return counts;}
    for face in 0..mr.face_offsets.len()-1{
        if !mr.select_poly.get(face).copied().unwrap_or(false){continue;}
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        for corner in range{
            let edge=mr.corner_edges[corner] as usize;
            if counts[edge]<2{counts[edge]+=1;}
        }
    }
    counts
}
pub fn selected_faces_num_to_write(select_poly:&[bool],face:usize)->u8{
    if select_poly.get(face).copied().unwrap_or(false){1}else{0}}
fn ranked(counts:&[u8])->(Vec<i32>,usize){
    let mut map=vec![-1i32;counts.len()]; let mut n=0;
    for (i,&c) in counts.iter().enumerate(){if c<2{map[i]=n as i32;n+=1;}}
    (map,n)
}
pub fn extract_lines_paint_mask(mr:&MeshRenderData)->IndexBuf{
    let counts=count_selected_faces_per_edge(mr);
    let (edge_to_ibo,visible)=ranked(&counts);
    let mut data=vec![[0u32;2];visible];
    let all_visible=visible==mr.edges_num;
    for face in 0..mr.face_offsets.len()-1{
        let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
        let write_num=selected_faces_num_to_write(&mr.select_poly,face);
        for corner in range.clone(){
            let edge=mr.corner_edges[corner] as usize;
            if counts[edge]==write_num{
                let ibo_index=if all_visible{edge}else{edge_to_ibo[edge] as usize};
                data[ibo_index]=edge_from_corners(&range,corner);
            }
        }
    }
    IndexBuf::new("lines",data.iter().flat_map(|p|p.iter().copied()).collect(),mr.corners_num)
}
pub fn extract_lines_paint_mask_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->IndexBuf{
    let edges_per_edge=cache.edges_per_coarse_edge;
    if cache.num_subdiv_quads==0{
        return IndexBuf::new("lines",Vec::new(),cache.num_subdiv_loops);
    }
    let counts=count_selected_faces_per_edge(mr);
    let (edge_to_ibo,visible)=ranked(&counts);
    let mut data=vec![[0u32;2];visible*edges_per_edge];
    let base_num=mr.edges_num*edges_per_edge;
    for q in 0..cache.num_subdiv_quads{
        let coarse_face=cache.subdiv_loop_face_index[q*4] as usize;
        let write_num=selected_faces_num_to_write(&mr.select_poly,coarse_face);
        let range=q*4..q*4+4;
        for corner in range.clone(){
            let subdiv_edge=cache.subdiv_loop_subdiv_edge_index[corner] as usize;
            if subdiv_edge>=base_num{continue;}
            let coarse_edge=subdiv_edge/edges_per_edge;
            if counts[coarse_edge]==write_num{
                let ibo_index=edge_to_ibo[coarse_edge] as usize*edges_per_edge
                    + subdiv_edge%edges_per_edge;
                data[ibo_index]=edge_from_corners(&range,corner);
            }
        }
    }
    IndexBuf::new("lines",data.iter().flat_map(|p|p.iter().copied()).collect(),
                  cache.num_subdiv_loops)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn interior_edge_hidden(){
        // Two quads sharing edge 1; both selected -> shared edge count 2.
        let mr=MeshRenderData{edges_num:7,corners_num:8,
            face_offsets:vec![0,4,8],corner_edges:vec![0,1,2,3,1,4,5,6],
            select_poly:vec![true,true],..Default::default()};
        let counts=count_selected_faces_per_edge(&mr);
        assert_eq!(counts[1],2);
        assert_eq!(extract_lines_paint_mask(&mr).indices.len(),12);
    }
    #[test] fn loose_and_hidden_start_at_two(){
        let mr=MeshRenderData{edges_num:3,face_offsets:vec![0],
            hide_edge:vec![true,false,false],loose_edges:vec![2],..Default::default()};
        assert_eq!(count_selected_faces_per_edge(&mr),vec![2,0,2]);
    }
}

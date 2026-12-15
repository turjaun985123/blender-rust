//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines.cc";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written-partial: subdiv line buffer build on device is a CPU stand-in";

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
    pub extract_type:Option<MeshExtractType>,
    pub edges_num:usize,pub corners_num:usize,
    pub face_offsets:Vec<i32>,pub corner_edges:Vec<i32>,pub edges:Vec<[i32;2]>,
    pub hide_edge:Vec<bool>,pub hide_unmapped_edges:bool,
    pub orig_index_edge:Option<Vec<i32>>,pub orig_hide_edge:Vec<bool>,
    pub loose_edges:Vec<i32>,
    pub optimal_display_edges:Vec<bool>,
    pub has_bmesh:bool,
    pub bm_edge_hidden:Vec<bool>,pub bm_edge_first_loop:Vec<i32>,pub bm_totedge:usize,
    pub bm_orig_edge_hidden:Vec<Option<bool>>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub edges_per_coarse_edge:usize,
    pub verts_per_coarse_edge:usize,
}
pub fn calc_mesh_edge_visibility(mr:&MeshRenderData,mask:&[usize])->Vec<usize>{
    mask.iter().copied().filter(|&e|{
        if !mr.optimal_display_edges.is_empty()
            && !mr.optimal_display_edges.get(e).copied().unwrap_or(false){return false;}
        if mr.hide_edge.get(e).copied().unwrap_or(false){return false;}
        if mr.hide_unmapped_edges{
            if let Some(orig)=&mr.orig_index_edge{
                if orig[e]==ORIGINDEX_NONE{return false;}
            }
        }
        true}).collect()
}
pub fn fill_loose_lines_ibo(corners_num:usize,loose_total:usize,visible:&[usize],
                            data:&mut [[u32;2]]){
    let loose_start=corners_num as u32;
    if visible.len()==loose_total{
        for (i,pair) in data.iter_mut().enumerate(){
            *pair=[loose_start+(i*2) as u32,loose_start+(i*2+1) as u32];
        }
    } else {
        for (pos,&i) in visible.iter().enumerate(){
            data[pos]=[loose_start+(i*2) as u32,loose_start+(i*2+1) as u32];
        }
    }
}
pub fn calc_visible_loose_edge_indices(mr:&MeshRenderData)->Vec<usize>{
    mr.loose_edges.iter().enumerate().filter(|&(_, &e)|{
        let e=e as usize;
        if mr.hide_edge.get(e).copied().unwrap_or(false){return false;}
        if mr.hide_unmapped_edges{
            if let Some(orig)=&mr.orig_index_edge{
                if orig[e]==ORIGINDEX_NONE{return false;}
            }
        }
        true}).map(|(pos,_)|pos).collect()
}
pub struct LinesResult{pub lines:Option<IndexBuf>,pub lines_loose:Option<IndexBuf>,
                       pub no_loose_wire:bool}
fn subrange(ibo:&IndexBuf,start:usize,len:usize)->IndexBuf{
    IndexBuf::new("lines",ibo.indices[start..start+len].to_vec(),ibo.index_max)}
fn finish(data:Vec<[u32;2]>,max_index:usize,non_loose:usize,loose:usize,
          want_lines:bool,want_loose:bool,no_loose_wire:bool)->LinesResult{
    let flat:Vec<u32>=data.iter().flat_map(|p|p.iter().copied()).collect();
    let full=IndexBuf::new("lines",flat,max_index);
    LinesResult{
        lines_loose:if want_loose{Some(subrange(&full,non_loose*2,loose*2))}else{None},
        lines:if want_lines{Some(full)}else{None},
        no_loose_wire}
}
pub fn extract_lines_mesh(mr:&MeshRenderData,want_lines:bool,want_loose:bool)->LinesResult{
    let visible_loose=calc_visible_loose_edge_indices(mr);
    let max_index=mr.corners_num+mr.loose_edges.len()*2;
    let no_loose_wire=visible_loose.is_empty();
    if want_loose && !want_lines{
        let mut data=vec![[0u32;2];visible_loose.len()];
        fill_loose_lines_ibo(mr.corners_num,mr.loose_edges.len(),&visible_loose,&mut data);
        let flat=data.iter().flat_map(|p|p.iter().copied()).collect();
        return LinesResult{lines:None,no_loose_wire,
            lines_loose:Some(IndexBuf::new("lines",flat,max_index))};
    }
    let loose_set:std::collections::HashSet<i32>=mr.loose_edges.iter().copied().collect();
    let non_loose:Vec<usize>=(0..mr.edges_num)
        .filter(|e|!loose_set.contains(&(*e as i32))).collect();
    let visible_non_loose=calc_mesh_edge_visibility(mr,&non_loose);
    let mut data=vec![[0u32;2];visible_non_loose.len()+visible_loose.len()];
    if visible_non_loose.len()==mr.edges_num{
        for face in 0..mr.face_offsets.len()-1{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range.clone(){
                data[mr.corner_edges[corner] as usize]=edge_from_corners(&range,corner);
            }
        }
    } else if !visible_non_loose.is_empty(){
        let mut rank=vec![-1i32;mr.edges_num];
        for (pos,&e) in visible_non_loose.iter().enumerate(){rank[e]=pos as i32;}
        for face in 0..mr.face_offsets.len()-1{
            let range=mr.face_offsets[face] as usize..mr.face_offsets[face+1] as usize;
            for corner in range.clone(){
                let ibo=rank[mr.corner_edges[corner] as usize];
                if ibo!=-1{data[ibo as usize]=edge_from_corners(&range,corner);}
            }
        }
    }
    let n=visible_non_loose.len();
    fill_loose_lines_ibo(mr.corners_num,mr.loose_edges.len(),&visible_loose,&mut data[n..]);
    finish(data,max_index,n,visible_loose.len(),want_lines,want_loose,no_loose_wire)
}
pub fn extract_lines_bmesh(mr:&MeshRenderData,want_lines:bool,want_loose:bool)->LinesResult{
    let visible_loose:Vec<usize>=mr.loose_edges.iter().enumerate()
        .filter(|&(_,&e)|!mr.bm_edge_hidden.get(e as usize).copied().unwrap_or(false))
        .map(|(pos,_)|pos).collect();
    let max_index=mr.corners_num+mr.loose_edges.len()*2;
    let no_loose_wire=visible_loose.is_empty();
    if want_loose && !want_lines{
        let mut data=vec![[0u32;2];visible_loose.len()];
        fill_loose_lines_ibo(mr.corners_num,mr.loose_edges.len(),&visible_loose,&mut data);
        let flat=data.iter().flat_map(|p|p.iter().copied()).collect();
        return LinesResult{lines:None,no_loose_wire,
            lines_loose:Some(IndexBuf::new("lines",flat,max_index))};
    }
    let loose_set:std::collections::HashSet<i32>=mr.loose_edges.iter().copied().collect();
    let visible_non_loose:Vec<usize>=(0..mr.bm_totedge)
        .filter(|e|!loose_set.contains(&(*e as i32)))
        .filter(|&e|!mr.bm_edge_hidden.get(e).copied().unwrap_or(false)).collect();
    let mut data=vec![[0u32;2];visible_non_loose.len()+visible_loose.len()];
    for (pos,&e) in visible_non_loose.iter().enumerate(){
        let first=mr.bm_edge_first_loop[e] as u32;
        // Next loop index supplied by caller convention: first+1 within face
        // is not generally true; bm_edge_first_loop stores pairs flattened
        // as [first,next] when length is 2*totedge.
        let next=if mr.bm_edge_first_loop.len()==mr.bm_totedge*2{
            mr.bm_edge_first_loop[e*2+1] as u32}else{first+1};
        let first=if mr.bm_edge_first_loop.len()==mr.bm_totedge*2{
            mr.bm_edge_first_loop[e*2] as u32}else{first};
        data[pos]=[first,next];
    }
    let n=visible_non_loose.len();
    fill_loose_lines_ibo(mr.corners_num,mr.loose_edges.len(),&visible_loose,&mut data[n..]);
    finish(data,max_index,n,visible_loose.len(),want_lines,want_loose,no_loose_wire)
}
pub fn extract_lines(mr:&MeshRenderData,want_lines:bool,want_loose:bool)->LinesResult{
    if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_lines_mesh(mr,want_lines,want_loose)
    } else { extract_lines_bmesh(mr,want_lines,want_loose) }
}

// Subdiv loose-edge hide flags.
pub fn fill_loose_edge_hide_flags_subdiv(mr:&MeshRenderData,edges_per_edge:usize)
    -> Vec<u32>{
    let mut flags=vec![0u32;mr.loose_edges.len()*edges_per_edge];
    let value_for=|edge:i32|->bool{
        if mr.extract_type==Some(MeshExtractType::BMesh){
            mr.bm_edge_hidden.get(edge as usize).copied().unwrap_or(false)
        } else if mr.has_bmesh && mr.hide_unmapped_edges && mr.orig_index_edge.is_some(){
            mr.bm_orig_edge_hidden.get(edge as usize).copied().flatten().unwrap_or(true)
        } else if mr.hide_unmapped_edges && mr.orig_index_edge.is_some(){
            let orig=mr.orig_index_edge.as_ref().unwrap()[edge as usize];
            orig==ORIGINDEX_NONE
                || mr.orig_hide_edge.get(orig.max(0) as usize).copied().unwrap_or(false)
        } else {
            if mr.hide_edge.is_empty(){return false;}
            // Note upstream quirk: unmapped edges report visible here.
            if mr.hide_unmapped_edges{
                if let Some(orig)=&mr.orig_index_edge{
                    if orig[edge as usize]==ORIGINDEX_NONE{return false;}
                }
            }
            mr.hide_edge.get(edge as usize).copied().unwrap_or(false)
        }
    };
    for (i,&edge) in mr.loose_edges.iter().enumerate(){
        let v=value_for(edge) as u32;
        for f in &mut flags[i*edges_per_edge..(i+1)*edges_per_edge]{*f=v;}
    }
    flags
}
pub fn subdiv_loose_edges_num(mr:&MeshRenderData,cache:&SubdivCache)->usize{
    mr.loose_edges.len()*cache.edges_per_coarse_edge}
pub fn extract_lines_subdiv(cache:&SubdivCache,mr:&MeshRenderData,
                            want_lines:bool,want_loose:bool)->LinesResult{
    let loose_size=subdiv_loose_edges_num(mr,cache)*2;
    let no_loose_wire=loose_size==0;
    let hide=fill_loose_edge_hide_flags_subdiv(mr,cache.edges_per_coarse_edge);
    let loose_indices:Vec<u32>=(0..subdiv_loose_edges_num(mr,cache))
        .flat_map(|i|{
            let start=(cache.num_subdiv_loops+i*2) as u32;
            if hide.get(i).copied().unwrap_or(0)!=0{vec![start,start]}
            else{vec![start,start+1]}
        }).collect();
    if want_loose && !want_lines{
        return LinesResult{lines:None,no_loose_wire,
            lines_loose:Some(IndexBuf::new("lines",loose_indices,
                cache.num_subdiv_loops+loose_size))};
    }
    let non_loose_size=cache.num_subdiv_loops*2;
    // Device-built upstream: each subdiv corner starts a line to its next.
    let mut indices:Vec<u32>=Vec::with_capacity(non_loose_size+loose_size);
    for q in 0..cache.num_subdiv_loops/4{
        let range=q*4..q*4+4;
        for corner in range.clone(){indices.extend(edge_from_corners(&range,corner));}
    }
    indices.extend(loose_indices);
    let full=IndexBuf::new("lines",indices,cache.num_subdiv_loops+loose_size);
    LinesResult{
        lines_loose:if want_loose{Some(subrange(&full,non_loose_size,loose_size))}else{None},
        lines:Some(full),no_loose_wire}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn mesh_lines_and_loose(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            edges_num:5,corners_num:4,face_offsets:vec![0,4],
            corner_edges:vec![0,1,2,3],loose_edges:vec![4],..Default::default()};
        let r=extract_lines(&mr,true,true);
        assert!(!r.no_loose_wire);
        assert_eq!(r.lines_loose.unwrap().indices,vec![4,5]);
        assert_eq!(r.lines.unwrap().indices.len(),10);
    }
    #[test] fn hidden_edge_filtered(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            edges_num:4,corners_num:4,face_offsets:vec![0,4],
            corner_edges:vec![0,1,2,3],hide_edge:vec![false,true,false,false],
            ..Default::default()};
        assert_eq!(extract_lines(&mr,true,false).lines.unwrap().indices.len(),6);
    }
}

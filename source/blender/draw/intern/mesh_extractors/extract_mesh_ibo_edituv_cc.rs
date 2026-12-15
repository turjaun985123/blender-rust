//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_edituv.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_edituv.cc";
pub const ORIGINAL_LINES: u32 = 848;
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
pub fn poly_to_tri_count(faces:usize,corners:usize)->usize{
    corners.saturating_sub(2*faces)}

pub const UV_FLAG_SELECT_SYNC:i32=1<<0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i8)]
pub enum UvExtractionMode{Edit=0,Selection=1,All=2}

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub faces_num:usize,pub corners_num:usize,pub edges_num:usize,pub verts_num:usize,
    pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub corner_edges:Vec<i32>,
    pub corner_tris:Vec<[i32;3]>,
    pub hide_poly:Vec<bool>,pub select_poly:Vec<bool>,
    pub orig_index_face:Option<Vec<i32>>,pub orig_index_edge:Option<Vec<i32>>,
    pub orig_index_vert:Option<Vec<i32>>,
    pub orig_hide_poly:Vec<bool>,pub orig_select_poly:Vec<bool>,
    pub has_bmesh:bool,pub is_edit_mode:bool,pub uv_flag:i32,
    pub use_subsurf_fdots:bool,pub facedot_tags:Vec<bool>,
    /// BMesh face state and loop triangles (corner indices).
    pub bm_face_hidden:Vec<bool>,pub bm_face_select:Vec<bool>,
    pub bm_face_offsets:Vec<i32>,pub bm_looptris:Vec<[i32;3]>,
    pub bm_totface:usize,
}
impl MeshRenderData{
    pub fn face_range(&self,f:usize)->std::ops::Range<usize>{
        self.face_offsets[f] as usize..self.face_offsets[f+1] as usize}
    pub fn sync_selection(&self,edit_uvs:bool)->bool{
        edit_uvs && self.uv_flag & UV_FLAG_SELECT_SYNC!=0}
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub num_subdiv_quads:usize,
    pub subdiv_loop_face_index:Vec<i32>,
    pub edges_orig_index:Vec<i32>,pub verts_orig_index:Vec<i32>,
}
pub fn skip_bm_face(mr:&MeshRenderData,face:usize,sync_selection:bool)->bool{
    if mr.bm_face_hidden.get(face).copied().unwrap_or(false){return true;}
    if !sync_selection && !mr.bm_face_select.get(face).copied().unwrap_or(false){return true;}
    false
}
fn orig_face(mr:&MeshRenderData,face:usize)->i32{
    mr.orig_index_face.as_ref().map(|o|o[face]).unwrap_or(ORIGINDEX_NONE)}
pub fn calc_face_visibility_mapped_bmesh(mr:&MeshRenderData,sync:bool)->Vec<usize>{
    (0..mr.faces_num).filter(|&f|{
        let o=orig_face(mr,f);
        // Without an orig layer the evaluated face is its own original in
        // the mapped-bmesh path only when indices exist; mirror upstream:
        // bm_original_face_get returns null for ORIGINDEX_NONE.
        o!=ORIGINDEX_NONE && !skip_bm_face(mr,o as usize,sync)
    }).collect()
}
pub fn calc_face_visibility_mapped_mesh(mr:&MeshRenderData,sync:bool)->Vec<usize>{
    (0..mr.faces_num).filter(|&f|{
        let o=orig_face(mr,f);
        if o==ORIGINDEX_NONE{return false;}
        let o=o as usize;
        if mr.orig_hide_poly.get(o).copied().unwrap_or(false){return false;}
        if !sync{return mr.orig_select_poly.get(o).copied().unwrap_or(false);}
        true
    }).collect()
}
pub fn calc_subdiv_quad_visibility(mr:&MeshRenderData,cache:&SubdivCache,
                                   visible_faces:&[usize])->Vec<usize>{
    let mut face_visible=vec![false;mr.faces_num];
    for &f in visible_faces{face_visible[f]=true;}
    (0..cache.num_subdiv_quads).filter(|&q|{
        face_visible[cache.subdiv_loop_face_index[q*4] as usize]}).collect()
}
fn face_triangles_range(offsets:&[i32],face:usize)->std::ops::Range<usize>{
    // Triangles of a face start after all previous faces' triangles.
    let start=poly_to_tri_count(face,offsets[face] as usize);
    let len=(offsets[face+1]-offsets[face]-2).max(0) as usize;
    start..start+len
}
pub fn build_bmesh_face_offsets(mr:&MeshRenderData)->Vec<i32>{mr.bm_face_offsets.clone()}

fn tris_from_selection(corner_tris:&[[i32;3]],offsets:&[i32],selection:&[usize],
                       corners_num:usize)->IndexBuf{
    let total_faces=offsets.len()-1;
    if selection.len()==total_faces{
        let idx:Vec<u32>=corner_tris.iter().flat_map(|t|t.iter().map(|&x|x as u32)).collect();
        return IndexBuf::new("tris",idx,corners_num);
    }
    let mut idx=Vec::new();
    for &face in selection{
        for t in face_triangles_range(offsets,face){
            idx.extend(corner_tris[t].iter().map(|&x|x as u32));
        }
    }
    IndexBuf::new("tris",idx,corners_num)
}
pub fn extract_edituv_tris_bmesh(mr:&MeshRenderData,sync:bool)->IndexBuf{
    let selection:Vec<usize>=(0..mr.bm_totface)
        .filter(|&f|!skip_bm_face(mr,f,sync)).collect();
    tris_from_selection(&mr.bm_looptris,&mr.bm_face_offsets,&selection,mr.corners_num)
}
pub fn build_tris_from_face_selection(mr:&MeshRenderData,selection:&[usize])->IndexBuf{
    tris_from_selection(&mr.corner_tris,&mr.face_offsets,selection,mr.corners_num)
}
pub fn extract_edituv_tris_mesh(mr:&MeshRenderData,sync:bool)->IndexBuf{
    let selection:Vec<usize>=(0..mr.faces_num).filter(|&f|{
        if mr.hide_poly.get(f).copied().unwrap_or(false){return false;}
        if !sync && !mr.select_poly.is_empty()
            && !mr.select_poly.get(f).copied().unwrap_or(false){return false;}
        true}).collect();
    build_tris_from_face_selection(mr,&selection)
}
pub fn extract_edituv_tris(mr:&MeshRenderData,edit_uvs:bool)->IndexBuf{
    let sync=mr.sync_selection(edit_uvs);
    if mr.extract_type==Some(MeshExtractType::BMesh){
        extract_edituv_tris_bmesh(mr,sync)
    } else if mr.has_bmesh {
        build_tris_from_face_selection(mr,&calc_face_visibility_mapped_bmesh(mr,sync))
    } else if mr.is_edit_mode {
        build_tris_from_face_selection(mr,&calc_face_visibility_mapped_mesh(mr,sync))
    } else {
        extract_edituv_tris_mesh(mr,sync)
    }
}
pub fn build_tris_from_subdiv_quad_selection(cache:&SubdivCache,selection:&[usize])->IndexBuf{
    let mut idx=Vec::with_capacity(selection.len()*6);
    for &q in selection{
        let s=(q*4) as u32;
        idx.extend([s,s+1,s+2,s,s+2,s+3]);
    }
    IndexBuf::new("tris",idx,cache.num_subdiv_loops)
}
pub fn extract_edituv_tris_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->IndexBuf{
    let sync=mr.uv_flag & UV_FLAG_SELECT_SYNC!=0;
    if mr.extract_type==Some(MeshExtractType::BMesh){
        let selection:Vec<usize>=(0..cache.num_subdiv_quads).filter(|&q|{
            !skip_bm_face(mr,cache.subdiv_loop_face_index[q*4] as usize,sync)}).collect();
        build_tris_from_subdiv_quad_selection(cache,&selection)
    } else if mr.is_edit_mode && !mr.has_bmesh {
        let vis=calc_face_visibility_mapped_mesh(mr,sync);
        build_tris_from_subdiv_quad_selection(cache,
            &calc_subdiv_quad_visibility(mr,cache,&vis))
    } else {
        let vis=calc_face_visibility_mapped_bmesh(mr,sync);
        build_tris_from_subdiv_quad_selection(cache,
            &calc_subdiv_quad_visibility(mr,cache,&vis))
    }
}

// Lines
pub fn extract_edituv_lines_bmesh(mr:&MeshRenderData,sync:bool)->IndexBuf{
    let mut idx=Vec::new();
    for face in 0..mr.bm_totface{
        if skip_bm_face(mr,face,sync){continue;}
        let range=mr.bm_face_offsets[face] as usize..mr.bm_face_offsets[face+1] as usize;
        for corner in range.clone(){idx.extend(edge_from_corners(&range,corner));}
    }
    IndexBuf::new("lines",idx,mr.corners_num)
}
pub fn build_lines_from_face_selection(mr:&MeshRenderData,selection:&[usize])->IndexBuf{
    let mut idx=Vec::new();
    for &face in selection{
        let range=mr.face_range(face);
        for corner in range.clone(){
            if let Some(orig)=&mr.orig_index_edge{
                if orig[mr.corner_edges[corner] as usize]==ORIGINDEX_NONE{continue;}
            }
            idx.extend(edge_from_corners(&range,corner));
        }
    }
    IndexBuf::new("lines",idx,mr.corners_num)
}
pub fn extract_edituv_lines_mesh(mr:&MeshRenderData,sync:bool)->IndexBuf{
    let selection:Vec<usize>=(0..mr.faces_num).filter(|&f|{
        if mr.hide_poly.get(f).copied().unwrap_or(false){return false;}
        if !sync{
            if mr.select_poly.is_empty(){return false;}
            if !mr.select_poly.get(f).copied().unwrap_or(false){return false;}
        }
        true}).collect();
    build_lines_from_face_selection(mr,&selection)
}
fn sync_for_mode(mr:&MeshRenderData,mode:UvExtractionMode)->bool{
    match mode{
        UvExtractionMode::All=>true,
        UvExtractionMode::Edit=>mr.uv_flag & UV_FLAG_SELECT_SYNC!=0,
        UvExtractionMode::Selection=>false,
    }
}
pub fn extract_edituv_lines(mr:&MeshRenderData,mode:UvExtractionMode)->IndexBuf{
    let sync=sync_for_mode(mr,mode);
    if mr.extract_type==Some(MeshExtractType::BMesh){
        extract_edituv_lines_bmesh(mr,sync)
    } else if mr.has_bmesh {
        build_lines_from_face_selection(mr,&calc_face_visibility_mapped_bmesh(mr,sync))
    } else if mr.is_edit_mode {
        build_lines_from_face_selection(mr,&calc_face_visibility_mapped_mesh(mr,sync))
    } else {
        extract_edituv_lines_mesh(mr,sync)
    }
}
pub fn build_lines_from_subdiv_quad_selection(cache:&SubdivCache,selection:&[usize])->IndexBuf{
    let mut idx=Vec::new();
    for &q in selection{
        let range=q*4..q*4+4;
        for corner in range.clone(){
            if cache.edges_orig_index[corner]==-1{continue;}
            idx.extend(edge_from_corners(&range,corner));
        }
    }
    IndexBuf::new("lines",idx,cache.num_subdiv_loops)
}
pub fn extract_edituv_lines_subdiv(mr:&MeshRenderData,cache:&SubdivCache,
                                   mode:UvExtractionMode)->IndexBuf{
    let sync=sync_for_mode(mr,mode);
    if mr.extract_type==Some(MeshExtractType::BMesh){
        let selection:Vec<usize>=(0..cache.num_subdiv_quads).filter(|&q|{
            !skip_bm_face(mr,cache.subdiv_loop_face_index[q*4] as usize,sync)}).collect();
        build_lines_from_subdiv_quad_selection(cache,&selection)
    } else if mr.has_bmesh {
        // Mapped BMesh: coarse face through orig index layer.
        let selection:Vec<usize>=(0..cache.num_subdiv_quads).filter(|&q|{
            let coarse=cache.subdiv_loop_face_index[q*4] as usize;
            let orig=mr.orig_index_face.as_ref().map(|o|o[coarse]).unwrap_or(coarse as i32);
            orig!=ORIGINDEX_NONE && !skip_bm_face(mr,orig as usize,sync)}).collect();
        build_lines_from_subdiv_quad_selection(cache,&selection)
    } else if mr.is_edit_mode {
        let vis=calc_face_visibility_mapped_mesh(mr,sync);
        build_lines_from_subdiv_quad_selection(cache,
            &calc_subdiv_quad_visibility(mr,cache,&vis))
    } else {
        let selection:Vec<usize>=(0..cache.num_subdiv_quads).filter(|&q|{
            let coarse=cache.subdiv_loop_face_index[q*4] as usize;
            if mr.hide_poly.get(coarse).copied().unwrap_or(false){return false;}
            if !sync && !mr.select_poly.get(coarse).copied().unwrap_or(false){return false;}
            true}).collect();
        build_lines_from_subdiv_quad_selection(cache,&selection)
    }
}

// Points
pub fn add_points_from_face_selection(mr:&MeshRenderData,selection:&[usize],idx:&mut Vec<u32>){
    for &face in selection{
        for corner in mr.face_range(face){
            if let Some(orig)=&mr.orig_index_vert{
                if orig[mr.corner_verts[corner] as usize]==ORIGINDEX_NONE{continue;}
            }
            idx.push(corner as u32);
        }
    }
}
pub fn extract_edituv_points(mr:&MeshRenderData)->IndexBuf{
    let sync=mr.uv_flag & UV_FLAG_SELECT_SYNC!=0;
    let mut idx=Vec::new();
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for face in 0..mr.bm_totface{
            if skip_bm_face(mr,face,sync){continue;}
            for corner in mr.bm_face_offsets[face]..mr.bm_face_offsets[face+1]{
                idx.push(corner as u32);
            }
        }
    } else if mr.is_edit_mode && !mr.has_bmesh {
        add_points_from_face_selection(mr,&calc_face_visibility_mapped_mesh(mr,sync),&mut idx);
    } else {
        add_points_from_face_selection(mr,&calc_face_visibility_mapped_bmesh(mr,sync),&mut idx);
    }
    IndexBuf::new("points",idx,mr.corners_num)
}
pub fn add_points_from_subdiv_quad_selection(cache:&SubdivCache,selection:&[usize],
                                             idx:&mut Vec<u32>){
    for &q in selection{
        for corner in q*4..q*4+4{
            if cache.verts_orig_index[corner]==-1{continue;}
            idx.push(corner as u32);
        }
    }
}
pub fn extract_edituv_points_subdiv(mr:&MeshRenderData,cache:&SubdivCache)->IndexBuf{
    let sync=mr.uv_flag & UV_FLAG_SELECT_SYNC!=0;
    let mut idx=Vec::new();
    if mr.extract_type==Some(MeshExtractType::BMesh){
        for q in 0..cache.num_subdiv_quads{
            let coarse=cache.subdiv_loop_face_index[q*4] as usize;
            if skip_bm_face(mr,coarse,sync){continue;}
            add_points_from_subdiv_quad_selection(cache,&[q],&mut idx);
        }
    } else if mr.is_edit_mode && !mr.has_bmesh {
        let vis=calc_face_visibility_mapped_mesh(mr,sync);
        add_points_from_subdiv_quad_selection(cache,
            &calc_subdiv_quad_visibility(mr,cache,&vis),&mut idx);
    } else {
        let vis=calc_face_visibility_mapped_bmesh(mr,sync);
        add_points_from_subdiv_quad_selection(cache,
            &calc_subdiv_quad_visibility(mr,cache,&vis),&mut idx);
    }
    IndexBuf::new("points",idx,cache.num_subdiv_loops)
}

// Face dots
pub fn build_face_dots_from_face_selection(mr:&MeshRenderData,selection:&[usize])->IndexBuf{
    let visible:Vec<usize>=if mr.use_subsurf_fdots{
        selection.iter().copied().filter(|&f|{
            mr.face_range(f).any(|c|mr.facedot_tags
                .get(mr.corner_verts[c] as usize).copied().unwrap_or(false))
        }).collect()
    } else { selection.to_vec() };
    IndexBuf::new("points",visible.iter().map(|&f|f as u32).collect(),mr.faces_num)
}
pub fn extract_edituv_face_dots(mr:&MeshRenderData)->IndexBuf{
    let sync=mr.uv_flag & UV_FLAG_SELECT_SYNC!=0;
    if mr.extract_type==Some(MeshExtractType::BMesh){
        let visible:Vec<u32>=(0..mr.bm_totface)
            .filter(|&f|!skip_bm_face(mr,f,sync)).map(|f|f as u32).collect();
        IndexBuf::new("points",visible,mr.bm_totface)
    } else if mr.is_edit_mode && !mr.has_bmesh {
        build_face_dots_from_face_selection(mr,&calc_face_visibility_mapped_mesh(mr,sync))
    } else {
        build_face_dots_from_face_selection(mr,&calc_face_visibility_mapped_bmesh(mr,sync))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad()->MeshRenderData{MeshRenderData{
        extract_type:Some(MeshExtractType::Mesh),faces_num:1,corners_num:4,
        face_offsets:vec![0,4],corner_verts:vec![0,1,2,3],corner_edges:vec![0,1,2,3],
        corner_tris:vec![[0,1,2],[0,2,3]],uv_flag:UV_FLAG_SELECT_SYNC,
        ..Default::default()}}
    #[test] fn tris_and_lines() {
        let mr=quad();
        assert_eq!(extract_edituv_tris(&mr,true).indices,vec![0,1,2,0,2,3]);
        assert_eq!(extract_edituv_lines(&mr,UvExtractionMode::All).indices.len(),8);
        assert_eq!(extract_edituv_points(&mr).indices.len(),0); // mapped path, no orig
    }
    #[test] fn hidden_face_skipped() {
        let mut mr=quad(); mr.hide_poly=vec![true];
        assert!(extract_edituv_tris_mesh(&mr,true).indices.is_empty());
    }
    #[test] fn subdiv_quad_tris() {
        let cache=SubdivCache{num_subdiv_loops:4,num_subdiv_quads:1,
            subdiv_loop_face_index:vec![0;4],edges_orig_index:vec![0;4],
            verts_orig_index:vec![0;4]};
        assert_eq!(build_tris_from_subdiv_quad_selection(&cache,&[0]).indices,
                   vec![0,1,2,0,2,3]);
    }
}

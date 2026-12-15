//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh.hh";
pub const ORIGINAL_LINES: u32 = 527;
pub const STATUS: &str = "written-partial: declarations only in original; GPU/subdiv buffer types are local stand-ins";

pub const ORIGINDEX_NONE: i32 = -1;
pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub type Int2=[i32;2];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType { BMesh, Mesh }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshNormalDomain { Point, Face, Corner }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i8)]
pub enum UvExtractionMode { Edit=0, Selection=1, All=2 }

#[derive(Clone,Debug,Default)]
pub struct ToolSettings { pub uv_flag:i32, pub selectmode:i32 }
#[derive(Clone,Debug,Default)]
pub struct BMeshData {
    pub totvert:usize, pub totedge:usize, pub totface:usize, pub totloop:usize,
    pub vert_coords:Vec<Float3>, pub vert_normals:Vec<Float3>,
    pub face_normals:Vec<Float3>, pub loop_normals:Vec<Float3>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshData {
    pub verts_num:usize, pub edges_num:usize, pub faces_num:usize, pub corners_num:usize,
    pub has_edit_mesh:bool,
}

#[derive(Clone,Debug,Default)]
pub struct MeshRenderData {
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize, pub edges_num:usize, pub faces_num:usize, pub corners_num:usize,
    pub loose_edges_num:usize, pub loose_verts_num:usize, pub loose_indices_num:usize,
    pub corner_tris_num:usize, pub materials_num:usize,
    pub use_hide:bool, pub use_subsurf_fdots:bool, pub hide_unmapped_edges:bool,
    pub use_simplify_normals:bool, pub is_edit_mode:bool,
    pub toolsettings:Option<ToolSettings>,
    pub has_edit_mesh:bool, pub has_bmesh:bool, pub has_bmesh_wrapper:bool,
    pub bm_vert_coords:Vec<Float3>, pub bm_vert_normals:Vec<Float3>,
    pub bm_face_normals:Vec<Float3>, pub bm_loop_normals:Vec<Float3>,
    pub bm_free_normal_offset_vert:i32, pub bm_free_normal_offset_face:i32,
    pub bm_free_normal_offset_corner:i32,
    pub orig_index_vert:Option<Vec<i32>>, pub orig_index_edge:Option<Vec<i32>>,
    pub orig_index_face:Option<Vec<i32>>,
    pub edge_crease_ofs:i32, pub vert_crease_ofs:i32, pub bweight_ofs:i32,
    pub freestyle_edge_ofs:i32, pub freestyle_face_ofs:i32,
    pub mesh:Option<MeshData>, pub orig_editflag:i32,
    pub vert_positions:Vec<Float3>, pub edges:Vec<Int2>,
    pub face_offsets:Vec<i32>, pub corner_verts:Vec<i32>, pub corner_edges:Vec<i32>,
    pub eve_act:i32, pub eed_act:i32, pub efa_act:i32, pub efa_act_uv:i32,
    pub material_indices:Vec<i32>,
    pub normals_domain:Option<MeshNormalDomain>,
    pub face_normals:Vec<Float3>, pub corner_normals:Vec<Float3>,
    pub hide_vert:Vec<bool>, pub hide_edge:Vec<bool>, pub hide_poly:Vec<bool>,
    pub select_vert:Vec<bool>, pub select_edge:Vec<bool>, pub select_poly:Vec<bool>,
    pub sharp_faces:Vec<bool>,
    pub loose_verts:Vec<i32>, pub loose_edges:Vec<i32>,
    pub active_color_name:Option<String>, pub default_color_name:Option<String>,
    pub orig_mesh:Option<MeshData>,
    pub orig_select_vert:Vec<bool>, pub orig_select_edge:Vec<bool>,
    pub orig_select_poly:Vec<bool>, pub orig_hide_edge:Vec<bool>, pub orig_hide_poly:Vec<bool>,
    pub orig_act_vert:i32, pub orig_act_edge:i32, pub orig_act_face:i32,
}
impl MeshRenderData {
    pub fn face_range(&self, face:usize)->std::ops::Range<usize>{
        self.face_offsets[face] as usize..self.face_offsets[face+1] as usize
    }
}

pub fn editmesh_final_or_this<'a>(mesh:&'a MeshData, editmesh_eval_final:Option<&'a MeshData>)
    -> &'a MeshData {
    if mesh.has_edit_mesh {
        if let Some(final_mesh)=editmesh_eval_final { return final_mesh; }
    }
    mesh
}
pub fn orig_index_get(orig_index:Option<&[i32]>, index:usize)->i32{
    orig_index.map(|o|o[index]).unwrap_or(ORIGINDEX_NONE)
}
pub fn bm_original_face_get(mr:&MeshRenderData, idx:usize)->Option<i32>{
    let orig=orig_index_get(mr.orig_index_face.as_deref(),idx);
    if orig==ORIGINDEX_NONE{None}else{Some(orig)}
}
pub fn bm_original_edge_get(mr:&MeshRenderData, idx:usize)->Option<i32>{
    let orig=orig_index_get(mr.orig_index_edge.as_deref(),idx);
    if orig==ORIGINDEX_NONE{None}else{Some(orig)}
}
pub fn bm_original_vert_get(mr:&MeshRenderData, idx:usize)->Option<i32>{
    let orig=orig_index_get(mr.orig_index_vert.as_deref(),idx);
    if orig==ORIGINDEX_NONE{None}else{Some(orig)}
}
pub fn bm_vert_co_get(mr:&MeshRenderData, vert:usize, fallback:Float3)->Float3{
    if !mr.bm_vert_coords.is_empty(){mr.bm_vert_coords[vert]}else{fallback}
}
pub fn bm_vert_no_get(mr:&MeshRenderData, vert:usize, free_normal:Option<Float3>,
                      fallback:Float3)->Float3{
    if mr.bm_free_normal_offset_vert!=-1 {
        if let Some(n)=free_normal{return n;}
    }
    if !mr.bm_vert_normals.is_empty(){mr.bm_vert_normals[vert]}else{fallback}
}
pub fn bm_face_no_get(mr:&MeshRenderData, face:usize, free_normal:Option<Float3>,
                      fallback:Float3)->Float3{
    if mr.bm_free_normal_offset_face!=-1 {
        if let Some(n)=free_normal{return n;}
    }
    if !mr.bm_face_normals.is_empty(){mr.bm_face_normals[face]}else{fallback}
}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct EditLoopData{pub v_flag:u8,pub e_flag:u8,pub crease:u8,pub bweight:u8}
impl std::ops::BitOr for EditLoopData{
    type Output=Self;
    fn bitor(self,o:Self)->Self{Self{v_flag:self.v_flag|o.v_flag,e_flag:self.e_flag|o.e_flag,
        crease:self.crease|o.crease,bweight:self.bweight|o.bweight}}
}

pub fn face_corner_next(face:&std::ops::Range<usize>, corner:usize)->usize{
    if corner+1>=face.end{face.start}else{corner+1}
}
pub fn face_corner_prev(face:&std::ops::Range<usize>, corner:usize)->usize{
    if corner==face.start{face.end-1}else{corner-1}
}
pub fn edge_from_corners(face:&std::ops::Range<usize>, corner:usize)->[u32;2]{
    [corner as u32, face_corner_next(face,corner) as u32]
}
pub fn extract_mesh_loose_edge_data<T:Copy>(vert_data:&[T], edges:&[Int2],
                                            loose_edges:&[i32], gpu_data:&mut [T]){
    for (pos,&i) in loose_edges.iter().enumerate(){
        let edge=edges[i as usize];
        gpu_data[pos*2]=vert_data[edge[0] as usize];
        gpu_data[pos*2+1]=vert_data[edge[1] as usize];
    }
}

/// Local GPU buffer stand-ins.
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub format:String,pub stride:usize,pub data:Vec<u8>,pub on_device:bool}
impl VertBuf{
    pub fn vertex_len(&self)->usize{if self.stride==0{0}else{self.data.len()/self.stride}}
}
#[derive(Clone,Debug,Default)]
pub struct IndexBuf{pub prim:String,pub indices:Vec<u32>,pub index_min:u32,pub index_max:u32,
                    pub uses_restart:bool,pub subrange:Option<(usize,usize)>}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache{
    pub corner_verts:Option<VertBuf>,pub corner_edges:Option<VertBuf>,
    pub face_offsets:Option<VertBuf>,
}
#[derive(Clone,Debug,Default)]
pub struct SortedFaceData{
    pub visible_tris_num:usize,
    pub face_tri_offsets:Option<Vec<i32>>,
    pub tris_num_by_material:Vec<i32>,
}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{
    pub num_subdiv_loops:usize,pub num_subdiv_quads:usize,pub num_subdiv_verts:usize,
    pub num_subdiv_edges:usize,pub num_coarse_faces:usize,pub num_subdiv_triangles:usize,
    pub resolution:usize,
    pub subdiv_loop_face_index:Vec<i32>,
    pub verts_orig_index:Vec<i32>,pub edges_orig_index:Vec<i32>,
    pub subdiv_loop_subdiv_vert_index:Vec<i32>,pub subdiv_loop_subdiv_edge_index:Vec<i32>,
    pub mat_start:Vec<i32>,pub mat_end:Vec<i32>,
    pub loose_edge_positions:Vec<Float3>,
    pub use_custom_loop_normals:bool,
}
pub fn subdiv_verts_per_coarse_edge(cache:&SubdivCache)->usize{cache.resolution+1}
pub fn subdiv_edges_per_coarse_edge(cache:&SubdivCache)->usize{cache.resolution}
pub fn subdiv_loose_edges_num(mr:&MeshRenderData,cache:&SubdivCache)->usize{
    mr.loose_edges.len()*subdiv_edges_per_coarse_edge(cache)
}
pub fn subdiv_full_vbo_size(mr:&MeshRenderData,cache:&SubdivCache)->usize{
    cache.num_subdiv_loops
        + mr.loose_edges.len()*subdiv_verts_per_coarse_edge(cache)
        + mr.loose_verts.len()
}
pub fn loose_data_upload<T:Copy>(mr:&MeshRenderData, loose_data:&[T], dst:&mut [T]){
    if loose_data.is_empty(){return;}
    dst[mr.corners_num..mr.corners_num+loose_data.len()].copy_from_slice(loose_data);
}

/// Names of every extractor declared by the original header, for parity checks.
pub const EXTRACTOR_DECLARATIONS: &[&str] = &[
    "mesh_render_data_create","mesh_render_data_update_corner_normals",
    "mesh_render_data_update_face_normals","mesh_render_data_update_loose_geom",
    "mesh_render_data_faces_sorted_ensure","mesh_render_data_face_flag_mesh",
    "mesh_render_data_face_flag_uv_mesh","mesh_render_data_loop_flag_mesh",
    "mesh_render_data_loop_edge_flag_mesh","mesh_render_data_face_flag",
    "mesh_render_data_loop_flag","mesh_render_data_loop_edge_flag",
    "gather_vert_to_corner_gpu","gather_edge_to_corner_gpu","scatter_face_to_corner_gpu",
    "mesh_compress_normals","get_fdots_nor_format","extract_positions",
    "extract_positions_subdiv","extract_face_dots_position","extract_face_dots_subdiv",
    "update_loose_normals","extract_normals","extract_normals_subdiv",
    "extract_vert_normals","extract_vert_normals_subdiv","extract_face_dot_normals",
    "extract_edge_factor","extract_edge_factor_subdiv","extract_tris",
    "create_material_subranges","extract_tris_subdiv","extract_lines",
    "extract_lines_subdiv","extract_points","extract_points_subdiv",
    "extract_edit_data","extract_edit_data_subdiv","extract_tangents",
    "extract_tangents_subdiv","extract_vert_index","extract_edge_index",
    "extract_face_index","extract_face_dot_index","extract_vert_index_subdiv",
    "extract_edge_index_subdiv","extract_face_index_subdiv","extract_weights",
    "extract_weights_subdiv","extract_face_dots","extract_face_dots_uv",
    "extract_face_dots_edituv_data","extract_lines_paint_mask",
    "extract_lines_paint_mask_subdiv","extract_lines_adjacency",
    "extract_lines_adjacency_subdiv","extract_uv_maps","extract_uv_maps_subdiv",
    "extract_edituv_stretch_area","extract_edituv_stretch_area_subdiv",
    "extract_edituv_stretch_angle","extract_edituv_stretch_angle_subdiv",
    "extract_edituv_data","extract_edituv_data_subdiv","extract_edituv_tris",
    "extract_edituv_tris_subdiv","extract_edituv_lines","extract_edituv_lines_subdiv",
    "extract_edituv_points","extract_edituv_points_subdiv","extract_edituv_face_dots",
    "extract_mesh_analysis","extract_skin_roots","extract_sculpt_data",
    "extract_sculpt_data_subdiv","extract_orco","extract_attribute",
    "extract_attribute_subdiv","extract_attr_viewer","extract_paint_overlay_flags",
    "extract_paint_overlay_flags_subdiv",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn orig_index_none() {
        assert_eq!(orig_index_get(None,3),-1);
        assert_eq!(orig_index_get(Some(&[5,-1]),0),5);
    }
    #[test] fn corner_wrap() {
        assert_eq!(edge_from_corners(&(4..8),7),[7,4]);
        assert_eq!(face_corner_prev(&(4..8),4),7);
    }
    #[test] fn loose_edge_data() {
        let mut out=[0;4];
        extract_mesh_loose_edge_data(&[10,20,30],&[[2,0]],&[0],&mut out[..2]);
        assert_eq!(&out[..2],&[30,10]);
    }
    #[test] fn uv_mode_values() {
        assert_eq!(UvExtractionMode::Edit as i8,0);
        assert_eq!(UvExtractionMode::All as i8,2);
    }
}

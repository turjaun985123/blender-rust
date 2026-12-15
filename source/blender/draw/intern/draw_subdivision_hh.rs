//! Rust port of the subdivision draw-cache declarations.
//!
//! The cache owns every GPU buffer the subdivision compute passes
//! read or write, plus the counts derived from the refined topology.
//! Buffer handles are plain records; the dispatch functions are
//! declared as a trait the cache owner implements, with their buffer
//! roles named after the binding slots they fill.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_subdivision.hh";
pub const ORIGINAL_LINES: u32 = 290;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertBuf {
    pub id: u64,
    pub vertex_len: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexBuf {
    pub id: u64,
    pub index_len: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UniformBuf {
    pub id: u64,
}

/// Patch-map buffers plus the range of coarse faces they cover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrwPatchMap {
    pub patch_map_handles: Option<VertBuf>,
    pub patch_map_quadtree: Option<VertBuf>,
    pub min_patch_face: i32,
    pub max_patch_face: i32,
    pub max_depth: i32,
    pub patches_are_triangular: bool,
}

/// Vertex component types for custom-data interpolation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GpuVertCompType {
    #[default]
    I8 = 0,
    U8 = 1,
    I16 = 2,
    U16 = 3,
    I32 = 4,
    U32 = 5,
    F32 = 6,
    I10 = 7,
}

/// The subdivision cache record. Identity fields name the source
/// mesh/BMesh/subdiv objects the buffers were built from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrwSubdivCache {
    pub mesh_id: Option<u64>,
    pub bmesh_id: Option<u64>,
    pub subdiv_id: Option<u64>,
    pub optimal_display: bool,
    pub hide_unmapped_edges: bool,
    pub use_custom_loop_normals: bool,

    pub patch_coords: Option<VertBuf>,
    pub corner_patch_coords: Option<VertBuf>,
    pub fdots_patch_coords: Option<VertBuf>,

    /// Subdivision resolution (vertices per coarse edge segment + 1).
    pub resolution: i32,
    pub num_subdiv_loops: u32,
    pub num_subdiv_edges: u32,
    pub num_subdiv_triangles: u32,
    pub num_subdiv_verts: u32,
    pub num_subdiv_quads: u32,

    pub may_have_loose_geom: bool,
    pub num_coarse_faces: i32,

    pub subdiv_loop_subdiv_vert_index: Vec<i32>,
    pub subdiv_loop_subdiv_edge_index: Vec<i32>,
    pub subdiv_loop_face_index: Vec<i32>,

    pub subdiv_vert_face_adjacency: Option<VertBuf>,
    pub subdiv_vert_face_adjacency_offsets: Option<VertBuf>,

    pub verts_orig_index: Option<VertBuf>,
    pub edges_orig_index: Option<VertBuf>,
    pub edges_draw_flag: Option<VertBuf>,

    pub face_ptex_offset: Vec<i32>,
    pub face_ptex_offset_buffer: Option<VertBuf>,
    pub subdiv_face_offset: Vec<i32>,
    pub subdiv_face_offset_buffer: Option<VertBuf>,

    pub extra_coarse_face_data: Option<VertBuf>,

    pub mat_start: Vec<i32>,
    pub mat_end: Vec<i32>,
    pub face_mat_offset: Option<VertBuf>,

    pub gpu_patch_map: DrwPatchMap,

    pub loose_edge_positions: Vec<[f32; 3]>,

    pub ubo: Option<UniformBuf>,

    pub is_edit_mode: bool,
    pub use_hide: bool,
}

impl DrwSubdivCache {
    /// Release every buffer and host array (upstream `draw_subdiv_cache_free`).
    pub fn free(&mut self) {
        *self = Self::default();
    }
    pub fn is_empty(&self) -> bool {
        self.mesh_id.is_none() && self.subdiv_id.is_none()
    }
}

/// Mesh facts needed by the size helpers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshRenderData {
    pub loose_edges_len: i32,
    pub loose_verts_len: i32,
}

/// Edges along one coarse edge after subdivision.
pub fn subdiv_edges_per_coarse_edge(cache: &DrwSubdivCache) -> i32 {
    cache.resolution - 1
}

/// Vertices along one coarse edge, counting both endpoints of each
/// subdivided segment the way loose geometry is stored.
pub fn subdiv_verts_per_coarse_edge(cache: &DrwSubdivCache) -> i32 {
    subdiv_edges_per_coarse_edge(cache) * 2
}

pub fn subdiv_loose_edges_num(mr: &MeshRenderData, cache: &DrwSubdivCache) -> i32 {
    mr.loose_edges_len * subdiv_edges_per_coarse_edge(cache)
}

/// Total VBO vertices: subdivided loops plus loose edges (two
/// vertices each) plus loose vertices.
pub fn subdiv_full_vbo_size(mr: &MeshRenderData, cache: &DrwSubdivCache) -> i32 {
    cache.num_subdiv_loops as i32 + subdiv_loose_edges_num(mr, cache) * 2 + mr.loose_verts_len
}

/// Original-index buffer construction: loose geometry vertices get
/// the appended indices after the loop range.
pub fn draw_subdiv_init_origindex_buffer(vert_origindex: &[i32], loose_len: u32) -> Vec<i32> {
    let mut out = vert_origindex.to_vec();
    out.resize(vert_origindex.len() + loose_len as usize, 0);
    out
}

pub fn draw_subdiv_build_origindex_buffer(vert_origindex: &[i32]) -> Vec<i32> {
    vert_origindex.to_vec()
}

/// Requests describing a full subdivision cache build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdivCreateRequest {
    pub object_id: u64,
    pub mesh_id: u64,
    pub is_editmode: bool,
    pub is_paint_mode: bool,
    pub do_final: bool,
    pub do_uvedit: bool,
    pub do_cage: bool,
    pub use_hide: bool,
}

/// Compute-pass dispatches over a built cache. Each method fills the
/// named output buffer(s) from the cache's patch data; the slot
/// constants live in the defines port.
pub trait SubdivDispatch {
    fn subdivide_loose_geom(&mut self, cache: &DrwSubdivCache);
    fn build_sculpt_data_buffer(
        &mut self,
        cache: &DrwSubdivCache,
        mask_vbo: Option<VertBuf>,
        face_set_vbo: Option<VertBuf>,
        sculpt_data: VertBuf,
    );
    fn accumulate_normals(
        &mut self,
        cache: &DrwSubdivCache,
        pos: VertBuf,
        face_adjacency_offsets: VertBuf,
        face_adjacency_lists: VertBuf,
        vert_loop_map: VertBuf,
        vert_normals: VertBuf,
    );
    fn extract_pos(&mut self, cache: &DrwSubdivCache, pos: VertBuf, orco: Option<VertBuf>);
    fn interp_custom_data(
        &mut self,
        cache: &DrwSubdivCache,
        src_data: VertBuf,
        dst_data: VertBuf,
        comp_type: GpuVertCompType,
        dimensions: i32,
        dst_offset: i32,
    );
    fn interp_corner_normals(&mut self, cache: &DrwSubdivCache, src_data: VertBuf, dst_data: VertBuf);
    fn extract_uvs(
        &mut self,
        cache: &DrwSubdivCache,
        uvs: VertBuf,
        face_varying_channel: i32,
        dst_offset: i32,
    );
    fn build_edge_fac_buffer(
        &mut self,
        cache: &DrwSubdivCache,
        pos: VertBuf,
        edge_draw_flag: VertBuf,
        poly_other_map: VertBuf,
        edge_fac: VertBuf,
    );
    fn build_tris_buffer(&mut self, cache: &DrwSubdivCache, subdiv_tris: IndexBuf, material_count: i32);
    fn build_lines_buffer(&mut self, cache: &DrwSubdivCache, lines_indices: IndexBuf);
    fn build_lines_loose_buffer(
        &mut self,
        cache: &DrwSubdivCache,
        lines_indices: IndexBuf,
        lines_flags: VertBuf,
        edge_loose_offset: u32,
        num_loose_edges: u32,
    );
    fn build_fdots_buffers(
        &mut self,
        cache: &DrwSubdivCache,
        fdots_pos: VertBuf,
        fdots_nor: VertBuf,
        fdots_indices: IndexBuf,
    );
    fn build_lnor_buffer(
        &mut self,
        cache: &DrwSubdivCache,
        pos: VertBuf,
        vert_normals: VertBuf,
        subdiv_corner_verts: VertBuf,
        lnor: VertBuf,
        use_vert_normals: bool,
    );
    fn build_paint_overlay_flag_buffer(&mut self, cache: &DrwSubdivCache, flags: VertBuf);
    fn build_edituv_stretch_area_buffer(
        &mut self,
        cache: &DrwSubdivCache,
        coarse_data: VertBuf,
        subdiv_data: VertBuf,
    );
    fn build_edituv_stretch_angle_buffer(
        &mut self,
        cache: &DrwSubdivCache,
        pos: VertBuf,
        uvs: VertBuf,
        uvs_offset: i32,
        stretch_angles: VertBuf,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_helpers() {
        let cache = DrwSubdivCache { resolution: 5, num_subdiv_loops: 100, ..Default::default() };
        assert_eq!(subdiv_edges_per_coarse_edge(&cache), 4);
        assert_eq!(subdiv_verts_per_coarse_edge(&cache), 8);
        let mr = MeshRenderData { loose_edges_len: 3, loose_verts_len: 2 };
        assert_eq!(subdiv_loose_edges_num(&mr, &cache), 12);
        assert_eq!(subdiv_full_vbo_size(&mr, &cache), 100 + 24 + 2);
    }

    #[test]
    fn origindex_and_free() {
        assert_eq!(draw_subdiv_init_origindex_buffer(&[1, 2], 2), vec![1, 2, 0, 0]);
        assert_eq!(draw_subdiv_build_origindex_buffer(&[3]), vec![3]);
        let mut cache = DrwSubdivCache { mesh_id: Some(1), ..Default::default() };
        cache.free();
        assert!(cache.is_empty());
    }
}

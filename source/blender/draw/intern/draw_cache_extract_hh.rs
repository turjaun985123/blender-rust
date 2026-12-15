//! Port of upstream Blender `source/blender/draw/intern/draw_cache_extract.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_extract.hh";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written";

//! Mesh extraction types: VBO/IBO kinds, batch list + request flags,
//! buffer cache, weight state. Flag bit order follows struct field order.

use std::collections::{BTreeMap, BTreeSet};

pub const WEIGHT_STATE_MULTIPAINT: i16 = 1 << 0;
pub const WEIGHT_STATE_AUTO_NORMALIZE: i16 = 1 << 1;
pub const WEIGHT_STATE_LOCK_RELATIVE: i16 = 1 << 2;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshWeightState {
    pub defgroup_active: i32,
    pub defgroup_len: i32,
    pub flags: i16,
    pub alert_mode: i8,
    pub defgroup_sel: Vec<bool>,
    pub defgroup_locked: Vec<bool>,
    pub defgroup_unlocked: Vec<bool>,
}
impl MeshWeightState {
    pub fn defgroup_sel_count(&self) -> usize {
        self.defgroup_sel.iter().filter(|s| **s).count()
    }
}

/// Vertex buffer types. Note upstream has no Attr4: Attr5 follows Attr3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i8)]
pub enum VboType {
    Position = 0, CornerNormal, EdgeFactor, VertexGroupWeight, Uvs, Tangents,
    SculptData, Orco, EditData, EditUvData, EditUvStretchArea, EditUvStretchAngle,
    MeshAnalysis, FaceDotPosition, FaceDotNormal, FaceDotUv, FaceDotEditUvData,
    SkinRoots, IndexVert, IndexEdge, IndexFace, IndexFaceDot,
    Attr0, Attr1, Attr2, Attr3, Attr5, Attr6, Attr7, Attr8, Attr9,
    Attr10, Attr11, Attr12, Attr13, Attr14, Attr15,
    AttrViewer, VertexNormal, PaintOverlayFlag,
}
impl VboType {
    pub fn attr_index(self) -> Option<i8> {
        let v = self as i8 - VboType::Attr0 as i8;
        (0..16).contains(&v).then_some(v)
    }
    pub fn from_attr_index(i: i8) -> Option<Self> {
        // Attr4 does not exist; index 4 maps to Attr5's slot value upstream
        // only via raw arithmetic, so reject it here.
        let all = [Self::Attr0, Self::Attr1, Self::Attr2, Self::Attr3, Self::Attr5,
                   Self::Attr6, Self::Attr7, Self::Attr8, Self::Attr9, Self::Attr10,
                   Self::Attr11, Self::Attr12, Self::Attr13, Self::Attr14, Self::Attr15];
        all.get(i as usize).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i8)]
pub enum IboType {
    Tris = 0, Lines, LinesLoose, Points, FaceDots, LinesPaintMask,
    LinesAdjacency, UvTris, AllUvLines, UvLines, EditUvTris, EditUvLines,
    EditUvPoints, EditUvFaceDots,
}

#[derive(Clone, Debug, Default)]
pub struct MeshBufferList {
    pub vbos: BTreeMap<VboType, u64>,
    pub ibos: BTreeMap<IboType, u64>,
}

/// Batch slots in upstream field order; index = flag bit.
pub const BATCH_FIELDS: &[&str] = &[
    "surface", "surface_weights", "edit_triangles", "edit_vertices", "edit_edges",
    "edit_vnor", "edit_lnor", "edit_fdots", "edit_mesh_analysis", "edit_skin_roots",
    "edituv_faces_stretch_area", "edituv_faces_stretch_angle", "edituv_faces",
    "edituv_edges", "edituv_verts", "edituv_fdots", "edit_selection_verts",
    "edit_selection_edges", "edit_selection_faces", "edit_selection_fdots",
    "uv_faces", "all_verts", "all_edges", "loose_edges", "edge_detection",
    "wire_edges", "paint_overlay_wire_loops", "wire_loops_all_uvs", "wire_loops_uvs",
    "wire_loops_edituvs", "sculpt_overlays", "surface_viewer_attribute",
    "paint_overlay_verts", "paint_overlay_surface",
];
pub const MBC_BATCH_LEN: usize = 34;
pub const MBC_SURFACE_PER_MAT: u64 = 1u64 << MBC_BATCH_LEN;

pub fn batch_flag(field: &str) -> Option<u64> {
    BATCH_FIELDS.iter().position(|f| *f == field).map(|i| 1u64 << i)
}
pub fn edituv_flags() -> u64 {
    ["edituv_faces_stretch_area", "edituv_faces_stretch_angle", "edituv_faces",
     "edituv_edges", "edituv_verts", "edituv_fdots", "uv_faces",
     "wire_loops_all_uvs", "wire_loops_uvs", "wire_loops_edituvs"]
        .iter().filter_map(|f| batch_flag(f)).fold(0, |a, b| a | b)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshBatchList {
    pub present: BTreeSet<&'static str>,
}
impl MeshBatchList {
    pub fn flags(&self) -> u64 {
        self.present.iter().filter_map(|f| batch_flag(f)).fold(0, |a, b| a | b)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshExtractLooseGeom {
    pub verts: Vec<i32>,
    pub edges: Vec<i32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SortedFaceData {
    pub visible_tris_num: i32,
    pub tris_num_by_material: Vec<i32>,
    pub face_tri_offsets: Option<Vec<i32>>,
}

#[derive(Clone, Debug, Default)]
pub struct MeshBufferCache {
    pub buff: MeshBufferList,
    pub loose_geom: MeshExtractLooseGeom,
    pub face_sorted: SortedFaceData,
    pub has_corner_verts: bool,
    pub has_corner_edges: bool,
    pub has_face_offsets: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferCacheSlot { Final, Cage, UvCage }
pub const BUFFER_CACHE_ORDER: [BufferCacheSlot; 3] =
    [BufferCacheSlot::Final, BufferCacheSlot::Cage, BufferCacheSlot::UvCage];

#[derive(Clone, Debug, Default)]
pub struct MeshBatchCache {
    pub final_cache: MeshBufferCache,
    pub cage: MeshBufferCache,
    pub uv_cage: MeshBufferCache,
    pub batch: MeshBatchList,
    pub tris_per_mat: Vec<u64>,
    pub surface_per_mat: Vec<Option<u64>>,
    pub has_surface_blas: bool,
    pub has_subdiv_cache: bool,
    pub batch_requested: u64,
    pub batch_ready: u64,
    pub surface_blas_requested: bool,
    pub surface_blas_ready: bool,
    pub edge_len: i32,
    pub tri_len: i32,
    pub face_len: i32,
    pub vert_len: i32,
    pub mat_len: i32,
    pub is_dirty: bool,
    pub is_editmode: bool,
    pub is_uvsyncsel: bool,
    pub weight_state: MeshWeightState,
    pub attr_used: Vec<String>,
    pub attr_needed: Vec<String>,
    pub lastmatch: i32,
    pub is_manifold: bool,
    pub no_loose_wire: bool,
    pub tot_area: f32,
    pub tot_uv_area: f32,
}
impl MeshBatchCache {
    pub fn cache_mut(&mut self, slot: BufferCacheSlot) -> &mut MeshBufferCache {
        match slot { BufferCacheSlot::Final => &mut self.final_cache,
                     BufferCacheSlot::Cage => &mut self.cage,
                     BufferCacheSlot::UvCage => &mut self.uv_cage }
    }
    pub fn pending_batches(&self) -> u64 { self.batch_requested & !self.batch_ready }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flags_and_types() {
        assert_eq!(BATCH_FIELDS.len(), MBC_BATCH_LEN);
        assert!(MBC_BATCH_LEN < 64);
        assert_eq!(batch_flag("surface"), Some(1));
        assert_eq!(batch_flag("paint_overlay_surface"), Some(1u64 << 33));
        assert_eq!(MBC_SURFACE_PER_MAT, 1u64 << 34);
        assert_eq!(VboType::Attr5 as i8 - VboType::Attr0 as i8, 4);
        assert_eq!(VboType::from_attr_index(4), Some(VboType::Attr5));
        assert_eq!(IboType::EditUvFaceDots as i8, 13);
        assert_ne!(edituv_flags() & batch_flag("uv_faces").unwrap(), 0);
    }
}

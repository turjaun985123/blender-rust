//! Rust conversion of `transform_convert.hh`.
//!
//! Declares the conversion-backend interface (`TransConvertTypeInfo`), the
//! auxiliary structs shared between backends (edge/vert slide, curves,
//! islands, mirror, crazy-space, sequencer) and the registry of backend
//! names. Function-pointer slots become named callback descriptors so the
//! table stays data, matching how the C++ table is used for dispatch.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert.hh";
pub const ORIGINAL_LINES: u32 = 482;
pub const STATUS: &str = "written";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_2D_EDIT: i32 = 1 << 8;
}

/// One transform backend: flags plus create/recalc/after-trans callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub create_trans_data: &'static str,
    pub recalc_data: &'static str,
    pub special_aftertrans_update: Option<&'static str>,
}

impl TransConvertTypeInfo {
    pub const fn new(
        name: &'static str,
        flags: i32,
        create: &'static str,
        recalc: &'static str,
        after: Option<&'static str>,
    ) -> Self {
        Self {
            name,
            flags,
            create_trans_data: create,
            recalc_data: recalc,
            special_aftertrans_update: after,
        }
    }
    pub fn is_2d(&self) -> bool {
        self.flags & tflag::T_2D_EDIT != 0
    }
    pub fn is_points(&self) -> bool {
        self.flags & tflag::T_POINTS != 0
    }
}

const P2: i32 = tflag::T_POINTS | tflag::T_2D_EDIT;
const EP: i32 = tflag::T_EDIT | tflag::T_POINTS;

/// Registry mirroring the `extern TransConvertType_*` declarations, with
/// flag values taken from each backend's definition site.
pub const CONVERT_TYPES: &[TransConvertTypeInfo] = &[
    TransConvertTypeInfo::new("Action", P2, "createTransActionData", "recalcData_actedit", Some("special_aftertrans_update__actedit")),
    TransConvertTypeInfo::new("EditArmature", EP, "createTransArmatureVerts", "recalcData_edit_armature", None),
    TransConvertTypeInfo::new("Pose", 0, "createTransPose", "recalcData_pose", Some("special_aftertrans_update__pose")),
    TransConvertTypeInfo::new("CursorImage", P2, "createTransCursor_image", "recalcData_cursor_image", None),
    TransConvertTypeInfo::new("CursorSequencer", P2, "createTransCursor_sequencer", "recalcData_cursor_sequencer", None),
    TransConvertTypeInfo::new("Cursor3D", 0, "createTransCursor_view3d", "recalcData_cursor_view3d", None),
    TransConvertTypeInfo::new("Curve", EP, "createTransCurveVerts", "recalcData_curve", None),
    TransConvertTypeInfo::new("Curves", EP, "createTransCurvesVerts", "recalcData_curves", None),
    TransConvertTypeInfo::new("PointCloud", EP, "createTransPointCloudVerts", "recalcData_pointcloud", None),
    TransConvertTypeInfo::new("Graph", P2, "createTransGraphEditData", "recalcData_graphedit", Some("special_aftertrans_update__graph")),
    TransConvertTypeInfo::new("GreasePencil", EP, "createTransGreasePencilVerts", "recalcData_grease_pencil", Some("special_aftertrans_update__grease_pencil")),
    TransConvertTypeInfo::new("Lattice", EP, "createTransLatticeVerts", "recalcData_lattice", None),
    TransConvertTypeInfo::new("Mask", P2, "createTransMaskingData", "recalcData_mask", Some("special_aftertrans_update__mask")),
    TransConvertTypeInfo::new("MBall", EP, "createTransMBallVerts", "recalcData_mball", None),
    TransConvertTypeInfo::new("Mesh", EP, "createTransMeshVerts", "recalcData_mesh", Some("special_aftertrans_update__mesh")),
    TransConvertTypeInfo::new("MeshEdge", tflag::T_EDIT, "createTransMeshEdgeVerts", "recalcData_mesh_edge", None),
    TransConvertTypeInfo::new("MeshSkin", EP, "createTransMeshSkin", "recalcData_mesh_skin", None),
    TransConvertTypeInfo::new("MeshUV", EP | tflag::T_2D_EDIT, "createTransUVs", "recalcData_uv", None),
    TransConvertTypeInfo::new("MeshVertCData", EP, "createTransMeshVertCData", "recalcData_mesh_vert_cdata", None),
    TransConvertTypeInfo::new("NLA", P2, "createTransNlaData", "recalcData_nla", Some("special_aftertrans_update__nla")),
    TransConvertTypeInfo::new("Node", P2, "createTransNodeData", "recalcData_node", Some("special_aftertrans_update__node")),
    TransConvertTypeInfo::new("Object", 0, "createTransObject", "recalcData_objects", Some("special_aftertrans_update__object")),
    TransConvertTypeInfo::new("ObjectTexSpace", 0, "createTransTexspace", "recalcData_texspace", None),
    TransConvertTypeInfo::new("PaintCurve", P2, "createTransPaintCurveVerts", "recalcData_paintcurve", None),
    TransConvertTypeInfo::new("Particle", tflag::T_POINTS, "createTransParticleVerts", "recalcData_particles", None),
    TransConvertTypeInfo::new("Sculpt", 0, "createTransSculpt", "recalcData_sculpt", None),
    TransConvertTypeInfo::new("Sequencer", P2, "createTransSeqData", "recalcData_sequencer", Some("special_aftertrans_update__sequencer")),
    TransConvertTypeInfo::new("SequencerImage", P2, "createTransSeqImageData", "recalcData_sequencer_image", None),
    TransConvertTypeInfo::new("SequencerRetiming", P2, "createTransSeqRetimingData", "recalcData_sequencer_retiming", None),
    TransConvertTypeInfo::new("Tracking", P2, "createTransTrackingData", "recalcData_tracking", None),
    TransConvertTypeInfo::new("TrackingCurves", P2, "createTransTrackingCurvesData", "recalcData_tracking_curves", None),
];

pub fn convert_type_by_name(name: &str) -> Option<&'static TransConvertTypeInfo> {
    CONVERT_TYPES.iter().find(|c| c.name == name)
}

/// Edge-slide auxiliary data for one vertex.
#[derive(Clone, Debug, Default)]
pub struct TransDataEdgeSlideVert {
    pub td_index: usize,
    pub iloc: [f32; 3],
    pub dir_side: [[f32; 3]; 2],
    pub edge_len: f32,
    pub loop_nr: i32,
}

impl TransDataEdgeSlideVert {
    pub fn v_co_orig(&self) -> [f32; 3] {
        self.iloc
    }
}

/// Vert-slide auxiliary data for one vertex.
#[derive(Clone, Debug, Default)]
pub struct TransDataVertSlideVert {
    pub td_index: usize,
    pub iloc: [f32; 3],
    pub co_link_orig_3d: Vec<[f32; 3]>,
    pub co_link_curr: usize,
}

impl TransDataVertSlideVert {
    pub fn co_orig_3d(&self) -> [f32; 3] {
        self.iloc
    }
    pub fn co_dest_3d(&self) -> Option<[f32; 3]> {
        self.co_link_orig_3d.get(self.co_link_curr).copied()
    }
    /// Advance to the next linked target, wrapping around.
    pub fn cycle_dest(&mut self) {
        if !self.co_link_orig_3d.is_empty() {
            self.co_link_curr = (self.co_link_curr + 1) % self.co_link_orig_3d.len();
        }
    }
}

/// Shared curves / grease-pencil transform custom data.
#[derive(Clone, Debug, Default)]
pub struct CurvesTransformData {
    pub drawing_layer_indices: Vec<usize>,
    /// (layer index, duplicated frame) pairs removed on cancel.
    pub duplicate_layer_keyframes: Vec<(usize, i32)>,
    pub selection_by_layer: Vec<Vec<usize>>,
    pub aligned_with_left: Vec<Vec<usize>>,
    pub aligned_with_right: Vec<Vec<usize>>,
    pub layer_offsets: Vec<i32>,
    pub grease_pencil_falloffs: Vec<f32>,
    pub positions: Vec<[f32; 3]>,
}

impl CurvesTransformData {
    pub fn layer_position_range(&self, layer: usize) -> Option<(usize, usize)> {
        let start = *self.layer_offsets.get(layer)? as usize;
        let end = self
            .layer_offsets
            .get(layer + 1)
            .map(|v| *v as usize)
            .unwrap_or(self.positions.len());
        Some((start, end.min(self.positions.len())))
    }
}

#[derive(Clone, Debug, Default)]
pub struct TransIslandData {
    pub center: Vec<[f32; 3]>,
    pub axismtx: Vec<[[f32; 3]; 3]>,
    pub island_tot: i32,
    pub island_vert_map: Vec<i32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MirrorDataVert {
    pub index: i32,
    pub flag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct TransMirrorData {
    pub vert_map: Vec<MirrorDataVert>,
}

impl TransMirrorData {
    pub fn mirror_elem_len(&self) -> usize {
        self.vert_map.len()
    }
}

#[derive(Clone, Debug, Default)]
pub struct TransMeshDataCrazySpace {
    pub quats: Vec<[f32; 4]>,
    pub defmats: Vec<[[f32; 3]; 3]>,
}

/// Sequencer overlap modes (`eSeqOverlapMode`, DNA sequencer types).
pub mod seq_overlap {
    pub const OVERWRITE: i32 = 0;
    pub const EXPAND: i32 = 1;
    pub const SHUFFLE: i32 = 2;
    pub const RIPPLE: i32 = 3;
}

#[derive(Clone, Debug)]
pub struct TransSeq {
    pub tdseq_len: usize,
    pub hard_clamp: [i32; 4],
    pub soft_clamp_min: i32,
    pub soft_clamp_max: i32,
    pub initial_v2d_cur: [f32; 4],
    pub time_dependent_strips: Vec<usize>,
    pub overlap_mode_orig: i32,
}

impl Default for TransSeq {
    fn default() -> Self {
        Self {
            tdseq_len: 0,
            hard_clamp: [0; 4],
            soft_clamp_min: i32::MIN,
            soft_clamp_max: i32::MAX,
            initial_v2d_cur: [0.0; 4],
            time_dependent_strips: Vec::new(),
            overlap_mode_orig: seq_overlap::OVERWRITE,
        }
    }
}

/// Declared helper signatures from the header, as a trait for implementers
/// in the `.cc` conversions.
pub trait ConvertHelpers {
    fn transform_autoik_update(&mut self, mode: i16);
    fn special_transform_moving(&self) -> i32;
    fn sort_trans_data_dist(&mut self);
    fn clip_uv_data(&mut self);
    fn recalc_data(&mut self);
    fn transform_mode_use_local_origins(&self) -> bool;
    fn frame_on_mouse_side(&self, side: i8, frame: f32, cframe: f32) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_lookup_and_flags() {
        let pose = convert_type_by_name("Pose").unwrap();
        assert_eq!(pose.flags, 0);
        assert!(pose.special_aftertrans_update.is_some());
        let graph = convert_type_by_name("Graph").unwrap();
        assert!(graph.is_2d() && graph.is_points());
        assert!(convert_type_by_name("Nope").is_none());
        assert_eq!(CONVERT_TYPES.len(), 31);
    }

    #[test]
    fn slide_and_curves_helpers() {
        let mut v = TransDataVertSlideVert {
            co_link_orig_3d: vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            ..Default::default()
        };
        v.cycle_dest();
        assert_eq!(v.co_dest_3d(), Some([2.0, 0.0, 0.0]));
        let c = CurvesTransformData {
            layer_offsets: vec![0, 3],
            positions: vec![[0.0; 3]; 5],
            ..Default::default()
        };
        assert_eq!(c.layer_position_range(1), Some((3, 5)));
    }
}

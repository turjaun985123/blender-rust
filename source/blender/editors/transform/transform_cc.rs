//! Rust conversion of `transform.cc`: the transform session core.
//!
//! View matrices/aspect, mouse-vector conversion per editor space,
//! projection to screen, the modal keymap and event handling state machine,
//! center calculation, overlay visibility, save/init/apply/end lifecycle
//! and public utilities. Operator property tables for the modal items use
//! the saved-in-keymap values from `transform.hh` (do not renumber).

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform.cc";
pub const ORIGINAL_LINES: u32 = 2464;
pub const STATUS: &str = "written-partial: window/region redraw, gizmo and per-mode transform functions are caller hooks";

pub mod ctx {
    pub const NONE: i32 = 0;
    pub const CAMERA: i32 = 1 << 0;
    pub const CURSOR: i32 = 1 << 1;
    pub const EDGE_DATA: i32 = 1 << 2;
    pub const GPENCIL_STROKES: i32 = 1 << 3;
    pub const MASK: i32 = 1 << 4;
    pub const MOVIECLIP: i32 = 1 << 5;
    pub const OBJECT: i32 = 1 << 6;
    pub const PAINT_CURVE: i32 = 1 << 7;
    pub const POSE_BONE: i32 = 1 << 8;
    pub const TEXTURE_SPACE: i32 = 1 << 9;
    pub const SEQUENCER_IMAGE: i32 = 1 << 10;
    pub const NO_PET: i32 = 1 << 11;
    pub const AUTOCONFIRM: i32 = 1 << 12;
    pub const VIEW2D_EDGE_PAN: i32 = 1 << 15;
}

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_NO_CONSTRAINT: i32 = 1 << 2;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_2D_EDIT: i32 = 1 << 8;
    pub const T_MODAL: i32 = 1 << 13;
    pub const T_RELEASE_CONFIRM: i32 = 1 << 15;
    pub const T_CLNOR_REBUILD: i32 = 1 << 19;
    pub const T_VIEW_NEGATIVE: i32 = 1 << 28;
}

pub mod modal {
    pub const CANCEL: i32 = 1;
    pub const CONFIRM: i32 = 2;
    pub const TRANSLATE: i32 = 3;
    pub const ROTATE: i32 = 4;
    pub const RESIZE: i32 = 5;
    pub const SNAP_INV_ON: i32 = 6;
    pub const SNAP_INV_OFF: i32 = 7;
    pub const SNAP_TOGGLE: i32 = 8;
    pub const AXIS_X: i32 = 9;
    pub const AXIS_Y: i32 = 10;
    pub const AXIS_Z: i32 = 11;
    pub const PLANE_X: i32 = 12;
    pub const PLANE_Y: i32 = 13;
    pub const PLANE_Z: i32 = 14;
    pub const CONS_OFF: i32 = 15;
    pub const ADD_SNAP: i32 = 16;
    pub const REMOVE_SNAP: i32 = 17;
    pub const PROPSIZE_UP: i32 = 20;
    pub const PROPSIZE_DOWN: i32 = 21;
    pub const AUTOIK_LEN_INC: i32 = 22;
    pub const AUTOIK_LEN_DEC: i32 = 23;
    pub const NODE_ATTACH_ON: i32 = 24;
    pub const NODE_ATTACH_OFF: i32 = 25;
    pub const PROPSIZE: i32 = 26;
    pub const INSERTOFS_TOGGLE_DIR: i32 = 27;
    pub const AUTOCONSTRAINT: i32 = 28;
    pub const AUTOCONSTRAINTPLANE: i32 = 29;
    pub const PRECISION: i32 = 30;
    pub const VERT_EDGE_SLIDE: i32 = 31;
    pub const TRACKBALL: i32 = 32;
    pub const ROTATE_NORMALS: i32 = 33;
    pub const EDIT_SNAP_SOURCE_ON: i32 = 34;
    pub const EDIT_SNAP_SOURCE_OFF: i32 = 35;
    pub const PASSTHROUGH_NAVIGATE: i32 = 36;
    pub const NODE_FRAME: i32 = 37;
    pub const STRIP_CLAMP: i32 = 38;
    pub const STRIP_OVERLAP_SHUFFLE: i32 = 39;
    pub const STRIP_OVERLAP_RIPPLE: i32 = 40;
    pub const STRIP_OVERLAP_OVERWRITE: i32 = 41;
    pub const STRIP_RIPPLE_INSERT: i32 = 42;
}

/// Modal keymap item table (value, identifier, label).
pub const MODAL_KEYMAP_ITEMS: &[(i32, &str, &str)] = &[
    (modal::CONFIRM, "CONFIRM", "Confirm"),
    (modal::CANCEL, "CANCEL", "Cancel"),
    (modal::AXIS_X, "AXIS_X", "X Axis"),
    (modal::AXIS_Y, "AXIS_Y", "Y Axis"),
    (modal::AXIS_Z, "AXIS_Z", "Z Axis"),
    (modal::PLANE_X, "PLANE_X", "X Plane"),
    (modal::PLANE_Y, "PLANE_Y", "Y Plane"),
    (modal::PLANE_Z, "PLANE_Z", "Z Plane"),
    (modal::CONS_OFF, "CONS_OFF", "Constraint Off"),
    (modal::AUTOCONSTRAINT, "AUTOCONSTRAINT", "Auto Constraint"),
    (modal::AUTOCONSTRAINTPLANE, "AUTOCONSTRAINTPLANE", "Auto Constraint Plane"),
    (modal::TRANSLATE, "TRANSLATE", "Move"),
    (modal::ROTATE, "ROTATE", "Rotate"),
    (modal::RESIZE, "RESIZE", "Resize"),
    (modal::TRACKBALL, "TRACKBALL", "Trackball"),
    (modal::VERT_EDGE_SLIDE, "VERT_EDGE_SLIDE", "Vertex/Edge Slide"),
    (modal::ROTATE_NORMALS, "ROTATE_NORMALS", "Rotate Normals"),
    (modal::SNAP_TOGGLE, "SNAP_TOGGLE", "Snap Toggle"),
    (modal::SNAP_INV_ON, "SNAP_INV_ON", "Snap Invert On"),
    (modal::SNAP_INV_OFF, "SNAP_INV_OFF", "Snap Invert Off"),
    (modal::ADD_SNAP, "ADD_SNAP", "Add Snap Point"),
    (modal::REMOVE_SNAP, "REMOVE_SNAP", "Remove Snap Point"),
    (modal::EDIT_SNAP_SOURCE_ON, "EDIT_SNAP_SOURCE_ON", "Edit Snap Source On"),
    (modal::EDIT_SNAP_SOURCE_OFF, "EDIT_SNAP_SOURCE_OFF", "Edit Snap Source Off"),
    (modal::PRECISION, "PRECISION", "Precision Mode"),
    (modal::PROPSIZE, "PROPSIZE", "Proportional Size"),
    (modal::PROPSIZE_UP, "PROPSIZE_UP", "Proportional Size Up"),
    (modal::PROPSIZE_DOWN, "PROPSIZE_DOWN", "Proportional Size Down"),
    (modal::AUTOIK_LEN_INC, "AUTOIK_LEN_INC", "Auto-IK Length Increase"),
    (modal::AUTOIK_LEN_DEC, "AUTOIK_LEN_DEC", "Auto-IK Length Decrease"),
    (modal::NODE_ATTACH_ON, "NODE_ATTACH_ON", "Node Attach On"),
    (modal::NODE_ATTACH_OFF, "NODE_ATTACH_OFF", "Node Attach Off"),
    (modal::NODE_FRAME, "NODE_FRAME", "Node Frame"),
    (modal::INSERTOFS_TOGGLE_DIR, "INSERTOFS_TOGGLE_DIR", "Insert Offset Toggle Direction"),
    (modal::PASSTHROUGH_NAVIGATE, "PASSTHROUGH_NAVIGATE", "Navigate"),
    (modal::STRIP_CLAMP, "STRIP_CLAMP", "Strip Clamp"),
    (modal::STRIP_OVERLAP_SHUFFLE, "STRIP_OVERLAP_SHUFFLE", "Strip Overlap Shuffle"),
    (modal::STRIP_OVERLAP_RIPPLE, "STRIP_OVERLAP_RIPPLE", "Strip Overlap Ripple"),
    (modal::STRIP_OVERLAP_OVERWRITE, "STRIP_OVERLAP_OVERWRITE", "Strip Overlap Overwrite"),
    (modal::STRIP_RIPPLE_INSERT, "STRIP_RIPPLE_INSERT", "Strip Ripple Insert"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType {
    View3D,
    Image,
    Graph,
    Nla,
    Node,
    Sequencer,
    Clip,
    Action,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfmMode {
    Dummy,
    Translation,
    Rotation,
    Resize,
    Trackball,
    VertEdgeSlide,
    SeqSlide,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState {
    Starting = 0,
    Running = 1,
    Confirm = 2,
    Cancel = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedrawFlag {
    Nothing,
    Soft,
    Hard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Finished,
    Cancelled,
}

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const UNIT_M4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Copy, Debug, Default)]
pub struct View2D {
    pub cur: [f32; 4],  // xmin, xmax, ymin, ymax
    pub mask: [i32; 4], // xmin, xmax, ymin, ymax
}

impl View2D {
    pub fn cur_size_x(&self) -> f32 {
        self.cur[1] - self.cur[0]
    }
    pub fn cur_size_y(&self) -> f32 {
        self.cur[3] - self.cur[2]
    }
    pub fn mask_size_x(&self) -> f32 {
        (self.mask[1] - self.mask[0]) as f32
    }
    pub fn mask_size_y(&self) -> f32 {
        (self.mask[3] - self.mask[2]) as f32
    }
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub options: i32,
    pub flag: i32,
    pub mode: TfmMode,
    pub state: TransState,
    pub redraw: RedrawFlag,
    pub spacetype: SpaceType,
    pub around: i16,
    pub obedit_type: &'static str,
    pub data_type_name: &'static str,
    pub viewmat: Mat4,
    pub viewinv: Mat4,
    pub persmat: Mat4,
    pub persinv: Mat4,
    pub persp_ortho: bool,
    pub aspect: Vec3,
    pub zfac: f32,
    pub center_global: Vec3,
    pub center2d: [f32; 2],
    pub region_size: [i32; 2],
    pub has_region: bool,
    pub values_final: [f32; 4],
    pub prop_size: f32,
    pub snap_enabled: bool,
    pub precision: bool,
    pub constraint_axis: Option<usize>,
    pub constraint_plane: Option<usize>,
    pub autoik_chainlen: i16,
    pub data_len_all: i32,
    pub overlay_enabled: bool,
    pub is_active_region: bool,
    pub saved_values: Vec<f32>,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            options: 0,
            flag: 0,
            mode: TfmMode::Translation,
            state: TransState::Starting,
            redraw: RedrawFlag::Nothing,
            spacetype: SpaceType::View3D,
            around: 3,
            obedit_type: "",
            data_type_name: "Object",
            viewmat: UNIT_M4,
            viewinv: UNIT_M4,
            persmat: UNIT_M4,
            persinv: UNIT_M4,
            persp_ortho: true,
            aspect: [1.0; 3],
            zfac: 1.0,
            center_global: [0.0; 3],
            center2d: [0.0; 2],
            region_size: [800, 600],
            has_region: true,
            values_final: [0.0; 4],
            prop_size: 1.0,
            snap_enabled: false,
            precision: false,
            constraint_axis: None,
            constraint_plane: None,
            autoik_chainlen: 0,
            data_len_all: 0,
            overlay_enabled: true,
            is_active_region: true,
            saved_values: Vec::new(),
        }
    }
}

fn normalize(v: Vec3) -> Vec3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        v
    }
}

pub fn transform_view_vector_calc(t: &TransInfo, focus: Vec3) -> Vec3 {
    if !t.persp_ortho {
        let cam = [t.viewinv[3][0], t.viewinv[3][1], t.viewinv[3][2]];
        normalize([cam[0] - focus[0], cam[1] - focus[1], cam[2] - focus[2]])
    } else {
        normalize([t.viewinv[2][0], t.viewinv[2][1], t.viewinv[2][2]])
    }
}

pub fn view_vector_calc(t: &TransInfo, focus: Vec3) -> Vec3 {
    transform_view_vector_calc(t, focus)
}

pub fn transdata_check_local_islands(t: &TransInfo, around: i16) -> bool {
    if t.options & (ctx::CURSOR | ctx::TEXTURE_SPACE) != 0 {
        return false;
    }
    around == 2 && matches!(t.obedit_type, "OB_MESH" | "OB_GREASE_PENCIL" | "OB_CURVES")
}

fn det3(m: Mat4) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[1][0] * (m[0][1] * m[2][2] - m[0][2] * m[2][1])
        + m[2][0] * (m[0][1] * m[1][2] - m[0][2] * m[1][1])
}

pub struct RegionView3D {
    pub viewmat: Mat4,
    pub viewinv: Mat4,
    pub persmat: Mat4,
    pub persinv: Mat4,
    pub persp_ortho: bool,
}

pub fn set_transform_view_matrices(t: &mut TransInfo, rv3d: Option<&RegionView3D>) {
    let use_rv3d = t.options & ctx::PAINT_CURVE == 0
        && t.spacetype == SpaceType::View3D
        && t.has_region
        && rv3d.is_some();
    if use_rv3d {
        let rv3d = rv3d.unwrap();
        t.viewmat = rv3d.viewmat;
        t.viewinv = rv3d.viewinv;
        t.persmat = rv3d.persmat;
        t.persinv = rv3d.persinv;
        t.persp_ortho = rv3d.persp_ortho;
    } else {
        t.viewmat = UNIT_M4;
        t.viewinv = UNIT_M4;
        t.persmat = UNIT_M4;
        t.persinv = UNIT_M4;
        t.persp_ortho = true;
    }
    if det3(t.viewmat) < 0.0 {
        t.flag |= tflag::T_VIEW_NEGATIVE;
    } else {
        t.flag &= !tflag::T_VIEW_NEGATIVE;
    }
}

pub struct AspectSources {
    pub image_aspect: [f32; 2],
    pub uv_aspect: [f32; 2],
    pub clip_aspect: [f32; 2],
    pub seq_cursor_aspect: [f32; 2],
}

impl Default for AspectSources {
    fn default() -> Self {
        Self {
            image_aspect: [1.0; 2],
            uv_aspect: [1.0; 2],
            clip_aspect: [1.0; 2],
            seq_cursor_aspect: [1.0; 2],
        }
    }
}

pub fn set_transform_view_aspect(t: &TransInfo, src: &AspectSources) -> Vec3 {
    let mut aspect = [1.0f32; 3];
    match t.spacetype {
        SpaceType::Image => {
            if t.options & ctx::MASK != 0 {
                aspect[0] = src.image_aspect[0];
                aspect[1] = src.image_aspect[1];
            } else if t.options & ctx::PAINT_CURVE != 0 {
                // Pass.
            } else {
                aspect[0] = src.uv_aspect[0];
                aspect[1] = src.uv_aspect[1];
            }
        }
        SpaceType::Sequencer => {
            if t.options & ctx::CURSOR != 0 {
                aspect[0] = src.seq_cursor_aspect[0];
                aspect[1] = src.seq_cursor_aspect[1];
            }
        }
        SpaceType::Clip => {
            aspect[0] = src.clip_aspect[0];
            aspect[1] = src.clip_aspect[1];
        }
        _ => {}
    }
    aspect
}

pub fn convert_view_vec_2d(v2d: &View2D, dx: f64, dy: f64) -> Vec3 {
    [
        (v2d.cur_size_x() as f64 * dx / v2d.mask_size_x() as f64) as f32,
        (v2d.cur_size_y() as f64 * dy / v2d.mask_size_y() as f64) as f32,
        0.0,
    ]
}

pub fn convert_view_vec_2d_mask(v2d: &View2D, dx: f64, dy: f64) -> Vec3 {
    let (mut divx, mut divy) = (v2d.mask_size_x(), v2d.mask_size_y());
    let (mut mulx, mut muly) = (v2d.cur_size_x(), v2d.cur_size_y());
    // Clamp to the smaller scale so mask motion stays uniform.
    if mulx / divx < muly / divy {
        divy = divx;
        muly = mulx;
    } else {
        divx = divy;
        mulx = muly;
    }
    [
        (mulx as f64 * dx / divx as f64) as f32,
        (muly as f64 * dy / divy as f64) as f32,
        0.0,
    ]
}

/// Mouse delta in pixels to transform-space vector, per editor.
pub fn convert_view_vec(t: &TransInfo, v2d: &View2D, dx: f64, dy: f64) -> Vec3 {
    match t.spacetype {
        SpaceType::View3D => {
            if t.options & ctx::PAINT_CURVE != 0 {
                [dx as f32, dy as f32, 0.0]
            } else {
                // Window delta through the inverse view rotation, scaled
                // by the depth factor.
                let right = [t.viewinv[0][0], t.viewinv[0][1], t.viewinv[0][2]];
                let up = [t.viewinv[1][0], t.viewinv[1][1], t.viewinv[1][2]];
                let s = t.zfac;
                [
                    (right[0] * dx as f32 + up[0] * dy as f32) * s,
                    (right[1] * dx as f32 + up[1] * dy as f32) * s,
                    (right[2] * dx as f32 + up[2] * dy as f32) * s,
                ]
            }
        }
        SpaceType::Image | SpaceType::Clip => {
            let mut v = if t.options & ctx::MASK != 0 {
                convert_view_vec_2d_mask(v2d, dx, dy)
            } else if t.options & ctx::PAINT_CURVE != 0 {
                [dx as f32, dy as f32, 0.0]
            } else {
                convert_view_vec_2d(v2d, dx, dy)
            };
            v[0] *= t.aspect[0];
            v[1] *= t.aspect[1];
            v
        }
        SpaceType::Graph | SpaceType::Nla | SpaceType::Node | SpaceType::Sequencer => {
            convert_view_vec_2d(v2d, dx, dy)
        }
        _ => [0.0; 3],
    }
}

pub fn project_float_view_center_fallback(t: &TransInfo) -> [f32; 2] {
    if !t.has_region {
        return [0.0, 0.0];
    }
    [
        t.region_size[0] as f32 * 0.5,
        t.region_size[1] as f32 * 0.5,
    ]
}

/// Project a world point to region pixels. Returns (xy, clipped).
pub fn project_float_view_ex(t: &TransInfo, vec: Vec3, clip: bool) -> ([f32; 2], bool) {
    // persmat columns are basis vectors; w from the fourth row terms.
    let m = t.persmat;
    let x = m[0][0] * vec[0] + m[1][0] * vec[1] + m[2][0] * vec[2] + m[3][0];
    let y = m[0][1] * vec[0] + m[1][1] * vec[1] + m[2][1] * vec[2] + m[3][1];
    let w = m[0][3] * vec[0] + m[1][3] * vec[1] + m[2][3] * vec[2] + m[3][3];
    if w.abs() < 1e-12 {
        return (project_float_view_center_fallback(t), true);
    }
    let ndc = [x / w, y / w];
    let px = [
        (ndc[0] * 0.5 + 0.5) * t.region_size[0] as f32,
        (ndc[1] * 0.5 + 0.5) * t.region_size[1] as f32,
    ];
    let clipped = clip
        && (px[0] < 0.0
            || px[1] < 0.0
            || px[0] > t.region_size[0] as f32
            || px[1] > t.region_size[1] as f32
            || w < 0.0);
    (px, clipped)
}

pub fn project_float_view(t: &TransInfo, vec: Vec3) -> [f32; 2] {
    project_float_view_ex(t, vec, false).0
}

pub fn project_int_view_ex(t: &TransInfo, vec: Vec3, clip: bool) -> ([i32; 2], bool) {
    let (px, clipped) = project_float_view_ex(t, vec, clip);
    ([px[0] as i32, px[1] as i32], clipped)
}

pub fn project_int_view(t: &TransInfo, vec: Vec3) -> [i32; 2] {
    project_int_view_ex(t, vec, false).0
}

pub fn apply_aspect_ratio(t: &TransInfo, vec: &mut [f32; 2]) {
    vec[0] *= t.aspect[0];
    vec[1] *= t.aspect[1];
}

pub fn remove_aspect_ratio(t: &TransInfo, vec: &mut [f32; 2]) {
    vec[0] /= t.aspect[0];
    vec[1] /= t.aspect[1];
}

/// Whether a modal keymap item applies in the current session.
pub fn transform_modal_item_poll(t: &TransInfo, value: i32) -> bool {
    match value {
        modal::CANCEL | modal::CONFIRM => true,
        modal::PROPSIZE | modal::PROPSIZE_UP | modal::PROPSIZE_DOWN => {
            t.flag & tflag::T_PROP_EDIT != 0
        }
        modal::ADD_SNAP | modal::REMOVE_SNAP | modal::EDIT_SNAP_SOURCE_ON
        | modal::EDIT_SNAP_SOURCE_OFF => {
            matches!(t.spacetype, SpaceType::View3D | SpaceType::Image)
        }
        modal::AXIS_X | modal::AXIS_Y | modal::AXIS_Z | modal::PLANE_X | modal::PLANE_Y
        | modal::PLANE_Z | modal::AUTOCONSTRAINT | modal::AUTOCONSTRAINTPLANE
        | modal::CONS_OFF => t.flag & tflag::T_NO_CONSTRAINT == 0,
        modal::NODE_ATTACH_ON | modal::NODE_ATTACH_OFF | modal::NODE_FRAME => {
            t.spacetype == SpaceType::Node
        }
        modal::TRANSLATE => t.mode != TfmMode::Translation,
        modal::ROTATE => t.mode != TfmMode::Rotation,
        modal::RESIZE => t.mode != TfmMode::Resize,
        modal::VERT_EDGE_SLIDE => t.mode != TfmMode::VertEdgeSlide,
        modal::TRACKBALL => t.mode != TfmMode::Trackball,
        modal::ROTATE_NORMALS => {
            t.mode == TfmMode::Rotation && t.data_type_name == "Mesh"
        }
        modal::STRIP_CLAMP => t.spacetype == SpaceType::Sequencer,
        modal::STRIP_OVERLAP_SHUFFLE | modal::STRIP_OVERLAP_RIPPLE
        | modal::STRIP_OVERLAP_OVERWRITE | modal::STRIP_RIPPLE_INSERT => {
            t.spacetype == SpaceType::Sequencer && t.mode == TfmMode::SeqSlide
        }
        _ => true,
    }
}

pub fn transform_modal_keymap() -> &'static [(i32, &'static str, &'static str)] {
    MODAL_KEYMAP_ITEMS
}

/// Modal constraint keys: pressing an axis key cycles global/local/off in
/// the original; here the axis selection state is updated directly.
pub fn transform_event_modal_constraint(t: &mut TransInfo, modal_type: i32) -> bool {
    match modal_type {
        modal::AXIS_X | modal::AXIS_Y | modal::AXIS_Z => {
            let axis = (modal_type - modal::AXIS_X) as usize;
            if t.constraint_axis == Some(axis) {
                t.constraint_axis = None;
            } else {
                t.constraint_axis = Some(axis);
                t.constraint_plane = None;
            }
            true
        }
        modal::PLANE_X | modal::PLANE_Y | modal::PLANE_Z => {
            let axis = (modal_type - modal::PLANE_X) as usize;
            if t.constraint_plane == Some(axis) {
                t.constraint_plane = None;
            } else {
                t.constraint_plane = Some(axis);
                t.constraint_axis = None;
            }
            true
        }
        modal::CONS_OFF => {
            t.constraint_axis = None;
            t.constraint_plane = None;
            true
        }
        _ => false,
    }
}

pub fn tool_settings_update_snap_toggle(t: &mut TransInfo, tool_snap: bool) {
    t.snap_enabled = tool_snap;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransEvent {
    Modal(i32),
    MouseMove,
    ConfirmKey,
    CancelKey,
    Other,
}

/// `transformEvent` state machine core.
pub fn transform_event(t: &mut TransInfo, event: TransEvent) -> OperatorStatus {
    match event {
        TransEvent::CancelKey => {
            t.state = TransState::Cancel;
            OperatorStatus::Cancelled
        }
        TransEvent::ConfirmKey => {
            t.state = TransState::Confirm;
            OperatorStatus::Finished
        }
        TransEvent::Modal(value) => {
            if !transform_modal_item_poll(t, value) {
                return OperatorStatus::RunningModal;
            }
            match value {
                modal::CANCEL => {
                    t.state = TransState::Cancel;
                    OperatorStatus::Cancelled
                }
                modal::CONFIRM => {
                    t.state = TransState::Confirm;
                    OperatorStatus::Finished
                }
                modal::SNAP_TOGGLE => {
                    t.snap_enabled = !t.snap_enabled;
                    t.redraw = RedrawFlag::Hard;
                    OperatorStatus::RunningModal
                }
                modal::SNAP_INV_ON => {
                    t.snap_enabled = false;
                    OperatorStatus::RunningModal
                }
                modal::SNAP_INV_OFF => {
                    t.snap_enabled = true;
                    OperatorStatus::RunningModal
                }
                modal::PRECISION => {
                    t.precision = !t.precision;
                    OperatorStatus::RunningModal
                }
                modal::PROPSIZE_UP => {
                    t.prop_size *= 1.1;
                    t.redraw = RedrawFlag::Soft;
                    OperatorStatus::RunningModal
                }
                modal::PROPSIZE_DOWN => {
                    t.prop_size /= 1.1;
                    t.redraw = RedrawFlag::Soft;
                    OperatorStatus::RunningModal
                }
                modal::AUTOIK_LEN_INC => {
                    t.autoik_chainlen += 1;
                    t.redraw = RedrawFlag::Hard;
                    OperatorStatus::RunningModal
                }
                modal::AUTOIK_LEN_DEC => {
                    if t.autoik_chainlen > 0 {
                        t.autoik_chainlen -= 1;
                    }
                    t.redraw = RedrawFlag::Hard;
                    OperatorStatus::RunningModal
                }
                modal::TRANSLATE => {
                    t.mode = TfmMode::Translation;
                    t.redraw = RedrawFlag::Hard;
                    OperatorStatus::RunningModal
                }
                modal::ROTATE => {
                    t.mode = TfmMode::Rotation;
                    t.redraw = RedrawFlag::Hard;
                    OperatorStatus::RunningModal
                }
                modal::RESIZE => {
                    t.mode = TfmMode::Resize;
                    t.redraw = RedrawFlag::Hard;
                    OperatorStatus::RunningModal
                }
                _ => {
                    if transform_event_modal_constraint(t, value) {
                        t.redraw = RedrawFlag::Hard;
                    }
                    OperatorStatus::RunningModal
                }
            }
        }
        TransEvent::MouseMove => {
            if t.state == TransState::Starting {
                t.state = TransState::Running;
            }
            t.redraw = RedrawFlag::Hard;
            OperatorStatus::RunningModal
        }
        TransEvent::Other => OperatorStatus::RunningModal,
    }
}

/// Center of selected locations by pivot mode. Returns (3D, 2D) centers.
pub fn calculate_transform_center(
    locations: &[Vec3],
    center_mode: i16,
    cursor: Vec3,
    active: Option<Vec3>,
) -> Option<(Vec3, [f32; 2])> {
    if locations.is_empty() {
        return None;
    }
    let center = match center_mode {
        1 => cursor,                       // V3D_AROUND_CURSOR
        4 => active.unwrap_or(locations[0]), // V3D_AROUND_ACTIVE
        0 => {
            // Bounds center.
            let mut mn = locations[0];
            let mut mx = locations[0];
            for l in locations {
                for i in 0..3 {
                    mn[i] = mn[i].min(l[i]);
                    mx[i] = mx[i].max(l[i]);
                }
            }
            [
                (mn[0] + mx[0]) * 0.5,
                (mn[1] + mx[1]) * 0.5,
                (mn[2] + mx[2]) * 0.5,
            ]
        }
        _ => {
            // Median point.
            let mut sum = [0.0f32; 3];
            for l in locations {
                for i in 0..3 {
                    sum[i] += l[i];
                }
            }
            let n = locations.len() as f32;
            [sum[0] / n, sum[1] / n, sum[2] / n]
        }
    };
    Some((center, [center[0], center[1]]))
}

pub fn transinfo_show_overlay(t: &TransInfo) -> bool {
    if !t.is_active_region {
        return false;
    }
    match t.spacetype {
        SpaceType::Graph => true,
        SpaceType::View3D | SpaceType::Image | SpaceType::Sequencer | SpaceType::Action
        | SpaceType::Clip => t.overlay_enabled,
        _ => false,
    }
}

/// Overlay draw decisions (geometry itself is a caller hook).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayDraw {
    pub view: bool,
    pub pixel: bool,
    pub autokey_warning: bool,
}

pub fn draw_transform_overlay(t: &TransInfo, autokey_on: bool) -> OverlayDraw {
    let show = transinfo_show_overlay(t);
    OverlayDraw {
        view: show,
        pixel: show,
        autokey_warning: show && autokey_on,
    }
}

/// Persist operator values for redo (`saveTransform`).
pub fn save_transform(t: &mut TransInfo) {
    t.saved_values = t.values_final.to_vec();
    t.saved_values.push(t.prop_size);
    t.saved_values.push(if t.snap_enabled { 1.0 } else { 0.0 });
}

/// Session initialization (`initTransform`): returns false when there is
/// nothing to transform.
pub fn init_transform(t: &mut TransInfo, mode: TfmMode, data_len_all: i32) -> bool {
    t.mode = mode;
    t.state = TransState::Starting;
    t.redraw = RedrawFlag::Hard;
    t.data_len_all = data_len_all;
    if data_len_all == 0 {
        return false;
    }
    if t.options & ctx::AUTOCONFIRM != 0 {
        t.state = TransState::Running;
    }
    true
}

/// One apply pass (`transformApply`).
pub fn transform_apply(t: &mut TransInfo, mode_fn: impl FnOnce(&mut TransInfo)) -> bool {
    let mut ran = false;
    if t.redraw == RedrawFlag::Hard {
        mode_fn(t);
        ran = true;
    }
    t.redraw = RedrawFlag::Nothing;
    if t.options & ctx::AUTOCONFIRM != 0 {
        t.state = TransState::Confirm;
    }
    ran
}

/// Session teardown (`transformEnd`).
pub fn transform_end(t: &mut TransInfo) -> OperatorStatus {
    match t.state {
        TransState::Starting | TransState::Running => OperatorStatus::RunningModal,
        TransState::Cancel => OperatorStatus::Cancelled,
        TransState::Confirm => OperatorStatus::Finished,
    }
}

pub fn check_use_axis_matrix(t: &TransInfo) -> bool {
    t.flag & tflag::T_EDIT != 0
        && t.around == 2
        && matches!(
            t.obedit_type,
            "OB_MESH" | "OB_CURVES_LEGACY" | "OB_MBALL" | "OB_ARMATURE"
        )
}

pub fn transform_apply_matrix(
    t: &TransInfo,
    mode_matrix_fn: Option<fn(&TransInfo) -> Mat4>,
) -> Option<Mat4> {
    mode_matrix_fn.map(|f| f(t))
}

pub fn transform_final_value_get(t: &TransInfo, value_num: usize) -> Vec<f32> {
    t.values_final[..value_num.min(4)].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_vector_ortho_and_persp() {
        let mut t = TransInfo::default();
        t.viewinv[2] = [0.0, 0.0, 2.0, 0.0];
        assert_eq!(transform_view_vector_calc(&t, [0.0; 3]), [0.0, 0.0, 1.0]);
        t.persp_ortho = false;
        t.viewinv[3] = [0.0, 0.0, 10.0, 1.0];
        assert_eq!(view_vector_calc(&t, [0.0; 3]), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn convert_vec_2d_and_mask() {
        let v2d = View2D { cur: [0.0, 2.0, 0.0, 1.0], mask: [0, 200, 0, 100] };
        assert_eq!(convert_view_vec_2d(&v2d, 100.0, 100.0), [1.0, 1.0, 0.0]);
        // Mask variant clamps to uniform scale.
        assert_eq!(convert_view_vec_2d_mask(&v2d, 100.0, 100.0), [1.0, 1.0, 0.0]);
    }

    #[test]
    fn modal_poll_and_events() {
        let mut t = TransInfo::default();
        assert!(!transform_modal_item_poll(&t, modal::TRANSLATE));
        assert!(transform_modal_item_poll(&t, modal::ROTATE));
        assert_eq!(
            transform_event(&mut t, TransEvent::Modal(modal::AXIS_X)),
            OperatorStatus::RunningModal
        );
        assert_eq!(t.constraint_axis, Some(0));
        assert_eq!(
            transform_event(&mut t, TransEvent::Modal(modal::CONFIRM)),
            OperatorStatus::Finished
        );
        assert_eq!(transform_end(&t), OperatorStatus::Finished);
        assert_eq!(MODAL_KEYMAP_ITEMS.len(), 40);
    }

    #[test]
    fn center_modes_and_lifecycle() {
        let locs = vec![[0.0, 0.0, 0.0], [2.0, 4.0, 6.0]];
        let (c, _) = calculate_transform_center(&locs, 0, [9.0; 3], None).unwrap();
        assert_eq!(c, [1.0, 2.0, 3.0]);
        let (c, _) = calculate_transform_center(&locs, 1, [9.0; 3], None).unwrap();
        assert_eq!(c, [9.0; 3]);
        assert!(calculate_transform_center(&[], 3, [0.0; 3], None).is_none());

        let mut t = TransInfo::default();
        assert!(!init_transform(&mut t, TfmMode::Translation, 0));
        assert!(init_transform(&mut t, TfmMode::Translation, 3));
        assert!(transform_apply(&mut t, |_| {}));
        save_transform(&mut t);
        assert_eq!(t.saved_values.len(), 6);
    }

    #[test]
    fn projection_and_aspect() {
        let t = TransInfo::default();
        assert_eq!(project_float_view(&t, [0.0, 0.0, 0.0]), [400.0, 300.0]);
        let mut t2 = TransInfo { aspect: [2.0, 0.5, 1.0], ..Default::default() };
        let mut v = [1.0, 1.0];
        apply_aspect_ratio(&t2, &mut v);
        assert_eq!(v, [2.0, 0.5]);
        remove_aspect_ratio(&t2, &mut v);
        assert_eq!(v, [1.0, 1.0]);
        t2.flag |= tflag::T_EDIT;
        t2.around = 2;
        t2.obedit_type = "OB_MESH";
        assert!(check_use_axis_matrix(&t2));
    }
}

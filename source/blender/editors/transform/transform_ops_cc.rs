
// #![allow(dead_code)]
// Transform operator definitions: idnames, modes, properties, polls and registration order.
//
// Self-contained Rust equivalent over local stand-in types: the mode's
// configuration, value computation and per-element application are real;
// Blender context, RNA, drawing and the snap/modal event machinery that
// feed these values in the full editor are represented by plain inputs.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_ops.cc";
pub const ORIGINAL_LINES: u32 = 1591;
pub const STATUS: &str = "written-partial: operator exec/invoke, RNA registration and keymap binding represented by tables";

pub type Vec3 = [f32; 3];
/// Row-major 3x3 matrix: `m[row][col]`, applied as `m * v`.
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];

pub const T_NO_CONSTRAINT: u32 = 1 << 2;
pub const T_NULL_ONE: u32 = 1 << 3;
pub const T_NO_PROJECT: u32 = 1 << 14;
pub const TD_SKIP: u32 = 1 << 7;

pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_normalize(a: Vec3) -> Vec3 {
    let l = v_len(a);
    if l > 0.0 { v_scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn v_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { v_add(a, v_scale(v_sub(b, a), t)) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn clampf(v: f32, lo: f32, hi: f32) -> f32 { if v < lo { lo } else if v > hi { hi } else { v } }

pub fn mat_vec(m: &Mat3, v: Vec3) -> Vec3 {
    [v_dot(m[0], v), v_dot(m[1], v), v_dot(m[2], v)]
}
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0f32; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        r[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j];
    } }
    r
}
pub fn mat_transpose(m: &Mat3) -> Mat3 {
    [[m[0][0],m[1][0],m[2][0]],[m[0][1],m[1][1],m[2][1]],[m[0][2],m[1][2],m[2][2]]]
}
pub fn mat_diag(s: Vec3) -> Mat3 { [[s[0],0.0,0.0],[0.0,s[1],0.0],[0.0,0.0,s[2]]] }
/// Column lengths of a matrix (the scale it carries, ignoring sign).
pub fn mat3_to_size(m: &Mat3) -> Vec3 {
    let mut s = [0.0f32; 3];
    for j in 0..3 { s[j] = (m[0][j]*m[0][j] + m[1][j]*m[1][j] + m[2][j]*m[2][j]).sqrt(); }
    s
}
pub fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    axis_angle_sincos_to_mat3(axis, angle.sin(), angle.cos())
}
pub fn axis_angle_sincos_to_mat3(axis: Vec3, sin: f32, cos: f32) -> Mat3 {
    let a = v_normalize(axis);
    let (x, y, z) = (a[0], a[1], a[2]);
    let t = 1.0 - cos;
    [
        [t*x*x + cos,     t*x*y - sin*z,   t*x*z + sin*y],
        [t*x*y + sin*z,   t*y*y + cos,     t*y*z - sin*x],
        [t*x*z - sin*y,   t*y*z + sin*x,   t*z*z + cos],
    ]
}

/// Stand-in for one transformed element (upstream `TransData` subset).
#[derive(Clone, Debug)]
pub struct TransData {
    pub loc: Vec3,
    pub iloc: Vec3,
    pub center: Vec3,
    /// Proportional-editing / falloff weight in 0..=1.
    pub factor: f32,
    /// Initial scalar value (radius, tilt, crease, ...).
    pub ival: f32,
    pub val: f32,
    pub has_val: bool,
    pub skip: bool,
    pub protectflag: u16,
    pub mtx: Mat3,
    pub smtx: Mat3,
}
impl TransData {
    pub fn new(iloc: Vec3) -> Self {
        TransData { loc: iloc, iloc, center: iloc, factor: 1.0, ival: 0.0, val: 0.0,
                    has_val: false, skip: false, protectflag: 0,
                    mtx: IDENTITY3, smtx: IDENTITY3 }
    }
    pub fn with_val(mut self, ival: f32) -> Self {
        self.ival = ival; self.val = ival; self.has_val = true; self
    }
}

/// Mouse-input kinds (upstream `INPUT_*`, order preserved).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseInput {
    None, Vector, Spring, SpringFlip, SpringDelta, Angle, AngleSpring,
    Trackball, HorizontalRatio, HorizontalAbsolute, VerticalRatio,
    VerticalAbsolute, CustomRatio, CustomRatioFlip, Error, ErrorDash,
}

/// Static description of a transform mode (upstream `TransModeInfo` +
/// the fields its init function installs).
#[derive(Clone, Copy, Debug)]
pub struct ModeConfig {
    pub mode: i32,
    pub flags: u32,
    pub mouse_input: MouseInput,
    pub idx_max: usize,
    pub increment: f32,
    pub increment_precision: f32,
    pub has_transform_matrix_fn: bool,
    pub has_handle_event_fn: bool,
    pub has_snap_fns: bool,
}

/// Modal state feeding a mode: raw values, modal offset, optional typed
/// numeric input, and increment snapping.
#[derive(Clone, Copy, Debug, Default)]
pub struct TransState {
    pub values: [f32; 4],
    pub modal_offset: [f32; 4],
    pub num_input: Option<[f32; 4]>,
    pub snap_increment_active: bool,
    pub increment: f32,
}
impl TransState {
    pub fn scalar(v: f32) -> Self {
        let mut s = TransState::default();
        s.values[0] = v;
        s
    }
    /// values + modal offset, snapped to the increment when active,
    /// then overridden by typed numeric input when present.
    pub fn final_values(&self) -> [f32; 4] {
        let mut out = [0.0f32; 4];
        for i in 0..4 {
            let mut v = self.values[i] + self.modal_offset[i];
            if self.snap_increment_active && self.increment != 0.0 {
                v = (v / self.increment).round() * self.increment;
            }
            out[i] = v;
        }
        if let Some(num) = self.num_input { out = num; }
        out
    }
    pub fn final_scalar(&self) -> f32 { self.final_values()[0] }
    pub fn has_num_input(&self) -> bool { self.num_input.is_some() }
}

pub fn header_scalar(label: &str, value: f32, proptext: &str) -> String {
    if proptext.is_empty() {
        format!("{}: {:.4}", label, value)
    } else {
        format!("{}: {:.4} {}", label, value, proptext)
    }
}
pub fn header_degrees(label: &str, radians: f32, proptext: &str) -> String {
    let deg = radians.to_degrees();
    if proptext.is_empty() {
        format!("{}: {:.2}\u{00b0}", label, deg)
    } else {
        format!("{}: {:.2}\u{00b0} {}", label, deg, proptext)
    }
}

#[cfg(test)]
pub(crate) fn assert_close(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-5, "{} != {}", a, b);
}
#[cfg(test)]
pub(crate) fn assert_vec_close(a: Vec3, b: Vec3) {
    for i in 0..3 { assert_close(a[i], b[i]); }
}

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 11;
pub const MODAL_FLAGS: u32 = OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_BLOCKING;

// Property-group flags selecting shared property sets.
pub const P_ORIENT_AXIS: u32 = 1 << 0;
pub const P_ORIENT_MATRIX: u32 = 1 << 1;
pub const P_CONSTRAINT: u32 = 1 << 2;
pub const P_PROPORTIONAL: u32 = 1 << 3;
pub const P_MIRROR: u32 = 1 << 4;
pub const P_ALIGN_SNAP: u32 = 1 << 5;
pub const P_GPENCIL_EDIT: u32 = 1 << 6;
pub const P_CENTER: u32 = 1 << 7;
pub const P_POST_TRANSFORM: u32 = 1 << 8;
pub const P_OPTIONS: u32 = 1 << 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollKind {
    ActiveScreenAndScene, EditMesh, ScreenActive, RegionView3dActive,
    ObjectActiveOnly, SequencerActive, View3dActive, AreaActive,
    RegionActive, ShearPoll, TiltPoll, DeleteOrientationPoll,
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    /// eTfmMode value, or -1 for non-mode operators.
    pub mode: i32,
    pub flags: u32,
    pub poll: PollKind,
    pub property_groups: u32,
}
const fn op(idname: &'static str, name: &'static str, mode: i32,
            poll: PollKind) -> OperatorDef {
    OperatorDef { idname, name, mode, flags: MODAL_FLAGS, poll,
                  property_groups: P_ORIENT_AXIS | P_ORIENT_MATRIX | P_CONSTRAINT
                      | P_PROPORTIONAL | P_MIRROR | P_ALIGN_SNAP | P_GPENCIL_EDIT
                      | P_CENTER | P_POST_TRANSFORM | P_OPTIONS }
}

const fn op_flags(idname: &'static str, name: &'static str, mode: i32,
                  poll: PollKind, flags: u32, groups: u32) -> OperatorDef {
    OperatorDef { idname, name, mode, flags, poll, property_groups: groups }
}
const ALL_GROUPS: u32 = P_ORIENT_AXIS | P_ORIENT_MATRIX | P_CONSTRAINT
    | P_PROPORTIONAL | P_MIRROR | P_ALIGN_SNAP | P_GPENCIL_EDIT
    | P_CENTER | P_POST_TRANSFORM | P_OPTIONS;

/// The modal transform operators, in registration order.
pub const TRANSFORM_OPERATORS: &[OperatorDef] = &[
    op("TRANSFORM_OT_translate", "Move", 1, PollKind::ActiveScreenAndScene),
    op("TRANSFORM_OT_rotate", "Rotate", 2, PollKind::ActiveScreenAndScene),
    op("TRANSFORM_OT_tosphere", "To Sphere", 5, PollKind::ScreenActive),
    op("TRANSFORM_OT_resize", "Resize", 3, PollKind::ActiveScreenAndScene),
    op("TRANSFORM_OT_skin_resize", "Skin Resize", 4, PollKind::EditMesh),
    op("TRANSFORM_OT_shear", "Shear", 6, PollKind::ShearPoll),
    op_flags("TRANSFORM_OT_bend", "Bend", 7, PollKind::RegionView3dActive,
             MODAL_FLAGS | OPTYPE_DEPENDS_ON_CURSOR, ALL_GROUPS),
    op("TRANSFORM_OT_shrink_fatten", "Shrink/Fatten", 8, PollKind::EditMesh),
    op("TRANSFORM_OT_push_pull", "Push/Pull", 11, PollKind::ScreenActive),
    op("TRANSFORM_OT_tilt", "Tilt", 9, PollKind::TiltPoll),
    op("TRANSFORM_OT_trackball", "Trackball", 10, PollKind::ScreenActive),
    op("TRANSFORM_OT_mirror", "Mirror", 14, PollKind::ActiveScreenAndScene),
    op("TRANSFORM_OT_bbone_resize", "Scale B-Bone", 15, PollKind::ObjectActiveOnly),
    op("TRANSFORM_OT_edge_slide", "Edge Slide", 30, PollKind::EditMesh),
    op_flags("TRANSFORM_OT_vert_slide", "Vertex Slide", 31, PollKind::EditMesh,
             MODAL_FLAGS | OPTYPE_DEPENDS_ON_CURSOR, ALL_GROUPS),
    op("TRANSFORM_OT_edge_crease", "Edge Crease", 12, PollKind::EditMesh),
    op("TRANSFORM_OT_vert_crease", "Vertex Crease", 13, PollKind::EditMesh),
    op("TRANSFORM_OT_edge_bevelweight", "Edge Bevel Weight", 28, PollKind::EditMesh),
    op("TRANSFORM_OT_seq_slide", "Sequence Slide", 32, PollKind::SequencerActive),
    op("TRANSFORM_OT_rotate_normal", "Rotate Normals", 34, PollKind::EditMesh),
];
/// Non-mode operators registered after the modal ones.
pub const AUX_OPERATORS: &[OperatorDef] = &[
    op("TRANSFORM_OT_transform", "Transform", -1, PollKind::ActiveScreenAndScene),
    op_flags("TRANSFORM_OT_select_orientation", "Select Orientation", -1, PollKind::View3dActive, OPTYPE_UNDO, 0),
    op_flags("TRANSFORM_OT_create_orientation", "Create Orientation", -1, PollKind::AreaActive, OPTYPE_REGISTER | OPTYPE_UNDO, 0),
    op_flags("TRANSFORM_OT_delete_orientation", "Delete Orientation", -1, PollKind::DeleteOrientationPoll, OPTYPE_UNDO, 0),
    op_flags("TRANSFORM_OT_from_gizmo", "Transform from Gizmo", -1, PollKind::RegionActive, 0, 0),
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    TRANSFORM_OPERATORS.iter().chain(AUX_OPERATORS.iter())
        .find(|o| o.idname == idname)
}
pub fn operator_for_mode(mode: i32) -> Option<&'static OperatorDef> {
    TRANSFORM_OPERATORS.iter().find(|o| o.mode == mode)
}
/// Idnames receiving the modal keymap, in order.
pub fn modal_keymap_idnames() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = TRANSFORM_OPERATORS.iter().map(|o| o.idname).collect();
    v.push("TRANSFORM_OT_transform");
    v
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind { Bool, Float, FloatArray, Enum, EnumFlag, String, BoolArray }
#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: PropKind,
    pub array_len: usize,
    pub hidden: bool,
}
const fn prop(identifier: &'static str, kind: PropKind) -> PropDef {
    PropDef { identifier, kind, array_len: 0, hidden: false }
}
const fn prop_h(identifier: &'static str, kind: PropKind) -> PropDef {
    PropDef { identifier, kind, array_len: 0, hidden: true }
}
const fn prop_arr(identifier: &'static str, kind: PropKind, len: usize,
                  hidden: bool) -> PropDef {
    PropDef { identifier, kind, array_len: len, hidden }
}
/// Shared properties every modal transform operator carries.
pub const COMMON_PROPERTIES: &[PropDef] = &[
    prop("orient_axis", PropKind::Enum),
    prop("orient_axis_ortho", PropKind::Enum),
    prop("orient_type", PropKind::Enum),
    prop_arr("orient_matrix", PropKind::FloatArray, 9, true),
    prop_h("orient_matrix_type", PropKind::Enum),
    prop_arr("constraint_axis", PropKind::BoolArray, 3, false),
    prop("mirror", PropKind::Bool),
    prop("use_proportional_edit", PropKind::Bool),
    prop("proportional_edit_falloff", PropKind::Enum),
    prop("proportional_size", PropKind::Float),
    prop("use_proportional_connected", PropKind::Bool),
    prop("use_proportional_projected", PropKind::Bool),
    prop_h("snap", PropKind::Bool),
    prop_h("snap_elements", PropKind::EnumFlag),
    prop("use_snap_project", PropKind::Bool),
    prop_h("snap_target", PropKind::Enum),
    prop_h("use_snap_self", PropKind::Bool),
    prop_h("use_snap_edit", PropKind::Bool),
    prop_h("use_snap_nonedit", PropKind::Bool),
    prop_h("use_snap_selectable", PropKind::Bool),
    prop_arr("snap_point", PropKind::FloatArray, 3, true),
    prop_h("snap_align", PropKind::Bool),
    prop_arr("snap_normal", PropKind::FloatArray, 3, true),
    prop_h("gpencil_strokes", PropKind::Bool),
    prop_h("cursor_transform", PropKind::Bool),
    prop_h("texture_space", PropKind::Bool),
    prop_h("remove_on_cancel", PropKind::Bool),
    prop_h("use_duplicated_keyframes", PropKind::Bool),
    prop("correct_uv", PropKind::Bool),
    prop_arr("center_override", PropKind::FloatArray, 3, true),
    prop_h("view2d_edge_pan", PropKind::Bool),
    prop_h("release_confirm", PropKind::Bool),
    prop_h("use_accurate", PropKind::Bool),
    prop_h("use_automerge_and_split", PropKind::Bool),
    prop_h("translate_origin", PropKind::Bool),
];
/// Mode-specific value property per operator idname.
pub fn value_property(idname: &str) -> Option<PropDef> {
    Some(match idname {
        "TRANSFORM_OT_translate" => prop_arr("value", PropKind::FloatArray, 3, false),
        "TRANSFORM_OT_resize" => prop_arr("value", PropKind::FloatArray, 3, false),
        "TRANSFORM_OT_skin_resize" => prop_arr("value", PropKind::FloatArray, 3, false),
        "TRANSFORM_OT_trackball" => prop_arr("value", PropKind::FloatArray, 2, false),
        "TRANSFORM_OT_rotate" => prop("value", PropKind::Float),
        "TRANSFORM_OT_tilt" => prop("value", PropKind::Float),
        "TRANSFORM_OT_bend" => prop_arr("value", PropKind::FloatArray, 1, false),
        "TRANSFORM_OT_shear" => prop("angle", PropKind::Float),
        "TRANSFORM_OT_push_pull" => prop("value", PropKind::Float),
        "TRANSFORM_OT_shrink_fatten" => prop("value", PropKind::Float),
        "TRANSFORM_OT_tosphere" => prop("value", PropKind::Float),
        "TRANSFORM_OT_bbone_resize" => prop_arr("value", PropKind::FloatArray, 3, false),
        "TRANSFORM_OT_edge_slide" => prop("value", PropKind::Float),
        "TRANSFORM_OT_vert_slide" => prop("value", PropKind::Float),
        "TRANSFORM_OT_edge_crease" => prop("value", PropKind::Float),
        "TRANSFORM_OT_vert_crease" => prop("value", PropKind::Float),
        "TRANSFORM_OT_edge_bevelweight" => prop("value", PropKind::Float),
        "TRANSFORM_OT_seq_slide" => prop_arr("value", PropKind::FloatArray, 2, false),
        "TRANSFORM_OT_rotate_normal" => prop("value", PropKind::Float),
        "TRANSFORM_OT_transform" => prop_arr("value", PropKind::FloatArray, 4, false),
        _ => return None,
    })
}
/// Extra mode-specific boolean/array properties.
pub fn extra_properties(idname: &str) -> Vec<PropDef> {
    match idname {
        "TRANSFORM_OT_resize" => vec![prop_arr("mouse_dir_constraint",
                                            PropKind::FloatArray, 3, false)],
        "TRANSFORM_OT_shrink_fatten" => vec![prop("use_even_offset", PropKind::Bool)],
        "TRANSFORM_OT_edge_slide" => vec![
            prop_h("single_side", PropKind::Bool),
            prop("use_even", PropKind::Bool),
            prop("flipped", PropKind::Bool),
            prop("use_clamp", PropKind::Bool),
        ],
        "TRANSFORM_OT_vert_slide" => vec![
            prop("use_even", PropKind::Bool),
            prop("flipped", PropKind::Bool),
            prop("use_clamp", PropKind::Bool),
            prop_arr("direction", PropKind::FloatArray, 3, false),
        ],
        "TRANSFORM_OT_seq_slide" => vec![
            prop("use_restore_handle_selection", PropKind::Bool),
            prop("overlap_mode", PropKind::Enum),
        ],
        "TRANSFORM_OT_transform" => vec![prop("mode", PropKind::Enum)],
        "TRANSFORM_OT_create_orientation" => vec![
            prop("name", PropKind::String),
            prop("use_view", PropKind::Bool),
            prop("use", PropKind::Bool),
            prop("overwrite", PropKind::Bool),
        ],
        "TRANSFORM_OT_select_orientation" => vec![prop("orientation", PropKind::Enum)],
        _ => vec![],
    }
}
/// RNA enum items for the generic transform operator's mode property:
/// (value, identifier, name). Values are eTfmMode.
pub const TRANSFORM_MODE_ENUM: &[(i32, &str, &str)] = &[
    (-1, "INIT", "Init"), (0, "DUMMY", "Dummy"),
    (1, "TRANSLATION", "Translation"), (2, "ROTATION", "Rotation"),
    (3, "RESIZE", "Resize"), (4, "SKIN_RESIZE", "Skin Resize"),
    (5, "TOSPHERE", "To Sphere"), (6, "SHEAR", "Shear"),
    (7, "BEND", "Bend"), (8, "SHRINKFATTEN", "Shrink/Fatten"),
    (9, "TILT", "Tilt"), (10, "TRACKBALL", "Trackball"),
    (11, "PUSHPULL", "Push/Pull"), (12, "CREASE", "Crease"),
    (13, "VERTEX_CREASE", "Vertex Crease"), (14, "MIRROR", "Mirror"),
    (15, "BONE_SIZE", "Bone Size"), (16, "BONE_ENVELOPE", "Bone Envelope"),
    (33, "BONE_ENVELOPE_DIST", "Bone Envelope Distance"),
    (17, "CURVE_SHRINKFATTEN", "Curve Shrink/Fatten"),
    (18, "MASK_SHRINKFATTEN", "Mask Shrink/Fatten"),
    (19, "BONE_ROLL", "Bone Roll"),
    (20, "TIME_TRANSLATE", "Time Translate"),
    (21, "TIME_SLIDE", "Time Slide"), (22, "TIME_SCALE", "Time Scale"),
    (23, "TIME_EXTEND", "Time Extend"), (28, "BWEIGHT", "Bevel Weight"),
    (29, "ALIGN", "Align"), (30, "EDGESLIDE", "Edge Slide"),
    (32, "SEQSLIDE", "Sequence Slide"),
    (35, "GPENCIL_OPACITY", "Grease Pencil Opacity"),
];
pub fn mode_enum_identifier(mode: i32) -> Option<&'static str> {
    TRANSFORM_MODE_ENUM.iter().find(|(v, _, _)| *v == mode).map(|(_, id, _)| *id)
}
/// Gizmo drag action -> operator idname (from-gizmo invoke).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoDragAction { Translate, Rotate, Scale, Other }
pub fn gizmo_operator(drag: GizmoDragAction) -> Option<&'static str> {
    match drag {
        GizmoDragAction::Translate => Some("TRANSFORM_OT_translate"),
        GizmoDragAction::Rotate => Some("TRANSFORM_OT_rotate"),
        GizmoDragAction::Scale => Some("TRANSFORM_OT_resize"),
        GizmoDragAction::Other => None,
    }
}
/// Poll-property rule sketch: proportional/snap properties are only
/// editable when the corresponding feature is enabled in the editor.
pub fn poll_property_visible(identifier: &str, proportional_enabled: bool,
                             snap_enabled: bool) -> bool {
    if identifier.starts_with("proportional") || identifier == "use_proportional_edit" {
        return proportional_enabled || identifier == "use_proportional_edit";
    }
    if identifier.starts_with("snap") || identifier.starts_with("use_snap") {
        return snap_enabled || identifier == "snap";
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_table() {
        assert_eq!(TRANSFORM_OPERATORS.len(), 20);
        assert_eq!(AUX_OPERATORS.len(), 5);
        assert_eq!(operator_for_mode(1).unwrap().idname, "TRANSFORM_OT_translate");
        assert_eq!(operator_for_mode(30).unwrap().name, "Edge Slide");
        assert!(operator_for_mode(99).is_none());
        let bend = operator_by_idname("TRANSFORM_OT_bend").unwrap();
        assert_ne!(bend.flags & OPTYPE_DEPENDS_ON_CURSOR, 0);
        assert_eq!(modal_keymap_idnames().len(), 21);
    }
    #[test]
    fn properties_and_enum() {
        assert!(COMMON_PROPERTIES.iter().any(|p| p.identifier == "constraint_axis"));
        assert_eq!(value_property("TRANSFORM_OT_shear").unwrap().identifier, "angle");
        assert_eq!(value_property("TRANSFORM_OT_trackball").unwrap().array_len, 2);
        assert!(value_property("TRANSFORM_OT_mirror").is_none());
        assert_eq!(extra_properties("TRANSFORM_OT_edge_slide").len(), 4);
        assert_eq!(mode_enum_identifier(12), Some("CREASE"));
        assert_eq!(gizmo_operator(GizmoDragAction::Scale),
                   Some("TRANSFORM_OT_resize"));
        assert!(!poll_property_visible("snap_point", true, false));
        assert!(poll_property_visible("snap", true, false));
    }
}

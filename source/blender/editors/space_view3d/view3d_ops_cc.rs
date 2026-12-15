//! 3D-view operator registration and copy/paste buffer operators.
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_ops.cc";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial: clipboard file IO, object duplication and keymap registration omitted (operator tables and registration order provided)";


/// Minimal 3-vector used in place of the upstream math library types.
pub type Vec3 = [f32; 3];
/// Minimal quaternion in `(w, x, y, z)` order.
pub type Quat = [f32; 4];

pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 {
    let l = v_len(a);
    if l > 1e-12 { v_scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn v_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { v_add(a, v_scale(v_sub(b, a), t)) }

pub fn q_norm(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-12 { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] } else { [1.0, 0.0, 0.0, 0.0] }
}
pub fn q_mul(a: Quat, b: Quat) -> Quat {
    q_norm([
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ])
}
pub fn q_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let a = v_norm(axis);
    let s = (angle * 0.5).sin();
    q_norm([ (angle * 0.5).cos(), a[0] * s, a[1] * s, a[2] * s ])
}
/// Rotate `v` by unit quaternion `q`.
pub fn q_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let t = v_scale(v_cross(u, v), 2.0);
    v_add(v_add(v, v_scale(t, q[0])), v_cross(u, t))
}
/// Spherical interpolation between unit quaternions.
pub fn q_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut bb = b;
    if dot < 0.0 { dot = -dot; bb = [-b[0], -b[1], -b[2], -b[3]]; }
    if dot > 0.9995 {
        return q_norm([
            a[0] + (bb[0] - a[0]) * t, a[1] + (bb[1] - a[1]) * t,
            a[2] + (bb[2] - a[2]) * t, a[3] + (bb[3] - a[3]) * t,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let s = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / s;
    let wb = (t * theta).sin() / s;
    [a[0] * wa + bb[0] * wb, a[1] * wa + bb[1] * wb,
     a[2] * wa + bb[2] * wb, a[3] * wa + bb[3] * wb]
}

/// Perspective mode values verified against DNA `eRegionView3D_Persp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum Persp { Ortho = 0, Persp = 1, CamOb = 2 }

/// Axis-view values verified against DNA `eRegionView3D_View`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ViewAxis {
    User = 0, Front = 1, Back = 2, Left = 3, Right = 4, Top = 5, Bottom = 6, Camera = 8,
}
impl ViewAxis {
    pub fn is_axis(self) -> bool { matches!(self, Self::Front | Self::Back | Self::Left | Self::Right | Self::Top | Self::Bottom) }
}

/// Stand-in for the region view state the navigation operators mutate.
#[derive(Clone, Copy, Debug)]
pub struct RegionView3d {
    pub ofs: Vec3,
    pub dist: f32,
    pub viewquat: Quat,
    pub persp: Persp,
    pub view: ViewAxis,
    pub camdx: f32,
    pub camdy: f32,
    pub camzoom: f32,
    pub lens: f32,
    pub clip_start: f32,
    pub clip_end: f32,
}
impl Default for RegionView3d {
    fn default() -> Self {
        Self { ofs: [0.0; 3], dist: 10.0, viewquat: [1.0, 0.0, 0.0, 0.0],
               persp: Persp::Persp, view: ViewAxis::User,
               camdx: 0.0, camdy: 0.0, camzoom: 0.0, lens: 50.0,
               clip_start: 0.1, clip_end: 1000.0 }
    }
}
impl RegionView3d {
    /// Camera location implied by offset, distance and orientation.
    pub fn eye(&self) -> Vec3 {
        v_add(self.ofs, q_rotate(self.viewquat, [0.0, 0.0, self.dist]))
    }
    pub fn forward(&self) -> Vec3 { q_rotate(self.viewquat, [0.0, 0.0, -1.0]) }
    pub fn right(&self) -> Vec3 { q_rotate(self.viewquat, [1.0, 0.0, 0.0]) }
    pub fn up(&self) -> Vec3 { q_rotate(self.viewquat, [0.0, 1.0, 0.0]) }
}

/// One enum item of an operator property (value, identifier, label).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub label: &'static str }

/// One RNA-style operator property definition.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub items: &'static [EnumItem],
    pub skip_save: bool,
    pub hidden: bool,
}
impl PropertyDef {
    pub const fn simple(identifier: &'static str, label: &'static str, kind: &'static str) -> Self {
        Self { identifier, label, kind, items: &[], skip_save: false, hidden: false }
    }
}

/// Operator registration table entry, mirroring the upstream type fields.
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [PropertyDef],
    pub modal_items: &'static [EnumItem],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal, PassThrough }

pub fn copybuffer_operator_def() -> OperatorDef {
    OperatorDef { name: "Copy Objects", idname: "VIEW3D_OT_copybuffer",
                  description: "Copy the selected objects to the internal clipboard",
                  poll: "ED_operator_scene", flags: &[], properties: &[], modal_items: &[] }
}
pub const PASTE_PROPERTIES: &[PropertyDef] = &[
    PropertyDef::simple("autoselect", "Select", "bool"),
    PropertyDef::simple("active_collection", "Active Collection", "bool"),
];
pub fn pastebuffer_operator_def() -> OperatorDef {
    OperatorDef { name: "Paste Objects", idname: "VIEW3D_OT_pastebuffer",
                  description: "Paste objects from the internal clipboard",
                  poll: "ED_operator_scene_editable",
                  flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
                  properties: PASTE_PROPERTIES, modal_items: &[] }
}

/// Defaults for the paste properties (both default to true upstream).
pub const PASTE_AUTOSELECT_DEFAULT: bool = true;
pub const PASTE_ACTIVE_COLLECTION_DEFAULT: bool = true;

/// Internal clipboard stand-in: names of copied objects.
#[derive(Clone, Debug, Default)]
pub struct CopyBuffer { pub object_names: Vec<String> }
impl CopyBuffer {
    /// Copy selected object names; empty selection cancels.
    pub fn copy(&mut self, selected: &[&str]) -> OpStatus {
        if selected.is_empty() { return OpStatus::Cancelled; }
        self.object_names = selected.iter().map(|s| s.to_string()).collect();
        OpStatus::Finished
    }
    /// Paste: returns the names to instantiate, honoring autoselect.
    pub fn paste(&self, autoselect: bool) -> (Vec<String>, Vec<bool>) {
        let selected = vec![autoselect; self.object_names.len()];
        (self.object_names.clone(), selected)
    }
    pub fn is_empty(&self) -> bool { self.object_names.is_empty() }
}

/// Clipboard file name used for the internal copy buffer.
pub fn copybuffer_filepath(temp_dir: &str) -> String {
    format!("{}/copybuffer.blend", temp_dir.trim_end_matches('/'))
}

/// Registration order of the 3D-view operators (NDOF and XR entries are
/// conditional upstream; included here with their condition noted by the
/// companion constants below).
pub const OPERATOR_REGISTRATION: &[&str] = &[
    "VIEW3D_OT_rotate", "VIEW3D_OT_move", "VIEW3D_OT_zoom",
    "VIEW3D_OT_zoom_camera_1_to_1", "VIEW3D_OT_view_roll_set", "VIEW3D_OT_view_flip",
    "VIEW3D_OT_dolly",
    "VIEW3D_OT_ndof_orbit_zoom", "VIEW3D_OT_ndof_orbit", "VIEW3D_OT_ndof_pan",
    "VIEW3D_OT_ndof_all",
    "VIEW3D_OT_view_all", "VIEW3D_OT_view_axis", "VIEW3D_OT_view_camera",
    "VIEW3D_OT_view_orbit", "VIEW3D_OT_view_roll", "VIEW3D_OT_view_pan",
    "VIEW3D_OT_view_persportho", "VIEW3D_OT_camera_background_image_add",
    "VIEW3D_OT_camera_background_image_remove", "VIEW3D_OT_drop_world",
    "VIEW3D_OT_view_selected", "VIEW3D_OT_view_lock_clear",
    "VIEW3D_OT_view_lock_to_active", "VIEW3D_OT_view_center_cursor",
    "VIEW3D_OT_view_center_pick", "VIEW3D_OT_view_center_camera",
    "VIEW3D_OT_view_center_lock", "VIEW3D_OT_select", "VIEW3D_OT_select_box",
    "VIEW3D_OT_clip_border", "VIEW3D_OT_select_circle", "VIEW3D_OT_smoothview",
    "VIEW3D_OT_render_border", "VIEW3D_OT_clear_render_border",
    "VIEW3D_OT_zoom_border", "VIEW3D_OT_cursor3d", "VIEW3D_OT_select_lasso",
    "VIEW3D_OT_select_menu", "VIEW3D_OT_bone_select_menu",
    "VIEW3D_OT_camera_to_view", "VIEW3D_OT_camera_to_view_selected",
    "VIEW3D_OT_object_as_camera", "VIEW3D_OT_localview",
    "VIEW3D_OT_localview_remove_from", "VIEW3D_OT_fly", "VIEW3D_OT_walk",
    "VIEW3D_OT_navigate", "VIEW3D_OT_copybuffer", "VIEW3D_OT_pastebuffer",
    "VIEW3D_OT_object_mode_pie_or_toggle", "VIEW3D_OT_snap_selected_to_grid",
    "VIEW3D_OT_snap_selected_to_cursor", "VIEW3D_OT_snap_selected_to_active",
    "VIEW3D_OT_snap_cursor_to_grid", "VIEW3D_OT_snap_cursor_to_center",
    "VIEW3D_OT_snap_cursor_to_selected", "VIEW3D_OT_snap_cursor_to_active",
    "VIEW3D_OT_interactive_add", "VIEW3D_OT_toggle_shading", "VIEW3D_OT_toggle_xray",
    "VIEW3D_OT_toggle_matcap_flip", "VIEW3D_OT_ruler_add", "VIEW3D_OT_ruler_remove",
    "VIEW3D_OT_vr_location_scouting_capture_review",
];
pub const NDOF_OPERATORS: &[&str] = &[
    "VIEW3D_OT_ndof_orbit_zoom", "VIEW3D_OT_ndof_orbit",
    "VIEW3D_OT_ndof_pan", "VIEW3D_OT_ndof_all",
];
pub const XR_OPERATORS: &[&str] = &["VIEW3D_OT_vr_location_scouting_capture_review"];

/// Keymaps ensured by the 3D-view keymap registration.
pub const KEYMAPS: &[&str] = &["3D View Generic", "3D View"];
/// Modal keymaps installed alongside, in order.
pub const MODAL_KEYMAPS: &[&str] = &[
    "fly_modal_keymap", "walk_modal_keymap", "viewrotate_modal_keymap",
    "viewmove_modal_keymap", "viewzoom_modal_keymap", "viewdolly_modal_keymap",
    "viewplace_modal_keymap", "vr_location_scouting_capture_review_modal_keymap",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_paste_round_trip() {
        let mut buf = CopyBuffer::default();
        assert_eq!(buf.copy(&["Cube", "Light"]), OpStatus::Finished);
        let (names, selected) = buf.paste(true);
        assert_eq!(names.len(), 2);
        assert!(selected.iter().all(|s| *s));
    }
    #[test]
    fn registration_has_no_duplicates() {
        let mut names = OPERATOR_REGISTRATION.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), OPERATOR_REGISTRATION.len());
    }
}

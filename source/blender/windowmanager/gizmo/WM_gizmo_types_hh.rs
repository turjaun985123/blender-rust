// Gizmo value types: flag sets, gizmo/group/map-type records, target
// properties and operator elements. Callbacks are named, pointer
// identity is opaque `u64` ids, matrices are column-major 4x4 (as
// upstream `float[4][4]`).

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/WM_gizmo_types.hh";
pub const ORIGINAL_LINES: u32 = 558;
pub const STATUS: &str = "written";

/// Gizmo interaction state bits.
pub mod gizmo_state {
    pub const HIGHLIGHT: u32 = 1 << 0;
    pub const MODAL: u32 = 1 << 1;
    pub const SELECT: u32 = 1 << 2;
}

/// Gizmo flag bits.
pub mod gizmo_flag {
    pub const DRAW_HOVER: u32 = 1 << 0;
    pub const DRAW_MODAL: u32 = 1 << 1;
    pub const DRAW_VALUE: u32 = 1 << 2;
    pub const HIDDEN: u32 = 1 << 3;
    pub const HIDDEN_SELECT: u32 = 1 << 4;
    pub const HIDDEN_KEYMAP: u32 = 1 << 5;
    pub const DRAW_OFFSET_SCALE: u32 = 1 << 6;
    pub const DRAW_NO_SCALE: u32 = 1 << 7;
    pub const MOVE_CURSOR: u32 = 1 << 8;
    pub const SELECT_BACKGROUND: u32 = 1 << 9;
    pub const OPERATOR_TOOL_INIT: u32 = 1 << 10;
    pub const EVENT_HANDLE_ALL: u32 = 1 << 11;
    pub const NO_TOOLTIP: u32 = 1 << 12;
    pub const NEEDS_UNDO: u32 = 1 << 13;
    pub const NO_GROUPING: u32 = 1 << 14;
}

/// Gizmo group-type flag bits.
pub mod group_type_flag {
    pub const IS_3D: u32 = 1 << 0;
    pub const SCALE: u32 = 1 << 1;
    pub const DEPTH_3D: u32 = 1 << 2;
    pub const SELECT: u32 = 1 << 3;
    pub const PERSISTENT: u32 = 1 << 4;
    pub const DRAW_MODAL_ALL: u32 = 1 << 5;
    pub const DRAW_MODAL_EXCLUDE: u32 = 1 << 6;
    pub const TOOL_INIT: u32 = 1 << 7;
    pub const TOOL_FALLBACK_KEYMAP: u32 = 1 << 8;
    pub const DELAY_REFRESH_FOR_TWEAK: u32 = 1 << 9;
    pub const VR_REDRAWS: u32 = 1 << 10;
}

/// Group initialization state bits.
pub mod group_init_flag {
    pub const SETUP: u32 = 1 << 0;
    pub const REFRESH: u32 = 1 << 1;
}

/// Map-type update tag bits.
pub mod map_type_update_flag {
    pub const UPDATE_INIT: u32 = 1 << 0;
    pub const UPDATE_REMOVE: u32 = 1 << 1;
    pub const KEYMAP_INIT: u32 = 1 << 2;
}

/// Tweak modifier bits while dragging a gizmo.
pub mod tweak_flag {
    pub const PRECISE: u32 = 1 << 0;
    pub const SNAP: u32 = 1 << 1;
}

/// Draw step a gizmo group belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum GizmoMapDrawStep {
    #[default]
    Step2d = 0,
    Step3d = 1,
}

pub const WM_GIZMOMAP_DRAWSTEP_MAX: usize = 2;

/// Column-major 4x4 matrix.
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// Matrix product `a * b` (apply `b` first, then `a`).
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_translation(loc: [f32; 3]) -> Mat4 {
    let mut m = MAT4_IDENTITY;
    m[3][0] = loc[0];
    m[3][1] = loc[1];
    m[3][2] = loc[2];
    m
}

/// Rotation matrix from a Z axis (and optional Y hint): builds an
/// orthonormal basis with Z along `z_axis`.
pub fn mat4_from_z_axis(z_axis: [f32; 3], y_hint: Option<[f32; 3]>) -> Mat4 {
    fn norm(v: [f32; 3]) -> [f32; 3] {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len == 0.0 {
            [0.0, 0.0, 1.0]
        } else {
            [v[0] / len, v[1] / len, v[2] / len]
        }
    }
    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }
    let z = norm(z_axis);
    let hint = y_hint.unwrap_or(if z[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] });
    let x = norm(cross(hint, z));
    let y = cross(z, x);
    [
        [x[0], x[1], x[2], 0.0],
        [y[0], y[1], y[2], 0.0],
        [z[0], z[1], z[2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// One operator bound to a gizmo (part).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGizmoOpElem {
    pub operator_type_id: u64,
    pub ptr_id: u64,
    pub is_redo: bool,
}

/// Custom-function target property callbacks (by name).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GizmoPropertyCustomFunc {
    pub value_get_fn: Option<&'static str>,
    pub value_set_fn: Option<&'static str>,
    pub range_get_fn: Option<&'static str>,
    pub free_fn: Option<&'static str>,
    pub foreach_rna_prop_fn: Option<&'static str>,
    pub user_data_id: u64,
}

/// A gizmo target property: RNA-bound or custom-function backed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoProperty {
    pub type_idname: Option<String>,
    pub ptr_id: u64,
    pub prop_id: u64,
    pub index: i32,
    pub custom_func: GizmoPropertyCustomFunc,
    /// Stand-in stored value(s) for float properties.
    pub values: Vec<f32>,
    pub range: Option<(f32, f32)>,
}

impl WmGizmoProperty {
    pub fn new(type_idname: &str, array_length: usize) -> Self {
        Self {
            type_idname: Some(type_idname.to_string()),
            index: -1,
            values: vec![0.0; array_length],
            ..Default::default()
        }
    }
    pub fn is_valid(&self) -> bool {
        self.type_idname.is_some()
            && (self.ptr_id != 0 || self.custom_func.value_get_fn.is_some() || !self.values.is_empty())
    }
    pub fn float_get(&self) -> Option<f32> {
        self.values.first().copied()
    }
    pub fn float_set(&mut self, value: f32) {
        let value = self.clamp(value);
        if let Some(slot) = self.values.first_mut() {
            *slot = value;
        }
    }
    pub fn float_get_array(&self) -> &[f32] {
        &self.values
    }
    pub fn float_set_array(&mut self, values: &[f32]) {
        let range = self.range;
        for (slot, value) in self.values.iter_mut().zip(values) {
            *slot = match range {
                Some((min, max)) => value.clamp(min, max),
                None => *value,
            };
        }
    }
    fn clamp(&self, value: f32) -> f32 {
        match self.range {
            Some((min, max)) => value.clamp(min, max),
            None => value,
        }
    }
}

/// Definition of a target property on a gizmo type. Upstream stores
/// the idname in a trailing flexible array; here it is owned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGizmoPropertyType {
    pub data_type: i32,
    pub array_length: i32,
    pub index_in_type: i32,
    pub idname: String,
}

/// A gizmo instance.
#[derive(Clone, Debug, PartialEq)]
pub struct WmGizmo {
    pub type_idname: String,
    pub custom_modal: Option<&'static str>,
    pub parent_group_id: u64,
    pub keymap_id: u64,
    pub py_instance_id: u64,
    pub ptr_id: u64,
    pub flag: u32,
    pub state: u32,
    pub highlight_part: i32,
    pub drag_part: i32,
    pub select_bias: f32,
    pub matrix_space: Mat4,
    pub matrix_basis: Mat4,
    pub matrix_offset: Mat4,
    pub scale_final: f32,
    pub scale_basis: f32,
    pub line_width: f32,
    pub color: [f32; 4],
    pub color_hi: [f32; 4],
    pub interaction_data_id: u64,
    pub op_data: Vec<WmGizmoOpElem>,
    pub properties_id: u64,
    pub target_properties: Vec<WmGizmoProperty>,
    pub do_draw: bool,
    /// Scratch float (`temp.f` upstream).
    pub temp_f: f32,
}

impl Default for WmGizmo {
    fn default() -> Self {
        Self {
            type_idname: String::new(),
            custom_modal: None,
            parent_group_id: 0,
            keymap_id: 0,
            py_instance_id: 0,
            ptr_id: 0,
            flag: 0,
            state: 0,
            highlight_part: -1,
            drag_part: -1,
            select_bias: 0.0,
            matrix_space: MAT4_IDENTITY,
            matrix_basis: MAT4_IDENTITY,
            matrix_offset: MAT4_IDENTITY,
            scale_final: 1.0,
            scale_basis: 1.0,
            line_width: 1.0,
            color: [0.0, 0.0, 0.0, 1.0],
            color_hi: [0.0, 0.0, 0.0, 1.0],
            interaction_data_id: 0,
            op_data: Vec::new(),
            properties_id: 0,
            target_properties: Vec::new(),
            do_draw: true,
            temp_f: 0.0,
        }
    }
}

impl WmGizmo {
    pub fn new(type_idname: &str) -> Self {
        Self { type_idname: type_idname.to_string(), ..Default::default() }
    }
    pub fn is_highlight(&self) -> bool {
        self.state & gizmo_state::HIGHLIGHT != 0
    }
    pub fn is_modal(&self) -> bool {
        self.state & gizmo_state::MODAL != 0
    }
    pub fn is_selected(&self) -> bool {
        self.state & gizmo_state::SELECT != 0
    }
    pub fn is_hidden(&self) -> bool {
        self.flag & gizmo_flag::HIDDEN != 0
    }
    /// Whether the gizmo should draw this step, given hover/modal
    /// draw flags.
    pub fn should_draw(&self) -> bool {
        if !self.do_draw || self.is_hidden() {
            return false;
        }
        if self.flag & gizmo_flag::DRAW_HOVER != 0 && !self.is_highlight() && !self.is_modal() {
            return false;
        }
        if self.flag & gizmo_flag::DRAW_MODAL != 0 && !self.is_modal() {
            return false;
        }
        true
    }
    /// Final matrix: space * basis * offset (offset skipped when
    /// `with_offset` is false).
    pub fn matrix_final(&self, with_offset: bool) -> Mat4 {
        let base = mat4_mul(&self.matrix_space, &self.matrix_basis);
        if with_offset {
            mat4_mul(&base, &self.matrix_offset)
        } else {
            base
        }
    }
    pub fn target_property_find(&self, idname: &str) -> Option<&WmGizmoProperty> {
        self.target_properties
            .iter()
            .find(|p| p.type_idname.as_deref() == Some(idname))
    }
    pub fn target_property_find_mut(&mut self, idname: &str) -> Option<&mut WmGizmoProperty> {
        self.target_properties
            .iter_mut()
            .find(|p| p.type_idname.as_deref() == Some(idname))
    }
}

/// Wrapper used where a gizmo pointer is stored in a list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WmGizmoWrapper {
    pub gizmo_id: u64,
}

/// Space/region pair a gizmo map type is registered for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmGizmoMapTypeParams {
    pub spaceid: i16,
    pub regionid: i16,
}

/// Gizmo type record: callbacks (by name) and target property defs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGizmoType {
    pub idname: String,
    pub struct_size: u32,
    pub setup: Option<&'static str>,
    pub draw: Option<&'static str>,
    pub draw_select: Option<&'static str>,
    pub test_select: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub property_update: Option<&'static str>,
    pub matrix_basis_get: Option<&'static str>,
    pub screen_bounds_get: Option<&'static str>,
    pub invoke: Option<&'static str>,
    pub exit: Option<&'static str>,
    pub cursor_get: Option<&'static str>,
    pub select_refresh: Option<&'static str>,
    pub free: Option<&'static str>,
    pub srna_id: u64,
    pub rna_ext_id: u64,
    pub target_property_defs: Vec<WmGizmoPropertyType>,
}

impl WmGizmoType {
    pub fn target_property_def(&mut self, idname: &str, data_type: i32, array_length: i32) {
        let index = self.target_property_defs.len() as i32;
        self.target_property_defs.push(WmGizmoPropertyType {
            data_type,
            array_length,
            index_in_type: index,
            idname: idname.to_string(),
        });
    }
    pub fn target_property_find(&self, idname: &str) -> Option<&WmGizmoPropertyType> {
        self.target_property_defs.iter().find(|d| d.idname == idname)
    }
}

/// Reference to a group type from a map type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGizmoGroupTypeRef {
    pub type_idname: String,
}

/// Gizmo group type record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WmGizmoGroupType {
    pub idname: String,
    pub name: String,
    /// Owner id, 128 bytes upstream.
    pub owner_id: String,
    pub poll: Option<&'static str>,
    pub setup: Option<&'static str>,
    pub refresh: Option<&'static str>,
    pub draw_prepare: Option<&'static str>,
    pub draw_background: Option<&'static str>,
    pub invoke_prepare: Option<&'static str>,
    pub setup_keymap: Option<&'static str>,
    pub message_subscribe: Option<&'static str>,
    pub keymap_id: u64,
    pub keyconf_id: u64,
    pub srna_id: u64,
    pub rna_ext_id: u64,
    pub flag: u32,
    pub type_update_flag: u32,
    pub gzmap_params: WmGizmoMapTypeParams,
    pub users: i32,
}

impl WmGizmoGroupType {
    pub fn draw_step(&self) -> GizmoMapDrawStep {
        if self.flag & group_type_flag::IS_3D != 0 {
            GizmoMapDrawStep::Step3d
        } else {
            GizmoMapDrawStep::Step2d
        }
    }
}

/// A gizmo group instance with its gizmos.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmGizmoGroup {
    pub type_idname: String,
    pub gizmos: Vec<WmGizmo>,
    pub parent_map_id: u64,
    pub py_instance_id: u64,
    /// Hide bits; only delay-refresh-for-tweak exists upstream.
    pub hide_delay_refresh_for_tweak: bool,
    pub tag_remove: bool,
    pub customdata_id: u64,
    pub customdata_free: Option<&'static str>,
    pub init_flag: u32,
}

impl WmGizmoGroup {
    pub fn new(type_idname: &str) -> Self {
        Self { type_idname: type_idname.to_string(), ..Default::default() }
    }
    pub fn is_any_selected(&self) -> bool {
        self.gizmos.iter().any(|g| g.is_selected())
    }
    pub fn modal_gizmo(&self) -> Option<&WmGizmo> {
        self.gizmos.iter().find(|g| g.is_modal())
    }
    pub fn select_all(&mut self, select: bool) {
        for gizmo in &mut self.gizmos {
            if select {
                gizmo.state |= gizmo_state::SELECT;
            } else {
                gizmo.state &= !gizmo_state::SELECT;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_draw() {
        let mut gizmo = WmGizmo::new("GIZMO_GT_arrow_3d");
        assert!(gizmo.should_draw());
        gizmo.flag |= gizmo_flag::DRAW_HOVER;
        assert!(!gizmo.should_draw());
        gizmo.state |= gizmo_state::HIGHLIGHT;
        assert!(gizmo.should_draw());
        gizmo.flag |= gizmo_flag::HIDDEN;
        assert!(!gizmo.should_draw());
        assert_eq!(gizmo_flag::NO_GROUPING, 1 << 14);
        assert_eq!(group_type_flag::VR_REDRAWS, 1 << 10);
    }

    #[test]
    fn matrices() {
        let t = mat4_translation([1.0, 2.0, 3.0]);
        assert_eq!(mat4_mul(&MAT4_IDENTITY, &t), t);
        let mut gizmo = WmGizmo::default();
        gizmo.matrix_basis = t;
        gizmo.matrix_offset = mat4_translation([10.0, 0.0, 0.0]);
        assert_eq!(gizmo.matrix_final(true)[3][0], 11.0);
        assert_eq!(gizmo.matrix_final(false)[3][0], 1.0);
        let rot = mat4_from_z_axis([0.0, 0.0, 2.0], None);
        assert_eq!(rot[2], [0.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn target_properties() {
        let mut gizmo = WmGizmo::default();
        let mut prop = WmGizmoProperty::new("offset", 3);
        prop.range = Some((0.0, 1.0));
        gizmo.target_properties.push(prop);
        let prop = gizmo.target_property_find_mut("offset").unwrap();
        prop.float_set_array(&[0.5, 2.0, -1.0]);
        assert_eq!(prop.float_get_array(), [0.5, 1.0, 0.0]);
        assert!(prop.is_valid());
        let mut ty = WmGizmoType::default();
        ty.target_property_def("offset", 1, 3);
        assert_eq!(ty.target_property_find("offset").unwrap().index_in_type, 0);
    }
}

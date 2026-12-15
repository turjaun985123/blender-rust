//! Rust port of upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 740;
pub const STATUS: &str = "written-partial: RNA/IDProperty property storage, Python instance, operator invocation, view3d pixel-size";

//! Single gizmo instance: creation defaults, operator slots, basis/offset
//! matrices (column-major, translation in column 3), selection/highlight/
//! modal state, scale, visibility and final-matrix composition.
pub const WM_GIZMO_STATE_HIGHLIGHT: u32 = 1 << 0;
pub const WM_GIZMO_STATE_MODAL: u32 = 1 << 1;
pub const WM_GIZMO_STATE_SELECT: u32 = 1 << 2;
pub const WM_GIZMO_DRAW_HOVER: u32 = 1 << 0;
pub const WM_GIZMO_DRAW_MODAL: u32 = 1 << 1;
pub const WM_GIZMO_DRAW_VALUE: u32 = 1 << 2;
pub const WM_GIZMO_HIDDEN: u32 = 1 << 3;
pub const WM_GIZMO_HIDDEN_SELECT: u32 = 1 << 4;
pub const WM_GIZMO_HIDDEN_KEYMAP: u32 = 1 << 5;
pub const WM_GIZMO_DRAW_OFFSET_SCALE: u32 = 1 << 6;
pub const WM_GIZMO_DRAW_NO_SCALE: u32 = 1 << 7;
pub const WM_GIZMO_MOVE_CURSOR: u32 = 1 << 8;
pub const WM_GIZMO_SELECT_BACKGROUND: u32 = 1 << 9;
pub const WM_GIZMO_OPERATOR_TOOL_INIT: u32 = 1 << 10;
pub const WM_GIZMO_EVENT_HANDLE_ALL: u32 = 1 << 11;
pub const WM_GIZMO_NO_TOOLTIP: u32 = 1 << 12;
pub const WM_GIZMO_NEEDS_UNDO: u32 = 1 << 13;
pub const WM_GIZMO_NO_GROUPING: u32 = 1 << 14;
pub const WM_GIZMO_IS_VISIBLE_UPDATE: i32 = 1;
pub const WM_GIZMO_IS_VISIBLE_DRAW: i32 = 2;
pub type Mat4 = [[f32; 4]; 4];
pub fn mat_identity() -> Mat4 { let mut m = [[0.0; 4]; 4]; for i in 0..4 { m[i][i] = 1.0; } m }
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for c in 0..4 { for row in 0..4 { r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum(); } } r
}
fn norm3(v: [f32; 3]) -> [f32; 3] { let l = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt(); if l == 0.0 { v } else { [v[0]/l, v[1]/l, v[2]/l] } }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
fn set_col(m: &mut Mat4, c: usize, v: [f32; 3]) { m[c][0] = v[0]; m[c][1] = v[1]; m[c][2] = v[2]; }
fn rotation_from_z(m: &mut Mat4, z: [f32; 3]) {
    let z = norm3(z); set_col(m, 2, z);
    let a = if z[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let x = norm3(cross(a, z)); let y = cross(z, x); set_col(m, 0, x); set_col(m, 1, y);
}
fn rotation_from_yz(m: &mut Mat4, y: [f32; 3], z: [f32; 3]) {
    let y = norm3(y); let z = norm3(z); set_col(m, 1, y); set_col(m, 2, z);
    set_col(m, 0, norm3(cross(y, z)));
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoOpElem { pub type_idname: Option<String>, pub properties: Vec<(String, String)> }
#[derive(Clone, Debug, PartialEq)]
pub enum GizmoAction { Setup(String), FreeCallback(String), FreePythonInstance, FreeProperties,
    CustomPropFree(String), OperatorInvoke { op: String, part: i32 }, ToolPropertiesInit { op: String },
    HighlightSet { part: i32 }, ModalSet { enable: bool }, CallTweakOperator,
    SelectRefresh, PropertyUpdate(String), RnaCreate { type_idname: String },
    PropertiesSanitize { no_context: bool }, PropertiesDefault { changed: bool } }
#[derive(Clone, Debug, PartialEq)]
pub struct WmGizmo {
    pub id: u64, pub type_idname: String, pub name: String, pub parent_group: Option<u64>,
    pub flag: u32, pub state: u32, pub matrix_space: Mat4, pub matrix_basis: Mat4,
    pub matrix_offset: Mat4, pub scale_final: f32, pub scale_basis: f32, pub line_width: f32,
    pub color: [f32; 4], pub color_hi: [f32; 4], pub highlight_part: i32, pub drag_part: i32,
    pub op_data: Vec<GizmoOpElem>, pub custom_modal: Option<String>,
    pub has_setup: bool, pub has_free: bool, pub has_select_refresh: bool,
    pub has_property_update: bool, pub matrix_basis_override: Option<Mat4>,
    pub properties: Vec<(String, String, bool)>, pub target_valid: Vec<bool>,
    pub actions: Vec<GizmoAction>,
}
impl WmGizmo {
    pub fn create(id: u64, type_idname: &str, properties: Option<Vec<(String, String, bool)>>) -> Self {
        Self { id, type_idname: type_idname.into(), name: String::new(), parent_group: None,
            flag: 0, state: 0, matrix_space: mat_identity(), matrix_basis: mat_identity(),
            matrix_offset: mat_identity(), scale_final: 0.0, scale_basis: 1.0, line_width: 1.0,
            color: [1.0; 4], color_hi: [1.0; 4], highlight_part: 0, drag_part: -1,
            op_data: Vec::new(), custom_modal: None, has_setup: false, has_free: false,
            has_select_refresh: false, has_property_update: false, matrix_basis_override: None,
            properties: properties.unwrap_or_default(), target_valid: Vec::new(), actions: Vec::new() }
    }
    pub fn new_ptr(id: u64, type_idname: &str, group: u64, has_setup: bool) -> Self {
        let mut g = Self::create(id, type_idname, None); g.parent_group = Some(group); g.has_setup = has_setup;
        if has_setup { g.actions.push(GizmoAction::Setup(type_idname.into())); } g
    }
    pub fn free(&mut self) {
        if self.has_free { self.actions.push(GizmoAction::FreeCallback(self.type_idname.clone())); }
        self.actions.push(GizmoAction::FreeProperties);
    }
    pub fn operator_get(&self, part: i32) -> Option<&GizmoOpElem> {
        if part >= 0 && (part as usize) < self.op_data.len() { self.op_data.get(part as usize) } else { None }
    }
    pub fn operator_set(&mut self, part: usize, op: &str, properties: Option<Vec<(String, String)>>) -> &GizmoOpElem {
        if part >= self.op_data.len() { self.op_data.resize_with(part + 1, GizmoOpElem::default); }
        self.op_data[part].type_idname = Some(op.into());
        if let Some(p) = properties { self.op_data[part].properties = p; }
        &self.op_data[part]
    }
    pub fn operator_invoke(&mut self, part: i32, tool_props: Option<Vec<(String, String)>>) -> u32 {
        let Some(elem) = self.operator_get(part).cloned() else { return 1 << 2 };
        let op = elem.type_idname.unwrap_or_default();
        if self.flag & WM_GIZMO_OPERATOR_TOOL_INIT != 0 {
            if let Some(p) = tool_props { self.actions.push(GizmoAction::ToolPropertiesInit { op: op.clone() });
                if let Some(e) = self.op_data.get_mut(part as usize) { if e.properties.is_empty() { e.properties = p; } } }
        }
        self.actions.push(GizmoAction::OperatorInvoke { op, part }); 1 << 1
    }
    pub fn set_matrix_rotation_from_z_axis(&mut self, z: [f32; 3]) { rotation_from_z(&mut self.matrix_basis, z); }
    pub fn set_matrix_rotation_from_yz_axis(&mut self, y: [f32; 3], z: [f32; 3]) { rotation_from_yz(&mut self.matrix_basis, y, z); }
    pub fn set_matrix_location(&mut self, o: [f32; 3]) { set_col(&mut self.matrix_basis, 3, o); }
    pub fn set_matrix_offset_rotation_from_z_axis(&mut self, z: [f32; 3]) { rotation_from_z(&mut self.matrix_offset, z); }
    pub fn set_matrix_offset_rotation_from_yz_axis(&mut self, y: [f32; 3], z: [f32; 3]) { rotation_from_yz(&mut self.matrix_offset, y, z); }
    pub fn set_matrix_offset_location(&mut self, o: [f32; 3]) { set_col(&mut self.matrix_offset, 3, o); }
    pub fn set_flag(&mut self, flag: u32, enable: bool) { if enable { self.flag |= flag; } else { self.flag &= !flag; } }
    pub fn set_scale(&mut self, s: f32) { self.scale_basis = s; }
    pub fn set_line_width(&mut self, w: f32) { self.line_width = w; }
    pub fn set_fn_custom_modal(&mut self, f: Option<String>) { self.custom_modal = f; }
    pub fn select_set_ex(&mut self, selected: &mut Vec<u64>, select: bool, use_array: bool, use_callback: bool) -> bool {
        let mut changed = false;
        if select && self.state & WM_GIZMO_STATE_SELECT == 0 {
            if use_array && !selected.contains(&self.id) { selected.push(self.id); }
            self.state |= WM_GIZMO_STATE_SELECT; changed = true;
        } else if !select && self.state & WM_GIZMO_STATE_SELECT != 0 {
            if use_array { selected.retain(|&x| x != self.id); }
            self.state &= !WM_GIZMO_STATE_SELECT; changed = true;
        }
        if use_callback && changed && self.has_select_refresh { self.actions.push(GizmoAction::SelectRefresh); }
        changed
    }
    pub fn modal_set_from_setup(&mut self, part: i32) {
        self.highlight_part = part;
        self.actions.push(GizmoAction::HighlightSet { part });
        self.actions.push(GizmoAction::CallTweakOperator);
    }
    pub fn calculate_scale(&mut self, ui_scale: f32, group_scales: bool, gizmo_size: f32, pixel_size: Option<f32>) {
        let mut scale = ui_scale;
        if !group_scales { scale *= gizmo_size; if let Some(p) = pixel_size { scale *= p; } }
        self.scale_final = self.scale_basis * scale;
    }
    pub fn update(&mut self, refresh_map: bool, ui_scale: f32, group_scales: bool, gizmo_size: f32, pixel_size: Option<f32>) {
        if refresh_map && self.has_property_update {
            for (i, v) in self.target_valid.iter().enumerate() { if *v { self.actions.push(GizmoAction::PropertyUpdate(format!("{i}"))); } }
        }
        self.calculate_scale(ui_scale, group_scales, gizmo_size, pixel_size);
    }
    pub fn is_visible(&self) -> i32 {
        if self.flag & WM_GIZMO_HIDDEN != 0 { return 0; }
        if self.state & WM_GIZMO_STATE_MODAL != 0 && self.flag & (WM_GIZMO_DRAW_MODAL | WM_GIZMO_DRAW_VALUE) == 0 { return 0; }
        if self.flag & WM_GIZMO_DRAW_HOVER != 0 && self.state & WM_GIZMO_STATE_HIGHLIGHT == 0
            && self.state & WM_GIZMO_STATE_SELECT == 0 { return WM_GIZMO_IS_VISIBLE_UPDATE; }
        WM_GIZMO_IS_VISIBLE_UPDATE | WM_GIZMO_IS_VISIBLE_DRAW
    }
    pub fn calc_matrix_final_params(&self, space: Option<Mat4>, basis: Option<Mat4>, offset: Option<Mat4>, scale: Option<f32>) -> Mat4 {
        let space = space.unwrap_or(self.matrix_space);
        let offset = offset.unwrap_or(self.matrix_offset);
        let scale = scale.unwrap_or(self.scale_final);
        let mut fin = match basis { Some(b) => b, None => self.matrix_basis_override.unwrap_or(self.matrix_basis) };
        let scale3 = |m: &mut Mat4, s: f32| { for c in 0..3 { for r in 0..3 { m[c][r] *= s; } } };
        if self.flag & WM_GIZMO_DRAW_NO_SCALE != 0 { fin = mat_mul(&fin, &offset); }
        else if self.flag & WM_GIZMO_DRAW_OFFSET_SCALE != 0 { scale3(&mut fin, scale); fin = mat_mul(&fin, &offset); }
        else { fin = mat_mul(&fin, &offset); scale3(&mut fin, scale); }
        mat_mul(&space, &fin)
    }
    pub fn calc_matrix_final_no_offset(&self) -> Mat4 { self.calc_matrix_final_params(None, None, Some(mat_identity()), None) }
    pub fn calc_matrix_final(&self) -> Mat4 { self.calc_matrix_final_params(None, None, None, None) }
    pub fn properties_default(&mut self, do_update: bool) -> bool {
        let mut changed = false;
        for p in &mut self.properties { if !do_update || !p.2 { if !p.1.is_empty() { p.1.clear(); changed = true; } } }
        self.actions.push(GizmoAction::PropertiesDefault { changed }); changed
    }
    pub fn properties_reset(&mut self) { self.properties.retain(|p| p.2); }
    pub fn properties_clear(&mut self) { self.properties.clear(); }
}
pub fn group_is_modal(modal: Option<&WmGizmo>, group: u64) -> bool {
    modal.map(|g| g.parent_group == Some(group)).unwrap_or(false)
}
pub fn context_check_drawstep(step: i32, animation_playing: bool, space_is_3d: bool) -> bool {
    // Upstream: 3D step suppressed while animation plays in some spaces (stand-in rule).
    !(step == 1 && animation_playing && space_is_3d)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_visibility() { let mut g = WmGizmo::create(1, "GIZMO_GT_x", None);
        assert_eq!((g.scale_basis, g.line_width, g.drag_part), (1.0, 1.0, -1));
        assert_eq!(g.is_visible(), 3); g.set_flag(WM_GIZMO_HIDDEN, true); assert_eq!(g.is_visible(), 0); }
    #[test] fn rotation_z() { let mut g = WmGizmo::create(1, "x", None); g.set_matrix_rotation_from_z_axis([0.0, 0.0, 2.0]);
        assert_eq!(g.matrix_basis[2], [0.0, 0.0, 1.0, 0.0]); g.set_matrix_location([1.0, 2.0, 3.0]);
        assert_eq!(g.matrix_basis[3], [1.0, 2.0, 3.0, 1.0]); }
    #[test] fn final_matrix_scale() { let mut g = WmGizmo::create(1, "x", None); g.scale_final = 2.0;
        g.set_matrix_offset_location([1.0, 0.0, 0.0]);
        let m = g.calc_matrix_final(); assert_eq!(m[0][0], 2.0); assert_eq!(m[3][0], 1.0);
        g.set_flag(WM_GIZMO_DRAW_NO_SCALE, true); assert_eq!(g.calc_matrix_final()[0][0], 1.0); }
    #[test] fn select_and_ops() { let mut g = WmGizmo::create(5, "x", None); let mut sel = Vec::new();
        assert!(g.select_set_ex(&mut sel, true, true, true)); assert!(!g.select_set_ex(&mut sel, true, true, true));
        g.operator_set(1, "OBJECT_OT_x", None); assert!(g.operator_get(0).is_some()); assert!(g.operator_get(2).is_none()); }
}

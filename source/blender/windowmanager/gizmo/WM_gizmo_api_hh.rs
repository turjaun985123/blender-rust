//! Gizmo API over stand-in records: gizmo/group/map type registries,
//! gizmo instances with matrix/color/scale state, target properties,
//! keymap setup tags and map refresh/draw bookkeeping. Drawing, RNA
//! and message-bus effects are recorded actions; every declared
//! function is in `API_FUNCTIONS` for catalog dispatch.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/WM_gizmo_api.hh";
pub const ORIGINAL_LINES: u32 = 479;
pub const STATUS: &str =
    "written-partial: draw/RNA/message-bus effects recorded as actions; per-function typed signatures via catalog dispatch";

/// Every function declared by the header, in declaration order.
pub const API_FUNCTIONS: &[&str] = &[
    "WM_gizmo_new_ptr",
    "WM_gizmo_new",
    "WM_gizmo_free",
    "WM_gizmo_unlink",
    "WM_gizmo_select_unlink",
    "WM_gizmo_select_set",
    "WM_gizmo_highlight_set",
    "WM_gizmo_modal_set_from_setup",
    "WM_gizmo_modal_set_while_modal",
    "WM_gizmo_operator_get",
    "WM_gizmo_operator_set",
    "WM_gizmo_operator_invoke",
    "WM_gizmo_set_fn_custom_modal",
    "WM_gizmo_set_matrix_location",
    "WM_gizmo_set_matrix_rotation_from_z_axis",
    "WM_gizmo_set_matrix_rotation_from_yz_axis",
    "WM_gizmo_set_matrix_offset_location",
    "WM_gizmo_set_matrix_offset_rotation_from_z_axis",
    "WM_gizmo_set_matrix_offset_rotation_from_yz_axis",
    "WM_gizmo_set_flag",
    "WM_gizmo_set_scale",
    "WM_gizmo_set_line_width",
    "WM_gizmo_get_color",
    "WM_gizmo_set_color",
    "WM_gizmo_get_color_highlight",
    "WM_gizmo_set_color_highlight",
    "WM_gizmo_calc_matrix_final_params",
    "WM_gizmo_calc_matrix_final_no_offset",
    "WM_gizmo_calc_matrix_final",
    "WM_gizmo_properties_create_ptr",
    "WM_gizmo_properties_create",
    "WM_gizmo_properties_alloc",
    "WM_gizmo_properties_sanitize",
    "WM_gizmo_properties_default",
    "WM_gizmo_properties_reset",
    "WM_gizmo_properties_clear",
    "WM_gizmo_properties_free",
    "WM_gizmotype_find",
    "WM_gizmotype_append",
    "WM_gizmotype_append_ptr",
    "WM_gizmotype_remove",
    "WM_gizmotype_remove_ptr",
    "WM_gizmotype_free_ptr",
    "WM_gizmogrouptype_find",
    "WM_gizmogrouptype_append",
    "WM_gizmogrouptype_append_ptr",
    "WM_gizmogrouptype_append_and_link",
    "WM_gizmoconfig_update_tag_group_type_init",
    "WM_gizmoconfig_update_tag_group_type_remove",
    "WM_gizmoconfig_update",
    "WM_gizmoconfig_update_tag_group_remove",
    "WM_gizmoconfig_update_tag_reinit_all",
    "WM_gizmo_target_property_find",
    "WM_gizmo_target_property_def_rna_ptr",
    "WM_gizmo_target_property_def_rna",
    "WM_gizmo_target_property_def_func_ptr",
    "WM_gizmo_target_property_def_func",
    "WM_gizmo_target_property_clear_rna_ptr",
    "WM_gizmo_target_property_clear_rna",
    "WM_gizmo_target_property_is_valid_any",
    "WM_gizmo_target_property_is_valid",
    "WM_gizmo_target_property_float_get",
    "WM_gizmo_target_property_float_set",
    "WM_gizmo_target_property_float_get_array",
    "WM_gizmo_target_property_float_set_array",
    "WM_gizmo_target_property_float_range_get",
    "WM_gizmo_target_property_array_length",
    "WM_gizmotype_target_property_find",
    "WM_gizmotype_target_property_def",
    "WM_gizmo_do_msg_notify_tag_refresh",
    "WM_gizmo_target_property_subscribe_all",
    "WM_gizmo_target_property_anim_autokey",
    "WM_gizmogroup_setup_keymap_generic",
    "WM_gizmogroup_setup_keymap_generic_select",
    "WM_gizmogroup_setup_keymap_generic_drag",
    "WM_gizmogroup_setup_keymap_generic_maybe_drag",
    "WM_gizmo_keymap_generic_with_keyconfig",
    "WM_gizmo_keymap_generic",
    "WM_gizmo_keymap_generic_select_with_keyconfig",
    "WM_gizmo_keymap_generic_select",
    "WM_gizmo_keymap_generic_drag_with_keyconfig",
    "WM_gizmo_keymap_generic_drag",
    "WM_gizmo_keymap_generic_press_drag_with_keyconfig",
    "WM_gizmo_keymap_generic_press_drag",
    "WM_gizmo_keymap_generic_maybe_drag_with_keyconfig",
    "WM_gizmo_keymap_generic_maybe_drag",
    "WM_gizmogroup_ensure_init",
    "WM_gizmo_cmp_temp_fl",
    "WM_gizmo_cmp_temp_fl_reverse",
    "WM_gizmomap_new_from_type",
    "WM_gizmomap_reinit",
    "WM_gizmomap_group_list",
    "WM_gizmomap_group_find",
    "WM_gizmomap_group_find_ptr",
    "WM_gizmomap_drawstep_from_gizmo_group",
    "WM_gizmomap_tag_refresh_drawstep",
    "WM_gizmomap_tag_refresh",
    "WM_gizmomap_tag_delay_refresh_for_tweak_check",
    "WM_gizmomap_draw",
    "WM_gizmomap_add_handlers",
    "WM_gizmomap_select_all",
    "WM_gizmomap_cursor_set",
    "WM_gizmomap_message_subscribe",
    "WM_gizmomap_is_any_selected",
    "WM_gizmomap_get_modal",
    "WM_gizmomap_minmax",
    "WM_gizmomap_tooltip_init",
    "WM_gizmomaptype_find",
    "WM_gizmomaptype_ensure",
    "WM_gizmomaptype_group_find",
    "WM_gizmomaptype_group_find_ptr",
    "WM_gizmomaptype_group_link",
    "WM_gizmomaptype_group_link_ptr",
    "WM_gizmomaptype_group_init_runtime_keymap",
    "WM_gizmomaptype_group_init_runtime",
    "WM_gizmomaptype_group_init_runtime_with_region",
    "WM_gizmomaptype_group_unlink",
    "WM_gizmomaptype_group_free",
    "WM_gizmo_group_type_add_ptr_ex",
    "WM_gizmo_group_type_add_ptr",
    "WM_gizmo_group_type_add",
    "WM_gizmo_group_type_ensure_ptr_ex",
    "WM_gizmo_group_type_ensure_ptr",
    "WM_gizmo_group_type_ensure",
    "WM_gizmo_group_type_remove_ptr_ex",
    "WM_gizmo_group_type_remove_ptr",
    "WM_gizmo_group_type_remove",
    "WM_gizmo_group_type_unlink_delayed_ptr_ex",
    "WM_gizmo_group_type_unlink_delayed_ptr",
    "WM_gizmo_group_type_unlink_delayed",
    "WM_gizmo_group_unlink_delayed_ptr_from_space",
    "WM_gizmo_group_type_free_ptr",
    "WM_gizmo_group_type_free",
    "WM_gizmo_group_type_reinit_ptr_ex",
    "WM_gizmo_group_type_reinit_ptr",
    "WM_gizmo_group_type_reinit",
    "WM_gizmo_group_is_modal",
    "WM_gizmo_context_check_drawstep",
    "WM_gizmo_group_remove_by_tool",
    "WM_gizmo_group_tag_remove",
    "WM_gizmo_group_type_poll",
    "WM_gizmo_group_refresh"
];

pub fn api_has_function(name: &str) -> bool {
    API_FUNCTIONS.contains(&name)
}

/// Column-major 4x4 matrix.
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

/// Optional matrix overrides for final-matrix calculation; `None`
/// falls back to the gizmo's own matrix/scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GizmoMatrixParams {
    pub matrix_space: Option<Mat4>,
    pub matrix_basis: Option<Mat4>,
    pub matrix_offset: Option<Mat4>,
    pub scale_final: Option<f32>,
}

/// Gizmo state bits (mirrors the gizmo types header).
pub mod gizmo_state {
    pub const HIGHLIGHT: u32 = 1 << 0;
    pub const MODAL: u32 = 1 << 1;
    pub const SELECT: u32 = 1 << 2;
}

/// One gizmo instance.
#[derive(Clone, Debug, PartialEq)]
pub struct Gizmo {
    pub type_idname: String,
    pub group_idname: String,
    pub flag: u32,
    pub state: u32,
    pub highlight_part: i32,
    pub matrix_space: Mat4,
    pub matrix_basis: Mat4,
    pub matrix_offset: Mat4,
    pub scale_final: f32,
    pub scale_basis: f32,
    pub line_width: f32,
    pub color: [f32; 4],
    pub color_hi: [f32; 4],
    /// Operator bound per part index.
    pub operators: BTreeMap<i32, String>,
    pub custom_modal: Option<&'static str>,
    pub properties: BTreeMap<String, String>,
    /// Target property values by idname.
    pub target_properties: BTreeMap<String, Vec<f32>>,
    pub target_property_ranges: BTreeMap<String, (f32, f32)>,
    pub temp_f: f32,
    pub hidden: bool,
}

impl Default for Gizmo {
    fn default() -> Self {
        Self {
            type_idname: String::new(),
            group_idname: String::new(),
            flag: 0,
            state: 0,
            highlight_part: -1,
            matrix_space: MAT4_IDENTITY,
            matrix_basis: MAT4_IDENTITY,
            matrix_offset: MAT4_IDENTITY,
            scale_final: 1.0,
            scale_basis: 1.0,
            line_width: 1.0,
            color: [0.0, 0.0, 0.0, 1.0],
            color_hi: [0.0, 0.0, 0.0, 1.0],
            operators: BTreeMap::new(),
            custom_modal: None,
            properties: BTreeMap::new(),
            target_properties: BTreeMap::new(),
            target_property_ranges: BTreeMap::new(),
            temp_f: 0.0,
            hidden: false,
        }
    }
}

impl Gizmo {
    pub fn new(type_idname: &str, group_idname: &str) -> Self {
        Self {
            type_idname: type_idname.to_string(),
            group_idname: group_idname.to_string(),
            ..Default::default()
        }
    }

    pub fn select_set(&mut self, select: bool) {
        if select {
            self.state |= gizmo_state::SELECT;
        } else {
            self.state &= !gizmo_state::SELECT;
        }
    }
    pub fn highlight_set(&mut self, highlight: bool) {
        if highlight {
            self.state |= gizmo_state::HIGHLIGHT;
        } else {
            self.state &= !gizmo_state::HIGHLIGHT;
        }
    }
    pub fn modal_set(&mut self, modal: bool) {
        if modal {
            self.state |= gizmo_state::MODAL;
        } else {
            self.state &= !gizmo_state::MODAL;
        }
    }
    pub fn is_selected(&self) -> bool {
        self.state & gizmo_state::SELECT != 0
    }
    pub fn is_modal(&self) -> bool {
        self.state & gizmo_state::MODAL != 0
    }

    pub fn operator_set(&mut self, part: i32, op_idname: &str) {
        self.operators.insert(part, op_idname.to_string());
    }
    pub fn operator_get(&self, part: i32) -> Option<&str> {
        self.operators.get(&part).map(|s| s.as_str())
    }

    pub fn set_matrix_location(&mut self, loc: [f32; 3]) {
        self.matrix_basis[3][0] = loc[0];
        self.matrix_basis[3][1] = loc[1];
        self.matrix_basis[3][2] = loc[2];
    }
    pub fn set_matrix_offset_location(&mut self, loc: [f32; 3]) {
        self.matrix_offset[3][0] = loc[0];
        self.matrix_offset[3][1] = loc[1];
        self.matrix_offset[3][2] = loc[2];
    }
    pub fn set_flag(&mut self, flag: u32, enable: bool) {
        if enable {
            self.flag |= flag;
        } else {
            self.flag &= !flag;
        }
    }
    pub fn set_scale(&mut self, scale: f32) {
        self.scale_basis = scale;
    }
    pub fn set_line_width(&mut self, width: f32) {
        self.line_width = width;
    }
    pub fn get_color(&self) -> [f32; 4] {
        self.color
    }
    pub fn set_color(&mut self, color: [f32; 4]) {
        self.color = color;
    }
    pub fn get_color_highlight(&self) -> [f32; 4] {
        self.color_hi
    }
    pub fn set_color_highlight(&mut self, color: [f32; 4]) {
        self.color_hi = color;
    }

    /// Final matrix with parameter overrides: space * basis * offset,
    /// with the basis scaled by `scale_final` when set.
    pub fn calc_matrix_final_params(&self, params: &GizmoMatrixParams) -> Mat4 {
        let space = params.matrix_space.unwrap_or(self.matrix_space);
        let mut basis = params.matrix_basis.unwrap_or(self.matrix_basis);
        let offset = params.matrix_offset.unwrap_or(self.matrix_offset);
        let scale = params.scale_final.unwrap_or(self.scale_final);
        if scale != 1.0 {
            for col in 0..3 {
                for row in 0..3 {
                    basis[col][row] *= scale;
                }
            }
        }
        mat4_mul(&mat4_mul(&space, &basis), &offset)
    }
    pub fn calc_matrix_final(&self) -> Mat4 {
        self.calc_matrix_final_params(&GizmoMatrixParams::default())
    }
    pub fn calc_matrix_final_no_offset(&self) -> Mat4 {
        let params = GizmoMatrixParams { matrix_offset: Some(MAT4_IDENTITY), ..Default::default() };
        self.calc_matrix_final_params(&params)
    }

    // Target properties.
    pub fn target_property_def(&mut self, idname: &str, array_length: usize) {
        self.target_properties.entry(idname.to_string()).or_insert_with(|| vec![0.0; array_length]);
    }
    pub fn target_property_is_valid(&self, idname: &str) -> bool {
        self.target_properties.contains_key(idname)
    }
    pub fn target_property_is_valid_any(&self) -> bool {
        !self.target_properties.is_empty()
    }
    pub fn target_property_float_get(&self, idname: &str) -> Option<f32> {
        self.target_properties.get(idname).and_then(|v| v.first().copied())
    }
    pub fn target_property_float_set(&mut self, idname: &str, value: f32) -> bool {
        let clamped = self.clamp_target(idname, value);
        match self.target_properties.get_mut(idname).and_then(|v| v.first_mut()) {
            Some(slot) => {
                *slot = clamped;
                true
            }
            None => false,
        }
    }
    pub fn target_property_float_get_array(&self, idname: &str) -> Option<&[f32]> {
        self.target_properties.get(idname).map(|v| v.as_slice())
    }
    pub fn target_property_float_set_array(&mut self, idname: &str, values: &[f32]) -> bool {
        let clamped: Vec<f32> = values.iter().map(|v| self.clamp_target(idname, *v)).collect();
        match self.target_properties.get_mut(idname) {
            Some(slot) => {
                for (dst, src) in slot.iter_mut().zip(clamped) {
                    *dst = src;
                }
                true
            }
            None => false,
        }
    }
    pub fn target_property_float_range_get(&self, idname: &str) -> Option<(f32, f32)> {
        self.target_property_ranges.get(idname).copied()
    }
    pub fn target_property_array_length(&self, idname: &str) -> usize {
        self.target_properties.get(idname).map(|v| v.len()).unwrap_or(0)
    }
    fn clamp_target(&self, idname: &str, value: f32) -> f32 {
        match self.target_property_ranges.get(idname) {
            Some((min, max)) => value.clamp(*min, *max),
            None => value,
        }
    }
}

/// Compare gizmos by scratch float (for depth sorting).
pub fn gizmo_cmp_temp_fl(a: &Gizmo, b: &Gizmo) -> std::cmp::Ordering {
    a.temp_f.partial_cmp(&b.temp_f).unwrap_or(std::cmp::Ordering::Equal)
}
pub fn gizmo_cmp_temp_fl_reverse(a: &Gizmo, b: &Gizmo) -> std::cmp::Ordering {
    gizmo_cmp_temp_fl(b, a)
}

/// Gizmo type registry entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GizmoTypeEntry {
    pub idname: String,
    pub target_property_defs: Vec<(String, usize)>,
}

/// Gizmo group type registry entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GizmoGroupTypeEntry {
    pub idname: String,
    pub name: String,
    pub flag: u32,
    pub spaceid: i16,
    pub regionid: i16,
    pub poll_result: bool,
    pub users: i32,
    pub update_tagged: bool,
    pub remove_tagged: bool,
}

/// A gizmo group instance in a map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoGroup {
    pub type_idname: String,
    pub gizmos: Vec<Gizmo>,
    pub tag_remove: bool,
    pub init_done: bool,
}

impl GizmoGroup {
    pub fn is_modal(&self) -> bool {
        self.gizmos.iter().any(|g| g.is_modal())
    }
    pub fn is_any_selected(&self) -> bool {
        self.gizmos.iter().any(|g| g.is_selected())
    }
}

/// A gizmo map: groups for one space/region, split by draw step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoMap {
    pub spaceid: i16,
    pub regionid: i16,
    pub groups: Vec<GizmoGroup>,
    pub refresh_tagged: [bool; 2],
    pub delay_refresh_tagged: bool,
    pub cursor: i32,
}

impl GizmoMap {
    pub fn new(spaceid: i16, regionid: i16) -> Self {
        Self { spaceid, regionid, ..Default::default() }
    }
    pub fn group_find(&self, type_idname: &str) -> Option<&GizmoGroup> {
        self.groups.iter().find(|g| g.type_idname == type_idname)
    }
    pub fn tag_refresh(&mut self) {
        self.refresh_tagged = [true, true];
    }
    pub fn tag_refresh_drawstep(&mut self, step: usize) {
        if step < 2 {
            self.refresh_tagged[step] = true;
        }
    }
    pub fn tag_delay_refresh_for_tweak_check(&mut self) {
        self.delay_refresh_tagged = true;
    }
    pub fn is_any_selected(&self) -> bool {
        self.groups.iter().any(|g| g.is_any_selected())
    }
    pub fn get_modal(&self) -> Option<&Gizmo> {
        self.groups.iter().flat_map(|g| &g.gizmos).find(|g| g.is_modal())
    }
    pub fn select_all(&mut self, select: bool) {
        for group in &mut self.groups {
            for gizmo in &mut group.gizmos {
                gizmo.select_set(select);
            }
        }
    }
    /// Bounds of gizmo locations; false when nothing qualifies.
    pub fn minmax(&self, use_hidden: bool, use_select: bool) -> Option<([f32; 3], [f32; 3])> {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        let mut found = false;
        for gizmo in self.groups.iter().flat_map(|g| &g.gizmos) {
            if gizmo.hidden && !use_hidden {
                continue;
            }
            if use_select && !gizmo.is_selected() {
                continue;
            }
            let loc = [
                gizmo.matrix_basis[3][0],
                gizmo.matrix_basis[3][1],
                gizmo.matrix_basis[3][2],
            ];
            for axis in 0..3 {
                min[axis] = min[axis].min(loc[axis]);
                max[axis] = max[axis].max(loc[axis]);
            }
            found = true;
        }
        found.then_some((min, max))
    }
}

/// Gizmo API state: registries, maps and recorded actions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoApi {
    pub gizmo_types: BTreeMap<String, GizmoTypeEntry>,
    pub group_types: BTreeMap<String, GizmoGroupTypeEntry>,
    /// Map types keyed by (spaceid, regionid), holding group idnames.
    pub map_types: BTreeMap<(i16, i16), Vec<String>>,
    pub maps: Vec<GizmoMap>,
    pub config_update_tagged: bool,
    pub actions: Vec<String>,
}

impl GizmoApi {
    pub fn call(&mut self, name: &str, args: &str) -> bool {
        if !api_has_function(name) {
            return false;
        }
        self.actions.push(format!("{name}({args})"));
        true
    }

    // Gizmo types.
    pub fn gizmotype_append(&mut self, entry: GizmoTypeEntry) -> bool {
        if self.gizmo_types.contains_key(&entry.idname) {
            return false;
        }
        self.gizmo_types.insert(entry.idname.clone(), entry);
        true
    }
    pub fn gizmotype_find(&self, idname: &str) -> Option<&GizmoTypeEntry> {
        self.gizmo_types.get(idname)
    }
    pub fn gizmotype_remove(&mut self, idname: &str) -> bool {
        self.gizmo_types.remove(idname).is_some()
    }
    pub fn gizmotype_target_property_find(
        &self,
        type_idname: &str,
        prop_idname: &str,
    ) -> Option<usize> {
        self.gizmo_types
            .get(type_idname)?
            .target_property_defs
            .iter()
            .find(|(name, _)| name == prop_idname)
            .map(|(_, len)| *len)
    }

    // Group types and config updates.
    pub fn gizmogrouptype_append(&mut self, entry: GizmoGroupTypeEntry) -> bool {
        if self.group_types.contains_key(&entry.idname) {
            return false;
        }
        self.group_types.insert(entry.idname.clone(), entry);
        true
    }
    pub fn gizmogrouptype_find(&self, idname: &str) -> Option<&GizmoGroupTypeEntry> {
        self.group_types.get(idname)
    }
    pub fn gizmo_group_type_poll(&self, idname: &str) -> bool {
        self.group_types.get(idname).map(|e| e.poll_result).unwrap_or(false)
    }
    pub fn gizmoconfig_update_tag_group_type_init(&mut self, idname: &str) {
        if let Some(entry) = self.group_types.get_mut(idname) {
            entry.update_tagged = true;
        }
        self.config_update_tagged = true;
    }
    pub fn gizmoconfig_update_tag_group_type_remove(&mut self, idname: &str) {
        if let Some(entry) = self.group_types.get_mut(idname) {
            entry.remove_tagged = true;
        }
        self.config_update_tagged = true;
    }
    pub fn gizmoconfig_update_tag_reinit_all(&mut self) {
        for entry in self.group_types.values_mut() {
            entry.update_tagged = true;
        }
        self.config_update_tagged = true;
    }
    /// Apply tagged config updates: removed types are dropped,
    /// init-tagged types are linked into their map types.
    pub fn gizmoconfig_update(&mut self) {
        let removed: Vec<String> = self
            .group_types
            .values()
            .filter(|e| e.remove_tagged)
            .map(|e| e.idname.clone())
            .collect();
        for idname in removed {
            self.group_types.remove(&idname);
            for groups in self.map_types.values_mut() {
                groups.retain(|g| g != &idname);
            }
        }
        let inits: Vec<(i16, i16, String)> = self
            .group_types
            .values()
            .filter(|e| e.update_tagged)
            .map(|e| (e.spaceid, e.regionid, e.idname.clone()))
            .collect();
        for (spaceid, regionid, idname) in inits {
            let groups = self.map_types.entry((spaceid, regionid)).or_default();
            if !groups.contains(&idname) {
                groups.push(idname);
            }
        }
        for entry in self.group_types.values_mut() {
            entry.update_tagged = false;
        }
        self.config_update_tagged = false;
    }

    // Map types.
    pub fn gizmomaptype_ensure(&mut self, spaceid: i16, regionid: i16) -> &mut Vec<String> {
        self.map_types.entry((spaceid, regionid)).or_default()
    }
    pub fn gizmomaptype_group_link(
        &mut self,
        spaceid: i16,
        regionid: i16,
        group_idname: &str,
    ) -> bool {
        if !self.group_types.contains_key(group_idname) {
            return false;
        }
        let groups = self.gizmomaptype_ensure(spaceid, regionid);
        if !groups.iter().any(|g| g == group_idname) {
            groups.push(group_idname.to_string());
        }
        true
    }
    pub fn gizmomaptype_group_unlink(
        &mut self,
        spaceid: i16,
        regionid: i16,
        group_idname: &str,
    ) -> bool {
        match self.map_types.get_mut(&(spaceid, regionid)) {
            Some(groups) => {
                let before = groups.len();
                groups.retain(|g| g != group_idname);
                groups.len() != before
            }
            None => false,
        }
    }
    pub fn gizmomaptype_group_find(
        &self,
        spaceid: i16,
        regionid: i16,
        group_idname: &str,
    ) -> bool {
        self.map_types
            .get(&(spaceid, regionid))
            .map(|groups| groups.iter().any(|g| g == group_idname))
            .unwrap_or(false)
    }

    /// Create a map instance with groups for every linked group type.
    pub fn gizmomap_new_from_type(&mut self, spaceid: i16, regionid: i16) -> usize {
        let mut map = GizmoMap::new(spaceid, regionid);
        if let Some(groups) = self.map_types.get(&(spaceid, regionid)) {
            for idname in groups {
                map.groups.push(GizmoGroup {
                    type_idname: idname.clone(),
                    ..Default::default()
                });
            }
        }
        self.maps.push(map);
        self.maps.len() - 1
    }

    /// Create a gizmo in a map group; the type must be registered.
    pub fn gizmo_new(
        &mut self,
        map_index: usize,
        group_idname: &str,
        type_idname: &str,
    ) -> Option<usize> {
        if !self.gizmo_types.contains_key(type_idname) {
            return None;
        }
        let map = self.maps.get_mut(map_index)?;
        let group = map.groups.iter_mut().find(|g| g.type_idname == group_idname)?;
        group.gizmos.push(Gizmo::new(type_idname, group_idname));
        Some(group.gizmos.len() - 1)
    }

    /// Remove groups tagged for removal (delayed unlink).
    pub fn gizmo_group_unlink_delayed(&mut self) {
        for map in &mut self.maps {
            map.groups.retain(|g| !g.tag_remove);
        }
    }

    pub fn gizmo_group_tag_remove(&mut self, group_idname: &str) {
        for map in &mut self.maps {
            for group in &mut map.groups {
                if group.type_idname == group_idname {
                    group.tag_remove = true;
                }
            }
        }
    }

    /// Keymap setup variants are recorded; the generic/select/drag
    /// distinction is preserved in the action name.
    pub fn gizmogroup_setup_keymap(&mut self, group_idname: &str, variant: &str) {
        self.actions.push(format!("gizmogroup_setup_keymap_{variant}:{group_idname}"));
    }
    pub fn gizmo_keymap_generic(&mut self, variant: &str) -> String {
        let name = format!("gizmo_keymap_generic_{variant}");
        self.actions.push(name.clone());
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_registries() {
        assert!(api_has_function("WM_gizmo_new"));
        assert!(api_has_function("WM_gizmomap_draw"));
        assert!(!api_has_function("WM_gizmo_nope"));
        let mut api = GizmoApi::default();
        assert!(api.gizmotype_append(GizmoTypeEntry {
            idname: "GIZMO_GT_arrow_3d".into(),
            target_property_defs: vec![("offset".into(), 3)],
        }));
        assert!(!api.gizmotype_append(GizmoTypeEntry {
            idname: "GIZMO_GT_arrow_3d".into(),
            ..Default::default()
        }));
        assert_eq!(api.gizmotype_target_property_find("GIZMO_GT_arrow_3d", "offset"), Some(3));
        assert!(api.gizmogrouptype_append(GizmoGroupTypeEntry {
            idname: "OBJECT_GGT_gizmo".into(),
            spaceid: 1,
            regionid: 0,
            poll_result: true,
            ..Default::default()
        }));
        assert!(api.gizmo_group_type_poll("OBJECT_GGT_gizmo"));
        api.gizmoconfig_update_tag_group_type_init("OBJECT_GGT_gizmo");
        api.gizmoconfig_update();
        assert!(api.gizmomaptype_group_find(1, 0, "OBJECT_GGT_gizmo"));
        let map = api.gizmomap_new_from_type(1, 0);
        let gizmo = api.gizmo_new(map, "OBJECT_GGT_gizmo", "GIZMO_GT_arrow_3d").unwrap();
        assert_eq!(gizmo, 0);
        assert!(api.call("WM_gizmomap_draw", ""));
        assert!(!api.call("WM_nope", ""));
    }

    #[test]
    fn gizmo_state_and_matrix() {
        let mut gizmo = Gizmo::new("GIZMO_GT_arrow_3d", "OBJECT_GGT_gizmo");
        gizmo.set_matrix_location([1.0, 2.0, 3.0]);
        gizmo.set_matrix_offset_location([10.0, 0.0, 0.0]);
        assert_eq!(gizmo.calc_matrix_final()[3][0], 11.0);
        assert_eq!(gizmo.calc_matrix_final_no_offset()[3][0], 1.0);
        gizmo.select_set(true);
        assert!(gizmo.is_selected());
        gizmo.operator_set(-1, "transform.translate");
        assert_eq!(gizmo.operator_get(-1), Some("transform.translate"));
        gizmo.target_property_def("offset", 1);
        gizmo.target_property_ranges.insert("offset".into(), (0.0, 1.0));
        assert!(gizmo.target_property_float_set("offset", 2.0));
        assert_eq!(gizmo.target_property_float_get("offset"), Some(1.0));
        assert!(!gizmo.target_property_float_set("missing", 1.0));
    }

    #[test]
    fn map_minmax_and_sort() {
        let mut map = GizmoMap::new(1, 0);
        let mut group = GizmoGroup::default();
        let mut a = Gizmo::default();
        a.set_matrix_location([-1.0, 0.0, 0.0]);
        a.temp_f = 2.0;
        let mut b = Gizmo::default();
        b.set_matrix_location([3.0, 1.0, 0.0]);
        b.temp_f = 1.0;
        group.gizmos = vec![a, b];
        map.groups.push(group);
        let (min, max) = map.minmax(false, false).unwrap();
        assert_eq!(min[0], -1.0);
        assert_eq!(max[0], 3.0);
        assert!(map.minmax(false, true).is_none());
        let gizmos = &map.groups[0].gizmos;
        assert_eq!(gizmo_cmp_temp_fl(&gizmos[0], &gizmos[1]), std::cmp::Ordering::Greater);
        assert_eq!(
            gizmo_cmp_temp_fl_reverse(&gizmos[0], &gizmos[1]),
            std::cmp::Ordering::Less
        );
    }
}

//! Internal gizmo-library declarations: common interaction data.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/gizmo_library_intern.hh";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

pub const DIAL_RESOLUTION: usize = 48;
/// Pick bias for wire/small gizmos, in logical pixels.
pub const WM_GIZMO_SELECT_BIAS: f32 = 6.0;
pub fn wm_gizmo_select_bias(select: bool, ui_scale: f32) -> f32 {
    if select { WM_GIZMO_SELECT_BIAS * ui_scale } else { 0.0 }
}
/// Data for common (constrained/unconstrained) gizmo interactions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GizmoCommonData {
    pub range_fac: f32,
    pub offset: f32,
    pub range: f32,
    pub min: f32,
    pub max: f32,
    pub is_custom_range_set: bool,
}
impl Default for GizmoCommonData {
    fn default() -> Self {
        Self { range_fac: 1.0, offset: 0.0, range: 1.0, min: 0.0, max: 1.0,
               is_custom_range_set: false }
    }
}
impl GizmoCommonData {
    pub fn set_custom_range(&mut self, min: f32, max: f32) {
        self.min = min;
        self.max = max;
        self.range = max - min;
        self.is_custom_range_set = true;
    }
}
/// State captured when a gizmo drag starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GizmoInteraction {
    pub init_value: f32,
    pub init_mval: [f32; 2],
    pub init_offset: f32,
    pub init_matrix_final: [[f32; 4]; 4],
    pub init_matrix_basis: [[f32; 4]; 4],
    pub prev_offset: f32,
    /// Accumulated precision-mode offset; prevents jumps when toggling.
    pub precision_offset: f32,
}
impl GizmoInteraction {
    pub fn new(init_value: f32, init_mval: [f32; 2], init_offset: f32) -> Self {
        let ident = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        Self { init_value, init_mval, init_offset, init_matrix_final: ident,
               init_matrix_basis: ident, prev_offset: 0.0, precision_offset: 0.0 }
    }
}
/// Functions implemented in gizmo_library_utils.cc / draw utils,
/// named here so callers have one declaration site.
pub const DECLARED_FUNCTIONS: [&str; 9] = [
    "gizmo_offset_from_value", "gizmo_value_from_offset",
    "gizmo_property_data_update", "gizmo_property_value_reset",
    "gizmo_color_get", "gizmo_window_project_2d", "gizmo_window_project_3d",
    "gizmo_find_from_properties", "wm_gizmo_geometryinfo_draw",
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bias_only_when_selecting() {
        assert_eq!(wm_gizmo_select_bias(false, 2.0), 0.0);
        assert_eq!(wm_gizmo_select_bias(true, 2.0), 12.0);
    }
    #[test]
    fn custom_range_updates_span() {
        let mut d = GizmoCommonData::default();
        d.set_custom_range(-1.0, 3.0);
        assert_eq!(d.range, 4.0);
        assert!(d.is_custom_range_set);
    }
}

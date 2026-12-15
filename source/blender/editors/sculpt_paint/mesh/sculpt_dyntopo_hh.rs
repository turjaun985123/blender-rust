//! Dynamic topology interface (header): warning flags, enable/disable entry
//! points, and detail-size conversions between constant/brush/relative modes.
//! Stand-in: object scale is passed as a scalar instead of a 4x4 matrix.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_dyntopo.hh";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written-partial: BMesh/Main/Depsgraph session mutation declared as state transitions, detail-size math exact";
pub type Float3 = [f32; 3];

/// Warnings raised before enabling dyntopo (bit flags, upstream values).
pub mod warn_flag {
    pub const OKAY: u32 = 0;
    pub const ATTRIBUTES: u32 = 1 << 1;
    pub const MODIFIER: u32 = 1 << 2;
}
pub fn warn_has(flag: u32, bit: u32) -> bool { flag & bit != 0 }

/// Session state the enable/disable functions transition between.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DyntopoState { #[default] Disabled, Enabled }
#[derive(Clone, Copy, Debug, Default)]
pub struct DyntopoSession {
    pub state: DyntopoState,
    pub has_bmesh: bool,
    pub has_bmesh_log: bool,
    pub pbvh_valid: bool,
    pub deform_mats_valid: bool,
}
impl DyntopoSession {
    /// `enable_ex`: free PBVH/deform mats, build BMesh from mesh, triangulate,
    /// ensure `.sculpt_mask`, tag geometry for recalc.
    pub fn enable_ex(&mut self) {
        self.pbvh_valid = false;
        self.deform_mats_valid = false;
        self.has_bmesh = true;
        self.state = DyntopoState::Enabled;
    }
    /// `disable`: drop dyntopo node-id layers, free PBVH, write BMesh back to
    /// mesh (or restore from undo), free BMesh + log, reset particles.
    pub fn disable(&mut self) {
        self.pbvh_valid = false;
        self.has_bmesh = false;
        self.has_bmesh_log = false;
        self.state = DyntopoState::Disabled;
    }
    pub fn is_enabled(&self) -> bool { self.state == DyntopoState::Enabled }
}

/// A stroke uses dyntopo when the session has a BMesh and the brush is not a
/// type that forbids topology changes (mask/paint family upstream).
pub fn stroke_is_dyntopo(has_bmesh: bool, brush_allows_dyntopo: bool) -> bool {
    has_bmesh && brush_allows_dyntopo
}

/// Triangulation is needed when loops are not already all triangles.
pub fn triangulate_needed(totloop: usize, totface: usize) -> bool {
    totloop != totface * 3
}

/// Attribute layers dyntopo can carry: `.sculpt_mask` float plus BMesh
/// built-in stored attributes; everything else warns.
pub fn dyntopo_supports_layer(name: &str, is_float: bool, stored_in_bmesh_builtin: bool) -> bool {
    if is_float && name == ".sculpt_mask" { return true; }
    stored_in_bmesh_builtin
}
pub fn check_attribute_warning(layers: &[(&str, bool, bool)],
                               has_constructive_modifier_enabled: bool) -> u32 {
    let mut flag = warn_flag::OKAY;
    if layers.iter().any(|&(n, f, b)| !dyntopo_supports_layer(n, f, b)) {
        flag |= warn_flag::ATTRIBUTES;
    }
    if has_constructive_modifier_enabled { flag |= warn_flag::MODIFIER; }
    flag
}

pub mod detail_size {
    /// Verified upstream constants.
    pub const RELATIVE_SCALE_FACTOR: f32 = 0.4;
    pub const EDGE_LENGTH_MIN_FACTOR: f32 = 0.4;

    /// Constant detail (edges per unit, object scale applied) -> edge length.
    pub fn constant_to_detail_size(constant_detail: f32, object_scale: f32) -> f32 {
        1.0 / (constant_detail * object_scale)
    }
    /// Brush detail percent of brush radius -> edge length.
    pub fn brush_to_detail_size(brush_percent: f32, brush_radius: f32) -> f32 {
        brush_radius * brush_percent / 100.0
    }
    /// Relative (screen-space) detail -> edge length.
    pub fn relative_to_detail_size(relative_detail: f32, brush_radius: f32,
                                   pixel_radius: f32, pixel_size: f32) -> f32 {
        (brush_radius / pixel_radius) * (relative_detail * pixel_size) / RELATIVE_SCALE_FACTOR
    }
    pub fn constant_to_brush_detail(constant_detail: f32, brush_radius: f32,
                                    object_scale: f32) -> f32 {
        100.0 / (constant_detail * brush_radius * object_scale)
    }
    pub fn constant_to_relative_detail(constant_detail: f32, brush_radius: f32,
        pixel_radius: f32, pixel_size: f32, object_scale: f32) -> f32 {
        (pixel_radius / brush_radius) * (RELATIVE_SCALE_FACTOR / pixel_size)
            * (1.0 / (constant_detail * object_scale))
    }
    /// Minimum edge length dyntopo collapses toward for a detail size.
    pub fn edge_length_min(detail_size: f32) -> f32 {
        detail_size * EDGE_LENGTH_MIN_FACTOR
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warn_bits() {
        assert_eq!(warn_flag::ATTRIBUTES, 2);
        assert_eq!(warn_flag::MODIFIER, 4);
        let f = check_attribute_warning(&[(".sculpt_mask", true, false), ("uv", false, false)], true);
        assert!(warn_has(f, warn_flag::ATTRIBUTES));
        assert!(warn_has(f, warn_flag::MODIFIER));
    }
    #[test]
    fn detail_round_trip() {
        let d = detail_size::constant_to_detail_size(50.0, 1.0);
        let pct = detail_size::constant_to_brush_detail(50.0, 0.5, 1.0);
        assert!((detail_size::brush_to_detail_size(pct, 0.5) - d).abs() < 1e-6);
    }
    #[test]
    fn session_transitions() {
        let mut s = DyntopoSession::default();
        s.enable_ex();
        assert!(s.is_enabled() && s.has_bmesh);
        s.disable();
        assert!(!s.is_enabled() && !s.has_bmesh);
        assert!(triangulate_needed(4, 1));
        assert!(!triangulate_needed(3, 1));
    }
}

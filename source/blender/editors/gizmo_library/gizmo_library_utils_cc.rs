//! Common gizmo interaction math: value<->offset, color, projection.
//! Window/region access is recorded as data; matrix math is real.
pub const ORIGINAL_PATH: &str = "source/blender/editors/gizmo_library/gizmo_library_utils.cc";
pub const ORIGINAL_LINES: u32 = 295;
pub const STATUS: &str = "written";

pub const GIZMO_PRECISION_FAC: f32 = 0.05;
pub const WM_GIZMO_DRAW_HOVER: u32 = 1 << 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GizmoCommonData {
    pub range_fac: f32, pub offset: f32, pub range: f32,
    pub min: f32, pub max: f32, pub is_custom_range_set: bool,
}
impl Default for GizmoCommonData {
    fn default() -> Self {
        Self { range_fac: 1.0, offset: 0.0, range: 1.0, min: 0.0, max: 1.0,
               is_custom_range_set: false }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GizmoInteraction {
    pub init_value: f32, pub init_mval: [f32; 2], pub init_offset: f32,
    pub prev_offset: f32, pub precision_offset: f32,
}

fn offset_from_value_constr(range_fac: f32, min: f32, range: f32, value: f32, inverted: bool) -> f32 {
    if range == 0.0 { return 0.0; }
    if inverted { range_fac * (min + range - value) / range }
    else { range_fac * (value / range) }
}
fn value_from_offset_constr(range_fac: f32, min: f32, range: f32, value: f32, inverted: bool) -> f32 {
    if range_fac == 0.0 { return min; }
    if inverted { min + range - value * range / range_fac }
    else { value * range / range_fac }
}
pub fn gizmo_offset_from_value(data: &GizmoCommonData, value: f32, constrained: bool, inverted: bool) -> f32 {
    if constrained {
        offset_from_value_constr(data.range_fac, data.min, data.range, value, inverted)
    } else { value }
}
pub fn gizmo_value_from_offset(
    data: &GizmoCommonData, inter: &mut GizmoInteraction, offset: f32,
    constrained: bool, inverted: bool, use_precision: bool,
) -> f32 {
    if use_precision {
        inter.precision_offset += offset - inter.prev_offset;
    }
    inter.prev_offset = offset;
    let ofs_new = inter.init_offset + offset
        - inter.precision_offset * (1.0 - GIZMO_PRECISION_FAC);
    let mut value = if constrained {
        value_from_offset_constr(data.range_fac, data.min, data.range, ofs_new, inverted)
    } else { ofs_new };
    if data.is_custom_range_set {
        value = value.clamp(data.min, data.min + data.range);
    }
    value
}
/// Refresh `data.offset` from the bound property. `property` is None
/// when the gizmo property has neither RNA prop nor custom getter.
pub fn gizmo_property_data_update(
    data: &mut GizmoCommonData, property: Option<(f32, Option<[f32; 2]>)>,
    constrained: bool, inverted: bool,
) {
    let Some((value, range)) = property else { data.offset = 0.0; return; };
    if constrained {
        if !data.is_custom_range_set {
            if let Some([lo, hi]) = range {
                data.range = hi - lo;
                data.min = lo;
            }
        }
        data.offset = offset_from_value_constr(data.range_fac, data.min, data.range, value, inverted);
    } else {
        data.offset = value;
    }
}
/// Recorded action: write the initial value back to the property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyReset { pub value: f32 }
pub fn gizmo_property_value_reset(inter: &GizmoInteraction) -> PropertyReset {
    PropertyReset { value: inter.init_value }
}
pub fn gizmo_color_get(color: [f32; 4], color_hi: [f32; 4], flag: u32, highlight: bool) -> [f32; 4] {
    if highlight && flag & WM_GIZMO_DRAW_HOVER == 0 { color_hi } else { color }
}

// --- 4x4 matrix helpers (column-major like Blender float[4][4]) ---
pub type Mat4 = [[f32; 4]; 4];
pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat4_mul_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}
/// General inverse via Gauss-Jordan; None when singular (the original
/// logs a warning and proceeds with garbage — we report instead).
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f32; 8]; 4];
    for r in 0..4 {
        for c in 0..4 { a[r][c] = m[c][r]; }
        a[r][4 + r] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
        if a[pivot][col].abs() < 1e-12 { return None; }
        a.swap(col, pivot);
        let d = a[col][col];
        for v in &mut a[col] { *v /= d; }
        for r in 0..4 {
            if r != col && a[r][col] != 0.0 {
                let f = a[r][col];
                for c in 0..8 { let sub = f * a[col][c]; a[r][c] -= sub; }
            }
        }
    }
    let mut out = mat4_identity();
    for r in 0..4 { for c in 0..4 { out[c][r] = a[r][4 + c]; } }
    Some(out)
}
/// 2D-gizmo path of gizmo_window_project_2d: mouse through inverse
/// final matrix. The 3D plane-intersection path needs a region and
/// is returned as a recorded request by `project_2d_request`.
pub fn gizmo_window_project_2d(mat_final: &Mat4, mval: [f32; 2]) -> Option<[f32; 2]> {
    let inv = mat4_invert(mat_final)?;
    let co = mat4_mul_point(&inv, [mval[0], mval[1], 0.0]);
    Some([co[0], co[1]])
}
pub fn gizmo_window_project_3d(mat_final: &Mat4, mval: [f32; 2]) -> Option<[f32; 3]> {
    let inv = mat4_invert(mat_final)?;
    Some(mat4_mul_point(&inv, [mval[0], mval[1], 0.0]))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectRequest { pub axis: usize, pub use_offset: bool, pub is_3d_group: bool }
pub fn project_2d_request(axis: usize, use_offset: bool, is_3d_group: bool) -> ProjectRequest {
    ProjectRequest { axis: axis % 3, use_offset, is_3d_group }
}
/// gizmo_find_from_properties over a flattened screen/area/region walk.
#[derive(Clone, Debug, PartialEq)]
pub struct GizmoRef { pub id: usize, pub properties_id: usize, pub spacetype: i32, pub region_type: i32 }
pub fn gizmo_find_from_properties(
    gizmos: &[GizmoRef], properties_id: usize, spacetype: i32, region_type: i32,
) -> Option<usize> {
    const ANY: i32 = -1;
    gizmos.iter()
        .find(|g| g.properties_id == properties_id
            && (spacetype == ANY || g.spacetype == spacetype)
            && (region_type == ANY || g.region_type == region_type))
        .map(|g| g.id)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constrained_round_trip() {
        let data = GizmoCommonData { range_fac: 2.0, range: 10.0, min: 0.0, ..Default::default() };
        let ofs = gizmo_offset_from_value(&data, 5.0, true, false);
        assert!((ofs - 1.0).abs() < 1e-6);
        let mut inter = GizmoInteraction::default();
        let v = gizmo_value_from_offset(&data, &mut inter, ofs, true, false, false);
        assert!((v - 5.0).abs() < 1e-6);
    }
    #[test]
    fn precision_slows_motion() {
        let data = GizmoCommonData::default();
        let mut inter = GizmoInteraction::default();
        let v = gizmo_value_from_offset(&data, &mut inter, 1.0, false, false, true);
        assert!((v - GIZMO_PRECISION_FAC).abs() < 1e-6);
    }
    #[test]
    fn invert_translation() {
        let mut m = mat4_identity();
        m[3] = [10.0, 20.0, 0.0, 1.0];
        assert_eq!(gizmo_window_project_2d(&m, [10.0, 20.0]), Some([0.0, 0.0]));
    }
    #[test]
    fn highlight_color_rules() {
        assert_eq!(gizmo_color_get([1.0; 4], [2.0; 4], 0, true), [2.0; 4]);
        assert_eq!(gizmo_color_get([1.0; 4], [2.0; 4], WM_GIZMO_DRAW_HOVER, true), [1.0; 4]);
    }
}

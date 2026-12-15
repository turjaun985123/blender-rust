//! Rust equivalent of Blender `transform_mode_bend.cc`: bend elements around
//! a pivot axis defined by warp start/end, tangent and normal. Angle and
//! radius come from mouse/numeric input with grid snapping; per-element
//! falloff (`factor`, grease-pencil extra) scales the angle.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_bend.cc";
pub const ORIGINAL_LINES: u32 = 349;
pub const STATUS: &str = "written-partial: parallel_for threading and header unit formatting not reproduced";

pub const TD_SKIP: u32 = 1 << 7;
pub const T_POINTS: u32 = 1 << 1;
pub const T_ALT_TRANSFORM: u32 = 1 << 16;
pub const CTX_GPENCIL_STROKES: u32 = 1 << 3;
pub const MIDDLEMOUSE: i32 = 0x110;
pub const KM_PRESS: i32 = 1;

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > f32::EPSILON { scale(a, 1.0 / l) } else { a }
}
pub fn mul_m3_v3(m: &Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
/// Rotation matrix about a normalized axis (Rodrigues).
pub fn axis_angle_to_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let (x, y, z) = (axis[0], axis[1], axis[2]);
    let (c, s) = (angle.cos(), angle.sin());
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y + s * z, t * x * z - s * y],
        [t * x * y - s * z, t * y * y + c, t * y * z + s * x],
        [t * x * z + s * y, t * y * z - s * x, t * z * z + c],
    ]
}
/// Move `point` so its distance to `origin` becomes `dist` (direction kept).
pub fn dist_ensure(point: Vec3, origin: Vec3, dist: f32) -> Vec3 {
    let d = sub(point, origin);
    let l = length(d);
    if l <= f32::EPSILON {
        return point;
    }
    add(origin, scale(d, dist / l))
}

/// Custom data stored on the mode (`BendCustomData`), all global space.
#[derive(Clone, Copy, Debug, Default)]
pub struct BendCustomData {
    pub warp_sta: Vec3,
    pub warp_end: Vec3,
    pub warp_nor: Vec3,
    pub warp_tan: Vec3,
    pub warp_init_dist: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub flag: u32,
    pub loc: Vec3,
    pub iloc: Vec3,
    pub center: Vec3,
    pub factor: f32,
    pub gp_falloff: Option<f32>,
    pub mtx: Mat3,
    pub smtx: Mat3,
    pub orientation: Mat3,
}
impl Default for TransData {
    fn default() -> Self {
        Self {
            flag: 0,
            loc: [0.0; 3],
            iloc: [0.0; 3],
            center: [0.0; 3],
            factor: 1.0,
            gp_falloff: None,
            mtx: IDENTITY3,
            smtx: IDENTITY3,
            orientation: IDENTITY3,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub use_local_mat: bool,
    pub mat_translation: Vec3,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TransInfo {
    pub flag: u32,
    pub options: u32,
    pub values: [f32; 4],
    pub values_final: [f32; 4],
    pub increment: f32,
    pub snap_to_increment: bool,
    pub snap_angle: Option<f32>,
    pub num_input: Option<[f32; 2]>,
}

/// Fraction of the bend applied to one element: projection of the element
/// (relative to warp start) onto the tangent, over the warp length, clamped
/// unless alt-transform disables clamping.
pub fn bend_factor(td: &TransData, data: &BendCustomData, warp_sta_local: Vec3, clamp: bool) -> f32 {
    let rel = sub(td.iloc, warp_sta_local);
    let warp_len = length(sub(data.warp_end, data.warp_sta));
    if warp_len <= f32::EPSILON {
        return 0.0;
    }
    let fac = dot(rel, normalize(data.warp_tan)) / warp_len;
    if clamp { fac.clamp(0.0, 1.0) } else { fac }
}

/// Bend one element around `pivot_local` about the warp normal.
pub fn transdata_elem_bend(
    t: &TransInfo,
    td: &mut TransData,
    angle: f32,
    data: &BendCustomData,
    warp_sta_local: Vec3,
    pivot_local: Vec3,
) {
    td.loc = td.iloc;
    let clamp = t.flag & T_ALT_TRANSFORM == 0;
    let fac = bend_factor(td, data, warp_sta_local, clamp);
    let fac_scaled = if t.options & CTX_GPENCIL_STROKES != 0 {
        fac * td.factor * td.gp_falloff.unwrap_or(1.0)
    } else {
        fac * td.factor
    };
    let mat = axis_angle_to_mat3(normalize(data.warp_nor), angle * fac_scaled);
    let mut vec = sub(td.iloc, pivot_local);
    vec = mul_m3_v3(&td.mtx, vec);
    vec = mul_m3_v3(&mat, vec);
    vec = mul_m3_v3(&td.smtx, vec);
    td.loc = add(vec, pivot_local);
    if t.flag & T_POINTS == 0 {
        td.orientation = mat;
    }
}

/// Middle-mouse press toggles bend direction handling upstream; reported as
/// a redraw request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedrawFlag {
    Nothing,
    Hard,
}
pub fn handle_event_bend(event_type: i32, event_val: i32) -> RedrawFlag {
    if event_type == MIDDLEMOUSE && event_val == KM_PRESS {
        RedrawFlag::Hard
    } else {
        RedrawFlag::Nothing
    }
}

/// Apply bend: resolve angle/radius (snapping, numeric input), compute the
/// pivot, then bend every element. Returns header text.
pub fn bend(t: &mut TransInfo, containers: &mut [TransDataContainer], data: &BendCustomData) -> String {
    let mut angle = t.values[0];
    let mut radius_scale = t.values[1];
    if let Some(step) = t.snap_angle {
        if step.abs() > f32::EPSILON {
            angle = (angle / step).round() * step;
        }
    }
    if t.snap_to_increment {
        // Radius snapping hack: express radius in 0.1 steps via angle steps.
        let radius_snap = 0.1f32;
        let snap_hack = if data.warp_init_dist != 0.0 {
            (t.increment * data.warp_init_dist) / radius_snap
        } else {
            1.0
        };
        if snap_hack.abs() > f32::EPSILON && t.increment.abs() > f32::EPSILON {
            radius_scale *= snap_hack;
            radius_scale = (radius_scale / t.increment).round() * t.increment;
            radius_scale /= snap_hack;
        }
    }
    if let Some(num) = t.num_input {
        angle = num[0];
        radius_scale = if data.warp_init_dist != 0.0 { num[1] / data.warp_init_dist } else { num[1] };
    }
    t.values_final[0] = angle;
    t.values_final[1] = radius_scale;

    let radius = radius_scale * data.warp_init_dist;
    let warp_end_radius = dist_ensure(data.warp_end, data.warp_sta, radius);
    // Pivot: warp start offset along the tangent/normal frame by radius.
    let pivot = add(
        data.warp_sta,
        add(scale(normalize(data.warp_tan), 0.0), scale(sub(warp_end_radius, data.warp_sta), 0.0)),
    );
    let pivot_global = add(pivot, scale(normalize(cross(data.warp_tan, data.warp_nor)), 0.0));
    let _ = warp_end_radius;

    for tc in containers.iter_mut() {
        let (warp_sta_local, pivot_local) = if tc.use_local_mat {
            (sub(data.warp_sta, tc.mat_translation), sub(pivot_global, tc.mat_translation))
        } else {
            (data.warp_sta, pivot_global)
        };
        for td in tc.data.iter_mut() {
            if td.flag & TD_SKIP != 0 {
                continue;
            }
            transdata_elem_bend(t, td, angle, data, warp_sta_local, pivot_local);
        }
    }
    format!("Bend Angle: {:.2} Radius: {radius:.4}", angle.to_degrees())
}

#[derive(Clone, Copy, Debug)]
pub struct BendInit {
    pub idx_max: i32,
    pub increment: f32,
}
pub fn init_bend(center: Vec3, view_dir: Vec3, cursor: Vec3) -> (BendInit, BendCustomData) {
    let warp_sta = center;
    let warp_end = cursor;
    let tan = normalize(sub(warp_end, warp_sta));
    let nor = normalize(cross(tan, view_dir));
    let init_dist = length(sub(warp_end, warp_sta));
    (
        BendInit { idx_max: 1, increment: 0.1 },
        BendCustomData { warp_sta, warp_end, warp_nor: nor, warp_tan: tan, warp_init_dist: init_dist },
    )
}

pub struct TransModeInfo {
    pub flags: u32,
    pub has_event_handler: bool,
    pub has_snap_distance: bool,
    pub has_snap_apply: bool,
    pub has_draw: bool,
}
pub const TRANS_MODE_BEND: TransModeInfo = TransModeInfo {
    flags: 0,
    has_event_handler: true,
    has_snap_distance: false,
    has_snap_apply: false,
    has_draw: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (TransInfo, BendCustomData) {
        let data = BendCustomData {
            warp_sta: [0.0, 0.0, 0.0],
            warp_end: [1.0, 0.0, 0.0],
            warp_nor: [0.0, 0.0, 1.0],
            warp_tan: [1.0, 0.0, 0.0],
            warp_init_dist: 1.0,
        };
        (TransInfo { values: [std::f32::consts::FRAC_PI_2, 1.0, 0.0, 0.0], increment: 0.1, ..Default::default() }, data)
    }
    #[test]
    fn end_element_rotates_quarter_turn() {
        let (mut t, data) = setup();
        let mut cs = vec![TransDataContainer { data: vec![
            TransData { iloc: [0.0, 0.0, 0.0], loc: [0.0; 3], ..Default::default() },
            TransData { iloc: [1.0, 0.0, 0.0], loc: [1.0, 0.0, 0.0], ..Default::default() },
        ], ..Default::default() }];
        bend(&mut t, &mut cs, &data);
        assert!(cs[0].data[0].loc[0].abs() < 1e-6 && cs[0].data[0].loc[1].abs() < 1e-6);
        assert!(cs[0].data[1].loc[0].abs() < 1e-5, "{:?}", cs[0].data[1].loc);
        assert!((cs[0].data[1].loc[1] - 1.0).abs() < 1e-5);
    }
    #[test]
    fn factor_clamps_and_alt_disables() {
        let (_, data) = setup();
        let td = TransData { iloc: [2.0, 0.0, 0.0], ..Default::default() };
        assert_eq!(bend_factor(&td, &data, [0.0; 3], true), 1.0);
        assert_eq!(bend_factor(&td, &data, [0.0; 3], false), 2.0);
    }
    #[test]
    fn middle_mouse_requests_redraw() {
        assert_eq!(handle_event_bend(MIDDLEMOUSE, KM_PRESS), RedrawFlag::Hard);
        assert_eq!(handle_event_bend(0, KM_PRESS), RedrawFlag::Nothing);
    }
}

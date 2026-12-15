//! Rust mirror of `source/blender/editors/object/object_warp.cc`:
//! `TRANSFORM_OT_vertex_warp` definition plus warp mathematics over
//! stand-in transform-vertex / view-matrix types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_warp.cc";
pub const ORIGINAL_LINES: u32 = 323;
pub const STATUS: &str =
    "written-partial: bContext/TransVertStore/RNA property storage and ED_transverts_poll replaced by stand-ins";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropKind {
    Float { default: f32, soft_min: f32, soft_max: f32, angle: bool },
    FloatArray { len: usize, hidden: bool },
}
#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: PropKind,
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [PropDef],
}
const DEG: f32 = std::f32::consts::PI / 180.0;
pub const OPERATORS: &[OperatorDef] = &[OperatorDef {
    name: "Warp", idname: "TRANSFORM_OT_vertex_warp",
    description: "Warp vertices around the cursor", poll: "ED_transverts_poll",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    props: &[
        PropDef { name: "warp_angle", label: "Warp Angle", description: "Amount to warp about the cursor",
            kind: PropKind::Float { default: 360.0 * DEG, soft_min: -360.0 * DEG, soft_max: 360.0 * DEG, angle: true } },
        PropDef { name: "offset_angle", label: "Offset Angle", description: "Angle to use as the basis for warping",
            kind: PropKind::Float { default: 0.0, soft_min: -360.0 * DEG, soft_max: 360.0 * DEG, angle: true } },
        PropDef { name: "min", label: "Min", description: "",
            kind: PropKind::Float { default: -1.0, soft_min: -100.0, soft_max: 100.0, angle: false } },
        PropDef { name: "max", label: "Max", description: "",
            kind: PropKind::Float { default: 1.0, soft_min: -100.0, soft_max: 100.0, angle: false } },
        PropDef { name: "viewmat", label: "Matrix", description: "",
            kind: PropKind::FloatArray { len: 16, hidden: true } },
        PropDef { name: "center", label: "Center", description: "",
            kind: PropKind::FloatArray { len: 3, hidden: true } },
    ],
}];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat4_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}
/// General 4x4 inverse via Gauss-Jordan; `None` when singular.
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let mut a = [[0.0f32; 8]; 4];
    for i in 0..4 {
        a[i][..4].copy_from_slice(&m[i]);
        a[i][4 + i] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for v in &mut a[col] {
            *v /= d;
        }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for k in 0..8 {
                    let sub = f * a[col][k];
                    a[row][k] -= sub;
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        out[i].copy_from_slice(&a[i][4..]);
    }
    Some(out)
}

/// Roll the view matrix about Z by `offset_angle`
/// (`object_warp_calc_view_matrix` core).
pub fn warp_view_matrix(viewmat: &Mat4, offset_angle: f32) -> Mat4 {
    let (s, c) = offset_angle.sin_cos();
    let roll: Mat4 = [
        [c, -s, 0.0, 0.0], [s, c, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
    ];
    mat4_mul(&roll, viewmat)
}

/// Min/max view-space X relative to `center_view`
/// (`object_warp_transverts_minmax_x`).
pub fn transverts_minmax_x(verts: &[[f32; 3]], mat_view: &Mat4, center_view: [f32; 2]) -> (f32, f32) {
    if verts.is_empty() {
        return (0.0, 0.0);
    }
    let mut min = f32::MAX;
    let mut max = -f32::MAX;
    for v in verts {
        let x = mat4_point(mat_view, *v)[0];
        min = min.min(x);
        max = max.max(x);
    }
    (min - center_view[0], max - center_view[0])
}

/// Warp in place: view-space X in `[min, max]` maps onto a rotation about
/// the cursor; outside vertices are pushed along the end tangent
/// directions. Mirrors `object_warp_transverts` semantics.
pub fn warp_transverts(
    verts: &mut [[f32; 3]], mat_view: &Mat4, center_view: [f32; 2],
    warp_angle: f32, min: f32, max: f32,
) -> bool {
    if min == max {
        return false;
    }
    let Some(imat_view) = mat4_invert(mat_view) else { return false };
    let angle = -warp_angle;
    let range = max - min;
    let mid = min + 0.5 * range;
    let phi_half = angle * 0.5;
    let dir_max = [phi_half.cos(), phi_half.sin()];
    let dir_min = [-dir_max[0], dir_max[1]];
    for v in verts.iter_mut() {
        let mut co = mat4_point(mat_view, *v);
        co[0] -= center_view[0];
        co[1] -= center_view[1];
        let mut val = co[0];
        let co_add = if val < min {
            let a = [dir_min[0] * (min - val), dir_min[1] * (min - val)];
            val = min;
            a
        } else if val > max {
            let a = [dir_max[0] * (val - max), dir_max[1] * (val - max)];
            val = max;
            a
        } else {
            [0.0, 0.0]
        };
        let phi = (val - mid) / range * angle;
        let (s, c) = phi.sin_cos();
        co[0] = -s * co[1] + co_add[0] + center_view[0];
        co[1] = c * co[1] + co_add[1] + center_view[1];
        *v = mat4_point(&imat_view, co);
    }
    true
}

#[derive(Clone, Debug)]
pub struct WarpProps {
    pub warp_angle: f32,
    pub offset_angle: f32,
    pub min: Option<f32>,
    pub max: Option<f32>,
    pub viewmat: Option<Mat4>,
    pub center: Option<[f32; 3]>,
}
impl Default for WarpProps {
    fn default() -> Self {
        Self { warp_angle: 360.0 * DEG, offset_angle: 0.0, min: None, max: None, viewmat: None, center: None }
    }
}

/// Exec stand-in: stored hidden props win, otherwise computed and stored.
pub fn warp_verts_exec(
    verts: &mut [[f32; 3]], scene_viewmat: &Mat4, scene_center: [f32; 3], props: &mut WarpProps,
) -> bool {
    let viewmat = *props.viewmat.get_or_insert(*scene_viewmat);
    let center = *props.center.get_or_insert(scene_center);
    let mat_view = warp_view_matrix(&viewmat, props.offset_angle);
    let cv3 = mat4_point(&mat_view, center);
    let center_view = [cv3[0], cv3[1]];
    let (mut min, mut max) = match (props.min, props.max) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            let mm = transverts_minmax_x(verts, &mat_view, center_view);
            props.min = Some(mm.0);
            props.max = Some(mm.1);
            mm
        }
    };
    if min > max {
        std::mem::swap(&mut min, &mut max);
    }
    min != max && warp_transverts(verts, &mat_view, center_view, props.warp_angle, min, max)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_angle_flattens_x_inside_range() {
        let mut v = [[0.5, 2.0, 0.0], [-0.5, 1.0, 0.0]];
        assert!(warp_transverts(&mut v, &IDENTITY, [0.0, 0.0], 0.0, -1.0, 1.0));
        assert!((v[0][1] - 2.0).abs() < 1e-6 && v[0][0].abs() < 1e-6);
    }
    #[test]
    fn quarter_turn_maps_edge() {
        let mut v = [[1.0, 1.0, 0.0]];
        warp_transverts(&mut v, &IDENTITY, [0.0, 0.0], std::f32::consts::FRAC_PI_2, -1.0, 1.0);
        let e = std::f32::consts::FRAC_1_SQRT_2;
        assert!((v[0][0] + e).abs() < 1e-6 && (v[0][1] - e).abs() < 1e-6);
    }
    #[test]
    fn minmax_and_exec_store_props() {
        let mut v = [[-2.0, 1.0, 0.0], [3.0, 1.0, 0.0]];
        assert_eq!(transverts_minmax_x(&v, &IDENTITY, [0.0, 0.0]), (-2.0, 3.0));
        let mut p = WarpProps { warp_angle: 0.0, ..Default::default() };
        assert!(warp_verts_exec(&mut v, &IDENTITY, [0.0; 3], &mut p));
        assert_eq!((p.min, p.max), (Some(-2.0), Some(3.0)));
    }
}

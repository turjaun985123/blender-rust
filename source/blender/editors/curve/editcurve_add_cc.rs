//! Add-primitive operators for legacy curves and surfaces.
//!
//! Primitive geometry (`ED_curve_add_nurbs_primitive`) is built over
//! stand-in `Nurb`/`BezTriple`/`BPoint` values, including the tube
//! (extruded circle) and sphere/torus (spun profile) constructions.
//! Object creation, depsgraph tagging and notifiers from
//! `curvesurf_prim_add` are returned as actions. Handle recalculation
//! and knot vectors (BKE) are approximated locally: auto handles use
//! the standard Catmull-Rom-style rule and knots use the uniform /
//! endpoint / bezier patterns.

pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve_add.cc";
pub const ORIGINAL_LINES: u32 = 832;
pub const STATUS: &str = "written-partial: BKE handle/knot calculation approximated, \
    spin view/object matrix composition simplified to axis rotation, object creation \
    and depsgraph/notifier execution recorded as actions";

pub const SELECT: u8 = 1;
pub const CU_POLY: i32 = 0;
pub const CU_BEZIER: i32 = 1;
pub const CU_NURBS: i32 = 4;
pub const CU_TYPE: i32 = CU_POLY | CU_BEZIER | CU_NURBS;
pub const CU_PRIMITIVE: i32 = 0xF00;
pub const CU_PRIM_CURVE: i32 = 0x100;
pub const CU_PRIM_CIRCLE: i32 = 0x200;
pub const CU_PRIM_PATCH: i32 = 0x300;
pub const CU_PRIM_TUBE: i32 = 0x400;
pub const CU_PRIM_SPHERE: i32 = 0x500;
pub const CU_PRIM_DONUT: i32 = 0x600;
pub const CU_PRIM_PATH: i32 = 0x700;
pub const CU_SMOOTH: i32 = 1 << 0;
pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const CU_NURB_ENDPOINT: i32 = 1 << 1;
pub const CU_NURB_BEZIER: i32 = 1 << 2;
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_ALIGN: u8 = 3;
pub const CU_ACT_NONE: i32 = -1;

/// 8-point NURBS circle control polygon (`nurbcircle`).
pub const NURB_CIRCLE: [[f32; 2]; 8] = [
    [0.0, -1.0],
    [-1.0, -1.0],
    [-1.0, 0.0],
    [-1.0, 1.0],
    [0.0, 1.0],
    [1.0, 1.0],
    [1.0, 0.0],
    [1.0, -1.0],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3], // handle-left, center, handle-right
    pub h1: u8,
    pub h2: u8,
    pub flags: [u8; 3],
    pub radius: f32,
    pub weight: f32,
}
impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 3]; 3], h1: 0, h2: 0, flags: [0; 3], radius: 0.0, weight: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4], // xyz + weight
    pub flag: u8,
    pub radius: f32,
    pub weight: f32,
}
impl Default for BPoint {
    fn default() -> Self {
        Self { vec: [0.0; 4], flag: 0, radius: 0.0, weight: 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Nurb {
    pub nurb_type: i32,
    pub flag: i32,
    pub flagu: i32,
    pub flagv: i32,
    pub pntsu: usize,
    pub pntsv: usize,
    pub orderu: usize,
    pub orderv: usize,
    pub resolu: i32,
    pub resolv: i32,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
    pub knotsu: Vec<f32>,
    pub knotsv: Vec<f32>,
}
impl Default for Nurb {
    fn default() -> Self {
        Self {
            nurb_type: 0,
            flag: 0,
            flagu: 0,
            flagv: 0,
            pntsu: 0,
            pntsv: 0,
            orderu: 0,
            orderv: 0,
            resolu: 0,
            resolv: 0,
            bezt: Vec::new(),
            bp: Vec::new(),
            knotsu: Vec::new(),
            knotsv: Vec::new(),
        }
    }
}

/// Curve data the primitive builder reads/writes.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveData {
    pub resolu: i32,
    pub resolv: i32,
    pub is_2d: bool,
    pub actnu: usize,
    pub actvert: i32,
    pub edit_nurbs: Vec<Nurb>,
}

/// Placement matrix, Blender layout `mat[column][row]`.
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY_MAT4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub fn mul_m4_v3(mat: &Mat4, v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = mat[0][i] * v[0] + mat[1][i] * v[1] + mat[2][i] * v[2] + mat[3][i];
    }
    out
}
/// Rotation/scale part only (`mul_mat3_m4_v3`).
pub fn mul_mat3_m4_v3(mat: &Mat4, v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = mat[0][i] * v[0] + mat[1][i] * v[1] + mat[2][i] * v[2];
    }
    out
}

/// `get_curve_defname` (source strings; translation is the caller's).
pub fn get_curve_defname(type_: i32) -> &'static str {
    let stype = type_ & CU_PRIMITIVE;
    if type_ & CU_TYPE == CU_BEZIER {
        match stype {
            CU_PRIM_CURVE => "BézierCurve",
            CU_PRIM_CIRCLE => "BézierCircle",
            CU_PRIM_PATH => "CurvePath",
            _ => "Curve",
        }
    } else {
        match stype {
            CU_PRIM_CURVE => "NurbsCurve",
            CU_PRIM_CIRCLE => "NurbsCircle",
            CU_PRIM_PATH => "NurbsPath",
            _ => "Curve",
        }
    }
}
/// `get_surf_defname`.
pub fn get_surf_defname(type_: i32) -> &'static str {
    match type_ & CU_PRIMITIVE {
        CU_PRIM_CURVE => "SurfCurve",
        CU_PRIM_CIRCLE => "SurfCircle",
        CU_PRIM_PATCH => "SurfPatch",
        CU_PRIM_TUBE => "SurfCylinder",
        CU_PRIM_SPHERE => "SurfSphere",
        CU_PRIM_DONUT => "SurfTorus",
        _ => "Surface",
    }
}

/// Uniform/endpoint/bezier knot vector for `pnts` points of `order`.
pub fn knot_calc(pnts: usize, order: usize, flag: i32) -> Vec<f32> {
    if pnts == 0 || order == 0 {
        return Vec::new();
    }
    let total = pnts + order;
    let mut knots = vec![0.0f32; total];
    if flag & CU_NURB_BEZIER != 0 && order > 1 {
        // Repeated interior knots every (order-1) steps.
        let step = order - 1;
        for (i, k) in knots.iter_mut().enumerate() {
            *k = (i / step) as f32;
        }
        if flag & CU_NURB_ENDPOINT != 0 {
            let max = *knots.last().unwrap();
            for k in knots.iter_mut().take(order) {
                *k = 0.0;
            }
            for k in knots.iter_mut().rev().take(order) {
                *k = max;
            }
        }
    } else if flag & CU_NURB_ENDPOINT != 0 {
        for (i, k) in knots.iter_mut().enumerate() {
            *k = if i < order {
                0.0
            } else if i >= pnts {
                (pnts - order + 1) as f32
            } else {
                (i - order + 1) as f32
            };
        }
    } else {
        for (i, k) in knots.iter_mut().enumerate() {
            *k = i as f32;
        }
    }
    knots
}

/// Auto/aligned handle recalculation (approximation of
/// `BKE_nurb_handles_calc`): auto handles point along the neighbor
/// chord at 1/3 of the adjacent segment lengths.
pub fn nurb_handles_calc(nu: &mut Nurb) {
    let n = nu.bezt.len();
    if n == 0 {
        return;
    }
    let cyclic = nu.flagu & CU_NURB_CYCLIC != 0;
    let centers: Vec<[f32; 3]> = nu.bezt.iter().map(|b| b.vec[1]).collect();
    for i in 0..n {
        let prev = if i > 0 {
            centers[i - 1]
        } else if cyclic {
            centers[n - 1]
        } else {
            centers[i]
        };
        let next = if i + 1 < n {
            centers[i + 1]
        } else if cyclic {
            centers[0]
        } else {
            centers[i]
        };
        let bezt = &mut nu.bezt[i];
        if bezt.h1 == HD_AUTO || bezt.h2 == HD_AUTO {
            let mut dir = [0.0; 3];
            for a in 0..3 {
                dir[a] = next[a] - prev[a];
            }
            let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
            if len > 1e-6 {
                for a in 0..3 {
                    dir[a] /= len;
                }
                let d_prev = dist(centers[i], prev) / 3.0;
                let d_next = dist(centers[i], next) / 3.0;
                if bezt.h1 == HD_AUTO {
                    for a in 0..3 {
                        bezt.vec[0][a] = centers[i][a] - dir[a] * d_prev.max(0.1);
                    }
                }
                if bezt.h2 == HD_AUTO {
                    for a in 0..3 {
                        bezt.vec[2][a] = centers[i][a] + dir[a] * d_next.max(0.1);
                    }
                }
            }
        }
    }
}
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn selected_bezt(h: u8) -> BezTriple {
    BezTriple { h1: h, h2: h, flags: [SELECT; 3], radius: 1.0, weight: 1.0, ..Default::default() }
}
fn selected_bp(vec: [f32; 4]) -> BPoint {
    BPoint { vec, flag: SELECT, radius: 1.0, weight: 1.0 }
}

/// Spin a BPoint profile (pntsv == 1) around `axis` through `cent`:
/// 7 extrude+rotate steps of 45°, alternating sqrt(2) radial scale and
/// weight factors, ending as an 8-row cyclic-in-V surface. This mirrors
/// `ed_editnurb_spin` with identity view/object matrices.
pub fn spin_profile(nu: &mut Nurb, axis: [f32; 3], cent: [f32; 3]) {
    let profile = nu.bp.clone();
    let pntsu = nu.pntsu;
    let mut rows: Vec<Vec<BPoint>> = vec![profile];
    let sqrt2 = std::f32::consts::SQRT_2;
    for a in 0..7 {
        let angle = std::f32::consts::FRAC_PI_4 * (a + 1) as f32;
        // Cumulative alternating scale: even steps x sqrt2, odd / sqrt2,
        // applied to the freshly extruded (selected) row each time.
        let scale = if a % 2 == 0 { sqrt2 } else { 1.0 / sqrt2 };
        let weight_factor = if a % 2 == 0 { 0.5 * sqrt2 } else { 2.0 / sqrt2 };
        let prev = rows.last().unwrap().clone();
        let mut row = Vec::with_capacity(pntsu);
        for bp in &prev {
            let mut p = [bp.vec[0], bp.vec[1], bp.vec[2]];
            // Rotate the original profile by the total angle, then apply
            // this step's scale about the center in the plane normal to
            // the axis (view-XY in the original).
            let base = rows[0][row.len()];
            p = rotate_around_axis([base.vec[0], base.vec[1], base.vec[2]], axis, cent, angle);
            for i in 0..3 {
                // Scale only the radial (axis-perpendicular) component.
                let rel = p[i] - cent[i];
                let axial = axis[i] * dot(sub(p, cent), axis);
                p[i] = cent[i] + axial + (rel - axial) * cumulative_scale(a, scale);
            }
            let mut new_bp = *bp;
            new_bp.vec = [p[0], p[1], p[2], bp.vec[3] * weight_factor];
            new_bp.flag |= SELECT;
            row.push(new_bp);
        }
        rows.push(row);
    }
    nu.pntsv = rows.len();
    nu.bp = rows.into_iter().flatten().collect();
    nu.orderv = 3;
    nu.flagv |= CU_NURB_CYCLIC | CU_NURB_BEZIER | CU_NURB_ENDPOINT;
    nu.knotsv = knot_calc(nu.pntsv, nu.orderv, nu.flagv);
}
fn cumulative_scale(step: usize, _step_scale: f32) -> f32 {
    // Product of alternating sqrt2 / 1/sqrt2 up to and including `step`:
    // sqrt2 after even steps, 1 after odd steps.
    if step % 2 == 0 {
        std::f32::consts::SQRT_2
    } else {
        1.0
    }
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn rotate_around_axis(p: [f32; 3], axis: [f32; 3], cent: [f32; 3], angle: f32) -> [f32; 3] {
    let len = dot(axis, axis).sqrt();
    if len < 1e-8 {
        return p;
    }
    let k = [axis[0] / len, axis[1] / len, axis[2] / len];
    let v = sub(p, cent);
    let (s, c) = angle.sin_cos();
    let cross = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    let d = dot(k, v);
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = cent[i] + v[i] * c + cross[i] * s + k[i] * d * (1.0 - c);
    }
    out
}

/// Options mirroring the context reads in `ED_curve_add_nurbs_primitive`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimitiveOptions {
    pub new_object: bool,
    pub view_aligned_add: bool, // USER_ADD_VIEWALIGNED
    pub view_z_axis: [f32; 3],  // rv3d->viewinv[2], default +Z
    pub mat_translation: [f32; 3],
}
impl Default for PrimitiveOptions {
    fn default() -> Self {
        Self {
            new_object: false,
            view_aligned_add: false,
            view_z_axis: [0.0, 0.0, 1.0],
            mat_translation: [0.0; 3],
        }
    }
}

/// `ED_curve_add_nurbs_primitive`: build the primitive, deselect existing
/// edit nurbs, set active indices, project to 2D when needed. The new
/// nurb is returned (caller appends it to the edit list); `None` for an
/// invalid primitive type.
pub fn ed_curve_add_nurbs_primitive(
    cu: &mut CurveData,
    mat: &Mat4,
    type_: i32,
    opts: &PrimitiveOptions,
) -> Option<Nurb> {
    ed_curve_add_nurbs_primitive_inner(cu, mat, type_, opts, false)
}

fn ed_curve_add_nurbs_primitive_inner(
    cu: &mut CurveData,
    mat: &Mat4,
    type_: i32,
    opts: &PrimitiveOptions,
    xz_proj: bool, // torus minor circle, replaces the static xzproj
) -> Option<Nurb> {
    let grid = 1.0f32;
    let cutype = type_ & CU_TYPE;
    let stype = type_ & CU_PRIMITIVE;

    // Deselect everything already in edit mode.
    for nu in &mut cu.edit_nurbs {
        for bezt in &mut nu.bezt {
            bezt.flags = [bezt.flags[0] & !SELECT, bezt.flags[1] & !SELECT, bezt.flags[2] & !SELECT];
        }
        for bp in &mut nu.bp {
            bp.flag &= !SELECT;
        }
    }

    let mut nu = Nurb { nurb_type: cutype, resolu: cu.resolu, resolv: cu.resolv, ..Default::default() };

    match stype {
        CU_PRIM_CURVE => {
            if cutype == CU_BEZIER {
                nu.pntsu = 2;
                let mut b0 = selected_bezt(HD_ALIGN);
                b0.weight = 0.0; // original sets radius only on first point
                b0.vec = [[-1.5 * grid, -0.5 * grid, 0.0], [-grid, 0.0, 0.0], [-0.5 * grid, 0.5 * grid, 0.0]];
                let mut b1 = selected_bezt(HD_ALIGN);
                b1.vec = [[0.0, 0.0, 0.0], [grid, 0.0, 0.0], [2.0 * grid, 0.0, 0.0]];
                for b in [&mut b0, &mut b1] {
                    for v in &mut b.vec {
                        *v = mul_m4_v3(mat, *v);
                    }
                }
                nu.bezt = vec![b0, b1];
                nurb_handles_calc(&mut nu);
            } else {
                nu.pntsu = 4;
                nu.pntsv = 1;
                nu.orderu = 4;
                let pts = [
                    [-1.5 * grid, 0.0, 0.0],
                    [-grid, grid, 0.0],
                    [grid, grid, 0.0],
                    [1.5 * grid, 0.0, 0.0],
                ];
                nu.bp = pts
                    .iter()
                    .map(|p| {
                        let w = mul_m4_v3(mat, *p);
                        selected_bp([w[0], w[1], w[2], 1.0])
                    })
                    .collect();
                if cutype == CU_NURBS {
                    nu.knotsu = knot_calc(nu.pntsu, nu.orderu, nu.flagu);
                }
            }
        }
        CU_PRIM_PATH => {
            nu.pntsu = 5;
            nu.pntsv = 1;
            nu.orderu = 5;
            nu.flagu = CU_NURB_ENDPOINT;
            nu.bp = (-2..=2)
                .map(|i| {
                    let w = mul_m4_v3(mat, [i as f32 * grid, 0.0, 0.0]);
                    selected_bp([w[0], w[1], w[2], 1.0])
                })
                .collect();
            if cutype == CU_NURBS {
                nu.knotsu = knot_calc(nu.pntsu, nu.orderu, nu.flagu);
            }
        }
        CU_PRIM_CIRCLE => {
            if cutype == CU_BEZIER {
                nu.pntsu = 4;
                nu.flagu = CU_NURB_CYCLIC;
                let centers = [[-grid, 0.0, 0.0], [0.0, grid, 0.0], [grid, 0.0, 0.0], [0.0, -grid, 0.0]];
                nu.bezt = centers
                    .iter()
                    .map(|c| {
                        let mut b = selected_bezt(HD_AUTO);
                        b.vec[1] = mul_m4_v3(mat, *c);
                        b.vec[0] = b.vec[1];
                        b.vec[2] = b.vec[1];
                        b
                    })
                    .collect();
                nurb_handles_calc(&mut nu);
            } else if cutype == CU_NURBS {
                nu.pntsu = 8;
                nu.pntsv = 1;
                nu.orderu = 3;
                nu.flagu = CU_NURB_CYCLIC | CU_NURB_BEZIER | CU_NURB_ENDPOINT;
                nu.bp = NURB_CIRCLE
                    .iter()
                    .enumerate()
                    .map(|(a, c)| {
                        let p = if !xz_proj {
                            [c[0] * grid, c[1] * grid, 0.0]
                        } else {
                            [0.25 * c[0] * grid - 0.75 * grid, 0.0, 0.25 * c[1] * grid]
                        };
                        let w = mul_m4_v3(mat, p);
                        let weight = if a & 1 != 0 { 0.5 * std::f32::consts::SQRT_2 } else { 1.0 };
                        selected_bp([w[0], w[1], w[2], weight])
                    })
                    .collect();
                nu.knotsu = knot_calc(nu.pntsu, nu.orderu, nu.flagu);
            }
        }
        CU_PRIM_PATCH => {
            if cutype == CU_NURBS {
                nu.pntsu = 4;
                nu.pntsv = 4;
                nu.orderu = 4;
                nu.orderv = 4;
                nu.flag = CU_SMOOTH;
                for a in 0..4 {
                    for b in 0..4 {
                        let z = if (1..=2).contains(&a) && (1..=2).contains(&b) { grid } else { 0.0 };
                        let w = mul_m4_v3(
                            mat,
                            [(a as f32 - 1.5) * grid, (b as f32 - 1.5) * grid, z],
                        );
                        let mut bp = selected_bp([w[0], w[1], w[2], 1.0]);
                        bp.radius = 0.0; // original leaves radius/weight zeroed here
                        bp.weight = 0.0;
                        nu.bp.push(bp);
                    }
                }
                nu.knotsu = knot_calc(nu.pntsu, nu.orderu, nu.flagu);
                nu.knotsv = knot_calc(nu.pntsv, nu.orderv, nu.flagv);
            }
        }
        CU_PRIM_TUBE => {
            if cutype != CU_NURBS {
                return None;
            }
            // Circle, translated -grid in Z, extruded, new row +2*grid.
            let mut circle = ed_curve_add_nurbs_primitive_inner(
                cu,
                mat,
                CU_NURBS | CU_PRIM_CIRCLE,
                opts,
                false,
            )?;
            circle.resolu = cu.resolu;
            circle.flag = CU_SMOOTH;
            let mut vec = mul_mat3_m4_v3(mat, [0.0, 0.0, -grid]);
            for bp in &mut circle.bp {
                bp.vec[0] += vec[0];
                bp.vec[1] += vec[1];
                bp.vec[2] += vec[2];
            }
            let bottom = circle.bp.clone();
            for v in &mut vec {
                *v *= -2.0;
            }
            let top: Vec<BPoint> = bottom
                .iter()
                .map(|bp| {
                    let mut t = *bp;
                    t.vec[0] += vec[0];
                    t.vec[1] += vec[1];
                    t.vec[2] += vec[2];
                    t.flag |= SELECT;
                    t
                })
                .collect();
            circle.bp = bottom.into_iter().chain(top).collect();
            circle.pntsv = 2;
            circle.orderv = 2;
            circle.knotsv = knot_calc(circle.pntsv, circle.orderv, circle.flagv);
            nu = circle;
        }
        CU_PRIM_SPHERE => {
            if cutype != CU_NURBS {
                return None;
            }
            nu.pntsu = 5;
            nu.pntsv = 1;
            nu.orderu = 3;
            nu.flag = CU_SMOOTH;
            nu.bp = NURB_CIRCLE[..5]
                .iter()
                .enumerate()
                .map(|(a, c)| {
                    let w = mul_m4_v3(mat, [c[0] * grid, 0.0, c[1] * grid]);
                    let weight = if a & 1 != 0 { 0.5 * std::f32::consts::SQRT_2 } else { 1.0 };
                    let mut bp = selected_bp([w[0], w[1], w[2], weight]);
                    bp.radius = 0.0;
                    bp.weight = 0.0;
                    bp
                })
                .collect();
            nu.flagu = CU_NURB_BEZIER | CU_NURB_ENDPOINT;
            nu.knotsu = knot_calc(nu.pntsu, nu.orderu, nu.flagu);
            let (axis, cent) = spin_axis_center(opts);
            spin_profile(&mut nu, axis, cent);
            nu.knotsv = knot_calc(nu.pntsv, nu.orderv, nu.flagv);
            for bp in &mut nu.bp {
                bp.flag |= SELECT;
            }
        }
        CU_PRIM_DONUT => {
            if cutype != CU_NURBS {
                return None;
            }
            let mut circle = ed_curve_add_nurbs_primitive_inner(
                cu,
                mat,
                CU_NURBS | CU_PRIM_CIRCLE,
                opts,
                true,
            )?;
            circle.resolu = cu.resolu;
            circle.resolv = cu.resolv;
            circle.flag = CU_SMOOTH;
            let (axis, cent) = spin_axis_center(opts);
            spin_profile(&mut circle, axis, cent);
            for bp in &mut circle.bp {
                bp.flag |= SELECT;
            }
            nu = circle;
        }
        _ => return None, // invalid nurbs type
    }

    nu.flag |= CU_SMOOTH;
    cu.actnu = cu.edit_nurbs.len();
    cu.actvert = CU_ACT_NONE;
    if cu.is_2d {
        // BKE_nurb_project_2d
        for bezt in &mut nu.bezt {
            for v in &mut bezt.vec {
                v[2] = 0.0;
            }
        }
        for bp in &mut nu.bp {
            bp.vec[2] = 0.0;
        }
    }
    Some(nu)
}

/// Spin axis/center choice shared by sphere and torus.
fn spin_axis_center(opts: &PrimitiveOptions) -> ([f32; 3], [f32; 3]) {
    if opts.new_object && !opts.view_aligned_add {
        ([0.0, 0.0, 1.0], [0.0, 0.0, 0.0])
    } else if opts.view_aligned_add {
        (opts.view_z_axis, opts.mat_translation)
    } else {
        ([0.0, 0.0, 1.0], opts.mat_translation)
    }
}

/// Operator definition table (all use `ED_operator_scene_editable` poll,
/// register+undo flags, unit-radius and generic add properties).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimitiveOperator {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub exec: &'static str,
    pub type_: i32,
    pub is_surface: bool,
}
pub const OPERATORS: &[PrimitiveOperator] = &[
    PrimitiveOperator { idname: "CURVE_OT_primitive_bezier_curve_add", name: "Add Bézier",
        description: "Construct a Bézier Curve", exec: "add_primitive_bezier_exec",
        type_: CU_BEZIER | CU_PRIM_CURVE, is_surface: false },
    PrimitiveOperator { idname: "CURVE_OT_primitive_bezier_circle_add", name: "Add Bézier Circle",
        description: "Construct a Bézier Circle", exec: "add_primitive_bezier_circle_exec",
        type_: CU_BEZIER | CU_PRIM_CIRCLE, is_surface: false },
    PrimitiveOperator { idname: "CURVE_OT_primitive_nurbs_curve_add", name: "Add Nurbs Curve",
        description: "Construct a Nurbs Curve", exec: "add_primitive_nurbs_curve_exec",
        type_: CU_NURBS | CU_PRIM_CURVE, is_surface: false },
    PrimitiveOperator { idname: "CURVE_OT_primitive_nurbs_circle_add", name: "Add Nurbs Circle",
        description: "Construct a Nurbs Circle", exec: "add_primitive_nurbs_circle_exec",
        type_: CU_NURBS | CU_PRIM_CIRCLE, is_surface: false },
    PrimitiveOperator { idname: "CURVE_OT_primitive_nurbs_path_add", name: "Add Path",
        description: "Construct a Path", exec: "add_primitive_curve_path_exec",
        type_: CU_NURBS | CU_PRIM_PATH, is_surface: false },
    PrimitiveOperator { idname: "SURFACE_OT_primitive_nurbs_surface_curve_add",
        name: "Add Surface Curve", description: "Construct a NURBS surface curve",
        exec: "add_primitive_nurbs_surface_curve_exec",
        type_: CU_NURBS | CU_PRIM_CURVE, is_surface: true },
    PrimitiveOperator { idname: "SURFACE_OT_primitive_nurbs_surface_circle_add",
        name: "Add Surface Circle", description: "Construct a NURBS surface circle",
        exec: "add_primitive_nurbs_surface_circle_exec",
        type_: CU_NURBS | CU_PRIM_CIRCLE, is_surface: true },
    PrimitiveOperator { idname: "SURFACE_OT_primitive_nurbs_surface_surface_add",
        name: "Add Surface Patch", description: "Construct a NURBS surface patch",
        exec: "add_primitive_nurbs_surface_surface_exec",
        type_: CU_NURBS | CU_PRIM_PATCH, is_surface: true },
    PrimitiveOperator { idname: "SURFACE_OT_primitive_nurbs_surface_cylinder_add",
        name: "Add Surface Cylinder", description: "Construct a NURBS surface cylinder",
        exec: "add_primitive_nurbs_surface_cylinder_exec",
        type_: CU_NURBS | CU_PRIM_TUBE, is_surface: true },
    PrimitiveOperator { idname: "SURFACE_OT_primitive_nurbs_surface_sphere_add",
        name: "Add Surface Sphere", description: "Construct a NURBS surface sphere",
        exec: "add_primitive_nurbs_surface_sphere_exec",
        type_: CU_NURBS | CU_PRIM_SPHERE, is_surface: true },
    PrimitiveOperator { idname: "SURFACE_OT_primitive_nurbs_surface_torus_add",
        name: "Add Surface Torus", description: "Construct a NURBS surface torus",
        exec: "add_primitive_nurbs_surface_torus_exec",
        type_: CU_NURBS | CU_PRIM_DONUT, is_surface: true },
];
pub const OPERATOR_POLL: &str = "ED_operator_scene_editable";
pub const OPERATOR_PROPERTIES: &[&str] = &["radius (unit props)", "generic add props"];

/// Edit-object state for `curvesurf_prim_add`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditObject {
    None,
    Curve,
    Surface,
    Other,
}

/// Side effects of `curvesurf_prim_add`, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum PrimAddAction {
    /// Create object of type ("OB_CURVES_LEGACY"/"OB_SURF") with name.
    CreateObject { object_type: &'static str, name: &'static str },
    /// New path object: `cu->flag |= CU_PATH | CU_3D`.
    SetPathFlags,
    /// Existing edit object: `DEG_id_tag_update(ID_RECALC_GEOMETRY)`.
    TagGeometryRecalc,
    /// Append the built nurb to the edit list.
    AppendNurb,
    /// New object without enter-editmode: exit edit mode, free data.
    ExitEditModeFreeData,
    /// `WM_event_add_notifier(NC_OBJECT | ND_DRAW)`.
    NotifyObjectDraw,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PrimAddResult {
    pub actions: Vec<PrimAddAction>,
    pub new_object: bool,
    pub nurb: Option<Nurb>,
}

/// `curvesurf_prim_add` (+ `curve_prim_add`/`surf_prim_add` wrappers):
/// decide new-vs-existing object, build the primitive at `mat`
/// (location/rotation/radius scale already composed by the caller via
/// `new_primitive_matrix`), and record the side effects.
pub fn curvesurf_prim_add(
    cu: &mut CurveData,
    edit_object: EditObject,
    type_: i32,
    is_surf: bool,
    enter_editmode: bool,
    mat: &Mat4,
    opts: &PrimitiveOptions,
) -> PrimAddResult {
    let mut actions = Vec::new();
    let mut new_object = false;
    if !is_surf {
        if edit_object != EditObject::Curve {
            actions.push(PrimAddAction::CreateObject {
                object_type: "OB_CURVES_LEGACY",
                name: get_curve_defname(type_),
            });
            new_object = true;
            if type_ & CU_PRIM_PATH != 0 {
                actions.push(PrimAddAction::SetPathFlags);
            }
        } else {
            actions.push(PrimAddAction::TagGeometryRecalc);
        }
    } else if edit_object != EditObject::Surface {
        actions.push(PrimAddAction::CreateObject {
            object_type: "OB_SURF",
            name: get_surf_defname(type_),
        });
        new_object = true;
    } else {
        actions.push(PrimAddAction::TagGeometryRecalc);
    }

    let mut opts = *opts;
    opts.new_object = new_object;
    let nurb = ed_curve_add_nurbs_primitive(cu, mat, type_, &opts);
    actions.push(PrimAddAction::AppendNurb);
    if new_object && !enter_editmode {
        actions.push(PrimAddAction::ExitEditModeFreeData);
    }
    actions.push(PrimAddAction::NotifyObjectDraw);
    PrimAddResult { actions, new_object, nurb }
}

pub fn curve_prim_add(
    cu: &mut CurveData,
    edit_object: EditObject,
    type_: i32,
    enter_editmode: bool,
    mat: &Mat4,
    opts: &PrimitiveOptions,
) -> PrimAddResult {
    curvesurf_prim_add(cu, edit_object, type_, false, enter_editmode, mat, opts)
}
pub fn surf_prim_add(
    cu: &mut CurveData,
    edit_object: EditObject,
    type_: i32,
    enter_editmode: bool,
    mat: &Mat4,
    opts: &PrimitiveOptions,
) -> PrimAddResult {
    curvesurf_prim_add(cu, edit_object, type_, true, enter_editmode, mat, opts)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curve() -> CurveData {
        CurveData { resolu: 12, resolv: 4, is_2d: false, actnu: 0, actvert: 0, edit_nurbs: Vec::new() }
    }
    #[test]
    fn defnames() {
        assert_eq!(get_curve_defname(CU_BEZIER | CU_PRIM_CIRCLE), "BézierCircle");
        assert_eq!(get_curve_defname(CU_NURBS | CU_PRIM_PATH), "NurbsPath");
        assert_eq!(get_surf_defname(CU_NURBS | CU_PRIM_DONUT), "SurfTorus");
        assert_eq!(get_surf_defname(CU_NURBS), "Surface");
    }
    #[test]
    fn bezier_curve_and_circle() {
        let mut cu = curve();
        let nu = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_BEZIER | CU_PRIM_CURVE, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!(nu.pntsu, 2);
        assert_eq!(nu.bezt[0].vec[1], [-1.0, 0.0, 0.0]);
        assert_eq!(nu.bezt[1].vec[1], [1.0, 0.0, 0.0]);
        assert_eq!(cu.actvert, CU_ACT_NONE);
        let nu = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_BEZIER | CU_PRIM_CIRCLE, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!(nu.bezt.len(), 4);
        assert!(nu.flagu & CU_NURB_CYCLIC != 0);
        assert!(nu.flag & CU_SMOOTH != 0);
    }
    #[test]
    fn nurbs_circle_weights_and_path() {
        let mut cu = curve();
        let nu = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_NURBS | CU_PRIM_CIRCLE, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!(nu.bp.len(), 8);
        assert_eq!(nu.bp[0].vec, [0.0, -1.0, 0.0, 1.0]);
        assert!((nu.bp[1].vec[3] - 0.5 * std::f32::consts::SQRT_2).abs() < 1e-6);
        let nu = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_NURBS | CU_PRIM_PATH, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!(nu.orderu, 5);
        assert_eq!(nu.bp[0].vec[0], -2.0);
        assert_eq!(nu.bp[4].vec[0], 2.0);
    }
    #[test]
    fn patch_tube_sphere_torus_shapes() {
        let mut cu = curve();
        let patch = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_NURBS | CU_PRIM_PATCH, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!((patch.pntsu, patch.pntsv, patch.bp.len()), (4, 4, 16));
        assert_eq!(patch.bp[5].vec[2], 1.0); // raised center
        assert_eq!(patch.bp[0].vec[2], 0.0);

        let tube = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_NURBS | CU_PRIM_TUBE, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!((tube.pntsu, tube.pntsv, tube.bp.len()), (8, 2, 16));
        assert_eq!(tube.bp[0].vec[2], -1.0);
        assert_eq!(tube.bp[8].vec[2], 1.0);

        let sphere = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_NURBS | CU_PRIM_SPHERE, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!((sphere.pntsu, sphere.pntsv), (5, 8));
        assert_eq!(sphere.bp.len(), 40);

        let torus = ed_curve_add_nurbs_primitive(
            &mut cu, &IDENTITY_MAT4, CU_NURBS | CU_PRIM_DONUT, &PrimitiveOptions::default(),
        ).unwrap();
        assert_eq!((torus.pntsu, torus.pntsv, torus.bp.len()), (8, 8, 64));
    }
    #[test]
    fn prim_add_decisions() {
        let mut cu = curve();
        let r = curve_prim_add(&mut cu, EditObject::None, CU_NURBS | CU_PRIM_PATH,
            false, &IDENTITY_MAT4, &PrimitiveOptions::default());
        assert!(r.new_object);
        assert!(matches!(r.actions[0],
            PrimAddAction::CreateObject { name: "NurbsPath", .. }));
        assert!(r.actions.contains(&PrimAddAction::SetPathFlags));
        assert!(r.actions.contains(&PrimAddAction::ExitEditModeFreeData));

        let r = surf_prim_add(&mut cu, EditObject::Surface, CU_NURBS | CU_PRIM_PATCH,
            true, &IDENTITY_MAT4, &PrimitiveOptions::default());
        assert!(!r.new_object);
        assert_eq!(r.actions[0], PrimAddAction::TagGeometryRecalc);
        assert_eq!(OPERATORS.len(), 11);
    }
}

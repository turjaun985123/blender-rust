//! Lattice deformation of coordinates: build the deform-space offset
//! table once, then evaluate points with tensor-product key weights.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lattice_deform.cc";
pub const ORIGINAL_LINES: u32 = 498;
pub const STATUS: &str = "written-partial: Object/BMesh/CustomData plumbing replaced by explicit matrices, deform-vert slices and vertex slices; deform kernel, axis clamping and vgroup weighting implemented (SSE path is scalar-equivalent)";

pub const KEY_LINEAR: i8 = 0;
pub const KEY_CARDINAL: i8 = 1;
pub const KEY_BSPLINE: i8 = 2;
pub const KEY_CATMULL_ROM: i8 = 3;
pub const MOD_LATTICE_INVERT_VGROUP: i16 = 1 << 0;

pub type Mat4 = [[f32; 4]; 4];

pub fn identity4() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

pub fn mul4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

/// General 4x4 inverse (adjugate); returns identity for singular input.
pub fn invert4(m: &Mat4) -> Mat4 {
    // Work in row-major view for the cofactor expansion.
    let a = |r: usize, c: usize| m[c][r];
    let det3 = |m00: f32, m01: f32, m02: f32, m10: f32, m11: f32, m12: f32, m20: f32, m21: f32, m22: f32| {
        m00 * (m11 * m22 - m12 * m21) - m01 * (m10 * m22 - m12 * m20) + m02 * (m10 * m21 - m11 * m20)
    };
    let mut cof = [[0.0f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            let rows: Vec<usize> = (0..4).filter(|&x| x != r).collect();
            let cols: Vec<usize> = (0..4).filter(|&x| x != c).collect();
            let minor = det3(
                a(rows[0], cols[0]), a(rows[0], cols[1]), a(rows[0], cols[2]),
                a(rows[1], cols[0]), a(rows[1], cols[1]), a(rows[1], cols[2]),
                a(rows[2], cols[0]), a(rows[2], cols[1]), a(rows[2], cols[2]),
            );
            cof[r][c] = if (r + c) % 2 == 0 { minor } else { -minor };
        }
    }
    let det: f32 = (0..4).map(|c| a(0, c) * cof[0][c]).sum();
    if det == 0.0 {
        return identity4();
    }
    let mut out = [[0.0; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            out[c][r] = cof[c][r] / det;
        }
    }
    out
}

fn mul_v3_m4v3(mat: &Mat4, co: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = mat[0][row] * co[0] + mat[1][row] * co[1] + mat[2][row] * co[2] + mat[3][row];
    }
    out
}

fn mul_mat3_m4_v3(mat: &Mat4, co: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = mat[0][row] * co[0] + mat[1][row] * co[1] + mat[2][row] * co[2];
    }
    out
}

/// Position weights for the four neighbouring keys (see key.cc).
pub fn key_curve_position_weights(t: f32, ty: i8) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    match ty {
        KEY_CARDINAL | KEY_CATMULL_ROM => {
            let fc = if ty == KEY_CARDINAL { 0.71 } else { 0.5 };
            [
                -fc * t3 + 2.0 * fc * t2 - fc * t,
                (2.0 - fc) * t3 + (fc - 3.0) * t2 + 1.0,
                (fc - 2.0) * t3 + (3.0 - 2.0 * fc) * t2 + fc * t,
                fc * t3 - fc * t2,
            ]
        }
        KEY_BSPLINE => [
            -0.16666666 * t3 + 0.5 * t2 - 0.5 * t + 0.16666666,
            0.5 * t3 - t2 + 0.66666666,
            -0.5 * t3 + 0.5 * t2 + 0.5 * t + 0.16666666,
            0.16666666 * t3,
        ],
        _ => [0.0, 1.0 - t, t, 0.0],
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformWeight {
    pub def_nr: u32,
    pub weight: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDeformVert {
    pub weights: Vec<DeformWeight>,
}
impl MDeformVert {
    pub fn find_weight(&self, def_nr: i32) -> f32 {
        if def_nr < 0 {
            return 0.0;
        }
        self.weights
            .iter()
            .find(|w| w.def_nr == def_nr as u32)
            .map_or(0.0, |w| w.weight)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lattice {
    pub pntsu: usize,
    pub pntsv: usize,
    pub pntsw: usize,
    pub typeu: i8,
    pub typev: i8,
    pub typew: i8,
    pub fu: f32,
    pub fv: f32,
    pub fw: f32,
    pub du: f32,
    pub dv: f32,
    pub dw: f32,
    pub points: Vec<[f32; 3]>,
    pub dvert: Option<Vec<MDeformVert>>,
    pub vgroup_index: i32,
}

#[derive(Clone, Debug)]
pub struct LatticeDeformData {
    pub latmat: Mat4,
    pub lattice: Lattice,
    /// Per-point offsets from the undeformed grid, in deform space.
    pub latticedata: Vec<[f32; 3]>,
    pub lattice_weights: Option<Vec<f32>>,
}

/// Build deform data. `disp_verts` overrides lattice point positions when
/// present (the display-list path upstream). `target_to_world` is `None`
/// for particle-style evaluation in world space.
pub fn bke_lattice_deform_data_create(
    lattice: Lattice,
    lattice_to_world: &Mat4,
    target_to_world: Option<&Mat4>,
    disp_verts: Option<&[[f32; 3]]>,
) -> LatticeDeformData {
    let (latmat, imat) = match target_to_world {
        None => {
            let latmat = invert4(lattice_to_world);
            let imat = invert4(&latmat);
            (latmat, imat)
        }
        Some(target) => {
            let imat0 = invert4(lattice_to_world);
            let latmat = mul4(&imat0, target);
            let imat = invert4(&latmat);
            (latmat, imat)
        }
    };
    let num_points = lattice.pntsu * lattice.pntsv * lattice.pntsw;
    let lattice_weights = if lattice.vgroup_index >= 0 {
        lattice.dvert.as_ref().map(|dvert| {
            (0..num_points)
                .map(|i| dvert.get(i).map_or(0.0, |dv| dv.find_weight(lattice.vgroup_index)))
                .collect()
        })
    } else {
        None
    };
    let mut latticedata = Vec::with_capacity(num_points);
    let mut index = 0;
    for w in 0..lattice.pntsw {
        let fw = lattice.fw + lattice.dw * w as f32;
        for v in 0..lattice.pntsv {
            let fv = lattice.fv + lattice.dv * v as f32;
            for u in 0..lattice.pntsu {
                let fu = lattice.fu + lattice.du * u as f32;
                let co = match disp_verts {
                    Some(verts) => verts[index],
                    None => lattice.points[index],
                };
                let offset = [co[0] - fu, co[1] - fv, co[2] - fw];
                latticedata.push(mul_mat3_m4_v3(&imat, offset));
                index += 1;
            }
        }
    }
    LatticeDeformData { latmat, lattice, latticedata, lattice_weights }
}

/// Clamp an axis coordinate so `floor` stays meaningful; non-finite and
/// far-outside values collapse onto the boundary cell.
pub fn lattice_deform_axis_clamp(value: f32, points_num: usize) -> f32 {
    if !(value > -2.0) {
        return -2.0;
    }
    if value >= points_num as f32 {
        return points_num as f32;
    }
    value
}

fn axis_weights(value: f32, first: f32, step: f32, points: usize, ty: i8) -> (i32, [f32; 4]) {
    if points > 1 {
        let u = lattice_deform_axis_clamp((value - first) / step, points);
        let ui = u.floor() as i32;
        (ui, key_curve_position_weights(u - ui as f32, ty))
    } else {
        (0, [0.0, 1.0, 0.0, 0.0])
    }
}

pub fn bke_lattice_deform_data_eval_co(data: &LatticeDeformData, co: &mut [f32; 3], weight: f32) {
    let lt = &data.lattice;
    let co_prev = *co;
    let vec = mul_v3_m4v3(&data.latmat, *co);
    let (ui, tu) = axis_weights(vec[0], lt.fu, lt.du, lt.pntsu, lt.typeu);
    let (vi, tv) = axis_weights(vec[1], lt.fv, lt.dv, lt.pntsv, lt.typev);
    let (wi, tw) = axis_weights(vec[2], lt.fw, lt.dw, lt.pntsw, lt.typew);

    let w_stride = (lt.pntsu * lt.pntsv) as i32;
    let idx_w_max = (lt.pntsw as i32 - 1) * w_stride;
    let v_stride = lt.pntsu as i32;
    let idx_v_max = (lt.pntsv as i32 - 1) * v_stride;
    let idx_u_max = lt.pntsu as i32 - 1;

    let mut weight_blend = 0.0f32;
    for ww in wi - 1..=wi + 2 {
        let w = weight * tw[(ww - wi + 1) as usize];
        let idx_w = (ww * w_stride).clamp(0, idx_w_max);
        for vv in vi - 1..=vi + 2 {
            let v = w * tv[(vv - vi + 1) as usize];
            let idx_v = (vv * v_stride).clamp(0, idx_v_max);
            for uu in ui - 1..=ui + 2 {
                let u = v * tu[(uu - ui + 1) as usize];
                let idx_u = uu.clamp(0, idx_u_max);
                let idx = (idx_w + idx_v + idx_u) as usize;
                for axis in 0..3 {
                    co[axis] += data.latticedata[idx][axis] * u;
                }
                if let Some(weights) = &data.lattice_weights {
                    weight_blend += u * weights[idx];
                }
            }
        }
    }
    if data.lattice_weights.is_some() {
        for axis in 0..3 {
            co[axis] = co_prev[axis] + (co[axis] - co_prev[axis]) * weight_blend;
        }
    }
}

fn deform_vert_with_dvert(
    data: &LatticeDeformData,
    co: &mut [f32; 3],
    dvert: Option<&MDeformVert>,
    defgrp_index: i32,
    fac: f32,
    invert_vgroup: bool,
) {
    match dvert {
        Some(dv) => {
            let found = dv.find_weight(defgrp_index);
            let weight = if invert_vgroup { 1.0 - found } else { found };
            if weight > 0.0 {
                bke_lattice_deform_data_eval_co(data, co, weight * fac);
            }
        }
        None => bke_lattice_deform_data_eval_co(data, co, fac),
    }
}

/// Deform a slice of coordinates, optionally weighted per-vertex.
pub fn bke_lattice_deform_coords(
    lattice: Lattice,
    lattice_to_world: &Mat4,
    target_to_world: Option<&Mat4>,
    coords: &mut [[f32; 3]],
    flag: i16,
    dvert: Option<&[MDeformVert]>,
    defgrp_index: i32,
    fac: f32,
) {
    let data = bke_lattice_deform_data_create(lattice, lattice_to_world, target_to_world, None);
    let invert = flag & MOD_LATTICE_INVERT_VGROUP != 0;
    for (i, co) in coords.iter_mut().enumerate() {
        let dv = dvert.and_then(|all| all.get(i));
        // Only use weights when a group was actually resolved.
        let dv = if defgrp_index >= 0 { dv } else { None };
        deform_vert_with_dvert(&data, co, dv, defgrp_index, fac, invert);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_lattice() -> Lattice {
        // 2x2x2 grid spanning [-0.5, 0.5]^3, points on the grid (no offset).
        let mut points = Vec::new();
        for w in 0..2 {
            for v in 0..2 {
                for u in 0..2 {
                    points.push([-0.5 + u as f32, -0.5 + v as f32, -0.5 + w as f32]);
                }
            }
        }
        Lattice {
            pntsu: 2, pntsv: 2, pntsw: 2,
            typeu: KEY_LINEAR, typev: KEY_LINEAR, typew: KEY_LINEAR,
            fu: -0.5, fv: -0.5, fw: -0.5, du: 1.0, dv: 1.0, dw: 1.0,
            points, dvert: None, vgroup_index: -1,
        }
    }

    #[test]
    fn identity_lattice_leaves_points() {
        let data = bke_lattice_deform_data_create(unit_lattice(), &identity4(), Some(&identity4()), None);
        let mut co = [0.25, -0.1, 0.4];
        bke_lattice_deform_data_eval_co(&data, &mut co, 1.0);
        assert_eq!(co, [0.25, -0.1, 0.4]);
    }

    #[test]
    fn shifted_lattice_point_pulls_nearby_vertex() {
        let mut lt = unit_lattice();
        lt.points[7] = [1.5, 0.5, 0.5]; // +X corner moved +1 in X
        let data = bke_lattice_deform_data_create(lt, &identity4(), Some(&identity4()), None);
        let mut co = [0.5, 0.5, 0.5];
        bke_lattice_deform_data_eval_co(&data, &mut co, 1.0);
        assert!((co[0] - 1.5).abs() < 1e-6);
        let mut centre = [0.0, 0.0, 0.0];
        bke_lattice_deform_data_eval_co(&data, &mut centre, 1.0);
        assert!(centre[0] > 0.0 && centre[0] < 0.5);
    }

    #[test]
    fn axis_clamp_handles_non_finite() {
        assert_eq!(lattice_deform_axis_clamp(f32::NAN, 4), -2.0);
        assert_eq!(lattice_deform_axis_clamp(f32::NEG_INFINITY, 4), -2.0);
        assert_eq!(lattice_deform_axis_clamp(1e30, 4), 4.0);
        assert_eq!(lattice_deform_axis_clamp(1.5, 4), 1.5);
    }

    #[test]
    fn vgroup_weight_and_invert() {
        let mut lt = unit_lattice();
        for p in &mut lt.points {
            p[0] += 1.0;
        }
        let dvert = vec![
            MDeformVert { weights: vec![DeformWeight { def_nr: 0, weight: 0.0 }] },
            MDeformVert { weights: vec![DeformWeight { def_nr: 0, weight: 1.0 }] },
        ];
        let mut coords = [[0.0; 3], [0.0; 3]];
        bke_lattice_deform_coords(lt.clone(), &identity4(), Some(&identity4()), &mut coords, 0, Some(&dvert), 0, 1.0);
        assert_eq!(coords[0], [0.0; 3]);
        assert!((coords[1][0] - 1.0).abs() < 1e-6);
        let mut coords = [[0.0; 3], [0.0; 3]];
        bke_lattice_deform_coords(lt, &identity4(), Some(&identity4()), &mut coords, MOD_LATTICE_INVERT_VGROUP, Some(&dvert), 0, 1.0);
        assert!((coords[0][0] - 1.0).abs() < 1e-6);
        assert_eq!(coords[1], [0.0; 3]);
    }

    #[test]
    fn matrix_inverse_round_trip() {
        let mut m = identity4();
        m[0][0] = 2.0;
        m[3] = [1.0, 2.0, 3.0, 1.0];
        let inv = invert4(&m);
        let product = mul4(&m, &inv);
        for col in 0..4 {
            for row in 0..4 {
                let expected = if col == row { 1.0 } else { 0.0 };
                assert!((product[col][row] - expected).abs() < 1e-6);
            }
        }
    }
}

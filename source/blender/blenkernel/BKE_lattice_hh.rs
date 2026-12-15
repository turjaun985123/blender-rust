//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_lattice.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Lattice data: grid points, index math, bounds, transforms and deformation data.
//! Omissions: DNA Lattice/BPoint, depsgraph evaluation and draw batch cache; points are positions+flags, deform uses trilinear interpolation.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_lattice.hh";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BPoint {
    pub co: [f32; 3],
    pub weight: f32,
    pub select: bool,
    pub hide: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Lattice {
    pub name: String,
    pub pntsu: i32,
    pub pntsv: i32,
    pub pntsw: i32,
    pub points: Vec<BPoint>,
    pub outside: bool,
}
impl Lattice {
    pub fn new(name: impl Into<String>, u: i32, v: i32, w: i32) -> Self {
        let mut lattice = Self { name: name.into(), pntsu: u, pntsv: v, pntsw: w,
            points: Vec::new(), outside: false };
        lattice.reset_points();
        lattice
    }
    fn reset_points(&mut self) {
        self.points.clear();
        for w in 0..self.pntsw {
            for v in 0..self.pntsv {
                for u in 0..self.pntsu {
                    let co = [axis_coord(u, self.pntsu), axis_coord(v, self.pntsv),
                              axis_coord(w, self.pntsw)];
                    self.points.push(BPoint { co, weight: 1.0, select: false, hide: false });
                }
            }
        }
    }
    pub fn points_num(&self) -> usize { self.points.len() }
}
fn axis_coord(index: i32, resolution: i32) -> f32 {
    if resolution <= 1 { 0.0 } else { index as f32 / (resolution - 1) as f32 - 0.5 }
}
pub fn bke_lattice_add(name: &str) -> Lattice { Lattice::new(name, 2, 2, 2) }
pub fn bke_lattice_resize(lattice: &mut Lattice, u_new: i32, v_new: i32, w_new: i32) {
    lattice.pntsu = u_new.max(1);
    lattice.pntsv = v_new.max(1);
    lattice.pntsw = w_new.max(1);
    lattice.reset_points();
}
pub fn bke_lattice_params_copy(dst: &mut Lattice, src: &Lattice) {
    dst.pntsu = src.pntsu; dst.pntsv = src.pntsv; dst.pntsw = src.pntsw;
    dst.points = src.points.clone();
}
/// Interpolation factor helpers for a lattice axis (flag: 0 linear, 1 cardinal).
pub fn calc_lat_fudu(flag: i32, res: i32) -> (f32, f32) {
    if res <= 1 { return (0.0, 0.0); }
    let du = 1.0 / (res - 1) as f32;
    let fu = if flag == 0 { -0.5 } else { -0.5 - du };
    (fu, du)
}
pub fn outside_lattice(lattice: &mut Lattice) { lattice.outside = true; }
pub fn bke_lattice_vert_coords_alloc(lattice: &Lattice) -> Vec<[f32; 3]> {
    lattice.points.iter().map(|p| p.co).collect()
}
pub fn bke_lattice_vert_coords_get(lattice: &Lattice, out: &mut [[f32; 3]]) {
    for (dst, point) in out.iter_mut().zip(lattice.points.iter()) { *dst = point.co; }
}
pub fn bke_lattice_vert_coords_apply(lattice: &mut Lattice, coords: &[[f32; 3]]) {
    for (point, co) in lattice.points.iter_mut().zip(coords.iter()) { point.co = *co; }
}
pub fn bke_lattice_vert_coords_apply_with_mat4(
    lattice: &mut Lattice, coords: &[[f32; 3]], transform: &[[f32; 4]; 4],
) {
    for (point, p) in lattice.points.iter_mut().zip(coords.iter()) {
        point.co = [
            p[0] * transform[0][0] + p[1] * transform[1][0] + p[2] * transform[2][0] + transform[3][0],
            p[0] * transform[0][1] + p[1] * transform[1][1] + p[2] * transform[2][1] + transform[3][1],
            p[0] * transform[0][2] + p[1] * transform[1][2] + p[2] * transform[2][2] + transform[3][2],
        ];
    }
}
pub fn bke_lattice_active_point_get(lattice: &mut Lattice) -> Option<&mut BPoint> {
    lattice.points.iter_mut().find(|p| p.select)
}
pub fn bke_lattice_minmax(lattice: &Lattice) -> Option<([f32; 3], [f32; 3])> {
    let first = lattice.points.first()?;
    let (mut lo, mut hi) = (first.co, first.co);
    for point in &lattice.points {
        for i in 0..3 { lo[i] = lo[i].min(point.co[i]); hi[i] = hi[i].max(point.co[i]); }
    }
    Some((lo, hi))
}
pub fn bke_lattice_center_median(lattice: &Lattice) -> [f32; 3] {
    if lattice.points.is_empty() { return [0.0; 3]; }
    let mut center = [0.0; 3];
    for point in &lattice.points {
        for i in 0..3 { center[i] += point.co[i]; }
    }
    let n = lattice.points.len() as f32;
    [center[0] / n, center[1] / n, center[2] / n]
}
pub fn bke_lattice_translate(lattice: &mut Lattice, offset: [f32; 3], _do_keys: bool) {
    for point in &mut lattice.points {
        for i in 0..3 { point.co[i] += offset[i]; }
    }
}
pub fn bke_lattice_transform(lattice: &mut Lattice, mat: &[[f32; 4]; 4], do_keys: bool) {
    let coords = bke_lattice_vert_coords_alloc(lattice);
    bke_lattice_vert_coords_apply_with_mat4(lattice, &coords, mat);
    let _ = do_keys;
}
pub fn bke_lattice_is_any_selected(lattice: &Lattice) -> bool {
    lattice.points.iter().any(|p| p.select)
}
pub fn bke_lattice_index_from_uvw(lattice: &Lattice, u: i32, v: i32, w: i32) -> i32 {
    u + v * lattice.pntsu + w * lattice.pntsu * lattice.pntsv
}
pub fn bke_lattice_index_to_uvw(lattice: &Lattice, index: i32) -> (i32, i32, i32) {
    let u = index % lattice.pntsu.max(1);
    let v = (index / lattice.pntsu.max(1)) % lattice.pntsv.max(1);
    let w = index / (lattice.pntsu.max(1) * lattice.pntsv.max(1));
    (u, v, w)
}
pub fn bke_lattice_index_flip(lattice: &Lattice, index: i32,
    flip_u: bool, flip_v: bool, flip_w: bool) -> i32
{
    let (u, v, w) = bke_lattice_index_to_uvw(lattice, index);
    let u = if flip_u { lattice.pntsu - 1 - u } else { u };
    let v = if flip_v { lattice.pntsv - 1 - v } else { v };
    let w = if flip_w { lattice.pntsw - 1 - w } else { w };
    bke_lattice_index_from_uvw(lattice, u, v, w)
}
pub fn bke_lattice_bitmap_from_flag(lattice: &Lattice, respect_hide: bool) -> Vec<bool> {
    lattice.points.iter().map(|p| p.select && (!respect_hide || !p.hide)).collect()
}

pub const BKE_LATTICE_BATCH_DIRTY_ALL: i32 = 0;
pub const BKE_LATTICE_BATCH_DIRTY_SELECT: i32 = 1;
pub fn bke_lattice_batch_cache_dirty_tag(_lattice: &Lattice, _mode: i32) {}
pub fn bke_lattice_batch_cache_free(_lattice: &Lattice) {}

/// Deformation data: rest grid plus deformed points for trilinear sampling.
#[derive(Clone, Debug)]
pub struct LatticeDeformData {
    pub lattice: Lattice,
}
pub fn bke_lattice_deform_data_create(lattice: &Lattice) -> LatticeDeformData {
    LatticeDeformData { lattice: lattice.clone() }
}
/// Map a point in lattice space ([-0.5, 0.5]^3) through the deformed grid.
pub fn bke_lattice_deform_data_eval_co(data: &LatticeDeformData, co: [f32; 3], weight: f32)
    -> [f32; 3]
{
    let lattice = &data.lattice;
    let sample = |axis: usize, res: i32| -> (i32, i32, f32) {
        let t = ((co[axis] + 0.5) * (res - 1).max(0) as f32).clamp(0.0, (res - 1).max(0) as f32);
        let lo = t.floor() as i32;
        (lo, (lo + 1).min(res - 1), t - lo as f32)
    };
    let (u0, u1, fu) = sample(0, lattice.pntsu);
    let (v0, v1, fv) = sample(1, lattice.pntsv);
    let (w0, w1, fw) = sample(2, lattice.pntsw);
    let mut result = [0.0; 3];
    for (w, ww) in [(w0, 1.0 - fw), (w1, fw)] {
        for (v, vw) in [(v0, 1.0 - fv), (v1, fv)] {
            for (u, uw) in [(u0, 1.0 - fu), (u1, fu)] {
                let index = bke_lattice_index_from_uvw(lattice, u, v, w) as usize;
                if let Some(point) = lattice.points.get(index) {
                    let wgt = uw * vw * ww;
                    for axis in 0..3 { result[axis] += point.co[axis] * wgt; }
                }
            }
        }
    }
    [co[0] + (result[0] - co[0]) * weight,
     co[1] + (result[1] - co[1]) * weight,
     co[2] + (result[2] - co[2]) * weight]
}
pub fn bke_lattice_deform_coords(
    lattice: &Lattice, vert_coords: &mut [[f32; 3]], fac: f32,
) {
    let data = bke_lattice_deform_data_create(lattice);
    for co in vert_coords.iter_mut() {
        *co = bke_lattice_deform_data_eval_co(&data, *co, fac);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_and_deform_identity() {
        let lattice = Lattice::new("Lattice", 2, 2, 2);
        assert_eq!(bke_lattice_index_from_uvw(&lattice, 1, 1, 1), 7);
        assert_eq!(bke_lattice_index_to_uvw(&lattice, 7), (1, 1, 1));
        assert_eq!(bke_lattice_index_flip(&lattice, 0, true, false, false), 1);
        let data = bke_lattice_deform_data_create(&lattice);
        let co = bke_lattice_deform_data_eval_co(&data, [0.25, -0.25, 0.0], 1.0);
        assert!((co[0] - 0.25).abs() < 1e-6 && (co[1] + 0.25).abs() < 1e-6);
    }
}

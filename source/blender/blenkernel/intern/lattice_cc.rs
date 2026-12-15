//! Lattice data-block: grid indexing, resize, outside-lattice projection,
//! transforms, bounds and selection queries.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lattice.cc";
pub const ORIGINAL_LINES: u32 = 732;
pub const STATUS: &str = "written-partial: blend IO, ID copy/lib management, depsgraph modifier evaluation and draw batch cache omitted; grid/resize/outside/transform logic implemented (resize deform-through-old-lattice via caller-supplied deform closure)";

pub const LT_GRID: i16 = 1 << 0;
pub const LT_OUTSIDE: i16 = 1 << 1;
pub const LT_DS_EXPAND: i16 = 1 << 2;
pub const LT_ACTBP_NONE: i32 = -1;
/// Selection bit in `BPoint::f1`.
pub const SELECT: u8 = 1;
/// Key interpolation types (DNA_key_types.h).
pub const KEY_LINEAR: i8 = 0;
pub const KEY_CARDINAL: i8 = 1;
pub const KEY_BSPLINE: i8 = 2;
pub const KEY_CATMULL_ROM: i8 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub tilt: f32,
    pub weight: f32,
    pub f1: u8,
    pub hide: i16,
    pub radius: f32,
}

impl BPoint {
    pub fn at(co: [f32; 3]) -> Self {
        Self { vec: [co[0], co[1], co[2], 0.0], ..Self::default() }
    }
    pub fn co(&self) -> [f32; 3] {
        [self.vec[0], self.vec[1], self.vec[2]]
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

/// Shape-key block coordinates, enough for transform/translate with keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyBlockData {
    pub coords: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lattice {
    pub name: String,
    pub pntsu: i16,
    pub pntsv: i16,
    pub pntsw: i16,
    pub flag: i16,
    pub typeu: i8,
    pub typev: i8,
    pub typew: i8,
    pub actbp: i32,
    pub fu: f32,
    pub fv: f32,
    pub fw: f32,
    pub du: f32,
    pub dv: f32,
    pub dw: f32,
    pub def: Vec<BPoint>,
    pub dvert: Option<Vec<MDeformVert>>,
    pub vgroup: String,
    pub vertex_group_names: Vec<String>,
    pub key_blocks: Vec<KeyBlockData>,
    pub edit: Option<Box<Lattice>>,
    pub batch_cache_dirty: bool,
}

impl Default for Lattice {
    fn default() -> Self {
        Self {
            name: String::new(),
            pntsu: 0,
            pntsv: 0,
            pntsw: 0,
            flag: LT_GRID,
            typeu: KEY_BSPLINE,
            typev: KEY_BSPLINE,
            typew: KEY_BSPLINE,
            actbp: LT_ACTBP_NONE,
            fu: 0.0,
            fv: 0.0,
            fw: 0.0,
            du: 0.0,
            dv: 0.0,
            dw: 0.0,
            def: Vec::new(),
            dvert: None,
            vgroup: String::new(),
            vertex_group_names: Vec::new(),
            key_blocks: Vec::new(),
            edit: None,
            batch_cache_dirty: false,
        }
    }
}

impl Lattice {
    pub fn points_num(&self) -> usize {
        (self.pntsu as usize) * (self.pntsv as usize) * (self.pntsw as usize)
    }
    fn effective(&self) -> &Lattice {
        self.edit.as_deref().unwrap_or(self)
    }
    fn effective_mut(&mut self) -> &mut Lattice {
        if self.edit.is_some() {
            self.edit.as_deref_mut().unwrap()
        } else {
            self
        }
    }
}

pub fn lattice_init_data(name: &str) -> Lattice {
    let mut lt = Lattice { name: name.to_string(), def: vec![BPoint::default()], ..Lattice::default() };
    bke_lattice_resize(&mut lt, 2, 2, 2, None::<&mut dyn FnMut(&mut Vec<[f32; 3]>)>);
    lt
}

pub fn bke_lattice_add(name: &str) -> Lattice {
    lattice_init_data(name)
}

/// Copy duplicating points, deform verts and group names; edit/batch
/// state is not carried over.
pub fn lattice_copy_data(src: &Lattice) -> Lattice {
    Lattice {
        edit: None,
        batch_cache_dirty: false,
        ..src.clone()
    }
}

pub fn bke_lattice_index_from_uvw(lt: &Lattice, u: i32, v: i32, w: i32) -> i32 {
    w * (lt.pntsu as i32 * lt.pntsv as i32) + v * lt.pntsu as i32 + u
}

pub fn bke_lattice_index_to_uvw(lt: &Lattice, index: i32) -> (i32, i32, i32) {
    let totu = lt.pntsu as i32;
    let totv = lt.pntsv as i32;
    (index % totu, (index / totu) % totv, index / (totu * totv))
}

pub fn bke_lattice_index_flip(lt: &Lattice, index: i32, flip_u: bool, flip_v: bool, flip_w: bool) -> i32 {
    let (mut u, mut v, mut w) = bke_lattice_index_to_uvw(lt, index);
    if flip_u {
        u = lt.pntsu as i32 - 1 - u;
    }
    if flip_v {
        v = lt.pntsv as i32 - 1 - v;
    }
    if flip_w {
        w = lt.pntsw as i32 - 1 - w;
    }
    bke_lattice_index_from_uvw(lt, u, v, w)
}

pub fn bke_lattice_bitmap_from_flag(
    lt: &Lattice,
    bitmap: &mut [bool],
    flag: u8,
    clear: bool,
    respect_hide: bool,
) {
    for (i, bp) in lt.def.iter().enumerate().take(lt.points_num()) {
        if i >= bitmap.len() {
            break;
        }
        if (bp.f1 & flag) != 0 && (!respect_hide || bp.hide == 0) {
            bitmap[i] = true;
        } else if clear {
            bitmap[i] = false;
        }
    }
}

/// First coordinate and step for one lattice axis.
pub fn calc_lat_fudu(flag: i16, res: i32) -> (f32, f32) {
    if res == 1 {
        (0.0, 0.0)
    } else if flag & LT_GRID != 0 {
        (-0.5 * (res - 1) as f32, 1.0)
    } else {
        (-1.0, 2.0 / (res - 1) as f32)
    }
}

/// Resize the grid. When `deform` is given (the lattice object case), new
/// points start in a unit cube and are deformed through the old lattice by
/// the caller's closure with linear interpolation forced, as upstream.
pub fn bke_lattice_resize<F: FnMut(&mut Vec<[f32; 3]>)>(
    lt: &mut Lattice,
    mut u_new: i32,
    mut v_new: i32,
    mut w_new: i32,
    mut deform: Option<&mut F>,
) {
    lt.dvert = None;
    while u_new * v_new * w_new > 32000 {
        if u_new >= v_new && u_new >= w_new {
            u_new -= 1;
        } else if v_new >= u_new && v_new >= w_new {
            v_new -= 1;
        } else {
            w_new -= 1;
        }
    }
    let (mut fu, mut du) = calc_lat_fudu(lt.flag, u_new);
    let (mut fv, mut dv) = calc_lat_fudu(lt.flag, v_new);
    let (mut fw, mut dw) = calc_lat_fudu(lt.flag, w_new);
    if deform.is_some() {
        if u_new != 1 {
            fu = -0.5;
            du = 1.0 / (u_new - 1) as f32;
        }
        if v_new != 1 {
            fv = -0.5;
            dv = 1.0 / (v_new - 1) as f32;
        }
        if w_new != 1 {
            fw = -0.5;
            dw = 1.0 / (w_new - 1) as f32;
        }
    }
    let mut coords = Vec::with_capacity((u_new * v_new * w_new) as usize);
    for w in 0..w_new {
        for v in 0..v_new {
            for u in 0..u_new {
                coords.push([fu + du * u as f32, fv + dv * v as f32, fw + dw * w as f32]);
            }
        }
    }
    if let Some(deform) = deform.as_deref_mut() {
        let saved = (lt.typeu, lt.typev, lt.typew);
        lt.typeu = KEY_LINEAR;
        lt.typev = KEY_LINEAR;
        lt.typew = KEY_LINEAR;
        deform(&mut coords);
        (lt.typeu, lt.typev, lt.typew) = saved;
    }
    lt.fu = fu;
    lt.fv = fv;
    lt.fw = fw;
    lt.du = du;
    lt.dv = dv;
    lt.dw = dw;
    lt.pntsu = u_new as i16;
    lt.pntsv = v_new as i16;
    lt.pntsw = w_new as i16;
    lt.actbp = LT_ACTBP_NONE;
    lt.def = coords.into_iter().map(BPoint::at).collect();
}

pub fn bke_lattice_params_copy(dst: &mut Lattice, src: &Lattice) {
    dst.typeu = src.typeu;
    dst.typev = src.typev;
    dst.typew = src.typew;
    dst.flag = src.flag;
    dst.vgroup = src.vgroup.clone();
}

/// With LT_OUTSIDE, interior points are hidden and projected from the
/// boundary extrema (average of the three axis interpolations); without
/// it, every point is unhidden.
pub fn outside_lattice(lt: &mut Lattice) {
    if lt.flag & LT_OUTSIDE == 0 {
        for bp in &mut lt.def {
            bp.hide = 0;
        }
        return;
    }
    let (nu, nv, nw) = (lt.pntsu as usize, lt.pntsv as usize, lt.pntsw as usize);
    let step = |n: usize| if n > 1 { 1.0 / (n - 1) as f32 } else { 0.0 };
    let (du, dv, dw) = (step(nu), step(nv), step(nw));
    let at = |lt: &Lattice, u: usize, v: usize, w: usize| lt.def[w * nu * nv + v * nu + u].co();
    for w in 0..nw {
        for v in 0..nv {
            for u in 0..nu {
                if u == 0 || v == 0 || w == 0 || u == nu - 1 || v == nv - 1 || w == nw - 1 {
                    continue;
                }
                let mut co = [0.0f32; 3];
                let axes = [
                    (at(lt, 0, v, w), at(lt, nu - 1, v, w), du * u as f32),
                    (at(lt, u, 0, w), at(lt, u, nv - 1, w), dv * v as f32),
                    (at(lt, u, v, 0), at(lt, u, v, nw - 1), dw * w as f32),
                ];
                for (a, b, fac) in axes {
                    for i in 0..3 {
                        co[i] += (1.0 - fac) * a[i] + fac * b[i];
                    }
                }
                let idx = w * nu * nv + v * nu + u;
                lt.def[idx].hide = 1;
                lt.def[idx].f1 &= !SELECT;
                lt.def[idx].vec[0] = co[0] / 3.0;
                lt.def[idx].vec[1] = co[1] / 3.0;
                lt.def[idx].vec[2] = co[2] / 3.0;
            }
        }
    }
}

pub fn bke_lattice_vert_coords_get(lt: &Lattice, out: &mut [[f32; 3]]) {
    for (dst, bp) in out.iter_mut().zip(lt.def.iter()).take(lt.points_num()) {
        *dst = bp.co();
    }
}

pub fn bke_lattice_vert_coords_alloc(lt: &Lattice) -> Vec<[f32; 3]> {
    let mut out = vec![[0.0; 3]; lt.points_num()];
    bke_lattice_vert_coords_get(lt, &mut out);
    out
}

pub fn mul_m4_v3(mat: &[[f32; 4]; 4], co: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = mat[0][row] * co[0] + mat[1][row] * co[1] + mat[2][row] * co[2] + mat[3][row];
    }
    out
}

pub fn bke_lattice_vert_coords_apply_with_mat4(
    lt: &mut Lattice,
    coords: &[[f32; 3]],
    transform: &[[f32; 4]; 4],
) {
    let n = lt.points_num();
    for i in 0..n.min(coords.len()) {
        let co = mul_m4_v3(transform, coords[i]);
        lt.def[i].vec[0] = co[0];
        lt.def[i].vec[1] = co[1];
        lt.def[i].vec[2] = co[2];
    }
}

pub fn bke_lattice_vert_coords_apply(lt: &mut Lattice, coords: &[[f32; 3]]) {
    let n = lt.points_num();
    for i in 0..n.min(coords.len()) {
        lt.def[i].vec[0] = coords[i][0];
        lt.def[i].vec[1] = coords[i][1];
        lt.def[i].vec[2] = coords[i][2];
    }
}

pub fn bke_lattice_deform_verts_get(lt: &Lattice) -> Option<&[MDeformVert]> {
    lt.effective().dvert.as_deref()
}

pub fn bke_lattice_active_point_get(lt: &Lattice) -> Option<&BPoint> {
    let lt = lt.effective();
    if lt.actbp != LT_ACTBP_NONE && (lt.actbp as usize) < lt.points_num() {
        lt.def.get(lt.actbp as usize)
    } else {
        None
    }
}

pub fn bke_lattice_center_median(lt: &Lattice) -> [f32; 3] {
    let lt = lt.effective();
    let mut cent = [0.0f32; 3];
    for bp in lt.def.iter().take(lt.points_num()) {
        for i in 0..3 {
            cent[i] += bp.vec[i];
        }
    }
    let n = lt.points_num() as f32;
    [cent[0] / n, cent[1] / n, cent[2] / n]
}

pub fn bke_lattice_minmax(lt: &Lattice) -> Option<([f32; 3], [f32; 3])> {
    let lt = lt.effective();
    if lt.points_num() == 0 {
        return None;
    }
    let mut min = lt.def[0].co();
    let mut max = min;
    for bp in lt.def.iter().take(lt.points_num()) {
        for i in 0..3 {
            min[i] = min[i].min(bp.vec[i]);
            max[i] = max[i].max(bp.vec[i]);
        }
    }
    Some((min, max))
}

pub fn bke_lattice_transform(lt: &mut Lattice, mat: &[[f32; 4]; 4], do_keys: bool) {
    for bp in &mut lt.def {
        let co = mul_m4_v3(mat, bp.co());
        bp.vec[0] = co[0];
        bp.vec[1] = co[1];
        bp.vec[2] = co[2];
    }
    if do_keys {
        for block in &mut lt.key_blocks {
            for co in &mut block.coords {
                *co = mul_m4_v3(mat, *co);
            }
        }
    }
}

pub fn bke_lattice_translate(lt: &mut Lattice, offset: [f32; 3], do_keys: bool) {
    for bp in &mut lt.def {
        for i in 0..3 {
            bp.vec[i] += offset[i];
        }
    }
    if let Some(edit) = lt.edit.as_deref_mut() {
        for bp in &mut edit.def {
            for i in 0..3 {
                bp.vec[i] += offset[i];
            }
        }
    }
    if do_keys {
        for block in &mut lt.key_blocks {
            for co in &mut block.coords {
                for i in 0..3 {
                    co[i] += offset[i];
                }
            }
        }
    }
}

pub fn bke_lattice_is_any_selected(lt: &Lattice) -> bool {
    lt.def.iter().take(lt.points_num()).any(|bp| bp.hide == 0 && bp.f1 & SELECT != 0)
}

pub fn bke_lattice_eval_geometry(_lt: &mut Lattice) {}

pub fn bke_lattice_batch_cache_dirty_tag(lt: &mut Lattice, _mode: i32) {
    lt.batch_cache_dirty = true;
}
pub fn bke_lattice_batch_cache_free(lt: &mut Lattice) {
    lt.batch_cache_dirty = false;
    let _ = lt.effective_mut();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_is_unit_cube_grid() {
        let lt = lattice_init_data("Lattice");
        assert_eq!((lt.pntsu, lt.pntsv, lt.pntsw), (2, 2, 2));
        assert_eq!(lt.points_num(), 8);
        assert_eq!(lt.def[0].co(), [-0.5, -0.5, -0.5]);
        assert_eq!(lt.def[7].co(), [0.5, 0.5, 0.5]);
        assert_eq!(bke_lattice_center_median(&lt), [0.0, 0.0, 0.0]);
        assert_eq!(bke_lattice_minmax(&lt), Some(([-0.5; 3], [0.5; 3])));
    }

    #[test]
    fn index_round_trip_and_flip() {
        let mut lt = Lattice::default();
        bke_lattice_resize(&mut lt, 3, 4, 5, None::<&mut dyn FnMut(&mut Vec<[f32; 3]>)>);
        for index in 0..60 {
            let (u, v, w) = bke_lattice_index_to_uvw(&lt, index);
            assert_eq!(bke_lattice_index_from_uvw(&lt, u, v, w), index);
        }
        assert_eq!(bke_lattice_index_flip(&lt, 0, true, true, true), 59);
        assert_eq!(bke_lattice_index_flip(&lt, 0, true, false, false), 2);
    }

    #[test]
    fn fudu_modes() {
        assert_eq!(calc_lat_fudu(LT_GRID, 1), (0.0, 0.0));
        assert_eq!(calc_lat_fudu(LT_GRID, 5), (-2.0, 1.0));
        assert_eq!(calc_lat_fudu(0, 5), (-1.0, 0.5));
    }

    #[test]
    fn resize_caps_total_points() {
        let mut lt = Lattice::default();
        bke_lattice_resize(&mut lt, 100, 100, 100, None::<&mut dyn FnMut(&mut Vec<[f32; 3]>)>);
        assert!(lt.points_num() <= 32000);
        assert_eq!(lt.actbp, LT_ACTBP_NONE);
    }

    #[test]
    fn outside_hides_interior() {
        let mut lt = Lattice::default();
        bke_lattice_resize(&mut lt, 3, 3, 3, None::<&mut dyn FnMut(&mut Vec<[f32; 3]>)>);
        lt.flag |= LT_OUTSIDE;
        lt.def[13].f1 |= SELECT;
        outside_lattice(&mut lt);
        assert_eq!(lt.def[13].hide, 1);
        assert_eq!(lt.def[13].f1 & SELECT, 0);
        assert_eq!(lt.def[0].hide, 0);
        lt.flag &= !LT_OUTSIDE;
        outside_lattice(&mut lt);
        assert!(lt.def.iter().all(|bp| bp.hide == 0));
    }

    #[test]
    fn bitmap_transform_translate_selection() {
        let mut lt = lattice_init_data("L");
        lt.def[1].f1 |= SELECT;
        lt.def[2].f1 |= SELECT;
        lt.def[2].hide = 1;
        let mut bitmap = vec![true; 8];
        bke_lattice_bitmap_from_flag(&lt, &mut bitmap, SELECT, true, true);
        assert_eq!(bitmap.iter().filter(|&&b| b).count(), 1);
        assert!(bitmap[1]);
        assert!(bke_lattice_is_any_selected(&lt));
        lt.key_blocks.push(KeyBlockData { coords: vec![[0.0; 3]] });
        bke_lattice_translate(&mut lt, [1.0, 0.0, 0.0], true);
        assert_eq!(lt.key_blocks[0].coords[0], [1.0, 0.0, 0.0]);
        let mut mat = [[0.0; 4]; 4];
        for i in 0..4 {
            mat[i][i] = 2.0;
        }
        mat[3][3] = 1.0;
        bke_lattice_transform(&mut lt, &mat, false);
        assert_eq!(lt.def[0].co(), [1.0, -1.0, -1.0]);
        lt.actbp = 3;
        assert!(bke_lattice_active_point_get(&lt).is_some());
        lt.actbp = LT_ACTBP_NONE;
        assert!(bke_lattice_active_point_get(&lt).is_none());
    }
}

//! Cursor picking and selection queries for legacy curve edit mode.
//! Screen projection itself is supplied by the caller as projected
//! vertices (the `nurbs_foreachScreenVert` walk); the distance scoring,
//! tie-breaking and selection rules are implemented here.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve_query.cc";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written";

pub const SELECT: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NurbKind { Bezier, Poly, Nurbs }
#[derive(Clone, Debug, PartialEq)]
pub struct BezTriple { pub vec: [[f32; 3]; 3], pub flags: [u8; 3] }
impl BezTriple {
    pub fn is_selected_any(&self, handles_visible: bool) -> bool {
        if handles_visible { self.flags.iter().any(|f| f & SELECT != 0) }
        else { self.flags[1] & SELECT != 0 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BPoint { pub vec: [f32; 4], pub flag: u8 }
#[derive(Clone, Debug, PartialEq)]
pub struct Nurb {
    pub kind: NurbKind,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
    /// Surface dimensions; point count is `pntsu * pntsv` for non-Bezier.
    pub pntsu: usize, pub pntsv: usize,
}
impl Nurb {
    pub fn point_count(&self) -> usize {
        if self.kind == NurbKind::Bezier { self.bezt.len() } else { self.pntsu * self.pntsv }
    }
}

/// One projected vertex from the screen-space walk. Exactly one of
/// `bp_index` / `bezt_index` is set; `handle` is 0/1/2 for Bezier
/// (left/center/right), 0 for BPoints.
#[derive(Clone, Copy, Debug)]
pub struct ScreenVert {
    pub base: usize, pub nurb: usize,
    pub bp_index: Option<usize>, pub bezt_index: Option<usize>,
    pub handle: usize, pub screen_co: [f32; 2], pub flag: u8,
    pub handles_visible: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PickUserData {
    pub bp: Option<(usize, usize)>,       // (nurb, index)
    pub bezt: Option<(usize, usize)>,
    pub nurb: Option<usize>,
    pub base: Option<usize>,
    pub dist: f32,
    pub hpoint: usize,
    pub select: u8,
    pub mval_fl: [f32; 2],
    pub is_changed: bool,
}
impl PickUserData {
    pub fn new(select: bool, dist_px: i32, mval: [f32; 2]) -> Self {
        Self { dist: dist_px as f32, select: if select { SELECT } else { 0 },
               mval_fl: mval, ..Default::default() }
    }
    /// `curve_pick_vert__do_closest`: Manhattan distance, +5 penalty when
    /// the vertex selection state already matches the wanted state (so
    /// toggling picks prefer the opposite state), +3 for Bezier centers.
    pub fn do_closest(&mut self, v: &ScreenVert) {
        debug_assert!(v.bp_index.is_some() || v.handles_visible || v.handle == 1);
        let mut dist_test = (self.mval_fl[0] - v.screen_co[0]).abs()
            + (self.mval_fl[1] - v.screen_co[1]).abs();
        if (v.flag & SELECT) == self.select { dist_test += 5.0; }
        if v.bezt_index.is_some() && v.handle == 1 { dist_test += 3.0; }
        if dist_test < self.dist {
            self.dist = dist_test;
            self.bp = v.bp_index.map(|i| (v.nurb, i));
            self.bezt = v.bezt_index.map(|i| (v.nurb, i));
            self.nurb = Some(v.nurb);
            self.base = Some(v.base);
            self.hpoint = if v.bezt_index.is_some() { v.handle } else { 0 };
            self.is_changed = true;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PickResult {
    pub nurb: Option<usize>, pub bezt: Option<usize>, pub bp: Option<usize>,
    pub handle: usize, pub base: Option<usize>,
}
impl PickResult { pub fn found(&self) -> bool { self.bezt.is_some() || self.bp.is_some() } }

/// `ED_curve_pick_vert_ex`: walk every edit-mode base in order; a base is
/// recorded only when the pick changed while scanning it.
pub fn ed_curve_pick_vert_ex(bases: &[Vec<ScreenVert>], select: bool,
                             dist_px: i32, mval: [f32; 2]) -> PickResult {
    let mut data = PickUserData::new(select, dist_px, mval);
    let mut r_base = None;
    for (base_i, verts) in bases.iter().enumerate() {
        data.is_changed = false;
        for v in verts {
            let mut v = *v; v.base = base_i;
            data.do_closest(&v);
        }
        if data.is_changed { r_base = Some(base_i); }
    }
    PickResult { nurb: data.nurb, bezt: data.bezt.map(|(_, i)| i),
                 bp: data.bp.map(|(_, i)| i), handle: data.hpoint, base: r_base }
}

/// `ED_curve_pick_vert` with the default select distance supplied by caller
/// (`ED_view3d_select_dist_px` upstream).
pub fn ed_curve_pick_vert(bases: &[Vec<ScreenVert>], select: bool,
                          default_dist_px: i32, mval: [f32; 2]) -> PickResult {
    ed_curve_pick_vert_ex(bases, select, default_dist_px, mval)
}

/// `ED_curve_nurb_vert_selected_find`: if exactly one point is selected,
/// return its spline and point; several selected in one spline return only
/// the spline; selection spanning splines returns nothing.
pub fn ed_curve_nurb_vert_selected_find(nurbs: &[Nurb], handles_visible: bool)
    -> (Option<usize>, Option<usize>, Option<usize>) {
    let (mut r_nu, mut r_bezt, mut r_bp) = (None, None, None);
    for (nu_i, nu) in nurbs.iter().enumerate() {
        let selected: Vec<(bool, usize)> = if nu.kind == NurbKind::Bezier {
            nu.bezt.iter().enumerate()
                .filter(|(_, b)| b.is_selected_any(handles_visible))
                .map(|(i, _)| (true, i)).collect()
        } else {
            nu.bp.iter().take(nu.point_count()).enumerate()
                .filter(|(_, b)| b.flag & SELECT != 0)
                .map(|(i, _)| (false, i)).collect()
        };
        for (is_bezt, i) in selected {
            if r_nu.is_some() && r_nu != Some(nu_i) {
                return (None, None, None);
            }
            if r_bezt.is_some() || r_bp.is_some() {
                r_bp = None; r_bezt = None; // keep r_nu
            } else {
                if is_bezt { r_bezt = Some(i); } else { r_bp = Some(i); }
                r_nu = Some(nu_i);
            }
        }
    }
    (r_nu, r_bezt, r_bp)
}

/// `ED_curve_active_center`: center of the active vertex, if any.
pub fn ed_curve_active_center(nurbs: &[Nurb], active: Option<(usize, usize)>) -> Option<[f32; 3]> {
    let (nu_i, vert_i) = active?;
    let nu = nurbs.get(nu_i)?;
    if nu.kind == NurbKind::Bezier {
        nu.bezt.get(vert_i).map(|b| b.vec[1])
    } else {
        nu.bp.get(vert_i).map(|b| [b.vec[0], b.vec[1], b.vec[2]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sv(bezt: Option<usize>, handle: usize, co: [f32; 2], flag: u8) -> ScreenVert {
        ScreenVert { base: 0, nurb: 0, bp_index: if bezt.is_none() { Some(0) } else { None },
                     bezt_index: bezt, handle, screen_co: co, flag, handles_visible: true }
    }
    #[test]
    fn pick_scoring_penalties() {
        // Wanted-selected: already-selected center at dist 0 scores 5+3=8,
        // unselected handle at Manhattan 6 scores 6 and wins.
        let bases = vec![vec![sv(Some(0), 1, [0.0, 0.0], SELECT),
                              sv(Some(1), 0, [6.0, 0.0], 0)]];
        let r = ed_curve_pick_vert_ex(&bases, true, 100, [0.0, 0.0]);
        assert_eq!((r.bezt, r.handle, r.base), (Some(1), 0, Some(0)));
        // Beyond threshold: nothing.
        assert!(!ed_curve_pick_vert_ex(&bases, true, 5, [0.0, 0.0]).found());
    }
    #[test]
    fn selected_find_rules() {
        let mk = |sel: &[usize]| Nurb { kind: NurbKind::Bezier, pntsu: 3, pntsv: 1,
            bp: vec![], bezt: (0..3).map(|i| BezTriple {
                vec: [[0.0; 3]; 3],
                flags: [0, if sel.contains(&i) { SELECT } else { 0 }, 0] }).collect() };
        assert_eq!(ed_curve_nurb_vert_selected_find(&[mk(&[1])], true), (Some(0), Some(1), None));
        assert_eq!(ed_curve_nurb_vert_selected_find(&[mk(&[0, 2])], true), (Some(0), None, None));
        assert_eq!(ed_curve_nurb_vert_selected_find(&[mk(&[0]), mk(&[1])], true), (None, None, None));
        assert_eq!(ed_curve_active_center(&[mk(&[])], Some((0, 2))), Some([0.0; 3]));
        assert_eq!(ed_curve_active_center(&[mk(&[])], None), None);
    }
}

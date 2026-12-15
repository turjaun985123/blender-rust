//! Rust conversion of `transform_convert_curve.cc` (legacy Curve datablock).
//!
//! Bezier triples contribute up to three transform entries (handle, knot,
//! handle); B-spline/NURBS points one each. Auto/aligned handles follow a
//! moving knot. Recalc converts selected auto handles to aligned.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_curve.cc";
pub const ORIGINAL_LINES: u32 = 459;
pub const STATUS: &str = "written-partial: shape-key lock reporting, DEG tagging, dimension update and snap projection are caller hooks";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_PROP_CONNECTED: i32 = 1 << 5;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const TD_BEZTRIPLE: i32 = 1 << 8;
pub const SELECT: i8 = 1;
pub const V3D_AROUND_LOCAL_ORIGINS: i16 = 2;

/// Bezier handle types (`HD_*`, DNA curve types).
pub mod hd {
    pub const FREE: i8 = 0;
    pub const AUTO: i8 = 1;
    pub const VECT: i8 = 2;
    pub const ALIGN: i8 = 3;
    pub const AUTO_ANIM: i8 = 4;
}

pub const SEL_F1: i32 = 1 << 0;
pub const SEL_F2: i32 = 1 << 1;
pub const SEL_F3: i32 = 1 << 2;

#[derive(Clone, Copy, Debug, Default)]
pub struct BezTriple {
    /// [handle1, knot, handle2] positions.
    pub vec: [[f32; 3]; 3],
    pub f1: i8,
    pub f2: i8,
    pub f3: i8,
    pub h1: i8,
    pub h2: i8,
    pub hide: i8,
    pub radius: f32,
    pub tilt: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub f1: i8,
    pub hide: i8,
    pub radius: f32,
    pub tilt: f32,
}

#[derive(Clone, Debug)]
pub enum NurbKind {
    Bezier(Vec<BezTriple>),
    Points { pntsu: usize, pntsv: usize, bp: Vec<BPoint>, cyclic_u: bool },
}

#[derive(Clone, Debug, Default)]
pub struct Curve {
    pub nurbs: Vec<NurbKind>,
    pub is_2d: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleTestMode {
    KnotOnly,
    KnotOrEach,
}

/// Which parts of a triple count as selected for transform purposes.
pub fn bezt_select_to_transform_triple_flag(bezt: &BezTriple, mode: HandleTestMode) -> i32 {
    let mut flag = 0;
    match mode {
        HandleTestMode::KnotOnly => {
            if bezt.f2 & SELECT != 0 {
                flag = SEL_F1 | SEL_F2 | SEL_F3;
            }
        }
        HandleTestMode::KnotOrEach => {
            if bezt.f1 & SELECT != 0 {
                flag |= SEL_F1;
            }
            if bezt.f2 & SELECT != 0 {
                flag |= SEL_F2;
            }
            if bezt.f3 & SELECT != 0 {
                flag |= SEL_F3;
            }
        }
    }
    // Auto/aligned handles must follow a moving knot.
    if flag != (SEL_F1 | SEL_F2 | SEL_F3) && flag & SEL_F2 != 0 {
        if matches!(bezt.h1, hd::AUTO | hd::ALIGN) && matches!(bezt.h2, hd::AUTO | hd::ALIGN) {
            flag = SEL_F1 | SEL_F2 | SEL_F3;
        }
    }
    flag
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub nurb: usize,
    pub index: usize,
    /// 0/1/2 for bezier triple parts, 1 for plain points.
    pub part: usize,
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub dist: f32,
    pub ival_radius: f32,
    pub ival_tilt: f32,
    pub handle_flags: Option<[i8; 2]>,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub around: i16,
    pub hide_handles: bool,
    pub is_dummy_mode: bool,
    pub shape_key_locked: bool,
    pub mode_is_shrinkfatten: bool,
    pub mode_is_tilt: bool,
    pub data: Vec<TransData>,
    /// Control-point count used by the single-selection pivot fallback.
    pub data_len_all_pt: usize,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            around: 0,
            hide_handles: false,
            is_dummy_mode: false,
            shape_key_locked: false,
            mode_is_shrinkfatten: false,
            mode_is_tilt: false,
            data: Vec::new(),
            data_len_all_pt: 0,
        }
    }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Connected-proportional distances along one spline's entries: distance to
/// the nearest selected entry measured along the chain.
pub fn calc_distance_curve_verts(data: &mut [TransData], cyclic: bool) {
    let n = data.len();
    if n == 0 {
        return;
    }
    let seg: Vec<f32> = (0..n)
        .map(|i| {
            let j = (i + 1) % n;
            if i + 1 < n || cyclic {
                dist(data[i].iloc, data[j].iloc)
            } else {
                0.0
            }
        })
        .collect();
    for i in 0..n {
        if data[i].flag & TD_SELECTED != 0 {
            data[i].dist = 0.0;
            continue;
        }
        let mut best = f32::MAX;
        // Walk both directions accumulating chain length.
        for dir in [1isize, -1] {
            let mut acc = 0.0f32;
            let mut j = i as isize;
            for _ in 0..n {
                let prev = j;
                j += dir;
                if cyclic {
                    j = j.rem_euclid(n as isize);
                } else if j < 0 || j >= n as isize {
                    break;
                }
                acc += if dir > 0 {
                    seg[prev as usize]
                } else {
                    seg[j as usize]
                };
                if data[j as usize].flag & TD_SELECTED != 0 {
                    best = best.min(acc);
                    break;
                }
            }
        }
        data[i].dist = if best == f32::MAX { 0.0 } else { best };
    }
}

/// `createTransCurveVerts` for one curve object.
pub fn create_trans_curve_verts(t: &mut TransInfo, cu: &Curve) -> bool {
    t.data.clear();
    t.data_len_all_pt = 0;
    if !t.is_dummy_mode && t.shape_key_locked {
        return false;
    }
    let is_prop_edit = t.flag & tflag::T_PROP_EDIT != 0;
    let is_prop_connected = t.flag & tflag::T_PROP_CONNECTED != 0;
    let handle_mode = if t.hide_handles {
        HandleTestMode::KnotOnly
    } else {
        HandleTestMode::KnotOrEach
    };

    // Counting pass.
    let (mut count, mut countsel, mut count_pt, mut countsel_pt) = (0, 0, 0, 0);
    for nu in &cu.nurbs {
        match nu {
            NurbKind::Bezier(bezts) => {
                for bezt in bezts.iter().filter(|b| b.hide == 0) {
                    let tx = bezt_select_to_transform_triple_flag(bezt, handle_mode);
                    if tx != 0 {
                        countsel += tx.count_ones() as usize;
                        countsel_pt += 1;
                    }
                    if is_prop_edit {
                        count += 3;
                        count_pt += 1;
                    }
                }
            }
            NurbKind::Points { bp, .. } => {
                for p in bp.iter().filter(|p| p.hide == 0) {
                    if p.f1 & SELECT != 0 {
                        countsel += 1;
                        countsel_pt += 1;
                    }
                    if is_prop_edit {
                        count += 1;
                        count_pt += 1;
                    }
                }
            }
        }
    }
    if (if is_prop_edit && !is_prop_connected { count } else { countsel }) == 0 {
        return false;
    }
    t.data_len_all_pt = if is_prop_edit { count_pt } else { countsel_pt };

    // Fill pass, per spline so connected distances stay local.
    for (ni, nu) in cu.nurbs.iter().enumerate() {
        let start = t.data.len();
        match nu {
            NurbKind::Bezier(bezts) => {
                for (i, bezt) in bezts.iter().enumerate().filter(|(_, b)| b.hide == 0) {
                    let tx = bezt_select_to_transform_triple_flag(bezt, handle_mode);
                    for part in 0..3 {
                        let selected = tx & (1 << part) != 0;
                        if !is_prop_edit && !selected {
                            continue;
                        }
                        t.data.push(TransData {
                            nurb: ni,
                            index: i,
                            part,
                            iloc: bezt.vec[part],
                            center: bezt.vec[1],
                            flag: (if selected { TD_SELECTED } else { 0 }) | TD_BEZTRIPLE,
                            dist: 0.0,
                            ival_radius: bezt.radius,
                            ival_tilt: bezt.tilt,
                            handle_flags: Some([bezt.h1, bezt.h2]),
                        });
                    }
                }
            }
            NurbKind::Points { bp, .. } => {
                for (i, p) in bp.iter().enumerate().filter(|(_, p)| p.hide == 0) {
                    let selected = p.f1 & SELECT != 0;
                    if !is_prop_edit && !selected {
                        continue;
                    }
                    let loc = [p.vec[0], p.vec[1], p.vec[2]];
                    t.data.push(TransData {
                        nurb: ni,
                        index: i,
                        part: 1,
                        iloc: loc,
                        center: loc,
                        flag: if selected { TD_SELECTED } else { 0 },
                        dist: 0.0,
                        ival_radius: p.radius,
                        ival_tilt: p.tilt,
                        handle_flags: None,
                    });
                }
            }
        }
        if is_prop_connected && t.data.len() > start {
            let cyclic = matches!(nu, NurbKind::Points { cyclic_u: true, .. });
            calc_distance_curve_verts(&mut t.data[start..], cyclic);
        }
    }
    true
}

/// `recalcData_curve`: flush positions, convert selected auto handles to
/// aligned, and clamp 2D curves to the XY plane. Returns geometry-tag flag.
pub fn recalc_data_curve(t: &TransInfo, cu: &mut Curve, new_locs: &[[f32; 3]]) -> bool {
    for (td, loc) in t.data.iter().zip(new_locs.iter()) {
        let mut loc = *loc;
        if cu.is_2d {
            loc[2] = 0.0;
        }
        match cu.nurbs.get_mut(td.nurb) {
            Some(NurbKind::Bezier(bezts)) => {
                if let Some(bezt) = bezts.get_mut(td.index) {
                    bezt.vec[td.part] = loc;
                }
            }
            Some(NurbKind::Points { bp, .. }) => {
                if let Some(p) = bp.get_mut(td.index) {
                    p.vec[0] = loc[0];
                    p.vec[1] = loc[1];
                    p.vec[2] = loc[2];
                }
            }
            None => {}
        }
    }
    for nu in cu.nurbs.iter_mut() {
        if let NurbKind::Bezier(bezts) = nu {
            for bezt in bezts.iter_mut() {
                if bezt.f1 & SELECT != 0 && matches!(bezt.h1, hd::AUTO | hd::AUTO_ANIM) {
                    bezt.h1 = hd::ALIGN;
                }
                if bezt.f3 & SELECT != 0 && matches!(bezt.h2, hd::AUTO | hd::AUTO_ANIM) {
                    bezt.h2 = hd::ALIGN;
                }
            }
        }
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_CURVE: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Curve",
    flags: tflag::T_EDIT | tflag::T_POINTS,
    has_aftertrans: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> Curve {
        Curve {
            is_2d: false,
            nurbs: vec![NurbKind::Bezier(vec![
                BezTriple {
                    vec: [[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
                    f2: SELECT,
                    h1: hd::AUTO,
                    h2: hd::ALIGN,
                    ..Default::default()
                },
                BezTriple {
                    vec: [[2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [4.0, 0.0, 0.0]],
                    h1: hd::FREE,
                    h2: hd::FREE,
                    ..Default::default()
                },
            ])],
        }
    }

    #[test]
    fn auto_aligned_handles_follow_knot() {
        let cu = curve();
        if let NurbKind::Bezier(b) = &cu.nurbs[0] {
            assert_eq!(
                bezt_select_to_transform_triple_flag(&b[0], HandleTestMode::KnotOrEach),
                SEL_F1 | SEL_F2 | SEL_F3
            );
        }
        let mut t = TransInfo::default();
        assert!(create_trans_curve_verts(&mut t, &cu));
        assert_eq!(t.data.len(), 3);
        assert_eq!(t.data_len_all_pt, 1);
    }

    #[test]
    fn recalc_converts_auto_to_align() {
        let mut cu = curve();
        if let NurbKind::Bezier(b) = &mut cu.nurbs[0] {
            b[0].f1 = SELECT;
        }
        let t = TransInfo::default();
        assert!(recalc_data_curve(&t, &mut cu, &[]));
        if let NurbKind::Bezier(b) = &cu.nurbs[0] {
            assert_eq!(b[0].h1, hd::ALIGN);
        }
    }

    #[test]
    fn connected_distances() {
        let mut data: Vec<TransData> = (0..4)
            .map(|i| TransData {
                nurb: 0,
                index: i,
                part: 1,
                iloc: [i as f32, 0.0, 0.0],
                center: [i as f32, 0.0, 0.0],
                flag: if i == 0 { TD_SELECTED } else { 0 },
                dist: 0.0,
                ival_radius: 0.0,
                ival_tilt: 0.0,
                handle_flags: None,
            })
            .collect();
        calc_distance_curve_verts(&mut data, false);
        assert_eq!(data[3].dist, 3.0);
    }
}

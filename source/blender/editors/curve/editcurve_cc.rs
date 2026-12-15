// Legacy curve/surface edit-mode operators (`editcurve.cc`).
//
// The editing operations are implemented over stand-in
// `Nurb`/`BezTriple`/`BPoint` values in an [`EditCurve`]: selection
// state, hide/reveal, smoothing, subdivide, duplicate/separate/split,
// delete/dissolve/decimate, extrude, vertex-add, cyclic toggle,
// make-segment merging, spin, direction switch, spline/handle type
// conversion, key-index (shape-key) tracking and texture-space
// matching. Multi-object iteration, depsgraph tagging, notifiers and
// object creation are returned as [`EditAction`]s; BKE helpers
// (handles, knots, type conversion, decimation) are approximated
// locally as noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve.cc";
pub const ORIGINAL_LINES: u32 = 7264;
pub const STATUS: &str = "written-partial: shape-key/hook/vertex-parent remapping and \
    animation-path rewriting reduced to key-index + path rename helpers, BKE handle/knot/\
    type-convert/decimate approximated, separate/spin/make-segment view and object \
    creation recorded as actions, multi-object/depsgraph execution recorded as actions";

use std::collections::HashMap;

pub const SELECT: u8 = 1;
pub const CU_POLY: i32 = 0;
pub const CU_BEZIER: i32 = 1;
pub const CU_NURBS: i32 = 4;
pub const CU_SMOOTH: i32 = 1 << 0;
pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const CU_NURB_ENDPOINT: i32 = 1 << 1;
pub const CU_NURB_BEZIER: i32 = 1 << 2;
pub const CU_ACT_NONE: i32 = -1;
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
pub const HD_AUTO_ANIM: u8 = 4;
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;

pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: Vec3) -> Vec3 {
    let l = len(a);
    if l < 1e-8 {
        [0.0; 3]
    } else {
        scale(a, 1.0 / l)
    }
}
fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3],
    pub h1: u8,
    pub h2: u8,
    pub flags: [u8; 3],
    pub hide: bool,
    pub radius: f32,
    pub weight: f32,
    pub tilt: f32,
}
impl Default for BezTriple {
    fn default() -> Self {
        Self {
            vec: [[0.0; 3]; 3],
            h1: HD_FREE,
            h2: HD_FREE,
            flags: [0; 3],
            hide: false,
            radius: 1.0,
            weight: 1.0,
            tilt: 0.0,
        }
    }
}
impl BezTriple {
    pub fn center_selected(&self) -> bool {
        self.flags[1] & SELECT != 0
    }
    /// `BEZT_ISSEL_ANY_HIDDENHANDLES` with handles shown/hidden.
    pub fn selected_any(&self, handles_visible: bool) -> bool {
        if handles_visible {
            self.flags.iter().any(|f| f & SELECT != 0)
        } else {
            self.center_selected()
        }
    }
    pub fn set_selected(&mut self, sel: bool) {
        for f in &mut self.flags {
            if sel {
                *f |= SELECT;
            } else {
                *f &= !SELECT;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub flag: u8,
    pub hide: bool,
    pub radius: f32,
    pub weight: f32,
    pub tilt: f32,
}
impl Default for BPoint {
    fn default() -> Self {
        Self { vec: [0.0, 0.0, 0.0, 1.0], flag: 0, hide: false, radius: 1.0, weight: 1.0, tilt: 0.0 }
    }
}
impl BPoint {
    pub fn selected(&self) -> bool {
        self.flag & SELECT != 0
    }
    pub fn co(&self) -> Vec3 {
        [self.vec[0], self.vec[1], self.vec[2]]
    }
    pub fn set_co(&mut self, co: Vec3) {
        self.vec[0] = co[0];
        self.vec[1] = co[1];
        self.vec[2] = co[2];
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
    pub hide: bool,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
    pub knotsu: Vec<f32>,
    pub knotsv: Vec<f32>,
}
impl Nurb {
    pub fn new_bezier(points: Vec<BezTriple>) -> Self {
        let pntsu = points.len();
        Self {
            nurb_type: CU_BEZIER,
            flag: CU_SMOOTH,
            flagu: 0,
            flagv: 0,
            pntsu,
            pntsv: 0,
            orderu: 0,
            orderv: 0,
            resolu: 12,
            resolv: 4,
            hide: false,
            bezt: points,
            bp: Vec::new(),
            knotsu: Vec::new(),
            knotsv: Vec::new(),
        }
    }
    pub fn new_bp(nurb_type: i32, pntsu: usize, pntsv: usize, points: Vec<BPoint>) -> Self {
        Self {
            nurb_type,
            flag: CU_SMOOTH,
            flagu: 0,
            flagv: 0,
            pntsu,
            pntsv,
            orderu: 4.min(pntsu.max(1)),
            orderv: if pntsv > 1 { 4.min(pntsv) } else { 1 },
            resolu: 12,
            resolv: 4,
            hide: false,
            bezt: Vec::new(),
            bp: points,
            knotsu: Vec::new(),
            knotsv: Vec::new(),
        }
    }
    pub fn is_bezier(&self) -> bool {
        self.nurb_type == CU_BEZIER
    }
    pub fn point_count(&self) -> usize {
        if self.is_bezier() {
            self.bezt.len()
        } else {
            self.pntsu * self.pntsv
        }
    }
    pub fn cyclic_u(&self) -> bool {
        self.flagu & CU_NURB_CYCLIC != 0
    }
    pub fn cyclic_v(&self) -> bool {
        self.flagv & CU_NURB_CYCLIC != 0
    }
    /// Any selected point (`ED_curve_nurb_select_check`, handles shown).
    pub fn any_selected(&self, handles_visible: bool) -> bool {
        if self.is_bezier() {
            self.bezt.iter().any(|b| b.selected_any(handles_visible))
        } else {
            self.bp.iter().any(|b| b.selected())
        }
    }
    pub fn deselect_all(&mut self) {
        for b in &mut self.bezt {
            b.set_selected(false);
        }
        for b in &mut self.bp {
            b.flag &= !SELECT;
        }
    }
    pub fn recalc_knots(&mut self) {
        self.knotsu = knot_calc(self.pntsu, self.orderu, self.flagu);
        self.knotsv = knot_calc(self.pntsv, self.orderv, self.flagv);
    }
}

/// Uniform/endpoint/bezier knot vector (approximation of BKE calc).
pub fn knot_calc(pnts: usize, order: usize, flag: i32) -> Vec<f32> {
    if pnts == 0 || order == 0 {
        return Vec::new();
    }
    let total = pnts + order;
    let mut knots = vec![0.0f32; total];
    if flag & CU_NURB_BEZIER != 0 && order > 1 {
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
                (pnts + 1).saturating_sub(order) as f32
            } else {
                (i + 1 - order) as f32
            };
        }
    } else {
        for (i, k) in knots.iter_mut().enumerate() {
            *k = i as f32;
        }
    }
    knots
}

/// Auto-handle recalculation (approximation of `BKE_nurb_handles_calc`).
pub fn nurb_handles_calc(nu: &mut Nurb) {
    let n = nu.bezt.len();
    if n == 0 {
        return;
    }
    let cyclic = nu.cyclic_u();
    let centers: Vec<Vec3> = nu.bezt.iter().map(|b| b.vec[1]).collect();
    for i in 0..n {
        let prev = if i > 0 { centers[i - 1] } else if cyclic { centers[n - 1] } else { centers[i] };
        let next = if i + 1 < n { centers[i + 1] } else if cyclic { centers[0] } else { centers[i] };
        let bezt = &mut nu.bezt[i];
        let dir = normalize(sub(next, prev));
        if dir == [0.0; 3] {
            continue;
        }
        if bezt.h1 == HD_AUTO {
            bezt.vec[0] = sub(centers[i], scale(dir, (len(sub(centers[i], prev)) / 3.0).max(0.1)));
        }
        if bezt.h2 == HD_AUTO {
            bezt.vec[2] = add(centers[i], scale(dir, (len(sub(next, centers[i])) / 3.0).max(0.1)));
        }
        if bezt.h1 == HD_VECT {
            bezt.vec[0] = lerp3(centers[i], prev, 1.0 / 3.0);
        }
        if bezt.h2 == HD_VECT {
            bezt.vec[2] = lerp3(centers[i], next, 1.0 / 3.0);
        }
    }
}

/// Edit-mode curve state (`EditNurb` + `Curve` active indices).
#[derive(Clone, Debug, PartialEq)]
pub struct EditCurve {
    pub nurbs: Vec<Nurb>,
    pub actnu: i32,
    pub actvert: i32,
    pub is_surface: bool,
    pub is_2d: bool,
    pub resolu: i32,
    /// Shape-key index map: (nurb, point, is_bezier) -> original index.
    pub key_index: HashMap<(usize, usize, bool), i32>,
}
impl Default for EditCurve {
    fn default() -> Self {
        Self {
            nurbs: Vec::new(),
            actnu: CU_ACT_NONE,
            actvert: CU_ACT_NONE,
            is_surface: false,
            is_2d: false,
            resolu: 12,
            key_index: HashMap::new(),
        }
    }
}
impl EditCurve {
    pub fn any_selected(&self, handles_visible: bool) -> bool {
        self.nurbs.iter().any(|nu| nu.any_selected(handles_visible))
    }
    pub fn validate_active(&mut self) {
        if self.actnu < 0 || self.actnu as usize >= self.nurbs.len() {
            self.actnu = CU_ACT_NONE;
            self.actvert = CU_ACT_NONE;
            return;
        }
        let count = self.nurbs[self.actnu as usize].pntsu as i32;
        if self.actvert >= count {
            self.actvert = CU_ACT_NONE;
        }
    }
}

/// Side effects recorded for the caller (depsgraph/notifiers/objects).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditAction {
    TagGeometry,
    TagSelect,
    NotifyGeometryData,
    NotifyGeometrySelect,
    NotifyKeys,
    UpdateAnimPaths,
    CreateSeparateObject,
    ReportWarning(&'static str),
    ReportError(&'static str),
}
pub fn finished_actions() -> Vec<EditAction> {
    vec![EditAction::TagGeometry, EditAction::NotifyGeometryData]
}

/// Operator result: finished/cancelled plus recorded actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpResult {
    pub finished: bool,
    pub actions: Vec<EditAction>,
}
impl OpResult {
    pub fn finished() -> Self {
        Self { finished: true, actions: finished_actions() }
    }
    pub fn cancelled() -> Self {
        Self { finished: false, actions: Vec::new() }
    }
}

// ---------------------------------------------------------------------
// Key index (shape keys) — init/get/pop/delete/update/swap/switch.
// ---------------------------------------------------------------------

/// `init_editNurb_keyIndex`: assign sequential original indices.
pub fn init_key_index(ec: &mut EditCurve) {
    ec.key_index.clear();
    let mut index = 0i32;
    for (ni, nu) in ec.nurbs.iter().enumerate() {
        let is_bezt = nu.is_bezier();
        for pi in 0..nu.point_count() {
            ec.key_index.insert((ni, pi, is_bezt), index);
            index += 1;
        }
    }
}
pub fn get_key_index(ec: &EditCurve, nurb: usize, point: usize, is_bezt: bool) -> Option<i32> {
    ec.key_index.get(&(nurb, point, is_bezt)).copied()
}
pub fn pop_key_index(ec: &mut EditCurve, nurb: usize, point: usize, is_bezt: bool) -> Option<i32> {
    ec.key_index.remove(&(nurb, point, is_bezt))
}
/// Delete entries for one nurb, shifting later nurb indices down.
pub fn key_index_delete_nurb(ec: &mut EditCurve, nurb: usize) {
    let mut new_map = HashMap::new();
    for ((ni, pi, b), v) in ec.key_index.drain() {
        if ni == nurb {
            continue;
        }
        let ni = if ni > nurb { ni - 1 } else { ni };
        new_map.insert((ni, pi, b), v);
    }
    ec.key_index = new_map;
}
/// Remap point indices within a nurb after an edit (`keyIndex_updateCV`):
/// `mapping[old] = new or None (deleted)`.
pub fn key_index_remap_points(
    ec: &mut EditCurve,
    nurb: usize,
    is_bezt: bool,
    mapping: &[Option<usize>],
) {
    let mut new_map = HashMap::new();
    for ((ni, pi, b), v) in ec.key_index.drain() {
        if ni == nurb && b == is_bezt {
            if let Some(Some(new_pi)) = mapping.get(pi) {
                new_map.insert((ni, *new_pi, b), v);
            }
        } else {
            new_map.insert((ni, pi, b), v);
        }
    }
    ec.key_index = new_map;
}
pub fn key_index_swap(
    ec: &mut EditCurve,
    a: (usize, usize, bool),
    b: (usize, usize, bool),
) {
    let va = ec.key_index.remove(&a);
    let vb = ec.key_index.remove(&b);
    if let Some(v) = va {
        ec.key_index.insert(b, v);
    }
    if let Some(v) = vb {
        ec.key_index.insert(a, v);
    }
}
/// `keyIndex_switchDirection`: reverse point order of one nurb
/// (surface rows reversed per row when `pntsv > 1` handled by caller
/// reversing the whole array for curves).
pub fn key_index_switch_direction(ec: &mut EditCurve, nurb: usize) {
    let Some(nu) = ec.nurbs.get(nurb) else { return };
    let (count, is_bezt) = (nu.point_count(), nu.is_bezier());
    let mapping: Vec<Option<usize>> =
        (0..count).map(|i| Some(count - 1 - i)).collect();
    key_index_remap_points(ec, nurb, is_bezt, &mapping);
}
/// `ED_curve_keyindex_hash_duplicate`.
pub fn key_index_duplicate(ec: &EditCurve) -> HashMap<(usize, usize, bool), i32> {
    ec.key_index.clone()
}

/// Shape-key coordinate packing: BezTriple <-> 9 floats, BPoint <-> 4.
pub fn bezt_to_key(bezt: &BezTriple) -> [f32; 9] {
    let mut key = [0.0; 9];
    for i in 0..3 {
        key[i * 3..i * 3 + 3].copy_from_slice(&bezt.vec[i]);
    }
    key
}
pub fn key_to_bezt(key: &[f32; 9], bezt: &mut BezTriple) {
    for i in 0..3 {
        bezt.vec[i].copy_from_slice(&key[i * 3..i * 3 + 3]);
    }
}
/// Reverse per-point key chunks when a spline switches direction
/// (`keyData_switchDirectionNurb` / `switch_keys_direction`).
pub fn switch_keys_direction(keys: &mut [f32], point_count: usize, floats_per_point: usize) {
    if point_count == 0 || floats_per_point == 0 {
        return;
    }
    let mut chunks: Vec<Vec<f32>> = keys
        .chunks(floats_per_point)
        .take(point_count)
        .map(|c| c.to_vec())
        .collect();
    chunks.reverse();
    for (i, chunk) in chunks.iter().enumerate() {
        keys[i * floats_per_point..(i + 1) * floats_per_point].copy_from_slice(chunk);
    }
}
/// Rename a spline index inside an RNA animation path
/// (`fcurve_path_rename` reduction): `splines[2].points` style paths.
pub fn rename_spline_in_path(path: &str, old_index: usize, new_index: usize) -> Option<String> {
    let needle = format!("[{}]", old_index);
    let pos = path.find(&needle)?;
    Some(format!("{}[{}]{}", &path[..pos], new_index, &path[pos + needle.len()..]))
}

// ---------------------------------------------------------------------
// Flag transforms (translate / rotate / weight).
// ---------------------------------------------------------------------

/// `ed_editnurb_translate_flag`: move selected points (and handles).
pub fn translate_flag(ec: &mut EditCurve, vec: Vec3) {
    let vec = if ec.is_2d { [vec[0], vec[1], 0.0] } else { vec };
    for nu in &mut ec.nurbs {
        for bezt in &mut nu.bezt {
            if bezt.center_selected() {
                for v in &mut bezt.vec {
                    *v = add(*v, vec);
                }
            } else {
                if bezt.flags[0] & SELECT != 0 {
                    bezt.vec[0] = add(bezt.vec[0], vec);
                }
                if bezt.flags[2] & SELECT != 0 {
                    bezt.vec[2] = add(bezt.vec[2], vec);
                }
            }
        }
        for bp in &mut nu.bp {
            if bp.selected() {
                let co = add(bp.co(), vec);
                bp.set_co(co);
            }
        }
    }
}

/// `rotateflagNurb`: apply 3x3 matrix about `cent` to selected points.
pub fn rotate_flag(ec: &mut EditCurve, cent: Vec3, mat: &[[f32; 3]; 3]) {
    let apply = |p: Vec3| -> Vec3 {
        let v = sub(p, cent);
        add(
            cent,
            [
                mat[0][0] * v[0] + mat[0][1] * v[1] + mat[0][2] * v[2],
                mat[1][0] * v[0] + mat[1][1] * v[1] + mat[1][2] * v[2],
                mat[2][0] * v[0] + mat[2][1] * v[1] + mat[2][2] * v[2],
            ],
        )
    };
    for nu in &mut ec.nurbs {
        for bezt in &mut nu.bezt {
            if bezt.center_selected() {
                for v in &mut bezt.vec {
                    *v = apply(*v);
                }
            }
        }
        for bp in &mut nu.bp {
            if bp.selected() {
                let co = apply(bp.co());
                bp.set_co(co);
            }
        }
    }
}

/// `weightflagNurb`: multiply selected BPoint weights (`vec[3]`).
pub fn weight_flag(ec: &mut EditCurve, factor: f32) {
    for nu in &mut ec.nurbs {
        for bp in &mut nu.bp {
            if bp.selected() {
                bp.vec[3] *= factor;
            }
        }
    }
}

// ---------------------------------------------------------------------
// Simple selected-point operators.
// ---------------------------------------------------------------------

pub fn set_goal_weight(ec: &mut EditCurve, weight: f32) -> OpResult {
    for nu in &mut ec.nurbs {
        for bezt in &mut nu.bezt {
            if bezt.center_selected() {
                bezt.weight = weight;
            }
        }
        for bp in &mut nu.bp {
            if bp.selected() {
                bp.weight = weight;
            }
        }
    }
    OpResult::finished()
}

pub fn set_radius(ec: &mut EditCurve, radius: f32, shape_key_locked: bool) -> OpResult {
    if shape_key_locked {
        return OpResult::cancelled();
    }
    for nu in &mut ec.nurbs {
        for bezt in &mut nu.bezt {
            if bezt.center_selected() {
                bezt.radius = radius;
            }
        }
        for bp in &mut nu.bp {
            if bp.selected() {
                bp.radius = radius;
            }
        }
    }
    OpResult::finished()
}

pub fn clear_tilt(ec: &mut EditCurve, handles_visible: bool, shape_key_locked: bool) -> OpResult {
    if shape_key_locked || !ec.any_selected(handles_visible) {
        return OpResult::cancelled();
    }
    for nu in &mut ec.nurbs {
        for bezt in &mut nu.bezt {
            if bezt.selected_any(handles_visible) {
                bezt.tilt = 0.0;
            }
        }
        for bp in &mut nu.bp {
            if bp.selected() {
                bp.tilt = 0.0;
            }
        }
    }
    OpResult::finished()
}

/// Shade smooth/flat on selected splines (curve objects only).
pub fn shade_smooth(ec: &mut EditCurve, smooth: bool, handles_visible: bool) -> OpResult {
    if ec.is_surface {
        return OpResult::cancelled();
    }
    for nu in &mut ec.nurbs {
        if nu.any_selected(handles_visible) {
            if smooth {
                nu.flag |= CU_SMOOTH;
            } else {
                nu.flag &= !CU_SMOOTH;
            }
        }
    }
    OpResult::finished()
}

/// Hide (un)selected points; a fully hidden nurb gets `hide` set.
pub fn hide(ec: &mut EditCurve, unselected: bool, handles_visible: bool) -> OpResult {
    if !unselected && !ec.any_selected(handles_visible) {
        return OpResult::finished(); // original skips object, still FINISHED
    }
    for nu in &mut ec.nurbs {
        let mut hidden = 0usize;
        if nu.is_bezier() {
            for bezt in &mut nu.bezt {
                let sel = bezt.selected_any(handles_visible);
                if sel != unselected {
                    bezt.set_selected(false);
                    bezt.hide = true;
                }
                if bezt.hide {
                    hidden += 1;
                }
            }
            if hidden == nu.pntsu && nu.pntsu > 0 {
                nu.hide = true;
            }
        } else {
            for bp in &mut nu.bp {
                if bp.selected() != unselected {
                    bp.flag &= !SELECT;
                    bp.hide = true;
                }
                if bp.hide {
                    hidden += 1;
                }
            }
            if hidden == nu.point_count() && hidden > 0 {
                nu.hide = true;
            }
        }
    }
    ec.validate_active();
    OpResult {
        finished: true,
        actions: vec![EditAction::TagGeometry, EditAction::NotifyGeometrySelect],
    }
}

/// Reveal hidden points, optionally selecting them.
pub fn reveal(ec: &mut EditCurve, select: bool) -> OpResult {
    let mut changed = false;
    for nu in &mut ec.nurbs {
        nu.hide = false;
        for bezt in &mut nu.bezt {
            if bezt.hide {
                bezt.set_selected(select);
                bezt.hide = false;
                changed = true;
            }
        }
        for bp in &mut nu.bp {
            if bp.hide {
                if select {
                    bp.flag |= SELECT;
                } else {
                    bp.flag &= !SELECT;
                }
                bp.hide = false;
                changed = true;
            }
        }
    }
    if changed {
        OpResult {
            finished: true,
            actions: vec![EditAction::TagGeometry, EditAction::NotifyGeometrySelect],
        }
    } else {
        OpResult::cancelled()
    }
}

/// Smooth positions: selected interior points move 1/6 toward the
/// neighbor midpoint (handles move with the center).
pub fn smooth(ec: &mut EditCurve, shape_key_locked: bool) -> OpResult {
    if shape_key_locked {
        return OpResult::cancelled();
    }
    let factor = 1.0 / 6.0;
    for nu in &mut ec.nurbs {
        if nu.is_bezier() && nu.bezt.len() > 2 {
            let orig = nu.bezt.clone();
            let n = orig.len();
            let range: Vec<usize> = if nu.cyclic_u() {
                (0..n).collect()
            } else {
                (1..n - 1).collect()
            };
            let mut changed = false;
            for a in range {
                if orig[a].center_selected() {
                    let prev = orig[(a + n - 1) % n].vec[1];
                    let next = orig[(a + 1) % n].vec[1];
                    let mid = scale(add(prev, next), 0.5);
                    let offset = scale(sub(mid, orig[a].vec[1]), factor);
                    for v in &mut nu.bezt[a].vec {
                        *v = add(*v, offset);
                    }
                    changed = true;
                }
            }
            if changed {
                nurb_handles_calc(nu);
            }
        } else if !nu.is_bezier() && nu.pntsv <= 1 && nu.bp.len() > 2 {
            let orig = nu.bp.clone();
            let n = orig.len();
            let range: Vec<usize> = if nu.cyclic_u() {
                (0..n).collect()
            } else {
                (1..n - 1).collect()
            };
            for a in range {
                if orig[a].selected() {
                    let mid = scale(add(orig[(a + n - 1) % n].co(), orig[(a + 1) % n].co()), 0.5);
                    let offset = scale(sub(mid, orig[a].co()), factor);
                    let co = add(nu.bp[a].co(), offset);
                    nu.bp[a].set_co(co);
                }
            }
        }
    }
    OpResult::finished()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmoothValue {
    Weight,
    Radius,
    Tilt,
}

/// `curve_smooth_value`: selected values become the neighbor average
/// (endpoints of open splines keep their value unless cyclic).
pub fn smooth_value(ec: &mut EditCurve, kind: SmoothValue) -> OpResult {
    for nu in &mut ec.nurbs {
        if nu.is_bezier() {
            let orig: Vec<f32> = nu
                .bezt
                .iter()
                .map(|b| match kind {
                    SmoothValue::Weight => b.weight,
                    SmoothValue::Radius => b.radius,
                    SmoothValue::Tilt => b.tilt,
                })
                .collect();
            let n = orig.len();
            if n < 3 {
                continue;
            }
            for a in 0..n {
                if !nu.bezt[a].center_selected() {
                    continue;
                }
                if !nu.cyclic_u() && (a == 0 || a == n - 1) {
                    continue;
                }
                let avg = (orig[(a + n - 1) % n] + orig[(a + 1) % n]) * 0.5;
                match kind {
                    SmoothValue::Weight => nu.bezt[a].weight = avg,
                    SmoothValue::Radius => nu.bezt[a].radius = avg,
                    SmoothValue::Tilt => nu.bezt[a].tilt = avg,
                }
            }
        } else if nu.pntsv <= 1 {
            let orig: Vec<f32> = nu
                .bp
                .iter()
                .map(|b| match kind {
                    SmoothValue::Weight => b.weight,
                    SmoothValue::Radius => b.radius,
                    SmoothValue::Tilt => b.tilt,
                })
                .collect();
            let n = orig.len();
            if n < 3 {
                continue;
            }
            for a in 0..n {
                if !nu.bp[a].selected() || (!nu.cyclic_u() && (a == 0 || a == n - 1)) {
                    continue;
                }
                let avg = (orig[(a + n - 1) % n] + orig[(a + 1) % n]) * 0.5;
                match kind {
                    SmoothValue::Weight => nu.bp[a].weight = avg,
                    SmoothValue::Radius => nu.bp[a].radius = avg,
                    SmoothValue::Tilt => nu.bp[a].tilt = avg,
                }
            }
        }
    }
    OpResult::finished()
}

/// Switch direction of selected splines (`BKE_nurb_direction_switch`):
/// reverse points, swap handles, reverse knots, fix active vertex.
pub fn switch_direction(ec: &mut EditCurve, handles_visible: bool) -> OpResult {
    if !ec.any_selected(handles_visible) {
        return OpResult::finished();
    }
    for (i, nu) in ec.nurbs.iter_mut().enumerate() {
        if !nu.any_selected(handles_visible) {
            continue;
        }
        if nu.is_bezier() {
            nu.bezt.reverse();
            for bezt in &mut nu.bezt {
                bezt.vec.swap(0, 2);
                std::mem::swap(&mut bezt.h1, &mut bezt.h2);
                bezt.flags.swap(0, 2);
                bezt.tilt = -bezt.tilt;
            }
        } else if nu.pntsv <= 1 {
            nu.bp.reverse();
            for bp in &mut nu.bp {
                bp.tilt = -bp.tilt;
            }
        } else {
            // Surface: reverse U within each V row.
            for row in 0..nu.pntsv {
                let start = row * nu.pntsu;
                nu.bp[start..start + nu.pntsu].reverse();
            }
        }
        nu.knotsu = reversed_knots(&nu.knotsu);
        if i as i32 == ec.actnu && ec.actvert != CU_ACT_NONE {
            ec.actvert = nu.pntsu as i32 - 1 - ec.actvert;
        }
    }
    let mut result = OpResult::finished();
    result.actions.push(EditAction::UpdateAnimPaths);
    result
}
fn reversed_knots(knots: &[f32]) -> Vec<f32> {
    if knots.is_empty() {
        return Vec::new();
    }
    let max = *knots.last().unwrap();
    knots.iter().rev().map(|k| max - k).collect()
}

/// Convert a spline's type (`BKE_nurb_type_convert` approximation).
/// Returns false with an error message when conversion is impossible
/// (surface splines, too few points for NURBS order).
pub fn nurb_type_convert(nu: &mut Nurb, new_type: i32, use_handles: bool) -> Result<bool, &'static str> {
    if nu.nurb_type == new_type {
        return Ok(false);
    }
    if nu.pntsv > 1 {
        return Err("Cannot convert surface spline type");
    }
    match (nu.nurb_type, new_type) {
        (CU_BEZIER, CU_POLY) | (CU_BEZIER, CU_NURBS) => {
            let mut bps = Vec::new();
            for bezt in &nu.bezt {
                if use_handles && new_type == CU_POLY {
                    // Handles become poly points too.
                    for (i, v) in bezt.vec.iter().enumerate() {
                        bps.push(BPoint {
                            vec: [v[0], v[1], v[2], 1.0],
                            flag: bezt.flags[i],
                            hide: bezt.hide,
                            radius: bezt.radius,
                            weight: bezt.weight,
                            tilt: bezt.tilt,
                        });
                    }
                } else {
                    bps.push(BPoint {
                        vec: [bezt.vec[1][0], bezt.vec[1][1], bezt.vec[1][2], 1.0],
                        flag: bezt.flags[1],
                        hide: bezt.hide,
                        radius: bezt.radius,
                        weight: bezt.weight,
                        tilt: bezt.tilt,
                    });
                }
            }
            nu.bp = bps;
            nu.bezt = Vec::new();
            nu.pntsu = nu.bp.len();
            nu.pntsv = 1;
            nu.orderu = if new_type == CU_NURBS { 4.min(nu.pntsu.max(1)) } else { 1 };
            nu.orderv = 1;
            nu.nurb_type = new_type;
            nu.recalc_knots();
            Ok(true)
        }
        (CU_POLY, CU_BEZIER) | (CU_NURBS, CU_BEZIER) => {
            nu.bezt = nu
                .bp
                .iter()
                .map(|bp| BezTriple {
                    vec: [bp.co(), bp.co(), bp.co()],
                    h1: HD_AUTO,
                    h2: HD_AUTO,
                    flags: [bp.flag; 3],
                    hide: bp.hide,
                    radius: bp.radius,
                    weight: bp.weight,
                    tilt: bp.tilt,
                })
                .collect();
            nu.bp = Vec::new();
            nu.pntsu = nu.bezt.len();
            nu.pntsv = 0;
            nu.nurb_type = CU_BEZIER;
            nurb_handles_calc(nu);
            Ok(true)
        }
        (CU_POLY, CU_NURBS) | (CU_NURBS, CU_POLY) => {
            nu.nurb_type = new_type;
            nu.orderu = if new_type == CU_NURBS { 4.min(nu.pntsu.max(1)) } else { 1 };
            nu.recalc_knots();
            Ok(true)
        }
        _ => Err("Unsupported spline type conversion"),
    }
}

pub fn set_spline_type(
    ec: &mut EditCurve,
    new_type: i32,
    use_handles: bool,
    handles_visible: bool,
) -> OpResult {
    let mut changed = false;
    let mut changed_size = false;
    let mut actions = Vec::new();
    for nu in &mut ec.nurbs {
        if nu.any_selected(handles_visible) {
            let prev_pntsu = nu.pntsu;
            match nurb_type_convert(nu, new_type, use_handles) {
                Ok(true) => {
                    changed = true;
                    if nu.pntsu != prev_pntsu {
                        changed_size = true;
                    }
                }
                Ok(false) => {}
                Err(msg) => actions.push(EditAction::ReportError(msg)),
            }
        }
    }
    if changed {
        if changed_size {
            ec.actvert = CU_ACT_NONE;
        }
        actions.push(EditAction::UpdateAnimPaths);
        actions.extend(finished_actions());
        OpResult { finished: true, actions }
    } else {
        OpResult { finished: false, actions }
    }
}

/// Handle type enum values from the operator menu (note the remapping:
/// 5 = aligned, 6 = free, 3 = toggle free/align).
pub fn set_handle_type(ec: &mut EditCurve, menu_value: i32, handles_visible: bool) -> OpResult {
    if !ec.any_selected(handles_visible) {
        return OpResult::finished();
    }
    for nu in &mut ec.nurbs {
        let mut changed = false;
        for bezt in &mut nu.bezt {
            let apply_left = if handles_visible {
                bezt.flags[0] & SELECT != 0 || bezt.center_selected()
            } else {
                bezt.center_selected()
            };
            let apply_right = if handles_visible {
                bezt.flags[2] & SELECT != 0 || bezt.center_selected()
            } else {
                bezt.center_selected()
            };
            let map = |current: u8| -> u8 {
                match menu_value {
                    1 => HD_AUTO,
                    2 => HD_VECT,
                    5 => HD_ALIGN,
                    6 => HD_FREE,
                    3 => {
                        if current == HD_ALIGN || current == HD_ALIGN_DOUBLESIDE {
                            HD_FREE
                        } else {
                            HD_ALIGN
                        }
                    }
                    _ => current,
                }
            };
            if apply_left {
                bezt.h1 = map(bezt.h1);
                changed = true;
            }
            if apply_right {
                bezt.h2 = map(bezt.h2);
                changed = true;
            }
        }
        if changed {
            nurb_handles_calc(nu);
        }
    }
    OpResult::finished()
}

/// Recalculate handle direction (normals make consistent): align
/// handles along the neighbor chord; optionally reset handle length
/// to 1/3 of adjacent segments.
pub fn normals_make_consistent(
    ec: &mut EditCurve,
    calc_length: bool,
    handles_visible: bool,
) -> OpResult {
    for nu in &mut ec.nurbs {
        if !nu.is_bezier() || !nu.any_selected(handles_visible) {
            continue;
        }
        let centers: Vec<Vec3> = nu.bezt.iter().map(|b| b.vec[1]).collect();
        let n = centers.len();
        let cyclic = nu.cyclic_u();
        for i in 0..n {
            if !nu.bezt[i].selected_any(handles_visible) {
                continue;
            }
            let prev = if i > 0 { centers[i - 1] } else if cyclic { centers[n - 1] } else { centers[i] };
            let next = if i + 1 < n { centers[i + 1] } else if cyclic { centers[0] } else { centers[i] };
            let dir = normalize(sub(next, prev));
            if dir == [0.0; 3] {
                continue;
            }
            let bezt = &mut nu.bezt[i];
            let len_l = if calc_length {
                len(sub(centers[i], prev)) / 3.0
            } else {
                len(sub(centers[i], bezt.vec[0]))
            };
            let len_r = if calc_length {
                len(sub(next, centers[i])) / 3.0
            } else {
                len(sub(bezt.vec[2], centers[i]))
            };
            bezt.vec[0] = sub(centers[i], scale(dir, len_l));
            bezt.vec[2] = add(centers[i], scale(dir, len_r));
            if bezt.h1 == HD_FREE {
                bezt.h1 = HD_ALIGN;
            }
            if bezt.h2 == HD_FREE {
                bezt.h2 = HD_ALIGN;
            }
        }
    }
    OpResult::finished()
}

// ---------------------------------------------------------------------
// Subdivide.
// ---------------------------------------------------------------------

fn cubic_split(p: [Vec3; 4], t: f32) -> ([Vec3; 4], [Vec3; 4]) {
    let a = lerp3(p[0], p[1], t);
    let b = lerp3(p[1], p[2], t);
    let c = lerp3(p[2], p[3], t);
    let d = lerp3(a, b, t);
    let e = lerp3(b, c, t);
    let f = lerp3(d, e, t);
    ([p[0], a, d, f], [f, e, c, p[3]])
}

fn interp_bpoint(a: &BPoint, b: &BPoint, t: f32) -> BPoint {
    let mut out = *a;
    for i in 0..4 {
        out.vec[i] = a.vec[i] + (b.vec[i] - a.vec[i]) * t;
    }
    out.radius = a.radius + (b.radius - a.radius) * t;
    out.weight = a.weight + (b.weight - a.weight) * t;
    out.tilt = a.tilt + (b.tilt - a.tilt) * t;
    out.flag |= SELECT;
    out
}

/// Subdivide selected segments into `number_cuts + 1` parts. A segment
/// counts as selected when both endpoints are selected.
pub fn subdivide(ec: &mut EditCurve, number_cuts: usize) -> OpResult {
    if number_cuts == 0 {
        return OpResult::cancelled();
    }
    let mut changed = false;
    for nu in &mut ec.nurbs {
        if nu.is_bezier() {
            let n = nu.bezt.len();
            if n < 2 {
                continue;
            }
            let orig = nu.bezt.clone();
            let cyclic = nu.cyclic_u();
            let seg_count = if cyclic { n } else { n - 1 };
            let mut out: Vec<BezTriple> = Vec::new();
            for i in 0..seg_count {
                let a = orig[i];
                let b = orig[(i + 1) % n];
                if a.center_selected() && b.center_selected() {
                    changed = true;
                    // Repeated de Casteljau splits at even fractions.
                    let mut pieces = vec![[a.vec[1], a.vec[2], b.vec[0], b.vec[1]]];
                    for cut in 1..=number_cuts {
                        let t = 1.0 / (number_cuts + 2 - cut) as f32;
                        let last = pieces.pop().unwrap();
                        let (left, right) = cubic_split(last, t);
                        pieces.push(left);
                        pieces.push(right);
                    }
                    let mut start = a;
                    start.vec[2] = pieces[0][1];
                    out.push(start);
                    for (pi, piece) in pieces.iter().enumerate().skip(1) {
                        let t = pi as f32 / (number_cuts + 1) as f32;
                        out.push(BezTriple {
                            vec: [piece[0], piece[0], piece[1]],
                            h1: HD_ALIGN,
                            h2: HD_ALIGN,
                            flags: [SELECT; 3],
                            hide: false,
                            radius: a.radius + (b.radius - a.radius) * t,
                            weight: a.weight + (b.weight - a.weight) * t,
                            tilt: a.tilt + (b.tilt - a.tilt) * t,
                        });
                        // Fix left handle from previous piece.
                        let prev_piece = pieces[pi - 1];
                        let last_idx = out.len() - 1;
                        out[last_idx].vec[0] = prev_piece[2];
                    }
                    if i + 1 == seg_count && !cyclic {
                        let mut end = b;
                        end.vec[0] = pieces.last().unwrap()[2];
                        out.push(end);
                    } else if cyclic && i + 1 == seg_count {
                        // Wrap segment: first point's left handle updated.
                        out[0].vec[0] = pieces.last().unwrap()[2];
                    }
                } else {
                    out.push(a);
                    if i + 1 == seg_count && !cyclic {
                        out.push(b);
                    }
                }
            }
            nu.bezt = out;
            nu.pntsu = nu.bezt.len();
        } else if nu.pntsv <= 1 {
            let n = nu.bp.len();
            if n < 2 {
                continue;
            }
            let orig = nu.bp.clone();
            let cyclic = nu.cyclic_u();
            let seg_count = if cyclic { n } else { n - 1 };
            let mut out = Vec::new();
            for i in 0..seg_count {
                let a = orig[i];
                let b = orig[(i + 1) % n];
                out.push(a);
                if a.selected() && b.selected() {
                    changed = true;
                    for cut in 1..=number_cuts {
                        out.push(interp_bpoint(&a, &b, cut as f32 / (number_cuts + 1) as f32));
                    }
                }
                if i + 1 == seg_count && !cyclic {
                    out.push(b);
                }
            }
            nu.bp = out;
            nu.pntsu = nu.bp.len();
            nu.recalc_knots();
        }
    }
    if changed {
        OpResult::finished()
    } else {
        OpResult::cancelled()
    }
}

// ---------------------------------------------------------------------
// Duplicate / separate / split.
// ---------------------------------------------------------------------

fn selected_runs(selected: &[bool], cyclic: bool) -> Vec<Vec<usize>> {
    let n = selected.len();
    let mut runs: Vec<Vec<usize>> = Vec::new();
    let mut i = 0;
    while i < n {
        if selected[i] {
            let start = i;
            while i < n && selected[i] {
                i += 1;
            }
            runs.push((start..i).collect());
        } else {
            i += 1;
        }
    }
    // Merge wrap-around run for cyclic splines.
    if cyclic && runs.len() > 1 {
        let first = runs.first().unwrap().clone();
        let last = runs.last().unwrap().clone();
        if first.first() == Some(&0) && last.last() == Some(&(n - 1)) {
            let mut merged = last;
            merged.extend(first);
            runs.remove(0);
            let last_idx = runs.len() - 1;
            runs[last_idx] = merged;
        }
    }
    runs
}

/// Copy selected runs into new nurbs (`adduplicateflagNurb` reduction).
/// Originals are deselected; copies keep selection. Returns copies.
pub fn duplicate_selected(ec: &mut EditCurve, handles_visible: bool) -> Vec<Nurb> {
    let mut copies = Vec::new();
    for nu in &mut ec.nurbs {
        if nu.is_bezier() {
            let selected: Vec<bool> =
                nu.bezt.iter().map(|b| b.selected_any(handles_visible)).collect();
            for run in selected_runs(&selected, nu.cyclic_u()) {
                let mut copy = nu.clone();
                copy.bezt = run.iter().map(|&i| nu.bezt[i]).collect();
                copy.pntsu = copy.bezt.len();
                if run.len() < nu.bezt.len() {
                    copy.flagu &= !CU_NURB_CYCLIC;
                }
                copies.push(copy);
            }
        } else if nu.pntsv <= 1 {
            let selected: Vec<bool> = nu.bp.iter().map(|b| b.selected()).collect();
            for run in selected_runs(&selected, nu.cyclic_u()) {
                let mut copy = nu.clone();
                copy.bp = run.iter().map(|&i| nu.bp[i]).collect();
                copy.pntsu = copy.bp.len();
                copy.orderu = copy.orderu.min(copy.pntsu.max(1));
                if run.len() < nu.bp.len() {
                    copy.flagu &= !CU_NURB_CYCLIC;
                }
                copy.recalc_knots();
                copies.push(copy);
            }
        } else if nu.any_selected(handles_visible) {
            // Surface: copy whole nurb (row-level split is in extrude).
            copies.push(nu.clone());
        }
        nu.deselect_all();
    }
    copies
}

pub fn duplicate(ec: &mut EditCurve, handles_visible: bool) -> OpResult {
    if !ec.any_selected(handles_visible) {
        return OpResult::cancelled();
    }
    let copies = duplicate_selected(ec, handles_visible);
    ec.actnu = ec.nurbs.len() as i32;
    ec.nurbs.extend(copies);
    ec.actvert = CU_ACT_NONE;
    OpResult::finished()
}

/// Separate selected into a new object: returns the separated curve;
/// selected points are removed from the original.
pub fn separate(
    ec: &mut EditCurve,
    handles_visible: bool,
) -> Option<(EditCurve, OpResult)> {
    if !ec.any_selected(handles_visible) {
        return None;
    }
    separate_impl(ec, handles_visible)
}

fn separate_impl(
    ec: &mut EditCurve,
    handles_visible: bool,
) -> Option<(EditCurve, OpResult)> {
    // Snapshot selection, build copies, then delete selected originals.
    let mut snapshot = ec.clone();
    let copies = duplicate_selected(&mut snapshot, handles_visible);
    if copies.is_empty() {
        return None;
    }
    delete_vertices(ec, handles_visible);
    let separated = EditCurve {
        nurbs: copies,
        actnu: 0,
        actvert: CU_ACT_NONE,
        is_surface: ec.is_surface,
        is_2d: ec.is_2d,
        resolu: ec.resolu,
        key_index: HashMap::new(),
    };
    let mut result = OpResult::finished();
    result.actions.push(EditAction::CreateSeparateObject);
    Some((separated, result))
}

/// Split selected off within the same object.
pub fn split(ec: &mut EditCurve, handles_visible: bool) -> OpResult {
    let mut snapshot = ec.clone();
    let copies = duplicate_selected(&mut snapshot, handles_visible);
    if copies.is_empty() {
        return OpResult::cancelled();
    }
    delete_vertices(ec, handles_visible);
    ec.nurbs.extend(copies);
    ec.actvert = CU_ACT_NONE;
    OpResult::finished()
}

// ---------------------------------------------------------------------
// Delete / dissolve / decimate.
// ---------------------------------------------------------------------

/// Delete selected vertices; empty nurbs are removed.
pub fn delete_vertices(ec: &mut EditCurve, handles_visible: bool) -> bool {
    let mut changed = false;
    let mut kept = Vec::new();
    let mut deleted_nurbs = Vec::new();
    for (ni, mut nu) in ec.nurbs.drain(..).enumerate() {
        if nu.is_bezier() {
            let before = nu.bezt.len();
            nu.bezt.retain(|b| !b.selected_any(handles_visible));
            changed |= nu.bezt.len() != before;
            nu.pntsu = nu.bezt.len();
            if nu.pntsu > 0 {
                kept.push(nu);
            } else {
                deleted_nurbs.push(ni);
            }
        } else if nu.pntsv <= 1 {
            let before = nu.bp.len();
            nu.bp.retain(|b| !b.selected());
            changed |= nu.bp.len() != before;
            nu.pntsu = nu.bp.len();
            nu.orderu = nu.orderu.min(nu.pntsu.max(1));
            if nu.pntsu > 0 {
                nu.recalc_knots();
                kept.push(nu);
            } else {
                deleted_nurbs.push(ni);
            }
        } else {
            // Surface: delete fully-selected rows/columns.
            let mut rows: Vec<Vec<BPoint>> = (0..nu.pntsv)
                .map(|r| nu.bp[r * nu.pntsu..(r + 1) * nu.pntsu].to_vec())
                .collect();
            let before = rows.len();
            rows.retain(|row| !row.iter().all(|b| b.selected()));
            changed |= rows.len() != before;
            if rows.is_empty() {
                deleted_nurbs.push(ni);
                continue;
            }
            nu.pntsv = rows.len();
            nu.bp = rows.into_iter().flatten().collect();
            nu.orderv = nu.orderv.min(nu.pntsv.max(1));
            nu.recalc_knots();
            kept.push(nu);
        }
    }
    for ni in deleted_nurbs.into_iter().rev() {
        key_index_delete_nurb(ec, ni);
    }
    ec.nurbs = kept;
    ec.actvert = CU_ACT_NONE;
    ec.validate_active();
    changed
}

/// Delete selected segments (both endpoints selected), splitting
/// splines into the remaining chains.
pub fn delete_segments(ec: &mut EditCurve, handles_visible: bool) -> bool {
    let mut changed = false;
    let mut out_nurbs = Vec::new();
    for nu in ec.nurbs.drain(..) {
        if nu.is_bezier() {
            let n = nu.bezt.len();
            if n < 2 {
                out_nurbs.push(nu);
                continue;
            }
            let cyclic = nu.cyclic_u();
            let seg_deleted: Vec<bool> = (0..if cyclic { n } else { n - 1 })
                .map(|i| {
                    nu.bezt[i].selected_any(handles_visible)
                        && nu.bezt[(i + 1) % n].selected_any(handles_visible)
                })
                .collect();
            if !seg_deleted.iter().any(|d| *d) {
                out_nurbs.push(nu);
                continue;
            }
            changed = true;
            // Chains of points connected by kept segments.
            let mut chain: Vec<BezTriple> = vec![nu.bezt[0]];
            for i in 0..seg_deleted.len() {
                if seg_deleted[i] {
                    if chain.len() > 1 {
                        let mut piece = nu.clone();
                        piece.bezt = chain.clone();
                        piece.pntsu = piece.bezt.len();
                        piece.flagu &= !CU_NURB_CYCLIC;
                        out_nurbs.push(piece);
                    }
                    chain = Vec::new();
                }
                if i + 1 < n {
                    chain.push(nu.bezt[i + 1]);
                }
            }
            if chain.len() > 1 {
                let mut piece = nu.clone();
                piece.bezt = chain;
                piece.pntsu = piece.bezt.len();
                piece.flagu &= !CU_NURB_CYCLIC;
                out_nurbs.push(piece);
            }
        } else if nu.pntsv <= 1 {
            let n = nu.bp.len();
            if n < 2 {
                out_nurbs.push(nu);
                continue;
            }
            let cyclic = nu.cyclic_u();
            let seg_deleted: Vec<bool> = (0..if cyclic { n } else { n - 1 })
                .map(|i| nu.bp[i].selected() && nu.bp[(i + 1) % n].selected())
                .collect();
            if !seg_deleted.iter().any(|d| *d) {
                out_nurbs.push(nu);
                continue;
            }
            changed = true;
            let mut chain: Vec<BPoint> = vec![nu.bp[0]];
            for i in 0..seg_deleted.len() {
                if seg_deleted[i] {
                    if chain.len() > 1 {
                        let mut piece = nu.clone();
                        piece.bp = chain.clone();
                        piece.pntsu = piece.bp.len();
                        piece.flagu &= !CU_NURB_CYCLIC;
                        piece.recalc_knots();
                        out_nurbs.push(piece);
                    }
                    chain = Vec::new();
                }
                if i + 1 < n {
                    chain.push(nu.bp[i + 1]);
                }
            }
            if chain.len() > 1 {
                let mut piece = nu.clone();
                piece.bp = chain;
                piece.pntsu = piece.bp.len();
                piece.flagu &= !CU_NURB_CYCLIC;
                piece.recalc_knots();
                out_nurbs.push(piece);
            }
        } else {
            out_nurbs.push(nu);
        }
    }
    ec.nurbs = out_nurbs;
    ec.actnu = CU_ACT_NONE;
    ec.actvert = CU_ACT_NONE;
    changed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteType {
    Vertices = 0,
    Segments = 1,
}

pub fn delete(ec: &mut EditCurve, kind: DeleteType, handles_visible: bool) -> OpResult {
    if !ec.any_selected(handles_visible) {
        return OpResult::cancelled();
    }
    let changed = match kind {
        DeleteType::Vertices => delete_vertices(ec, handles_visible),
        DeleteType::Segments => delete_segments(ec, handles_visible),
    };
    if changed {
        ec.actvert = CU_ACT_NONE;
        let mut result = OpResult::finished();
        result.actions.push(EditAction::UpdateAnimPaths);
        result
    } else {
        OpResult::cancelled()
    }
}

/// Dissolve selected Bezier points, correcting surrounding handles so
/// the span approximates the original curve (`ed_dissolve_bez_segment`
/// reduction: neighbor handles reach 1/3 across the dissolved span).
pub fn dissolve_verts(ec: &mut EditCurve, handles_visible: bool) -> OpResult {
    let mut changed = false;
    for nu in &mut ec.nurbs {
        if !nu.is_bezier() {
            continue;
        }
        let orig = nu.bezt.clone();
        let n = orig.len();
        let selected: Vec<bool> =
            orig.iter().map(|b| b.selected_any(handles_visible)).collect();
        if !selected.iter().any(|s| *s) || selected.iter().all(|s| *s) {
            continue;
        }
        changed = true;
        let kept_idx: Vec<usize> = (0..n).filter(|&i| !selected[i]).collect();
        let mut out: Vec<BezTriple> = kept_idx.iter().map(|&i| orig[i]).collect();
        // Fix handles across each dissolved span.
        for (oi, &ki) in kept_idx.iter().enumerate() {
            let next_ki = kept_idx[(oi + 1) % kept_idx.len()];
            let span = if nu.cyclic_u() || oi + 1 < kept_idx.len() {
                (next_ki + n - ki) % n
            } else {
                1
            };
            if span > 1 {
                let a = orig[ki].vec[1];
                let b = orig[next_ki].vec[1];
                out[oi].vec[2] = lerp3(a, b, 1.0 / 3.0);
                let next_oi = (oi + 1) % out.len();
                out[next_oi].vec[0] = lerp3(b, a, 1.0 / 3.0);
            }
        }
        nu.bezt = out;
        nu.pntsu = nu.bezt.len();
    }
    if changed {
        OpResult::finished()
    } else {
        OpResult::cancelled()
    }
}

/// Decimate selected Bezier splines to `ratio` of their points
/// (evenly-spaced reduction approximating the BKE error decimator).
pub fn decimate(ec: &mut EditCurve, ratio: f32, handles_visible: bool) -> OpResult {
    let mut all_supported = true;
    let mut changed = false;
    for nu in &mut ec.nurbs {
        if nu.is_bezier() {
            if nu.pntsu > 2 && nu.any_selected(handles_visible) {
                let target = ((nu.pntsu as f32 * ratio) as usize).max(2);
                if target != nu.pntsu {
                    let n = nu.bezt.len();
                    let mut kept = Vec::with_capacity(target);
                    for i in 0..target {
                        let idx = if target == 1 {
                            0
                        } else {
                            i * (n - 1) / (target - 1)
                        };
                        kept.push(nu.bezt[idx]);
                    }
                    nu.bezt = kept;
                    nu.pntsu = target;
                    changed = true;
                }
            }
        } else {
            all_supported = false;
        }
    }
    let mut result = OpResult::finished();
    if !all_supported {
        result
            .actions
            .push(EditAction::ReportWarning("Only Bézier curves are supported"));
    }
    if changed {
        ec.actnu = CU_ACT_NONE;
        ec.actvert = CU_ACT_NONE;
        result.actions.push(EditAction::UpdateAnimPaths);
    }
    result
}

// ---------------------------------------------------------------------
// Extrude / add vertex / cyclic / make segment / spin.
// ---------------------------------------------------------------------

/// Surface extrude (`ed_editnurb_extrude_flag` reduction): duplicate
/// selected rows; a 1-row curve becomes a 2-row surface.
pub fn extrude_flag(ec: &mut EditCurve) -> bool {
    let mut ok = false;
    for nu in &mut ec.nurbs {
        if nu.is_bezier() || nu.bp.is_empty() {
            continue;
        }
        if nu.pntsv <= 1 {
            if nu.bp.iter().all(|b| b.selected()) {
                let row = nu.bp.clone();
                nu.bp.extend(row);
                nu.pntsv = 2;
                nu.orderv = 2;
                nu.recalc_knots();
                ok = true;
            }
            continue;
        }
        let rows: Vec<Vec<BPoint>> = (0..nu.pntsv)
            .map(|r| nu.bp[r * nu.pntsu..(r + 1) * nu.pntsu].to_vec())
            .collect();
        if !rows.iter().any(|row| row.iter().any(|b| b.selected())) {
            continue;
        }
        let mut out = Vec::new();
        for row in &rows {
            out.extend(row.iter().copied());
            if row.iter().any(|b| b.selected()) {
                // Extruded copy: selected points stay selected, others
                // follow the interval rule (deselected here).
                out.extend(row.iter().map(|b| {
                    let mut c = *b;
                    if !c.selected() {
                        c.flag &= !SELECT;
                    }
                    c
                }));
                nu.pntsv += 1;
            }
        }
        nu.bp = out;
        nu.orderv = nu.orderv.min(nu.pntsv.max(1));
        nu.recalc_knots();
        ok = true;
    }
    ok
}

/// Curve extrude: selected endpoints grow a new selected point at the
/// same location (transform then moves it); surface uses extrude_flag.
pub fn extrude(ec: &mut EditCurve, handles_visible: bool) -> OpResult {
    if ec.is_surface {
        return if extrude_flag(ec) {
            OpResult::finished()
        } else {
            OpResult::cancelled()
        };
    }
    let mut changed = false;
    for nu in &mut ec.nurbs {
        if nu.cyclic_u() {
            continue;
        }
        if nu.is_bezier() && !nu.bezt.is_empty() {
            let first_sel = nu.bezt.first().unwrap().selected_any(handles_visible);
            let last_sel = nu.bezt.last().unwrap().selected_any(handles_visible);
            if first_sel {
                let mut p = nu.bezt[0];
                nu.bezt[0].set_selected(false);
                p.set_selected(true);
                nu.bezt.insert(0, p);
                changed = true;
            }
            if last_sel {
                let last = nu.bezt.len() - 1;
                let mut p = nu.bezt[last];
                nu.bezt[last].set_selected(false);
                p.set_selected(true);
                nu.bezt.push(p);
                changed = true;
            }
            nu.pntsu = nu.bezt.len();
        } else if nu.pntsv <= 1 && !nu.bp.is_empty() {
            let first_sel = nu.bp.first().unwrap().selected();
            let last_sel = nu.bp.last().unwrap().selected();
            if first_sel {
                let p = nu.bp[0];
                nu.bp[0].flag &= !SELECT;
                nu.bp.insert(0, p);
                changed = true;
            }
            if last_sel {
                let last = nu.bp.len() - 1;
                let p = nu.bp[last];
                nu.bp[last].flag &= !SELECT;
                nu.bp.push(p);
                changed = true;
            }
            nu.pntsu = nu.bp.len();
            nu.recalc_knots();
        }
    }
    if changed {
        OpResult::finished()
    } else {
        OpResult::cancelled()
    }
}

/// Add a vertex at `location`: linked to a single selected endpoint,
/// otherwise a new one-point spline. Returns the new point index
/// within its nurb (or -1).
pub fn add_vertex(ec: &mut EditCurve, location: Vec3, handles_visible: bool) -> i32 {
    // Find a nurb with exactly one selected endpoint.
    for (ni, nu) in ec.nurbs.iter_mut().enumerate() {
        if nu.cyclic_u() || nu.point_count() == 0 {
            continue;
        }
        if nu.is_bezier() {
            let first = nu.bezt.first().unwrap().selected_any(handles_visible);
            let last = nu.bezt.last().unwrap().selected_any(handles_visible);
            if first ^ last {
                for b in &mut nu.bezt {
                    b.set_selected(false);
                }
                let mut p = BezTriple {
                    vec: [location, location, location],
                    h1: HD_AUTO,
                    h2: HD_AUTO,
                    ..Default::default()
                };
                p.set_selected(true);
                let idx = if first {
                    nu.bezt.insert(0, p);
                    0
                } else {
                    nu.bezt.push(p);
                    nu.bezt.len() - 1
                };
                nu.pntsu = nu.bezt.len();
                nurb_handles_calc(nu);
                ec.actnu = ni as i32;
                ec.actvert = idx as i32;
                return idx as i32;
            }
        } else if nu.pntsv <= 1 {
            let first = nu.bp.first().unwrap().selected();
            let last = nu.bp.last().unwrap().selected();
            if first ^ last {
                for b in &mut nu.bp {
                    b.flag &= !SELECT;
                }
                let p = BPoint {
                    vec: [location[0], location[1], location[2], 1.0],
                    flag: SELECT,
                    ..Default::default()
                };
                let idx = if first {
                    nu.bp.insert(0, p);
                    0
                } else {
                    nu.bp.push(p);
                    nu.bp.len() - 1
                };
                nu.pntsu = nu.bp.len();
                nu.orderu = nu.orderu.min(nu.pntsu.max(1));
                nu.recalc_knots();
                ec.actnu = ni as i32;
                ec.actvert = idx as i32;
                return idx as i32;
            }
        }
    }
    // New spline with a single point.
    for nu in &mut ec.nurbs {
        nu.deselect_all();
    }
    let mut p = BezTriple {
        vec: [location, location, location],
        h1: HD_AUTO,
        h2: HD_AUTO,
        ..Default::default()
    };
    p.set_selected(true);
    ec.nurbs.push(Nurb::new_bezier(vec![p]));
    ec.actnu = ec.nurbs.len() as i32 - 1;
    ec.actvert = 0;
    0
}

/// Toggle cyclic in U (direction 0) or V (direction 1) for selected
/// splines (`curve_toggle_cyclic`).
pub fn toggle_cyclic(ec: &mut EditCurve, direction: i32, handles_visible: bool) -> bool {
    let mut changed = false;
    for nu in &mut ec.nurbs {
        if !nu.any_selected(handles_visible) {
            continue;
        }
        if nu.is_bezier() {
            if nu.pntsu > 1 {
                nu.flagu ^= CU_NURB_CYCLIC;
                changed = true;
            }
        } else if nu.pntsv <= 1 {
            if nu.pntsu > 1 {
                nu.flagu ^= CU_NURB_CYCLIC;
                nu.recalc_knots();
                changed = true;
            }
        } else if direction == 0 && nu.pntsu > 1 {
            nu.flagu ^= CU_NURB_CYCLIC;
            nu.recalc_knots();
            changed = true;
        } else if direction == 1 && nu.pntsv > 1 {
            nu.flagv ^= CU_NURB_CYCLIC;
            nu.recalc_knots();
            changed = true;
        }
    }
    changed
}

/// Merge two splines by their selected ends (`merge_2_nurb` reduction).
/// Ends are chosen by which endpoint is selected (nearest pair as
/// fallback); the second spline is reversed when needed.
pub fn merge_2_nurb(a: &mut Nurb, b: &Nurb, handles_visible: bool) -> bool {
    if a.is_bezier() != b.is_bezier() || a.cyclic_u() || b.cyclic_u() {
        return false;
    }
    if a.is_bezier() {
        if a.bezt.is_empty() || b.bezt.is_empty() {
            return false;
        }
        let a_first = a.bezt.first().unwrap().selected_any(handles_visible);
        let b_first = b.bezt.first().unwrap().selected_any(handles_visible);
        let b_last = b.bezt.last().unwrap().selected_any(handles_visible);
        let mut b_points = b.bezt.clone();
        // Orient so b's joining end is first, a's joining end is last.
        if a_first && !a.bezt.last().unwrap().selected_any(handles_visible) {
            a.bezt.reverse();
            for p in &mut a.bezt {
                p.vec.swap(0, 2);
            }
        }
        if b_last && !b_first {
            b_points.reverse();
            for p in &mut b_points {
                p.vec.swap(0, 2);
            }
        }
        a.bezt.extend(b_points);
        a.pntsu = a.bezt.len();
        true
    } else {
        if a.bp.is_empty() || b.bp.is_empty() || a.pntsv > 1 || b.pntsv > 1 {
            return false;
        }
        let a_first = a.bp.first().unwrap().selected();
        let b_first = b.bp.first().unwrap().selected();
        let b_last = b.bp.last().unwrap().selected();
        let mut b_points = b.bp.clone();
        if a_first && !a.bp.last().unwrap().selected() {
            a.bp.reverse();
        }
        if b_last && !b_first {
            b_points.reverse();
        }
        a.bp.extend(b_points);
        a.pntsu = a.bp.len();
        a.orderu = a.orderu.min(a.pntsu.max(1));
        a.recalc_knots();
        true
    }
}

/// Make segment: join selected splines pairwise by selected ends;
/// with a single spline, close it cyclically when both ends selected.
pub fn make_segment(ec: &mut EditCurve, handles_visible: bool) -> OpResult {
    let selected: Vec<usize> = ec
        .nurbs
        .iter()
        .enumerate()
        .filter(|(_, nu)| nu.any_selected(handles_visible))
        .map(|(i, _)| i)
        .collect();
    if selected.len() == 1 {
        let nu = &mut ec.nurbs[selected[0]];
        let both_ends = if nu.is_bezier() && nu.bezt.len() > 1 {
            nu.bezt.first().unwrap().selected_any(handles_visible)
                && nu.bezt.last().unwrap().selected_any(handles_visible)
        } else if nu.bp.len() > 1 {
            nu.bp.first().unwrap().selected() && nu.bp.last().unwrap().selected()
        } else {
            false
        };
        if both_ends && !nu.cyclic_u() {
            nu.flagu |= CU_NURB_CYCLIC;
            return OpResult::finished();
        }
        return OpResult::cancelled();
    }
    if selected.len() < 2 {
        return OpResult::cancelled();
    }
    let mut changed = false;
    let mut remove = Vec::new();
    let first = selected[0];
    for &other in &selected[1..] {
        let b = ec.nurbs[other].clone();
        if merge_2_nurb(&mut ec.nurbs[first], &b, handles_visible) {
            remove.push(other);
            changed = true;
        }
    }
    for &i in remove.iter().rev() {
        ec.nurbs.remove(i);
    }
    if changed {
        ec.actvert = CU_ACT_NONE;
        OpResult::finished()
    } else {
        OpResult::cancelled()
    }
}

/// Spin selected surface boundary: 7 extrude+rotate steps of 45°
/// around `axis` through `cent`, alternating sqrt(2) radial scale and
/// weight factors (`ed_editnurb_spin`, identity view/object matrices).
pub fn spin(ec: &mut EditCurve, axis: Vec3, cent: Vec3) -> OpResult {
    let sqrt2 = std::f32::consts::SQRT_2;
    let mut changed = false;
    for nu in &mut ec.nurbs {
        if nu.is_bezier() || nu.bp.is_empty() {
            continue;
        }
        // Profile = selected row (or whole curve when pntsv == 1).
        let profile: Vec<BPoint> = if nu.pntsv <= 1 {
            if !nu.bp.iter().any(|b| b.selected()) {
                continue;
            }
            nu.bp.clone()
        } else {
            let mut found = None;
            for r in 0..nu.pntsv {
                let row = &nu.bp[r * nu.pntsu..(r + 1) * nu.pntsu];
                if row.iter().any(|b| b.selected()) {
                    found = Some(row.to_vec());
                    break;
                }
            }
            match found {
                Some(row) => row,
                None => continue,
            }
        };
        let mut rows = vec![profile.clone()];
        for step in 0..7 {
            let angle = std::f32::consts::FRAC_PI_4 * (step + 1) as f32;
            let scale_factor = if step % 2 == 0 { sqrt2 } else { 1.0 };
            let weight_factor = if step % 2 == 0 { 0.5 * sqrt2 } else { 2.0 / sqrt2 };
            let prev = rows.last().unwrap().clone();
            let mut row = Vec::with_capacity(profile.len());
            for (i, bp) in prev.iter().enumerate() {
                let base = profile[i].co();
                let rotated = rotate_around_axis(base, axis, cent, angle);
                let rel = sub(rotated, cent);
                let axial = scale(axis, dot(rel, normalize(axis)));
                let radial = sub(rel, axial);
                let p = add(cent, add(axial, scale(radial, scale_factor)));
                let mut new_bp = *bp;
                new_bp.set_co(p);
                new_bp.vec[3] = bp.vec[3] * weight_factor;
                new_bp.flag |= SELECT;
                row.push(new_bp);
            }
            rows.push(row);
        }
        nu.pntsu = profile.len();
        nu.pntsv = rows.len();
        nu.bp = rows.into_iter().flatten().collect();
        nu.orderv = 3;
        nu.flagv |= CU_NURB_CYCLIC | CU_NURB_BEZIER | CU_NURB_ENDPOINT;
        nu.recalc_knots();
        changed = true;
    }
    if changed {
        OpResult::finished()
    } else {
        let mut result = OpResult::cancelled();
        result.actions.push(EditAction::ReportError("Cannot spin"));
        result
    }
}

pub fn rotate_around_axis(p: Vec3, axis: Vec3, cent: Vec3, angle: f32) -> Vec3 {
    let k = normalize(axis);
    if k == [0.0; 3] {
        return p;
    }
    let v = sub(p, cent);
    let (s, c) = angle.sin_cos();
    add(
        cent,
        add(
            add(scale(v, c), scale(cross(k, v), s)),
            scale(k, dot(k, v) * (1.0 - c)),
        ),
    )
}

/// Match texture space to the evaluated bounding box.
pub fn match_texture_space(min: Vec3, max: Vec3) -> (Vec3, Vec3) {
    let location = scale(add(min, max), 0.5);
    let mut size = scale(sub(max, min), 0.5);
    for s in &mut size {
        if *s == 0.0 {
            *s = 1.0;
        }
    }
    (location, size)
}

/// Bounding box of edit points (stand-in for displist minmax).
pub fn edit_bounds(ec: &EditCurve) -> Option<(Vec3, Vec3)> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    let mut any = false;
    let mut visit = |p: Vec3, min: &mut Vec3, max: &mut Vec3| {
        any = true;
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    };
    for nu in &ec.nurbs {
        for bezt in &nu.bezt {
            visit(bezt.vec[1], &mut min, &mut max);
        }
        for bp in &nu.bp {
            visit(bp.co(), &mut min, &mut max);
        }
    }
    if any {
        Some((min, max))
    } else {
        None
    }
}

// ---------------------------------------------------------------------
// Operator definition table.
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDefinition {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub properties: &'static [&'static str],
}
const fn op(
    idname: &'static str,
    name: &'static str,
    description: &'static str,
    poll: &'static str,
    properties: &'static [&'static str],
) -> OperatorDefinition {
    OperatorDefinition { idname, name, description, poll, properties }
}
/// All operators defined in this file; flag is register|undo for all
/// (vertex_add also depends-on-cursor).
pub const OPERATORS: &[OperatorDefinition] = &[
    op("CURVE_OT_separate", "Separate",
        "Separate selected points from connected unselected points into a new object",
        "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_split", "Split",
        "Split off selected points from connected unselected points",
        "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_switch_direction", "Switch Direction",
        "Switch direction of selected splines", "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_spline_weight_set", "Set Goal Weight",
        "Set softbody goal weight for selected points", "ED_operator_editsurfcurve",
        &["weight: factor 0..1, default 1"]),
    op("CURVE_OT_radius_set", "Set Curve Radius",
        "Set per-point radius which is used for bevel tapering",
        "ED_operator_editsurfcurve", &["radius: float, default 1, soft 0.0001..10"]),
    op("CURVE_OT_smooth", "Smooth", "Flatten angles of selected points",
        "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_smooth_weight", "Smooth Curve Weight",
        "Interpolate weight of selected points", "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_smooth_radius", "Smooth Curve Radius",
        "Interpolate radii of selected points", "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_smooth_tilt", "Smooth Curve Tilt",
        "Interpolate tilt of selected points", "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_hide", "Hide Selected", "Hide (un)selected control points",
        "ED_operator_editsurfcurve", &["unselected: bool"]),
    op("CURVE_OT_reveal", "Reveal Hidden", "Reveal hidden control points",
        "ED_operator_editsurfcurve", &["select: bool, default true"]),
    op("CURVE_OT_subdivide", "Subdivide", "Subdivide selected segments",
        "ED_operator_editsurfcurve", &["number_cuts: int, default 1, range 1..10"]),
    op("CURVE_OT_spline_type_set", "Set Spline Type", "Set type of active spline",
        "ED_operator_editcurve",
        &["type: enum POLY/BEZIER/NURBS", "use_handles: bool"]),
    op("CURVE_OT_handle_type_set", "Set Handle Type",
        "Set type of handles for selected control points", "ED_operator_editcurve",
        &["type: enum AUTOMATIC/VECTOR/ALIGNED/FREE/TOGGLE_FREE_ALIGN"]),
    op("CURVE_OT_normals_make_consistent", "Recalculate Handles",
        "Recalculate the direction of selected handles", "ED_operator_editcurve",
        &["calc_length: bool"]),
    op("CURVE_OT_make_segment", "Make Segment",
        "Join two curves by their selected ends", "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_spin", "Spin",
        "Extrude selected boundary row around pivot point and current view axis",
        "ED_operator_editsurf", &["center: float[3]", "axis: float[3] -1..1"]),
    op("CURVE_OT_vertex_add", "Extrude to Cursor or Add",
        "Add a new control point (linked to only selected end-curve one, if any)",
        "ED_operator_editcurve", &["location: float[3]"]),
    op("CURVE_OT_extrude", "Extrude", "Extrude selected control point(s)",
        "ED_operator_editsurfcurve", &["mode: transform mode enum"]),
    op("CURVE_OT_cyclic_toggle", "Toggle Cyclic",
        "Make active spline closed/open loop", "ED_operator_editsurfcurve",
        &["direction: enum CYCLIC_U/CYCLIC_V"]),
    op("CURVE_OT_duplicate", "Duplicate Curve",
        "Duplicate selected control points", "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_delete", "Delete",
        "Delete selected control points or segments", "ED_operator_editsurfcurve",
        &["type: enum VERT/SEGMENT, hidden, skip_save"]),
    op("CURVE_OT_dissolve_verts", "Dissolve Vertices",
        "Delete selected control points, correcting surrounding handles",
        "ED_operator_editcurve", &[]),
    op("CURVE_OT_decimate", "Decimate Curve", "Simplify selected curves",
        "ED_operator_editcurve", &["ratio: factor 0..1, default 1"]),
    op("CURVE_OT_shade_smooth", "Shade Smooth", "Set shading to smooth",
        "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_shade_flat", "Shade Flat", "Set shading to flat",
        "ED_operator_editsurfcurve", &[]),
    op("CURVE_OT_tilt_clear", "Clear Tilt",
        "Clear the tilt of selected control points", "ED_operator_editcurve", &[]),
    op("CURVE_OT_match_texture_space", "Match Texture Space",
        "Match texture space to object's bounding box",
        "match_texture_space_poll (curve/surface/font)", &[]),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn bezier_ec(points: &[[f32; 3]], selected: &[bool]) -> EditCurve {
        let bezt: Vec<BezTriple> = points
            .iter()
            .zip(selected)
            .map(|(p, sel)| {
                let mut b = BezTriple { vec: [*p, *p, *p], h1: HD_ALIGN, h2: HD_ALIGN, ..Default::default() };
                if *sel {
                    b.set_selected(true);
                }
                b
            })
            .collect();
        EditCurve { nurbs: vec![Nurb::new_bezier(bezt)], ..Default::default() }
    }
    #[test]
    fn hide_reveal_and_smooth() {
        let mut ec = bezier_ec(
            &[[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]],
            &[false, true, false],
        );
        assert!(smooth(&mut ec, false).finished);
        // Center moves 1/6 toward midpoint y=0: 1 - 1/6.
        assert!((ec.nurbs[0].bezt[1].vec[1][1] - 5.0 / 6.0).abs() < 1e-6);
        assert!(hide(&mut ec, false, true).finished);
        assert!(ec.nurbs[0].bezt[1].hide);
        assert!(!ec.nurbs[0].hide);
        assert!(reveal(&mut ec, true).finished);
        assert!(ec.nurbs[0].bezt[1].center_selected());
        assert!(!reveal(&mut ec, true).finished);
    }
    #[test]
    fn subdivide_bezier_segment() {
        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]], &[true, true]);
        ec.nurbs[0].bezt[0].vec[2] = [1.0, 1.0, 0.0];
        ec.nurbs[0].bezt[1].vec[0] = [1.0, 1.0, 0.0];
        assert!(subdivide(&mut ec, 1).finished);
        assert_eq!(ec.nurbs[0].bezt.len(), 3);
        // Midpoint of the quadratic-like cubic at t=0.5: y = 0.75.
        assert!((ec.nurbs[0].bezt[1].vec[1][1] - 0.75).abs() < 1e-6);
        assert!((ec.nurbs[0].bezt[1].vec[1][0] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn delete_segments_splits_and_vertices_removes() {
        let mut ec = bezier_ec(
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]],
            &[false, true, true, false],
        );
        assert!(delete(&mut ec, DeleteType::Segments, true).finished);
        assert_eq!(ec.nurbs.len(), 2);
        assert_eq!(ec.nurbs[0].bezt.len(), 2);
        assert_eq!(ec.nurbs[1].bezt.len(), 2);

        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], &[true, false]);
        assert!(delete(&mut ec, DeleteType::Vertices, true).finished);
        assert_eq!(ec.nurbs[0].bezt.len(), 1);
    }
    #[test]
    fn duplicate_separate_split() {
        let mut ec = bezier_ec(
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            &[false, true, true],
        );
        let (separated, result) = separate(&mut ec, true).unwrap();
        assert!(result.finished);
        assert_eq!(separated.nurbs[0].bezt.len(), 2);
        assert_eq!(ec.nurbs[0].bezt.len(), 1);

        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], &[true, false]);
        assert!(duplicate(&mut ec, true).finished);
        assert_eq!(ec.nurbs.len(), 2);
        assert_eq!(ec.nurbs[1].bezt.len(), 1);
    }
    #[test]
    fn extrude_addvert_cyclic_make_segment() {
        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], &[false, true]);
        assert!(extrude(&mut ec, true).finished);
        assert_eq!(ec.nurbs[0].bezt.len(), 3);
        assert!(ec.nurbs[0].bezt[2].center_selected());
        let idx = add_vertex(&mut ec, [2.0, 0.0, 0.0], true);
        assert_eq!(idx, 3);
        assert_eq!(ec.nurbs[0].bezt[3].vec[1], [2.0, 0.0, 0.0]);
        assert!(toggle_cyclic(&mut ec, 0, true));
        assert!(ec.nurbs[0].cyclic_u());

        // Make segment joins two splines by selected ends.
        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], &[false, true]);
        let other = bezier_ec(&[[2.0, 0.0, 0.0], [3.0, 0.0, 0.0]], &[true, false]);
        ec.nurbs.extend(other.nurbs);
        assert!(make_segment(&mut ec, true).finished);
        assert_eq!(ec.nurbs.len(), 1);
        assert_eq!(ec.nurbs[0].bezt.len(), 4);
    }
    #[test]
    fn switch_direction_and_type_convert() {
        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            &[true, false, false]);
        ec.actnu = 0;
        ec.actvert = 0;
        assert!(switch_direction(&mut ec, true).finished);
        assert_eq!(ec.nurbs[0].bezt[0].vec[1][0], 2.0);
        assert_eq!(ec.actvert, 2);
        assert!(set_spline_type(&mut ec, CU_NURBS, false, true).finished);
        assert_eq!(ec.nurbs[0].bp.len(), 3);
        assert_eq!(ec.nurbs[0].nurb_type, CU_NURBS);
    }
    #[test]
    fn key_index_and_texture_space() {
        let mut ec = bezier_ec(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], &[false, false]);
        init_key_index(&mut ec);
        assert_eq!(get_key_index(&ec, 0, 1, true), Some(1));
        key_index_switch_direction(&mut ec, 0);
        assert_eq!(get_key_index(&ec, 0, 0, true), Some(1));
        assert_eq!(
            rename_spline_in_path("splines[2].points[0]", 2, 5).unwrap(),
            "splines[5].points[0]"
        );
        let (loc, size) = match_texture_space([-1.0, 0.0, 0.0], [1.0, 2.0, 0.0]);
        assert_eq!(loc, [0.0, 1.0, 0.0]);
        assert_eq!(size, [1.0, 1.0, 1.0]); // zero size -> 1
        assert_eq!(OPERATORS.len(), 28);
    }
    #[test]
    fn spin_surface_profile() {
        let bp = vec![
            BPoint { vec: [0.0, 0.0, -1.0, 1.0], flag: SELECT, ..Default::default() },
            BPoint { vec: [1.0, 0.0, 0.0, 0.7], flag: SELECT, ..Default::default() },
            BPoint { vec: [0.0, 0.0, 1.0, 1.0], flag: SELECT, ..Default::default() },
        ];
        let mut ec = EditCurve {
            nurbs: vec![Nurb::new_bp(CU_NURBS, 3, 1, bp)],
            is_surface: true,
            ..Default::default()
        };
        assert!(spin(&mut ec, [0.0, 0.0, 1.0], [0.0, 0.0, 0.0]).finished);
        assert_eq!(ec.nurbs[0].pntsv, 8);
        assert_eq!(ec.nurbs[0].bp.len(), 24);
        assert!(ec.nurbs[0].cyclic_v());
    }
}

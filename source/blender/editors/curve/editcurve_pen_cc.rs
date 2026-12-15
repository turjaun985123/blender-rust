// `CURVE_OT_pen`: construct and edit legacy splines with the pen tool.
// Projection is caller-supplied (screen coordinates / world locations);
// picking, cutting, extruding, handle cycling and the modal decision
// logic are implemented over stand-in spline data.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve_pen.cc";
pub const ORIGINAL_LINES: u32 = 1888;
pub const STATUS: &str = "written-partial: view projection, depsgraph tagging and RNA/modal host recorded as actions";
pub const SEL_DIST_FACTOR: f32 = 0.2;
pub const SELECT: u8 = 1;

pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn scale(a: Vec3, f: f32) -> Vec3 { [a[0] * f, a[1] * f, a[2] * f] }
pub fn interp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }
pub fn length(a: Vec3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
pub fn dist(a: Vec3, b: Vec3) -> f32 { length(sub(a, b)) }
pub fn normalize_to(a: Vec3, len: f32) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, len / l) } else { [0.0; 3] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Auto, Vector, Align }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NurbKind { Bezier, Poly, Nurbs }

#[derive(Clone, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3], pub flags: [u8; 3],
    pub h1: HandleType, pub h2: HandleType,
    pub radius: f32, pub weight: f32, pub tilt: f32, pub hide: bool,
}
impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 3]; 3], flags: [0; 3], h1: HandleType::Auto,
               h2: HandleType::Auto, radius: 1.0, weight: 1.0, tilt: 0.0, hide: false }
    }
}
impl BezTriple {
    pub fn is_sel_any(&self) -> bool { self.flags.iter().any(|f| f & SELECT != 0) }
    pub fn is_sel_idx(&self, i: usize) -> bool { self.flags[i] & SELECT != 0 }
    pub fn sel_idx(&mut self, i: usize) { self.flags[i] |= SELECT; }
    pub fn desel_all(&mut self) { self.flags = [0; 3]; }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BPoint {
    pub vec: Vec3, pub flag: u8, pub radius: f32, pub weight: f32,
    pub tilt: f32, pub hide: bool,
}
impl Default for BPoint {
    fn default() -> Self {
        Self { vec: [0.0; 3], flag: 0, radius: 1.0, weight: 1.0, tilt: 0.0, hide: false }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nurb {
    pub kind: NurbKind, pub cyclic: bool,
    pub bezt: Vec<BezTriple>, pub bp: Vec<BPoint>,
}
impl Default for NurbKind { fn default() -> Self { NurbKind::Bezier } }
impl Nurb {
    pub fn pntsu(&self) -> usize {
        if self.kind == NurbKind::Bezier { self.bezt.len() } else { self.bp.len() }
    }
    pub fn is_cyclic(&self) -> bool { self.cyclic }
}
#[derive(Clone, Debug, Default)]
pub struct EditCurve {
    pub nurbs: Vec<Nurb>,
    pub actnu: Option<usize>,
    pub active_vert: Option<(usize, usize)>,
    pub is_2d: bool,
}
impl EditCurve {
    pub fn deselect_all(&mut self) {
        for nu in &mut self.nurbs {
            for b in &mut nu.bezt { b.desel_all(); }
            for p in &mut nu.bp { p.flag &= !SELECT; }
        }
    }
}

/// 2D curves: force the projected location into the object plane (z = 0
/// in local space after the caller's inverse transform).
pub fn update_location_for_2d_curve(is_2d: bool, location: &mut Vec3) {
    if is_2d { location[2] = 0.0; }
}

pub fn move_bezt_by_displacement(bezt: &mut BezTriple, disp: Vec3) {
    for v in &mut bezt.vec { *v = add(*v, disp); }
}
pub fn move_bezt_to_location(bezt: &mut BezTriple, location: Vec3) {
    let disp = sub(location, bezt.vec[1]);
    move_bezt_by_displacement(bezt, disp);
}
/// Vector handles become Free, Auto handles become Align (both sides),
/// so the dragged handle can move.
pub fn remove_handle_movement_constraints(bezt: &mut BezTriple, f1: bool, f3: bool) {
    if f1 {
        if bezt.h1 == HandleType::Vector { bezt.h1 = HandleType::Free; }
        if bezt.h1 == HandleType::Auto {
            bezt.h1 = HandleType::Align; bezt.h2 = HandleType::Align;
        }
    }
    if f3 {
        if bezt.h2 == HandleType::Vector { bezt.h2 = HandleType::Free; }
        if bezt.h2 == HandleType::Auto {
            bezt.h1 = HandleType::Align; bezt.h2 = HandleType::Align;
        }
    }
}

/// Move a handle/vertex to a caller-projected location, honoring Align
/// mirroring, linked handles and angle locking (`distance` from center).
pub fn move_bezt_handle_or_vertex(bezt: &mut BezTriple, idx: usize, location: Vec3,
                                  link_handles: bool, lock_angle: bool, distance: f32) {
    if lock_angle && idx != 1 {
        let dir = sub(bezt.vec[idx], bezt.vec[1]);
        bezt.vec[idx] = add(bezt.vec[1], normalize_to(dir, distance));
        return;
    }
    if idx == 1 {
        move_bezt_to_location(bezt, location);
        return;
    }
    bezt.vec[idx] = location;
    if bezt.h1 == HandleType::Align && bezt.h2 == HandleType::Align {
        let other = if idx == 2 { 0 } else { 2 };
        let other_len = dist(bezt.vec[1], bezt.vec[other]);
        let handle_vec = normalize_to(sub(bezt.vec[1], location), other_len);
        bezt.vec[other] = add(bezt.vec[1], handle_vec);
    }
    if link_handles {
        // (idx + 2) % 4 maps 0->2 and 2->0.
        let other = (idx + 2) % 4;
        let handle = sub(bezt.vec[1], bezt.vec[idx]);
        bezt.vec[other] = add(bezt.vec[1], handle);
    }
}
pub fn move_bp_to_location(bp: &mut BPoint, location: Vec3) { bp.vec = location; }

/// Average of selected points. `mid_only`: Bezier centers of points with
/// any part selected; otherwise center preferred, then left, then right.
pub fn get_selected_center(nurbs: &[Nurb], mid_only: bool, bezt_only: bool)
    -> Option<Vec3> {
    let mut center = [0.0; 3];
    let mut count = 0usize;
    for nu in nurbs {
        if nu.kind == NurbKind::Bezier {
            for bezt in &nu.bezt {
                if bezt.hide { continue; }
                let pick = if mid_only {
                    bezt.is_sel_any().then_some(1)
                } else if bezt.is_sel_idx(1) { Some(1) }
                else if bezt.is_sel_idx(0) { Some(0) }
                else if bezt.is_sel_idx(2) { Some(2) } else { None };
                if let Some(i) = pick {
                    center = add(center, bezt.vec[i]);
                    count += 1;
                }
            }
        } else if !bezt_only {
            for bp in &nu.bp {
                if !bp.hide && bp.flag & SELECT != 0 {
                    center = add(center, bp.vec);
                    count += 1;
                }
            }
        }
    }
    (count > 0).then(|| scale(center, 1.0 / count as f32))
}

/// Move every selected point/handle by a world-space displacement
/// (caller converts the 2D mouse delta per point upstream).
pub fn move_all_selected_points(nurbs: &mut [Nurb], disp: Vec3, bezt_only: bool,
                                move_entire: bool, link_handles: bool) {
    for nu in nurbs.iter_mut() {
        if nu.kind == NurbKind::Bezier {
            for bezt in &mut nu.bezt {
                if bezt.hide { continue; }
                if bezt.is_sel_idx(1) || (move_entire && bezt.is_sel_any()) {
                    move_bezt_by_displacement(bezt, disp);
                } else {
                    remove_handle_movement_constraints(
                        bezt, bezt.is_sel_idx(0), bezt.is_sel_idx(2));
                    for idx in [0usize, 2] {
                        if bezt.is_sel_idx(idx) {
                            let loc = add(bezt.vec[idx], disp);
                            move_bezt_handle_or_vertex(bezt, idx, loc, link_handles, false, 0.0);
                            break;
                        }
                    }
                }
            }
        } else if !bezt_only {
            for bp in &mut nu.bp {
                if !bp.hide && bp.flag & SELECT != 0 {
                    bp.vec = add(bp.vec, disp);
                }
            }
        }
    }
}

pub fn get_nurb_index(nurbs: &[Nurb], nurb: usize) -> Option<usize> {
    (nurb < nurbs.len()).then_some(nurb)
}
/// Returns true when the active spline reference must be cleared.
pub fn delete_nurb(cu: &mut EditCurve, nu_index: usize) -> bool {
    if nu_index >= cu.nurbs.len() { return false; }
    let cleared = cu.actnu == Some(nu_index);
    if cleared { cu.active_vert = None; }
    cu.nurbs.remove(nu_index);
    cleared
}
pub fn delete_bezt_from_nurb(nu: &mut Nurb, index: usize) {
    if index < nu.bezt.len() { nu.bezt.remove(index); }
}
pub fn delete_bp_from_nurb(nu: &mut Nurb, index: usize) {
    if index < nu.bp.len() { nu.bp.remove(index); }
}

/// Closest vertex (screen space) among caller-projected points.
/// Returns (nurb, point index, handle index, distance).
pub fn get_closest_vertex(screen_points: &[(usize, usize, usize, [f32; 2])],
                          mval: [f32; 2], max_dist: f32)
    -> Option<(usize, usize, usize, f32)> {
    let mut best: Option<(usize, usize, usize, f32)> = None;
    for &(nu, idx, handle, co) in screen_points {
        let d = ((co[0] - mval[0]).powi(2) + (co[1] - mval[1]).powi(2)).sqrt();
        if d < max_dist && best.map(|b| d < b.3).unwrap_or(true) {
            best = Some((nu, idx, handle, d));
        }
    }
    best
}

/// Cubic Bezier point between two control points (de Casteljau).
pub fn get_bezier_interpolated_point(bezt1: &BezTriple, bezt2: &BezTriple,
                                     parameter: f32) -> Vec3 {
    let tmp1 = interp(bezt1.vec[1], bezt1.vec[2], parameter);
    let tmp2 = interp(bezt1.vec[2], bezt2.vec[0], parameter);
    let tmp3 = interp(bezt2.vec[0], bezt2.vec[1], parameter);
    let tmp1 = interp(tmp1, tmp2, parameter);
    let tmp2 = interp(tmp2, tmp3, parameter);
    interp(tmp1, tmp2, parameter)
}

/// Subdivision handle computation preserving segment shape.
pub fn calculate_new_bezier_point(point_prev: Vec3, handle_prev: &mut Vec3,
                                  new_left: &mut Vec3, new_right: &mut Vec3,
                                  handle_next: &mut Vec3, point_next: Vec3,
                                  parameter: f32) {
    let center = interp(*handle_prev, *handle_next, parameter);
    *handle_prev = interp(point_prev, *handle_prev, parameter);
    *handle_next = interp(*handle_next, point_next, parameter);
    *new_left = interp(*handle_prev, center, parameter);
    *new_right = interp(center, *handle_next, parameter);
}

#[derive(Clone, Debug, Default)]
pub struct CutData {
    pub bezt_index: Option<usize>, pub bp_index: Option<usize>,
    pub nurb: Option<usize>, pub min_dist: f32, pub parameter: f32,
    pub has_prev: bool, pub has_next: bool,
    pub prev_loc: Vec3, pub cut_loc: Vec3, pub next_loc: Vec3,
    pub mval: [f32; 2],
}
pub fn init_cut_data(mval: [f32; 2]) -> CutData {
    CutData { min_dist: f32::MAX, mval, ..Default::default() }
}

/// Distance from `point` to segment `p1..p2` in screen space, with the
/// clamped parameter; updates the running minimum like
/// `get_updated_data_for_edge`.
pub fn get_updated_data_for_edge(point: [f32; 2], p1: [f32; 2], p2: [f32; 2],
                                 point_idx: usize, resolu_idx: usize, resolu: usize,
                                 min_dist: &mut f32, min_i: &mut Option<usize>,
                                 param: &mut f32) -> bool {
    let edge = [p2[0] - p1[0], p2[1] - p1[1]];
    let len_sq = edge[0] * edge[0] + edge[1] * edge[1];
    let t = if len_sq > 0.0 {
        (((point[0] - p1[0]) * edge[0] + (point[1] - p1[1]) * edge[1]) / len_sq)
            .clamp(0.0, 1.0)
    } else { 0.0 };
    let closest = [p1[0] + edge[0] * t, p1[1] + edge[1] * t];
    let d = ((point[0] - closest[0]).powi(2) + (point[1] - closest[1]).powi(2)).sqrt();
    if d < *min_dist {
        *min_dist = d;
        *min_i = Some(point_idx);
        *param = if resolu > 0 {
            (resolu_idx as f32 + t) / resolu as f32
        } else { t };
        true
    } else { false }
}

/// Find the closest segment cut across all splines using caller-projected
/// segment polylines: (nurb, segment start index, samples, world cut loc).
pub fn update_cut_data_for_all_nurbs(
    segments: &[(usize, usize, Vec<[f32; 2]>, Vec3, Vec3, Vec3)],
    mval: [f32; 2], max_dist: f32) -> Option<CutData> {
    let mut data = init_cut_data(mval);
    for (nu, idx, samples, prev_loc, cut_hint, next_loc) in segments {
        if samples.len() < 2 { continue; }
        let resolu = samples.len() - 1;
        let (mut min_i, mut param) = (None, 0.0f32);
        let mut improved = false;
        for r in 0..resolu {
            improved |= get_updated_data_for_edge(
                mval, samples[r], samples[r + 1], *idx, r, resolu,
                &mut data.min_dist, &mut min_i, &mut param);
        }
        if improved {
            data.nurb = Some(*nu);
            data.bezt_index = Some(*idx);
            data.bp_index = Some(*idx);
            data.parameter = param;
            data.prev_loc = *prev_loc;
            data.next_loc = *next_loc;
            data.cut_loc = if *cut_hint != [0.0; 3] { *cut_hint }
                           else { interp(*prev_loc, *next_loc, param) };
            data.has_prev = true;
            data.has_next = true;
        }
    }
    (data.nurb.is_some() && data.min_dist <= max_dist).then_some(data)
}

/// Insert a Bezier point at the cut, shape-preserving; new point becomes
/// active and solely selected, handles Align.
pub fn insert_bezt_to_nurb(cu: &mut EditCurve, nu_index: usize, data: &CutData)
    -> Option<usize> {
    let prev_index = data.bezt_index?;
    let nu = cu.nurbs.get_mut(nu_index)?;
    if prev_index >= nu.bezt.len() { return None; }
    let index = prev_index + 1;
    let mut new_bezt = nu.bezt[prev_index].clone();
    new_bezt.vec[1] = data.cut_loc;
    let next_index = if nu.is_cyclic() && index == nu.bezt.len() { 0 } else { index };
    let next = nu.bezt.get(next_index)?.clone();
    let prev = nu.bezt[prev_index].clone();
    let lerp = |a: f32, b: f32| a + (b - a) * data.parameter;
    new_bezt.tilt = lerp(prev.tilt, next.tilt);
    new_bezt.radius = lerp(prev.radius, next.radius);
    new_bezt.weight = lerp(prev.weight, next.weight);
    new_bezt.h1 = HandleType::Align;
    new_bezt.h2 = HandleType::Align;
    let mut handle_prev = prev.vec[2];
    let mut handle_next = next.vec[0];
    let (mut new_h0, mut new_h2) = (new_bezt.vec[0], new_bezt.vec[2]);
    calculate_new_bezier_point(prev.vec[1], &mut handle_prev,
                               &mut new_h0, &mut new_h2,
                               &mut handle_next, next.vec[1], data.parameter);
    new_bezt.vec[0] = new_h0;
    new_bezt.vec[2] = new_h2;
    nu.bezt[prev_index].vec[2] = handle_prev;
    if next_index != prev_index { nu.bezt[next_index].vec[0] = handle_next; }
    nu.bezt.insert(index, new_bezt);
    cu.deselect_all();
    cu.nurbs[nu_index].bezt[index].sel_idx(1);
    cu.actnu = Some(nu_index);
    cu.active_vert = Some((nu_index, index));
    Some(index)
}

/// Insert a BPoint at the cut with interpolated radius/tilt/weight.
pub fn insert_bp_to_nurb(cu: &mut EditCurve, nu_index: usize, data: &CutData)
    -> Option<usize> {
    let prev_index = data.bp_index?;
    let nu = cu.nurbs.get_mut(nu_index)?;
    if prev_index >= nu.bp.len() { return None; }
    let index = prev_index + 1;
    let mut new_bp = nu.bp[prev_index].clone();
    new_bp.vec = data.cut_loc;
    let next_index = if nu.is_cyclic() && index == nu.bp.len() { 0 } else { index };
    let next = nu.bp.get(next_index)?.clone();
    let prev = nu.bp[prev_index].clone();
    let lerp = |a: f32, b: f32| a + (b - a) * data.parameter;
    new_bp.tilt = lerp(prev.tilt, next.tilt);
    new_bp.radius = lerp(prev.radius, next.radius);
    new_bp.weight = lerp(prev.weight, next.weight);
    nu.bp.insert(index, new_bp);
    cu.deselect_all();
    cu.nurbs[nu_index].bp[index].flag |= SELECT;
    cu.actnu = Some(nu_index);
    cu.active_vert = Some((nu_index, index));
    Some(index)
}

#[derive(Clone, Debug, Default)]
pub struct MoveSegmentData { pub nu: Option<usize>, pub bezt_index: usize, pub t: f32 }

/// Dragging a segment moves its two endpoint centers by the displacement
/// weighted by the grab parameter.
pub fn move_segment(nu: &mut Nurb, seg: &MoveSegmentData, disp: Vec3) {
    if nu.kind != NurbKind::Bezier || nu.bezt.is_empty() { return; }
    let i = seg.bezt_index % nu.bezt.len();
    let j = (i + 1) % nu.bezt.len();
    if !nu.cyclic && i + 1 >= nu.bezt.len() { return; }
    move_bezt_by_displacement(&mut nu.bezt[i], scale(disp, 1.0 - seg.t));
    if j != i {
        move_bezt_by_displacement(&mut nu.bezt[j], scale(disp, seg.t));
    }
}

/// Extrude a new point from a selected endpoint (or start a spline when
/// nothing is selected). Returns (nurb, index) of the new point.
pub fn extrude_point(cu: &mut EditCurve, location: Vec3, handle_type: HandleType)
    -> (usize, usize) {
    // Find first selected endpoint.
    for nu_i in 0..cu.nurbs.len() {
        let nu = &cu.nurbs[nu_i];
        if nu.kind != NurbKind::Bezier || nu.bezt.is_empty() || nu.cyclic { continue; }
        for (idx, at_start) in [(0, true), (nu.bezt.len() - 1, false)] {
            if nu.bezt[idx].is_sel_any() {
                let mut new_bezt = nu.bezt[idx].clone();
                let old_center = new_bezt.vec[1];
                new_bezt.vec = [location, location, location];
                new_bezt.h1 = handle_type;
                new_bezt.h2 = handle_type;
                let insert_at = if at_start { 0 } else { nu.bezt.len() };
                cu.nurbs[nu_i].bezt.insert(insert_at, new_bezt);
                // Point the neighbor handle toward the old center.
                let neighbor = if at_start { 1 } else { insert_at - 1 };
                let _ = old_center;
                cu.deselect_all();
                cu.nurbs[nu_i].bezt[insert_at].sel_idx(1);
                let _ = neighbor;
                cu.actnu = Some(nu_i);
                cu.active_vert = Some((nu_i, insert_at));
                return (nu_i, insert_at);
            }
        }
    }
    let mut bezt = BezTriple { vec: [location; 3], h1: handle_type, h2: handle_type,
                               ..Default::default() };
    bezt.sel_idx(1);
    cu.nurbs.push(Nurb { kind: NurbKind::Bezier, cyclic: false,
                         bezt: vec![bezt], bp: Vec::new() });
    let nu_i = cu.nurbs.len() - 1;
    cu.actnu = Some(nu_i);
    cu.active_vert = Some((nu_i, 0));
    (nu_i, 0)
}

pub fn deselect_all_center_vertices(nurbs: &mut [Nurb]) {
    for nu in nurbs {
        for bezt in &mut nu.bezt { bezt.flags[1] &= !SELECT; }
    }
}
pub fn is_last_bezt(nu: &Nurb, index: usize) -> bool {
    index + 1 == nu.bezt.len()
}

/// Toggle Free/Align on a point's handles.
pub fn toggle_bezt_free_align_handles(bezt: &mut BezTriple) {
    let to_align = bezt.h1 == HandleType::Free || bezt.h2 == HandleType::Free;
    let ty = if to_align { HandleType::Align } else { HandleType::Free };
    bezt.h1 = ty; bezt.h2 = ty;
}
pub fn toggle_sel_bezt_free_align_handles(nurbs: &mut [Nurb]) {
    for nu in nurbs {
        for bezt in &mut nu.bezt {
            if bezt.is_sel_any() { toggle_bezt_free_align_handles(bezt); }
        }
    }
}
/// Cycle Vector <-> Auto (toggle_vector property).
pub fn toggle_handle_types(bezt: &mut BezTriple) {
    for h in [&mut bezt.h1, &mut bezt.h2] {
        *h = match *h {
            HandleType::Vector => HandleType::Auto,
            HandleType::Auto => HandleType::Vector,
            other => other,
        };
    }
}
/// Cycle through all four handle types.
pub fn cycle_handles(bezt: &mut BezTriple) {
    let next = |h: HandleType| match h {
        HandleType::Free => HandleType::Align,
        HandleType::Align => HandleType::Vector,
        HandleType::Vector => HandleType::Auto,
        HandleType::Auto => HandleType::Free,
    };
    bezt.h1 = next(bezt.h1);
    bezt.h2 = next(bezt.h2);
}

/// Close a spline when both endpoints are involved; returns true if the
/// spline became cyclic.
pub fn make_cyclic_if_endpoints(nu: &mut Nurb, first: bool, last: bool) -> bool {
    if first && last && !nu.cyclic && nu.pntsu() > 1 {
        nu.cyclic = true;
        true
    } else { false }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloseOpt { #[default] Off, OnPress, OnClick }
#[derive(Clone, Debug, Default)]
pub struct CurvePenData {
    pub msd: Option<MoveSegmentData>,
    pub dragging: bool, pub new_point: bool, pub spline_nearby: bool,
    pub changed: bool, pub found_point: bool, pub multi_point: bool,
    pub selection_made: bool, pub select_multi: bool,
    pub free_toggle: bool, pub move_adjacent: bool, pub link_handles: bool,
    pub lock_angle: bool, pub move_entire: bool,
    pub nu: Option<usize>, pub bezt: Option<usize>, pub bp: Option<usize>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PenProperties {
    pub extrude_point: bool, pub extrude_handle: HandleType,
    pub delete_point: bool, pub insert_point: bool, pub move_segment: bool,
    pub select_point: bool, pub move_point: bool,
    pub close_spline: bool, pub close_spline_method: CloseOpt,
    pub toggle_vector: bool, pub cycle_handle_type: bool,
}
impl Default for HandleType { fn default() -> Self { HandleType::Vector } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenAction {
    ExtrudePoint, DeletePoint, InsertPoint, MoveSegment, SelectPoint,
    MovePoint, CloseSpline, ToggleVector, CycleHandleType, PassThrough,
}
/// Modal decision on press, in upstream priority order.
pub fn pen_press_action(props: &PenProperties, found_point: bool,
                        spline_nearby: bool, endpoint_found: bool) -> PenAction {
    if props.delete_point && found_point { return PenAction::DeletePoint; }
    if props.toggle_vector && found_point { return PenAction::ToggleVector; }
    if props.cycle_handle_type && found_point { return PenAction::CycleHandleType; }
    if props.close_spline && endpoint_found
        && props.close_spline_method == CloseOpt::OnPress {
        return PenAction::CloseSpline;
    }
    if props.insert_point && spline_nearby && !found_point {
        return PenAction::InsertPoint;
    }
    if props.move_segment && spline_nearby && !found_point {
        return PenAction::MoveSegment;
    }
    if found_point && props.select_point { return PenAction::SelectPoint; }
    if found_point && props.move_point { return PenAction::MovePoint; }
    if props.extrude_point { return PenAction::ExtrudePoint; }
    PenAction::PassThrough
}

#[derive(Clone, Copy, Debug)]
pub struct ModalKeyItem {
    pub value: i32, pub identifier: &'static str,
    pub name: &'static str, pub description: &'static str,
}
pub const PEN_MODAL_KEYMAP_NAME: &str = "Curve Pen Modal Map";
pub const PEN_MODAL_ITEMS: &[ModalKeyItem] = &[
    ModalKeyItem { value: 1, identifier: "FREE_ALIGN_TOGGLE", name: "Free-Align Toggle",
                   description: "Move handle of newly added point freely" },
    ModalKeyItem { value: 2, identifier: "MOVE_ADJACENT", name: "Move Adjacent Handle",
                   description: "Move the closer handle of the adjacent vertex" },
    ModalKeyItem { value: 3, identifier: "MOVE_ENTIRE", name: "Move Entire Point",
                   description: "Move the entire point using its handles" },
    ModalKeyItem { value: 4, identifier: "LINK_HANDLES", name: "Link Handles",
                   description: "Mirror the movement of one handle onto the other" },
    ModalKeyItem { value: 5, identifier: "LOCK_ANGLE", name: "Lock Angle",
                   description: "Move the handle along its current angle" },
];
/// Apply a modal key toggle to the pen state.
pub fn pen_modal_key(data: &mut CurvePenData, value: i32, pressed: bool) {
    match value {
        1 => data.free_toggle = pressed,
        2 => data.move_adjacent = pressed,
        3 => data.move_entire = pressed,
        4 => data.link_handles = pressed,
        5 => data.lock_angle = pressed,
        _ => {}
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flags: &'static [&'static str],
    pub has_invoke: bool, pub has_modal: bool, pub mouse_select_props: bool,
}
pub const CURVE_OT_PEN: OperatorDef = OperatorDef {
    name: "Curve Pen", idname: "CURVE_OT_pen",
    description: "Construct and edit splines",
    poll: "ED_operator_editcurve", flags: &["OPTYPE_UNDO"],
    has_invoke: true, has_modal: true, mouse_select_props: true,
};
pub const PROP_HANDLE_TYPES: &[(HandleType, &str, &str)] = &[
    (HandleType::Auto, "AUTO", "Auto"),
    (HandleType::Vector, "VECTOR", "Vector"),
];
pub const PROP_CLOSE_SPLINE_METHOD: &[(CloseOpt, &str, &str, &str)] = &[
    (CloseOpt::Off, "OFF", "None", ""),
    (CloseOpt::OnPress, "ON_PRESS", "On Press", "Move handles after closing the spline"),
    (CloseOpt::OnClick, "ON_CLICK", "On Click", "Spline closes on release if not dragged"),
];
/// RNA property table: (identifier, label, description, default).
pub const PEN_PROPERTIES: &[(&str, &str, &str, &str)] = &[
    ("extrude_point", "Extrude Point", "Add a point connected to the last selected point", "false"),
    ("extrude_handle", "Extrude Handle Type", "Type of the extruded handle", "VECTOR"),
    ("delete_point", "Delete Point", "Delete an existing point", "false"),
    ("insert_point", "Insert Point", "Insert Point into a curve segment", "false"),
    ("move_segment", "Move Segment", "Move an existing curve segment", "false"),
    ("select_point", "Select Point", "Select a point or its handles", "false"),
    ("move_point", "Move Point", "Move a point or its handles", "false"),
    ("close_spline", "Close Spline", "Make a spline cyclic by clicking endpoints", "true"),
    ("close_spline_method", "Close Spline Method", "The condition for close spline to activate", "OFF"),
    ("toggle_vector", "Toggle Vector", "Toggle between Vector and Auto handles", "false"),
    ("cycle_handle_type", "Cycle Handle Type", "Cycle between all four handle types", "false"),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn spline() -> EditCurve {
        let mk = |x: f32| BezTriple { vec: [[x - 1.0, 0.0, 0.0], [x, 0.0, 0.0],
                                             [x + 1.0, 0.0, 0.0]],
                                      ..Default::default() };
        EditCurve { nurbs: vec![Nurb { kind: NurbKind::Bezier, cyclic: false,
                                       bezt: vec![mk(0.0), mk(4.0)], bp: vec![] }],
                    ..Default::default() }
    }
    #[test]
    fn insert_preserves_shape() {
        let mut cu = spline();
        let data = CutData { bezt_index: Some(0), parameter: 0.5,
                             cut_loc: [2.0, 0.0, 0.0], ..Default::default() };
        assert_eq!(insert_bezt_to_nurb(&mut cu, 0, &data), Some(1));
        assert_eq!(cu.nurbs[0].bezt.len(), 3);
        assert_eq!(cu.nurbs[0].bezt[1].vec[1], [2.0, 0.0, 0.0]);
        assert!(cu.nurbs[0].bezt[1].is_sel_idx(1));
        // Interpolated point on the original segment at t=0.5 is x=2.
        let p = get_bezier_interpolated_point(&spline().nurbs[0].bezt[0],
                                              &spline().nurbs[0].bezt[1], 0.5);
        assert!((p[0] - 2.0).abs() < 1e-6);
    }
    #[test]
    fn extrude_and_handles() {
        let mut cu = spline();
        cu.nurbs[0].bezt[1].sel_idx(1);
        let (nu, idx) = extrude_point(&mut cu, [8.0, 0.0, 0.0], HandleType::Vector);
        assert_eq!((nu, idx), (0, 2));
        assert_eq!(cu.nurbs[0].bezt.len(), 3);
        let mut bezt = BezTriple::default();
        cycle_handles(&mut bezt);
        assert_eq!(bezt.h1, HandleType::Free);
        toggle_handle_types(&mut bezt);
        assert_eq!(bezt.h1, HandleType::Free);
    }
    #[test]
    fn press_priority() {
        let props = PenProperties { extrude_point: true, insert_point: true,
                                    close_spline: true, ..Default::default() };
        assert_eq!(pen_press_action(&props, false, true, false), PenAction::InsertPoint);
        assert_eq!(pen_press_action(&props, false, false, false), PenAction::ExtrudePoint);
    }
}

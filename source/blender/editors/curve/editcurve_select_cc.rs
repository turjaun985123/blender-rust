//! Selection operators and queries for legacy curve/surface edit mode.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve_select.cc";
pub const ORIGINAL_LINES: u32 = 2115;
pub const STATUS: &str = "written-partial: picking/viewport and RNA host recorded as actions; similar-direction uses caller-supplied normals";
pub const SELECT: u8 = 1;

pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NurbKind { Bezier, Poly, Nurbs }
#[derive(Clone, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3], pub flags: [u8; 3], pub hide: bool,
    pub h1: u8, pub h2: u8, pub radius: f32, pub weight: f32,
}
impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 3]; 3], flags: [0; 3], hide: false,
               h1: 0, h2: 0, radius: 1.0, weight: 1.0 }
    }
}
impl BezTriple {
    pub fn center_selected(&self) -> bool { self.flags[1] & SELECT != 0 }
    pub fn any_selected(&self, handles_visible: bool) -> bool {
        if handles_visible { self.flags.iter().any(|f| f & SELECT != 0) }
        else { self.center_selected() }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BPoint {
    pub vec: Vec3, pub flag: u8, pub hide: bool, pub radius: f32, pub weight: f32,
}
impl Default for BPoint {
    fn default() -> Self {
        Self { vec: [0.0; 3], flag: 0, hide: false, radius: 1.0, weight: 1.0 }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nurb {
    pub kind: NurbKind, pub cyclic: bool, pub pntsu: usize, pub pntsv: usize,
    pub bezt: Vec<BezTriple>, pub bp: Vec<BPoint>,
}
impl Default for NurbKind { fn default() -> Self { NurbKind::Bezier } }
impl Nurb {
    pub fn point_count(&self) -> usize {
        if self.kind == NurbKind::Bezier { self.bezt.len() }
        else { self.pntsu * self.pntsv.max(1) }
    }
    pub fn point_selected(&self, i: usize, handles_visible: bool) -> bool {
        if self.kind == NurbKind::Bezier {
            self.bezt.get(i).map(|b| b.any_selected(handles_visible)).unwrap_or(false)
        } else {
            self.bp.get(i).map(|b| b.flag & SELECT != 0).unwrap_or(false)
        }
    }
    pub fn point_hidden(&self, i: usize) -> bool {
        if self.kind == NurbKind::Bezier {
            self.bezt.get(i).map(|b| b.hide).unwrap_or(true)
        } else { self.bp.get(i).map(|b| b.hide).unwrap_or(true) }
    }
    pub fn point_pos(&self, i: usize) -> Vec3 {
        if self.kind == NurbKind::Bezier {
            self.bezt.get(i).map(|b| b.vec[1]).unwrap_or([0.0; 3])
        } else { self.bp.get(i).map(|b| b.vec).unwrap_or([0.0; 3]) }
    }
    /// Neighbors along the spline (U direction, cyclic wraps; surfaces
    /// also connect V neighbors).
    pub fn neighbors(&self, i: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if self.kind == NurbKind::Bezier || self.pntsv <= 1 {
            let n = self.point_count();
            if n == 0 { return out; }
            if i > 0 { out.push(i - 1); } else if self.cyclic && n > 1 { out.push(n - 1); }
            if i + 1 < n { out.push(i + 1); } else if self.cyclic && n > 1 { out.push(0); }
        } else {
            let (u, v) = (i % self.pntsu, i / self.pntsu);
            if u > 0 { out.push(i - 1); }
            if u + 1 < self.pntsu { out.push(i + 1); }
            if v > 0 { out.push(i - self.pntsu); }
            if v + 1 < self.pntsv { out.push(i + self.pntsu); }
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibleTypes { Visible, Hidden }

pub fn select_beztriple(bezt: &mut BezTriple, selstatus: bool, flag: u8,
                        hidden: VisibleTypes) -> bool {
    if !bezt.hide || hidden == VisibleTypes::Hidden {
        for f in &mut bezt.flags {
            if selstatus { *f |= flag; } else { *f &= !flag; }
        }
        true
    } else { false }
}
pub fn select_bpoint(bp: &mut BPoint, selstatus: bool, flag: u8, hidden: bool) -> bool {
    if !bp.hide || hidden {
        if selstatus { bp.flag |= flag; } else { bp.flag &= !flag; }
        true
    } else { false }
}
pub fn swap_selection_beztriple(bezt: &mut BezTriple) -> bool {
    let target = !bezt.center_selected();
    select_beztriple(bezt, target, SELECT, VisibleTypes::Visible)
}
pub fn swap_selection_bpoint(bp: &mut BPoint) -> bool {
    let target = bp.flag & SELECT == 0;
    select_bpoint(bp, target, SELECT, false)
}

pub fn ed_curve_nurb_select_check(nu: &Nurb, handles_visible: bool) -> bool {
    (0..nu.point_count()).any(|i| !nu.point_hidden(i)
        && nu.point_selected(i, handles_visible))
}
pub fn ed_curve_nurb_select_count(nu: &Nurb, handles_visible: bool) -> usize {
    (0..nu.point_count())
        .filter(|&i| !nu.point_hidden(i) && nu.point_selected(i, handles_visible))
        .count()
}
/// Select all visible points of a spline; returns whether anything changed.
pub fn ed_curve_nurb_select_all(nu: &mut Nurb) -> bool {
    let mut changed = false;
    if nu.kind == NurbKind::Bezier {
        for bezt in &mut nu.bezt {
            if !bezt.hide && !bezt.any_selected(true) { changed = true; }
            select_beztriple(bezt, true, SELECT, VisibleTypes::Visible);
        }
    } else {
        for bp in &mut nu.bp {
            if !bp.hide && bp.flag & SELECT == 0 { changed = true; }
            select_bpoint(bp, true, SELECT, false);
        }
    }
    changed
}
pub fn ed_curve_select_all(nurbs: &mut [Nurb]) -> bool {
    nurbs.iter_mut().map(ed_curve_nurb_select_all).fold(false, |a, b| a || b)
}
pub fn ed_curve_nurb_deselect_all(nu: &mut Nurb) -> bool {
    let mut changed = false;
    if nu.kind == NurbKind::Bezier {
        for bezt in &mut nu.bezt {
            if bezt.any_selected(true) { changed = true; }
            select_beztriple(bezt, false, SELECT, VisibleTypes::Hidden);
        }
    } else {
        for bp in &mut nu.bp {
            if bp.flag & SELECT != 0 { changed = true; }
            select_bpoint(bp, false, SELECT, true);
        }
    }
    changed
}
pub fn ed_curve_select_count(nurbs: &[Nurb], handles_visible: bool) -> usize {
    nurbs.iter().map(|nu| ed_curve_nurb_select_count(nu, handles_visible)).sum()
}
pub fn ed_curve_select_check(nurbs: &[Nurb], handles_visible: bool) -> bool {
    nurbs.iter().any(|nu| ed_curve_nurb_select_check(nu, handles_visible))
}
pub fn ed_curve_deselect_all(nurbs: &mut [Nurb]) -> bool {
    nurbs.iter_mut().map(ed_curve_nurb_deselect_all).fold(false, |a, b| a || b)
}
/// Multi-object deselect; caller records the select recalc tag per object.
pub fn ed_curve_deselect_all_multi(objects: &mut [Vec<Nurb>]) -> bool {
    objects.iter_mut().map(|n| ed_curve_deselect_all(n)).fold(false, |a, b| a || b)
}
pub fn ed_curve_select_swap(nurbs: &mut [Nurb], hide_handles: bool) -> bool {
    let mut changed = false;
    for nu in nurbs {
        if nu.kind == NurbKind::Bezier {
            for bezt in &mut nu.bezt {
                if hide_handles {
                    let target = !bezt.center_selected();
                    changed |= select_beztriple(bezt, target, SELECT, VisibleTypes::Visible);
                } else {
                    changed |= swap_selection_beztriple(bezt);
                }
            }
        } else {
            for bp in &mut nu.bp { changed |= swap_selection_bpoint(bp); }
        }
    }
    changed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Select, Deselect, Invert, Toggle }
/// `de_select_all_exec`: Toggle resolves to Select when nothing is
/// selected, Deselect otherwise.
pub fn select_all_exec(nurbs: &mut [Nurb], action: SelectAction,
                       handles_visible: bool) -> bool {
    let action = match action {
        SelectAction::Toggle => {
            if ed_curve_select_check(nurbs, handles_visible) {
                SelectAction::Deselect
            } else { SelectAction::Select }
        }
        other => other,
    };
    match action {
        SelectAction::Select => ed_curve_select_all(nurbs),
        SelectAction::Deselect => ed_curve_deselect_all(nurbs),
        SelectAction::Invert => ed_curve_select_swap(nurbs, !handles_visible),
        SelectAction::Toggle => unreachable!(),
    }
}

/// Select first/last visible point of each spline (`selectend_nurb`).
/// With `doswap`, an already-selected endpoint is deselected instead.
pub fn select_end(nurbs: &mut [Nurb], first: bool, doswap: bool, selstatus: bool) {
    for nu in nurbs {
        let count = nu.point_count();
        let order: Vec<usize> = if first { (0..count).collect() }
                                else { (0..count).rev().collect() };
        for i in order {
            if nu.point_hidden(i) { continue; }
            let target = if doswap { !nu.point_selected(i, true) } else { selstatus };
            if nu.kind == NurbKind::Bezier {
                select_beztriple(&mut nu.bezt[i], target, SELECT, VisibleTypes::Visible);
            } else {
                select_bpoint(&mut nu.bp[i], target, SELECT, false);
            }
            break;
        }
    }
}

/// Select linked: every spline containing a selected point is fully
/// selected (curves have no branching topology).
pub fn select_linked(nurbs: &mut [Nurb], handles_visible: bool) -> bool {
    let mut changed = false;
    for nu in nurbs {
        if ed_curve_nurb_select_check(nu, handles_visible) {
            changed |= ed_curve_nurb_select_all(nu);
        }
    }
    changed
}
/// Pick variant: select/deselect the whole spline under the cursor.
pub fn select_linked_pick(nurbs: &mut [Nurb], picked: Option<usize>, select: bool) -> bool {
    let Some(nu_i) = picked else { return false };
    let Some(nu) = nurbs.get_mut(nu_i) else { return false };
    if select { ed_curve_nurb_select_all(nu) } else { ed_curve_nurb_deselect_all(nu) }
}

/// Select row: U row of the active surface point; successive use on the
/// same point switches to the V column (`switch_direction`).
pub fn select_row(nu: &mut Nurb, active: usize, switch_direction: bool) -> bool {
    if nu.pntsv <= 1 || nu.pntsu == 0 { return false; }
    let (u, v) = (active % nu.pntsu, active / nu.pntsu);
    let indices: Vec<usize> = if switch_direction {
        (0..nu.pntsv).map(|vv| vv * nu.pntsu + u).collect()
    } else {
        (0..nu.pntsu).map(|uu| v * nu.pntsu + uu).collect()
    };
    let mut changed = false;
    for i in indices {
        if let Some(bp) = nu.bp.get_mut(i) {
            changed |= bp.flag & SELECT == 0;
            select_bpoint(bp, true, SELECT, false);
        }
    }
    changed
}

/// Adjacent selection step: next/previous along each spline, wrapping on
/// cyclic splines. Selection moves (old points deselect unless the new
/// point was already selected as part of a run — upstream selects the
/// neighbor and deselects the source when it has no selected predecessor).
pub fn select_adjacent(nurbs: &mut [Nurb], forward: bool) {
    for nu in nurbs {
        let n = nu.point_count();
        if n == 0 { continue; }
        let was: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
        let mut now = was.clone();
        for i in 0..n {
            if !was[i] || nu.point_hidden(i) { continue; }
            let j = if forward {
                if i + 1 < n { Some(i + 1) } else if nu.cyclic { Some(0) } else { None }
            } else if i > 0 { Some(i - 1) } else if nu.cyclic { Some(n - 1) } else { None };
            if let Some(j) = j {
                now[j] = true;
                // Deselect source unless the point behind it is selected
                // (keeps runs intact while extending the front).
                let behind = if forward {
                    if i > 0 { Some(i - 1) } else if nu.cyclic { Some(n - 1) } else { None }
                } else if i + 1 < n { Some(i + 1) } else if nu.cyclic { Some(0) } else { None };
                if !behind.map(|b| was[b]).unwrap_or(false) {
                    now[i] = false;
                }
            }
        }
        apply_point_selection(nu, &now);
    }
}
fn apply_point_selection(nu: &mut Nurb, sel: &[bool]) {
    if nu.kind == NurbKind::Bezier {
        for (bezt, &s) in nu.bezt.iter_mut().zip(sel) {
            select_beztriple(bezt, s, SELECT, VisibleTypes::Visible);
        }
    } else {
        for (bp, &s) in nu.bp.iter_mut().zip(sel) {
            select_bpoint(bp, s, SELECT, false);
        }
    }
}

/// Select more: neighbors of selected points become selected.
pub fn select_more(nurbs: &mut [Nurb]) {
    for nu in nurbs {
        let n = nu.point_count();
        let was: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
        let mut now = was.clone();
        for i in 0..n {
            if was[i] {
                for j in nu.neighbors(i) { now[j] = true; }
            }
        }
        apply_point_selection(nu, &now);
    }
}
/// Select less: selected points with an unselected neighbor (or at an
/// open end) are deselected.
pub fn select_less(nurbs: &mut [Nurb]) {
    for nu in nurbs {
        let n = nu.point_count();
        let was: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
        let mut now = was.clone();
        for i in 0..n {
            if !was[i] { continue; }
            let neighbors = nu.neighbors(i);
            let boundary = neighbors.iter().any(|&j| !was[j])
                || (!nu.cyclic && nu.pntsv <= 1 && (i == 0 || i + 1 == n));
            if boundary { now[i] = false; }
        }
        apply_point_selection(nu, &now);
    }
}

/// Deterministic RNG stand-in for select-random.
#[derive(Clone, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Self(if seed == 0 { 0x2545_f491 } else { seed }) }
    pub fn get_float(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}
/// Select random: each point selected with probability `ratio`
/// (action Select) or deselected with that probability.
pub fn select_random(nurbs: &mut [Nurb], action: SelectAction, ratio: f32,
                     seed: u32, object_name_hash: u32) {
    let mut rng = Rng::new(seed.wrapping_add(object_name_hash));
    let select = action == SelectAction::Select;
    for nu in nurbs {
        let n = nu.point_count();
        let mut now: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
        for slot in &mut now {
            if rng.get_float() < ratio { *slot = select; }
        }
        apply_point_selection(nu, &now);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CheckerIntervalParams { pub nth: usize, pub skip: usize, pub offset: usize }
/// Checker deselect: within each run of selected points, keep `skip`,
/// deselect `nth`, starting after `offset` (upstream interval params).
pub fn select_nth(nurbs: &mut [Nurb], params: CheckerIntervalParams) -> bool {
    let mut changed = false;
    for nu in nurbs {
        let n = nu.point_count();
        let was: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
        let mut now = was.clone();
        let mut counter = 0usize;
        for i in 0..n {
            if !was[i] { counter = 0; continue; }
            let pos = counter;
            counter += 1;
            if pos < params.offset { continue; }
            let cycle = params.nth + params.skip;
            if cycle > 0 && (pos - params.offset) % cycle < params.nth {
                now[i] = false;
                changed = true;
            }
        }
        apply_point_selection(nu, &now);
    }
    changed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilarType { Type, Radius, Weight, Direction }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilarCompare { Equal, Greater, Less }
fn compare(value: f32, reference: f32, cmp: SimilarCompare, threshold: f32) -> bool {
    match cmp {
        SimilarCompare::Equal => (value - reference).abs() <= threshold,
        SimilarCompare::Greater => value > reference + threshold,
        SimilarCompare::Less => value < reference - threshold,
    }
}
/// Select similar by handle type / radius / weight / direction, using the
/// active point as reference. Direction compares caller-supplied normals
/// by dot product against `1 - threshold`.
pub fn select_similar(nurbs: &mut [Nurb], active: (usize, usize), ty: SimilarType,
                      cmp: SimilarCompare, threshold: f32,
                      directions: Option<&[Vec<Vec3>]>) -> bool {
    let Some(reference_nu) = nurbs.get(active.0) else { return false };
    let (ref_radius, ref_weight, ref_h) = if reference_nu.kind == NurbKind::Bezier {
        reference_nu.bezt.get(active.1)
            .map(|b| (b.radius, b.weight, (b.h1, b.h2))).unwrap_or((1.0, 1.0, (0, 0)))
    } else {
        reference_nu.bp.get(active.1)
            .map(|b| (b.radius, b.weight, (0, 0))).unwrap_or((1.0, 1.0, (0, 0)))
    };
    let ref_dir = directions.and_then(|d| d.get(active.0))
        .and_then(|d| d.get(active.1)).copied().unwrap_or([0.0, 0.0, 1.0]);
    let mut changed = false;
    for (nu_i, nu) in nurbs.iter_mut().enumerate() {
        let n = nu.point_count();
        let mut now: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
        for i in 0..n {
            if nu.point_hidden(i) { continue; }
            let matches = match ty {
                SimilarType::Type => nu.kind == NurbKind::Bezier
                    && nu.bezt.get(i).map(|b| (b.h1, b.h2) == ref_h).unwrap_or(false),
                SimilarType::Radius => {
                    let r = if nu.kind == NurbKind::Bezier {
                        nu.bezt[i].radius
                    } else { nu.bp[i].radius };
                    compare(r, ref_radius, cmp, threshold)
                }
                SimilarType::Weight => {
                    let w = if nu.kind == NurbKind::Bezier {
                        nu.bezt[i].weight
                    } else { nu.bp[i].weight };
                    compare(w, ref_weight, cmp, threshold)
                }
                SimilarType::Direction => {
                    let d = directions.and_then(|d| d.get(nu_i))
                        .and_then(|d| d.get(i)).copied().unwrap_or([0.0; 3]);
                    let dot = d[0] * ref_dir[0] + d[1] * ref_dir[1] + d[2] * ref_dir[2];
                    compare(dot, 1.0, cmp, threshold)
                }
            };
            if matches && !now[i] { now[i] = true; changed = true; }
        }
        apply_point_selection(nu, &now);
    }
    changed
}

fn dist(a: Vec3, b: Vec3) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
/// Shortest path between two points of one spline (Dijkstra over neighbor
/// edges weighted by segment length; surfaces use the grid). Returns the
/// path indices, empty when unreachable.
pub fn shortest_path(nu: &Nurb, src: usize, dst: usize) -> Vec<usize> {
    let n = nu.point_count();
    if src >= n || dst >= n { return Vec::new(); }
    let mut dists = vec![f32::INFINITY; n];
    let mut prev = vec![usize::MAX; n];
    let mut visited = vec![false; n];
    dists[src] = 0.0;
    loop {
        let mut current: Option<usize> = None;
        for i in 0..n {
            if !visited[i] && dists[i] < current.map(|c| dists[c]).unwrap_or(f32::INFINITY) {
                current = Some(i);
            }
        }
        let Some(u) = current else { break };
        if u == dst { break; }
        visited[u] = true;
        for v in nu.neighbors(u) {
            let w = dist(nu.point_pos(u), nu.point_pos(v));
            if dists[u] + w < dists[v] {
                dists[v] = dists[u] + w;
                prev[v] = u;
            }
        }
    }
    if dists[dst].is_infinite() { return Vec::new(); }
    let mut path = vec![dst];
    let mut at = dst;
    while at != src {
        at = prev[at];
        if at == usize::MAX { return Vec::new(); }
        path.push(at);
    }
    path.reverse();
    path
}
/// Pick shortest path: select the path from the active point to `picked`.
pub fn shortest_path_pick(nu: &mut Nurb, active: usize, picked: usize) -> bool {
    let path = shortest_path(nu, active, picked);
    if path.is_empty() { return false; }
    let n = nu.point_count();
    let mut now: Vec<bool> = (0..n).map(|i| nu.point_selected(i, true)).collect();
    for i in path { now[i] = true; }
    apply_point_selection(nu, &now);
    true
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flags: &'static [&'static str],
    pub callbacks: &'static [&'static str], pub properties: &'static [&'static str],
}
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "(De)select First", idname: "CURVE_OT_de_select_first",
        description: "(De)select first of visible part of each NURBS",
        poll: "ED_operator_editcurve", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "(De)select Last", idname: "CURVE_OT_de_select_last",
        description: "(De)select last of visible part of each NURBS",
        poll: "ED_operator_editcurve", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "(De)select All", idname: "CURVE_OT_select_all",
        description: "(De)select all control points",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO, callbacks: &["exec"],
        properties: &["action"] },
    OperatorDef { name: "Select Linked All", idname: "CURVE_OT_select_linked",
        description: "Select all control points linked to the current selection",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO,
        callbacks: &["exec", "invoke"], properties: &[] },
    OperatorDef { name: "Select Linked", idname: "CURVE_OT_select_linked_pick",
        description: "Select all control points linked to already selected ones",
        poll: "ED_operator_editsurfcurve_region_view3d", flags: REG_UNDO,
        callbacks: &["invoke"], properties: &["deselect"] },
    OperatorDef { name: "Select Control Point Row", idname: "CURVE_OT_select_row",
        description: "Select a row of control points including active one. Successive use on the same point switches between U/V directions",
        poll: "ED_operator_editsurf", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Select Next", idname: "CURVE_OT_select_next",
        description: "Select control points following already selected ones along the curves",
        poll: "ED_operator_editcurve", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Select Previous", idname: "CURVE_OT_select_previous",
        description: "Select control points preceding already selected ones along the curves",
        poll: "ED_operator_editcurve", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Select More", idname: "CURVE_OT_select_more",
        description: "Select control points at the boundary of each selection region",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Select Less", idname: "CURVE_OT_select_less",
        description: "Deselect control points at the boundary of each selection region",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO, callbacks: &["exec"], properties: &[] },
    OperatorDef { name: "Select Random", idname: "CURVE_OT_select_random",
        description: "Randomly select some control points",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO, callbacks: &["exec"],
        properties: &["action", "ratio", "seed"] },
    OperatorDef { name: "Checker Deselect", idname: "CURVE_OT_select_nth",
        description: "Deselect every Nth point starting from the active one",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO, callbacks: &["exec"],
        properties: &["nth", "skip", "offset"] },
    OperatorDef { name: "Select Similar", idname: "CURVE_OT_select_similar",
        description: "Select similar curve points by property type",
        poll: "ED_operator_editsurfcurve", flags: REG_UNDO,
        callbacks: &["invoke:WM_menu_invoke", "exec"],
        properties: &["type=WEIGHT", "compare=EQUAL", "threshold=0.1"] },
    OperatorDef { name: "Pick Shortest Path", idname: "CURVE_OT_shortest_path_pick",
        description: "Select shortest path between two selections",
        poll: "ED_operator_editsurfcurve_region_view3d", flags: REG_UNDO,
        callbacks: &["invoke"], properties: &[] },
];
pub const SIMILAR_TYPES: &[(&str, &str)] = &[
    ("TYPE", "Type"), ("RADIUS", "Radius"), ("WEIGHT", "Weight"),
    ("DIRECTION", "Direction"),
];
pub const SIMILAR_COMPARE: &[(&str, &str)] = &[
    ("EQUAL", "Equal"), ("GREATER", "Greater"), ("LESS", "Less"),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn spline(sel: &[bool]) -> Vec<Nurb> {
        vec![Nurb { kind: NurbKind::Bezier, cyclic: false, pntsu: sel.len(), pntsv: 1,
            bp: vec![], bezt: sel.iter().enumerate().map(|(i, &s)| BezTriple {
                vec: [[0.0; 3], [i as f32, 0.0, 0.0], [0.0; 3]],
                flags: if s { [SELECT; 3] } else { [0; 3] },
                ..Default::default() }).collect() }]
    }
    fn selected(nurbs: &[Nurb]) -> Vec<bool> {
        nurbs[0].bezt.iter().map(|b| b.center_selected()).collect()
    }
    #[test]
    fn more_less_adjacent() {
        let mut n = spline(&[false, true, false, false]);
        select_more(&mut n);
        assert_eq!(selected(&n), vec![true, true, true, false]);
        select_less(&mut n);
        assert_eq!(selected(&n), vec![false, true, false, false]);
        let mut n2 = spline(&[true, false, false]);
        select_adjacent(&mut n2, true);
        assert_eq!(selected(&n2), vec![false, true, false]);
    }
    #[test]
    fn all_toggle_and_nth() {
        let mut n = spline(&[false, false, false]);
        assert!(select_all_exec(&mut n, SelectAction::Toggle, true));
        assert_eq!(ed_curve_select_count(&n, true), 3);
        assert!(select_nth(&mut n, CheckerIntervalParams { nth: 1, skip: 1, offset: 0 }));
        assert_eq!(selected(&n), vec![false, true, false]);
    }
    #[test]
    fn shortest_path_surface() {
        let mut nu = Nurb { kind: NurbKind::Nurbs, cyclic: false, pntsu: 3, pntsv: 3,
            bezt: vec![], bp: (0..9).map(|i| BPoint {
                vec: [(i % 3) as f32, (i / 3) as f32, 0.0], ..Default::default()
            }).collect() };
        assert_eq!(shortest_path(&nu, 0, 8).len(), 5);
        assert!(shortest_path_pick(&mut nu, 0, 2));
        assert_eq!(nu.bp.iter().filter(|b| b.flag & SELECT != 0).count(), 3);
    }
}

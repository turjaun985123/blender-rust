//! Curves edit operators: polls, selection ops, delete/duplicate/
//! split, tilt/cyclic/type/direction, subdivide, primitives, handle
//! type, surface set/snap, particle conversion. Operator table,
//! macros and keymap included; depsgraph/UI effects are actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_ops.cc";
pub const ORIGINAL_LINES: u32 = 1901;
pub const STATUS: &str =
    "written-partial: particle-system conversion, surface BVH attach and evaluated-depsgraph access recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType { Poly, Bezier, CatmullRom, Nurbs }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Vector, Aligned, Auto }
#[derive(Clone, Debug, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub cyclic: Vec<bool>,
    pub curve_types: Vec<CurveType>,
    pub tilt: Vec<f32>,
    pub radius: Vec<f32>,
    pub handle_left: Vec<[f32; 3]>,
    pub handle_right: Vec<[f32; 3]>,
    pub handle_types: Vec<(HandleType, HandleType)>,
    pub point_selection: Vec<bool>,
    pub curve_selection: Vec<bool>,
    pub selection_domain: AttrDomain,
}
impl Default for CurvesGeometry {
    fn default() -> Self {
        Self { offsets: vec![0], positions: Vec::new(), cyclic: Vec::new(),
               curve_types: Vec::new(), tilt: Vec::new(), radius: Vec::new(),
               handle_left: Vec::new(), handle_right: Vec::new(),
               handle_types: Vec::new(), point_selection: Vec::new(),
               curve_selection: Vec::new(), selection_domain: AttrDomain::Point }
    }
}
impl CurvesGeometry {
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curve_range(&self, c: usize) -> (usize, usize) {
        (self.offsets[c] as usize, self.offsets[c + 1] as usize)
    }
    pub fn add_curve(&mut self, points: &[[f32; 3]], cyclic: bool, ty: CurveType) {
        for p in points {
            self.positions.push(*p);
            self.tilt.push(0.0);
            self.radius.push(0.01);
            self.handle_left.push(*p);
            self.handle_right.push(*p);
            self.handle_types.push((HandleType::Auto, HandleType::Auto));
            self.point_selection.push(false);
        }
        self.offsets.push(self.positions.len() as i32);
        self.cyclic.push(cyclic);
        self.curve_types.push(ty);
        self.curve_selection.push(false);
    }
    fn rebuild(&mut self, curves: Vec<(Vec<usize>, bool, CurveType)>) {
        let old = std::mem::take(self);
        self.selection_domain = old.selection_domain;
        for (indices, cyclic, ty) in curves {
            for &i in &indices {
                self.positions.push(old.positions[i]);
                self.tilt.push(old.tilt.get(i).copied().unwrap_or(0.0));
                self.radius.push(old.radius.get(i).copied().unwrap_or(0.01));
                self.handle_left.push(old.handle_left.get(i).copied().unwrap_or(old.positions[i]));
                self.handle_right.push(old.handle_right.get(i).copied().unwrap_or(old.positions[i]));
                self.handle_types.push(old.handle_types.get(i).copied()
                    .unwrap_or((HandleType::Auto, HandleType::Auto)));
                self.point_selection.push(old.point_selection.get(i).copied().unwrap_or(false));
            }
            self.offsets.push(self.positions.len() as i32);
            self.cyclic.push(cyclic);
            self.curve_types.push(ty);
            self.curve_selection.push(false);
        }
    }
    pub fn selected_curves(&self) -> Vec<usize> {
        (0..self.curves_num()).filter(|&c| match self.selection_domain {
            AttrDomain::Curve => self.curve_selection.get(c).copied().unwrap_or(false),
            AttrDomain::Point => {
                let (s, e) = self.curve_range(c);
                (s..e).any(|p| self.point_selection.get(p).copied().unwrap_or(false))
            }
        }).collect()
    }
}
// ---- polls ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PollContext {
    pub has_curves_object: bool,
    pub editable: bool,
    pub edit_mode: bool,
    pub sculpt_mode: bool,
    pub has_surface: bool,
    pub selection_domain: AttrDomain,
}
pub fn object_has_editable_curves(is_curves: bool, is_linked: bool, in_edit_mode: bool) -> bool {
    is_curves && !is_linked && in_edit_mode
}
pub fn get_unique_editable_curves(ids: &[usize]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for &id in ids { if !out.contains(&id) { out.push(id); } }
    out
}
pub fn editable_curves_poll(c: &PollContext) -> bool { c.has_curves_object && c.editable }
pub fn curves_poll(c: &PollContext) -> bool { c.has_curves_object }
pub fn editable_curves_in_edit_mode_poll(c: &PollContext) -> bool {
    editable_curves_poll(c) && c.edit_mode
}
pub fn editable_curves_with_surface_poll(c: &PollContext) -> bool {
    editable_curves_poll(c) && c.has_surface
}
pub fn curves_with_surface_poll(c: &PollContext) -> bool {
    curves_poll(c) && c.has_surface
}
pub fn editable_curves_point_domain_poll(c: &PollContext) -> bool {
    editable_curves_poll(c) && c.selection_domain == AttrDomain::Point
}
pub fn view3d_handle_type_or_default(setting: Option<HandleType>) -> HandleType {
    setting.unwrap_or(HandleType::Auto)
}
// ---- selection operators ----
pub fn has_anything_selected(geo: &CurvesGeometry) -> bool {
    geo.point_selection.iter().any(|&v| v) || geo.curve_selection.iter().any(|&v| v)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAllAction { Select, Deselect, Invert }
pub fn select_all_exec(geo: &mut CurvesGeometry, action: SelectAllAction) -> bool {
    let apply = |sel: &mut [bool]| for v in sel.iter_mut() {
        *v = match action { SelectAllAction::Select => true,
                            SelectAllAction::Deselect => false,
                            SelectAllAction::Invert => !*v };
    };
    match geo.selection_domain {
        AttrDomain::Point => apply(&mut geo.point_selection),
        AttrDomain::Curve => apply(&mut geo.curve_selection),
    }
    true
}
/// Deterministic hash RNG (seeded like the operator's seed property).
fn hash01(seed: i32, index: usize) -> f32 {
    let mut x = (seed as u32).wrapping_mul(0x9E3779B1) ^ (index as u32).wrapping_mul(0x85EBCA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2AE35);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}
pub fn select_random_exec(geo: &mut CurvesGeometry, seed: i32, probability: f32) {
    let p = probability.clamp(0.0, 1.0);
    match geo.selection_domain {
        AttrDomain::Point => for (i, v) in geo.point_selection.iter_mut().enumerate() {
            *v = hash01(seed, i) < p;
        },
        AttrDomain::Curve => for (i, v) in geo.curve_selection.iter_mut().enumerate() {
            *v = hash01(seed, i) < p;
        },
    }
}
pub fn select_ends_exec(geo: &mut CurvesGeometry, amount_start: usize, amount_end: usize) {
    for curve in 0..geo.curves_num() {
        let (s, e) = geo.curve_range(curve);
        for i in 0..amount_start.min(e - s) { geo.point_selection[s + i] = true; }
        for i in 0..amount_end.min(e - s) { geo.point_selection[e - 1 - i] = true; }
    }
}
pub fn select_linked_exec(geo: &mut CurvesGeometry) {
    for curve in geo.selected_curves() {
        let (s, e) = geo.curve_range(curve);
        for p in s..e { geo.point_selection[p] = true; }
    }
}
fn adjacent_mask(geo: &CurvesGeometry, grow: bool) -> Vec<bool> {
    let mut out = geo.point_selection.clone();
    for curve in 0..geo.curves_num() {
        let (s, e) = geo.curve_range(curve);
        let n = e - s;
        for i in 0..n {
            let prev = if i > 0 { geo.point_selection[s + i - 1] }
                       else if geo.cyclic[curve] { geo.point_selection[e - 1] } else { false };
            let next = if i + 1 < n { geo.point_selection[s + i + 1] }
                       else if geo.cyclic[curve] { geo.point_selection[s] } else { false };
            out[s + i] = if grow {
                geo.point_selection[s + i] || prev || next
            } else if geo.cyclic[curve] {
                geo.point_selection[s + i] && prev && next
            } else if i == 0 || i + 1 == n {
                geo.point_selection[s + i] && (prev || next)
            } else {
                geo.point_selection[s + i] && prev && next
            };
        }
    }
    out
}
pub fn select_more_exec(geo: &mut CurvesGeometry) { geo.point_selection = adjacent_mask(geo, true); }
pub fn select_less_exec(geo: &mut CurvesGeometry) { geo.point_selection = adjacent_mask(geo, false); }
pub fn set_selection_domain_exec(geo: &mut CurvesGeometry, domain: AttrDomain) {
    // Convert selection between domains like the original: curve
    // selection selects all points; point selection marks curves
    // with any selected point.
    match (geo.selection_domain, domain) {
        (AttrDomain::Curve, AttrDomain::Point) => {
            for curve in 0..geo.curves_num() {
                let value = geo.curve_selection.get(curve).copied().unwrap_or(false);
                let (s, e) = geo.curve_range(curve);
                for p in s..e { geo.point_selection[p] = value; }
            }
        }
        (AttrDomain::Point, AttrDomain::Curve) => {
            for curve in 0..geo.curves_num() {
                let (s, e) = geo.curve_range(curve);
                geo.curve_selection[curve] =
                    (s..e).any(|p| geo.point_selection.get(p).copied().unwrap_or(false));
            }
        }
        _ => {}
    }
    geo.selection_domain = domain;
}
// ---- geometry operators ----
pub fn delete_exec(geo: &mut CurvesGeometry) -> bool {
    if !has_anything_selected(geo) { return false; }
    let mut curves = Vec::new();
    for curve in 0..geo.curves_num() {
        let (s, e) = geo.curve_range(curve);
        if geo.selection_domain == AttrDomain::Curve
            && geo.curve_selection.get(curve).copied().unwrap_or(false) { continue; }
        let keep: Vec<usize> = (s..e)
            .filter(|&p| !geo.point_selection.get(p).copied().unwrap_or(false)
                         || geo.selection_domain == AttrDomain::Curve)
            .collect();
        if !keep.is_empty() {
            curves.push((keep, geo.cyclic[curve] && e - s > 2, geo.curve_types[curve]));
        }
    }
    geo.rebuild(curves);
    true
}
/// Duplicate selected points as new single-point-extended curves is
/// complex upstream; the editor duplicates selected curves in curve
/// domain and selected point runs (as new curves) in point domain.
pub fn duplicate_exec(geo: &mut CurvesGeometry) -> bool {
    if !has_anything_selected(geo) { return false; }
    let mut curves: Vec<(Vec<usize>, bool, CurveType)> = (0..geo.curves_num()).map(|c| {
        let (s, e) = geo.curve_range(c);
        ((s..e).collect(), geo.cyclic[c], geo.curve_types[c])
    }).collect();
    match geo.selection_domain {
        AttrDomain::Curve => {
            for c in geo.selected_curves() {
                let (s, e) = geo.curve_range(c);
                curves.push(((s..e).collect(), geo.cyclic[c], geo.curve_types[c]));
            }
        }
        AttrDomain::Point => {
            for c in 0..geo.curves_num() {
                let (s, e) = geo.curve_range(c);
                let mut run: Vec<usize> = Vec::new();
                for p in s..=e {
                    if p < e && geo.point_selection.get(p).copied().unwrap_or(false) {
                        run.push(p);
                    } else if !run.is_empty() {
                        curves.push((std::mem::take(&mut run), false, geo.curve_types[c]));
                    }
                }
            }
        }
    }
    geo.rebuild(curves);
    true
}
/// Split: selected points start new curves (see curves_edit_test).
pub fn split_exec(geo: &mut CurvesGeometry) -> bool {
    if !geo.point_selection.iter().any(|&v| v) { return false; }
    let mut curves = Vec::new();
    for c in 0..geo.curves_num() {
        let (s, e) = geo.curve_range(c);
        let n = e - s;
        let sel: Vec<bool> = (s..e).map(|p| geo.point_selection[p]).collect();
        if !sel.iter().any(|&v| v) {
            curves.push(((s..e).collect(), geo.cyclic[c], geo.curve_types[c]));
            continue;
        }
        // Start scan at a selected point for cyclic curves so the
        // wrap-around run stays together.
        let start = if geo.cyclic[c] { sel.iter().position(|&v| v).unwrap_or(0) } else { 0 };
        let mut run: Vec<usize> = Vec::new();
        for k in 0..n {
            let i = (start + k) % n;
            if sel[i] && !run.is_empty() {
                curves.push((std::mem::take(&mut run), false, geo.curve_types[c]));
            }
            run.push(s + i);
        }
        if !run.is_empty() { curves.push((run, false, geo.curve_types[c])); }
    }
    geo.rebuild(curves);
    true
}
pub fn tilt_clear_exec(geo: &mut CurvesGeometry) {
    for (i, t) in geo.tilt.iter_mut().enumerate() {
        if geo.point_selection.get(i).copied().unwrap_or(false)
            || geo.selection_domain == AttrDomain::Curve { *t = 0.0; }
    }
}
pub fn cyclic_toggle_exec(geo: &mut CurvesGeometry) {
    for c in geo.selected_curves() { geo.cyclic[c] = !geo.cyclic[c]; }
}
pub fn curve_type_set_exec(geo: &mut CurvesGeometry, ty: CurveType, use_handles: bool) {
    for c in geo.selected_curves() {
        geo.curve_types[c] = ty;
        if ty == CurveType::Bezier && use_handles {
            let (s, e) = geo.curve_range(c);
            for p in s..e {
                geo.handle_left[p] = geo.positions[p];
                geo.handle_right[p] = geo.positions[p];
            }
        }
    }
}
pub fn switch_direction_exec(geo: &mut CurvesGeometry) {
    let selected = geo.selected_curves();
    let curves: Vec<(Vec<usize>, bool, CurveType)> = (0..geo.curves_num()).map(|c| {
        let (s, e) = geo.curve_range(c);
        let mut idx: Vec<usize> = (s..e).collect();
        if selected.contains(&c) { idx.reverse(); }
        (idx, geo.cyclic[c], geo.curve_types[c])
    }).collect();
    // Handles swap sides on reversal.
    for c in &selected {
        let (s, e) = geo.curve_range(*c);
        for p in s..e {
            std::mem::swap(&mut geo.handle_left[p], &mut geo.handle_right[p]);
            let (l, r) = geo.handle_types[p];
            geo.handle_types[p] = (r, l);
        }
    }
    geo.rebuild(curves);
}
pub fn subdivide_exec(geo: &mut CurvesGeometry, number_cuts: usize) {
    let cuts = number_cuts.clamp(1, 1000);
    let mut curves = Vec::new();
    let mut new_positions: Vec<[f32; 3]> = Vec::new();
    // Build through rebuild-like manual pass to insert midpoints.
    let old = geo.clone();
    for c in 0..old.curves_num() {
        let (s, e) = old.curve_range(c);
        let n = e - s;
        let mut indices = Vec::new();
        let segs = if old.cyclic[c] { n } else { n.saturating_sub(1) };
        for k in 0..segs {
            let a = old.positions[s + k % n];
            let b = old.positions[s + (k + 1) % n];
            indices.push(s + k % n);
            let segment_selected = old.point_selection.get(s + k % n).copied().unwrap_or(false)
                && old.point_selection.get(s + (k + 1) % n).copied().unwrap_or(false);
            if segment_selected || old.selection_domain == AttrDomain::Curve {
                for cut in 1..=cuts {
                    let t = cut as f32 / (cuts + 1) as f32;
                    new_positions.push([a[0] + (b[0] - a[0]) * t,
                                        a[1] + (b[1] - a[1]) * t,
                                        a[2] + (b[2] - a[2]) * t]);
                    indices.push(usize::MAX - new_positions.len());
                }
            }
        }
        if !old.cyclic[c] && n > 0 { indices.push(e - 1); }
        curves.push((indices, old.cyclic[c], old.curve_types[c]));
    }
    // Materialize: extend old geometry with inserted points, then rebuild.
    let base = geo.positions.len();
    for p in &new_positions {
        geo.positions.push(*p);
        geo.tilt.push(0.0);
        geo.radius.push(0.01);
        geo.handle_left.push(*p);
        geo.handle_right.push(*p);
        geo.handle_types.push((HandleType::Auto, HandleType::Auto));
        geo.point_selection.push(true);
    }
    let curves: Vec<(Vec<usize>, bool, CurveType)> = curves.into_iter().map(|(idx, cy, ty)| {
        (idx.into_iter().map(|i| if i >= usize::MAX / 2 {
            base + (usize::MAX - i) - 1
        } else { i }).collect(), cy, ty)
    }).collect();
    geo.rebuild(curves);
}
pub fn generate_circle_primitive(radius: f32) -> CurvesGeometry {
    let mut geo = CurvesGeometry::default();
    let points: Vec<[f32; 3]> = (0..32).map(|i| {
        let a = i as f32 * std::f32::consts::TAU / 32.0;
        [radius * a.cos(), radius * a.sin(), 0.0]
    }).collect();
    geo.add_curve(&points, true, CurveType::Poly);
    geo
}
pub fn generate_bezier_primitive(radius: f32) -> CurvesGeometry {
    let mut geo = CurvesGeometry::default();
    geo.add_curve(&[[-radius, 0.0, 0.0], [radius, 0.0, 0.0]], false, CurveType::Bezier);
    geo
}
pub fn append_primitive_curve(geo: &mut CurvesGeometry, primitive: &CurvesGeometry) {
    for c in 0..primitive.curves_num() {
        let (s, e) = primitive.curve_range(c);
        geo.add_curve(&primitive.positions[s..e], primitive.cyclic[c], primitive.curve_types[c]);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetHandleType { Free, Vector, Aligned, Auto, AlignFree }
pub fn handle_type_set_exec(geo: &mut CurvesGeometry, ty: SetHandleType) {
    for p in 0..geo.points_num() {
        if !geo.point_selection.get(p).copied().unwrap_or(false) { continue; }
        geo.handle_types[p] = match ty {
            SetHandleType::Free => (HandleType::Free, HandleType::Free),
            SetHandleType::Vector => (HandleType::Vector, HandleType::Vector),
            SetHandleType::Aligned => (HandleType::Aligned, HandleType::Aligned),
            SetHandleType::Auto => (HandleType::Auto, HandleType::Auto),
            SetHandleType::AlignFree => (HandleType::Aligned, HandleType::Free),
        };
    }
}
// ---- surface / particle conversion (recorded actions) ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachMode { Nearest, Deform }
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    SetSurfaceObject(Option<usize>),
    SnapRootToSurface { curve: usize, from: [f32; 3], to: [f32; 3], mode: AttachMode },
    ConvertToParticleSystem { curves_id: usize },
    ConvertFromParticleSystem { object_id: usize },
    TagGeometry(usize),
    NotifyGeomData,
}
pub fn surface_set_exec(surface: Option<usize>) -> Vec<Action> {
    vec![Action::SetSurfaceObject(surface), Action::NotifyGeomData]
}
/// Snap each curve root onto the nearest provided surface point,
/// translating the whole curve by the same delta.
pub fn snap_curves_to_surface_exec(
    geo: &mut CurvesGeometry, surface_points: &[[f32; 3]], mode: AttachMode,
) -> Vec<Action> {
    let mut actions = Vec::new();
    if surface_points.is_empty() { return actions; }
    for c in 0..geo.curves_num() {
        let (s, e) = geo.curve_range(c);
        if s >= e { continue; }
        let root = geo.positions[s];
        let nearest = surface_points.iter().copied().min_by(|a, b| {
            let da = (a[0] - root[0]).powi(2) + (a[1] - root[1]).powi(2) + (a[2] - root[2]).powi(2);
            let db = (b[0] - root[0]).powi(2) + (b[1] - root[1]).powi(2) + (b[2] - root[2]).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        }).unwrap();
        let delta = [nearest[0] - root[0], nearest[1] - root[1], nearest[2] - root[2]];
        for p in s..e {
            for a in 0..3 { geo.positions[p][a] += delta[a]; }
        }
        actions.push(Action::SnapRootToSurface { curve: c, from: root, to: nearest, mode });
    }
    actions
}
/// Barycentric-ish weights of a root over a quad face (mface weights).
pub fn compute_mface_weights_for_position(
    corners: &[[f32; 3]; 4], pos: [f32; 3],
) -> [f32; 4] {
    let mut weights = [0.0f32; 4];
    let mut total = 0.0;
    for (i, corner) in corners.iter().enumerate() {
        let d2 = (corner[0] - pos[0]).powi(2) + (corner[1] - pos[1]).powi(2)
            + (corner[2] - pos[2]).powi(2);
        weights[i] = 1.0 / (d2 + 1e-8);
        total += weights[i];
    }
    for w in &mut weights { *w /= total; }
    weights
}
pub fn convert_to_particle_system_exec(curves_ids: &[usize]) -> Vec<Action> {
    curves_ids.iter().map(|&id| Action::ConvertToParticleSystem { curves_id: id }).collect()
}
pub fn particles_to_curves(particle_paths: &[Vec<[f32; 3]>]) -> CurvesGeometry {
    let mut geo = CurvesGeometry::default();
    for path in particle_paths {
        if !path.is_empty() { geo.add_curve(path, false, CurveType::Poly); }
    }
    geo
}
// ---- operator table / macros / keymap ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flag: u32,
    pub properties: &'static [&'static str],
}
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;
macro_rules! op {
    ($name:expr, $id:expr, $desc:expr, $poll:expr) => {
        OperatorType { name: $name, idname: $id, description: $desc, poll: $poll,
                       flag: RU, properties: &[] }
    };
    ($name:expr, $id:expr, $desc:expr, $poll:expr, $props:expr) => {
        OperatorType { name: $name, idname: $id, description: $desc, poll: $poll,
                       flag: RU, properties: $props }
    };
}
pub const OPERATORS: &[OperatorType] = &[
    op!("Convert Curves to Particle System", "CURVES_OT_convert_to_particle_system",
        "Add a new or update an existing hair particle system on the surface object",
        "curves_with_surface_poll"),
    op!("Convert Particle System to Curves", "CURVES_OT_convert_from_particle_system",
        "Add a new curves object based on the current state of the particle system",
        "curves_convert_from_particle_system_poll"),
    op!("Snap Curves to Surface", "CURVES_OT_snap_curves_to_surface",
        "Move curves so that the first point is exactly on the surface mesh",
        "editable_curves_with_surface_poll", &["attach_mode"]),
    op!("Set Select Mode", "CURVES_OT_set_selection_domain",
        "Change the mode used for selection masking in curves sculpt mode",
        "editable_curves_poll", &["domain"]),
    op!("(De)select All", "CURVES_OT_select_all", "(De)select all control points",
        "editable_curves_poll", &["action"]),
    op!("Select Random", "CURVES_OT_select_random",
        "Randomize existing selection or create new random selection",
        "editable_curves_poll", &["seed", "probability"]),
    op!("Select Ends", "CURVES_OT_select_ends", "Select end points of curves",
        "editable_curves_point_domain_poll", &["amount_start", "amount_end"]),
    op!("Select Linked", "CURVES_OT_select_linked",
        "Select all points in curves with any point selection",
        "editable_curves_point_domain_poll"),
    op!("Select More", "CURVES_OT_select_more", "Grow the selection by one point",
        "editable_curves_point_domain_poll"),
    op!("Select Less", "CURVES_OT_select_less", "Shrink the selection by one point",
        "editable_curves_point_domain_poll"),
    op!("Split", "CURVES_OT_split", "Split selected points",
        "editable_curves_point_domain_poll"),
    op!("Set Curves Surface Object", "CURVES_OT_surface_set",
        "Set the surface object for the active curves object", "surface_set_poll"),
    op!("Delete", "CURVES_OT_delete", "Remove selected control points or curves",
        "editable_curves_in_edit_mode_poll"),
    op!("Duplicate", "CURVES_OT_duplicate", "Copy selected points or curves",
        "editable_curves_in_edit_mode_poll"),
    op!("Clear Tilt", "CURVES_OT_tilt_clear", "Clear the tilt of selected control points",
        "editable_curves_in_edit_mode_poll"),
    op!("Toggle Cyclic", "CURVES_OT_cyclic_toggle", "Make active curve closed/open loop",
        "editable_curves_in_edit_mode_poll"),
    op!("Set Curve Type", "CURVES_OT_curve_type_set", "Set type of selected curves",
        "editable_curves_in_edit_mode_poll", &["type", "use_handles"]),
    op!("Switch Direction", "CURVES_OT_switch_direction",
        "Reverse the direction of the selected curves",
        "editable_curves_in_edit_mode_poll"),
    op!("Subdivide", "CURVES_OT_subdivide", "Subdivide selected curve segments",
        "editable_curves_in_edit_mode_poll", &["number_cuts"]),
    op!("Add Circle", "CURVES_OT_add_circle", "Add new circle curve",
        "editable_curves_in_edit_mode_poll"),
    op!("Add Bézier", "CURVES_OT_add_bezier", "Add new Bézier curve",
        "editable_curves_in_edit_mode_poll"),
    op!("Set Handle Type", "CURVES_OT_handle_type_set",
        "Set the handle type for Bézier curves",
        "editable_curves_in_edit_mode_poll", &["type"]),
];
/// Registration order in operatortypes_curves (includes operators
/// defined in sibling files).
pub const REGISTRATION_ORDER: [&str; 27] = [
    "CURVES_OT_attribute_set", "CURVES_OT_convert_to_particle_system",
    "CURVES_OT_convert_from_particle_system", "CURVES_OT_draw",
    "CURVES_OT_extrude", "CURVES_OT_snap_curves_to_surface",
    "CURVES_OT_set_selection_domain", "CURVES_OT_select_all",
    "CURVES_OT_select_random", "CURVES_OT_select_ends",
    "CURVES_OT_select_linked", "CURVES_OT_select_linked_pick",
    "CURVES_OT_select_more", "CURVES_OT_select_less",
    "CURVES_OT_separate", "CURVES_OT_split", "CURVES_OT_surface_set",
    "CURVES_OT_delete", "CURVES_OT_duplicate", "CURVES_OT_tilt_clear",
    "CURVES_OT_cyclic_toggle", "CURVES_OT_curve_type_set",
    "CURVES_OT_switch_direction", "CURVES_OT_subdivide",
    "CURVES_OT_add_circle", "CURVES_OT_add_bezier",
    "CURVES_OT_handle_type_set",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorMacro {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub steps: [&'static str; 2],
}
pub const MACROS: [OperatorMacro; 2] = [
    OperatorMacro { idname: "CURVES_OT_duplicate_move", name: "Duplicate",
        description: "Make copies of selected elements and move them",
        steps: ["CURVES_OT_duplicate", "TRANSFORM_OT_translate"] },
    OperatorMacro { idname: "CURVES_OT_extrude_move", name: "Extrude Curve and Move",
        description: "Extrude curve and move result",
        steps: ["CURVES_OT_extrude", "TRANSFORM_OT_translate"] },
];
/// Translate macro step properties: proportional edit and mirror off.
pub const MACRO_TRANSLATE_PROPS: [(&str, bool); 2] =
    [("use_proportional_edit", false), ("mirror", false)];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyMapDef { pub name: &'static str, pub poll: &'static str }
pub const KEYMAP_CURVES: KeyMapDef =
    KeyMapDef { name: "Curves", poll: "editable_curves_in_edit_mode_poll" };
#[cfg(test)]
mod tests {
    use super::*;
    fn geo() -> CurvesGeometry {
        let mut g = CurvesGeometry::default();
        g.add_curve(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]],
                    false, CurveType::Poly);
        g.add_curve(&[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]], false, CurveType::Poly);
        g
    }
    #[test]
    fn select_more_less() {
        let mut g = geo();
        g.point_selection[1] = true;
        select_more_exec(&mut g);
        assert_eq!(&g.point_selection[..4], &[true, true, true, false]);
        select_less_exec(&mut g);
        assert_eq!(&g.point_selection[..4], &[false, true, false, false]);
    }
    #[test]
    fn split_and_delete() {
        let mut g = geo();
        g.point_selection[2] = true;
        assert!(split_exec(&mut g));
        assert_eq!(g.curves_num(), 3);
        let mut g = geo();
        g.point_selection[0] = true;
        assert!(delete_exec(&mut g));
        assert_eq!(g.points_num(), 5);
    }
    #[test]
    fn subdivide_inserts_midpoints() {
        let mut g = geo();
        g.point_selection[0] = true;
        g.point_selection[1] = true;
        subdivide_exec(&mut g, 1);
        assert_eq!(g.points_num(), 7);
        assert!((g.positions[1][0] - 0.5).abs() < 1e-6);
    }
    #[test]
    fn snap_moves_root_to_surface() {
        let mut g = geo();
        let actions = snap_curves_to_surface_exec(&mut g, &[[0.0, 0.0, 5.0]], AttachMode::Nearest);
        assert_eq!(actions.len(), 2);
        assert_eq!(g.positions[0][2], 5.0);
    }
    #[test]
    fn random_is_deterministic() {
        let (mut a, mut b) = (geo(), geo());
        select_random_exec(&mut a, 42, 0.5);
        select_random_exec(&mut b, 42, 0.5);
        assert_eq!(a.point_selection, b.point_selection);
    }
    #[test]
    fn operator_table_covers_registration() {
        for id in REGISTRATION_ORDER {
            assert!(id.starts_with("CURVES_OT_"));
        }
        assert_eq!(OPERATORS.len(), 22);
    }
}

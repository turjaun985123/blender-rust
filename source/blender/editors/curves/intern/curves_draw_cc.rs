//! `CURVES_OT_draw`: freehand curve drawing in curves edit mode.
//! Projection/depth sampling is caller-supplied; stroke sampling,
//! pressure radius, cyclic detection, fitting and curve creation are
//! implemented here.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_draw.cc";
pub const ORIGINAL_LINES: u32 = 1375;
pub const STATUS: &str = "written-partial: depth-buffer projection and curve_fit_nd fitting modeled with Douglas-Peucker; RNA stroke collection as stand-in";
pub const STROKE_SAMPLE_DIST_MIN_PX: f32 = 1.0;
pub const STROKE_SAMPLE_DIST_MAX_PX: f32 = 3.0;
pub const STROKE_CYCLIC_DIST_PX: f32 = 8.0;

pub type Vec3 = [f32; 3];
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn scale(a: Vec3, f: f32) -> Vec3 { [a[0] * f, a[1] * f, a[2] * f] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeElem {
    pub mval: [f32; 2],
    pub location_world: Vec3,
    pub location_local: Vec3,
    pub normal_world: Vec3,
    pub normal_local: Vec3,
    pub pressure: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveDrawState { #[default] Idle, Painting }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType { Poly, Bezier, Nurbs }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthMode { Cursor, Surface, View }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMethod { Refit, Split }

#[derive(Clone, Debug)]
pub struct CurveDrawData {
    pub init_event_type: i32,
    pub curve_type: CurveType,
    pub bevel_radius: f32,
    pub is_curve_2d: bool,
    pub use_plane: bool,
    pub plane: [f32; 4],
    pub use_depth: bool,
    pub use_offset: bool,
    pub offset: Vec3,
    pub surface_offset: f32,
    pub use_surface_offset_absolute: bool,
    pub use_substeps: bool,
    pub radius_min: f32, pub radius_max: f32,
    pub state: CurveDrawState,
    pub stroke: Vec<StrokeElem>,
}
impl Default for CurveDrawData {
    fn default() -> Self {
        Self { init_event_type: 0, curve_type: CurveType::Bezier, bevel_radius: 1.0,
               is_curve_2d: false, use_plane: false, plane: [0.0; 4],
               use_depth: false, use_offset: false, offset: [0.0; 3],
               surface_offset: 0.0, use_surface_offset_absolute: false,
               use_substeps: false, radius_min: 0.0, radius_max: 1.0,
               state: CurveDrawState::Idle, stroke: Vec::new() }
    }
}
impl CurveDrawData {
    pub fn radius_range(&self) -> f32 { self.radius_max - self.radius_min }
    pub fn stroke_elem_radius_from_pressure(&self, pressure: f32) -> f32 {
        ((pressure * self.radius_range()) + self.radius_min) * self.bevel_radius
    }
    pub fn stroke_elem_radius(&self, elem: &StrokeElem) -> f32 {
        self.stroke_elem_radius_from_pressure(elem.pressure)
    }
    /// Pressure is stored normalized so radius lookup stays linear.
    pub fn stroke_elem_pressure_set(&self, elem: &mut StrokeElem, pressure: f32) {
        elem.pressure = pressure.clamp(0.0, 1.0);
    }
    /// Initialize projection from tool settings: surface depth when
    /// available and shaded, otherwise the cursor/view plane; substeps
    /// only for depth projection of non-poly curves.
    pub fn init_projection(&mut self, depth_mode: DepthMode, depth_available: bool,
                           shaded: bool, plane_co: Vec3, plane_no: Vec3) {
        self.use_depth = depth_mode == DepthMode::Surface && shaded && depth_available;
        self.use_plane = !self.use_depth;
        if self.use_plane {
            let no = normalize(plane_no);
            self.plane = [no[0], no[1], no[2], -dot(no, plane_co)];
        }
        self.use_substeps = self.use_depth && self.curve_type != CurveType::Poly;
    }
    /// Project a ray onto the draw plane; `None` when parallel/behind.
    pub fn project_to_plane(&self, ray_origin: Vec3, ray_dir: Vec3) -> Option<Vec3> {
        if !self.use_plane { return None; }
        let no = [self.plane[0], self.plane[1], self.plane[2]];
        let denom = dot(no, ray_dir);
        if denom.abs() < 1e-8 { return None; }
        let t = -(dot(no, ray_origin) + self.plane[3]) / denom;
        if t < 0.0 { return None; }
        Some(add(ray_origin, scale(ray_dir, t)))
    }
    /// Apply surface offset along the normal (absolute or relative to
    /// the stroke radius).
    pub fn apply_surface_offset(&self, elem: &mut StrokeElem) {
        if self.surface_offset == 0.0 { return; }
        let amount = if self.use_surface_offset_absolute {
            self.surface_offset
        } else {
            self.surface_offset * self.stroke_elem_radius(elem)
        };
        elem.location_world = add(elem.location_world,
                                  scale(normalize(elem.normal_world), amount));
        elem.location_local = add(elem.location_local,
                                  scale(normalize(elem.normal_local), amount));
    }
}

/// Interpolate two stroke elements (substep sampling).
pub fn stroke_elem_interp(a: &StrokeElem, b: &StrokeElem, t: f32) -> StrokeElem {
    let lerp3 = |x: Vec3, y: Vec3| add(x, scale(sub(y, x), t));
    StrokeElem {
        mval: [a.mval[0] + (b.mval[0] - a.mval[0]) * t,
               a.mval[1] + (b.mval[1] - a.mval[1]) * t],
        location_world: lerp3(a.location_world, b.location_world),
        location_local: lerp3(a.location_local, b.location_local),
        normal_world: normalize(lerp3(a.normal_world, b.normal_world)),
        normal_local: normalize(lerp3(a.normal_local, b.normal_local)),
        pressure: a.pressure + (b.pressure - a.pressure) * t,
    }
}

fn screen_dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Add a stroke event: samples closer than the minimum pixel distance
/// are dropped; gaps larger than the maximum are filled with substeps
/// when enabled.
pub fn curve_draw_event_add(data: &mut CurveDrawData, elem: StrokeElem) {
    if let Some(prev) = data.stroke.last().copied() {
        let dist = screen_dist(prev.mval, elem.mval);
        if dist < STROKE_SAMPLE_DIST_MIN_PX { return; }
        if data.use_substeps && dist > STROKE_SAMPLE_DIST_MAX_PX {
            let steps = (dist / STROKE_SAMPLE_DIST_MAX_PX).ceil() as usize;
            for s in 1..steps {
                data.stroke.push(stroke_elem_interp(&prev, &elem, s as f32 / steps as f32));
            }
        }
    }
    data.stroke.push(elem);
    data.state = CurveDrawState::Painting;
}
pub fn curve_draw_event_add_first(data: &mut CurveDrawData, elem: StrokeElem) {
    data.stroke.clear();
    data.stroke.push(elem);
    data.state = CurveDrawState::Painting;
}
pub fn curve_draw_exit(data: &mut CurveDrawData) {
    data.state = CurveDrawState::Idle;
    data.stroke.clear();
}

/// Cyclic when the stroke ends near its start (and use_cyclic is on).
pub fn stroke_is_cyclic(stroke: &[StrokeElem], use_cyclic: bool) -> bool {
    use_cyclic && stroke.len() > 2
        && screen_dist(stroke[0].mval, stroke[stroke.len() - 1].mval)
            <= STROKE_CYCLIC_DIST_PX
}

/// RNA stroke element stand-in (OperatorStrokeElement collection).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OperatorStrokeElement {
    pub mouse: [f32; 2], pub location: Vec3, pub pressure: f32,
}
pub fn stroke_to_operator(stroke: &[StrokeElem]) -> Vec<OperatorStrokeElement> {
    stroke.iter().map(|e| OperatorStrokeElement {
        mouse: e.mval, location: e.location_local, pressure: e.pressure,
    }).collect()
}
pub fn stroke_from_operator(elems: &[OperatorStrokeElement]) -> Vec<StrokeElem> {
    elems.iter().map(|e| StrokeElem {
        mval: e.mouse, location_local: e.location, location_world: e.location,
        pressure: e.pressure, ..Default::default()
    }).collect()
}

/// Douglas-Peucker simplification standing in for curve_fit_nd: keep
/// points whose deviation exceeds `error_threshold`; corners sharper
/// than `corner_angle` are always kept and reported.
pub fn fit_stroke(points: &[Vec3], error_threshold: f32, corner_angle: f32)
    -> (Vec<usize>, Vec<usize>) {
    if points.len() <= 2 {
        return ((0..points.len()).collect(), Vec::new());
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0, points.len() - 1)];
    while let Some((start, end)) = stack.pop() {
        if end <= start + 1 { continue; }
        let axis = normalize(sub(points[end], points[start]));
        let (mut max_dist, mut max_i) = (0.0f32, start);
        for i in start + 1..end {
            let rel = sub(points[i], points[start]);
            let proj = scale(axis, dot(rel, axis));
            let d = length(sub(rel, proj));
            if d > max_dist { max_dist = d; max_i = i; }
        }
        if max_dist > error_threshold {
            keep[max_i] = true;
            stack.push((start, max_i));
            stack.push((max_i, end));
        }
    }
    let mut corners = Vec::new();
    for i in 1..points.len() - 1 {
        let a = normalize(sub(points[i], points[i - 1]));
        let b = normalize(sub(points[i + 1], points[i]));
        let angle = dot(a, b).clamp(-1.0, 1.0).acos();
        if angle > corner_angle {
            keep[i] = true;
            corners.push(i);
        }
    }
    let kept: Vec<usize> = keep.iter().enumerate()
        .filter_map(|(i, &k)| k.then_some(i)).collect();
    let corner_positions: Vec<usize> = corners.iter()
        .filter_map(|c| kept.iter().position(|k| k == c)).collect();
    (kept, corner_positions)
}

#[derive(Clone, Debug, Default)]
pub struct NewCurve {
    pub curve_type: CurveType,
    pub positions: Vec<Vec3>,
    pub radius: Vec<f32>,
    pub cyclic: bool,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    /// Bezier handle types: 0 = auto, 1 = free (corners).
    pub handle_types: Vec<(u8, u8)>,
    pub weights: Vec<f32>,
    pub knots_mode: &'static str,
}
impl Default for CurveType { fn default() -> Self { CurveType::Bezier } }

fn fitted_points(data: &CurveDrawData, error_threshold: f32, corner_angle: f32)
    -> (Vec<Vec3>, Vec<f32>, Vec<usize>) {
    let points: Vec<Vec3> = data.stroke.iter().map(|e| e.location_local).collect();
    let (kept, corners) = fit_stroke(&points, error_threshold, corner_angle);
    let positions = kept.iter().map(|&i| points[i]).collect();
    let radius = kept.iter()
        .map(|&i| data.stroke_elem_radius(&data.stroke[i])).collect();
    (positions, radius, corners)
}

/// `create_Bezier`: fitted points with auto handles; corner points get
/// free handles. Handles are placed along the neighbor direction.
pub fn create_bezier(data: &CurveDrawData, error_threshold: f32,
                     corner_angle: f32, cyclic: bool) -> NewCurve {
    let (positions, radius, corners) = fitted_points(data, error_threshold, corner_angle);
    let n = positions.len();
    let mut handle_left = vec![[0.0; 3]; n];
    let mut handle_right = vec![[0.0; 3]; n];
    let mut handle_types = vec![(0u8, 0u8); n];
    for i in 0..n {
        let prev = if i > 0 { positions[i - 1] }
                   else if cyclic && n > 1 { positions[n - 1] } else { positions[i] };
        let next = if i + 1 < n { positions[i + 1] }
                   else if cyclic && n > 1 { positions[0] } else { positions[i] };
        let tangent = scale(sub(next, prev), 1.0 / 6.0);
        handle_left[i] = sub(positions[i], tangent);
        handle_right[i] = add(positions[i], tangent);
    }
    for &c in &corners {
        if c < n { handle_types[c] = (1, 1); }
    }
    NewCurve { curve_type: CurveType::Bezier, positions, radius, cyclic,
               handle_left, handle_right, handle_types,
               weights: Vec::new(), knots_mode: "" }
}

/// `create_NURBS`: fitted points as a cubic NURBS; knot mode is Bezier
/// for cyclic curves, endpoint-Bezier otherwise (bezier_as_nurbs path).
pub fn create_nurbs(data: &CurveDrawData, error_threshold: f32,
                    corner_angle: f32, cyclic: bool) -> NewCurve {
    let (positions, radius, _) = fitted_points(data, error_threshold, corner_angle);
    let n = positions.len();
    NewCurve { curve_type: CurveType::Nurbs, positions, radius, cyclic,
               handle_left: Vec::new(), handle_right: Vec::new(),
               handle_types: Vec::new(), weights: vec![1.0; n],
               knots_mode: if cyclic { "BEZIER" } else { "ENDPOINT_BEZIER" } }
}
pub fn create_poly(data: &CurveDrawData, cyclic: bool) -> NewCurve {
    NewCurve { curve_type: CurveType::Poly,
               positions: data.stroke.iter().map(|e| e.location_local).collect(),
               radius: data.stroke.iter().map(|e| data.stroke_elem_radius(e)).collect(),
               cyclic, ..Default::default() }
}

#[derive(Clone, Copy, Debug)]
pub struct DrawProperties {
    pub error_threshold: f32, pub fit_method: FitMethod,
    pub corner_angle: f32, pub use_cyclic: bool,
    pub wait_for_input: bool, pub is_curve_2d: bool, pub bezier_as_nurbs: bool,
}
impl Default for DrawProperties {
    fn default() -> Self {
        Self { error_threshold: 0.0, fit_method: FitMethod::Refit,
               corner_angle: 70.0f32.to_radians(), use_cyclic: true,
               wait_for_input: true, is_curve_2d: false, bezier_as_nurbs: false }
    }
}
impl Default for FitMethod { fn default() -> Self { FitMethod::Refit } }

#[derive(Clone, Debug, PartialEq)]
pub enum DrawAction {
    AddCurve { points: usize, cyclic: bool },
    TagGeometryRecalc, NotifyGeometryData, AddModalHandler,
    ReportWarning { message: String }, Cancelled, Finished,
}

/// `curves_draw_exec`: build the curve from the stroke. Empty stroke or
/// a single point for non-poly types cancels.
pub fn curves_draw_exec(data: &CurveDrawData, props: &DrawProperties)
    -> (Option<NewCurve>, Vec<DrawAction>) {
    if data.stroke.is_empty() {
        return (None, vec![DrawAction::Cancelled]);
    }
    let cyclic = stroke_is_cyclic(&data.stroke, props.use_cyclic);
    let curve = match data.curve_type {
        CurveType::Poly => create_poly(data, cyclic),
        CurveType::Bezier if props.bezier_as_nurbs => {
            create_nurbs(data, props.error_threshold, props.corner_angle, cyclic)
        }
        CurveType::Bezier => {
            create_bezier(data, props.error_threshold, props.corner_angle, cyclic)
        }
        CurveType::Nurbs => {
            create_nurbs(data, props.error_threshold, props.corner_angle, cyclic)
        }
    };
    if curve.positions.len() < 2 && data.curve_type != CurveType::Poly {
        return (None, vec![DrawAction::Cancelled]);
    }
    let points = curve.positions.len();
    (Some(curve), vec![
        DrawAction::AddCurve { points, cyclic },
        DrawAction::TagGeometryRecalc,
        DrawAction::NotifyGeometryData,
        DrawAction::Finished,
    ])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalEvent { MouseMove, InitRelease, Escape, RightMouse, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalResult { Running, Finished, Cancelled }
/// `curves_draw_modal`: release of the init event finishes (exec),
/// Esc/right-mouse cancels, motion extends the stroke.
pub fn curves_draw_modal(data: &mut CurveDrawData, event: ModalEvent,
                         elem: Option<StrokeElem>) -> ModalResult {
    match event {
        ModalEvent::InitRelease => {
            data.state = CurveDrawState::Idle;
            ModalResult::Finished
        }
        ModalEvent::Escape | ModalEvent::RightMouse => {
            curve_draw_exit(data);
            ModalResult::Cancelled
        }
        ModalEvent::MouseMove => {
            if let Some(elem) = elem { curve_draw_event_add(data, elem); }
            ModalResult::Running
        }
        ModalEvent::Other => ModalResult::Running,
    }
}
/// Invoke: modal when wait_for_input, otherwise exec immediately from
/// the preset stroke.
pub fn curves_draw_invoke(props: &DrawProperties) -> Vec<DrawAction> {
    if props.wait_for_input {
        vec![DrawAction::AddModalHandler]
    } else {
        vec![DrawAction::Finished]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flags: &'static [&'static str],
    pub callbacks: &'static [&'static str],
}
pub const CURVES_OT_DRAW: OperatorDef = OperatorDef {
    name: "Draw Curves", idname: "CURVES_OT_draw",
    description: "Draw a freehand curve",
    poll: "editable_curves_in_edit_mode_poll",
    flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    callbacks: &["exec", "invoke", "modal", "cancel"],
};
/// RNA properties: (identifier, label, description, range/default notes).
pub const DRAW_PROPERTIES: &[(&str, &str, &str, &str)] = &[
    ("error_threshold", "Error", "Error distance threshold (in object units)",
     "float 0..10, soft 0.0001..10, precision 4"),
    ("fit_method", "Fit Method", "", "enum, default REFIT"),
    ("corner_angle", "Corner Angle", "", "angle, default 70deg, range 0..pi"),
    ("use_cyclic", "Cyclic", "", "bool, default true, skip_save"),
    ("stroke", "Stroke", "", "collection OperatorStrokeElement, hidden, skip_save"),
    ("wait_for_input", "Wait for Input", "", "bool, default true, hidden, skip_save"),
    ("is_curve_2d", "Curve 2D", "", "bool, hidden, skip_save"),
    ("bezier_as_nurbs", "As NURBS", "", "bool, hidden, skip_save"),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn elem(x: f32, y: f32) -> StrokeElem {
        StrokeElem { mval: [x, y], location_local: [x / 100.0, y / 100.0, 0.0],
                     pressure: 0.5, ..Default::default() }
    }
    #[test]
    fn sampling_and_cyclic() {
        let mut data = CurveDrawData::default();
        curve_draw_event_add_first(&mut data, elem(0.0, 0.0));
        curve_draw_event_add(&mut data, elem(0.5, 0.0)); // too close, dropped
        curve_draw_event_add(&mut data, elem(50.0, 0.0));
        curve_draw_event_add(&mut data, elem(50.0, 50.0));
        curve_draw_event_add(&mut data, elem(2.0, 2.0));
        assert_eq!(data.stroke.len(), 4);
        assert!(stroke_is_cyclic(&data.stroke, true));
        assert!(!stroke_is_cyclic(&data.stroke, false));
    }
    #[test]
    fn exec_creates_bezier() {
        let mut data = CurveDrawData { radius_min: 0.1, radius_max: 0.3,
                                       ..Default::default() };
        for i in 0..=10 {
            curve_draw_event_add(&mut data, elem(i as f32 * 10.0, (i * i) as f32));
        }
        let props = DrawProperties { error_threshold: 0.01, ..Default::default() };
        let (curve, actions) = curves_draw_exec(&data, &props);
        let curve = curve.expect("curve");
        assert!(curve.positions.len() >= 2);
        assert_eq!(curve.radius.len(), curve.positions.len());
        assert!(actions.contains(&DrawAction::Finished));
        assert_eq!(data.stroke_elem_radius_from_pressure(0.5), 0.2);
    }
    #[test]
    fn modal_flow() {
        let mut data = CurveDrawData::default();
        curve_draw_event_add_first(&mut data, elem(0.0, 0.0));
        assert_eq!(curves_draw_modal(&mut data, ModalEvent::MouseMove,
                                     Some(elem(20.0, 0.0))), ModalResult::Running);
        assert_eq!(curves_draw_modal(&mut data, ModalEvent::Escape, None),
                   ModalResult::Cancelled);
        assert!(data.stroke.is_empty());
    }
}

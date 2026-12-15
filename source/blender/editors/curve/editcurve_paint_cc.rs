//! Freehand curve drawing (`CURVE_OT_draw`).
//!
//! Stroke sampling, projection decisions, exec precalculation
//! (fit defaults, cyclic detection, radius taper) and spline
//! construction are implemented over stand-in values. Viewport depth
//! reads and GPU drawing are inputs/actions: the caller supplies a
//! [`ProjectionSample`] per mouse position (ray + optional depth hit),
//! and [`curve_draw_stroke_3d`] returns draw actions. The external
//! `curve_fit_nd` cubic fitter is replaced by a local corner-detecting
//! simplification (see STATUS).

pub const ORIGINAL_PATH: &str = "source/blender/editors/curve/editcurve_paint.cc";
pub const ORIGINAL_LINES: u32 = 1267;
pub const STATUS: &str = "written-partial: curve_fit_nd cubic fitting replaced by local \
    corner-detect + error simplification, viewport depth/GPU drawing supplied as \
    inputs/actions, depsgraph/notifier execution recorded as actions";

pub const SELECT: u8 = 1;
pub const STROKE_SAMPLE_DIST_MIN_PX: f32 = 1.0;
pub const STROKE_SAMPLE_DIST_MAX_PX: f32 = 3.0;
pub const STROKE_CYCLIC_DIST_PX: f32 = 8.0;
pub const CU_POLY: i32 = 0;
pub const CU_BEZIER: i32 = 1;
pub const CU_SMOOTH: i32 = 1 << 0;
pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_ALIGN: u8 = 3;

pub type Vec2 = [f32; 2];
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
fn is_zero(a: Vec3) -> bool {
    a == [0.0; 3]
}
fn interp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
/// Row-major 4x4 for world<->object transforms.
pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
pub fn transform_point(m: &Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}
/// Normal transform (transposed upper 3x3, normalized) as in the
/// original's `mul_transposed_mat3_m4_v3` + normalize.
pub fn transform_normal(m: &Mat4, n: Vec3) -> Vec3 {
    normalize([
        m[0][0] * n[0] + m[1][0] * n[1] + m[2][0] * n[2],
        m[0][1] * n[0] + m[1][1] * n[1] + m[2][1] * n[2],
        m[0][2] * n[0] + m[1][2] * n[1] + m[2][2] * n[2],
    ])
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeElem {
    pub mval: Vec2,
    pub location_world: Vec3,
    pub location_local: Vec3,
    pub normal_world: Vec3, // may be zero
    pub normal_local: Vec3,
    pub pressure: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveDrawState {
    Idle = 0,
    Painting = 1,
}

/// `CurvePaintSettings` fields this file reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePaintSettings {
    pub curve_type: i32, // CU_BEZIER / CU_POLY
    pub depth_mode_surface: bool, // CURVE_PAINT_PROJECT_SURFACE
    pub surface_plane: SurfacePlane,
    pub flag_depth_stroke_endpoints: bool,
    pub flag_depth_only_selected: bool,
    pub flag_depth_stroke_offset_abs: bool,
    pub flag_corners_detect: bool,
    pub flag_pressure_radius: bool,
    pub radius_min: f32,
    pub radius_max: f32,
    pub radius_taper_start: f32,
    pub radius_taper_end: f32,
    pub surface_offset: f32,
    pub error_threshold_px: f32,
    pub corner_angle: f32,
    pub fit_method: FitMethod,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacePlane {
    View,
    NormalView,
    NormalSurface,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMethod {
    Split,
    Refit,
}

/// Curve object data read by the operator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveObject {
    pub bevel_radius: f32,
    pub is_3d: bool,
    pub is_2d: bool,
    pub resolu: i32,
    pub resolv: i32,
    pub object_to_world: Mat4,
    pub world_to_object: Mat4,
}

/// Per-mouse-position viewport data supplied by the caller: the view
/// ray through the pixel and, when depth projection is active and the
/// depth sample is in range, the unprojected surface hit + normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectionSample {
    pub ray_origin: Vec3,
    pub ray_dir: Vec3,
    pub depth_hit: Option<(Vec3, Vec3)>, // (location, normal; normal may be zero)
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveDrawData {
    pub init_event_type: i32,
    pub curve_type: i32,
    pub use_plane: bool,
    pub plane: [f32; 4], // normalized normal + d
    pub use_depth: bool,
    pub use_offset: bool,
    pub offset: Vec3,
    pub surface_offset: f32,
    pub use_surface_offset_absolute: bool,
    pub use_substeps: bool,
    pub radius_min: f32,
    pub radius_max: f32,
    pub radius_range: f32,
    pub prev_mval: Vec2,
    pub prev_location_world: Vec3,
    pub prev_location_world_valid: Vec3,
    pub has_prev_elem: bool,
    pub state: CurveDrawState,
    pub stroke: Vec<StrokeElem>,
    pub has_draw_handle: bool,
}

impl CurveDrawData {
    pub fn radius_from_pressure(&self, pressure: f32, bevel_radius: f32) -> f32 {
        (pressure * self.radius_range + self.radius_min) * bevel_radius
    }
    pub fn elem_radius(&self, selem: &StrokeElem, bevel_radius: f32) -> f32 {
        self.radius_from_pressure(selem.pressure, bevel_radius)
    }
    /// `stroke_elem_pressure_set`: with a relative surface offset, the
    /// point moves along its normal by the radius change.
    pub fn elem_pressure_set(&self, selem: &mut StrokeElem, pressure: f32, ob: &CurveObject) {
        if self.surface_offset != 0.0
            && !self.use_surface_offset_absolute
            && !is_zero(selem.normal_local)
        {
            let adjust = self.radius_from_pressure(pressure, ob.bevel_radius)
                - self.radius_from_pressure(selem.pressure, ob.bevel_radius);
            selem.location_local = add(selem.location_local, scale(selem.normal_local, adjust));
            selem.location_world = transform_point(&ob.object_to_world, selem.location_local);
        }
        selem.pressure = pressure;
    }
}

pub fn stroke_elem_interp(a: &StrokeElem, b: &StrokeElem, t: f32) -> StrokeElem {
    StrokeElem {
        mval: [a.mval[0] + (b.mval[0] - a.mval[0]) * t, a.mval[1] + (b.mval[1] - a.mval[1]) * t],
        location_world: interp3(a.location_world, b.location_world, t),
        location_local: interp3(a.location_local, b.location_local, t),
        normal_world: [0.0; 3],
        normal_local: [0.0; 3],
        pressure: a.pressure + (b.pressure - a.pressure) * t,
    }
}

/// Intersect a ray with plane `n·x + d = 0` (`ED_view3d_win_to_3d_on_plane`).
pub fn ray_plane_intersect(origin: Vec3, dir: Vec3, plane: [f32; 4]) -> Option<Vec3> {
    let n = [plane[0], plane[1], plane[2]];
    let denom = dot(n, dir);
    if denom.abs() < 1e-8 {
        return None;
    }
    let t = -(dot(n, origin) + plane[3]) / denom;
    if t < 0.0 {
        return None;
    }
    Some(add(origin, scale(dir, t)))
}

/// `stroke_elem_project`: plane or depth projection, surface offset
/// along the depth normal, then the constant stroke offset.
pub fn stroke_elem_project(
    cdd: &CurveDrawData,
    sample: &ProjectionSample,
    surface_offset: f32,
    radius: f32,
) -> Option<(Vec3, Vec3)> {
    let (mut location, mut normal) = if cdd.use_plane {
        (ray_plane_intersect(sample.ray_origin, sample.ray_dir, cdd.plane)?, [0.0; 3])
    } else {
        let (hit, hit_normal) = sample.depth_hit?;
        let mut loc = hit;
        let mut nor = [0.0; 3];
        if surface_offset != 0.0 && !is_zero(hit_normal) {
            let offset = if cdd.use_surface_offset_absolute { 1.0 } else { radius };
            loc = add(loc, scale(hit_normal, offset * surface_offset));
            nor = hit_normal;
        }
        (loc, nor)
    };
    if cdd.use_offset {
        location = add(location, cdd.offset);
    }
    let _ = &mut normal;
    Some((location, normal))
}

/// `stroke_elem_project_fallback`: depth/plane projection, else place
/// the point on the view plane through the fallback depth location
/// (`ED_view3d_win_to_3d`). Returns whether real depth was found.
pub fn stroke_elem_project_fallback(
    cdd: &CurveDrawData,
    sample: &ProjectionSample,
    surface_offset: f32,
    radius: f32,
    location_fallback_depth: Vec3,
    ob: &CurveObject,
) -> (bool, Vec3, Vec3, Vec3, Vec3) {
    let projected = stroke_elem_project(cdd, sample, surface_offset, radius);
    let (found, location_world, normal_world) = match projected {
        Some((loc, nor)) => (true, loc, nor),
        None => {
            // Plane through fallback point, normal = view direction.
            let n = normalize(sample.ray_dir);
            let plane = [n[0], n[1], n[2], -dot(n, location_fallback_depth)];
            let loc = ray_plane_intersect(sample.ray_origin, sample.ray_dir, plane)
                .unwrap_or(location_fallback_depth);
            (false, loc, [0.0; 3])
        }
    };
    let location_local = transform_point(&ob.world_to_object, location_world);
    let normal_local = if !is_zero(normal_world) {
        transform_normal(&ob.object_to_world, normal_world)
    } else {
        [0.0; 3]
    };
    (found, location_world, location_local, normal_world, normal_local)
}

fn project_elem(
    cdd: &CurveDrawData,
    sample: &ProjectionSample,
    selem: &mut StrokeElem,
    ob: &CurveObject,
) -> bool {
    let radius = cdd.elem_radius(selem, ob.bevel_radius);
    let (found, lw, ll, nw, nl) = stroke_elem_project_fallback(
        cdd,
        sample,
        cdd.surface_offset,
        radius,
        cdd.prev_location_world_valid,
        ob,
    );
    selem.location_world = lw;
    selem.location_local = ll;
    selem.normal_world = nw;
    selem.normal_local = nl;
    found
}

/// Mouse event input for stroke sampling. `sample_at` resolves the
/// projection sample for any (substep) mouse position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawEvent {
    pub event_type: i32,
    pub mval: Vec2,
    pub pressure: f32,
}

/// `curve_draw_event_add`: append one sample, interpolating substeps
/// every `STROKE_SAMPLE_DIST_MAX_PX` when enabled.
pub fn curve_draw_event_add(
    cdd: &mut CurveDrawData,
    event: &DrawEvent,
    ob: &CurveObject,
    sample_at: &dyn Fn(Vec2) -> ProjectionSample,
) {
    let mut selem = StrokeElem { mval: event.mval, pressure: event.pressure, ..Default::default() };
    let sample = sample_at(event.mval);
    let is_depth_found = project_elem(cdd, &sample, &mut selem, ob);
    if is_depth_found {
        cdd.prev_location_world_valid = selem.location_world;
    }
    cdd.prev_location_world = selem.location_world;
    let dx = cdd.prev_mval[0] - selem.mval[0];
    let dy = cdd.prev_mval[1] - selem.mval[1];
    let len_sq = dx * dx + dy * dy;
    cdd.prev_mval = selem.mval;

    if cdd.use_substeps && cdd.has_prev_elem {
        if let Some(prev) = cdd.stroke.last().copied() {
            if len_sq >= STROKE_SAMPLE_DIST_MAX_PX * STROKE_SAMPLE_DIST_MAX_PX {
                let n = (len_sq.sqrt().ceil() as i32) / STROKE_SAMPLE_DIST_MAX_PX as i32;
                for i in 1..n {
                    let mut sub = stroke_elem_interp(&prev, &selem, i as f32 / n as f32);
                    let sub_sample = sample_at(sub.mval);
                    let sub_found = project_elem(cdd, &sub_sample, &mut sub, ob);
                    if !is_depth_found && sub_found {
                        cdd.prev_location_world_valid = sub.location_world;
                    }
                    cdd.stroke.push(sub);
                }
            }
        }
    }
    cdd.stroke.push(selem);
    cdd.has_prev_elem = true;
}

/// `curve_draw_event_add_first`: first sample; with surface projection
/// + endpoint mode, lock the rest of the stroke to a plane through the
/// first hit (normal per surface-plane setting), carrying any surface
/// offset over as a constant offset.
#[allow(clippy::too_many_arguments)]
pub fn curve_draw_event_add_first(
    cdd: &mut CurveDrawData,
    event: &DrawEvent,
    settings: &CurvePaintSettings,
    ob: &CurveObject,
    view_z_axis: Vec3,
    first_depth_normal: Option<Vec3>,
    sample_at: &dyn Fn(Vec2) -> ProjectionSample,
) {
    curve_draw_event_add(cdd, event, ob, sample_at);
    if settings.depth_mode_surface
        && cdd.use_depth
        && settings.flag_depth_stroke_endpoints
    {
        cdd.use_depth = false;
        cdd.use_plane = true;
        let mut normal = [0.0; 3];
        if matches!(settings.surface_plane, SurfacePlane::NormalView | SurfacePlane::NormalSurface)
        {
            if let Some(depth_normal) = first_depth_normal {
                normal = depth_normal;
                if settings.surface_plane == SurfacePlane::NormalView {
                    // Project surface normal onto the view plane.
                    let cross_a = cross(view_z_axis, normal);
                    normal = cross(normal, cross_a);
                }
            }
        }
        if is_zero(normal) {
            normal = view_z_axis;
        }
        let n = normalize(normal);
        cdd.plane = [n[0], n[1], n[2], -dot(n, cdd.prev_location_world_valid)];
        if cdd.surface_offset != 0.0 {
            let sample = sample_at(event.mval);
            if let Some((no_offset, _)) = stroke_elem_project(cdd, &sample, 0.0, 0.0) {
                cdd.offset = sub(cdd.prev_location_world_valid, no_offset);
                if !is_zero(cdd.offset) {
                    cdd.use_offset = true;
                }
            }
        }
    }
    cdd.init_event_type = event.event_type;
    cdd.state = CurveDrawState::Painting;
}

/// Operator properties (`CURVE_OT_draw` RNA).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawProperties {
    pub error_threshold: Option<f32>,
    pub fit_method: Option<FitMethod>,
    pub corner_angle: Option<f32>,
    pub use_cyclic: Option<bool>,
    pub stroke: Vec<OperatorStrokeElement>,
    pub wait_for_input: bool,
}
impl Default for DrawProperties {
    fn default() -> Self {
        Self {
            error_threshold: None,
            fit_method: None,
            corner_angle: None,
            use_cyclic: None,
            stroke: Vec::new(),
            wait_for_input: true,
        }
    }
}
/// `RNA_OperatorStrokeElement`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorStrokeElement {
    pub mouse: Vec2,
    pub location: Vec3, // world
    pub pressure: f32,
}

pub fn stroke_to_operator(cdd: &CurveDrawData) -> Vec<OperatorStrokeElement> {
    cdd.stroke
        .iter()
        .map(|s| OperatorStrokeElement {
            mouse: s.mval,
            location: s.location_world,
            pressure: s.pressure,
        })
        .collect()
}
pub fn stroke_from_operator(
    cdd: &mut CurveDrawData,
    elements: &[OperatorStrokeElement],
    ob: &CurveObject,
) {
    for e in elements {
        cdd.stroke.push(StrokeElem {
            mval: e.mouse,
            location_world: e.location,
            location_local: transform_point(&ob.world_to_object, e.location),
            pressure: e.pressure,
            ..Default::default()
        });
    }
}

/// `curve_draw_init`. `viewport_ok` stands for the region/rv3d/v3d/win/
/// scene presence check on invoke.
pub fn curve_draw_init(
    settings: &CurvePaintSettings,
    is_invoke: bool,
    viewport_ok: bool,
    stroke_property_empty: bool,
) -> Result<CurveDrawData, &'static str> {
    if is_invoke && !viewport_ok {
        return Err("Unable to access 3D viewport");
    }
    if !is_invoke && stroke_property_empty {
        return Err("The \"stroke\" cannot be empty");
    }
    Ok(CurveDrawData {
        init_event_type: 0,
        curve_type: settings.curve_type,
        use_plane: false,
        plane: [0.0; 4],
        use_depth: false,
        use_offset: false,
        offset: [0.0; 3],
        surface_offset: settings.surface_offset,
        use_surface_offset_absolute: settings.flag_depth_stroke_offset_abs,
        use_substeps: false,
        radius_min: settings.radius_min,
        radius_max: settings.radius_max,
        radius_range: settings.radius_max - settings.radius_min,
        prev_mval: [0.0; 2],
        prev_location_world: [0.0; 3],
        prev_location_world_valid: [0.0; 3],
        has_prev_elem: false,
        state: CurveDrawState::Idle,
        stroke: Vec::new(),
        has_draw_handle: false,
    })
}

/// Draw actions replacing the GPU stroke preview.
#[derive(Clone, Debug, PartialEq)]
pub enum StrokeDrawAction {
    /// Bevel-preview sphere at local location with radius.
    Sphere { location_local: Vec3, radius: f32 },
    /// Line strip through world locations (drawn twice: black wide,
    /// white narrow, depth test off).
    LineStrip { coords_world: Vec<Vec3>, passes: [(u32, f32); 2] },
}

/// `curve_draw_stroke_3d`.
pub fn curve_draw_stroke_3d(cdd: &CurveDrawData, ob: &CurveObject) -> Vec<StrokeDrawAction> {
    let mut out = Vec::new();
    if cdd.stroke.is_empty() {
        return out;
    }
    if ob.bevel_radius > 0.0 {
        for selem in &cdd.stroke {
            out.push(StrokeDrawAction::Sphere {
                location_local: selem.location_local,
                radius: cdd.elem_radius(selem, ob.bevel_radius),
            });
        }
    }
    if cdd.stroke.len() > 1 {
        out.push(StrokeDrawAction::LineStrip {
            coords_world: cdd.stroke.iter().map(|s| s.location_world).collect(),
            passes: [(0x00000000, 3.0), (0xffffffff, 1.0)],
        });
    }
    out
}

/// `curve_draw_exec_precalc`: fill unset operator properties from tool
/// settings / stroke geometry, and apply radius taper to pressures.
pub fn curve_draw_exec_precalc(
    cdd: &mut CurveDrawData,
    props: &mut DrawProperties,
    settings: &CurvePaintSettings,
    ob: &CurveObject,
    ui_scale: f32,
) {
    if props.fit_method.is_none() {
        props.fit_method = Some(settings.fit_method);
    }
    if props.corner_angle.is_none() {
        props.corner_angle = Some(if settings.flag_corners_detect {
            settings.corner_angle
        } else {
            std::f32::consts::PI
        });
    }
    if props.error_threshold.is_none() {
        let (mut len_3d, mut len_2d) = (0.0f32, 0.0f32);
        for w in cdd.stroke.windows(2) {
            len_3d += len(sub(w[1].location_local, w[0].location_local));
            let d = [w[1].mval[0] - w[0].mval[0], w[1].mval[1] - w[0].mval[1]];
            len_2d += (d[0] * d[0] + d[1] * d[1]).sqrt();
        }
        let scale_px = if len_3d > 0.0 && len_2d > 0.0 { len_3d / len_2d } else { 0.0 };
        props.error_threshold = Some(settings.error_threshold_px * ui_scale * scale_px);
    }
    if props.use_cyclic.is_none() {
        let mut use_cyclic = false;
        if cdd.stroke.len() > 2 {
            let first = cdd.stroke.first().unwrap().mval;
            let last = cdd.stroke.last().unwrap().mval;
            let d = [first[0] - last[0], first[1] - last[1]];
            let limit = STROKE_CYCLIC_DIST_PX * ui_scale;
            if d[0] * d[0] + d[1] * d[1] <= limit * limit {
                use_cyclic = true;
            }
        }
        props.use_cyclic = Some(use_cyclic);
    }
    if settings.radius_taper_start != 0.0 || settings.radius_taper_end != 0.0 {
        let mut lengths = Vec::with_capacity(cdd.stroke.len());
        let mut total = 0.0f32;
        lengths.push(0.0);
        for w in cdd.stroke.windows(2) {
            total += len(sub(w[1].location_local, w[0].location_local));
            lengths.push(total);
        }
        if settings.radius_taper_start != 0.0 && total > 0.0 {
            let taper_max = settings.radius_taper_start * total;
            for i in 0..cdd.stroke.len() {
                if lengths[i] >= taper_max {
                    break;
                }
                let p = cdd.stroke[i].pressure * (lengths[i] / taper_max);
                let mut selem = cdd.stroke[i];
                cdd.elem_pressure_set(&mut selem, p, ob);
                cdd.stroke[i] = selem;
            }
        }
        if settings.radius_taper_end != 0.0 && total > 0.0 {
            let taper_max = settings.radius_taper_end * total;
            let taper_min = total - taper_max;
            for i in (1..cdd.stroke.len()).rev() {
                if lengths[i] <= taper_min {
                    break;
                }
                let p = cdd.stroke[i].pressure * ((total - lengths[i]) / taper_max);
                let mut selem = cdd.stroke[i];
                cdd.elem_pressure_set(&mut selem, p, ob);
                cdd.stroke[i] = selem;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 3]; 3],
    pub h1: u8,
    pub h2: u8,
    pub flags: [u8; 3],
    pub radius: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4],
    pub flag: u8,
    pub radius: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Nurb {
    pub nurb_type: i32,
    pub flag: i32,
    pub flagu: i32,
    pub pntsu: usize,
    pub pntsv: usize,
    pub orderu: usize,
    pub orderv: usize,
    pub resolu: i32,
    pub resolv: i32,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
}

/// Corner indices: turning angle above `corner_angle` within a small
/// neighborhood (local stand-in for `curve_fit_corners_detect_fl`).
pub fn detect_corners(points: &[Vec3], corner_angle: f32) -> Vec<usize> {
    let mut corners = Vec::new();
    if corner_angle >= std::f32::consts::PI || points.len() < 3 {
        return corners;
    }
    for i in 1..points.len() - 1 {
        let a = normalize(sub(points[i], points[i - 1]));
        let b = normalize(sub(points[i + 1], points[i]));
        if is_zero(a) || is_zero(b) {
            continue;
        }
        let angle = dot(a, b).clamp(-1.0, 1.0).acos();
        if angle > corner_angle {
            corners.push(i);
        }
    }
    corners
}

/// Ramer-Douglas-Peucker simplification keeping corners/endpoints;
/// stand-in for the cubic fit's point reduction at `error_threshold`.
pub fn simplify_points(points: &[Vec3], error: f32, keep: &[usize]) -> Vec<usize> {
    let n = points.len();
    if n <= 2 {
        return (0..n).collect();
    }
    let mut kept = vec![false; n];
    kept[0] = true;
    kept[n - 1] = true;
    for &k in keep {
        if k < n {
            kept[k] = true;
        }
    }
    fn recurse(points: &[Vec3], a: usize, b: usize, error: f32, kept: &mut [bool]) {
        if b <= a + 1 {
            return;
        }
        let ab = sub(points[b], points[a]);
        let ab_len = len(ab);
        let (mut max_d, mut max_i) = (0.0f32, a);
        for i in a + 1..b {
            let d = if ab_len < 1e-8 {
                len(sub(points[i], points[a]))
            } else {
                len(cross(sub(points[i], points[a]), ab)) / ab_len
            };
            if d > max_d {
                max_d = d;
                max_i = i;
            }
        }
        if max_d > error {
            kept[max_i] = true;
            recurse(points, a, max_i, error, kept);
            recurse(points, max_i, b, error, kept);
        }
    }
    // Recurse between consecutive forced-keep anchors.
    let anchors: Vec<usize> = (0..n).filter(|&i| kept[i]).collect();
    for w in anchors.windows(2) {
        recurse(points, w[0], w[1], error, &mut kept);
    }
    (0..n).filter(|&i| kept[i]).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExecAction {
    DeselectAllCurves,
    AppendNurb,
    SetActiveNurb { actvert: i32 },
    NotifyGeometryData,
    TagDepsgraphUpdate,
}

/// `curve_draw_exec`: build the spline from the stroke.
pub fn curve_draw_exec(
    cdd: &CurveDrawData,
    props: &DrawProperties,
    settings: &CurvePaintSettings,
    ob: &CurveObject,
) -> (Nurb, Vec<ExecAction>) {
    let use_pressure_radius = settings.flag_pressure_radius
        || settings.radius_taper_start != 0.0
        || settings.radius_taper_end != 0.0;
    let radius_range = settings.radius_max - settings.radius_min;
    let mut nu = Nurb {
        nurb_type: cdd.curve_type,
        flag: CU_SMOOTH,
        flagu: 0,
        pntsu: 0,
        pntsv: 0,
        orderu: 0,
        orderv: 0,
        resolu: ob.resolu,
        resolv: ob.resolv,
        bezt: Vec::new(),
        bp: Vec::new(),
    };

    if cdd.curve_type == CU_BEZIER {
        // Dedupe consecutive identical samples (coords + pressure).
        let mut samples: Vec<&StrokeElem> = Vec::new();
        for s in &cdd.stroke {
            if let Some(prev) = samples.last() {
                if prev.location_local == s.location_local
                    && (!use_pressure_radius || prev.pressure == s.pressure)
                {
                    continue;
                }
            }
            samples.push(s);
        }
        let points: Vec<Vec3> = samples.iter().map(|s| s.location_local).collect();
        let fit_method = props.fit_method.unwrap_or(FitMethod::Refit);
        let error = props.error_threshold.unwrap_or(0.0);
        let corner_angle = props.corner_angle.unwrap_or(std::f32::consts::PI);
        let use_cyclic = props.use_cyclic.unwrap_or(false) && samples.len() > 2;
        let corners = if fit_method == FitMethod::Split {
            detect_corners(&points, corner_angle)
        } else {
            // Refit detects corners internally from the angle.
            detect_corners(&points, corner_angle)
        };
        let kept = simplify_points(&points, error, &corners);
        nu.pntsu = kept.len();
        for (idx, &i) in kept.iter().enumerate() {
            let center = points[i];
            let prev = if idx > 0 {
                points[kept[idx - 1]]
            } else if use_cyclic {
                points[*kept.last().unwrap()]
            } else {
                center
            };
            let next = if idx + 1 < kept.len() {
                points[kept[idx + 1]]
            } else if use_cyclic {
                points[kept[0]]
            } else {
                center
            };
            // Aligned handles along the neighbor chord (1/3 rule).
            let dir = normalize(sub(next, prev));
            let d_prev = len(sub(center, prev)) / 3.0;
            let d_next = len(sub(next, center)) / 3.0;
            let is_corner = corners.contains(&i)
                && (use_cyclic || (idx > 0 && idx + 1 < kept.len()));
            nu.bezt.push(BezTriple {
                vec: [
                    sub(center, scale(dir, d_prev)),
                    center,
                    add(center, scale(dir, d_next)),
                ],
                h1: if is_corner { HD_FREE } else { HD_ALIGN },
                h2: if is_corner { HD_FREE } else { HD_ALIGN },
                flags: [SELECT; 3],
                radius: if use_pressure_radius {
                    samples[i].pressure * cdd.radius_range + cdd.radius_min
                } else {
                    settings.radius_max
                },
            });
        }
        if use_cyclic {
            nu.flagu |= CU_NURB_CYCLIC;
        }
    } else {
        // CU_POLY
        nu.pntsu = cdd.stroke.len();
        nu.pntsv = 1;
        nu.resolv = 1;
        nu.orderu = 4;
        nu.orderv = 1;
        for s in &cdd.stroke {
            let mut co = s.location_local;
            if !ob.is_3d {
                co[2] = 0.0;
            }
            nu.bp.push(BPoint {
                vec: [co[0], co[1], co[2], 1.0],
                flag: SELECT,
                radius: if use_pressure_radius {
                    s.pressure * radius_range + settings.radius_min
                } else {
                    settings.radius_max
                },
            });
        }
    }

    let actvert = nu.pntsu as i32 - 1;
    (
        nu,
        vec![
            ExecAction::DeselectAllCurves,
            ExecAction::AppendNurb,
            ExecAction::SetActiveNurb { actvert },
            ExecAction::NotifyGeometryData,
            ExecAction::TagDepsgraphUpdate,
        ],
    )
}

/// Invoke setup decisions (`curve_draw_invoke` projection choice).
#[derive(Clone, Debug, PartialEq)]
pub enum InvokeAction {
    ExecFromStrokeProperty,
    ReportWarning(&'static str),
    NeedsGpuDepthOverride { selected_only: bool },
    AddDrawCallback,
    SetPaintBrushCursor,
    AddFirstPoint,
    AddModalHandler,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvokeContext {
    pub stroke_property_set: bool,
    pub shading_above_wire: bool,
    pub depth_override_succeeded: bool,
    pub cursor_location: Vec3,
    pub view_z_axis: Vec3,
    pub object_location: Vec3,
    pub object_z_axis: Vec3,
    pub fallback_location_world: Vec3, // win_to_3d at view center depth
}

/// Configure projection on `cdd` and return invoke actions. Modal
/// running is assumed when the stroke property is not preset.
pub fn curve_draw_invoke(
    cdd: &mut CurveDrawData,
    props: &DrawProperties,
    settings: &CurvePaintSettings,
    ob: &CurveObject,
    ctx: &InvokeContext,
) -> Vec<InvokeAction> {
    if ctx.stroke_property_set {
        return vec![InvokeAction::ExecFromStrokeProperty];
    }
    let mut actions = Vec::new();
    cdd.prev_location_world = ctx.fallback_location_world;
    cdd.prev_location_world_valid = ctx.fallback_location_world;
    cdd.has_draw_handle = true;
    actions.push(InvokeAction::AddDrawCallback);
    actions.push(InvokeAction::SetPaintBrushCursor);

    let (mut plane_no, mut plane_co) = (None, None);
    if ob.is_2d {
        plane_co = Some(ctx.object_location);
        plane_no = Some(ctx.object_z_axis);
        cdd.use_plane = true;
    } else {
        if settings.depth_mode_surface && ctx.shading_above_wire {
            actions.push(InvokeAction::NeedsGpuDepthOverride {
                selected_only: settings.flag_depth_only_selected,
            });
            if ctx.depth_override_succeeded {
                cdd.use_depth = true;
            } else {
                actions.push(InvokeAction::ReportWarning(
                    "Unable to access depth buffer, using view plane",
                ));
                cdd.use_depth = false;
            }
        }
        if !cdd.use_depth {
            plane_co = Some(ctx.cursor_location);
            plane_no = Some(ctx.view_z_axis);
            cdd.use_plane = true;
        }
        if cdd.use_depth && cdd.curve_type != CU_POLY {
            cdd.use_substeps = true;
        }
    }
    if cdd.use_plane {
        let n = normalize(plane_no.unwrap());
        cdd.plane = [n[0], n[1], n[2], -dot(n, plane_co.unwrap())];
    }
    if !props.wait_for_input {
        actions.push(InvokeAction::AddFirstPoint);
    }
    actions.push(InvokeAction::AddModalHandler);
    actions
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalEventKind {
    InitEventRelease,
    EscapeOrRightMouse,
    LeftMousePress,
    MouseMotion,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalResult {
    Running,
    Finished,  // precalc + stroke-to-operator + exec
    Cancelled, // cancel/exit
    AddFirstPoint,
    AddPoint,
    Ignored,
}

/// `curve_draw_modal` decision logic.
pub fn curve_draw_modal(
    cdd: &CurveDrawData,
    kind: ModalEventKind,
    mval: Vec2,
) -> ModalResult {
    match kind {
        ModalEventKind::InitEventRelease => ModalResult::Finished,
        ModalEventKind::EscapeOrRightMouse => ModalResult::Cancelled,
        ModalEventKind::LeftMousePress => ModalResult::AddFirstPoint,
        ModalEventKind::MouseMotion => {
            if cdd.state == CurveDrawState::Painting {
                let d = [mval[0] - cdd.prev_mval[0], mval[1] - cdd.prev_mval[1]];
                if d[0] * d[0] + d[1] * d[1]
                    > STROKE_SAMPLE_DIST_MIN_PX * STROKE_SAMPLE_DIST_MIN_PX
                {
                    return ModalResult::AddPoint;
                }
            }
            ModalResult::Running
        }
        ModalEventKind::Other => ModalResult::Running,
    }
}

/// Operator definition (`CURVE_OT_draw`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDefinition {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flag: &'static str,
    pub properties: &'static [&'static str],
}
pub const OPERATOR: OperatorDefinition = OperatorDefinition {
    name: "Draw Curve",
    idname: "CURVE_OT_draw",
    description: "Draw a freehand spline",
    poll: "ED_operator_editcurve",
    flag: "OPTYPE_REGISTER | OPTYPE_UNDO",
    properties: &[
        "error_threshold: float distance, range 0..10, soft 0.0001..10, precision 4",
        "fit_method: enum rna_enum_curve_fit_method_items, default REFIT",
        "corner_angle: float angle, default 70deg, range 0..pi",
        "use_cyclic: bool, default true, skip_save",
        "stroke: collection OperatorStrokeElement, hidden, skip_save",
        "wait_for_input: bool, default true, hidden, skip_save",
    ],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> CurvePaintSettings {
        CurvePaintSettings {
            curve_type: CU_BEZIER,
            depth_mode_surface: false,
            surface_plane: SurfacePlane::View,
            flag_depth_stroke_endpoints: false,
            flag_depth_only_selected: false,
            flag_depth_stroke_offset_abs: false,
            flag_corners_detect: true,
            flag_pressure_radius: true,
            radius_min: 0.0,
            radius_max: 1.0,
            radius_taper_start: 0.0,
            radius_taper_end: 0.0,
            surface_offset: 0.0,
            error_threshold_px: 10.0,
            corner_angle: 70.0f32.to_radians(),
            fit_method: FitMethod::Refit,
        }
    }
    fn object() -> CurveObject {
        CurveObject {
            bevel_radius: 0.5,
            is_3d: true,
            is_2d: false,
            resolu: 12,
            resolv: 4,
            object_to_world: IDENTITY,
            world_to_object: IDENTITY,
        }
    }
    fn plane_sample(mval: Vec2) -> ProjectionSample {
        // Orthographic-ish ray onto z=0 plane: x,y from pixels / 100.
        ProjectionSample {
            ray_origin: [mval[0] / 100.0, mval[1] / 100.0, 10.0],
            ray_dir: [0.0, 0.0, -1.0],
            depth_hit: None,
        }
    }
    #[test]
    fn init_validation_and_radius() {
        let s = settings();
        assert!(curve_draw_init(&s, true, false, false).is_err());
        assert!(curve_draw_init(&s, false, true, true).is_err());
        let cdd = curve_draw_init(&s, true, true, false).unwrap();
        assert_eq!(cdd.radius_from_pressure(1.0, 0.5), 0.5);
        assert_eq!(cdd.state, CurveDrawState::Idle);
    }
    #[test]
    fn stroke_sampling_with_substeps_and_precalc() {
        let s = settings();
        let ob = object();
        let mut cdd = curve_draw_init(&s, true, true, false).unwrap();
        cdd.use_plane = true;
        cdd.plane = [0.0, 0.0, 1.0, 0.0];
        cdd.use_substeps = true;
        let e1 = DrawEvent { event_type: 1, mval: [0.0, 0.0], pressure: 1.0 };
        curve_draw_event_add_first(&mut cdd, &e1, &s, &ob, [0.0, 0.0, 1.0], None, &plane_sample);
        assert_eq!(cdd.state, CurveDrawState::Painting);
        // 30px jump: substeps every 3px -> 9 interpolated + endpoint.
        let e2 = DrawEvent { event_type: 2, mval: [30.0, 0.0], pressure: 0.5 };
        curve_draw_event_add(&mut cdd, &e2, &ob, &plane_sample);
        assert_eq!(cdd.stroke.len(), 11);
        assert_eq!(cdd.stroke[1].mval, [3.0, 0.0]);
        let mut props = DrawProperties::default();
        curve_draw_exec_precalc(&mut cdd, &mut props, &s, &ob, 1.0);
        assert_eq!(props.fit_method, Some(FitMethod::Refit));
        // len_3d=0.3, len_2d=30 -> scale 0.01, error=10*0.01=0.1
        assert!((props.error_threshold.unwrap() - 0.1).abs() < 1e-6);
        assert_eq!(props.use_cyclic, Some(false));
    }
    #[test]
    fn cyclic_detection_and_taper() {
        let mut s = settings();
        s.radius_taper_start = 0.5;
        let ob = object();
        let mut cdd = curve_draw_init(&s, true, true, false).unwrap();
        for (i, mval) in [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [2.0, 2.0]].iter().enumerate() {
            cdd.stroke.push(StrokeElem {
                mval: *mval,
                location_local: [i as f32, 0.0, 0.0],
                pressure: 1.0,
                ..Default::default()
            });
        }
        let mut props = DrawProperties::default();
        curve_draw_exec_precalc(&mut cdd, &mut props, &s, &ob, 1.0);
        assert_eq!(props.use_cyclic, Some(true)); // ends within 8px
        assert_eq!(cdd.stroke[0].pressure, 0.0); // taper start
    }
    #[test]
    fn exec_poly_and_bezier_corner() {
        let ob = object();
        let mut s = settings();
        s.curve_type = CU_POLY;
        let mut cdd = curve_draw_init(&s, true, true, false).unwrap();
        for i in 0..3 {
            cdd.stroke.push(StrokeElem {
                location_local: [i as f32, 0.0, 1.0],
                pressure: 0.5,
                ..Default::default()
            });
        }
        let (nu, actions) = curve_draw_exec(&cdd, &DrawProperties::default(), &s, &ob);
        assert_eq!(nu.bp.len(), 3);
        assert_eq!(nu.bp[0].radius, 0.5);
        assert!(actions.contains(&ExecAction::SetActiveNurb { actvert: 2 }));

        s.curve_type = CU_BEZIER;
        let mut cdd = curve_draw_init(&s, true, true, false).unwrap();
        for p in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]] {
            cdd.stroke.push(StrokeElem { location_local: p, pressure: 1.0, ..Default::default() });
        }
        let mut props = DrawProperties::default();
        props.error_threshold = Some(0.01);
        props.corner_angle = Some(70.0f32.to_radians());
        props.fit_method = Some(FitMethod::Split);
        props.use_cyclic = Some(false);
        let (nu, _) = curve_draw_exec(&cdd, &props, &s, &ob);
        assert_eq!(nu.bezt.len(), 3);
        assert_eq!(nu.bezt[1].h1, HD_FREE); // 90-degree corner
    }
    #[test]
    fn modal_decisions() {
        let s = settings();
        let mut cdd = curve_draw_init(&s, true, true, false).unwrap();
        assert_eq!(curve_draw_modal(&cdd, ModalEventKind::MouseMotion, [5.0, 5.0]),
            ModalResult::Running);
        cdd.state = CurveDrawState::Painting;
        cdd.prev_mval = [0.0, 0.0];
        assert_eq!(curve_draw_modal(&cdd, ModalEventKind::MouseMotion, [0.5, 0.0]),
            ModalResult::Running);
        assert_eq!(curve_draw_modal(&cdd, ModalEventKind::MouseMotion, [2.0, 0.0]),
            ModalResult::AddPoint);
        assert_eq!(curve_draw_modal(&cdd, ModalEventKind::EscapeOrRightMouse, [0.0, 0.0]),
            ModalResult::Cancelled);
    }
}

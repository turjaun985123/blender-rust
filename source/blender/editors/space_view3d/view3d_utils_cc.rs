//! Rust equivalent of 3D viewport utility helpers: clip/dist ranges,
//! clipping planes, bound-box clipping, camera lock bookkeeping,
//! quad-view sync, auto-distance, radius-to-distance conversion and
//! axis-view quaternions. GPU depth-buffer reads, depsgraph camera
//! evaluation and theme lookups are outside this standalone file;
//! their inputs arrive as plain values.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_utils.cc";
pub const ORIGINAL_LINES: u32 = 1970;
pub const STATUS: &str = "written-partial: GPU depth-buffer reads, depsgraph/camera evaluation, theme/shading lookups, smooth-view animation, notifiers";

pub type Vec3 = [f32; 3];
/// Quaternion in Blender order (w, x, y, z).
pub type Quat = [f32; 4];
/// Column-major 4x4 matrix, Blender convention.
pub type Mat4 = [[f32; 4]; 4];

pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// `RegionView3D::persp` values from DNA view3d types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum Persp {
    Ortho = 0,
    Persp = 1,
    CamOb = 2,
}

pub const RV3D_CLIPPING: i32 = 1 << 2;
pub const RV3D_ZOFFSET_DISABLED: i32 = 1 << 6;
pub const RV3D_WAS_CAMOB: i32 = 1 << 7;

pub const RV3D_LOCK_ROTATION: i32 = 1 << 0;
pub const RV3D_BOXVIEW: i32 = 1 << 1;
pub const RV3D_BOXCLIP: i32 = 1 << 2;
pub const RV3D_LOCK_LOCATION: i32 = 1 << 3;
pub const RV3D_LOCK_ZOOM_AND_DOLLY: i32 = 1 << 4;

/// Axis-aligned view identifiers (`eRegionView3D_View`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum AxisView {
    User = 0,
    Front = 1,
    Back = 2,
    Left = 3,
    Right = 4,
    Top = 5,
    Bottom = 6,
    Camera = 8,
}

impl AxisView {
    pub fn is_axis(self) -> bool {
        matches!(self, Self::Front | Self::Back | Self::Left | Self::Right | Self::Top | Self::Bottom)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct View3D {
    pub clip_start: f32,
    pub clip_end: f32,
    pub grid: f32,
    pub lens: f32,
    pub camera: Option<String>,
    pub lock_camera: bool,
}

impl Default for View3D {
    fn default() -> Self {
        Self {
            clip_start: 0.01,
            clip_end: 1000.0,
            grid: 1.0,
            lens: 50.0,
            camera: None,
            lock_camera: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegionView3D {
    pub persp: Persp,
    pub is_persp: bool,
    pub rflag: i32,
    pub viewlock: i32,
    pub dist: f32,
    pub ofs: Vec3,
    pub viewquat: Quat,
    pub camzoom: f32,
    pub camofs: [f32; 2],
    pub view: AxisView,
    pub view_axis_roll: u8,
    pub clipbb: Option<[[f32; 4]; 6]>,
    pub lastview: Option<Box<RegionView3D>>,
}

impl Default for RegionView3D {
    fn default() -> Self {
        Self {
            persp: Persp::Persp,
            is_persp: true,
            rflag: 0,
            viewlock: 0,
            dist: 10.0,
            ofs: [0.0; 3],
            viewquat: [1.0, 0.0, 0.0, 0.0],
            camzoom: 0.0,
            camofs: [0.0, 0.0],
            view: AxisView::User,
            view_axis_roll: 0,
            clipbb: None,
            lastview: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Colors, clip and distance ranges
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadingType {
    Wire,
    Solid,
    Material,
    Rendered,
}

/// Background choice: theme color, or the scene world when requested.
pub fn ed_view3d_background_color_get(
    use_scene_world: bool,
    theme_background: [f32; 3],
    world_color: Option<[f32; 3]>,
) -> [f32; 3] {
    if use_scene_world {
        world_color.unwrap_or(theme_background)
    } else {
        theme_background
    }
}

/// Text needs a contrasting pair over the background; returns
/// (foreground, shadow) chosen by background luminance.
pub fn ed_view3d_text_colors_get(background: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let luminance = 0.2126 * background[0] + 0.7152 * background[1] + 0.0722 * background[2];
    if luminance > 0.5 {
        ([0.0, 0.0, 0.0], [1.0, 1.0, 1.0])
    } else {
        ([1.0, 1.0, 1.0], [0.0, 0.0, 0.0])
    }
}

pub fn ed_view3d_has_workbench_in_texture_color(
    shading: ShadingType,
    color_type_is_texture: bool,
) -> bool {
    shading == ShadingType::Solid && color_type_is_texture
}

pub fn ed_view3d_dist_soft_min_get(v3d: &View3D, use_persp_range: bool) -> f32 {
    if use_persp_range {
        v3d.clip_start * 1.5
    } else {
        v3d.grid * 0.001
    }
}

pub fn ed_view3d_dist_soft_range_get(v3d: &View3D, use_persp_range: bool) -> (f32, f32) {
    (ed_view3d_dist_soft_min_get(v3d, use_persp_range), v3d.clip_end * 10.0)
}

/// Clip range, widened for orthographic views so geometry behind the
/// view center is not cut off.
pub fn ed_view3d_clip_range_get(
    v3d: &View3D,
    rv3d: &RegionView3D,
    use_ortho_factor: bool,
) -> (f32, f32) {
    let (mut start, mut end) = (v3d.clip_start, v3d.clip_end);
    if use_ortho_factor && !rv3d.is_persp {
        // Orthographic projection needs symmetric depth around the center.
        let extent = rv3d.dist.abs().max(end);
        start = -extent;
        end = extent;
    }
    if start >= end {
        end = start + f32::EPSILON;
    }
    (start, end)
}

/// View plane half-extents at the view distance for a focal length.
pub fn ed_view3d_viewplane_get(
    lens_mm: f32,
    sensor_mm: f32,
    aspect: f32,
    dist: f32,
) -> (f32, f32) {
    let half_width = if lens_mm > 0.0 {
        dist * (sensor_mm * 0.5) / lens_mm
    } else {
        dist
    };
    let half_height = if aspect > 0.0 { half_width / aspect } else { half_width };
    (half_width, half_height)
}

pub fn view3d_operator_needs_gpu(has_region: bool, has_view3d: bool) -> bool {
    has_region && has_view3d
}

/// Polygon offset factor for overlay drawing; zero when disabled.
/// Orthographic camera views derive the distance from the window
/// matrix scale instead of the view distance.
pub fn ed_view3d_polygon_offset(rv3d: &RegionView3D, dist: f32, winmat: &Mat4) -> f32 {
    if rv3d.rflag & RV3D_ZOFFSET_DISABLED != 0 {
        return 0.0;
    }
    let mut viewdist = rv3d.dist;
    if dist != 0.0 {
        if rv3d.persp == Persp::CamOb && !rv3d.is_persp {
            let scale = winmat[0][0].abs().max(winmat[1][1].abs());
            if scale > 0.0 {
                viewdist = 1.0 / scale;
            }
        } else {
            viewdist = dist;
        }
    }
    if viewdist <= 0.0 {
        return 0.0;
    }
    // Small depth bias inversely related to distance.
    1.0 / viewdist
}

// ---------------------------------------------------------------------------
// Clipping planes and bound boxes
// ---------------------------------------------------------------------------

/// Six clipping planes from an axis-aligned bound box, each stored as
/// (normal, constant) with `normal·p + constant >= 0` inside.
pub fn ed_view3d_clipping_calc_from_boundbox(min: Vec3, max: Vec3) -> [[f32; 4]; 6] {
    [
        [1.0, 0.0, 0.0, -min[0]],
        [-1.0, 0.0, 0.0, max[0]],
        [0.0, 1.0, 0.0, -min[1]],
        [0.0, -1.0, 0.0, max[1]],
        [0.0, 0.0, 1.0, -min[2]],
        [0.0, 0.0, -1.0, max[2]],
    ]
}

pub fn ed_view3d_clipping_calc(rv3d: &mut RegionView3D, min: Vec3, max: Vec3) {
    rv3d.clipbb = Some(ed_view3d_clipping_calc_from_boundbox(min, max));
    rv3d.rflag |= RV3D_CLIPPING;
}

pub fn point_in_planes(planes: &[[f32; 4]; 6], p: Vec3) -> bool {
    planes.iter().all(|pl| pl[0] * p[0] + pl[1] * p[1] + pl[2] * p[2] + pl[3] >= 0.0)
}

/// Min/max of the points that survive the clipping planes.
pub fn ed_view3d_clipping_clamp_minmax(
    planes: &[[f32; 4]; 6],
    points: &[Vec3],
) -> Option<(Vec3, Vec3)> {
    let mut result: Option<(Vec3, Vec3)> = None;
    for &p in points {
        if !point_in_planes(planes, p) {
            continue;
        }
        match &mut result {
            Some((min, max)) => {
                for i in 0..3 {
                    min[i] = min[i].min(p[i]);
                    max[i] = max[i].max(p[i]);
                }
            }
            None => result = Some((p, p)),
        }
    }
    result
}

pub fn transform_point(m: &Mat4, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

/// Whether a bound box (given by min/max, transformed by `m`) is fully
/// clipped away by the planes.
pub fn ed_view3d_boundbox_clip_ex(
    planes: &[[f32; 4]; 6],
    min: Vec3,
    max: Vec3,
    m: &Mat4,
) -> bool {
    for plane in planes {
        // Test the corner most aligned with the plane normal; if even
        // that corner is outside, the whole box is outside.
        let corner = [
            if plane[0] >= 0.0 { max[0] } else { min[0] },
            if plane[1] >= 0.0 { max[1] } else { min[1] },
            if plane[2] >= 0.0 { max[2] } else { min[2] },
        ];
        let world = transform_point(m, corner);
        if plane[0] * world[0] + plane[1] * world[1] + plane[2] * world[2] + plane[3] < 0.0 {
            return true;
        }
    }
    false
}

pub fn ed_view3d_boundbox_clip(rv3d: &RegionView3D, min: Vec3, max: Vec3) -> bool {
    if rv3d.rflag & RV3D_CLIPPING == 0 {
        return false;
    }
    match &rv3d.clipbb {
        Some(planes) => ed_view3d_boundbox_clip_ex(planes, min, max, &MAT4_IDENTITY),
        None => false,
    }
}

// ---------------------------------------------------------------------------
// View state: lock, last view, perspective switching
// ---------------------------------------------------------------------------

pub fn ed_view3d_offset_lock_check(rv3d: &RegionView3D) -> bool {
    rv3d.viewlock & RV3D_LOCK_LOCATION != 0
}

pub fn ed_view3d_lastview_store(rv3d: &mut RegionView3D) {
    let mut snapshot = rv3d.clone();
    snapshot.lastview = None;
    rv3d.lastview = Some(Box::new(snapshot));
}

pub fn ed_view3d_lock_clear(rv3d: &mut RegionView3D) {
    rv3d.viewlock &= !(RV3D_LOCK_ROTATION | RV3D_LOCK_LOCATION | RV3D_LOCK_ZOOM_AND_DOLLY);
}

/// Leaving camera view restores perspective/ortho from before.
pub fn ed_view3d_persp_switch_from_camera(rv3d: &mut RegionView3D) {
    if rv3d.persp == Persp::CamOb {
        rv3d.persp = if rv3d.is_persp { Persp::Persp } else { Persp::Ortho };
        rv3d.rflag |= RV3D_WAS_CAMOB;
    }
}

/// Ensure a usable perspective state; returns whether it changed.
pub fn ed_view3d_persp_ensure(rv3d: &mut RegionView3D, has_camera: bool) -> bool {
    if rv3d.persp == Persp::CamOb && !has_camera {
        ed_view3d_persp_switch_from_camera(rv3d);
        return true;
    }
    false
}

/// Camera-view zoom factor from the stored zoom steps (each step is a
/// fixed multiplicative increment upstream).
pub fn ed_view3d_camera_view_zoom_scale(camzoom: f32) -> f32 {
    // Zoom is stored in a -30..30-ish range mapped exponentially.
    let clamped = camzoom.clamp(-30.0, 30.0);
    (1.0 + clamped / 50.0).powi(2).max(f32::EPSILON)
}

pub fn ed_view3d_camera_view_pan(rv3d: &mut RegionView3D, delta: [f32; 2]) {
    rv3d.camofs[0] += delta[0];
    rv3d.camofs[1] += delta[1];
}

pub fn ed_view3d_camera_lock_check(v3d: &View3D, rv3d: &RegionView3D) -> bool {
    v3d.lock_camera && rv3d.persp == Persp::CamOb && v3d.camera.is_some()
}

/// Distance from a camera position to the view center, with fallback.
pub fn ed_view3d_offset_distance(camera_loc: Vec3, ofs: Vec3, fallback: f32) -> f32 {
    let d = [
        camera_loc[0] + ofs[0],
        camera_loc[1] + ofs[1],
        camera_loc[2] + ofs[2],
    ];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len > 0.0 && len.is_finite() { len } else { fallback }
}

pub const VIEW3D_DIST_FALLBACK: f32 = 10.0;

// ---------------------------------------------------------------------------
// Quad view
// ---------------------------------------------------------------------------

/// Copy the shared offset components between box views: components
/// where both views have a screen axis keep the source value.
pub fn view3d_boxview_sync_axis(
    src_ofs: Vec3,
    src_axes: [bool; 3],
    dst: &mut RegionView3D,
    dst_axes: [bool; 3],
) {
    for i in 0..3 {
        if src_axes[i] && dst_axes[i] {
            dst.ofs[i] = src_ofs[i];
        }
    }
}

pub fn view3d_boxview_copy(src: &RegionView3D, dst: &mut RegionView3D) {
    dst.dist = src.dist;
    dst.ofs = src.ofs;
    dst.clipbb = src.clipbb;
    if src.rflag & RV3D_CLIPPING != 0 {
        dst.rflag |= RV3D_CLIPPING;
    }
}

/// Update the three axis regions of a quad view from the user region.
pub fn ed_view3d_quadview_update(user: &RegionView3D, axis_regions: &mut [RegionView3D]) {
    for region in axis_regions.iter_mut() {
        region.dist = user.dist;
        region.clipbb = user.clipbb;
    }
}

// ---------------------------------------------------------------------------
// Auto-distance and radius conversion
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AutoDistLast {
    pub ofs: Vec3,
    pub dist: f32,
    pub valid: bool,
}

impl AutoDistLast {
    pub fn check(&self, ofs: Vec3, dist: f32) -> bool {
        self.valid && self.ofs == ofs && (self.dist - dist).abs() < f32::EPSILON
    }
    pub fn clear(&mut self) {
        self.valid = false;
    }
    pub fn set(&mut self, ofs: Vec3, dist: f32) {
        self.ofs = ofs;
        self.dist = dist;
        self.valid = true;
    }
    pub fn get(&self) -> Option<(Vec3, f32)> {
        if self.valid { Some((self.ofs, self.dist)) } else { None }
    }
}

/// Pick the nearest usable depth from samples gathered with growing
/// margins; `f32::MAX` marks "no geometry".
pub fn autodist_pick_depth(samples: &[f32]) -> Option<f32> {
    samples.iter().copied().find(|d| *d != f32::MAX && d.is_finite())
}

pub fn ed_view3d_radius_to_dist_persp(radius: f32, lens_mm: f32, sensor_mm: f32) -> f32 {
    if lens_mm <= 0.0 {
        return radius;
    }
    radius * lens_mm / (sensor_mm * 0.5).max(f32::EPSILON)
}

pub fn ed_view3d_radius_to_dist_ortho(radius: f32, ortho_scale: f32) -> f32 {
    // In ortho the "distance" encodes scale directly.
    if ortho_scale > 0.0 { radius / ortho_scale } else { radius }
}

pub fn ed_view3d_radius_to_dist(
    rv3d: &RegionView3D,
    radius: f32,
    lens_mm: f32,
    sensor_mm: f32,
    ortho_scale: f32,
) -> f32 {
    if rv3d.is_persp {
        ed_view3d_radius_to_dist_persp(radius, lens_mm, sensor_mm)
    } else {
        ed_view3d_radius_to_dist_ortho(radius, ortho_scale)
    }
}

/// Set view distance, clamped to the soft range.
pub fn ed_view3d_distance_set(rv3d: &mut RegionView3D, v3d: &View3D, dist: f32) {
    let (min, max) = ed_view3d_dist_soft_range_get(v3d, rv3d.is_persp);
    rv3d.dist = dist.clamp(min, max);
}

pub fn ed_view3d_distance_set_from_location(
    rv3d: &mut RegionView3D,
    v3d: &View3D,
    location: Vec3,
) {
    let dist = ed_view3d_offset_distance(location, rv3d.ofs, VIEW3D_DIST_FALLBACK);
    ed_view3d_distance_set(rv3d, v3d, dist);
}

// ---------------------------------------------------------------------------
// Axis-view quaternions
// ---------------------------------------------------------------------------

fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}

fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

fn quat_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let half = angle * 0.5;
    let s = half.sin();
    quat_normalize([half.cos(), axis[0] * s, axis[1] * s, axis[2] * s])
}

/// Base orientation per axis view (roll 0), then rolled about the view
/// axis in 90-degree steps.
pub fn ed_view3d_quat_from_axis_view(view: AxisView, roll: u8) -> Option<Quat> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let base = match view {
        AxisView::Front => quat_axis_angle([1.0, 0.0, 0.0], FRAC_PI_2),
        AxisView::Back => quat_mul(
            quat_axis_angle([0.0, 0.0, 1.0], PI),
            quat_axis_angle([1.0, 0.0, 0.0], FRAC_PI_2),
        ),
        AxisView::Left => quat_mul(
            quat_axis_angle([0.0, 0.0, 1.0], -FRAC_PI_2),
            quat_axis_angle([1.0, 0.0, 0.0], FRAC_PI_2),
        ),
        AxisView::Right => quat_mul(
            quat_axis_angle([0.0, 0.0, 1.0], FRAC_PI_2),
            quat_axis_angle([1.0, 0.0, 0.0], FRAC_PI_2),
        ),
        AxisView::Top => [1.0, 0.0, 0.0, 0.0],
        AxisView::Bottom => quat_axis_angle([1.0, 0.0, 0.0], PI),
        AxisView::User | AxisView::Camera => return None,
    };
    let roll_quat = quat_axis_angle([0.0, 0.0, 1.0], (roll % 4) as f32 * FRAC_PI_2);
    Some(quat_normalize(quat_mul(base, roll_quat)))
}

/// Recognize an axis view from a quaternion within `epsilon`.
pub fn ed_view3d_quat_to_axis_view(quat: Quat, epsilon: f32) -> Option<(AxisView, u8)> {
    let q = quat_normalize(quat);
    for view in [
        AxisView::Front, AxisView::Back, AxisView::Left,
        AxisView::Right, AxisView::Top, AxisView::Bottom,
    ] {
        for roll in 0..4u8 {
            let candidate = ed_view3d_quat_from_axis_view(view, roll)?;
            // q and -q describe the same rotation.
            let dot: f32 = (0..4).map(|i| q[i] * candidate[i]).sum();
            if (1.0 - dot.abs()) <= epsilon {
                return Some((view, roll));
            }
        }
    }
    None
}

/// Snap a near-axis quaternion exactly onto its axis view.
pub fn ed_view3d_quat_to_axis_view_and_reset_quat(
    quat: &mut Quat,
    epsilon: f32,
) -> Option<(AxisView, u8)> {
    let found = ed_view3d_quat_to_axis_view(*quat, epsilon)?;
    *quat = ed_view3d_quat_from_axis_view(found.0, found.1)?;
    Some(found)
}

/// View matrix from offset/quaternion/distance (translation is the
/// negated center, rotation the inverse view quaternion).
pub fn ed_view3d_to_m4(rv3d: &RegionView3D) -> Mat4 {
    let q = quat_normalize(rv3d.viewquat);
    let (w, x, y, z) = (q[0], -q[1], -q[2], -q[3]);
    let mut m = MAT4_IDENTITY;
    m[0][0] = 1.0 - 2.0 * (y * y + z * z);
    m[0][1] = 2.0 * (x * y + z * w);
    m[0][2] = 2.0 * (x * z - y * w);
    m[1][0] = 2.0 * (x * y - z * w);
    m[1][1] = 1.0 - 2.0 * (x * x + z * z);
    m[1][2] = 2.0 * (y * z + x * w);
    m[2][0] = 2.0 * (x * z + y * w);
    m[2][1] = 2.0 * (y * z - x * w);
    m[2][2] = 1.0 - 2.0 * (x * x + y * y);
    // Center is -ofs; camera sits dist behind it along view Z.
    let center = [-rv3d.ofs[0], -rv3d.ofs[1], -rv3d.ofs[2]];
    let rotated = transform_point(
        &{
            let mut r = m;
            r[3] = [0.0, 0.0, 0.0, 1.0];
            r
        },
        center,
    );
    m[3][0] = -rotated[0];
    m[3][1] = -rotated[1];
    m[3][2] = -rotated[2] - rv3d.dist;
    m
}

/// Unproject a screen point at a given depth through an inverse
/// view-projection matrix.
pub fn ed_view3d_depth_unproject_v3(
    inv_view_proj: &Mat4,
    ndc: [f32; 3],
) -> Option<Vec3> {
    let clip = [
        inv_view_proj[0][0] * ndc[0] + inv_view_proj[1][0] * ndc[1]
            + inv_view_proj[2][0] * ndc[2] + inv_view_proj[3][0],
        inv_view_proj[0][1] * ndc[0] + inv_view_proj[1][1] * ndc[1]
            + inv_view_proj[2][1] * ndc[2] + inv_view_proj[3][1],
        inv_view_proj[0][2] * ndc[0] + inv_view_proj[1][2] * ndc[1]
            + inv_view_proj[2][2] * ndc[2] + inv_view_proj[3][2],
        inv_view_proj[0][3] * ndc[0] + inv_view_proj[1][3] * ndc[1]
            + inv_view_proj[2][3] * ndc[2] + inv_view_proj[3][3],
    ];
    if clip[3] == 0.0 {
        return None;
    }
    Some([clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_and_clip() {
        let v3d = View3D::default();
        assert!((ed_view3d_dist_soft_min_get(&v3d, true) - 0.015).abs() < 1e-6);
        assert!((ed_view3d_dist_soft_min_get(&v3d, false) - 0.001).abs() < 1e-9);
        assert_eq!(ed_view3d_dist_soft_range_get(&v3d, true).1, 10000.0);
        let mut rv3d = RegionView3D { is_persp: false, dist: 5.0, ..Default::default() };
        let (start, end) = ed_view3d_clip_range_get(&v3d, &rv3d, true);
        assert!(start < 0.0 && end > 0.0);
        rv3d.is_persp = true;
        assert_eq!(ed_view3d_clip_range_get(&v3d, &rv3d, true), (0.01, 1000.0));
    }

    #[test]
    fn clipping_planes_and_boundbox() {
        let planes = ed_view3d_clipping_calc_from_boundbox([-1.0; 3], [1.0; 3]);
        assert!(point_in_planes(&planes, [0.0; 3]));
        assert!(!point_in_planes(&planes, [2.0, 0.0, 0.0]));
        assert!(!ed_view3d_boundbox_clip_ex(&planes, [-0.5; 3], [0.5; 3], &MAT4_IDENTITY));
        assert!(ed_view3d_boundbox_clip_ex(&planes, [2.0; 3], [3.0; 3], &MAT4_IDENTITY));
        let clamped = ed_view3d_clipping_clamp_minmax(&planes, &[[0.0; 3], [5.0; 3]]).unwrap();
        assert_eq!(clamped, ([0.0; 3], [0.0; 3]));
    }

    #[test]
    fn axis_quats_round_trip() {
        for view in [AxisView::Front, AxisView::Back, AxisView::Left,
                     AxisView::Right, AxisView::Top, AxisView::Bottom] {
            for roll in 0..4u8 {
                let q = ed_view3d_quat_from_axis_view(view, roll).unwrap();
                assert_eq!(ed_view3d_quat_to_axis_view(q, 1e-4), Some((view, roll)));
            }
        }
        assert!(ed_view3d_quat_from_axis_view(AxisView::User, 0).is_none());
    }

    #[test]
    fn view_state_helpers() {
        let mut rv3d = RegionView3D { persp: Persp::CamOb, ..Default::default() };
        assert!(ed_view3d_persp_ensure(&mut rv3d, false));
        assert_eq!(rv3d.persp, Persp::Persp);
        rv3d.viewlock = RV3D_LOCK_LOCATION | RV3D_LOCK_ROTATION;
        assert!(ed_view3d_offset_lock_check(&rv3d));
        ed_view3d_lock_clear(&mut rv3d);
        assert_eq!(rv3d.viewlock, 0);
        ed_view3d_lastview_store(&mut rv3d);
        assert!(rv3d.lastview.is_some());
        let mut last = AutoDistLast::default();
        last.set([1.0, 2.0, 3.0], 4.0);
        assert!(last.check([1.0, 2.0, 3.0], 4.0));
        last.clear();
        assert!(last.get().is_none());
        assert_eq!(autodist_pick_depth(&[f32::MAX, 2.5]), Some(2.5));
    }

    #[test]
    fn distance_and_unproject() {
        let v3d = View3D::default();
        let mut rv3d = RegionView3D::default();
        ed_view3d_distance_set(&mut rv3d, &v3d, 1e9);
        assert_eq!(rv3d.dist, 10000.0);
        assert_eq!(
            ed_view3d_depth_unproject_v3(&MAT4_IDENTITY, [0.5, -0.5, 0.0]),
            Some([0.5, -0.5, 0.0])
        );
        assert!(ed_view3d_camera_view_zoom_scale(0.0) > 0.0);
    }
}

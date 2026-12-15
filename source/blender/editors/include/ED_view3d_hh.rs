//! 3D Viewport editor interface: view context, depth cache, cursor
//! orientation/snap state, projection and unprojection, window-to-ray
//! / window-to-3D conversion, pixel size and depth factor, clipping
//! planes and segment clipping, screen-space element iteration,
//! navigation, GPU selection stand-ins, autodist, quad view, axis
//! views, camera lock/zoom/pan, grid scale, shading/xray/retopology
//! queries, local view, and XR mirror state. Vector/matrix/quaternion
//! math is real; GPU drawing/selection and depsgraph walks are
//! recorded as actions over stand-in tables.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_view3d.hh";
pub const ORIGINAL_LINES: u32 = 1519;
pub const STATUS: &str = "written-partial: GPU draw/selection and depsgraph walks recorded as actions";

pub const IS_CLIPPED: i32 = 12000;
pub const VIEW3D_MARGIN: f32 = 1.4;
pub const VIEW3D_DIST_FALLBACK: f32 = 1.0;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
/// Column-major 4x4: `m[col][row]`.
pub type Mat4 = [[f32; 4]; 4];
/// Quaternion in (w, x, y, z) order.
pub type Quat = [f32; 4];

pub fn v3_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn v3_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn v3_scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn v3_dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn v3_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn v3_len(a: Vec3) -> f32 { v3_dot(a, a).sqrt() }
pub fn v3_normalize(a: Vec3) -> Vec3 {
    let len = v3_len(a);
    if len <= 0.0 { [0.0; 3] } else { v3_scale(a, 1.0 / len) }
}
pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_mul_vec4(m: &Mat4, v: Vec4) -> Vec4 {
    let mut out = [0.0f32; 4];
    for row in 0..4 {
        out[row] = (0..4).map(|col| m[col][row] * v[col]).sum();
    }
    out
}
pub fn mat4_mul_point(m: &Mat4, p: Vec3) -> Vec3 {
    let r = mat4_mul_vec4(m, [p[0], p[1], p[2], 1.0]);
    if r[3] != 0.0 && r[3] != 1.0 {
        [r[0] / r[3], r[1] / r[3], r[2] / r[3]]
    } else { [r[0], r[1], r[2]] }
}
pub fn mat4_mul_dir(m: &Mat4, d: Vec3) -> Vec3 {
    let r = mat4_mul_vec4(m, [d[0], d[1], d[2], 0.0]);
    [r[0], r[1], r[2]]
}
pub fn mat4_translation(t: Vec3) -> Mat4 {
    let mut m = mat4_identity();
    m[3] = [t[0], t[1], t[2], 1.0];
    m
}
/// General 4x4 inverse via adjugate; `None` when singular.
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    let a = |r: usize, c: usize| m[c][r];
    let det3 = |m00: f32, m01: f32, m02: f32,
                m10: f32, m11: f32, m12: f32,
                m20: f32, m21: f32, m22: f32| {
        m00 * (m11 * m22 - m12 * m21)
            - m01 * (m10 * m22 - m12 * m20)
            + m02 * (m10 * m21 - m11 * m20)
    };
    let mut cof = [[0.0f32; 4]; 4];
    for r in 0..4 {
        for c in 0..4 {
            let rows: Vec<usize> = (0..4).filter(|&i| i != r).collect();
            let cols: Vec<usize> = (0..4).filter(|&i| i != c).collect();
            let minor = det3(
                a(rows[0], cols[0]), a(rows[0], cols[1]), a(rows[0], cols[2]),
                a(rows[1], cols[0]), a(rows[1], cols[1]), a(rows[1], cols[2]),
                a(rows[2], cols[0]), a(rows[2], cols[1]), a(rows[2], cols[2]));
            cof[r][c] = if (r + c) % 2 == 0 { minor } else { -minor };
        }
    }
    let det: f32 = (0..4).map(|c| a(0, c) * cof[0][c]).sum();
    if det.abs() < 1e-12 { return None; }
    let mut inv = mat4_identity();
    for r in 0..4 {
        for c in 0..4 {
            inv[c][r] = cof[c][r] / det;
        }
    }
    Some(inv)
}
pub fn quat_normalize(q: Quat) -> Quat {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len <= 0.0 { [1.0, 0.0, 0.0, 0.0] }
    else { [q[0] / len, q[1] / len, q[2] / len, q[3] / len] }
}
pub fn quat_to_mat4(q: Quat) -> Mat4 {
    let [w, x, y, z] = quat_normalize(q);
    let mut m = mat4_identity();
    m[0] = [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w),
        2.0 * (x * z - y * w), 0.0];
    m[1] = [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + x * w), 0.0];
    m[2] = [2.0 * (x * z + y * w), 2.0 * (y * z - x * w),
        1.0 - 2.0 * (x * x + y * y), 0.0];
    m
}
pub fn quat_from_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let a = v3_normalize(axis);
    let s = (angle / 2.0).sin();
    [(angle / 2.0).cos(), a[0] * s, a[1] * s, a[2] * s]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerspMode { Ortho, Persp, Camera }

#[derive(Clone, Copy, Debug)]
pub struct RegionView3dSnapshot {
    pub ofs: Vec3,
    pub dist: f32,
    pub viewquat: Quat,
    pub persp: PerspMode,
}

#[derive(Clone, Debug)]
pub struct RegionView3d {
    pub viewmat: Mat4,
    pub viewinv: Mat4,
    pub winmat: Mat4,
    pub persmat: Mat4,
    pub persinv: Mat4,
    pub ofs: Vec3,
    pub dist: f32,
    pub viewquat: Quat,
    pub persp: PerspMode,
    pub is_local: bool,
    pub clip_planes: Option<[Vec4; 6]>,
    pub lastview: Option<Box<RegionView3dSnapshot>>,
    pub matrix_store: Option<Box<RegionView3dSnapshot>>,
}
impl Default for RegionView3d {
    fn default() -> Self {
        Self { viewmat: mat4_identity(), viewinv: mat4_identity(),
            winmat: mat4_identity(), persmat: mat4_identity(),
            persinv: mat4_identity(), ofs: [0.0; 3], dist: 10.0,
            viewquat: [1.0, 0.0, 0.0, 0.0], persp: PerspMode::Persp,
            is_local: false, clip_planes: None, lastview: None,
            matrix_store: None }
    }
}
impl RegionView3d {
    pub fn view_direction(&self) -> Vec3 {
        v3_normalize([-self.viewinv[2][0], -self.viewinv[2][1], -self.viewinv[2][2]])
    }
    pub fn eye_position(&self) -> Vec3 {
        [self.viewinv[3][0], self.viewinv[3][1], self.viewinv[3][2]]
    }
    pub fn update_viewmat(&mut self, winmat: Mat4) {
        let rot = quat_to_mat4(self.viewquat);
        let mut inv = mat4_mul(&mat4_translation(self.ofs), &rot);
        inv = mat4_mul(&inv, &mat4_translation([0.0, 0.0, self.dist]));
        self.viewinv = inv;
        self.viewmat = mat4_invert(&inv).unwrap_or_else(mat4_identity);
        self.winmat = winmat;
        self.persmat = mat4_mul(&winmat, &self.viewmat);
        self.persinv = mat4_invert(&self.persmat).unwrap_or_else(mat4_identity);
    }
    pub fn init_mats(&mut self, object_matrix: Option<&Mat4>) {
        if let Some(obmat) = object_matrix {
            self.viewmat = mat4_mul(&self.viewmat, obmat);
            self.persmat = mat4_mul(&self.winmat, &self.viewmat);
            self.persinv = mat4_invert(&self.persmat).unwrap_or_else(mat4_identity);
        }
    }
    pub fn clear_mats(&mut self) {
        self.viewmat = mat4_identity();
        self.viewinv = mat4_identity();
        self.persmat = self.winmat;
        self.persinv = mat4_invert(&self.persmat).unwrap_or_else(mat4_identity);
    }
    pub fn check_mats(&self) -> bool {
        let expect = mat4_mul(&self.winmat, &self.viewmat);
        (0..4).all(|c| (0..4).all(|r| (expect[c][r] - self.persmat[c][r]).abs() < 1e-4))
    }
    fn snapshot(&self) -> RegionView3dSnapshot {
        RegionView3dSnapshot { ofs: self.ofs, dist: self.dist,
            viewquat: self.viewquat, persp: self.persp }
    }
    pub fn lastview_store(&mut self) {
        self.lastview = Some(Box::new(self.snapshot()));
    }
    pub fn mats_store(&mut self) {
        self.matrix_store = Some(Box::new(self.snapshot()));
    }
    pub fn mats_restore(&mut self, winmat: Mat4) -> bool {
        let Some(snap) = self.matrix_store.take() else { return false };
        self.ofs = snap.ofs;
        self.dist = snap.dist;
        self.viewquat = snap.viewquat;
        self.persp = snap.persp;
        self.update_viewmat(winmat);
        true
    }
    pub fn mats_free(&mut self) { self.matrix_store = None; }
    pub fn distance_set(&mut self, dist: f32) {
        self.dist = dist.max(0.001);
    }
    pub fn distance_set_from_location(&mut self, location: Vec3) -> bool {
        let d = v3_len(v3_sub(location, self.ofs));
        if d <= 0.0 { return false; }
        self.dist = d;
        true
    }
    pub fn lock(&self) -> bool { self.persp == PerspMode::Camera }
}

#[derive(Clone, Debug, Default)]
pub struct ViewContext {
    pub scene: Option<u64>,
    pub view_layer: Option<u64>,
    pub view3d: Option<u64>,
    pub region: Option<u64>,
    pub depsgraph: Option<u64>,
    pub active_object: Option<u64>,
    pub edit_object: Option<u64>,
    pub mval: [i32; 2],
}
impl ViewContext {
    pub fn init_object(&mut self, active: Option<u64>, edit: Option<u64>) {
        self.active_object = active;
        self.edit_object = edit;
    }
    pub fn is_valid(&self) -> bool {
        self.scene.is_some() && self.view3d.is_some() && self.region.is_some()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum View3dAction {
    DrawSetupView,
    StopRenderPreview,
    ShadeUpdate,
    NeedsGpu,
    GizmoPreselectClear,
    GizmoRulerRemove { layer: u64 },
    ButtonsRegionLayout,
    XrMirrorUpdate { enable: bool },
    XrShadingUpdate,
    SceneDrawFps { x_offset: i32 },
    CameraLockUndoPush { name: String, grouped: bool },
    SelectIdValidate,
    QuadViewUpdate { do_clip: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthOverrideMode { None, All, Selected }

#[derive(Clone, Debug, Default)]
pub struct ViewDepths {
    pub width: i32,
    pub height: i32,
    pub depths: Vec<f32>,
    pub normals: Vec<Vec3>,
    pub damaged: bool,
}
impl ViewDepths {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width, height, depths: vec![1.0; n],
            normals: vec![[0.0, 0.0, 1.0]; n], damaged: false }
    }
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        Some((y * self.width + x) as usize)
    }
    pub fn read_cached(&self, x: i32, y: i32) -> Option<f32> {
        self.depths.get(self.index(x, y)?).copied()
    }
    pub fn read_cached_normal(&self, x: i32, y: i32) -> Option<Vec3> {
        self.normals.get(self.index(x, y)?).copied()
    }
    pub fn write(&mut self, x: i32, y: i32, depth: f32, normal: Vec3) {
        if let Some(i) = self.index(x, y) {
            self.depths[i] = depth;
            self.normals[i] = normal;
        }
    }
    pub fn free(&mut self) {
        self.depths.clear();
        self.normals.clear();
        self.width = 0;
        self.height = 0;
    }
    pub fn read_cached_seg(&self, start: Vec2, end: Vec2) -> Option<f32> {
        let steps = ((end[0] - start[0]).abs().max((end[1] - start[1]).abs()))
            .ceil() as i32;
        let mut best: Option<f32> = None;
        for i in 0..=steps.max(0) {
            let t = if steps == 0 { 0.0 } else { i as f32 / steps as f32 };
            let x = (start[0] + (end[0] - start[0]) * t).round() as i32;
            let y = (start[1] + (end[1] - start[1]) * t).round() as i32;
            if let Some(d) = self.read_cached(x, y) {
                best = Some(best.map(|b: f32| b.min(d)).unwrap_or(d));
            }
        }
        best
    }
}
pub fn depth_buffer_updated(depths: Option<&ViewDepths>, damaged: bool) -> bool {
    depths.map(|d| !d.damaged).unwrap_or(false) && !damaged
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorOrient { None, View, Xyz, Normal, Geom }

#[derive(Clone, Copy, Debug)]
pub struct Cursor3d {
    pub location: Vec3,
    pub rotation_euler: Vec3,
    pub rotation_quat: Quat,
    pub orient: CursorOrient,
}
impl Default for Cursor3d {
    fn default() -> Self {
        Self { location: [0.0; 3], rotation_euler: [0.0; 3],
            rotation_quat: [1.0, 0.0, 0.0, 0.0], orient: CursorOrient::None }
    }
}
impl Cursor3d {
    pub fn to_matrix(&self) -> Mat4 {
        let mut m = quat_to_mat4(self.rotation_quat);
        m[3] = [self.location[0], self.location[1], self.location[2], 1.0];
        m
    }
    pub fn from_matrix(&mut self, m: &Mat4) {
        self.location = [m[3][0], m[3][1], m[3][2]];
    }
    pub fn update(&mut self, location: Vec3, normal: Option<Vec3>) {
        self.location = location;
        if self.orient == CursorOrient::Normal {
            if let Some(n) = normal {
                let z = [0.0, 0.0, 1.0];
                let nn = v3_normalize(n);
                let axis = v3_cross(z, nn);
                let angle = v3_dot(z, nn).clamp(-1.0, 1.0).acos();
                self.rotation_quat = if v3_len(axis) < 1e-6 {
                    [1.0, 0.0, 0.0, 0.0]
                } else { quat_from_axis_angle(axis, angle) };
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapCursorMode { None, Vertex, Edge, Face, Volume }
#[derive(Clone, Debug, Default)]
pub struct SnapCursorState {
    pub active: bool,
    pub prev_point: Option<Vec3>,
    pub snap_point: Option<Vec3>,
    pub mode: Option<SnapCursorMode>,
}
impl SnapCursorState {
    pub fn default_set(&mut self) { *self = Self::default(); }
    pub fn active_set(&mut self) { self.active = true; }
    pub fn free(&mut self) { *self = Self::default(); }
    pub fn prevpoint_set(&mut self, point: Vec3) { self.prev_point = Some(point); }
    pub fn data_update(&mut self, point: Vec3, mode: SnapCursorMode) {
        self.snap_point = Some(point);
        self.mode = Some(mode);
    }
}

// ------------------------------------------------------- projection / rays
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ProjStatus { Ok = 0, ClipNear = 1, ClipFar = 2, ClipContent = 3 }
pub mod proj_test {
    pub const CLIP_NEAR: u32 = 1 << 0;
    pub const CLIP_FAR: u32 = 1 << 1;
    pub const CLIP_CONTENT: u32 = 1 << 2;
    pub const CLIP_DEFAULT: u32 = CLIP_NEAR | CLIP_FAR;
    pub const ALL: u32 = CLIP_NEAR | CLIP_FAR | CLIP_CONTENT;
    pub const CLIP_CONTENT_DEFAULT: u32 = CLIP_CONTENT;
}

/// Project a world point to region pixel coordinates (+ depth).
/// Returns the status and (x, y, depth) with depth in [0, 1] range
/// for points inside the clip range.
pub fn project_v3(rv3d: &RegionView3d, region: Rcti, world: Vec3)
                  -> (ProjStatus, Vec3) {
    let clip = mat4_mul_vec4(&rv3d.persmat, [world[0], world[1], world[2], 1.0]);
    if clip[3] <= 0.0 {
        return (ProjStatus::ClipNear, [IS_CLIPPED as f32, IS_CLIPPED as f32, 1.0]);
    }
    let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
    let x = region.xmin as f32 + (ndc[0] * 0.5 + 0.5) * region.width() as f32;
    let y = region.ymin as f32 + (ndc[1] * 0.5 + 0.5) * region.height() as f32;
    let depth = ndc[2] * 0.5 + 0.5;
    let status = if ndc[2] < -1.0 { ProjStatus::ClipNear }
        else if ndc[2] > 1.0 { ProjStatus::ClipFar }
        else { ProjStatus::Ok };
    (status, [x, y, depth])
}
pub fn project_v2(rv3d: &RegionView3d, region: Rcti, world: Vec3) -> Vec2 {
    let (_, p) = project_v3(rv3d, region, world);
    [p[0], p[1]]
}
pub fn project_float_v3_m4(persmat: &Mat4, region: Rcti, world: Vec3) -> Vec3 {
    let mut rv = RegionView3d::default();
    rv.persmat = *persmat;
    project_v3(&rv, region, world).1
}
/// Unproject region pixel + depth back to world space.
pub fn unproject_v3(rv3d: &RegionView3d, region: Rcti, co: Vec3) -> Option<Vec3> {
    if region.width() <= 0 || region.height() <= 0 { return None; }
    let ndc = [
        ((co[0] - region.xmin as f32) / region.width() as f32) * 2.0 - 1.0,
        ((co[1] - region.ymin as f32) / region.height() as f32) * 2.0 - 1.0,
        co[2] * 2.0 - 1.0,
    ];
    let world = mat4_mul_vec4(&rv3d.persinv, [ndc[0], ndc[1], ndc[2], 1.0]);
    if world[3] == 0.0 { return None; }
    Some([world[0] / world[3], world[1] / world[3], world[2] / world[3]])
}
pub fn depth_unproject_v3(rv3d: &RegionView3d, region: Rcti,
                          depths: &ViewDepths, x: i32, y: i32) -> Option<Vec3> {
    let depth = depths.read_cached(x, y)?;
    if depth >= 1.0 { return None; }
    unproject_v3(rv3d, region, [x as f32, y as f32, depth])
}

/// Ray through a window coordinate: (origin, normalized direction).
pub fn win_to_ray(rv3d: &RegionView3d, region: Rcti, mval: Vec2) -> (Vec3, Vec3) {
    let near = unproject_v3(rv3d, region, [mval[0], mval[1], 0.0])
        .unwrap_or_else(|| rv3d.eye_position());
    let far = unproject_v3(rv3d, region, [mval[0], mval[1], 1.0])
        .unwrap_or_else(|| v3_add(near, rv3d.view_direction()));
    let origin = if rv3d.persp == PerspMode::Ortho {
        near
    } else { rv3d.eye_position() };
    (origin, v3_normalize(v3_sub(far, near)))
}
pub fn win_to_origin(rv3d: &RegionView3d, region: Rcti, mval: Vec2) -> Vec3 {
    win_to_ray(rv3d, region, mval).0
}
pub fn win_to_vector(rv3d: &RegionView3d, region: Rcti, mval: Vec2) -> Vec3 {
    win_to_ray(rv3d, region, mval).1
}
pub fn global_to_vector(rv3d: &RegionView3d, coord: Vec3) -> Vec3 {
    v3_normalize(v3_sub(coord, rv3d.eye_position()))
}

/// Clip a ray to the view clip planes; returns (start, end).
pub fn win_to_segment_clipped(rv3d: &RegionView3d, region: Rcti, mval: Vec2,
                              clip_start: f32, clip_end: f32) -> (Vec3, Vec3) {
    let (origin, dir) = win_to_ray(rv3d, region, mval);
    (v3_add(origin, v3_scale(dir, clip_start.max(0.0))),
     v3_add(origin, v3_scale(dir, clip_end.max(clip_start))))
}
pub fn win_to_ray_clipped(rv3d: &RegionView3d, region: Rcti, mval: Vec2,
                          clip_start: f32, clip_end: f32) -> (Vec3, Vec3, bool) {
    let (start, end) = win_to_segment_clipped(rv3d, region, mval, clip_start, clip_end);
    (start, v3_normalize(v3_sub(end, start)), clip_end > clip_start)
}

/// 3D point at the depth of `depth_co` under the mouse.
pub fn win_to_3d(rv3d: &RegionView3d, region: Rcti, depth_co: Vec3,
                 mval: Vec2) -> Vec3 {
    let (origin, dir) = win_to_ray(rv3d, region, mval);
    // Intersect the ray with the plane through depth_co facing view.
    let normal = rv3d.view_direction();
    let denom = v3_dot(dir, normal);
    if denom.abs() < 1e-6 { return depth_co; }
    let t = v3_dot(v3_sub(depth_co, origin), normal) / denom;
    v3_add(origin, v3_scale(dir, t))
}
pub fn win_to_3d_int(rv3d: &RegionView3d, region: Rcti, depth_co: Vec3,
                      mval: [i32; 2]) -> Vec3 {
    win_to_3d(rv3d, region, depth_co, [mval[0] as f32, mval[1] as f32])
}
pub fn win_to_3d_with_shift(rv3d: &RegionView3d, region: Rcti, depth_co: Vec3,
                            mval: Vec2, shift: Vec3) -> Vec3 {
    v3_add(win_to_3d(rv3d, region, depth_co, mval), shift)
}
pub fn win_to_3d_on_plane(rv3d: &RegionView3d, region: Rcti, mval: Vec2,
                          plane_co: Vec3, plane_no: Vec3) -> Option<Vec3> {
    let (origin, dir) = win_to_ray(rv3d, region, mval);
    let denom = v3_dot(dir, plane_no);
    if denom.abs() < 1e-6 { return None; }
    let t = v3_dot(v3_sub(plane_co, origin), plane_no) / denom;
    if t < 0.0 { return None; }
    Some(v3_add(origin, v3_scale(dir, t)))
}
pub fn win_to_3d_on_plane_with_fallback(rv3d: &RegionView3d, region: Rcti,
                                        mval: Vec2, plane_co: Vec3,
                                        plane_no: Vec3, fallback: Vec3) -> Vec3 {
    win_to_3d_on_plane(rv3d, region, mval, plane_co, plane_no).unwrap_or(fallback)
}
/// Mouse delta in 3D at the depth of `depth_co`.
pub fn win_to_delta(rv3d: &RegionView3d, region: Rcti, depth_co: Vec3,
                    delta_px: Vec2) -> Vec3 {
    let center = [region.xmin as f32 + region.width() as f32 / 2.0,
        region.ymin as f32 + region.height() as f32 / 2.0];
    let a = win_to_3d(rv3d, region, depth_co, center);
    let b = win_to_3d(rv3d, region, depth_co,
        [center[0] + delta_px[0], center[1] + delta_px[1]]);
    v3_sub(b, a)
}

pub fn ob_project_mat_get(rv3d: &RegionView3d, obmat: &Mat4) -> Mat4 {
    mat4_mul(&rv3d.persmat, obmat)
}

/// World-space size of one pixel at `co`.
pub fn pixel_size(rv3d: &RegionView3d, region: Rcti, co: Vec3,
                  ui_scale: f32) -> f32 {
    let a = project_v2(rv3d, region, co);
    let right = [rv3d.viewinv[0][0], rv3d.viewinv[0][1], rv3d.viewinv[0][2]];
    let b = project_v2(rv3d, region, v3_add(co, right));
    let px = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    if px <= 0.0 { return 0.0; }
    ui_scale.max(0.001) / px
}
pub fn pixel_size_no_ui_scale(rv3d: &RegionView3d, region: Rcti, co: Vec3) -> f32 {
    pixel_size(rv3d, region, co, 1.0)
}

/// Depth factor: view-space Z scale used by transform/zoom math.
/// Returns (factor, flipped) where flipped means behind the eye.
pub fn calc_zfac_ex(rv3d: &RegionView3d, co: Vec3) -> (f32, bool) {
    let view_co = mat4_mul_point(&rv3d.viewmat, co);
    let z = -view_co[2];
    (z.abs().max(0.001), z < 0.0)
}
pub fn calc_zfac(rv3d: &RegionView3d, co: Vec3) -> f32 {
    calc_zfac_ex(rv3d, co).0
}
pub fn calc_depth_for_comparison(rv3d: &RegionView3d, co: Vec3) -> f32 {
    let view_co = mat4_mul_point(&rv3d.viewmat, co);
    -view_co[2]
}

// ---------------------------------------------------------------- clipping
pub fn clipping_test(rv3d: &RegionView3d, co: Vec3) -> bool {
    match &rv3d.clip_planes {
        None => true,
        Some(planes) => planes.iter().all(|p| {
            p[0] * co[0] + p[1] * co[1] + p[2] * co[2] + p[3] >= 0.0
        }),
    }
}
/// Clip a segment against the clip planes in place; false if outside.
pub fn clip_segment(rv3d: &RegionView3d, start: &mut Vec3, end: &mut Vec3) -> bool {
    let Some(planes) = &rv3d.clip_planes else { return true };
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    let dir = v3_sub(*end, *start);
    for p in planes {
        let d_start = p[0] * start[0] + p[1] * start[1] + p[2] * start[2] + p[3];
        let d_dir = p[0] * dir[0] + p[1] * dir[1] + p[2] * dir[2];
        if d_dir.abs() < 1e-9 {
            if d_start < 0.0 { return false; }
            continue;
        }
        let t = -d_start / d_dir;
        if d_dir > 0.0 { t0 = t0.max(t); } else { t1 = t1.min(t); }
        if t0 > t1 { return false; }
    }
    let new_start = v3_add(*start, v3_scale(dir, t0));
    let new_end = v3_add(*start, v3_scale(dir, t1));
    *start = new_start;
    *end = new_end;
    true
}
pub fn clipping_clamp_minmax(rv3d: &RegionView3d, min: &mut Vec3,
                             max: &mut Vec3) -> bool {
    if rv3d.clip_planes.is_none() { return false; }
    for i in 0..3 {
        if min[i] > max[i] { std::mem::swap(&mut min[i], &mut max[i]); }
    }
    true
}
/// Clip planes from a bound box (axis-aligned, optionally flipped).
pub fn clipping_calc_from_boundbox(bb_min: Vec3, bb_max: Vec3,
                                   is_flip: bool) -> [Vec4; 6] {
    let s = if is_flip { -1.0 } else { 1.0 };
    [
        [s, 0.0, 0.0, -s * bb_min[0]],
        [-s, 0.0, 0.0, s * bb_max[0]],
        [0.0, s, 0.0, -s * bb_min[1]],
        [0.0, -s, 0.0, s * bb_max[1]],
        [0.0, 0.0, s, -s * bb_min[2]],
        [0.0, 0.0, -s, s * bb_max[2]],
    ]
}
pub fn content_planes_from_clip_flag(has_clip: bool) -> i32 {
    if has_clip { 6 } else { 0 }
}
pub fn project_segment_to_screen(rv3d: &RegionView3d, region: Rcti,
                                 start: Vec3, end: Vec3)
                                 -> Option<(Vec2, Vec2)> {
    let (mut a, mut b) = (start, end);
    if !clip_segment(rv3d, &mut a, &mut b) { return None; }
    Some((project_v2(rv3d, region, a), project_v2(rv3d, region, b)))
}
pub fn polygon_offset(dist: f32) -> (f32, f32) {
    // (factor, units) for glPolygonOffset-style depth bias.
    (1.0, dist * 10.0)
}

// ------------------------------------------------- screen-space iteration
#[derive(Clone, Copy, Debug)]
pub struct ScreenVert {
    pub index: usize,
    pub co: Vec3,
    pub screen_co: Vec2,
    pub selected: bool,
}
/// Iterate elements projected to screen space, skipping clipped ones.
pub fn foreach_screen_vert(rv3d: &RegionView3d, region: Rcti,
                           points: &[Vec3], selected: &[bool],
                           mut f: impl FnMut(ScreenVert)) {
    for (i, &co) in points.iter().enumerate() {
        let (status, p) = project_v3(rv3d, region, co);
        if status != ProjStatus::Ok { continue; }
        f(ScreenVert { index: i, co, screen_co: [p[0], p[1]],
            selected: selected.get(i).copied().unwrap_or(false) });
    }
}
pub fn foreach_screen_edge(rv3d: &RegionView3d, region: Rcti,
                           points: &[Vec3], edges: &[(usize, usize)],
                           mut f: impl FnMut(usize, Vec2, Vec2)) {
    for (i, &(a, b)) in edges.iter().enumerate() {
        if let (Some(&pa), Some(&pb)) = (points.get(a), points.get(b)) {
            if let Some((sa, sb)) = project_segment_to_screen(rv3d, region, pa, pb) {
                f(i, sa, sb);
            }
        }
    }
}
pub fn foreach_screen_face(rv3d: &RegionView3d, region: Rcti,
                           points: &[Vec3], faces: &[Vec<usize>],
                           mut f: impl FnMut(usize, Vec2)) {
    for (i, face) in faces.iter().enumerate() {
        if face.is_empty() { continue; }
        let mut center = [0.0f32; 3];
        let mut count = 0usize;
        for &idx in face {
            if let Some(&p) = points.get(idx) {
                center = v3_add(center, p);
                count += 1;
            }
        }
        if count == 0 { continue; }
        center = v3_scale(center, 1.0 / count as f32);
        let (status, p) = project_v3(rv3d, region, center);
        if status == ProjStatus::Ok {
            f(i, [p[0], p[1]]);
        }
    }
}
pub fn edge_inside_circle(center: Vec2, radius: f32, a: Vec2, b: Vec2) -> bool {
    // Closest distance from center to segment a-b within radius.
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if len_sq <= 0.0 { 0.0 } else {
        (((center[0] - a[0]) * ab[0] + (center[1] - a[1]) * ab[1]) / len_sq)
            .clamp(0.0, 1.0)
    };
    let closest = [a[0] + ab[0] * t, a[1] + ab[1] * t];
    let dx = center[0] - closest[0];
    let dy = center[1] - closest[1];
    dx * dx + dy * dy <= radius * radius
}

// ------------------------------------------------------ camera / navigation
#[derive(Clone, Copy, Debug)]
pub struct CameraParams {
    pub location: Vec3,
    pub rotation_quat: Quat,
    pub lens_mm: f32,
    pub sensor_mm: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub shift: Vec2,
}
pub fn view3d_to_matrix(rv3d: &RegionView3d) -> Mat4 { rv3d.viewinv }
pub fn view3d_from_matrix(rv3d: &mut RegionView3d, m: &Mat4, dist: f32,
                          winmat: Mat4) {
    rv3d.ofs = [m[3][0], m[3][1], m[3][2]];
    rv3d.dist = dist.max(0.001);
    rv3d.update_viewmat(winmat);
}
pub fn view3d_from_object(rv3d: &mut RegionView3d, obmat: &Mat4,
                          dist: f32, winmat: Mat4) {
    view3d_from_matrix(rv3d, obmat, dist, winmat);
}
pub fn view3d_to_object(rv3d: &RegionView3d) -> Mat4 { rv3d.viewinv }

/// Frame selected points: set ofs/dist so all fit with margin.
pub fn camera_to_view_selected(rv3d: &mut RegionView3d, points: &[Vec3],
                               fov_rad: f32, set_clipping: bool,
                               clip: &mut (f32, f32)) -> bool {
    if points.is_empty() { return false; }
    let mut lo = points[0];
    let mut hi = points[0];
    for p in points {
        for i in 0..3 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); }
    }
    let center = v3_scale(v3_add(lo, hi), 0.5);
    let radius = (v3_len(v3_sub(hi, lo)) / 2.0).max(0.001);
    rv3d.ofs = center;
    let dist = radius_to_dist_persp(fov_rad, radius) * VIEW3D_MARGIN;
    rv3d.dist = dist.max(0.001);
    if set_clipping {
        clip.0 = (rv3d.dist - radius * 2.0).max(0.001);
        clip.1 = rv3d.dist + radius * 10.0;
    }
    true
}
pub fn radius_to_dist_persp(angle: f32, radius: f32) -> f32 {
    let half = (angle / 2.0).clamp(0.001, 1.5);
    radius / half.sin()
}
pub fn radius_to_dist_ortho(lens: f32, radius: f32) -> f32 {
    if lens <= 0.0 { radius } else { radius * 2.0 / lens }
}
pub fn radius_to_dist(rv3d: &RegionView3d, angle: f32, lens: f32,
                      radius: f32) -> f32 {
    match rv3d.persp {
        PerspMode::Ortho => radius_to_dist_ortho(lens, radius),
        _ => radius_to_dist_persp(angle, radius),
    }
}
pub fn dist_soft_min(clip_start: f32, use_persp_range: bool) -> f32 {
    if use_persp_range { clip_start.max(0.001) } else { 0.001 }
}
pub fn clip_range_get(rv3d: &RegionView3d, clip_start: f32, clip_end: f32)
                      -> (f32, f32) {
    match rv3d.persp {
        PerspMode::Ortho => (-clip_end, clip_end),
        _ => (clip_start.max(0.001), clip_end.max(clip_start + 0.001)),
    }
}
/// View plane rectangle at the view distance.
pub fn viewplane_get(rv3d: &RegionView3d, aspect: f32, lens_mm: f32,
                     sensor_mm: f32) -> [f32; 4] {
    let focal = if sensor_mm > 0.0 { lens_mm / sensor_mm } else { 1.0 };
    let half_h = rv3d.dist / (2.0 * focal.max(0.001));
    let half_w = half_h * aspect.max(0.001);
    [-half_w, half_w, -half_h, half_h]
}
pub fn calc_render_border(region: Rcti, border: [f32; 4]) -> Rcti {
    Rcti {
        xmin: region.xmin + (border[0] * region.width() as f32) as i32,
        xmax: region.xmin + (border[1] * region.width() as f32) as i32,
        ymin: region.ymin + (border[2] * region.height() as f32) as i32,
        ymax: region.ymin + (border[3] * region.height() as f32) as i32,
    }
}
pub fn offset_distance(mat: &Mat4, ofs: Vec3, fallback_dist: f32) -> f32 {
    let eye = [mat[3][0], mat[3][1], mat[3][2]];
    let d = v3_len(v3_sub(eye, ofs));
    if d <= 0.0 { fallback_dist } else { d }
}

#[derive(Clone, Debug, Default)]
pub struct ViewOpsData {
    pub active: bool,
    pub nav_type: i32,
    pub start_ofs: Vec3,
    pub start_dist: f32,
    pub start_quat: Quat,
}
impl ViewOpsData {
    pub fn navigation_begin(&mut self, rv3d: &RegionView3d, nav_type: i32) {
        self.active = true;
        self.nav_type = nav_type;
        self.start_ofs = rv3d.ofs;
        self.start_dist = rv3d.dist;
        self.start_quat = rv3d.viewquat;
    }
    pub fn navigation_free(&mut self) { *self = Self::default(); }
    pub fn navigation_cancel(&self, rv3d: &mut RegionView3d, winmat: Mat4) {
        rv3d.ofs = self.start_ofs;
        rv3d.dist = self.start_dist;
        rv3d.viewquat = self.start_quat;
        rv3d.update_viewmat(winmat);
    }
}

/// Snap selected points to a location (move ofs by the delta).
pub fn snap_selected_to_location(rv3d: &mut RegionView3d, selected_center: Vec3,
                                 location: Vec3) -> Vec3 {
    let delta = v3_sub(location, selected_center);
    rv3d.ofs = v3_add(rv3d.ofs, delta);
    delta
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisView { Front, Back, Left, Right, Top, Bottom, Camera }
pub fn quat_from_axis_view(view: AxisView) -> Option<Quat> {
    let half_pi = std::f32::consts::FRAC_PI_2;
    Some(match view {
        AxisView::Front => quat_from_axis_angle([1.0, 0.0, 0.0], half_pi),
        AxisView::Back => {
            let q1 = quat_from_axis_angle([1.0, 0.0, 0.0], half_pi);
            let q2 = quat_from_axis_angle([0.0, 0.0, 1.0], std::f32::consts::PI);
            quat_mul(q2, q1)
        }
        AxisView::Left => {
            let q1 = quat_from_axis_angle([1.0, 0.0, 0.0], half_pi);
            let q2 = quat_from_axis_angle([0.0, 0.0, 1.0], half_pi);
            quat_mul(q2, q1)
        }
        AxisView::Right => {
            let q1 = quat_from_axis_angle([1.0, 0.0, 0.0], half_pi);
            let q2 = quat_from_axis_angle([0.0, 0.0, 1.0], -half_pi);
            quat_mul(q2, q1)
        }
        AxisView::Top => [1.0, 0.0, 0.0, 0.0],
        AxisView::Bottom => quat_from_axis_angle([1.0, 0.0, 0.0],
            std::f32::consts::PI),
        AxisView::Camera => return None,
    })
}
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    quat_normalize([
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ])
}
pub fn quat_to_axis_view(q: Quat) -> Option<AxisView> {
    let q = quat_normalize(q);
    for view in [AxisView::Front, AxisView::Back, AxisView::Left,
                 AxisView::Right, AxisView::Top, AxisView::Bottom] {
        if let Some(axis_q) = quat_from_axis_view(view) {
            let dot = (q[0] * axis_q[0] + q[1] * axis_q[1]
                + q[2] * axis_q[2] + q[3] * axis_q[3]).abs();
            if dot > 0.9999 { return Some(view); }
        }
    }
    None
}
pub fn quat_to_axis_view_and_reset(q: &mut Quat) -> bool {
    match quat_to_axis_view(*q) {
        Some(view) => {
            *q = quat_from_axis_view(view).unwrap_or([1.0, 0.0, 0.0, 0.0]);
            true
        }
        None => false,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ViewFlipRoll { None = 0, Flip = 1, Roll = 2 }

// ---------------------------------------------------------- camera locking
#[derive(Clone, Debug, Default)]
pub struct CameraLock {
    pub lock_camera: bool,
    pub lock_rotation: bool,
    pub camera: Option<u64>,
    pub synced: bool,
}
impl CameraLock {
    pub fn check(&self, rv3d: &RegionView3d) -> bool {
        self.lock_camera && rv3d.persp == PerspMode::Camera
            && self.camera.is_some()
    }
    pub fn init(&mut self, camera: u64) {
        self.camera = Some(camera);
        self.synced = true;
    }
    pub fn sync(&mut self, rv3d: &RegionView3d) -> bool {
        let ok = self.check(rv3d);
        self.synced = ok;
        ok
    }
    pub fn clear(&mut self) {
        self.lock_camera = false;
        self.lock_rotation = false;
        self.synced = false;
    }
    pub fn autokey(&self, autokey_enabled: bool) -> bool {
        self.lock_camera && autokey_enabled
    }
    pub fn undo_test(&self, rv3d: &RegionView3d) -> bool { self.check(rv3d) }
    pub fn undo_push(&self, name: &str, grouped: bool) -> Option<View3dAction> {
        self.lock_camera.then(|| View3dAction::CameraLockUndoPush {
            name: name.into(), grouped })
    }
}
pub fn persp_switch_from_camera(rv3d: &mut RegionView3d, winmat: Mat4) {
    if rv3d.persp == PerspMode::Camera {
        rv3d.persp = PerspMode::Persp;
        rv3d.update_viewmat(winmat);
    }
}
pub fn persp_ensure(rv3d: &mut RegionView3d, winmat: Mat4) -> bool {
    if rv3d.persp == PerspMode::Ortho {
        rv3d.persp = PerspMode::Persp;
        rv3d.update_viewmat(winmat);
        true
    } else { false }
}
pub fn camera_view_zoom_scale(rv3d: &mut RegionView3d, scale: f32) -> bool {
    if rv3d.persp != PerspMode::Camera || scale <= 0.0 { return false; }
    rv3d.dist = (rv3d.dist / scale).max(0.001);
    true
}
pub fn camera_view_pan(rv3d: &mut RegionView3d, region: Rcti,
                       event_ofs: Vec2) -> bool {
    if rv3d.persp != PerspMode::Camera { return false; }
    let delta = win_to_delta(rv3d, region, rv3d.ofs, event_ofs);
    rv3d.ofs = v3_sub(rv3d.ofs, delta);
    true
}
pub fn offset_lock_check(lock_offset: bool, rv3d: &RegionView3d) -> bool {
    lock_offset && rv3d.persp == PerspMode::Camera
}

// ------------------------------------------------------------------- grid
pub fn scene_grid_scale(unit_scale: f32, unit_system: i32) -> (f32, &'static str) {
    // unit_system: 0 none, 1 metric, 2 imperial
    match unit_system {
        1 => (unit_scale.max(0.001), "m"),
        2 => (unit_scale.max(0.001) * 0.3048, "ft"),
        _ => (1.0, ""),
    }
}
pub fn view3d_grid_scale(unit_scale: f32, unit_system: i32,
                         grid_scale: f32) -> (f32, &'static str) {
    let (scale, unit) = scene_grid_scale(unit_scale, unit_system);
    (scale * grid_scale.max(0.001), unit)
}
/// Grid subdivision steps for a view distance (powers of ten).
pub fn grid_steps(dist: f32) -> (f32, f32) {
    let step = 10f32.powf(dist.max(0.001).log10().floor());
    (step / 10.0, step)
}
pub fn grid_view_scale(dist: f32, region_height: i32) -> f32 {
    if region_height <= 0 { return 1.0; }
    dist / region_height as f32
}

// -------------------------------------------------------------- selection
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { Pick, Box, Circle, Lasso }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectObjectFilter { All, Visible, Selected }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectShape { Rectangle, Circle, Lasso }

#[derive(Clone, Debug, Default)]
pub struct GpuSelectCache {
    pub active: bool,
    pub ids: Vec<u64>,
}
impl GpuSelectCache {
    pub fn begin(&mut self) { self.active = true; self.ids.clear(); }
    pub fn end(&mut self) { self.active = false; }
}
/// GPU select stand-in: nearest candidate id within `radius_px`.
pub fn gpu_select(candidates: &[(u64, Vec2, f32)], mval: Vec2,
                  radius_px: f32, filter: Option<&[u64]>) -> Option<u64> {
    candidates.iter()
        .filter(|(id, _, _)| filter.map(|f| f.contains(id)).unwrap_or(true))
        .filter(|(_, co, _)| {
            let dx = co[0] - mval[0];
            let dy = co[1] - mval[1];
            dx * dx + dy * dy <= radius_px * radius_px
        })
        .min_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(id, _, _)| *id)
}
pub fn select_dist_px(ui_scale: f32) -> f32 { 15.0 * ui_scale.max(0.1) }
pub fn backbuf_sample_size_clamp(dist: f32, region_size: i32) -> i32 {
    let size = (dist * 2.0).ceil() as i32;
    size.clamp(1, region_size.max(1))
}
pub fn operator_needs_gpu() -> View3dAction { View3dAction::NeedsGpu }
pub fn is_object_under_cursor(candidates: &[(u64, Vec2, f32)], mval: Vec2,
                              radius_px: f32) -> bool {
    gpu_select(candidates, mval, radius_px, None).is_some()
}

// ---------------------------------------------------------------- autodist
#[derive(Clone, Debug, Default)]
pub struct AutodistState {
    pub last_ofs: Option<Vec3>,
    pub last_event_time: f64,
}
impl AutodistState {
    pub fn last_check(&self, event_time: f64) -> bool {
        self.last_ofs.is_some() && (event_time - self.last_event_time) < 0.5
    }
    pub fn last_get(&self) -> Option<Vec3> { self.last_ofs }
    pub fn last_set(&mut self, ofs: Vec3, event_time: f64) {
        self.last_ofs = Some(ofs);
        self.last_event_time = event_time;
    }
    pub fn last_clear(&mut self) { self.last_ofs = None; }
}
/// Adjust view distance to the depth under the cursor.
pub fn autodist(rv3d: &mut RegionView3d, region: Rcti, depths: &ViewDepths,
                mval: [i32; 2]) -> bool {
    let Some(point) = depth_unproject_v3(rv3d, region, depths, mval[0], mval[1])
    else { return false };
    rv3d.ofs = point;
    rv3d.distance_set_from_location(point)
}
pub fn autodist_simple(rv3d: &mut RegionView3d, depth_point: Option<Vec3>) -> bool {
    match depth_point {
        Some(point) => {
            rv3d.ofs = point;
            true
        }
        None => false,
    }
}

// ------------------------------------------------- quad view / datamask etc
#[derive(Clone, Debug)]
pub struct QuadView {
    pub enabled: bool,
    pub regions: [RegionView3d; 4],
    pub locked: bool,
}
impl Default for QuadView {
    fn default() -> Self {
        Self { enabled: false,
            regions: [RegionView3d::default(), RegionView3d::default(),
                RegionView3d::default(), RegionView3d::default()],
            locked: true }
    }
}
impl QuadView {
    pub fn update(&mut self, do_clip: bool) -> View3dAction {
        if self.enabled {
            let views = [AxisView::Front, AxisView::Right,
                AxisView::Top, AxisView::Camera];
            for (region, view) in self.regions.iter_mut().zip(views) {
                if let Some(q) = quat_from_axis_view(view) {
                    region.viewquat = q;
                    region.persp = PerspMode::Ortho;
                }
                if do_clip && region.clip_planes.is_none() {
                    region.clip_planes = Some(clipping_calc_from_boundbox(
                        [-10.0; 3], [10.0; 3], false));
                }
            }
        }
        View3dAction::QuadViewUpdate { do_clip }
    }
}

pub mod datamask {
    pub const MESH: u32 = 1 << 0;
    pub const CURVE: u32 = 1 << 1;
    pub const SURFACE: u32 = 1 << 2;
    pub const META: u32 = 1 << 3;
    pub const FONT: u32 = 1 << 4;
    pub const ARMATURE: u32 = 1 << 5;
    pub const LATTICE: u32 = 1 << 6;
    pub const EMPTY: u32 = 1 << 7;
    pub const CAMERA: u32 = 1 << 8;
    pub const LIGHT: u32 = 1 << 9;
    pub const GPENCIL: u32 = 1 << 10;
    pub const ALL: u32 = (1 << 11) - 1;
}
pub fn view3d_datamask(object_types_present: u32) -> u32 {
    object_types_present & datamask::ALL
}

// ------------------------------------------------------------- shading etc
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadingType { Wireframe, Solid, MaterialPreview, Rendered }
#[derive(Clone, Copy, Debug)]
pub struct Shading {
    pub shading_type: ShadingType,
    pub xray_alpha_wireframe: f32,
    pub xray_alpha_solid: f32,
    pub flag_xray_wireframe: bool,
    pub flag_xray_solid: bool,
    pub show_cavity: bool,
    pub show_shadows: bool,
    pub use_scene_lights: bool,
    pub use_scene_world: bool,
}
impl Default for Shading {
    fn default() -> Self {
        Self { shading_type: ShadingType::Solid,
            xray_alpha_wireframe: 0.5, xray_alpha_solid: 0.5,
            flag_xray_wireframe: false, flag_xray_solid: false,
            show_cavity: false, show_shadows: false,
            use_scene_lights: false, use_scene_world: false }
    }
}
impl Shading {
    pub fn xray_alpha(&self) -> f32 {
        match self.shading_type {
            ShadingType::Wireframe => self.xray_alpha_wireframe,
            _ => self.xray_alpha_solid,
        }
    }
    pub fn xray_flag_enabled(&self) -> bool {
        match self.shading_type {
            ShadingType::Wireframe => self.flag_xray_wireframe,
            ShadingType::Solid => self.flag_xray_solid,
            _ => false,
        }
    }
    pub fn xray_enabled(&self) -> bool {
        self.xray_flag_enabled() && self.xray_alpha() < 1.0
    }
    pub fn xray_active(&self) -> bool { self.xray_enabled() }
    pub fn has_workbench_in_texture_color(&self) -> bool {
        self.shading_type == ShadingType::Solid
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Overlay {
    pub show_retopology: bool,
    pub retopology_offset: f32,
    pub show_wireframes: bool,
    pub show_floor: bool,
    pub show_axis_x: bool,
    pub show_axis_y: bool,
    pub show_axis_z: bool,
}
impl Overlay {
    pub fn retopology_enabled(&self) -> bool { self.show_retopology }
    pub fn retopology_offset(&self) -> f32 {
        if self.show_retopology { self.retopology_offset } else { 0.0 }
    }
}
pub fn background_color_get(world_color: Option<Vec3>, theme_color: Vec3) -> Vec3 {
    world_color.unwrap_or(theme_color)
}
pub fn text_colors_get(theme_text: Vec3, theme_text_hi: Vec3,
                       use_hi: bool) -> Vec3 {
    if use_hi { theme_text_hi } else { theme_text }
}

// ------------------------------------------------------------ local view etc
#[derive(Clone, Debug, Default)]
pub struct LocalView {
    pub active: bool,
    pub object_ids: Vec<u64>,
    pub collection_ids: Vec<u64>,
}
impl LocalView {
    pub fn exit_if_empty(&mut self) -> bool {
        if self.active && self.object_ids.is_empty() {
            self.active = false;
            true
        } else { false }
    }
    pub fn collections_set(&mut self, collections: Vec<u64>) -> bool {
        self.collection_ids = collections;
        !self.collection_ids.is_empty()
    }
    pub fn collections_reset(&mut self, reset_all: bool) {
        self.collection_ids.clear();
        if reset_all { self.object_ids.clear(); }
    }
}
#[derive(Clone, Debug, Default)]
pub struct XrMirror {
    pub enabled: bool,
    pub shading_synced: bool,
}
impl XrMirror {
    pub fn update(&mut self, enable: bool) -> View3dAction {
        self.enabled = enable;
        View3dAction::XrMirrorUpdate { enable }
    }
    pub fn shading_update(&mut self) -> View3dAction {
        self.shading_synced = self.enabled;
        View3dAction::XrShadingUpdate
    }
    pub fn is_region_active(&self) -> bool { self.enabled }
}
pub fn context_user_region(has_view3d: bool, has_region: bool) -> bool {
    has_view3d && has_region
}
pub fn operator_rv3d_user_region_poll(has_view3d: bool, has_region: bool,
                                      region_is_window: bool) -> bool {
    has_view3d && has_region && region_is_window
}
pub fn context_activate(has_context: bool) -> bool { has_context }

#[cfg(test)]
mod tests {
    use super::*;
    fn test_rv3d() -> (RegionView3d, Rcti) {
        let mut rv = RegionView3d::default();
        rv.ofs = [0.0, 0.0, 0.0];
        rv.dist = 10.0;
        rv.viewquat = quat_from_axis_view(AxisView::Front).unwrap();
        // Simple perspective window matrix.
        let win: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -1.01, -1.0], [0.0, 0.0, -0.202, 0.0]];
        rv.update_viewmat(win);
        (rv, Rcti { xmin: 0, xmax: 200, ymin: 0, ymax: 200 })
    }
    #[test]
    fn project_unproject_round_trip() {
        let (rv, region) = test_rv3d();
        assert!(rv.check_mats());
        let (status, p) = project_v3(&rv, region, [0.0, 0.0, 0.0]);
        assert_eq!(status, ProjStatus::Ok);
        assert!((p[0] - 100.0).abs() < 1.0 && (p[1] - 100.0).abs() < 1.0);
        let back = unproject_v3(&rv, region, p).unwrap();
        assert!(v3_len(v3_sub(back, [0.0, 0.0, 0.0])) < 0.01);
    }
    #[test]
    fn axis_views_and_clip() {
        for view in [AxisView::Front, AxisView::Top, AxisView::Right] {
            let q = quat_from_axis_view(view).unwrap();
            assert_eq!(quat_to_axis_view(q), Some(view));
        }
        let mut rv = RegionView3d::default();
        rv.clip_planes = Some(clipping_calc_from_boundbox(
            [-1.0; 3], [1.0; 3], false));
        assert!(clipping_test(&rv, [0.0; 3]));
        assert!(!clipping_test(&rv, [2.0, 0.0, 0.0]));
        let (mut a, mut b) = ([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
        assert!(clip_segment(&rv, &mut a, &mut b));
        assert!((a[0] + 1.0).abs() < 1e-6 && (b[0] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn frame_selected_and_grid() {
        let mut rv = RegionView3d::default();
        let mut clip = (0.1, 100.0);
        assert!(camera_to_view_selected(&mut rv,
            &[[-1.0, -1.0, 0.0], [1.0, 1.0, 0.0]], 0.9, true, &mut clip));
        assert_eq!(rv.ofs, [0.0, 0.0, 0.0]);
        assert!(rv.dist > 1.0);
        assert_eq!(grid_steps(25.0), (1.0, 10.0));
    }
}

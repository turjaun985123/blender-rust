//! View projection / unprojection helpers (`ED_view3d_project_*`, `ED_view3d_win_to_*`).
//!
//! Self-contained Rust equivalent over local stand-in types: operator
//! definition tables mirror the upstream registration, and the navigation
//! math is implemented directly. Window-manager, depsgraph and GPU
//! integration are represented by the stand-ins named in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_project.cc";
pub const ORIGINAL_LINES: u32 = 783;
pub const STATUS: &str = "written-partial: depth-buffer reads and camera-object matrices omitted (projection math over explicit matrices provided)";


/// Minimal 3-vector used in place of the upstream math library types.
pub type Vec3 = [f32; 3];
/// Minimal quaternion in `(w, x, y, z)` order.
pub type Quat = [f32; 4];

pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 {
    let l = v_len(a);
    if l > 1e-12 { v_scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn v_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { v_add(a, v_scale(v_sub(b, a), t)) }

pub fn q_norm(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-12 { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] } else { [1.0, 0.0, 0.0, 0.0] }
}
pub fn q_mul(a: Quat, b: Quat) -> Quat {
    q_norm([
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ])
}
pub fn q_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let a = v_norm(axis);
    let s = (angle * 0.5).sin();
    q_norm([ (angle * 0.5).cos(), a[0] * s, a[1] * s, a[2] * s ])
}
/// Rotate `v` by unit quaternion `q`.
pub fn q_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let t = v_scale(v_cross(u, v), 2.0);
    v_add(v_add(v, v_scale(t, q[0])), v_cross(u, t))
}
/// Spherical interpolation between unit quaternions.
pub fn q_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut bb = b;
    if dot < 0.0 { dot = -dot; bb = [-b[0], -b[1], -b[2], -b[3]]; }
    if dot > 0.9995 {
        return q_norm([
            a[0] + (bb[0] - a[0]) * t, a[1] + (bb[1] - a[1]) * t,
            a[2] + (bb[2] - a[2]) * t, a[3] + (bb[3] - a[3]) * t,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let s = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / s;
    let wb = (t * theta).sin() / s;
    [a[0] * wa + bb[0] * wb, a[1] * wa + bb[1] * wb,
     a[2] * wa + bb[2] * wb, a[3] * wa + bb[3] * wb]
}

/// Perspective mode values verified against DNA `eRegionView3D_Persp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum Persp { Ortho = 0, Persp = 1, CamOb = 2 }

/// Axis-view values verified against DNA `eRegionView3D_View`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ViewAxis {
    User = 0, Front = 1, Back = 2, Left = 3, Right = 4, Top = 5, Bottom = 6, Camera = 8,
}
impl ViewAxis {
    pub fn is_axis(self) -> bool { matches!(self, Self::Front | Self::Back | Self::Left | Self::Right | Self::Top | Self::Bottom) }
}

/// Stand-in for the region view state the navigation operators mutate.
#[derive(Clone, Copy, Debug)]
pub struct RegionView3d {
    pub ofs: Vec3,
    pub dist: f32,
    pub viewquat: Quat,
    pub persp: Persp,
    pub view: ViewAxis,
    pub camdx: f32,
    pub camdy: f32,
    pub camzoom: f32,
    pub lens: f32,
    pub clip_start: f32,
    pub clip_end: f32,
}
impl Default for RegionView3d {
    fn default() -> Self {
        Self { ofs: [0.0; 3], dist: 10.0, viewquat: [1.0, 0.0, 0.0, 0.0],
               persp: Persp::Persp, view: ViewAxis::User,
               camdx: 0.0, camdy: 0.0, camzoom: 0.0, lens: 50.0,
               clip_start: 0.1, clip_end: 1000.0 }
    }
}
impl RegionView3d {
    /// Camera location implied by offset, distance and orientation.
    pub fn eye(&self) -> Vec3 {
        v_add(self.ofs, q_rotate(self.viewquat, [0.0, 0.0, self.dist]))
    }
    pub fn forward(&self) -> Vec3 { q_rotate(self.viewquat, [0.0, 0.0, -1.0]) }
    pub fn right(&self) -> Vec3 { q_rotate(self.viewquat, [1.0, 0.0, 0.0]) }
    pub fn up(&self) -> Vec3 { q_rotate(self.viewquat, [0.0, 1.0, 0.0]) }
}

/// One enum item of an operator property (value, identifier, label).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub label: &'static str }

/// One RNA-style operator property definition.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub items: &'static [EnumItem],
    pub skip_save: bool,
    pub hidden: bool,
}
impl PropertyDef {
    pub const fn simple(identifier: &'static str, label: &'static str, kind: &'static str) -> Self {
        Self { identifier, label, kind, items: &[], skip_save: false, hidden: false }
    }
}

/// Operator registration table entry, mirroring the upstream type fields.
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [PropertyDef],
    pub modal_items: &'static [EnumItem],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal, PassThrough }

/// Row-major 4x4 matrix stand-in.
pub type Mat4 = [[f32; 4]; 4];

pub fn mat_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat_transform(m: Mat4, p: Vec3) -> [f32; 4] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
        m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3],
    ]
}

/// View matrix from the region view state (world -> view space).
pub fn view_matrix(view: &RegionView3d) -> Mat4 {
    let eye = view.eye();
    let r = view.right();
    let u = view.up();
    let f = v_scale(view.forward(), -1.0);
    [
        [r[0], r[1], r[2], -v_dot(r, eye)],
        [u[0], u[1], u[2], -v_dot(u, eye)],
        [f[0], f[1], f[2], -v_dot(f, eye)],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Perspective projection matrix for the region (OpenGL clip space).
pub fn persp_matrix(view: &RegionView3d, region_size: [f32; 2]) -> Mat4 {
    let aspect = region_size[0].max(1.0) / region_size[1].max(1.0);
    let sensor = 36.0f32;
    let f = view.lens.max(1.0) / (sensor * 0.5);
    let (near, far) = (view.clip_start.max(1e-4), view.clip_end.max(view.clip_start + 1e-3));
    let a = (far + near) / (near - far);
    let b = 2.0 * far * near / (near - far);
    [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, a, b],
        [0.0, 0.0, -1.0, 0.0],
    ]
}

/// Orthographic projection matrix; half-height derives from distance.
pub fn ortho_matrix(view: &RegionView3d, region_size: [f32; 2]) -> Mat4 {
    let aspect = region_size[0].max(1.0) / region_size[1].max(1.0);
    let half_h = view.dist.max(1e-4);
    let half_w = half_h * aspect;
    let (near, far) = (-view.clip_end, view.clip_end);
    [
        [1.0 / half_w, 0.0, 0.0, 0.0],
        [0.0, 1.0 / half_h, 0.0, 0.0],
        [0.0, 0.0, -2.0 / (far - near), -(far + near) / (far - near)],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

pub fn projection_matrix(view: &RegionView3d, region_size: [f32; 2]) -> Mat4 {
    match view.persp {
        Persp::Ortho => ortho_matrix(view, region_size),
        _ => persp_matrix(view, region_size),
    }
}

/// Project a world point to region pixel coordinates plus depth in [0,1].
/// Returns `None` when the point is behind the camera.
pub fn project_v3(view: &RegionView3d, region_size: [f32; 2], point: Vec3) -> Option<[f32; 3]> {
    let m = mat_mul(projection_matrix(view, region_size), view_matrix(view));
    let clip = mat_transform(m, point);
    if clip[3] <= 1e-9 { return None; }
    let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
    Some([
        (ndc[0] * 0.5 + 0.5) * region_size[0],
        (ndc[1] * 0.5 + 0.5) * region_size[1],
        ndc[2] * 0.5 + 0.5,
    ])
}

pub fn project_v2(view: &RegionView3d, region_size: [f32; 2], point: Vec3) -> Option<[f32; 2]> {
    project_v3(view, region_size, point).map(|p| [p[0], p[1]])
}

/// Pixel size in world units at `point` (for gizmo/handle scaling).
pub fn pixel_size(view: &RegionView3d, region_size: [f32; 2], point: Vec3) -> f32 {
    let depth = v_len(v_sub(point, view.eye())).max(1e-6);
    match view.persp {
        Persp::Ortho => 2.0 * view.dist.max(1e-4) / region_size[1].max(1.0),
        _ => {
            let fov = 2.0 * (18.0 / view.lens.max(1.0)).atan();
            2.0 * depth * (fov * 0.5).tan() / region_size[1].max(1.0)
        }
    }
}

/// Depth factor converting pixel deltas to world units at the offset.
pub fn calc_zfac(view: &RegionView3d, region_size: [f32; 2]) -> f32 {
    pixel_size(view, region_size, view.ofs)
}

/// Ray through a region pixel: origin and normalized direction.
pub fn win_to_ray(view: &RegionView3d, region_size: [f32; 2], xy: [f32; 2]) -> (Vec3, Vec3) {
    let ndc = [2.0 * xy[0] / region_size[0].max(1.0) - 1.0,
               2.0 * xy[1] / region_size[1].max(1.0) - 1.0];
    let aspect = region_size[0].max(1.0) / region_size[1].max(1.0);
    let f = view.lens.max(1.0) / 18.0;
    let dir_view = v_norm([ndc[0] * aspect / f, ndc[1] / f, -1.0]);
    let dir = q_rotate(view.viewquat, dir_view);
    (view.eye(), dir)
}

/// Point on the mouse ray at the view offset's depth plane.
pub fn win_to_3d(view: &RegionView3d, region_size: [f32; 2], xy: [f32; 2]) -> Vec3 {
    let (origin, dir) = win_to_ray(view, region_size, xy);
    let plane_n = view.forward();
    let denom = v_dot(dir, plane_n);
    if denom.abs() < 1e-9 { return view.ofs; }
    let t = v_dot(v_sub(view.ofs, origin), plane_n) / denom;
    v_add(origin, v_scale(dir, t))
}

/// Intersect the mouse ray with an arbitrary plane; `None` if parallel
/// or behind the eye. Falls back to the offset plane when requested.
pub fn win_to_3d_on_plane(view: &RegionView3d, region_size: [f32; 2], xy: [f32; 2],
                          plane_point: Vec3, plane_normal: Vec3,
                          fallback: bool) -> Option<Vec3> {
    let (origin, dir) = win_to_ray(view, region_size, xy);
    let denom = v_dot(dir, plane_normal);
    if denom.abs() < 1e-9 {
        return if fallback { Some(win_to_3d(view, region_size, xy)) } else { None };
    }
    let t = v_dot(v_sub(plane_point, origin), plane_normal) / denom;
    if t < 0.0 && !fallback { return None; }
    Some(v_add(origin, v_scale(dir, t.max(0.0))))
}

/// World-space delta for a pixel delta at the offset depth.
pub fn win_to_delta(view: &RegionView3d, region_size: [f32; 2], delta_px: [f32; 2]) -> Vec3 {
    let zfac = calc_zfac(view, region_size);
    v_add(v_scale(view.right(), delta_px[0] * zfac),
          v_scale(view.up(), delta_px[1] * zfac))
}

/// Clip a segment to the view clip planes; `None` when fully outside.
pub fn clip_segment(view: &RegionView3d, a: Vec3, b: Vec3) -> Option<(Vec3, Vec3)> {
    let eye = view.eye();
    let forward = view.forward();
    let da = v_dot(v_sub(a, eye), forward);
    let db = v_dot(v_sub(b, eye), forward);
    let (near, far) = (view.clip_start, view.clip_end);
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    // Liang-Barsky against near/far depth bounds.
    for (p, q) in [(-(db - da), da - near), (db - da, far - da)] {
        if p.abs() < 1e-12 {
            if q < 0.0 { return None; }
        } else {
            let r = q / p;
            if p < 0.0 { t0 = t0.max(r); } else { t1 = t1.min(r); }
            if t0 > t1 { return None; }
        }
    }
    Some((v_lerp(a, b, t0), v_lerp(a, b, t1)))
}

/// Unproject region pixels + depth back to world space by inverting the
/// ray/depth relation for perspective views.
pub fn unproject_v3(view: &RegionView3d, region_size: [f32; 2], xy: [f32; 2],
                    depth01: f32) -> Vec3 {
    let (origin, dir) = win_to_ray(view, region_size, xy);
    let (near, far) = (view.clip_start.max(1e-4), view.clip_end);
    let z_ndc = depth01.clamp(0.0, 1.0) * 2.0 - 1.0;
    // Invert the perspective depth mapping.
    let dist = 2.0 * near * far / (far + near - z_ndc * (far - near));
    let forward = view.forward();
    let along = dist / v_dot(dir, forward).max(1e-9);
    v_add(origin, v_scale(dir, along))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn center_projects_to_center() {
        let view = RegionView3d::default();
        let p = project_v3(&view, [400.0, 400.0], view.ofs).unwrap();
        assert!((p[0] - 200.0).abs() < 1e-3);
        assert!((p[1] - 200.0).abs() < 1e-3);
    }
    #[test]
    fn win_to_3d_round_trip() {
        let view = RegionView3d::default();
        let point = [1.0, 2.0, 0.0];
        let px = project_v2(&view, [400.0, 400.0], point).unwrap();
        let back = win_to_3d(&view, [400.0, 400.0], px);
        assert!(v_len(v_sub(back, point)) < 1e-3);
    }
    #[test]
    fn behind_camera_is_none() {
        let view = RegionView3d::default();
        assert!(project_v3(&view, [400.0, 400.0], [0.0, 0.0, 100.0]).is_none());
    }
}

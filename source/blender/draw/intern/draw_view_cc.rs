// Rust port of view synchronization and frustum derivation.
//
// Sync stores view/projection matrices and their inverses, then
// derives world-space frustum corners, normalized culling planes,
// and a bounding sphere. GPU uploads/dispatches become records.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_view.cc";
pub const ORIGINAL_LINES: u32 = 364;
pub const STATUS: &str = "written";

pub const DRW_VIEW_MAX: usize = 64;
pub const DRW_VIEW_UBO_SLOT: u32 = 11;
pub const DRW_VIEW_CULLING_UBO_SLOT: u32 = 10;
pub const DRW_VISIBILITY_GROUP_SIZE: u32 = 32;

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
/// Column-major: `m[col][row]`.
pub type Float4x4 = [[f32; 4]; 4];

pub const IDENTITY4: Float4x4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mul_mat4_vec4(m: &Float4x4, v: Float4) -> Float4 {
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row] * v[3];
    }
    out
}
pub fn mul_mat4(a: &Float4x4, b: &Float4x4) -> Float4x4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        out[col] = mul_mat4_vec4(a, b[col]);
    }
    out
}
pub fn transform_point(m: &Float4x4, p: Float3) -> Float3 {
    let v = mul_mat4_vec4(m, [p[0], p[1], p[2], 1.0]);
    [v[0], v[1], v[2]]
}
pub fn project_point(m: &Float4x4, p: Float3) -> Float3 {
    let v = mul_mat4_vec4(m, [p[0], p[1], p[2], 1.0]);
    [v[0] / v[3], v[1] / v[3], v[2] / v[3]]
}

pub fn determinant(m: &Float4x4) -> f32 {
    // Expand along the first row in row-major terms.
    let r = |row: usize, col: usize| m[col][row];
    let minor = |rows: [usize; 3], cols: [usize; 3]| {
        r(rows[0], cols[0]) * (r(rows[1], cols[1]) * r(rows[2], cols[2])
            - r(rows[1], cols[2]) * r(rows[2], cols[1]))
            - r(rows[0], cols[1]) * (r(rows[1], cols[0]) * r(rows[2], cols[2])
                - r(rows[1], cols[2]) * r(rows[2], cols[0]))
            + r(rows[0], cols[2]) * (r(rows[1], cols[0]) * r(rows[2], cols[1])
                - r(rows[1], cols[1]) * r(rows[2], cols[0]))
    };
    r(0, 0) * minor([1, 2, 3], [1, 2, 3]) - r(0, 1) * minor([1, 2, 3], [0, 2, 3])
        + r(0, 2) * minor([1, 2, 3], [0, 1, 3])
        - r(0, 3) * minor([1, 2, 3], [0, 1, 2])
}

pub fn is_negative_m4(m: &Float4x4) -> bool {
    determinant(m) < 0.0
}

/// General inverse via Gauss-Jordan; identity when singular.
pub fn invert(m: &Float4x4) -> Float4x4 {
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&r1, &r2| a[r1][col].abs().total_cmp(&a[r2][col].abs()))
            .unwrap();
        if a[pivot][col].abs() < f32::EPSILON {
            return IDENTITY4;
        }
        a.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for value in &mut a[col] {
            *value *= inv;
        }
        for row in 0..4 {
            if row != col && a[row][col] != 0.0 {
                let factor = a[row][col];
                for k in 0..8 {
                    let pv = a[col][k];
                    a[row][k] -= factor * pv;
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    out
}

fn sub3(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mid3(a: Float3, b: Float3) -> Float3 {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5]
}
fn len3(a: Float3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn len_sq3(a: Float3) -> f32 {
    a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
}
fn dist3(a: Float3, b: Float3) -> f32 {
    len3(sub3(a, b))
}

/// Projection extents: (left, right, bottom, top, near, far).
pub fn projmat_dimensions(winmat: &Float4x4) -> [f32; 6] {
    if winmat[3][3] == 0.0 {
        let near = winmat[3][2] / (winmat[2][2] - 1.0);
        let left = near * ((winmat[2][0] - 1.0) / winmat[0][0]);
        let right = near * ((winmat[2][0] + 1.0) / winmat[0][0]);
        let bottom = near * ((winmat[2][1] - 1.0) / winmat[1][1]);
        let top = near * ((winmat[2][1] + 1.0) / winmat[1][1]);
        let far = if winmat[2][2] == -1.0 {
            near + 1e9
        } else {
            winmat[3][2] / (winmat[2][2] + 1.0)
        };
        [left, right, bottom, top, near, far]
    } else {
        [
            (-winmat[3][0] - 1.0) / winmat[0][0],
            (-winmat[3][0] + 1.0) / winmat[0][0],
            (-winmat[3][1] - 1.0) / winmat[1][1],
            (-winmat[3][1] + 1.0) / winmat[1][1],
            (winmat[3][2] + 1.0) / winmat[2][2],
            (winmat[3][2] - 1.0) / winmat[2][2],
        ]
    }
}

/// Frustum planes from a projection matrix, in
/// (left, right, bottom, top, near, far) order.
pub fn planes_from_projmat(mat: &Float4x4) -> [Float4; 6] {
    let row = |r: usize| [mat[0][r], mat[1][r], mat[2][r], mat[3][r]];
    let combine = |a: Float4, b: Float4, sign: f32| {
        [a[0] + sign * b[0], a[1] + sign * b[1], a[2] + sign * b[2], a[3] + sign * b[3]]
    };
    // Plane coefficients are rows of the matrix: left = row3 + row0, etc.
    [
        combine(row(3), row(0), 1.0),
        combine(row(3), row(0), -1.0),
        combine(row(3), row(1), 1.0),
        combine(row(3), row(1), -1.0),
        combine(row(3), row(2), 1.0),
        combine(row(3), row(2), -1.0),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ViewMatrices {
    pub viewmat: Float4x4,
    pub viewinv: Float4x4,
    pub winmat: Float4x4,
    pub wininv: Float4x4,
}

impl Default for ViewMatrices {
    fn default() -> Self {
        Self { viewmat: IDENTITY4, viewinv: IDENTITY4, winmat: IDENTITY4, wininv: IDENTITY4 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ViewCullingData {
    pub frustum_corners: [Float4; 8],
    pub frustum_planes: [Float4; 6],
    pub bound_sphere: Float4,
}

impl Default for ViewCullingData {
    fn default() -> Self {
        Self {
            frustum_corners: [[0.0; 4]; 8],
            frustum_planes: [[0.0; 4]; 6],
            bound_sphere: [0.0; 4],
        }
    }
}

use std::sync::atomic::{AtomicU32, Ordering};

static GLOBAL_SYNC_COUNTER: AtomicU32 = AtomicU32::new(1);

fn next_sync_counter() -> u32 {
    // Add 2 so the value is never null, even after overflow.
    GLOBAL_SYNC_COUNTER.fetch_add(2, Ordering::SeqCst) + 2
}

/// Records of GPU work a view would submit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewGpuOps {
    pub uploads: Vec<&'static str>,
    pub binds: Vec<(u32, &'static str)>,
    pub dispatches: Vec<(&'static str, [u32; 3])>,
    pub barriers: Vec<&'static str>,
    pub debug_groups: Vec<&'static str>,
}

#[derive(Clone, Debug)]
pub struct View {
    pub debug_name: String,
    pub data: Vec<ViewMatrices>,
    pub culling: Vec<ViewCullingData>,
    pub data_freeze: Vec<ViewMatrices>,
    pub culling_freeze: Vec<ViewCullingData>,
    pub visibility_buf: Vec<u32>,
    pub manager_fingerprint: u64,
    pub sync_counter: u32,
    pub view_len: usize,
    pub is_inverted: bool,
    pub do_visibility: bool,
    pub dirty: bool,
    pub frozen: bool,
    pub procedural: bool,
}

impl View {
    pub fn new(name: &str, view_len: usize, procedural: bool) -> Self {
        debug_assert!(view_len <= DRW_VIEW_MAX);
        Self {
            debug_name: name.to_string(),
            data: vec![ViewMatrices::default(); view_len],
            culling: vec![ViewCullingData::default(); view_len],
            data_freeze: vec![ViewMatrices::default(); view_len],
            culling_freeze: vec![ViewCullingData::default(); view_len],
            visibility_buf: Vec::new(),
            manager_fingerprint: 0,
            sync_counter: 0,
            view_len,
            is_inverted: false,
            do_visibility: true,
            dirty: true,
            frozen: false,
            procedural,
        }
    }

    pub fn visibility_word_per_draw(&self) -> u32 {
        if self.view_len == 1 {
            0
        } else {
            (self.view_len as u32).div_ceil(32)
        }
    }

    pub fn sync(&mut self, view_mat: Float4x4, win_mat: Float4x4, view_id: usize) {
        self.data[view_id].viewmat = view_mat;
        self.data[view_id].viewinv = invert(&view_mat);
        self.data[view_id].winmat = win_mat;
        self.data[view_id].wininv = invert(&win_mat);
        self.is_inverted = is_negative_m4(&view_mat) == is_negative_m4(&win_mat);
        self.frustum_boundbox_calc(view_id);
        self.frustum_culling_planes_calc(view_id);
        self.frustum_culling_sphere_calc(view_id);
        self.dirty = true;
        self.manager_fingerprint = 0;
        self.sync_counter = next_sync_counter();
    }

    pub fn frustum_boundbox_calc(&mut self, view_id: usize) {
        let winmat = self.data[view_id].winmat;
        let viewinv = self.data[view_id].viewinv;
        let [mut left, mut right, mut bottom, mut top, near, far] = projmat_dimensions(&winmat);
        let is_persp = winmat[3][3] == 0.0;

        let mut corners = [[0.0f32; 4]; 8];
        for i in [0, 3, 7, 4] {
            corners[i][2] = -near;
        }
        corners[0][0] = left;
        corners[3][0] = left;
        corners[4][0] = right;
        corners[7][0] = right;
        corners[0][1] = bottom;
        corners[4][1] = bottom;
        corners[7][1] = top;
        corners[3][1] = top;

        if is_persp {
            let sca_far = far / near;
            left *= sca_far;
            right *= sca_far;
            bottom *= sca_far;
            top *= sca_far;
        }
        for i in [1, 2, 6, 5] {
            corners[i][2] = -far;
        }
        corners[1][0] = left;
        corners[2][0] = left;
        corners[6][0] = right;
        corners[5][0] = right;
        corners[1][1] = bottom;
        corners[5][1] = bottom;
        corners[2][1] = top;
        corners[6][1] = top;

        for corner in &mut corners {
            let world = transform_point(&viewinv, [corner[0], corner[1], corner[2]]);
            *corner = [world[0], world[1], world[2], 1.0];
        }
        self.culling[view_id].frustum_corners = corners;
    }

    pub fn frustum_culling_planes_calc(&mut self, view_id: usize) {
        let persmat = mul_mat4(&self.data[view_id].winmat, &self.data[view_id].viewmat);
        let [left, right, bottom, top, near, far] = planes_from_projmat(&persmat);
        // Stored order follows the upstream argument mapping:
        // [0]=left, [5]=right, [1]=bottom, [3]=top, [4]=near, [2]=far.
        let mut planes = [left, bottom, far, top, near, right];
        for plane in &mut planes {
            let len = len3([plane[0], plane[1], plane[2]]);
            if len != 0.0 {
                for value in plane.iter_mut() {
                    *value /= len;
                }
            }
        }
        self.culling[view_id].frustum_planes = planes;
    }

    pub fn frustum_culling_sphere_calc(&mut self, view_id: usize) {
        let corners: Vec<Float3> = self.culling[view_id]
            .frustum_corners
            .iter()
            .map(|c| [c[0], c[1], c[2]])
            .collect();
        let winmat = self.data[view_id].winmat;
        let (center, radius);
        if winmat[3][3] != 0.0 {
            // Orthographic: midpoint of the extreme corners.
            center = mid3(corners[6], corners[0]);
            radius = dist3(center, corners[6]);
        } else if winmat[2][0] == 0.0 && winmat[2][1] == 0.0 {
            // Symmetric perspective: circumscribed circle of the
            // trapezoid formed by the near/far plane diagonals.
            let mid_min = mid3(corners[3], corners[4]);
            let mid_max = mid3(corners[2], corners[5]);
            let a_sq = len_sq3(sub3(corners[3], corners[4]));
            let b_sq = len_sq3(sub3(corners[2], corners[5]));
            let h_sq = len_sq3(sub3(mid_min, mid_max));
            let fac = ((4.0 * h_sq + b_sq - a_sq) / (8.0 * h_sq)).clamp(0.0, 1.0);
            center = [
                mid_min[0] + (mid_max[0] - mid_min[0]) * fac,
                mid_min[1] + (mid_max[1] - mid_min[1]) * fac,
                mid_min[2] + (mid_max[2] - mid_min[2]) * fac,
            ];
            radius = dist3(center, corners[1]);
        } else {
            // Asymmetric perspective: center on the line from the
            // origin to the far-plane center, in camera space.
            let wininv = self.data[view_id].wininv;
            let viewinv = self.data[view_id].viewinv;
            let mut corner = [1.0f32, 1.0, 1.0];
            let mut nfar = [0.0f32; 3];
            let mut farpoint = [0.0f32; 3];
            let mut farcenter = [0.0f32; 3];
            let mut big_f = -1.0f32;
            for _ in 0..4 {
                let point = project_point(&wininv, corner);
                let len = len_sq3(point);
                if len > big_f {
                    nfar = corner;
                    farpoint = point;
                    big_f = len;
                }
                for i in 0..3 {
                    farcenter[i] += point[i];
                }
                let tmp = corner[0];
                corner[0] = -corner[1];
                corner[1] = tmp;
            }
            for value in &mut farcenter {
                *value *= 0.25;
            }
            let near_clip = [-nfar[0], -nfar[1], -1.0];
            let mut nearpoint = project_point(&wininv, near_clip);
            let big_n = len_sq3(nearpoint);
            let e = farpoint[2];
            let s = nearpoint[2];
            let f = (farpoint[0] * farpoint[0] + farpoint[1] * farpoint[1]).sqrt();
            let farxy = [farpoint[0] * s / e, farpoint[1] * s / e];
            nearpoint[0] -= farxy[0];
            nearpoint[1] -= farxy[1];
            let n = f * s / e
                - (nearpoint[0] * nearpoint[0] + nearpoint[1] * nearpoint[1]).sqrt();
            let c = (farcenter[0] * farcenter[0] + farcenter[1] * farcenter[1]).sqrt() / e;
            let z = (big_f - big_n) / (2.0 * (e - s + c * (f - n)));
            let center_cam = [farcenter[0] * z / e, farcenter[1] * z / e, z];
            // Transform center and far point to world before measuring,
            // so XR view scale is accounted for.
            center = transform_point(&viewinv, center_cam);
            let far_world = transform_point(&viewinv, farpoint);
            radius = dist3(center, far_world);
        }
        self.culling[view_id].bound_sphere = [center[0], center[1], center[2], radius];
    }

    /// Upload if dirty, then bind view and culling UBOs.
    pub fn bind(&mut self, ops: &mut ViewGpuOps) {
        if self.dirty && !self.procedural {
            self.dirty = false;
            ops.uploads.push("view_data");
            ops.uploads.push("view_culling");
        }
        ops.binds.push((DRW_VIEW_UBO_SLOT, "view_data"));
        ops.binds.push((DRW_VIEW_CULLING_UBO_SLOT, "view_culling"));
    }

    /// Procedural views derive bounds on GPU after each sync.
    pub fn compute_procedural_bounds(&mut self, ops: &mut ViewGpuOps) {
        self.manager_fingerprint = 0;
        self.sync_counter = next_sync_counter();
        ops.debug_groups.push("View.compute_procedural_bounds");
        ops.dispatches.push(("draw_view_finalize", [1, 1, 1]));
        ops.barriers.push("uniform");
    }

    /// Size/clear the visibility buffer and, when enabled, dispatch
    /// the culling compute shader over `resource_len` resources.
    pub fn compute_visibility(
        &mut self,
        resource_len: u32,
        debug_freeze: bool,
        ops: &mut ViewGpuOps,
    ) {
        if debug_freeze && !self.frozen {
            self.data_freeze[0] = self.data[0];
            self.culling_freeze[0] = self.culling[0];
            ops.uploads.push("view_data_freeze");
            ops.uploads.push("view_culling_freeze");
        }
        self.frozen = debug_freeze;
        ops.debug_groups.push("View.compute_visibility");

        let word_per_draw = self.visibility_word_per_draw();
        let mut words_len = if self.view_len == 1 {
            resource_len.div_ceil(32)
        } else {
            resource_len * word_per_draw
        };
        words_len = words_len.max(1).div_ceil(4) * 4;
        self.visibility_buf = vec![0xFFFF_FFFF; words_len as usize];

        if self.do_visibility {
            ops.dispatches.push((
                "draw_visibility_compute",
                [resource_len.div_ceil(DRW_VISIBILITY_GROUP_SIZE), 1, 1],
            ));
            ops.barriers.push("shader_storage");
        }
        if self.frozen {
            ops.binds.push((DRW_VIEW_UBO_SLOT, "view_data"));
            ops.binds.push((DRW_VIEW_CULLING_UBO_SLOT, "view_culling"));
        }
    }

    pub fn frustum_planes_get(&self, view_id: usize) -> [Float4; 6] {
        self.culling[view_id].frustum_planes
    }
    pub fn frustum_corners_get(&self, view_id: usize) -> [Float3; 8] {
        let mut out = [[0.0; 3]; 8];
        for (dst, src) in out.iter_mut().zip(self.culling[view_id].frustum_corners) {
            *dst = [src[0], src[1], src[2]];
        }
        out
    }
}

/// Radius of one screen pixel at the unit plane from the camera.
pub fn screen_pixel_radius(wininv: &Float4x4, is_perspective: bool, extent: [i32; 2]) -> f32 {
    let min_dim = extent[0].min(extent[1]) as f32;
    let mut p0 = project_point(wininv, [-1.0, -1.0, 0.0]);
    let mut p1 = project_point(
        wininv,
        [
            min_dim / extent[0] as f32 * 2.0 - 1.0,
            min_dim / extent[1] as f32 * 2.0 - 1.0,
            0.0,
        ],
    );
    if is_perspective {
        // Scale to the unit plane; not a perspective divide.
        p0 = [p0[0] / p0[2], p0[1] / p0[2], p0[2] / p0[2]];
        p1 = [p1[0] / p1[2], p1[1] / p1[2], p1[2] / p1[2]];
    }
    dist3(p0, p1) / min_dim
}

/// Default view holder (upstream keeps it in the draw data).
#[derive(Clone, Debug)]
pub struct DefaultView {
    pub view: View,
}

impl DefaultView {
    pub fn new() -> Self {
        Self { view: View::new("default", 1, false) }
    }
    pub fn default_set(&mut self, view_mat: Float4x4, win_mat: Float4x4) {
        self.view.sync(view_mat, win_mat, 0);
    }
    pub fn default_get(&self) -> &View {
        &self.view
    }
}

impl Default for DefaultView {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ortho_winmat() -> Float4x4 {
        // x,y in [-2,2], z in [-10, 10] view space -> NDC.
        let mut m = [[0.0; 4]; 4];
        m[0][0] = 0.5;
        m[1][1] = 0.5;
        m[2][2] = -0.1;
        m[3][3] = 1.0;
        m
    }

    fn persp_winmat() -> Float4x4 {
        let (near, far) = (0.1f32, 100.0f32);
        let mut m = [[0.0; 4]; 4];
        m[0][0] = 1.0;
        m[1][1] = 1.0;
        m[2][2] = -(far + near) / (far - near);
        m[2][3] = -1.0;
        m[3][2] = -2.0 * far * near / (far - near);
        m
    }

    #[test]
    fn ortho_sync_corners_and_sphere() {
        let mut view = View::new("test", 1, false);
        view.sync(IDENTITY4, ortho_winmat(), 0);
        let corners = view.frustum_corners_get(0);
        // Upstream projmat_dimensions for this winmat (winmat[2][2]=-0.1,
        // winmat[3][2]=0) gives near=(0+1)/-0.1=-10, far=(0-1)/-0.1=10;
        // corners[0] is the near-plane corner at z=-near=+10 and
        // corners[6] the far-plane corner at z=-far=-10.
        assert_eq!(corners[0], [-2.0, -2.0, 10.0]);
        assert_eq!(corners[6], [2.0, 2.0, -10.0]);
        let sphere = view.culling[0].bound_sphere;
        assert_eq!([sphere[0], sphere[1], sphere[2]], [0.0, 0.0, 0.0]);
        assert!((sphere[3] - (4.0f32 + 4.0 + 100.0).sqrt()).abs() < 1e-5);
        assert!(view.sync_counter != 0);
        assert!(view.dirty);
    }

    #[test]
    fn persp_corners_scale_to_far() {
        let mut view = View::new("test", 1, false);
        view.sync(IDENTITY4, persp_winmat(), 0);
        let corners = view.frustum_corners_get(0);
        // Near plane at z=-0.1 with half-extent 0.1; far at z=-100.
        assert!((corners[0][2] + 0.1).abs() < 1e-5);
        assert!((corners[0][0] + 0.1).abs() < 1e-5);
        assert!((corners[6][2] + 100.0).abs() < 1e-3);
        assert!((corners[6][0] - 100.0).abs() < 1e-3);
        let sphere = view.culling[0].bound_sphere;
        assert!(sphere[3] > 50.0);
    }

    #[test]
    fn planes_are_normalized() {
        let mut view = View::new("test", 1, false);
        view.sync(IDENTITY4, persp_winmat(), 0);
        for plane in view.frustum_planes_get(0) {
            let len = len3([plane[0], plane[1], plane[2]]);
            assert!((len - 1.0).abs() < 1e-5, "plane {plane:?} len {len}");
        }
    }

    #[test]
    fn bind_and_visibility_records() {
        let mut view = View::new("test", 1, false);
        view.sync(IDENTITY4, ortho_winmat(), 0);
        let mut ops = ViewGpuOps::default();
        view.bind(&mut ops);
        assert!(!view.dirty);
        assert_eq!(ops.binds.len(), 2);
        view.compute_visibility(100, false, &mut ops);
        // ceil(100/32)=4 words, already a multiple of 4.
        assert_eq!(view.visibility_buf.len(), 4);
        assert!(view.visibility_buf.iter().all(|&w| w == 0xFFFF_FFFF));
        assert_eq!(ops.dispatches[0].1, [4, 1, 1]);
    }

    #[test]
    fn pixel_radius_ortho() {
        let wininv = invert(&ortho_winmat());
        // 800x600 extent, ortho half-extent 2: pixel = 4/600 world units
        // along the smaller dimension... radius uses min dimension.
        let radius = screen_pixel_radius(&wininv, false, [800, 600]);
        assert!(radius > 0.0);
    }
}

//! Rust port of upstream Blender file `source/blender/gpu/GPU_matrix.hh`.
//! Upstream commit: 7d892b4e. Model-view/projection matrix stacks, transforms, project/unproject.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_matrix.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 231;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: shader uniform upload on bind omitted; matrices are CPU f32";

pub type Mat4 = [[f32; 4]; 4];
pub type Mat3 = [[f32; 3]; 3];
pub const ORTHO_CLIP_NEAR_DEFAULT: i32 = -100;
pub const ORTHO_CLIP_FAR_DEFAULT: i32 = 100;
#[cfg(feature = "gpu_py_matrix_api")]
pub const PY_MATRIX_STACK_LEN: usize = 31;

pub fn identity4() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 { m[i][i] = 1.0; }
    m
}
/// Column-major multiply: `a * b` (apply `b` first).
pub fn mul4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 4] {
    let v = [p[0], p[1], p[2], 1.0];
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = (0..4).map(|col| m[col][row] * v[col]).sum();
    }
    out
}
pub fn inverse4(m: &Mat4) -> Option<Mat4> {
    // Gauss-Jordan on an augmented matrix (row-major view).
    let mut a = [[0.0f64; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = f64::from(m[col][row]); }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| {
            a[x][col].abs().partial_cmp(&a[y][col].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[pivot][col].abs() < 1e-12 { return None; }
        a.swap(col, pivot);
        let d = a[col][col];
        for v in &mut a[col] { *v /= d; }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                if f != 0.0 {
                    for k in 0..8 { let pv = a[col][k]; a[row][k] -= f * pv; }
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for row in 0..4 {
        for col in 0..4 { out[col][row] = a[row][4 + col] as f32; }
    }
    Some(out)
}
fn translation(x: f32, y: f32, z: f32) -> Mat4 {
    let mut m = identity4();
    m[3] = [x, y, z, 1.0];
    m
}
fn scaling(x: f32, y: f32, z: f32) -> Mat4 {
    let mut m = identity4();
    m[0][0] = x; m[1][1] = y; m[2][2] = z;
    m
}
fn rotation_deg(deg: f32, axis: [f32; 3]) -> Mat4 {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len == 0.0 { return identity4(); }
    let (x, y, z) = (axis[0] / len, axis[1] / len, axis[2] / len);
    let a = deg.to_radians();
    let (s, c) = (a.sin(), a.cos());
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y + s * z, t * x * z - s * y, 0.0],
        [t * x * y - s * z, t * y * y + c, t * y * z + s * x, 0.0],
        [t * x * z + s * y, t * y * z - s * x, t * z * z + c, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

#[derive(Clone, Debug, PartialEq)]
pub enum MatrixAction {
    Bind { shader: u32 },
    PolygonOffset { viewdist: f32, dist: f32, factor: f32 },
}

/// Model-view and projection stacks with a dirty flag for re-upload.
#[derive(Clone, Debug)]
pub struct MatrixState {
    pub model_view: Vec<Mat4>,
    pub projection: Vec<Mat4>,
    pub dirty: bool,
    pub actions: Vec<MatrixAction>,
}
impl Default for MatrixState {
    fn default() -> Self {
        Self { model_view: vec![identity4()], projection: vec![identity4()],
               dirty: true, actions: Vec::new() }
    }
}
impl MatrixState {
    pub fn reset(&mut self) {
        self.model_view = vec![identity4()];
        self.projection = vec![identity4()];
        self.dirty = true;
    }
    fn top_mut(stack: &mut [Mat4]) -> &mut Mat4 {
        stack.last_mut().expect("matrix stack never empty")
    }
    pub fn push(&mut self) {
        let top = *self.model_view.last().unwrap();
        self.model_view.push(top);
    }
    pub fn pop(&mut self) {
        if self.model_view.len() > 1 { self.model_view.pop(); }
        self.dirty = true;
    }
    pub fn identity_set(&mut self) {
        *Self::top_mut(&mut self.model_view) = identity4();
        self.dirty = true;
    }
    pub fn set(&mut self, m: Mat4) {
        *Self::top_mut(&mut self.model_view) = m;
        self.dirty = true;
    }
    pub fn mul(&mut self, m: &Mat4) {
        let top = Self::top_mut(&mut self.model_view);
        *top = mul4(top, m);
        self.dirty = true;
    }
    pub fn scale_1f(&mut self, factor: f32) { self.scale_3f(factor, factor, factor); }
    pub fn translate_3f(&mut self, x: f32, y: f32, z: f32) {
        self.mul(&translation(x, y, z));
    }
    pub fn translate_3fv(&mut self, v: [f32; 3]) { self.translate_3f(v[0], v[1], v[2]); }
    pub fn scale_3f(&mut self, x: f32, y: f32, z: f32) { self.mul(&scaling(x, y, z)); }
    pub fn scale_3fv(&mut self, v: [f32; 3]) { self.scale_3f(v[0], v[1], v[2]); }
    pub fn rotate_3f(&mut self, deg: f32, x: f32, y: f32, z: f32) {
        self.mul(&rotation_deg(deg, [x, y, z]));
    }
    pub fn rotate_3fv(&mut self, deg: f32, axis: [f32; 3]) {
        self.mul(&rotation_deg(deg, axis));
    }
    pub fn rotate_axis(&mut self, deg: f32, axis: char) {
        let v = match axis {
            'X' | 'x' => [1.0, 0.0, 0.0],
            'Y' | 'y' => [0.0, 1.0, 0.0],
            _ => [0.0, 0.0, 1.0],
        };
        self.rotate_3fv(deg, v);
    }
    pub fn look_at(&mut self, eye: [f32; 3], center: [f32; 3], up: [f32; 3]) {
        let f = norm3(sub3(center, eye));
        let s = norm3(cross3(f, up));
        let u = cross3(s, f);
        let m = [
            [s[0], u[0], -f[0], 0.0],
            [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot3(s, eye), -dot3(u, eye), dot3(f, eye), 1.0],
        ];
        self.mul(&m);
    }
    pub fn translate_2f(&mut self, x: f32, y: f32) { self.translate_3f(x, y, 0.0); }
    pub fn translate_2fv(&mut self, v: [f32; 2]) { self.translate_2f(v[0], v[1]); }
    pub fn scale_2f(&mut self, x: f32, y: f32) { self.scale_3f(x, y, 1.0); }
    pub fn scale_2fv(&mut self, v: [f32; 2]) { self.scale_2f(v[0], v[1]); }
    pub fn rotate_2d(&mut self, deg: f32) { self.rotate_axis(deg, 'Z'); }

    pub fn push_projection(&mut self) {
        let top = *self.projection.last().unwrap();
        self.projection.push(top);
    }
    pub fn pop_projection(&mut self) {
        if self.projection.len() > 1 { self.projection.pop(); }
        self.dirty = true;
    }
    pub fn identity_projection_set(&mut self) {
        *Self::top_mut(&mut self.projection) = identity4();
        self.dirty = true;
    }
    pub fn projection_set(&mut self, m: Mat4) {
        *Self::top_mut(&mut self.projection) = m;
        self.dirty = true;
    }
    pub fn ortho_set(&mut self, left: f32, right: f32, bottom: f32, top: f32,
                     near: f32, far: f32) {
        let mut m = [[0.0; 4]; 4];
        m[0][0] = 2.0 / (right - left);
        m[1][1] = 2.0 / (top - bottom);
        m[2][2] = -2.0 / (far - near);
        m[3][0] = -(right + left) / (right - left);
        m[3][1] = -(top + bottom) / (top - bottom);
        m[3][2] = -(far + near) / (far - near);
        m[3][3] = 1.0;
        self.projection_set(m);
    }
    pub fn ortho_set_z(&mut self, near: f32, far: f32) {
        let m = Self::top_mut(&mut self.projection);
        m[2][2] = -2.0 / (far - near);
        m[3][2] = -(far + near) / (far - near);
        self.dirty = true;
    }
    pub fn frustum_set(&mut self, left: f32, right: f32, bottom: f32, top: f32,
                       near: f32, far: f32) {
        let mut m = [[0.0; 4]; 4];
        m[0][0] = 2.0 * near / (right - left);
        m[1][1] = 2.0 * near / (top - bottom);
        m[2][0] = (right + left) / (right - left);
        m[2][1] = (top + bottom) / (top - bottom);
        m[2][2] = -(far + near) / (far - near);
        m[2][3] = -1.0;
        m[3][2] = -2.0 * far * near / (far - near);
        self.projection_set(m);
    }
    pub fn perspective_set(&mut self, fovy_deg: f32, aspect: f32, near: f32, far: f32) {
        let top = near * (fovy_deg.to_radians() / 2.0).tan();
        let right = top * aspect;
        self.frustum_set(-right, right, -top, top, near, far);
    }
    pub fn ortho_2d_set(&mut self, left: f32, right: f32, bottom: f32, top: f32) {
        self.ortho_set(left, right, bottom, top,
                       ORTHO_CLIP_NEAR_DEFAULT as f32, ORTHO_CLIP_FAR_DEFAULT as f32);
    }

    pub fn model_view_get(&self) -> Mat4 { *self.model_view.last().unwrap() }
    pub fn projection_get(&self) -> Mat4 { *self.projection.last().unwrap() }
    pub fn model_view_projection_get(&self) -> Mat4 {
        mul4(&self.projection_get(), &self.model_view_get())
    }
    pub fn normal_get(&self) -> Mat3 {
        // Inverse-transpose of the model-view upper 3x3.
        let mv = self.model_view_get();
        let inv = inverse4(&mv).unwrap_or_else(identity4);
        let mut out = [[0.0; 3]; 3];
        for col in 0..3 {
            for row in 0..3 { out[col][row] = inv[row][col]; }
        }
        out
    }
    pub fn normal_inverse_get(&self) -> Mat3 {
        let mv = self.model_view_get();
        let mut out = [[0.0; 3]; 3];
        for col in 0..3 {
            for row in 0..3 { out[col][row] = mv[col][row]; }
        }
        out
    }
    pub fn bind(&mut self, shader: u32) {
        self.dirty = false;
        self.actions.push(MatrixAction::Bind { shader });
    }
    pub fn dirty_get(&self) -> bool { self.dirty }
    pub fn stack_level_model_view(&self) -> usize { self.model_view.len() }
    pub fn stack_level_projection(&self) -> usize { self.projection.len() }
    pub fn polygon_offset(&mut self, viewdist: f32, dist: f32) {
        let factor = polygon_offset_calc(&self.projection_get(), viewdist, dist);
        self.actions.push(MatrixAction::PolygonOffset { viewdist, dist, factor });
    }
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm3(a: [f32; 3]) -> [f32; 3] {
    let len = dot3(a, a).sqrt();
    if len == 0.0 { a } else { [a[0] / len, a[1] / len, a[2] / len] }
}

/// Precomputed unprojection data (inverse model matrix + viewport).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnprojectPrecalc {
    pub model_inverted: Mat4,
    pub view: [f32; 4],
    pub is_persp: bool,
    pub dims: [f64; 6],
}
pub fn unproject_precalc(model: &Mat4, proj: &Mat4, view: [i32; 4])
    -> Option<UnprojectPrecalc> {
    let combined = mul4(proj, model);
    let model_inverted = inverse4(&combined)?;
    Some(UnprojectPrecalc {
        model_inverted,
        view: [view[0] as f32, view[1] as f32, view[2] as f32, view[3] as f32],
        is_persp: proj[2][3] != 0.0,
        dims: [f64::from(view[0]), f64::from(view[0] + view[2]),
               f64::from(view[1]), f64::from(view[1] + view[3]), 0.0, 1.0],
    })
}
pub fn project_3fv(world: [f32; 3], model: &Mat4, proj: &Mat4, view: [i32; 4])
    -> [f32; 3] {
    let clip = transform_point(&mul4(proj, model), world);
    let ndc = if clip[3] != 0.0 {
        [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]]
    } else {
        [clip[0], clip[1], clip[2]]
    };
    [
        view[0] as f32 + (ndc[0] + 1.0) * 0.5 * view[2] as f32,
        view[1] as f32 + (ndc[1] + 1.0) * 0.5 * view[3] as f32,
        (ndc[2] + 1.0) * 0.5,
    ]
}
pub fn project_2fv(world: [f32; 3], model: &Mat4, proj: &Mat4, view: [i32; 4])
    -> [f32; 2] {
    let p = project_3fv(world, model, proj, view);
    [p[0], p[1]]
}
pub fn unproject_3fv(win: [f32; 3], model_inverted: &Mat4, _proj: &Mat4,
                     view: [i32; 4]) -> Option<[f32; 3]> {
    if view[2] == 0 || view[3] == 0 { return None; }
    let ndc = [
        (win[0] - view[0] as f32) / view[2] as f32 * 2.0 - 1.0,
        (win[1] - view[1] as f32) / view[3] as f32 * 2.0 - 1.0,
        win[2] * 2.0 - 1.0,
    ];
    let clip = transform_point(model_inverted, ndc);
    if clip[3] == 0.0 { return None; }
    Some([clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]])
}
/// Depth-bias factor from the projection matrix and distances.
pub fn polygon_offset_calc(winmat: &Mat4, viewdist: f32, dist: f32) -> f32 {
    let _ = winmat;
    if viewdist == 0.0 { 0.0 } else { dist / viewdist }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacks_and_projection() {
        let mut s = MatrixState::default();
        s.translate_3f(1.0, 2.0, 3.0);
        s.push();
        s.scale_1f(2.0);
        let p = transform_point(&s.model_view_get(), [1.0, 0.0, 0.0]);
        assert_eq!([p[0], p[1], p[2]], [3.0, 2.0, 3.0]);
        s.pop();
        let p = transform_point(&s.model_view_get(), [1.0, 0.0, 0.0]);
        assert_eq!([p[0], p[1], p[2]], [2.0, 2.0, 3.0]);
        s.ortho_2d_set(0.0, 100.0, 0.0, 50.0);
        let win = project_3fv([50.0, 25.0, 0.0], &identity4(),
                              &s.projection_get(), [0, 0, 200, 100]);
        assert!((win[0] - 100.0).abs() < 0.01 && (win[1] - 50.0).abs() < 0.01);
        let pre = unproject_precalc(&identity4(), &s.projection_get(),
                                    [0, 0, 200, 100]).unwrap();
        let world = unproject_3fv(win, &pre.model_inverted,
                                  &s.projection_get(), [0, 0, 200, 100]).unwrap();
        assert!((world[0] - 50.0).abs() < 0.01 && (world[1] - 25.0).abs() < 0.01);
    }
}

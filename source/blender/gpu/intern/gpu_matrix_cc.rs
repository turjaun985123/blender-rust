//! Matrix stacks: model-view and projection stacks (depth 32), transforms,
//! ortho/frustum/perspective/look-at setup, project/unproject, normal
//! matrices, shader binding of the standard matrices, and the polygon
//! offset projection tweak.
//!
//! Matrices are column-major [f32; 16]. Binding is recorded as an action;
//! all math runs on the CPU mirror.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_matrix.cc";
pub const ORIGINAL_LINES: u32 = 752;
pub const STATUS: &str = "written-partial: shader uniform upload is recorded as an action";

pub type Mat4 = [f32; 16];
pub type Mat3 = [f32; 9];
pub const STACK_DEPTH: usize = 32;

pub fn identity() -> Mat4 {
    let mut m = [0.0; 16];
    m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0;
    m
}
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            out[col * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum();
        }
    }
    out
}
pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 4] {
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row];
    }
    out
}
pub fn inverse(m: &Mat4) -> Option<Mat4> {
    // Gauss-Jordan on an augmented matrix.
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = m[col * 4 + row]; }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| {
            a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap()
        })?;
        if a[pivot][col].abs() < 1e-12 { return None; }
        a.swap(col, pivot);
        let divisor = a[col][col];
        for value in &mut a[col] { *value /= divisor; }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..8 {
                    let pivot_value = a[col][k];
                    a[row][k] -= factor * pivot_value;
                }
            }
        }
    }
    let mut out = [0.0; 16];
    for row in 0..4 {
        for col in 0..4 { out[col * 4 + row] = a[row][4 + col]; }
    }
    Some(out)
}
fn checkmat(m: &Mat4) -> bool { m.iter().all(|v| v.is_finite()) }

#[derive(Debug)]
struct MatrixStack {
    stack: Vec<Mat4>,
}
impl MatrixStack {
    fn new() -> Self { Self { stack: vec![identity()] } }
    fn top(&self) -> &Mat4 { self.stack.last().unwrap() }
    fn top_mut(&mut self) -> &mut Mat4 { self.stack.last_mut().unwrap() }
    fn push(&mut self) -> bool {
        if self.stack.len() >= STACK_DEPTH { return false; }
        let top = *self.top();
        self.stack.push(top);
        true
    }
    fn pop(&mut self) -> bool {
        if self.stack.len() <= 1 { return false; }
        self.stack.pop();
        true
    }
    fn level(&self) -> usize { self.stack.len() - 1 }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    BindMatrices { shader: u32, dirty: bool },
    PolygonOffset { offset_bits: u32 },
}

#[derive(Debug)]
pub struct MatrixState {
    model_view: MatrixStack,
    projection: MatrixStack,
    dirty: bool,
    polygon_offset: f32,
    pub actions: Vec<Action>,
}
impl Default for MatrixState { fn default() -> Self { Self::new() } }
impl MatrixState {
    pub fn new() -> Self {
        Self { model_view: MatrixStack::new(), projection: MatrixStack::new(),
            dirty: true, polygon_offset: 0.0, actions: Vec::new() }
    }
    pub fn reset(&mut self) {
        self.model_view = MatrixStack::new();
        self.projection = MatrixStack::new();
        self.dirty = true;
    }
    pub fn push(&mut self) -> bool { self.model_view.push() }
    pub fn pop(&mut self) -> bool { self.dirty = true; self.model_view.pop() }
    pub fn push_projection(&mut self) -> bool { self.projection.push() }
    pub fn pop_projection(&mut self) -> bool { self.dirty = true; self.projection.pop() }
    pub fn stack_level_model_view(&self) -> usize { self.model_view.level() }
    pub fn stack_level_projection(&self) -> usize { self.projection.level() }
    pub fn dirty_get(&self) -> bool { self.dirty }
    fn set_dirty(&mut self, value: bool) { self.dirty = value; }

    pub fn set(&mut self, m: Mat4) {
        if checkmat(&m) { *self.model_view.top_mut() = m; self.dirty = true; }
    }
    pub fn projection_set(&mut self, m: Mat4) {
        if checkmat(&m) { *self.projection.top_mut() = m; self.dirty = true; }
    }
    pub fn identity_set(&mut self) { self.set(identity()); }
    pub fn identity_projection_set(&mut self) { self.projection_set(identity()); }
    pub fn mul_current(&mut self, m: &Mat4) {
        let current = *self.model_view.top();
        *self.model_view.top_mut() = mul(&current, m);
        self.dirty = true;
    }
    pub fn translate_3f(&mut self, x: f32, y: f32, z: f32) {
        let mut m = identity();
        m[12] = x; m[13] = y; m[14] = z;
        self.mul_current(&m);
    }
    pub fn translate_2f(&mut self, x: f32, y: f32) { self.translate_3f(x, y, 0.0); }
    pub fn translate_2fv(&mut self, vec: [f32; 2]) { self.translate_2f(vec[0], vec[1]); }
    pub fn translate_3fv(&mut self, vec: [f32; 3]) {
        self.translate_3f(vec[0], vec[1], vec[2]);
    }
    pub fn scale_3f(&mut self, x: f32, y: f32, z: f32) {
        let mut m = identity();
        m[0] = x; m[5] = y; m[10] = z;
        self.mul_current(&m);
    }
    pub fn scale_1f(&mut self, factor: f32) { self.scale_3f(factor, factor, factor); }
    pub fn scale_2f(&mut self, x: f32, y: f32) { self.scale_3f(x, y, 1.0); }
    pub fn scale_2fv(&mut self, vec: [f32; 2]) { self.scale_2f(vec[0], vec[1]); }
    pub fn scale_3fv(&mut self, vec: [f32; 3]) { self.scale_3f(vec[0], vec[1], vec[2]); }
    pub fn rotate_3fv(&mut self, degrees: f32, axis: [f32; 3]) {
        let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if len < 1e-12 { return; }
        let [x, y, z] = [axis[0] / len, axis[1] / len, axis[2] / len];
        let angle = degrees.to_radians();
        let (sin, cos) = angle.sin_cos();
        let t = 1.0 - cos;
        let m = [
            t * x * x + cos, t * x * y + sin * z, t * x * z - sin * y, 0.0,
            t * x * y - sin * z, t * y * y + cos, t * y * z + sin * x, 0.0,
            t * x * z + sin * y, t * y * z - sin * x, t * z * z + cos, 0.0,
            0.0, 0.0, 0.0, 1.0];
        self.mul_current(&m);
    }
    pub fn rotate_3f(&mut self, degrees: f32, x: f32, y: f32, z: f32) {
        self.rotate_3fv(degrees, [x, y, z]);
    }
    pub fn rotate_2d(&mut self, degrees: f32) { self.rotate_3fv(degrees, [0.0, 0.0, 1.0]); }
    pub fn rotate_axis(&mut self, degrees: f32, axis: char) {
        let axis = match axis {
            'x' | 'X' => [1.0, 0.0, 0.0],
            'y' | 'Y' => [0.0, 1.0, 0.0],
            _ => [0.0, 0.0, 1.0],
        };
        self.rotate_3fv(degrees, axis);
    }

    pub fn ortho_set(&mut self, left: f32, right: f32, bottom: f32, top: f32,
                     near: f32, far: f32) {
        let mut m = identity();
        m[0] = 2.0 / (right - left);
        m[5] = 2.0 / (top - bottom);
        m[10] = -2.0 / (far - near);
        m[12] = -(right + left) / (right - left);
        m[13] = -(top + bottom) / (top - bottom);
        m[14] = -(far + near) / (far - near);
        self.projection_set(m);
    }
    pub fn ortho_set_z(&mut self, near: f32, far: f32) {
        let mut m = *self.projection.top();
        m[10] = -2.0 / (far - near);
        m[14] = -(far + near) / (far - near);
        self.projection_set(m);
    }
    pub fn ortho_2d_set(&mut self, left: f32, right: f32, bottom: f32, top: f32) {
        self.ortho_set(left, right, bottom, top, -1.0, 1.0);
    }
    pub fn frustum_set(&mut self, left: f32, right: f32, bottom: f32, top: f32,
                       near: f32, far: f32) {
        let mut m = [0.0; 16];
        m[0] = 2.0 * near / (right - left);
        m[5] = 2.0 * near / (top - bottom);
        m[8] = (right + left) / (right - left);
        m[9] = (top + bottom) / (top - bottom);
        m[10] = -(far + near) / (far - near);
        m[11] = -1.0;
        m[14] = -2.0 * far * near / (far - near);
        self.projection_set(m);
    }
    pub fn perspective_set(&mut self, fovy_degrees: f32, aspect: f32,
                           near: f32, far: f32) {
        let half_height = (fovy_degrees * std::f32::consts::PI / 360.0).tan() * near;
        let half_width = half_height * aspect;
        self.frustum_set(-half_width, half_width, -half_height, half_height, near, far);
    }
    pub fn look_at(&mut self, eye: [f32; 3], center: [f32; 3], up: [f32; 3]) {
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let norm = |v: [f32; 3]| {
            let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
            [v[0] / len, v[1] / len, v[2] / len]
        };
        let cross = |a: [f32; 3], b: [f32; 3]|
            [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
             a[0] * b[1] - a[1] * b[0]];
        let forward = norm(sub(center, eye));
        let side = norm(cross(forward, up));
        let true_up = cross(side, forward);
        let mut m = identity();
        m[0] = side[0]; m[4] = side[1]; m[8] = side[2];
        m[1] = true_up[0]; m[5] = true_up[1]; m[9] = true_up[2];
        m[2] = -forward[0]; m[6] = -forward[1]; m[10] = -forward[2];
        self.mul_current(&m);
        self.translate_3f(-eye[0], -eye[1], -eye[2]);
    }

    pub fn model_view_get(&self) -> Mat4 { *self.model_view.top() }
    pub fn projection_get(&self) -> Mat4 { *self.projection.top() }
    pub fn model_view_projection_get(&self) -> Mat4 {
        mul(self.projection.top(), self.model_view.top())
    }
    pub fn normal_get(&self) -> Mat3 {
        let mv = self.model_view_get();
        let inv = inverse(&mv).unwrap_or_else(identity);
        // Normal matrix is the transpose of the inverse upper 3x3.
        let mut out = [0.0; 9];
        for col in 0..3 {
            for row in 0..3 { out[col * 3 + row] = inv[row * 4 + col]; }
        }
        out
    }
    pub fn normal_inverse_get(&self) -> Mat3 {
        let mv = self.model_view_get();
        let mut out = [0.0; 9];
        for col in 0..3 {
            for row in 0..3 { out[col * 3 + row] = mv[col * 4 + row]; }
        }
        out
    }
    pub fn project_3fv(&self, world: [f32; 3], viewport: [f32; 4]) -> [f32; 3] {
        let clip = transform_point(&self.model_view_projection_get(), world);
        let w = if clip[3].abs() < 1e-12 { 1.0 } else { clip[3] };
        let ndc = [clip[0] / w, clip[1] / w, clip[2] / w];
        [viewport[0] + (ndc[0] + 1.0) * 0.5 * viewport[2],
         viewport[1] + (ndc[1] + 1.0) * 0.5 * viewport[3],
         (ndc[2] + 1.0) * 0.5]
    }
    pub fn project_2fv(&self, world: [f32; 3], viewport: [f32; 4]) -> [f32; 2] {
        let projected = self.project_3fv(world, viewport);
        [projected[0], projected[1]]
    }
    pub fn unproject_3fv(&self, window: [f32; 3], viewport: [f32; 4]) -> Option<[f32; 3]> {
        let inverse_mvp = inverse(&self.model_view_projection_get())?;
        let ndc = [(window[0] - viewport[0]) / viewport[2] * 2.0 - 1.0,
                   (window[1] - viewport[1]) / viewport[3] * 2.0 - 1.0,
                   window[2] * 2.0 - 1.0];
        let world = transform_point(&inverse_mvp, ndc);
        if world[3].abs() < 1e-12 { return None; }
        Some([world[0] / world[3], world[1] / world[3], world[2] / world[3]])
    }
    pub fn bind(&mut self, shader: u32) {
        self.actions.push(Action::BindMatrices { shader, dirty: self.dirty });
        self.set_dirty(false);
    }
    pub fn polygon_offset_calc(winmat: &Mat4, viewdist: f32, dist: f32) -> f32 {
        let dist = dist * 0.5;
        if winmat[15] > 0.5 {
            0.00001 * dist * viewdist
        } else {
            winmat[14] * -0.0025 * dist
        }
    }
    pub fn polygon_offset(&mut self, viewdist: f32, dist: f32) {
        let mut winmat = self.projection_get();
        if dist != 0.0 {
            let offset = Self::polygon_offset_calc(&winmat, viewdist, dist);
            winmat[14] -= offset;
            self.polygon_offset += offset;
        } else {
            winmat[14] += self.polygon_offset;
            self.polygon_offset = 0.0;
        }
        self.projection_set(winmat);
        self.actions.push(Action::PolygonOffset {
            offset_bits: self.polygon_offset.to_bits() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacks_and_transforms() {
        let mut state = MatrixState::new();
        state.translate_3f(1.0, 2.0, 3.0);
        assert_eq!(transform_point(&state.model_view_get(), [0.0; 3])[..3],
                   [1.0, 2.0, 3.0]);
        assert!(state.push());
        state.scale_1f(2.0);
        assert_eq!(transform_point(&state.model_view_get(), [1.0, 0.0, 0.0])[0], 3.0);
        assert!(state.pop());
        assert_eq!(state.stack_level_model_view(), 0);
    }
    #[test]
    fn project_unproject_round_trip() {
        let mut state = MatrixState::new();
        state.perspective_set(60.0, 1.5, 0.1, 100.0);
        state.look_at([0.0, 0.0, 5.0], [0.0; 3], [0.0, 1.0, 0.0]);
        let viewport = [0.0, 0.0, 800.0, 600.0];
        let projected = state.project_3fv([0.5, -0.25, 0.0], viewport);
        let back = state.unproject_3fv(projected, viewport).unwrap();
        for i in 0..3 { assert!((back[i] - [0.5, -0.25, 0.0][i]).abs() < 1e-4); }
    }
    #[test]
    fn polygon_offset_ortho_and_perspective() {
        let mut state = MatrixState::new();
        state.ortho_2d_set(0.0, 100.0, 0.0, 100.0);
        let before = state.projection_get()[14];
        state.polygon_offset(10.0, 2.0);
        assert_ne!(state.projection_get()[14], before);
        state.polygon_offset(10.0, 0.0);
        assert!((state.projection_get()[14] - before).abs() < 1e-9);
    }
}

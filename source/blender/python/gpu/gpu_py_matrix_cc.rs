//! `gpu.matrix` stack API.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_matrix.cc";
pub const ORIGINAL_LINES: u32 = 732;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_matrix stack)";

/// `gpu.matrix` module name.
pub const MODULE_NAME: &str = "gpu.matrix";
/// Context type exposed as `MatrixStackContext`.
pub const TYPE_NAME: &str = "MatrixStackContext";
/// `GPU_PY_MATRIX_STACK_LEN`: pushes allowed above the base level.
/// The underlying stack depth is this plus one (32).
pub const STACK_LEN: usize = 31;
pub const METHODS: &[&str] = &[
    "push", "pop", "push_projection", "pop_projection", "push_pop",
    "push_pop_projection", "multiply_matrix", "scale", "scale_uniform",
    "translate", "rotate", "rotate_axis", "look_at", "reset",
    "load_identity", "load_matrix", "load_projection_matrix",
    "get_projection_matrix", "get_model_view_matrix", "get_normal_matrix",
];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

/// Column-major multiplication matching mathutils/GPU convention:
/// `result[col][row] = sum_k a[k][row] * b[col][k]`.
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0f32; 4]; 4];
    for col in 0..4 { for row in 0..4 {
        r[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
    } }
    r
}

#[derive(Debug, Clone, PartialEq)]
pub enum MatrixError {
    MaxModelView, MaxProjection, MinModelView, MinProjection,
    AlreadyInUse, InvalidVector(&'static str),
}
impl MatrixError {
    pub fn message(&self) -> String {
        match self {
            Self::MaxModelView => format!("Maximum model-view stack depth {STACK_LEN} reached"),
            Self::MaxProjection => format!("Maximum projection stack depth {STACK_LEN} reached"),
            Self::MinModelView => "Minimum model-view stack depth reached".into(),
            Self::MinProjection => "Minimum projection stack depth reached".into(),
            Self::AlreadyInUse => "Already in use".into(),
            Self::InvalidVector(what) => format!("gpu.matrix.{what}(): invalid vector arg"),
        }
    }
}

/// Stand-in for the two GPU matrix stacks plus the Python-side level checks.
#[derive(Debug, Clone)]
pub struct MatrixStacks {
    model_view: Vec<Mat4>,
    projection: Vec<Mat4>,
    initialized: bool,
}
impl Default for MatrixStacks { fn default() -> Self { Self::new() } }
impl MatrixStacks {
    pub fn new() -> Self {
        Self { model_view: vec![IDENTITY], projection: vec![IDENTITY], initialized: true }
    }
    pub fn model_view_level(&self) -> usize { self.model_view.len() - 1 }
    pub fn projection_level(&self) -> usize { self.projection.len() - 1 }
    fn check_init(&self) -> Result<(), MatrixError> {
        if self.initialized { Ok(()) } else { Err(MatrixError::AlreadyInUse) }
    }
    pub fn push(&mut self) -> Result<(), MatrixError> {
        self.check_init()?;
        if self.model_view_level() >= STACK_LEN { return Err(MatrixError::MaxModelView); }
        let top = *self.model_view.last().unwrap();
        self.model_view.push(top); Ok(())
    }
    pub fn pop(&mut self) -> Result<(), MatrixError> {
        self.check_init()?;
        if self.model_view_level() == 0 { return Err(MatrixError::MinModelView); }
        self.model_view.pop(); Ok(())
    }
    pub fn push_projection(&mut self) -> Result<(), MatrixError> {
        self.check_init()?;
        if self.projection_level() >= STACK_LEN { return Err(MatrixError::MaxProjection); }
        let top = *self.projection.last().unwrap();
        self.projection.push(top); Ok(())
    }
    pub fn pop_projection(&mut self) -> Result<(), MatrixError> {
        self.check_init()?;
        if self.projection_level() == 0 { return Err(MatrixError::MinProjection); }
        self.projection.pop(); Ok(())
    }
    /// `push_pop()` context manager: enter pushes, exit pops.
    pub fn push_pop(&mut self) -> Result<MatrixStackContext, MatrixError> {
        self.push()?; Ok(MatrixStackContext { projection: false, entered: true })
    }
    pub fn push_pop_projection(&mut self) -> Result<MatrixStackContext, MatrixError> {
        self.push_projection()?;
        Ok(MatrixStackContext { projection: true, entered: true })
    }
    pub fn exit_context(&mut self, ctx: &mut MatrixStackContext) -> Result<(), MatrixError> {
        if !ctx.entered { return Err(MatrixError::AlreadyInUse); }
        ctx.entered = false;
        if ctx.projection { self.pop_projection() } else { self.pop() }
    }
    fn top_mut(&mut self) -> &mut Mat4 { self.model_view.last_mut().unwrap() }
    pub fn multiply_matrix(&mut self, m: &Mat4) {
        let cur = *self.top_mut(); *self.top_mut() = mat_mul(&cur, m);
    }
    /// `scale`: 2- or 3-component vector; missing z is 1.
    pub fn scale(&mut self, v: &[f32]) -> Result<(), MatrixError> {
        let s = vec3(v, 1.0).ok_or(MatrixError::InvalidVector("scale"))?;
        let mut m = IDENTITY;
        m[0][0] = s[0]; m[1][1] = s[1]; m[2][2] = s[2];
        self.multiply_matrix(&m); Ok(())
    }
    pub fn scale_uniform(&mut self, factor: f32) { let _ = self.scale(&[factor, factor, factor]); }
    pub fn translate(&mut self, v: &[f32]) -> Result<(), MatrixError> {
        let t = vec3(v, 0.0).ok_or(MatrixError::InvalidVector("translate"))?;
        let mut m = IDENTITY;
        m[3][0] = t[0]; m[3][1] = t[1]; m[3][2] = t[2];
        self.multiply_matrix(&m); Ok(())
    }
    /// `rotate(angle, axis)`: axis is 'X'/'Y'/'Z' in the Python API.
    pub fn rotate(&mut self, angle_rad: f32, axis: char) -> Result<(), MatrixError> {
        let a = match axis {
            'X' | 'x' => [1.0, 0.0, 0.0], 'Y' | 'y' => [0.0, 1.0, 0.0],
            'Z' | 'z' => [0.0, 0.0, 1.0],
            _ => return Err(MatrixError::InvalidVector("rotate")),
        };
        self.rotate_axis(angle_rad, a)
    }
    pub fn rotate_axis(&mut self, angle_rad: f32, axis: [f32; 3]) -> Result<(), MatrixError> {
        let len = (axis[0]*axis[0] + axis[1]*axis[1] + axis[2]*axis[2]).sqrt();
        if len == 0.0 { return Err(MatrixError::InvalidVector("rotate_axis")); }
        let (x, y, z) = (axis[0]/len, axis[1]/len, axis[2]/len);
        let (s, c) = angle_rad.sin_cos(); let t = 1.0 - c;
        let m = [
            [t*x*x + c, t*x*y + s*z, t*x*z - s*y, 0.0],
            [t*x*y - s*z, t*y*y + c, t*y*z + s*x, 0.0],
            [t*x*z + s*y, t*y*z - s*x, t*z*z + c, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        self.multiply_matrix(&m); Ok(())
    }
    /// `look_at(eye, target, up)` builds a view matrix and multiplies it in.
    pub fn look_at(&mut self, eye: [f32;3], target: [f32;3], up: [f32;3]) {
        let f = norm3(sub3(target, eye));
        let s = norm3(cross3(f, up));
        let u = cross3(s, f);
        let m = [
            [s[0], u[0], -f[0], 0.0], [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot3(s, eye), -dot3(u, eye), dot3(f, eye), 1.0],
        ];
        self.multiply_matrix(&m);
    }
    pub fn reset(&mut self) {
        self.model_view.truncate(1); self.projection.truncate(1);
        self.model_view[0] = IDENTITY; self.projection[0] = IDENTITY;
    }
    pub fn load_identity(&mut self) { *self.top_mut() = IDENTITY; }
    pub fn load_matrix(&mut self, m: Mat4) { *self.top_mut() = m; }
    pub fn load_projection_matrix(&mut self, m: Mat4) {
        *self.projection.last_mut().unwrap() = m;
    }
    pub fn get_model_view_matrix(&self) -> Mat4 { *self.model_view.last().unwrap() }
    pub fn get_projection_matrix(&self) -> Mat4 { *self.projection.last().unwrap() }
    /// Normal matrix: inverse-transpose of the upper 3x3 (identity on singular).
    pub fn get_normal_matrix(&self) -> [[f32; 3]; 3] {
        let m = self.get_model_view_matrix();
        let a = [[m[0][0], m[1][0], m[2][0]],
                 [m[0][1], m[1][1], m[2][1]],
                 [m[0][2], m[1][2], m[2][2]]];
        match inverse3(&a) {
            Some(inv) => transpose3(&inv),
            None => [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatrixStackContext { pub projection: bool, pub entered: bool }

fn vec3(v: &[f32], fill: f32) -> Option<[f32; 3]> {
    match v.len() { 2 => Some([v[0], v[1], fill]), 3 => Some([v[0], v[1], v[2]]), _ => None }
}
fn sub3(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot3(a: [f32;3], b: [f32;3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn cross3(a: [f32;3], b: [f32;3]) -> [f32;3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn norm3(a: [f32;3]) -> [f32;3] {
    let l = dot3(a, a).sqrt();
    if l == 0.0 { a } else { [a[0]/l, a[1]/l, a[2]/l] }
}
fn transpose3(a: &[[f32;3];3]) -> [[f32;3];3] {
    [[a[0][0],a[1][0],a[2][0]],[a[0][1],a[1][1],a[2][1]],[a[0][2],a[1][2],a[2][2]]]
}
fn inverse3(a: &[[f32;3];3]) -> Option<[[f32;3];3]> {
    let det = a[0][0]*(a[1][1]*a[2][2]-a[1][2]*a[2][1])
            - a[0][1]*(a[1][0]*a[2][2]-a[1][2]*a[2][0])
            + a[0][2]*(a[1][0]*a[2][1]-a[1][1]*a[2][0]);
    if det == 0.0 { return None; }
    let inv_det = 1.0 / det;
    Some([
        [(a[1][1]*a[2][2]-a[1][2]*a[2][1])*inv_det,
         (a[0][2]*a[2][1]-a[0][1]*a[2][2])*inv_det,
         (a[0][1]*a[1][2]-a[0][2]*a[1][1])*inv_det],
        [(a[1][2]*a[2][0]-a[1][0]*a[2][2])*inv_det,
         (a[0][0]*a[2][2]-a[0][2]*a[2][0])*inv_det,
         (a[0][2]*a[1][0]-a[0][0]*a[1][2])*inv_det],
        [(a[1][0]*a[2][1]-a[1][1]*a[2][0])*inv_det,
         (a[0][1]*a[2][0]-a[0][0]*a[2][1])*inv_det,
         (a[0][0]*a[1][1]-a[0][1]*a[1][0])*inv_det],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn push_pop_levels_and_limits() {
        let mut s = MatrixStacks::new();
        assert_eq!(s.pop(), Err(MatrixError::MinModelView));
        for _ in 0..STACK_LEN { s.push().unwrap(); }
        assert_eq!(s.push(), Err(MatrixError::MaxModelView));
        assert!(s.push().unwrap_err().message().contains("31"));
    }
    #[test] fn translate_then_get() {
        let mut s = MatrixStacks::new();
        s.translate(&[1.0, 2.0]).unwrap();
        assert_eq!(s.get_model_view_matrix()[3], [1.0, 2.0, 0.0, 1.0]);
        assert!(s.scale(&[1.0]).is_err());
    }
    #[test] fn context_exit_once() {
        let mut s = MatrixStacks::new();
        let mut ctx = s.push_pop().unwrap();
        s.exit_context(&mut ctx).unwrap();
        assert!(s.exit_context(&mut ctx).is_err());
    }
}

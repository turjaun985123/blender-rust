//! `gpu.state` module.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_state.cc";
pub const ORIGINAL_LINES: u32 = 718;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_state setters, active framebuffer)";

pub const MODULE_NAME: &str = "gpu.state";
pub const METHODS: &[&str] = &[
    "blend_set", "blend_get", "clip_distances_set", "depth_test_set",
    "depth_test_get", "depth_mask_set", "depth_mask_get", "viewport_set",
    "viewport_get", "scissor_set", "scissor_get", "scissor_test_set",
    "line_width_set", "line_width_get", "point_size_set", "color_mask_set",
    "face_culling_set", "front_facing_set", "program_point_size_set",
    "active_framebuffer_get",
];
/// Blend modes exposed to Python. OIT/BACKGROUND/CUSTOM exist in the GPU
/// enum but are commented out of the Python table upstream.
pub const BLEND_ITEMS: &[&str] = &[
    "NONE", "ALPHA", "ALPHA_PREMULT", "ADDITIVE", "ADDITIVE_PREMULT",
    "MULTIPLY", "SUBTRACT", "INVERT",
];
pub const DEPTH_TEST_ITEMS: &[&str] = &[
    "NONE", "ALWAYS", "LESS", "LESS_EQUAL", "EQUAL", "GREATER", "GREATER_EQUAL",
];
pub const FACE_CULLING_ITEMS: &[&str] = &["NONE", "FRONT", "BACK"];
/// `clip_distances_set`: "too many distances enabled, max is 6".
pub const MAX_CLIP_DISTANCES: i32 = 6;

#[derive(Debug, Clone, PartialEq)]
pub enum StateError { InvalidEnum(&'static str, String), TooManyDistances }
impl StateError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidEnum(kind, v) => format!("invalid {kind}: {v}"),
            Self::TooManyDistances => "too many distances enabled, max is 6".into(),
        }
    }
}
fn check_enum<'a>(items: &[&'a str], kind: &'static str, value: &str)
    -> Result<&'a str, StateError>
{
    items.iter().copied().find(|i| *i == value)
        .ok_or_else(|| StateError::InvalidEnum(kind, value.to_string()))
}

/// Stand-in GPU state record; setters validate enum strings exactly like
/// the string-enum converters upstream.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuState {
    pub blend: &'static str,
    pub clip_distances: i32,
    pub depth_test: &'static str,
    pub depth_mask: bool,
    pub viewport: [i32; 4],
    pub scissor: [i32; 4],
    pub scissor_test: bool,
    pub line_width: f32,
    pub point_size: f32,
    pub color_mask: [bool; 4],
    pub face_culling: &'static str,
    pub front_facing_invert: bool,
    pub program_point_size: bool,
    pub active_framebuffer: Option<u64>,
}
impl Default for GpuState {
    fn default() -> Self {
        Self {
            blend: "NONE", clip_distances: 0, depth_test: "NONE",
            depth_mask: true, viewport: [0, 0, 0, 0], scissor: [0, 0, 0, 0],
            scissor_test: false, line_width: 1.0, point_size: 1.0,
            color_mask: [true; 4], face_culling: "NONE",
            front_facing_invert: false, program_point_size: false,
            active_framebuffer: None,
        }
    }
}
impl GpuState {
    pub fn blend_set(&mut self, v: &str) -> Result<(), StateError> {
        self.blend = check_enum(BLEND_ITEMS, "blend", v)?; Ok(())
    }
    pub fn blend_get(&self) -> &'static str { self.blend }
    pub fn clip_distances_set(&mut self, n: i32) -> Result<(), StateError> {
        if n > MAX_CLIP_DISTANCES { return Err(StateError::TooManyDistances); }
        self.clip_distances = n; Ok(())
    }
    pub fn depth_test_set(&mut self, v: &str) -> Result<(), StateError> {
        self.depth_test = check_enum(DEPTH_TEST_ITEMS, "depth_test", v)?; Ok(())
    }
    pub fn depth_test_get(&self) -> &'static str { self.depth_test }
    pub fn depth_mask_set(&mut self, v: bool) { self.depth_mask = v; }
    pub fn depth_mask_get(&self) -> bool { self.depth_mask }
    pub fn viewport_set(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.viewport = [x, y, w, h];
    }
    pub fn viewport_get(&self) -> [i32; 4] { self.viewport }
    pub fn scissor_set(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.scissor = [x, y, w, h];
    }
    pub fn scissor_get(&self) -> [i32; 4] { self.scissor }
    pub fn scissor_test_set(&mut self, v: bool) { self.scissor_test = v; }
    pub fn line_width_set(&mut self, v: f32) { self.line_width = v; }
    pub fn line_width_get(&self) -> f32 { self.line_width }
    pub fn point_size_set(&mut self, v: f32) { self.point_size = v; }
    pub fn color_mask_set(&mut self, r: bool, g: bool, b: bool, a: bool) {
        self.color_mask = [r, g, b, a];
    }
    pub fn face_culling_set(&mut self, v: &str) -> Result<(), StateError> {
        self.face_culling = check_enum(FACE_CULLING_ITEMS, "face_culling", v)?; Ok(())
    }
    pub fn front_facing_set(&mut self, invert: bool) { self.front_facing_invert = invert; }
    pub fn program_point_size_set(&mut self, v: bool) { self.program_point_size = v; }
    pub fn active_framebuffer_get(&self) -> Option<u64> { self.active_framebuffer }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn enums_and_limits() {
        let mut s = GpuState::default();
        s.blend_set("ALPHA_PREMULT").unwrap();
        assert_eq!(s.blend_get(), "ALPHA_PREMULT");
        assert!(s.blend_set("OIT").is_err()); // not exposed to Python
        assert!(s.depth_test_set("LESS_EQUAL").is_ok());
        assert_eq!(s.clip_distances_set(7), Err(StateError::TooManyDistances));
        s.viewport_set(0, 0, 800, 600);
        assert_eq!(s.viewport_get(), [0, 0, 800, 600]);
    }
}

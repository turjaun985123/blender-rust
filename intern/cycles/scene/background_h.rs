//! Rust mirror of upstream `intern/cycles/scene/background.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/background.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

pub const PATH_RAY_VISIBILITY_CAMERA: u32 = 1 << 0;
pub const PATH_RAY_VISIBILITY_TRANSMIT: u32 = 1 << 1;
pub const PATH_RAY_VISIBILITY_DIFFUSE: u32 = 1 << 2;
pub const PATH_RAY_VISIBILITY_GLOSSY: u32 = 1 << 3;
pub const PATH_RAY_VISIBILITY_VOLUME_SCATTER: u32 = 1 << 4;
pub const PATH_RAY_VISIBILITY_ALL: u32 = (1 << 7) - 1;
pub const SHADER_NONE: i32 = !0;
pub const LIGHTGROUP_NONE: i32 = !0;
pub const SHADER_EXCLUDE_DIFFUSE: i32 = 1 << 27;
pub const SHADER_EXCLUDE_GLOSSY: i32 = 1 << 26;
pub const SHADER_EXCLUDE_TRANSMIT: i32 = 1 << 25;
pub const SHADER_EXCLUDE_CAMERA: i32 = 1 << 24;
pub const SHADER_EXCLUDE_SCATTER: i32 = 1 << 23;
pub const SHADER_EXCLUDE_SHADOW_CATCHER: i32 = 1 << 22;
pub const SHADER_EXCLUDE_ANY: i32 = SHADER_EXCLUDE_DIFFUSE | SHADER_EXCLUDE_GLOSSY
    | SHADER_EXCLUDE_TRANSMIT | SHADER_EXCLUDE_CAMERA | SHADER_EXCLUDE_SCATTER
    | SHADER_EXCLUDE_SHADOW_CATCHER;
pub const BACKGROUND_NODE_TYPE: &str = "background";
/// Socket table: (name, UI name, kind, default).
pub const BACKGROUND_SOCKETS: &[(&str, &str, &str, &str)] = &[
    ("use_shader", "Use Shader", "boolean", "true"),
    ("visibility", "Visibility", "uint", "PATH_RAY_VISIBILITY_ALL"),
    ("transparent", "Transparent", "boolean", "false"),
    ("transparent_glass", "Transparent Glass", "boolean", "false"),
    ("transparent_roughness_threshold", "Transparent Roughness Threshold", "float", "0.0"),
    ("shader", "Shader", "node:Shader", "null"),
    ("lightgroup", "Light Group", "string", ""),
];
#[derive(Clone, Debug, PartialEq)]
pub struct Background {
    pub use_shader: bool, pub visibility: u32, pub shader: Option<usize>,
    pub transparent: bool, pub transparent_glass: bool,
    pub transparent_roughness_threshold: f32, pub lightgroup: String,
    pub modified: bool, pub use_shader_modified: bool,
}
impl Default for Background {
    fn default() -> Self { Self { use_shader: true, visibility: PATH_RAY_VISIBILITY_ALL,
        shader: None, transparent: false, transparent_glass: false,
        transparent_roughness_threshold: 0.0, lightgroup: String::new(),
        modified: true, use_shader_modified: false } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelBackground {
    pub transparent: bool, pub surface_shader: i32, pub volume_shader: i32,
    pub transparent_roughness_squared_threshold: f32, pub lightgroup: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderInfo { pub id: i32, pub has_volume: bool, pub graph_node_count: usize, pub modified: bool }

impl Background {
    pub fn new() -> Self { Self::default() }
    pub fn is_modified(&self) -> bool { self.modified }
    pub fn clear_modified(&mut self) { self.modified = false; self.use_shader_modified = false; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let b = Background::new();
        assert!(b.use_shader && b.visibility == PATH_RAY_VISIBILITY_ALL && b.shader.is_none());
        assert_eq!(BACKGROUND_SOCKETS.len(), 7);
    }
}

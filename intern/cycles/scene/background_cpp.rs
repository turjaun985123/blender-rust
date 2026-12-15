//! Rust mirror of upstream `intern/cycles/scene/background.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/background.cpp";
pub const ORIGINAL_LINES: u32 = 140;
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
    /// Which shader slot applies: explicit, scene default background, or empty.
    pub fn get_shader(&self, default_background: usize, default_empty: usize) -> usize {
        if self.use_shader { self.shader.unwrap_or(default_background) } else { default_empty }
    }
    pub fn tag_update(&mut self, shader_modified: bool) {
        if shader_modified { self.use_shader_modified = true; self.modified = true; }
    }
    pub fn device_free(&mut self) {}
    pub fn device_update(&mut self, shader: ShaderInfo, lightgroup_id: Option<i32>)
        -> Option<KernelBackground> {
        if !self.modified { return None; }
        self.device_free();
        let mut surface = shader.id;
        if shader.graph_node_count <= 1 {
            surface |= SHADER_EXCLUDE_ANY;
        } else {
            if self.visibility & PATH_RAY_VISIBILITY_DIFFUSE == 0 { surface |= SHADER_EXCLUDE_DIFFUSE; }
            if self.visibility & PATH_RAY_VISIBILITY_GLOSSY == 0 { surface |= SHADER_EXCLUDE_GLOSSY; }
            if self.visibility & PATH_RAY_VISIBILITY_TRANSMIT == 0 { surface |= SHADER_EXCLUDE_TRANSMIT; }
            if self.visibility & PATH_RAY_VISIBILITY_VOLUME_SCATTER == 0 { surface |= SHADER_EXCLUDE_SCATTER; }
            if self.visibility & PATH_RAY_VISIBILITY_CAMERA == 0 { surface |= SHADER_EXCLUDE_CAMERA; }
        }
        let threshold = if self.transparent && self.transparent_glass {
            let t = self.transparent_roughness_threshold;
            (t * t) * (t * t)
        } else { -1.0 };
        self.modified = false;
        self.use_shader_modified = false;
        Some(KernelBackground { transparent: self.transparent, surface_shader: surface,
            volume_shader: if shader.has_volume { shader.id } else { SHADER_NONE },
            transparent_roughness_squared_threshold: threshold,
            lightgroup: lightgroup_id.unwrap_or(LIGHTGROUP_NONE) })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn update_visibility_and_threshold() {
        let mut b = Background { transparent: true, transparent_glass: true,
            transparent_roughness_threshold: 0.5,
            visibility: PATH_RAY_VISIBILITY_ALL & !PATH_RAY_VISIBILITY_CAMERA, ..Default::default() };
        let k = b.device_update(ShaderInfo { id: 3, has_volume: true, graph_node_count: 5, modified: false },
                                Some(2)).unwrap();
        assert_eq!(k.surface_shader, 3 | SHADER_EXCLUDE_CAMERA);
        assert_eq!(k.volume_shader, 3);
        assert!((k.transparent_roughness_squared_threshold - 0.0625).abs() < 1e-6);
        assert!(b.device_update(ShaderInfo::default(), None).is_none());
        assert_eq!(Background::default().get_shader(10, 11), 10);
        let off = Background { use_shader: false, ..Default::default() };
        assert_eq!(off.get_shader(10, 11), 11);
    }
}

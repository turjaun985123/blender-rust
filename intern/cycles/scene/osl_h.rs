//! Rust mirror of upstream `intern/cycles/scene/osl.h`.
//!
//! OSL manager / shader-manager / compiler declaration surface.
//! Upstream `WITH_OSL` members are always present here as records and
//! plans; `with_osl` flags mark where the non-OSL build stubs them out.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/osl.h";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(i32)]
pub enum DeviceType {
    Cpu = 0, OpenCl = 1, Cuda = 2, Optix = 3, Hip = 4, OneApi = 5,
    Metal = 6, Multi = 7, None = 8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShaderType {
    Surface = 0, Volume = 1, Displacement = 2, Bump = 3,
}

/// Per-loaded-shader query summary (WITH_OSL upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OslShaderInfo {
    pub has_query: bool,
    pub has_surface_emission: bool,
    pub has_surface_transparent: bool,
    pub has_surface_bssrdf: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OslManager {
    pub has_device: bool,
    pub with_osl: bool,
    /// Loaded shader infos keyed by bytecode/filepath hash.
    pub loaded_shaders: Vec<(String, OslShaderInfo)>,
    /// Shading systems keyed by sub-device type.
    pub ss_map: Vec<DeviceType>,
    pub need_update: bool,
}
impl OslManager {
    pub fn new(has_device: bool, with_osl: bool) -> Self {
        Self { has_device, with_osl, need_update: true,
               ..Default::default() }
    }
    pub fn free_memory(&self) {}
    pub fn reset(&mut self) {
        self.ss_map.clear();
        self.loaded_shaders.clear();
        self.tag_update();
    }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool {
        if self.with_osl { self.need_update } else { false }
    }
    pub fn shader_test_loaded(&self, hash: &str) -> bool {
        self.loaded_shaders.iter().any(|(h, _)| h == hash)
    }
    pub fn shader_loaded_info(&self, hash: &str) -> Option<OslShaderInfo> {
        self.loaded_shaders.iter().find(|(h, _)| h == hash)
            .map(|(_, info)| *info)
    }
    pub fn get_shading_system(&self, sub_device: DeviceType) -> bool {
        self.ss_map.contains(&sub_device)
    }
}

/// OSL shader manager (WITH_OSL upstream; `use_osl` true there).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OslShaderManager {
    pub with_osl: bool,
    pub update_flags: i32,
}
impl OslShaderManager {
    pub fn use_osl(&self) -> bool { self.with_osl }
}

/// Compiler parameter kinds (OSL typed-parameter overloads).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OslParamKind {
    Float, Color, Vector, Normal, Point, Int, String, Matrix,
    FloatArray, ColorArray, StringArray, Attribute, Texture, IesTexture,
}

/// One queued layer parameter (ordered; upstream ordered set).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerParam {
    pub layer: String,
    pub param: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OslCompiler {
    pub with_osl: bool,
    pub background: bool,
    pub has_scene: bool,
    pub has_progress: bool,
    pub current_graph: Option<usize>,
    pub current_type: ShaderType,
    pub current_shader: Option<usize>,
    pub has_device: bool,
    /// Remapped outputs: (node id, shader output) -> (layer, param).
    pub remapped_outputs: Vec<((String, String), (String, String))>,
}
impl Default for OslCompiler {
    fn default() -> Self {
        Self {
            with_osl: false, background: false, has_scene: false,
            has_progress: false, current_graph: None,
            current_type: ShaderType::Surface, current_shader: None,
            has_device: false, remapped_outputs: Vec::new(),
        }
    }
}
impl OslCompiler {
    pub fn output_type(&self) -> ShaderType { self.current_type }
    /// Shader usage string per shader type (volume uses "surface").
    pub fn get_shader_usage(&self) -> &'static str {
        match self.current_type {
            ShaderType::Surface | ShaderType::Volume => "surface",
            ShaderType::Displacement | ShaderType::Bump => "displacement",
        }
    }
    pub fn get_output_layer_param(&self, layer: &str, param: &str)
        -> (String, String) {
        for ((l, p), remapped) in &self.remapped_outputs {
            if l == layer && p == param { return remapped.clone(); }
        }
        (layer.to_string(), param.to_string())
    }
}

/// Method tables mirroring the header declarations.
pub const OSL_MANAGER_METHODS: &[&str] = &[
    "free_memory", "reset", "device_update_pre", "device_update_post",
    "device_free", "tag_update", "need_update",
    // WITH_OSL only:
    "osl_compile", "osl_query", "shader_test_loaded",
    "shader_load_bytecode", "shader_load_filepath",
    "shader_loaded_info", "shading_system_init", "get_shading_system",
    "get_texture_system", "foreach_osl_device",
];
pub const OSL_SHADER_MANAGER_METHODS: &[&str] = &[
    "use_osl", "get_attribute_id(name)", "get_attribute_id(std)",
    "device_update_specific", "device_free", "osl_node",
    "osl_image_handles",
];
pub const OSL_COMPILER_METHODS: &[&str] = &[
    "compile", "add", "add_output_converter", "parameter(node,name)",
    "parameter(float)", "parameter(color)", "parameter(vector)",
    "parameter(normal)", "parameter(point)", "parameter(int)",
    "parameter(const char*)", "parameter(ustring)",
    "parameter(transform)", "parameter_array",
    "parameter_color_array", "parameter_string_array",
    "parameter_attribute", "parameter_texture",
    "parameter_texture_ies", "output_type",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manager_defaults() {
        let mut manager = OslManager::new(true, true);
        assert!(manager.need_update());
        manager.need_update = false;
        assert!(!manager.need_update());
        manager.tag_update();
        assert!(manager.need_update());
        // Non-OSL build never needs update.
        assert!(!OslManager::new(true, false).need_update());
    }
    #[test]
    fn loaded_shader_lookup() {
        let mut manager = OslManager::new(true, true);
        manager.loaded_shaders.push(("abc".to_string(), OslShaderInfo {
            has_query: true, has_surface_emission: true,
            ..Default::default() }));
        assert!(manager.shader_test_loaded("abc"));
        assert!(!manager.shader_test_loaded("nope"));
        assert!(manager.shader_loaded_info("abc")
            .unwrap().has_surface_emission);
    }
    #[test]
    fn compiler_surface() {
        let mut compiler = OslCompiler::default();
        assert_eq!(compiler.output_type(), ShaderType::Surface);
        assert_eq!(compiler.get_shader_usage(), "surface");
        compiler.current_type = ShaderType::Volume;
        assert_eq!(compiler.get_shader_usage(), "surface");
        compiler.current_type = ShaderType::Bump;
        assert_eq!(compiler.get_shader_usage(), "displacement");
        compiler.remapped_outputs.push((
            ("node_a".into(), "Color".into()),
            ("node_a_Color".into(), "Out".into())));
        assert_eq!(compiler.get_output_layer_param("node_a", "Color"),
                   ("node_a_Color".to_string(), "Out".to_string()));
        assert_eq!(compiler.get_output_layer_param("node_a", "Other"),
                   ("node_a".to_string(), "Other".to_string()));
    }
}

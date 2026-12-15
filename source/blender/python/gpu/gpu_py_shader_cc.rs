//! `GPUShader` type and `gpu.shader` module.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_shader.cc";
pub const ORIGINAL_LINES: u32 = 1224;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (shader compile/bind, uniform upload)";

pub const MODULE_NAME: &str = "gpu.shader";
pub const TYPE_NAME: &str = "GPUShader";
pub const METHODS: &[&str] = &[
    "bind", "unbind", "uniform_from_name", "uniform_block_from_name",
    "uniform_vector_float", "uniform_vector_int", "uniform_bool",
    "uniform_float", "uniform_int", "uniform_sampler", "image",
    "uniform_block", "storage_block", "attr_from_name", "format_calc",
    "attrs_info_get",
];
pub const GETSET: &[&str] = &["program", "name", "shader_name"];
pub const MODULE_METHODS: &[&str] = &["from_builtin", "create_from_info"];
/// Builtin shaders with their documented attributes/uniforms.
pub const BUILTIN_SHADERS: &[(&str, &str, &str)] = &[
    ("FLAT_COLOR", "vec3 pos, vec4 color", "none"),
    ("IMAGE", "vec3 pos, vec2 texCoord", "sampler2D image"),
    ("IMAGE_SCENE_LINEAR_TO_REC709_SRGB", "vec3 pos, vec2 texCoord", "sampler2D image"),
    ("IMAGE_COLOR", "vec3 pos, vec2 texCoord", "sampler2D image, vec4 color"),
    ("IMAGE_COLOR_SCENE_LINEAR_TO_REC709_SRGB", "vec3 pos, vec2 texCoord",
     "sampler2D image, vec4 color"),
    ("SMOOTH_COLOR", "vec3 pos, vec4 color", "none"),
    ("UNIFORM_COLOR", "vec3 pos", "vec4 color"),
    ("POLYLINE_FLAT_COLOR", "vec3 pos, vec4 color", "vec2 viewportSize, float lineWidth"),
    ("POLYLINE_SMOOTH_COLOR", "vec3 pos, vec4 color", "vec2 viewportSize, float lineWidth"),
    ("POLYLINE_UNIFORM_COLOR", "vec3 pos", "vec4 color, vec2 viewportSize, float lineWidth"),
    ("POINT_FLAT_COLOR", "vec3 pos, vec4 color", "float size"),
    ("POINT_UNIFORM_COLOR", "vec3 pos", "vec4 color, float size"),
];
pub const CONFIG_ITEMS: &[&str] = &["DEFAULT", "CLIPPED"];
/// Polyline builtins (decided by `bpygpu_shader_is_polyline`).
pub fn is_polyline_builtin(name: &str) -> bool { name.starts_with("POLYLINE_") }

#[derive(Debug, Clone, PartialEq)]
pub enum ShaderError {
    Freed, UnknownBuiltin(String), UnknownConfig(String),
    BuiltinConfigUnavailable, CompileError, UniformNotFound(String),
    UniformBlockNotFound, StorageBlockNotFound, AttrNotFound(String),
    BufferTooSmall, BadMatrix, BadFloatSeq,
}
impl ShaderError {
    pub fn message(&self) -> String {
        match self {
            Self::Freed => "GPUShader was freed, no further access is valid".into(),
            Self::UnknownBuiltin(n) => format!("unknown builtin shader: {n}"),
            Self::UnknownConfig(c) => format!("unknown shader config: {c}"),
            Self::BuiltinConfigUnavailable =>
                "Builtin shader doesn't exist in the requested config".into(),
            Self::CompileError => "Shader Compile Error, see console for more details".into(),
            Self::UniformNotFound(n) => format!("uniform {n} not found"),
            Self::UniformBlockNotFound =>
                "GPUShader.uniform_block: uniform block not found, make sure the name is correct".into(),
            Self::StorageBlockNotFound =>
                "GPUShader.storage_block: storage block not found, make sure the name is correct".into(),
            Self::AttrNotFound(n) => format!("GPUShader.attr_from_name: attribute {n} not found"),
            Self::BufferTooSmall =>
                "GPUShader.uniform_vector_*: buffer size smaller than required.".into(),
            Self::BadMatrix => "Expected 3x3 or 4x4 matrix".into(),
            Self::BadFloatSeq =>
                "Expected a single float or a sequence of floats of length 1..4, 9 or 16.".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UniformInfo { pub name: String, pub location: i32 }
#[derive(Debug, Clone, PartialEq)]
pub struct AttrInfo { pub name: String, pub location: i32, pub comp_type: String }

/// Stand-in shader record: declared uniforms/attrs/blocks plus bound and
/// uploaded-value state, mirroring the Python-visible behaviour.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GpuShader {
    pub name: String,
    pub is_builtin: bool,
    pub bound: bool,
    freed: bool,
    pub uniforms: Vec<UniformInfo>,
    pub attrs: Vec<AttrInfo>,
    pub uniform_blocks: Vec<String>,
    pub storage_blocks: Vec<String>,
    pub uploaded: Vec<(String, Vec<f32>)>,
}
impl GpuShader {
    pub fn from_builtin(name: &str, config: &str) -> Result<Self, ShaderError> {
        if !CONFIG_ITEMS.contains(&config) {
            return Err(ShaderError::UnknownConfig(config.to_string()));
        }
        let entry = BUILTIN_SHADERS.iter().find(|(n, _, _)| *n == name)
            .ok_or_else(|| ShaderError::UnknownBuiltin(name.to_string()))?;
        let _ = entry;
        Ok(Self { name: name.to_string(), is_builtin: true, ..Self::default() })
    }
    /// `create_from_info(info)`: compile failure surfaces as CompileError.
    pub fn create_from_info(name: &str, compiles: bool) -> Result<Self, ShaderError> {
        if !compiles { return Err(ShaderError::CompileError); }
        Ok(Self { name: name.to_string(), ..Self::default() })
    }
    fn valid(&self) -> Result<(), ShaderError> {
        if self.freed { Err(ShaderError::Freed) } else { Ok(()) }
    }
    pub fn bind(&mut self) -> Result<(), ShaderError> {
        self.valid()?; self.bound = true; Ok(())
    }
    pub fn unbind(&mut self) { self.bound = false; }
    pub fn program(&self) -> i32 { if self.freed { 0 } else { 1 } }
    pub fn shader_name(&self) -> &str { &self.name }
    pub fn uniform_from_name(&self, name: &str) -> Result<i32, ShaderError> {
        self.uniforms.iter().find(|u| u.name == name).map(|u| u.location)
            .ok_or_else(|| ShaderError::UniformNotFound(name.to_string()))
    }
    pub fn uniform_block_from_name(&self, name: &str) -> Result<i32, ShaderError> {
        self.uniform_blocks.iter().position(|b| b == name).map(|i| i as i32)
            .ok_or(ShaderError::UniformBlockNotFound)
    }
    pub fn attr_from_name(&self, name: &str) -> Result<i32, ShaderError> {
        self.attrs.iter().find(|a| a.name == name).map(|a| a.location)
            .ok_or_else(|| ShaderError::AttrNotFound(name.to_string()))
    }
    /// `attrs_info_get()`: (name, comp_type) pairs.
    pub fn attrs_info_get(&self) -> Vec<(String, String)> {
        self.attrs.iter().map(|a| (a.name.clone(), a.comp_type.clone())).collect()
    }
    /// `format_calc()`: vertex format descriptor derived from attributes.
    pub fn format_calc(&self) -> Vec<(String, String)> { self.attrs_info_get() }
    fn record(&mut self, name: &str, values: Vec<f32>) {
        self.uploaded.retain(|(n, _)| n != name);
        self.uploaded.push((name.to_string(), values));
    }
    /// `uniform_float(name, value)`: single float or seq of 1..4, 9, 16.
    pub fn uniform_float(&mut self, name: &str, values: &[f32]) -> Result<(), ShaderError> {
        self.valid()?;
        match values.len() {
            1 | 2 | 3 | 4 | 9 | 16 => { self.record(name, values.to_vec()); Ok(()) }
            _ => Err(ShaderError::BadFloatSeq),
        }
    }
    pub fn uniform_int(&mut self, name: &str, values: &[i32]) -> Result<(), ShaderError> {
        self.valid()?;
        match values.len() {
            1 | 2 | 3 | 4 => {
                self.record(name, values.iter().map(|v| *v as f32).collect()); Ok(())
            }
            _ => Err(ShaderError::BadFloatSeq),
        }
    }
    pub fn uniform_bool(&mut self, name: &str, values: &[bool]) -> Result<(), ShaderError> {
        self.valid()?;
        self.record(name, values.iter().map(|v| if *v { 1.0 } else { 0.0 }).collect());
        Ok(())
    }
    /// `uniform_vector_float(location, buffer, count)`: buffer must hold
    /// at least `count` vec4s.
    pub fn uniform_vector_float(&mut self, location: i32, buffer: &[f32], count: usize)
        -> Result<(), ShaderError>
    {
        self.valid()?;
        if buffer.len() < count * 4 { return Err(ShaderError::BufferTooSmall); }
        self.record(&format!("loc{location}"), buffer[..count * 4].to_vec());
        Ok(())
    }
    pub fn uniform_vector_int(&mut self, location: i32, buffer: &[i32], count: usize)
        -> Result<(), ShaderError>
    {
        self.valid()?;
        if buffer.len() < count * 4 { return Err(ShaderError::BufferTooSmall); }
        self.record(&format!("loc{location}"),
                    buffer[..count * 4].iter().map(|v| *v as f32).collect());
        Ok(())
    }
    /// Matrix uniforms accept 3x3 (9) or 4x4 (16) flattened values.
    pub fn uniform_matrix(&mut self, name: &str, values: &[f32]) -> Result<(), ShaderError> {
        match values.len() {
            9 | 16 => { self.record(name, values.to_vec()); Ok(()) }
            _ => Err(ShaderError::BadMatrix),
        }
    }
    pub fn uniform_sampler(&mut self, name: &str, texture_id: u64) -> Result<(), ShaderError> {
        self.valid()?; self.record(name, vec![texture_id as f32]); Ok(())
    }
    pub fn image(&mut self, name: &str, texture_id: u64) -> Result<(), ShaderError> {
        self.uniform_sampler(name, texture_id)
    }
    pub fn uniform_block(&mut self, name: &str, _ubo_id: u64) -> Result<(), ShaderError> {
        self.valid()?;
        if self.uniform_blocks.iter().any(|b| b == name) { Ok(()) }
        else { Err(ShaderError::UniformBlockNotFound) }
    }
    pub fn storage_block(&mut self, name: &str, _ssbo_id: u64) -> Result<(), ShaderError> {
        self.valid()?;
        if self.storage_blocks.iter().any(|b| b == name) { Ok(()) }
        else { Err(ShaderError::StorageBlockNotFound) }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn builtin_and_config() {
        assert_eq!(BUILTIN_SHADERS.len(), 12);
        assert!(GpuShader::from_builtin("UNIFORM_COLOR", "CLIPPED").is_ok());
        assert!(GpuShader::from_builtin("NOPE", "DEFAULT").is_err());
        assert!(is_polyline_builtin("POLYLINE_FLAT_COLOR"));
    }
    #[test] fn uniform_validation() {
        let mut s = GpuShader::from_builtin("UNIFORM_COLOR", "DEFAULT").unwrap();
        assert!(s.uniform_float("color", &[1.0, 0.0, 0.0, 1.0]).is_ok());
        assert_eq!(s.uniform_float("color", &[0.0; 5]), Err(ShaderError::BadFloatSeq));
        assert_eq!(s.uniform_vector_float(0, &[0.0; 3], 1), Err(ShaderError::BufferTooSmall));
        assert_eq!(s.uniform_block("x", 1), Err(ShaderError::UniformBlockNotFound));
    }
}

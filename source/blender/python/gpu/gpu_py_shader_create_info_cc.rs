//! `GPUShaderCreateInfo`/`GPUStageInterfaceInfo` types.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_shader_create_info.cc";
pub const ORIGINAL_LINES: u32 = 1629;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPUShaderCreateInfo construction in the GPU module)";

pub const CREATE_INFO_TYPE_NAME: &str = "GPUShaderCreateInfo";
pub const STAGE_INTERFACE_TYPE_NAME: &str = "GPUStageInterfaceInfo";
pub const INTERFACE_METHODS: &[&str] = &["smooth", "flat", "no_perspective"];
pub const CREATE_INFO_METHODS: &[&str] = &[
    "vertex_in", "vertex_out", "depth_write", "fragment_out", "uniform_buf",
    "storage_buf", "image", "sampler", "push_constant", "vertex_source",
    "fragment_source", "compute_source", "typedef_source", "define",
    "local_group_size",
];
/// Push-constant size cap noted upstream (`VULKAN_LIMIT`).
pub const VULKAN_LIMIT: usize = 128;
pub const ATTR_TYPE_ITEMS: &[&str] = &[
    "FLOAT", "VEC2", "VEC3", "VEC4", "MAT3", "MAT4", "UINT", "UVEC2",
    "UVEC3", "UVEC4", "INT", "IVEC2", "IVEC3", "IVEC4", "BOOL",
];
pub const IMAGE_TYPE_ITEMS: &[&str] = &[
    "FLOAT_BUFFER", "FLOAT_1D", "FLOAT_1D_ARRAY", "FLOAT_2D",
    "FLOAT_2D_ARRAY", "FLOAT_3D", "FLOAT_CUBE", "FLOAT_CUBE_ARRAY",
    "INT_BUFFER", "INT_1D", "INT_1D_ARRAY", "INT_2D", "INT_2D_ARRAY",
    "INT_3D", "INT_CUBE", "INT_CUBE_ARRAY", "INT_2D_ATOMIC",
    "INT_2D_ARRAY_ATOMIC", "INT_3D_ATOMIC", "UINT_BUFFER", "UINT_1D",
    "UINT_1D_ARRAY", "UINT_2D", "UINT_2D_ARRAY", "UINT_3D", "UINT_CUBE",
    "UINT_CUBE_ARRAY", "UINT_2D_ATOMIC", "UINT_2D_ARRAY_ATOMIC",
    "UINT_3D_ATOMIC", "SHADOW_2D", "SHADOW_2D_ARRAY", "SHADOW_CUBE",
    "SHADOW_CUBE_ARRAY", "DEPTH_2D", "DEPTH_2D_ARRAY", "DEPTH_CUBE",
    "DEPTH_CUBE_ARRAY",
];
pub const DUAL_BLEND_ITEMS: &[&str] = &["NONE", "SRC_0", "SRC_1"];
pub const DEPTH_WRITE_ITEMS: &[&str] = &["UNCHANGED", "ANY", "GREATER", "LESS"];

/// Byte size of one push-constant / attribute type (`constant_type_size`).
pub fn constant_type_size(type_name: &str) -> Option<usize> {
    Some(match type_name {
        "FLOAT" | "UINT" | "INT" | "BOOL" => 4,
        "VEC2" | "UVEC2" | "IVEC2" => 8,
        "VEC3" | "UVEC3" | "IVEC3" => 12,
        "VEC4" | "UVEC4" | "IVEC4" => 16,
        "MAT3" => 36,
        "MAT4" => 64,
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum CreateInfoError {
    InvalidType(String), InvalidImageType(String), InvalidDepthWrite(String),
    InvalidDualBlend(String), ExpectedString, ConstantsTooLarge(usize),
    NoKeywords, NoArgsOrKeywords,
}
impl CreateInfoError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidType(t) => format!("invalid type: {t}"),
            Self::InvalidImageType(t) => format!("invalid image type: {t}"),
            Self::InvalidDepthWrite(t) => format!("invalid depth_write: {t}"),
            Self::InvalidDualBlend(t) => format!("invalid blend: {t}"),
            Self::ExpectedString => "expected a string".into(),
            Self::ConstantsTooLarge(n) =>
                format!("push constants total {n} exceeds limit {VULKAN_LIMIT}"),
            Self::NoKeywords => "no keywords are expected".into(),
            Self::NoArgsOrKeywords => "no args or keywords are expected".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation { Smooth, Flat, NoPerspective }
#[derive(Debug, Clone, PartialEq)]
pub struct InterfaceVar {
    pub interpolation: Interpolation, pub type_name: String, pub name: String,
}
/// `GPUStageInterfaceInfo(name)` with smooth/flat/no_perspective vars.
#[derive(Debug, Clone, PartialEq)]
pub struct StageInterfaceInfo { pub name: String, pub vars: Vec<InterfaceVar> }
impl StageInterfaceInfo {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), vars: Vec::new() } }
    fn add(&mut self, interp: Interpolation, type_name: &str, name: &str)
        -> Result<(), CreateInfoError>
    {
        if !ATTR_TYPE_ITEMS.contains(&type_name) {
            return Err(CreateInfoError::InvalidType(type_name.to_string()));
        }
        self.vars.push(InterfaceVar {
            interpolation: interp, type_name: type_name.to_string(),
            name: name.to_string(),
        });
        Ok(())
    }
    pub fn smooth(&mut self, t: &str, n: &str) -> Result<(), CreateInfoError> {
        self.add(Interpolation::Smooth, t, n)
    }
    pub fn flat(&mut self, t: &str, n: &str) -> Result<(), CreateInfoError> {
        self.add(Interpolation::Flat, t, n)
    }
    pub fn no_perspective(&mut self, t: &str, n: &str) -> Result<(), CreateInfoError> {
        self.add(Interpolation::NoPerspective, t, n)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlotVar { pub slot: i32, pub type_name: String, pub name: String }
#[derive(Debug, Clone, PartialEq)]
pub struct FragmentOut {
    pub slot: i32, pub type_name: String, pub name: String, pub blend: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ImageVar {
    pub slot: i32, pub format: String, pub type_name: String,
    pub name: String, pub qualifiers: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct PushConstant { pub type_name: String, pub name: String, pub size: usize }

/// `GPUShaderCreateInfo(name)` builder record. Sources and referenced
/// strings are kept alive, mirroring `USE_GPU_PY_REFERENCES`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShaderCreateInfo {
    pub name: String,
    pub vertex_in: Vec<SlotVar>,
    pub vertex_out: Vec<StageInterfaceInfo>,
    pub depth_write: String,
    pub fragment_out: Vec<FragmentOut>,
    pub uniform_buf: Vec<SlotVar>,
    pub storage_buf: Vec<SlotVar>,
    pub image: Vec<ImageVar>,
    pub sampler: Vec<SlotVar>,
    pub push_constants: Vec<PushConstant>,
    pub constants_total_size: usize,
    pub vertex_source: Option<String>,
    pub fragment_source: Option<String>,
    pub compute_source: Option<String>,
    pub typedef_source: Option<String>,
    pub defines: Vec<(String, String)>,
    pub local_group_size: Option<(i32, i32, i32)>,
    pub references: Vec<String>,
}
impl ShaderCreateInfo {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), depth_write: "UNCHANGED".to_string(),
               ..Self::default() }
    }
    fn slot_var(slot: i32, type_name: &str, name: &str) -> SlotVar {
        SlotVar { slot, type_name: type_name.to_string(), name: name.to_string() }
    }
    pub fn vertex_in(&mut self, slot: i32, type_name: &str, name: &str)
        -> Result<(), CreateInfoError>
    {
        if !ATTR_TYPE_ITEMS.contains(&type_name) {
            return Err(CreateInfoError::InvalidType(type_name.to_string()));
        }
        self.vertex_in.push(Self::slot_var(slot, type_name, name)); Ok(())
    }
    pub fn vertex_out(&mut self, interface: StageInterfaceInfo) {
        self.vertex_out.push(interface);
    }
    pub fn depth_write(&mut self, value: &str) -> Result<(), CreateInfoError> {
        if !DEPTH_WRITE_ITEMS.contains(&value) {
            return Err(CreateInfoError::InvalidDepthWrite(value.to_string()));
        }
        self.depth_write = value.to_string(); Ok(())
    }
    pub fn fragment_out(&mut self, slot: i32, type_name: &str, name: &str, blend: &str)
        -> Result<(), CreateInfoError>
    {
        if !DUAL_BLEND_ITEMS.contains(&blend) {
            return Err(CreateInfoError::InvalidDualBlend(blend.to_string()));
        }
        self.fragment_out.push(FragmentOut {
            slot, type_name: type_name.to_string(), name: name.to_string(),
            blend: blend.to_string(),
        });
        Ok(())
    }
    pub fn uniform_buf(&mut self, slot: i32, type_name: &str, name: &str) {
        self.uniform_buf.push(Self::slot_var(slot, type_name, name));
    }
    pub fn storage_buf(&mut self, slot: i32, type_name: &str, name: &str, _qualifiers: &str) {
        self.storage_buf.push(Self::slot_var(slot, type_name, name));
    }
    pub fn image(&mut self, slot: i32, format: &str, type_name: &str, name: &str,
                 qualifiers: &str) -> Result<(), CreateInfoError>
    {
        if !IMAGE_TYPE_ITEMS.contains(&type_name) {
            return Err(CreateInfoError::InvalidImageType(type_name.to_string()));
        }
        self.image.push(ImageVar {
            slot, format: format.to_string(), type_name: type_name.to_string(),
            name: name.to_string(), qualifiers: qualifiers.to_string(),
        });
        Ok(())
    }
    pub fn sampler(&mut self, slot: i32, type_name: &str, name: &str)
        -> Result<(), CreateInfoError>
    {
        if !IMAGE_TYPE_ITEMS.contains(&type_name) {
            return Err(CreateInfoError::InvalidImageType(type_name.to_string()));
        }
        self.sampler.push(Self::slot_var(slot, type_name, name)); Ok(())
    }
    /// `push_constant(type, name, size=1)`; total tracked against the cap.
    pub fn push_constant(&mut self, type_name: &str, name: &str, array_size: usize)
        -> Result<(), CreateInfoError>
    {
        let unit = constant_type_size(type_name)
            .ok_or_else(|| CreateInfoError::InvalidType(type_name.to_string()))?;
        let size = unit * array_size.max(1);
        let total = self.constants_total_size + size;
        if total > VULKAN_LIMIT {
            return Err(CreateInfoError::ConstantsTooLarge(total));
        }
        self.constants_total_size = total;
        self.push_constants.push(PushConstant {
            type_name: type_name.to_string(), name: name.to_string(), size,
        });
        Ok(())
    }
    /// `constants_calc_size`: recomputed total of declared constants.
    pub fn constants_calc_size(&self) -> usize {
        self.push_constants.iter().map(|c| c.size).sum()
    }
    pub fn vertex_source(&mut self, src: &str) {
        self.vertex_source = Some(src.to_string());
        self.references.push(src.to_string());
    }
    pub fn fragment_source(&mut self, src: &str) {
        self.fragment_source = Some(src.to_string());
        self.references.push(src.to_string());
    }
    pub fn compute_source(&mut self, src: &str) {
        self.compute_source = Some(src.to_string());
        self.references.push(src.to_string());
    }
    pub fn typedef_source(&mut self, src: &str) {
        self.typedef_source = Some(src.to_string());
        self.references.push(src.to_string());
    }
    pub fn define(&mut self, name: &str, value: &str) {
        self.defines.push((name.to_string(), value.to_string()));
    }
    pub fn local_group_size(&mut self, x: i32, y: i32, z: i32) {
        self.local_group_size = Some((x, y, z));
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn builder_and_limits() {
        let mut info = ShaderCreateInfo::new("test");
        info.vertex_in(0, "VEC3", "pos").unwrap();
        assert!(info.vertex_in(1, "NOPE", "x").is_err());
        info.depth_write("LESS").unwrap();
        assert!(info.depth_write("SIDEWAYS").is_err());
        info.push_constant("MAT4", "mvp", 1).unwrap();
        info.push_constant("MAT4", "model", 1).unwrap();
        assert_eq!(info.constants_calc_size(), 128);
        assert!(info.push_constant("FLOAT", "extra", 1).is_err());
        let mut iface = StageInterfaceInfo::new("iface");
        iface.smooth("VEC4", "color").unwrap();
        iface.flat("INT", "id").unwrap();
        info.vertex_out(iface);
        assert_eq!(info.vertex_out[0].vars.len(), 2);
    }
    #[test] fn type_tables() {
        assert_eq!(ATTR_TYPE_ITEMS.len(), 15);
        assert_eq!(IMAGE_TYPE_ITEMS.len(), 38);
        assert_eq!(constant_type_size("VEC3"), Some(12));
    }
}

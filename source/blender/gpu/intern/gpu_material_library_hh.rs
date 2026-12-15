//! Material shader library declarations: parsed library functions with
//! parameter types/qualifiers, lookup by name, and tracking which library
//! sources a generated shader pulls in.
//!
//! Function bodies are own-word descriptor strings, not copied GLSL.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_material_library.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: library GLSL sources are descriptor strings; parsing lives with the dependency unit";

use std::collections::{BTreeSet, HashMap};

pub const MAX_FUNCTION_NAME: usize = 64;
pub const MAX_PARAMETER: usize = 45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionQual { In, Out, InOut }
impl FunctionQual {
    pub fn descriptor(self) -> &'static str {
        match self { Self::In => "in", Self::Out => "out", Self::InOut => "inout" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuType { None, Float, Vec2, Vec3, Vec4, Mat3, Mat4, Int, Bool, Closure }
impl GpuType {
    pub fn descriptor(self) -> &'static str {
        match self { Self::None => "void", Self::Float => "float", Self::Vec2 => "vec2",
            Self::Vec3 => "vec3", Self::Vec4 => "vec4", Self::Mat3 => "mat3",
            Self::Mat4 => "mat4", Self::Int => "int", Self::Bool => "bool",
            Self::Closure => "closure" }
    }
}

#[derive(Clone, Debug)]
pub struct GpuFunction {
    pub name: String,
    pub param_types: Vec<GpuType>,
    pub param_quals: Vec<FunctionQual>,
    pub source: String,
    pub library: String,
}
impl GpuFunction {
    pub fn new(name: &str, library: &str) -> Self {
        Self { name: name.chars().take(MAX_FUNCTION_NAME - 1).collect(),
            param_types: Vec::new(), param_quals: Vec::new(),
            source: String::new(), library: library.into() }
    }
    pub fn add_param(&mut self, ty: GpuType, qual: FunctionQual) -> bool {
        if self.param_types.len() >= MAX_PARAMETER { return false; }
        self.param_types.push(ty);
        self.param_quals.push(qual);
        true
    }
    pub fn total_params(&self) -> usize { self.param_types.len() }
    pub fn signature_descriptor(&self) -> String {
        let params: Vec<String> = self.param_types.iter().zip(&self.param_quals)
            .enumerate()
            .map(|(i, (ty, qual))| format!("{} {} p{i}", qual.descriptor(), ty.descriptor()))
            .collect();
        format!("{}({})", self.name, params.join(", "))
    }
}

#[derive(Debug, Default)]
pub struct MaterialLibrary {
    functions: HashMap<String, GpuFunction>,
}
impl MaterialLibrary {
    pub fn new() -> Self { Self::default() }
    pub fn register(&mut self, function: GpuFunction) {
        self.functions.insert(function.name.clone(), function);
    }
    pub fn get_function(&self, name: &str) -> Option<&GpuFunction> {
        self.functions.get(name)
    }
    /// Mark the library providing `name` as used; returns false when the
    /// function is unknown.
    pub fn use_function(&self, used_libraries: &mut BTreeSet<String>, name: &str) -> bool {
        match self.functions.get(name) {
            Some(function) => {
                used_libraries.insert(function.library.clone());
                true
            }
            None => false,
        }
    }
    pub fn function_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.functions.keys().cloned().collect();
        names.sort();
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_and_use_tracking() {
        let mut library = MaterialLibrary::new();
        let mut function = GpuFunction::new("node_math_add", "gpu_shader_material_math");
        assert!(function.add_param(GpuType::Float, FunctionQual::In));
        assert!(function.add_param(GpuType::Float, FunctionQual::Out));
        library.register(function);
        assert_eq!(library.get_function("node_math_add").unwrap().total_params(), 2);
        let mut used = BTreeSet::new();
        assert!(library.use_function(&mut used, "node_math_add"));
        assert!(!library.use_function(&mut used, "missing"));
        assert_eq!(used.len(), 1);
    }
}

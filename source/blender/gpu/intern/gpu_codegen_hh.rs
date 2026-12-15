//! Declarations for material shader code generation: the create-info with
//! its owned name buffer, and the codegen driver interface.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_codegen.hh";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: shader create-info base type is a stand-in descriptor";

pub const MAX_SAFE_ATTR_NAME: usize = 31;
pub const MAX_ATTRS: usize = 16;
pub const SAMPLER_NAME_LEN: usize = 32;

#[derive(Clone, Debug, Default)]
pub struct NameBuffer {
    pub attr_names: Vec<String>,
    pub var_names: Vec<String>,
    pub sampler_names: Vec<[u8; SAMPLER_NAME_LEN]>,
}
impl NameBuffer {
    pub fn append_sampler_name(&mut self, name: &str) -> usize {
        let mut slot = [0u8; SAMPLER_NAME_LEN];
        let bytes = name.as_bytes();
        let len = bytes.len().min(SAMPLER_NAME_LEN - 1);
        slot[..len].copy_from_slice(&bytes[..len]);
        self.sampler_names.push(slot);
        self.sampler_names.len() - 1
    }
    pub fn sampler_name(&self, index: usize) -> Option<String> {
        let slot = self.sampler_names.get(index)?;
        let end = slot.iter().position(|b| *b == 0).unwrap_or(slot.len());
        Some(String::from_utf8_lossy(&slot[..end]).into_owned())
    }
    pub fn set_attr_name(&mut self, index: usize, name: &str) -> bool {
        if index >= MAX_ATTRS { return false; }
        if self.attr_names.len() <= index { self.attr_names.resize(index + 1, String::new()); }
        self.attr_names[index] = name.chars().take(MAX_SAFE_ATTR_NAME).collect();
        true
    }
    pub fn set_var_name(&mut self, index: usize, name: &str) -> bool {
        if index >= MAX_ATTRS { return false; }
        if self.var_names.len() <= index { self.var_names.resize(index + 1, String::new()); }
        self.var_names[index] = name.chars().take(7).collect();
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct StageInterface {
    pub name: String, pub instance: String, pub fields: Vec<(String, String)>,
}
impl StageInterface {
    pub fn new(name: &str, instance: &str) -> Self {
        Self { name: name.into(), instance: instance.into(), fields: Vec::new() }
    }
    pub fn descriptor(&self) -> String {
        let fields: Vec<String> = self.fields.iter()
            .map(|(ty, name)| format!("{ty} {name};")).collect();
        format!("interface {} {{ {} }} {};", self.name, fields.join(" "), self.instance)
    }
}

#[derive(Clone, Debug)]
pub struct CodegenCreateInfo {
    pub name: String,
    pub interface_generated: Option<StageInterface>,
    pub name_buffer: NameBuffer,
    pub defines: Vec<(String, String)>,
    pub sources: Vec<String>,
}
impl CodegenCreateInfo {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), interface_generated: None,
            name_buffer: NameBuffer::default(), defines: Vec::new(), sources: Vec::new() }
    }
    pub fn add_define(&mut self, key: &str, value: &str) {
        if let Some(slot) = self.defines.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value.into();
        } else { self.defines.push((key.into(), value.into())); }
    }
    pub fn descriptor(&self) -> String {
        let mut out = format!("shader {}\n", self.name);
        for (k, v) in &self.defines { out.push_str(&format!("#define {k} {v}\n")); }
        if let Some(iface) = &self.interface_generated {
            out.push_str(&iface.descriptor()); out.push('\n');
        }
        for src in &self.sources { out.push_str(src); out.push('\n'); }
        out
    }
}

pub trait CodegenDriver {
    fn generate_graphs(&mut self);
    fn generate_material_props(&mut self);
    fn generate_uniform_buffer(&mut self);
    fn generate_attribs(&mut self);
    fn generate_resources(&mut self);
    fn extract_uniform_list(&mut self);
    fn sort_uniform_inputs(&mut self);
    fn hash_get(&self) -> u32;
    fn should_optimize_heuristic(&self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampler_names_truncate_and_round_trip() {
        let mut buf = NameBuffer::default();
        let i = buf.append_sampler_name("a_very_long_sampler_name_that_overflows");
        assert_eq!(buf.sampler_name(i).unwrap().len(), SAMPLER_NAME_LEN - 1);
        assert!(!buf.set_attr_name(MAX_ATTRS, "x"));
        assert!(buf.set_attr_name(0, "position"));
    }
    #[test]
    fn descriptor_includes_defines() {
        let mut info = CodegenCreateInfo::new("mat");
        info.add_define("USE_A", "1");
        info.add_define("USE_A", "0");
        assert!(info.descriptor().contains("#define USE_A 0"));
    }
}

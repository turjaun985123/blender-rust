//! Finalising shader descriptors: slot assignment, overlap checks, merge validation and the info registry.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_create_info.cc";
pub const ORIGINAL_LINES: u32 = 965;
pub const STATUS: &str = "written-partial: registration of the full baked info catalogue and backend-specific slot limits are descriptor tables, not the complete registry";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BindType { UniformBuffer, StorageBuffer, Sampler, Image, AccelerationStructure }
impl BindType {
    pub fn guard_prefix(&self) -> &'static str {
        match self { Self::UniformBuffer => "UBO", Self::StorageBuffer => "SSBO",
            Self::Sampler => "SAMPLER", Self::Image => "IMAGE",
            Self::AccelerationStructure => "TLAS" }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    pub bind_type: BindType, pub slot: i32, pub name: String,
    pub format: String, pub is_array: bool,
}
impl Resource {
    pub fn new(bind_type: BindType, slot: i32, name: &str) -> Self {
        Self { bind_type, slot, name: name.into(), format: String::new(), is_array: false }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StageInterface {
    pub name: String,
    pub inputs: Vec<(String, String)>,  // (type, name)
    pub outputs: Vec<(String, String)>,
    pub has_flat: bool, pub has_no_perspective: bool,
}
impl StageInterface {
    /// Vulkan-style interfaces reject interpolation qualifiers that have no
    /// direct equivalent in the shared descriptor model.
    pub fn is_vulkan_compatible(&self) -> bool { !self.has_no_perspective }
}
#[derive(Clone, Debug, Default)]
pub struct ShaderCreateInfo {
    pub name: String,
    pub resources: Vec<Resource>,
    pub vertex_attributes: Vec<(String, String)>,
    pub interfaces: Vec<StageInterface>,
    pub defines: Vec<(String, String)>,
    pub typedef_sources: Vec<String>,
    pub vertex_source: String, pub fragment_source: String, pub compute_source: String,
    pub merged: Vec<String>,
    pub finalized: bool,
}
impl ShaderCreateInfo {
    pub fn new(name: &str) -> Self { Self { name: name.into(), ..Self::default() } }
    pub fn is_vulkan_compatible(&self) -> bool {
        self.interfaces.iter().all(|i| i.is_vulkan_compatible())
    }
    pub fn resource_guard_defines(&self) -> String {
        self.resources.iter().map(|r| format!(
            "#define {}_SLOT_{} {}\n", r.bind_type.guard_prefix(),
            r.name.to_uppercase(), r.slot)).collect()
    }
    pub fn iface_guard_defines(&self) -> String {
        self.interfaces.iter().map(|i| format!(
            "#define IFACE_{} 1\n", i.name.to_uppercase())).collect()
    }
    /// Assign the next free slot of the resource's bind type when the slot
    /// was left automatic (-1), keeping explicit slots untouched.
    pub fn set_resource_slot(&mut self, index: usize) {
        if index >= self.resources.len() { return; }
        if self.resources[index].slot >= 0 { return; }
        let kind = self.resources[index].bind_type;
        let used: Vec<i32> = self.resources.iter()
            .filter(|r| r.bind_type == kind && r.slot >= 0).map(|r| r.slot).collect();
        let mut slot = 0;
        while used.contains(&slot) { slot += 1; }
        self.resources[index].slot = slot;
    }
    pub fn assert_no_overlap(&self, other: &ShaderCreateInfo) -> Result<(), String> {
        for a in &self.resources {
            for b in &other.resources {
                if a.bind_type == b.bind_type && a.slot >= 0 && a.slot == b.slot
                    && a.name != b.name {
                    return Err(format!("slot {} of {:?} used by both {} and {}",
                        a.slot, a.bind_type, a.name, b.name));
                }
            }
        }
        Ok(())
    }
    pub fn validate_merge(&self, other: &ShaderCreateInfo) -> Result<(), String> {
        self.assert_no_overlap(other)?;
        if !self.compute_source.is_empty() && !other.vertex_source.is_empty() {
            return Err("cannot merge compute and graphics stages".into());
        }
        Ok(())
    }
    pub fn validate_vertex_attributes(&self, other: Option<&ShaderCreateInfo>) -> Result<(), String> {
        let mut seen: Vec<&str> = Vec::new();
        let mut check = |attrs: &[(String, String)]| -> Result<(), String> {
            for (_, name) in attrs {
                if seen.contains(&name.as_str()) {
                    return Err(format!("duplicate vertex attribute {name}"));
                }
                seen.push(name.as_str());
            }
            Ok(())
        };
        check(&self.vertex_attributes)?;
        if let Some(o) = other { check(&o.vertex_attributes)?; }
        Ok(())
    }
    pub fn merge(&mut self, other: ShaderCreateInfo) -> Result<(), String> {
        self.validate_merge(&other)?;
        self.merged.push(other.name.clone());
        self.resources.extend(other.resources);
        self.vertex_attributes.extend(other.vertex_attributes);
        self.interfaces.extend(other.interfaces);
        self.defines.extend(other.defines);
        if self.vertex_source.is_empty() { self.vertex_source = other.vertex_source; }
        if self.fragment_source.is_empty() { self.fragment_source = other.fragment_source; }
        if self.compute_source.is_empty() { self.compute_source = other.compute_source; }
        Ok(())
    }
    pub fn finalize(&mut self) {
        for i in 0..self.resources.len() { self.set_resource_slot(i); }
        self.finalized = true;
    }
    pub fn check_error(&self) -> Option<String> {
        if self.name.is_empty() { return Some("unnamed shader create info".into()); }
        let has_stage = !self.vertex_source.is_empty()
            || !self.fragment_source.is_empty() || !self.compute_source.is_empty()
            || !self.merged.is_empty();
        if !has_stage { return Some(format!("{} has no stage source", self.name)); }
        if let Err(e) = self.validate_vertex_attributes(None) { return Some(e); }
        let mut names: Vec<&str> = Vec::new();
        for r in &self.resources {
            if names.contains(&r.name.as_str()) {
                return Some(format!("duplicate resource {}", r.name));
            }
            names.push(&r.name);
        }
        None
    }
    pub fn resources_of(&self, kind: BindType) -> Vec<&Resource> {
        self.resources.iter().filter(|r| r.bind_type == kind).collect()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action { CompileInfo(String), RegisterInfo(String) }
#[derive(Debug, Default)]
pub struct CreateInfoRegistry {
    infos: HashMap<String, ShaderCreateInfo>,
    pub actions: Vec<Action>,
}
impl CreateInfoRegistry {
    /// Registration groups mirror the catalogue families; each entry is a
    /// descriptor placeholder a baked table would supply in full.
    pub fn init_with_groups(&mut self, groups: &[(&str, &[&str])]) {
        for (group, names) in groups {
            for name in *names {
                let mut info = ShaderCreateInfo::new(name);
                info.merged.push((*group).to_string());
                info.vertex_source = "descriptor".into();
                self.actions.push(Action::RegisterInfo((*name).to_string()));
                self.infos.insert((*name).to_string(), info);
            }
        }
    }
    pub fn exit(&mut self) { self.infos.clear(); }
    pub fn get(&self, name: &str) -> Option<&ShaderCreateInfo> { self.infos.get(name) }
    pub fn compile_all(&mut self, name_starts_with: Option<&str>) -> usize {
        let mut names: Vec<String> = self.infos.keys()
            .filter(|n| name_starts_with.is_none_or(|p| n.starts_with(p)))
            .cloned().collect();
        names.sort();
        for n in &names { self.actions.push(Action::CompileInfo(n.clone())); }
        names.len()
    }
    pub fn len(&self) -> usize { self.infos.len() }
    pub fn is_empty(&self) -> bool { self.infos.is_empty() }
}
pub const INFO_GROUPS: &[&str] = &["compositor", "draw", "eevee", "overlay",
    "image", "gpencil", "workbench", "gpu", "ocio", "osd"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn slots_auto_assign_without_collision() {
        let mut info = ShaderCreateInfo::new("demo");
        info.vertex_source = "descriptor".into();
        info.resources.push(Resource::new(BindType::Sampler, 0, "tex_a"));
        info.resources.push(Resource::new(BindType::Sampler, -1, "tex_b"));
        info.resources.push(Resource::new(BindType::UniformBuffer, -1, "ubo"));
        info.finalize();
        assert_eq!(info.resources[1].slot, 1);
        assert_eq!(info.resources[2].slot, 0);
        assert!(info.check_error().is_none());
    }
    #[test] fn overlap_and_merge_validation() {
        let mut a = ShaderCreateInfo::new("a");
        a.resources.push(Resource::new(BindType::Sampler, 0, "x"));
        let mut b = ShaderCreateInfo::new("b");
        b.resources.push(Resource::new(BindType::Sampler, 0, "y"));
        assert!(a.validate_merge(&b).is_err());
        b.resources[0].slot = 1;
        assert!(a.merge(b).is_ok());
    }
    #[test] fn registry_filter() {
        let mut r = CreateInfoRegistry::default();
        r.init_with_groups(&[("gpu", &["gpu_a", "gpu_b"]), ("draw", &["draw_a"])]);
        assert_eq!(r.compile_all(Some("gpu_")), 2);
        assert!(r.get("draw_a").is_some());
    }
}


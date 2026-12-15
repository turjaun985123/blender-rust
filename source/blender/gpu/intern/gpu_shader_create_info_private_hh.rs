//! Private registry entry points for shader create infos.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_create_info_private.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";


use std::collections::HashMap;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateInfoHandle { pub name: String, pub registered: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action { Init, Exit, CompileAll(Option<String>) }

/// Registry behind the private init/exit/get/compile-all entry points.
/// Runtime-created infos are deliberately not registered and not findable.
#[derive(Debug, Default)]
pub struct CreateInfoPrivate {
    infos: HashMap<String, CreateInfoHandle>,
    pub actions: Vec<Action>,
    initialized: bool,
}
impl CreateInfoPrivate {
    pub fn init(&mut self) {
        self.initialized = true;
        self.actions.push(Action::Init);
    }
    pub fn exit(&mut self) {
        self.infos.clear();
        self.initialized = false;
        self.actions.push(Action::Exit);
    }
    pub fn is_initialized(&self) -> bool { self.initialized }
    pub fn register(&mut self, name: &str) {
        self.infos.insert(name.to_string(),
            CreateInfoHandle { name: name.to_string(), registered: true });
    }
    pub fn get(&self, name: &str) -> Option<&CreateInfoHandle> {
        if !self.initialized { return None; }
        self.infos.get(name)
    }
    /// Compile every registered info, optionally only those whose name
    /// starts with the filter. Returns how many were selected.
    pub fn compile_all(&mut self, name_starts_with_filter: Option<&str>) -> usize {
        self.actions.push(Action::CompileAll(name_starts_with_filter.map(str::to_string)));
        self.infos.keys()
            .filter(|n| name_starts_with_filter.is_none_or(|p| n.starts_with(p)))
            .count()
    }
    pub fn len(&self) -> usize { self.infos.len() }
    pub fn is_empty(&self) -> bool { self.infos.is_empty() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lifecycle() {
        let mut r = CreateInfoPrivate::default();
        r.register("gpu_a");
        assert!(r.get("gpu_a").is_none()); // not initialized yet
        r.init();
        assert!(r.get("gpu_a").is_some());
        assert_eq!(r.compile_all(Some("gpu_")), 1);
        assert_eq!(r.compile_all(Some("draw_")), 0);
        r.exit();
        assert!(r.is_empty());
    }
}


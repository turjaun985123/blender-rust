//! Conversion of upstream Blender file `intern/ghost/GHOST_Xr-api.hh`.
//!
//! Free-function XR API surface over a stand-in context registry; every upstream entry point present, calls recorded.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_Xr-api.hh";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XrActionSet { pub name: String, pub customdata: u64, pub actions: BTreeMap<String, u64>, pub bindings: Vec<(String, String)> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XrContext {
    pub id: u64, pub binding_candidates: Vec<i32>, pub context_flag: u32,
    pub session_running: bool, pub runtime_name: String, pub needs_upside_down: bool,
    pub action_sets: BTreeMap<String, XrActionSet>, pub attached: bool,
    pub controller_models: BTreeMap<String, bool>, pub actions_log: Vec<String>,
    pub error_handler_customdata: u64, pub has_bind_funcs: bool, pub has_draw_view_fn: bool,
    pub has_passthrough_fns: bool, pub haptics: Vec<(String, String, String)>,
}
impl XrContext {
    pub fn new(id: u64, candidates: Vec<i32>, flag: u32) -> Self {
        Self { id, binding_candidates: candidates, context_flag: flag, session_running: false,
            runtime_name: String::new(), needs_upside_down: false, action_sets: BTreeMap::new(),
            attached: false, controller_models: BTreeMap::new(), actions_log: Vec::new(),
            error_handler_customdata: 0, has_bind_funcs: false, has_draw_view_fn: false,
            has_passthrough_fns: false, haptics: Vec::new() }
    }
}
#[derive(Clone, Debug, Default)]
pub struct XrApi { pub contexts: BTreeMap<u64, XrContext>, next_id: u64, pub error_handler_customdata: u64, pub has_error_handler: bool }
impl XrApi {
    pub fn new() -> Self { Self::default() }
    pub fn error_handler(&mut self, has_handler: bool, customdata: u64) { self.has_error_handler = has_handler; self.error_handler_customdata = customdata; }
    pub fn context_create(&mut self, candidates: Vec<i32>, flag: u32) -> u64 {
        self.next_id += 1; let id = self.next_id;
        self.contexts.insert(id, XrContext::new(id, candidates, flag)); id
    }
    pub fn context_destroy(&mut self, id: u64) { self.contexts.remove(&id); }
    fn ctx(&mut self, id: u64) -> Option<&mut XrContext> { self.contexts.get_mut(&id) }
    pub fn graphics_context_bind_funcs(&mut self, id: u64) { if let Some(c) = self.ctx(id) { c.has_bind_funcs = true; c.actions_log.push("bind_funcs".into()); } }
    pub fn draw_view_func(&mut self, id: u64) { if let Some(c) = self.ctx(id) { c.has_draw_view_fn = true; } }
    pub fn passthrough_enabled_func(&mut self, id: u64) { if let Some(c) = self.ctx(id) { c.has_passthrough_fns = true; } }
    pub fn disable_passthrough_func(&mut self, id: u64) { if let Some(c) = self.ctx(id) { c.has_passthrough_fns = true; } }
    pub fn session_start(&mut self, id: u64) { if let Some(c) = self.ctx(id) { c.session_running = true; c.actions_log.push("session_start".into()); } }
    pub fn session_end(&mut self, id: u64) { if let Some(c) = self.ctx(id) { c.session_running = false; c.actions_log.push("session_end".into()); } }
    pub fn session_draw_views(&mut self, id: u64, _customdata: u64) { if let Some(c) = self.ctx(id) { if c.session_running { c.actions_log.push("draw_views".into()); } } }
    pub fn session_is_running(&self, id: u64) -> i32 { self.contexts.get(&id).map(|c| c.session_running as i32).unwrap_or(0) }
    pub fn session_runtime_name(&self, id: u64) -> String { self.contexts.get(&id).map(|c| c.runtime_name.clone()).unwrap_or_default() }
    pub fn session_needs_upside_down(&self, id: u64) -> i32 { self.contexts.get(&id).map(|c| c.needs_upside_down as i32).unwrap_or(0) }
    pub fn events_handle(&mut self, id: u64) -> Success {
        match self.ctx(id) { Some(c) => { c.actions_log.push("events_handle".into()); Success::Success } None => Success::Failure }
    }
    pub fn create_action_set(&mut self, id: u64, name: &str, customdata: u64) -> i32 {
        match self.ctx(id) { Some(c) => { c.action_sets.insert(name.into(), XrActionSet { name: name.into(), customdata, ..Default::default() }); 1 } None => 0 }
    }
    pub fn destroy_action_set(&mut self, id: u64, name: &str) { if let Some(c) = self.ctx(id) { c.action_sets.remove(name); } }
    pub fn create_actions(&mut self, id: u64, set: &str, infos: &[(&str, u64)]) -> i32 {
        match self.ctx(id).and_then(|c| c.action_sets.get_mut(set)) {
            Some(s) => { for (n, d) in infos { s.actions.insert(n.to_string(), *d); } 1 } None => 0 }
    }
    pub fn destroy_actions(&mut self, id: u64, set: &str, names: &[&str]) {
        if let Some(s) = self.ctx(id).and_then(|c| c.action_sets.get_mut(set)) { for n in names { s.actions.remove(*n); } }
    }
    pub fn create_action_bindings(&mut self, id: u64, set: &str, infos: &[(&str, &str)]) -> i32 {
        match self.ctx(id).and_then(|c| c.action_sets.get_mut(set)) {
            Some(s) => { for (a, p) in infos { s.bindings.push((a.to_string(), p.to_string())); } 1 } None => 0 }
    }
    pub fn destroy_action_bindings(&mut self, id: u64, set: &str, names: &[&str], profiles: &[&str]) {
        if let Some(s) = self.ctx(id).and_then(|c| c.action_sets.get_mut(set)) {
            s.bindings.retain(|(a, p)| !(names.contains(&a.as_str()) && profiles.contains(&p.as_str())));
        }
    }
    pub fn attach_action_sets(&mut self, id: u64) -> i32 { match self.ctx(id) { Some(c) => { c.attached = true; 1 } None => 0 } }
    pub fn sync_actions(&mut self, id: u64, _set: &str) -> i32 { if self.contexts.contains_key(&id) { 1 } else { 0 } }
    pub fn apply_haptic_action(&mut self, id: u64, set: &str, action: &str, path: &str, _duration: Option<i64>, _frequency: Option<f32>, _amplitude: Option<f32>) -> i32 {
        match self.ctx(id) { Some(c) => { c.haptics.push((set.into(), action.into(), path.into())); 1 } None => 0 }
    }
    pub fn stop_haptic_action(&mut self, id: u64, set: &str, action: &str, path: &str) {
        if let Some(c) = self.ctx(id) { c.haptics.retain(|h| !(h.0 == set && h.1 == action && h.2 == path)); }
    }
    pub fn action_set_customdata(&self, id: u64, set: &str) -> u64 {
        self.contexts.get(&id).and_then(|c| c.action_sets.get(set)).map(|s| s.customdata).unwrap_or(0)
    }
    pub fn action_customdata(&self, id: u64, set: &str, action: &str) -> u64 {
        self.contexts.get(&id).and_then(|c| c.action_sets.get(set)).and_then(|s| s.actions.get(action)).copied().unwrap_or(0)
    }
    pub fn action_count(&self, id: u64, set: &str) -> u32 {
        self.contexts.get(&id).and_then(|c| c.action_sets.get(set)).map(|s| s.actions.len() as u32).unwrap_or(0)
    }
    pub fn action_customdata_array(&self, id: u64, set: &str) -> Vec<u64> {
        self.contexts.get(&id).and_then(|c| c.action_sets.get(set))
            .map(|s| s.actions.values().copied().collect()).unwrap_or_default()
    }
    pub fn load_controller_model(&mut self, id: u64, path: &str) -> i32 {
        match self.ctx(id) { Some(c) => { c.controller_models.insert(path.into(), true); 1 } None => 0 }
    }
    pub fn unload_controller_model(&mut self, id: u64, path: &str) { if let Some(c) = self.ctx(id) { c.controller_models.remove(path); } }
    pub fn update_controller_model_components(&mut self, id: u64, path: &str) -> i32 {
        if self.contexts.get(&id).map(|c| c.controller_models.contains_key(path)).unwrap_or(false) { 1 } else { 0 }
    }
    pub fn controller_model_data(&self, id: u64, path: &str) -> i32 { self.update_controller_model_components_ro(id, path) }
    fn update_controller_model_components_ro(&self, id: u64, path: &str) -> i32 {
        if self.contexts.get(&id).map(|c| c.controller_models.contains_key(path)).unwrap_or(false) { 1 } else { 0 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut api = XrApi::new();
        let id = api.context_create(vec![1, 2], 3);
        assert_eq!(api.session_is_running(id), 0);
        api.session_start(id); assert_eq!(api.session_is_running(id), 1);
        assert_eq!(api.create_action_set(id, "gameplay", 42), 1);
        assert_eq!(api.create_actions(id, "gameplay", &[("grab", 7), ("fire", 8)]), 1);
        assert_eq!(api.action_count(id, "gameplay"), 2);
        assert_eq!(api.action_customdata(id, "gameplay", "grab"), 7);
        assert_eq!(api.action_set_customdata(id, "gameplay"), 42);
        api.destroy_actions(id, "gameplay", &["fire"]);
        assert_eq!(api.action_count(id, "gameplay"), 1);
        assert_eq!(api.events_handle(id), Success::Success);
        assert_eq!(api.events_handle(999), Success::Failure);
        api.session_end(id); api.context_destroy(id);
        assert_eq!(api.session_is_running(id), 0);
    }
}

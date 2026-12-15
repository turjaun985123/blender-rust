//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_workspace.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Workspaces, layouts, instance hooks and status items. Omissions:
//! DNA WorkSpace/screen storage; layout management, active-layout
//! tracking and status logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_workspace.hh";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, Default)]
pub struct WorkSpaceStatusItem { pub icon: i32, pub text: String,
    pub space_factor: f32, pub inverted: bool }
#[derive(Clone, Debug, Default)]
pub struct WorkSpaceRuntime { pub status: Vec<WorkSpaceStatusItem> }
#[derive(Clone, Debug, Default)]
pub struct WorkSpaceLayout { pub name: String, pub screen_name: String }
#[derive(Clone, Debug, Default)]
pub struct WorkSpace {
    pub name: String, pub owner_id: String,
    pub layouts: Vec<WorkSpaceLayout>, pub tools: Vec<String>,
    pub runtime: WorkSpaceRuntime,
}
impl WorkSpace {
    pub fn new(name: &str) -> Self { Self { name: name.into(), ..Default::default() } }
    pub fn layout_add(&mut self, name: &str, screen_name: &str) -> usize {
        self.layouts.push(WorkSpaceLayout { name: name.into(),
            screen_name: screen_name.into() });
        self.layouts.len() - 1
    }
    pub fn layout_add_from_layout(&mut self, src: &WorkSpaceLayout) -> usize {
        self.layouts.push(src.clone()); self.layouts.len() - 1
    }
    pub fn layout_remove(&mut self, index: usize) {
        if index < self.layouts.len() { self.layouts.remove(index); }
    }
    pub fn layout_find(&self, screen_name: &str) -> Option<usize> {
        self.layouts.iter().position(|l| l.screen_name == screen_name)
    }
    /// Circular iteration starting after `start`, wrapping around.
    pub fn layout_iter_circular<F: FnMut(&WorkSpaceLayout) -> bool>(
        &self, start: usize, mut callback: F) -> Option<usize> {
        if self.layouts.is_empty() { return None; }
        for offset in 1..=self.layouts.len() {
            let i = (start + offset) % self.layouts.len();
            if callback(&self.layouts[i]) { return Some(i); }
        }
        None
    }
    pub fn tool_remove(&mut self, tool: &str) { self.tools.retain(|t| t != tool); }
    pub fn owner_id_check(&self, owner_id: &str) -> bool { self.owner_id == owner_id }
    pub fn status_clear(&mut self) { self.runtime.status.clear(); }
    pub fn layout_name_set(&mut self, index: usize, new_name: &str) {
        if let Some(l) = self.layouts.get_mut(index) { l.name = new_name.into(); }
    }
}
#[derive(Clone, Debug, Default)]
pub struct WorkSpaceInstanceHook {
    pub winid: i32, pub active_workspace: Option<usize>,
    pub active_layout: Option<usize>,
}
impl WorkSpaceInstanceHook {
    pub fn create(winid: i32) -> Self { Self { winid, ..Default::default() } }
    pub fn active_set(&mut self, workspace: usize) { self.active_workspace = Some(workspace); }
    pub fn active_layout_set(&mut self, layout: usize) { self.active_layout = Some(layout); }
}
#[derive(Default)]
pub struct WorkspaceRegistry { workspaces: Vec<WorkSpace> }
impl WorkspaceRegistry {
    pub fn add(&mut self, name: &str) -> usize {
        self.workspaces.push(WorkSpace::new(name)); self.workspaces.len() - 1
    }
    pub fn remove(&mut self, index: usize) {
        if index < self.workspaces.len() { self.workspaces.remove(index); }
    }
    pub fn get(&self, index: usize) -> Option<&WorkSpace> { self.workspaces.get(index) }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut WorkSpace> {
        self.workspaces.get_mut(index)
    }
    pub fn layout_find_global(&self, screen_name: &str) -> Option<(usize, usize)> {
        for (wi, ws) in self.workspaces.iter().enumerate() {
            if let Some(li) = ws.layout_find(screen_name) { return Some((wi, li)); }
        }
        None
    }
    pub fn active_screen_name(&self, hook: &WorkSpaceInstanceHook) -> Option<&str> {
        let ws = self.workspaces.get(hook.active_workspace?)?;
        ws.layouts.get(hook.active_layout?).map(|l| l.screen_name.as_str())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn layouts_and_hook() {
        let mut reg = WorkspaceRegistry::default();
        let wi = reg.add("Layout");
        reg.get_mut(wi).unwrap().layout_add("Layout", "Layout.001");
        reg.get_mut(wi).unwrap().layout_add("Modeling", "Modeling");
        assert_eq!(reg.layout_find_global("Modeling"), Some((wi, 1)));
        let mut hook = WorkSpaceInstanceHook::create(1);
        hook.active_set(wi); hook.active_layout_set(1);
        assert_eq!(reg.active_screen_name(&hook), Some("Modeling"));
        let next = reg.get(wi).unwrap().layout_iter_circular(1, |_| true);
        assert_eq!(next, Some(0));
    }
}

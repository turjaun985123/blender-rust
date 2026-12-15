//! Private GPU interface: backend resource init/delete hooks shared by
//! the init/exit unit and the backend unit.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_private.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: backend resource bodies live with the backend unit";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { BackendInitResources, BackendDeleteResources }

#[derive(Debug, Default)]
pub struct BackendResources {
    pub initialized: bool,
    pub actions: Vec<Action>,
}
impl BackendResources {
    pub fn new() -> Self { Self::default() }
    pub fn init_resources(&mut self) {
        if self.initialized { return; }
        self.initialized = true;
        self.actions.push(Action::BackendInitResources);
    }
    pub fn delete_resources(&mut self) {
        if !self.initialized { return; }
        self.initialized = false;
        self.actions.push(Action::BackendDeleteResources);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_delete_idempotent() {
        let mut resources = BackendResources::new();
        resources.init_resources();
        resources.init_resources();
        assert_eq!(resources.actions.len(), 1);
        resources.delete_resources();
        resources.delete_resources();
        assert_eq!(resources.actions.len(), 2);
        assert!(!resources.initialized);
    }
}

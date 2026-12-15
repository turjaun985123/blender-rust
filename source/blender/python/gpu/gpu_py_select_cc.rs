//! `gpu.select` module.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_select.cc";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_select_load_id)";

pub const MODULE_NAME: &str = "gpu.select";
pub const MODULE_DOC: &str = "This module provides access to selection.";
pub const METHODS: &[&str] = &["load_id"];

#[derive(Debug, Clone, PartialEq)]
pub enum SelectError { NotInitialized, Overflow }
impl SelectError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::NotInitialized => "gpu module not initialized",
            Self::Overflow => "Python int too large to convert to C unsigned int",
        }
    }
}
/// Stand-in selection state. `load_id(id)` takes a 32-bit uint; the
/// upstream converter uses `uint(-1)` as its error sentinel, so that
/// exact value is indistinguishable from a conversion failure there —
/// modelled here by rejecting it as overflow.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SelectState { pub initialized: bool, pub current_id: Option<u32> }
impl SelectState {
    pub fn new() -> Self { Self { initialized: true, current_id: None } }
    pub fn load_id(&mut self, id: i64) -> Result<(), SelectError> {
        if !self.initialized { return Err(SelectError::NotInitialized); }
        if id < 0 || id >= u32::MAX as i64 { return Err(SelectError::Overflow); }
        self.current_id = Some(id as u32);
        Ok(())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn load_id_bounds() {
        let mut s = SelectState::new();
        s.load_id(42).unwrap();
        assert_eq!(s.current_id, Some(42));
        assert!(s.load_id(-1).is_err());
        assert!(s.load_id(u32::MAX as i64).is_err());
        assert!(SelectState::default().load_id(1).is_err());
    }
}

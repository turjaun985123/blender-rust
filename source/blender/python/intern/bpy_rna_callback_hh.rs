//! Conversion of upstream Blender file `source/blender/python/intern/bpy_rna_callback.hh` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_callback.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (declarations only, as in the header; instance add/remove are #if 0 upstream)";

//! Declarations mirroring the header: classmethod callback add/remove.
//! The per-instance variants exist only under `#if 0` upstream.
pub const INSTANCE_CALLBACKS_ENABLED: bool = false;
pub trait RnaCallbackApi {
    fn callback_classmethod_add(&self, cls: &str) -> Result<u64, String>;
    fn callback_classmethod_remove(&self, cls: &str, handle: u64) -> Result<(), String>;
}
#[cfg(test)]
mod tests { #[test] fn disabled() { assert!(!super::INSTANCE_CALLBACKS_ENABLED); } }

//! Conversion of upstream Blender file `source/blender/python/intern/bpy_audaspace.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_audaspace.cc";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); audaspace PySound type and BKE sound factory (WITH_AUDASPACE_PY)";

pub const MODULE_NAME: &str = "aud";
pub const METHOD_NAME: &str = "_sound_from_pointer";
pub const METHOD_FLAGS: &str = "METH_O";
pub const INIT_FAILURE_MESSAGE: &str = "Unable to initialize audio";
/// `_sound_from_pointer(pointer)`: returns a Factory wrapping the sound at
/// the pointer, or None when there is no sound / allocation fails.
pub fn sound_from_pointer<T>(
    pointer: u64,
    factory: impl FnOnce(u64) -> Option<T>,
) -> Option<T> {
    if pointer == 0 { return None; }
    factory(pointer)
}
/// `BPyInit_audaspace`: init `aud`, attach the method, register in
/// `sys.modules` under "aud"; None (with message) on init failure.
pub fn init_audaspace(module_created: bool) -> Result<&'static str, &'static str> {
    if module_created { Ok(MODULE_NAME) } else { Err(INIT_FAILURE_MESSAGE) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pointer() {
        assert_eq!(sound_from_pointer(0, |_| Some(1)), None);
        assert_eq!(sound_from_pointer(9, |p| Some(p)), Some(9));
        assert!(init_audaspace(false).is_err());
    }
}

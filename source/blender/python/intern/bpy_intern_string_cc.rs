//! Conversion of upstream Blender file `source/blender/python/intern/bpy_intern_string.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_intern_string.cc";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting) (interned PyUnicode objects)";

/// Interned strings in init order; array size is asserted upstream.
pub const INTERNED: &[&str] = &[
    "__annotations__", "__doc__", "__main__", "__module__", "__name__", "__slots__",
    "attr", "bl_property", "bl_rna", "bl_target_properties", "bpy.types", "frame",
    "properties", "register", "self", "depsgraph", "unregister",
];
pub const INTERNED_COUNT: usize = 17;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InternedStrings { pub values: Vec<&'static str> }
impl InternedStrings {
    pub fn init() -> Self {
        let values: Vec<&'static str> = INTERNED.to_vec();
        assert_eq!(values.len(), INTERNED_COUNT);
        Self { values }
    }
    /// Exit decrefs in reverse order.
    pub fn exit(&mut self) -> Vec<&'static str> {
        let mut out = Vec::new();
        while let Some(v) = self.values.pop() { out.push(v); }
        out
    }
    pub fn get(&self, name: &str) -> Option<&'static str> {
        self.values.iter().find(|v| **v == name).copied()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn init_exit() {
        let mut s = InternedStrings::init();
        assert_eq!(s.get("bl_rna"), Some("bl_rna"));
        let freed = s.exit();
        assert_eq!(freed.first(), Some(&"unregister"));
        assert_eq!(freed.len(), INTERNED_COUNT);
    }
}

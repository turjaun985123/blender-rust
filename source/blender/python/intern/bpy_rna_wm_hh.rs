//! Rust port of `source/blender/python/intern/bpy_rna_wm.hh`.
//! Exports draw-cursor classmethods, clipboard getset, Window.screenshot.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_wm.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial";
// Omitted: live CPython PyMethodDef/PyGetSetDef storage (C-API runtime).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef { pub name: &'static str, pub flags: &'static str }

pub const BPY_RNA_WINDOWMANAGER_DRAW_CURSOR_ADD_METHOD_DEF: MethodDef =
    MethodDef { name: "draw_cursor_add", flags: "METH_VARARGS|METH_CLASS" };
pub const BPY_RNA_WINDOWMANAGER_DRAW_CURSOR_REMOVE_METHOD_DEF: MethodDef =
    MethodDef { name: "draw_cursor_remove", flags: "METH_VARARGS|METH_CLASS" };
pub const BPY_RNA_WINDOW_SCREENSHOT_METHOD_DEF: MethodDef =
    MethodDef { name: "screenshot", flags: "METH_VARARGS|METH_KEYWORDS" };
pub const BPY_RNA_WINDOWMANAGER_CLIPBOARD_GETSET_NAME: &str = "clipboard";
#[cfg(test)]
mod tests { use super::*;
    #[test] fn d() { assert_eq!(BPY_RNA_WINDOW_SCREENSHOT_METHOD_DEF.name, "screenshot"); } }

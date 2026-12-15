//! Rust equivalent of upstream `source/blender/draw/engines/select/select_engine.hh` (write-only conversion, commit 7d892b4e).
//! Select engine declarations: debug/edit/select engines + framebuffer accessors.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_engine.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind { EditSelectDebug, Select, EditSelect }
#[derive(Clone, Debug)]
pub struct EngineDecl { pub kind: EngineKind, pub has_free_static: bool }
pub const ENGINES: &[EngineDecl] = &[
    EngineDecl { kind: EngineKind::EditSelectDebug, has_free_static: true },
    EngineDecl { kind: EngineKind::Select, has_free_static: false },
    EngineDecl { kind: EngineKind::EditSelect, has_free_static: true },
];
/// Accessors into edit-select static data (framebuffer + UINT32 id texture).
pub const ACCESSORS: &[&str] = &[
    "DRW_select_engine_context_get",
    "DRW_engine_select_framebuffer_get",
    "DRW_engine_select_texture_get",
];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn decls() { assert_eq!(ENGINES.len(),3); assert_eq!(ACCESSORS.len(),3); }
}

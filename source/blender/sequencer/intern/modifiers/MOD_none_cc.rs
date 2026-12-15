//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_none.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_none.cc";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

//! The placeholder "None" modifier type: no data, no apply, no panel.

pub const SEQ_MODIFIER_TYPE_NONE: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StripModifierTypeInfo {
    pub idname: &'static str,
    pub name: &'static str,
    pub struct_name: &'static str,
    pub has_init_data: bool,
    pub has_free_data: bool,
    pub has_copy_data: bool,
    pub has_apply: bool,
    pub has_panel_register: bool,
    pub has_blend_write: bool,
    pub has_blend_read: bool,
}

pub const SEQ_MODIFIER_TYPE_NONE_INFO: StripModifierTypeInfo = StripModifierTypeInfo {
    idname: "None",
    name: "None",
    struct_name: "StripModifierData",
    has_init_data: false,
    has_free_data: false,
    has_copy_data: false,
    has_apply: false,
    has_panel_register: false,
    has_blend_write: false,
    has_blend_read: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn none_has_no_callbacks() {
        let info = SEQ_MODIFIER_TYPE_NONE_INFO;
        assert!(!info.has_apply && !info.has_panel_register && !info.has_init_data);
        assert_eq!(SEQ_MODIFIER_TYPE_NONE, 0);
    }
}

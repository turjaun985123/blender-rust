//! Internal metaball-editor declarations.
pub const ORIGINAL_PATH: &str = "source/blender/editors/metaball/mball_intern.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Operator declarations of the header, in order.
pub const DECLARATIONS: &[&str] = &[
    "MBALL_OT_hide_metaelems",
    "MBALL_OT_reveal_metaelems",
    "MBALL_OT_delete_metaelems",
    "MBALL_OT_duplicate_metaelems",
    "MBALL_OT_select_all",
    "MBALL_OT_select_similar",
    "MBALL_OT_select_random_metaelems",
];
pub fn is_declared(name: &str) -> bool { DECLARATIONS.contains(&name) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn declarations() {
        assert_eq!(DECLARATIONS.len(), 7);
        assert!(is_declared("MBALL_OT_select_all"));
    }
}

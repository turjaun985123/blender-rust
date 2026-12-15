// Rust equivalent of upstream `versioning_test.cc`: `action_is_layered`
// cases. Stand-in action carries only the counts the predicate inspects.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/versioning_test.cc";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default)]
pub struct Action {
    pub layer_array_num: usize,
    pub slot_array_num: usize,
    pub curve_count: usize,
    pub group_count: usize,
    /// Deliberately ignored by the predicate (forward compatibility).
    pub idroot: i16,
}

pub fn action_is_layered(action: &Action) -> bool {
    let has_layered_data = action.layer_array_num > 0 || action.slot_array_num > 0;
    let has_animato_data = !(action.curve_count == 0 && action.group_count == 0);
    has_layered_data || !has_animato_data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_is_layered() {
        // Animato action, only FCurves (Blender [2.5, 4.4)).
        let action = Action { curve_count: 1, ..Default::default() };
        assert!(!super::action_is_layered(&action),
                "animato actions should not be considered layered");
        // Animato with FCurves + groups.
        let action = Action { curve_count: 1, group_count: 1, ..Default::default() };
        assert!(!super::action_is_layered(&action));
        // Animato with only groups.
        let action = Action { group_count: 1, ..Default::default() };
        assert!(!super::action_is_layered(&action));
        // Layered, only layers (4.4+).
        let action = Action { layer_array_num: 1, ..Default::default() };
        assert!(super::action_is_layered(&action));
        // Layered, only slots.
        let action = Action { slot_array_num: 1, ..Default::default() };
        assert!(super::action_is_layered(&action));
        // Layered as on disk, with forward-compatible legacy curves.
        let action = Action { layer_array_num: 1, curve_count: 1, ..Default::default() };
        assert!(super::action_is_layered(&action),
                "layered actions with forward-compat data are layered");
        // Completely zeroed action.
        assert!(super::action_is_layered(&Action::default()),
                "zeroed actions should be considered layered");
    }
}

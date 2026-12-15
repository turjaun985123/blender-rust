//! GEOMETRY_OT_geometry_randomization: debug toggle that shuffles
//! geometry element order after operations with no order guarantee.
pub const ORIGINAL_PATH: &str = "source/blender/editors/geometry/geometry_randomization.cc";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
    pub has_invoke_popup: bool,
}
pub fn geometry_ot_geometry_randomization() -> OperatorType {
    OperatorType {
        name: "Set Geometry Randomization",
        idname: "GEOMETRY_OT_geometry_randomization",
        description: "Toggle geometry randomization for debugging purposes",
        flag: OPTYPE_UNDO | OPTYPE_REGISTER,
        has_invoke_popup: true,
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoolProperty {
    pub identifier: &'static str, pub label: &'static str, pub description: &'static str,
}
pub const VALUE_PROPERTY: BoolProperty = BoolProperty {
    identifier: "value", label: "Value",
    description: "Randomize the order of geometry elements (e.g. vertices or edges) \
                  after some operations where there are no guarantees about the order. \
                  This avoids accidentally depending on something that may change in the future",
};
/// Global flag stand-in (G.randomize_geometry_element_order).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobalState { pub randomize_geometry_element_order: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagObjectGeometry(usize),
    NotifyWindow,
    PopupWithValue(bool),
}
/// Invoke seeds the property from the global and opens the popup.
pub fn invoke(global: &GlobalState) -> Vec<Action> {
    vec![Action::PopupWithValue(global.randomize_geometry_element_order)]
}
/// Exec stores the value, tags every object for geometry recalc and
/// notifies the window.
pub fn exec(global: &mut GlobalState, value: bool, object_count: usize) -> Vec<Action> {
    global.randomize_geometry_element_order = value;
    let mut actions: Vec<Action> = (0..object_count).map(Action::TagObjectGeometry).collect();
    actions.push(Action::NotifyWindow);
    actions
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exec_tags_all_objects() {
        let mut g = GlobalState::default();
        let actions = exec(&mut g, true, 3);
        assert!(g.randomize_geometry_element_order);
        assert_eq!(actions.len(), 4);
        assert_eq!(invoke(&g), vec![Action::PopupWithValue(true)]);
    }
}

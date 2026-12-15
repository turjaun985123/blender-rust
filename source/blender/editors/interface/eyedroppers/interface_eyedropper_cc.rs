//! Shared eyedropper infrastructure: modal keymaps (normal +
//! colorband point sampling) with operator assignments, cursor text
//! region drawing with tooltip theme colors, property button under
//! mouse, and window/area lookup across windows.
//!
//! Keymap registration and text drawing are recorded as actions;
//! tables and lookup logic are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/interface_eyedropper.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written-partial: keymap registration and backdrop text drawing recorded as actions";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}

/// `modal_items` for the "Eyedropper Modal Map".
pub const MODAL_ITEMS: &[EnumPropertyItem] = &[
    EnumPropertyItem { value: 1, identifier: "CANCEL", icon: 0, name: "Cancel", description: "" },
    EnumPropertyItem { value: 2, identifier: "SAMPLE_CONFIRM", icon: 0, name: "Confirm Sampling", description: "" },
    EnumPropertyItem { value: 3, identifier: "SAMPLE_BEGIN", icon: 0, name: "Start Sampling", description: "" },
    EnumPropertyItem { value: 4, identifier: "SAMPLE_RESET", icon: 0, name: "Reset Sampling", description: "" },
];
/// Operators assigned the normal eyedropper modal map.
pub const MODAL_MAP_OPERATORS: &[&str] = &[
    "UI_OT_eyedropper_colorramp",
    "UI_OT_eyedropper_color",
    "UI_OT_eyedropper_id",
    "UI_OT_eyedropper_bone",
    "UI_OT_eyedropper_depth",
    "UI_OT_eyedropper_driver",
    "UI_OT_eyedropper_grease_pencil_color",
];
/// `modal_items_point` for the color-ramp point sampling map.
pub const MODAL_ITEMS_POINT: &[EnumPropertyItem] = &[
    EnumPropertyItem { value: 1, identifier: "CANCEL", icon: 0, name: "Cancel", description: "" },
    EnumPropertyItem { value: 2, identifier: "SAMPLE_SAMPLE", icon: 0, name: "Sample a Point", description: "" },
    EnumPropertyItem { value: 3, identifier: "SAMPLE_CONFIRM", icon: 0, name: "Confirm Sampling", description: "" },
    EnumPropertyItem { value: 4, identifier: "SAMPLE_RESET", icon: 0, name: "Reset Sampling", description: "" },
];
pub const MODAL_POINT_MAP_OPERATORS: &[&str] = &["UI_OT_eyedropper_colorramp_point"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalKeyMap {
    pub name: String,
    pub items: Vec<EnumPropertyItem>,
    pub operators: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EyedropperAction {
    EnsureModalKeyMap { name: String },
    AssignModalKeyMap { keymap: String, operator: String },
    DrawCursorText { x: i32, y: i32, name: String, fg: [f32; 4], bg: [f32; 4] },
}

/// Key-config stand-in: find-or-ensure semantics like upstream.
#[derive(Clone, Debug, Default)]
pub struct KeyConfig {
    pub modal_keymaps: Vec<ModalKeyMap>,
    pub actions: Vec<EyedropperAction>,
}
impl KeyConfig {
    fn ensure(&mut self, name: &str, items: &[EnumPropertyItem],
              operators: &[&str]) -> &ModalKeyMap {
        if let Some(pos) = self.modal_keymaps.iter().position(|k| k.name == name) {
            if !self.modal_keymaps[pos].items.is_empty() {
                return &self.modal_keymaps[pos];
            }
            self.modal_keymaps[pos].items = items.to_vec();
            return &self.modal_keymaps[pos];
        }
        self.actions.push(EyedropperAction::EnsureModalKeyMap { name: name.into() });
        let mut keymap = ModalKeyMap { name: name.into(), items: items.to_vec(),
                                       operators: Vec::new() };
        for op in operators {
            self.actions.push(EyedropperAction::AssignModalKeyMap {
                keymap: name.into(), operator: op.to_string() });
            keymap.operators.push(op.to_string());
        }
        self.modal_keymaps.push(keymap);
        self.modal_keymaps.last().unwrap()
    }
    pub fn eyedropper_modal_keymap(&mut self) -> &ModalKeyMap {
        self.ensure("Eyedropper Modal Map", MODAL_ITEMS, MODAL_MAP_OPERATORS)
    }
    pub fn eyedropper_colorband_modal_keymap(&mut self) -> &ModalKeyMap {
        self.ensure("Eyedropper ColorRamp PointSampling Map",
                    MODAL_ITEMS_POINT, MODAL_POINT_MAP_OPERATORS)
    }
}

pub fn rgba_uchar_to_float(c: [u8; 4]) -> [f32; 4] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0]
}

/// Tooltip widget colors used for the cursor label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooltipColors { pub text: [u8; 4], pub inner: [u8; 4] }

pub fn eyedropper_draw_cursor_text_region(xy: (i32, i32), name: &str,
                                          widget_unit: i32, colors: TooltipColors)
    -> Option<EyedropperAction>
{
    if name.is_empty() { return None; }
    Some(EyedropperAction::DrawCursorText {
        x: xy.0, y: xy.1 + widget_unit, name: name.to_string(),
        fg: rgba_uchar_to_float(colors.text), bg: rgba_uchar_to_float(colors.inner) })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub rna_owner: Option<String>,
    pub rna_prop: Option<String>,
    pub rect: [i32; 4],
}
impl Button {
    pub fn contains(&self, xy: (i32, i32)) -> bool {
        xy.0 >= self.rect[0] && xy.0 <= self.rect[1] && xy.1 >= self.rect[2] && xy.1 <= self.rect[3]
    }
}
/// Region stand-in with its buttons in draw order.
#[derive(Clone, Debug, Default)]
pub struct Region { pub buttons: Vec<Button> }

pub fn eyedropper_get_property_button_under_mouse<'a>(
    region: Option<&'a Region>, xy: (i32, i32)) -> Option<&'a Button>
{
    let region = region?;
    let but = region.buttons.iter().rev().find(|b| b.contains(xy))?;
    if but.rna_owner.is_none() || but.rna_prop.is_none() { return None; }
    Some(but)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowArea { pub window: String, pub area: Option<String>, pub xy: (i32, i32) }
/// Find window+area for event coords, searching other windows if needed.
pub fn eyedropper_win_area_find(current: &WindowArea, event_xy: (i32, i32),
                                under_cursor: Option<&WindowArea>) -> WindowArea {
    if current.area.is_some() {
        return WindowArea { xy: event_xy, ..current.clone() };
    }
    match under_cursor {
        Some(found) => found.clone(),
        None => WindowArea { xy: event_xy, ..current.clone() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keymaps_ensure_once() {
        let mut kc = KeyConfig::default();
        let km = kc.eyedropper_modal_keymap().clone();
        assert_eq!(km.operators.len(), 7);
        assert_eq!(km.items[1].identifier, "SAMPLE_CONFIRM");
        let again = kc.eyedropper_modal_keymap().clone();
        assert_eq!(again, km);
        assert_eq!(kc.modal_keymaps.len(), 1);
        let point = kc.eyedropper_colorband_modal_keymap().clone();
        assert_eq!(point.operators, ["UI_OT_eyedropper_colorramp_point"]);
    }
    #[test]
    fn cursor_text_and_lookup() {
        let colors = TooltipColors { text: [255, 255, 255, 255], inner: [0, 0, 0, 200] };
        assert!(eyedropper_draw_cursor_text_region((1, 2), "", 20, colors).is_none());
        match eyedropper_draw_cursor_text_region((1, 2), "Cube", 20, colors) {
            Some(EyedropperAction::DrawCursorText { y, fg, .. }) => {
                assert_eq!(y, 22);
                assert_eq!(fg, [1.0, 1.0, 1.0, 1.0]);
            }
            other => panic!("unexpected {other:?}"),
        }
        let region = Region { buttons: vec![Button {
            rna_owner: Some("Object".into()), rna_prop: Some("location".into()),
            rect: [0, 50, 0, 20] }] };
        assert!(eyedropper_get_property_button_under_mouse(Some(&region), (10, 10)).is_some());
        assert!(eyedropper_get_property_button_under_mouse(None, (10, 10)).is_none());
    }
}

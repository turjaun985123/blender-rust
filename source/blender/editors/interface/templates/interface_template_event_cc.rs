//! Event template: status-bar modal keymap items with triplet/pair
//! collapsing (Axis/Plane/Proportional Size) and single-item rows.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_event.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: keymap icon lookup, layout drawing";

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Icon(i32),
    Separator(f32),
    Label(String),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub items: Vec<LayoutItem>,
}
impl Layout {
    fn label_icon(&mut self, icon: i32) {
        self.items.push(LayoutItem::Icon(icon));
    }
    fn separator(&mut self, factor: f32) {
        self.items.push(LayoutItem::Separator(factor));
    }
    fn label(&mut self, text: &str) {
        self.items.push(LayoutItem::Label(text.to_string()));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub oskey: bool,
    pub hyper: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct KeyMapItem {
    pub propvalue: i32,
    /// Event type id; keyboard types are < MOUSE threshold stand-in.
    pub event_type: i32,
    pub is_keyboard: bool,
    /// KM_PRESS / KM_RELEASE stand-ins.
    pub val: i32,
    pub modifiers: Modifiers,
    /// Icon resolved by icon_from_keymap_item (0 = none/headless).
    pub icon: i32,
    pub modifier_icons: Vec<i32>,
}
pub const KM_PRESS: i32 = 1;
pub const KM_RELEASE: i32 = 0;
pub const ICON_MOUSE_LMB: i32 = 1000;
pub const ICON_MOUSE_MMB_SCROLL: i32 = 1010;

#[derive(Clone, Debug, PartialEq)]
pub struct EnumItem {
    pub identifier: String,
    pub name: String,
    pub value: i32,
}

/// `keymap_item_from_enum_item`.
pub fn keymap_item_from_enum_item<'a>(
    keymap: &'a [KeyMapItem],
    item: Option<&EnumItem>,
) -> Option<&'a KeyMapItem> {
    let item = item?;
    keymap.iter().find(|kmi| kmi.propvalue == item.value)
}

/// `keymap_item_can_collapse`: same modifiers.
pub fn keymap_item_can_collapse(a: &KeyMapItem, b: &KeyMapItem) -> bool {
    a.modifiers == b.modifiers
}

/// Icon x-offset stand-in (event_icon_offset).
pub fn event_icon_offset(_icon: i32) -> f32 {
    0.0
}

fn draw_modifier_icons(layout: &mut Layout, kmi: &KeyMapItem) {
    for &icon_mod in kmi.modifier_icons.iter().take_while(|i| **i != 0) {
        layout.label_icon(icon_mod);
        let offset = event_icon_offset(icon_mod);
        if offset != 0.0 {
            layout.separator(offset);
        }
    }
}
fn draw_key_icon(layout: &mut Layout, kmi: &KeyMapItem) {
    layout.label_icon(kmi.icon);
    layout.separator(event_icon_offset(kmi.icon));
}

/// `template_event_from_keymap_item`.
pub fn template_event_from_keymap_item(
    layout: &mut Layout,
    text: &str,
    kmi: &KeyMapItem,
    text_fallback: bool,
    event_text: &str,
) -> bool {
    if kmi.icon != 0 {
        draw_modifier_icons(layout, kmi);
        layout.label_icon(kmi.icon);
        if (ICON_MOUSE_LMB..=ICON_MOUSE_MMB_SCROLL).contains(&kmi.icon) {
            layout.separator(-0.68); // narrow mouse icons
        }
        let offset = event_icon_offset(kmi.icon);
        if offset != 0.0 {
            layout.separator(offset);
        }
        layout.separator(0.2);
        layout.label(text);
        layout.separator(0.6);
        true
    } else if text_fallback {
        layout.label(event_text);
        layout.label(text);
        layout.separator(0.6);
        true
    } else {
        false
    }
}

fn triplet_label(ids: (&str, &str, &str)) -> Option<&'static str> {
    match ids {
        ("AXIS_X", "AXIS_Y", "AXIS_Z") => Some("Axis"),
        ("PLANE_X", "PLANE_Y", "PLANE_Z") => Some("Plane"),
        ("PROPORTIONAL_SIZE_UP", "PROPORTIONAL_SIZE_DOWN", "PROPORTIONAL_SIZE") => {
            Some("Proportional Size")
        }
        _ => None,
    }
}
fn pair_label(ids: (&str, &str)) -> Option<&'static str> {
    match ids {
        ("PROPORTIONAL_SIZE_UP", "PROPORTIONAL_SIZE_DOWN") => Some("Proportional Size"),
        _ => None,
    }
}

/// `template_status_bar_modal_item`: returns how many enum items were
/// consumed (0 = not drawn, 1 = single/release, 2 = pair, 3 = triplet).
/// `poll_modal_item` gates inclusion of the third triplet item.
pub fn template_status_bar_modal_item(
    layout: &mut Layout,
    keymap: &[KeyMapItem],
    items: &[EnumItem],
    poll_modal_item: Option<&dyn Fn(i32) -> bool>,
) -> usize {
    if items.is_empty() {
        return 0;
    }
    let item = &items[0];
    let Some(kmi) = keymap_item_from_enum_item(keymap, Some(item)) else {
        return 0;
    };
    if kmi.val == KM_RELEASE && kmi.is_keyboard {
        return 1; // release just disables a toggled state
    }
    let item_y = items.get(1);
    let item_z = items.get(2);
    let kmi_y = keymap_item_from_enum_item(keymap, item_y);
    let kmi_z = keymap_item_from_enum_item(keymap, item_z);

    // Triplet merging.
    if let (Some(y), Some(z), Some(ky), Some(kz)) = (item_y, item_z, kmi_y, kmi_z) {
        if keymap_item_can_collapse(kmi, ky) && keymap_item_can_collapse(ky, kz) {
            if let Some(label) =
                triplet_label((&item.identifier, &y.identifier, &z.identifier))
            {
                draw_modifier_icons(layout, kmi);
                draw_key_icon(layout, kmi);
                draw_key_icon(layout, ky);
                let include_z = poll_modal_item.map(|poll| poll(z.value)).unwrap_or(true);
                if include_z {
                    draw_key_icon(layout, kz);
                    layout.separator(0.2);
                }
                layout.label(label);
                layout.separator(0.6);
                return 3;
            }
        }
    }
    // Pair merging.
    if let (Some(y), Some(ky)) = (item_y, kmi_y) {
        if keymap_item_can_collapse(kmi, ky) {
            if let Some(label) = pair_label((&item.identifier, &y.identifier)) {
                draw_modifier_icons(layout, kmi);
                draw_key_icon(layout, kmi);
                draw_key_icon(layout, ky);
                layout.separator(0.2);
                layout.label(label);
                layout.separator(0.6);
                return 2;
            }
        }
    }
    // Single item.
    if template_event_from_keymap_item(layout, &item.name, kmi, false, "") {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn kmi(value: i32, icon: i32) -> KeyMapItem {
        KeyMapItem {
            propvalue: value,
            event_type: 0,
            is_keyboard: true,
            val: KM_PRESS,
            modifiers: Modifiers::default(),
            icon,
            modifier_icons: vec![],
        }
    }
    fn item(id: &str, value: i32) -> EnumItem {
        EnumItem {
            identifier: id.into(),
            name: id.into(),
            value,
        }
    }
    #[test]
    fn axis_triplet_collapses() {
        let keymap = vec![kmi(1, 10), kmi(2, 11), kmi(3, 12)];
        let items = vec![item("AXIS_X", 1), item("AXIS_Y", 2), item("AXIS_Z", 3)];
        let mut layout = Layout::default();
        assert_eq!(
            template_status_bar_modal_item(&mut layout, &keymap, &items, None),
            3
        );
        assert!(layout.items.contains(&LayoutItem::Label("Axis".into())));
    }
    #[test]
    fn triplet_poll_excludes_z_icon_but_consumes() {
        let keymap = vec![kmi(1, 10), kmi(2, 11), kmi(3, 12)];
        let items = vec![item("PLANE_X", 1), item("PLANE_Y", 2), item("PLANE_Z", 3)];
        let mut layout = Layout::default();
        let poll = |_v: i32| false;
        assert_eq!(
            template_status_bar_modal_item(&mut layout, &keymap, &items, Some(&poll)),
            3
        );
        assert!(!layout.items.contains(&LayoutItem::Icon(12)));
    }
    #[test]
    fn modifier_mismatch_prevents_collapse() {
        let mut keymap = vec![kmi(1, 10), kmi(2, 11), kmi(3, 12)];
        keymap[1].modifiers.shift = true;
        let items = vec![item("AXIS_X", 1), item("AXIS_Y", 2), item("AXIS_Z", 3)];
        let mut layout = Layout::default();
        assert_eq!(
            template_status_bar_modal_item(&mut layout, &keymap, &items, None),
            1
        );
    }
    #[test]
    fn release_and_missing_and_pair() {
        let mut keymap = vec![kmi(1, 10), kmi(2, 11)];
        keymap[0].val = KM_RELEASE;
        let items = vec![item("AXIS_X", 1)];
        let mut layout = Layout::default();
        assert_eq!(
            template_status_bar_modal_item(&mut layout, &keymap, &items, None),
            1
        );
        assert!(layout.items.is_empty());
        let items = vec![item("NOPE", 99)];
        assert_eq!(
            template_status_bar_modal_item(&mut layout, &keymap, &items, None),
            0
        );
        let keymap = vec![kmi(1, 10), kmi(2, 11)];
        let items = vec![
            item("PROPORTIONAL_SIZE_UP", 1),
            item("PROPORTIONAL_SIZE_DOWN", 2),
        ];
        let mut layout = Layout::default();
        assert_eq!(
            template_status_bar_modal_item(&mut layout, &keymap, &items, None),
            2
        );
    }
    #[test]
    fn text_fallback() {
        let mut layout = Layout::default();
        let item = kmi(1, 0);
        assert!(template_event_from_keymap_item(
            &mut layout, "Confirm", &item, true, "Enter"
        ));
        assert_eq!(layout.items[0], LayoutItem::Label("Enter".into()));
        let mut layout = Layout::default();
        assert!(!template_event_from_keymap_item(
            &mut layout, "Confirm", &item, false, "Enter"
        ));
    }
}

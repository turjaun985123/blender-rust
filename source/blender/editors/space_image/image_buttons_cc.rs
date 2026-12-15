// Image buttons/templates: render-slot, layer, pass and view menus with
// their stepping behaviour, the image/settings/stereo/views/layers/info
// UI templates as layout data, and the metadata panel registration.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_buttons.cc";
pub const ORIGINAL_LINES: u32 = 1310;
pub const STATUS: &str =
    "written-partial: uiBlock/Layout construction and RNA property binding represented as layout/menu data; render-result access via stand-in types";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderSlot {
    pub name: String,
    pub has_render: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageUser {
    pub layer: i32,
    pub pass: i32,
    pub view: i32,
    pub multi_index: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
    pub name: String,
    pub passes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageUiData {
    pub image_name: String,
    pub iuser: ImageUser,
    pub rpass_index: i32,
}

/// One menu entry.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub icon: &'static str,
    pub value: i32,
    pub active: bool,
}

pub const ICON_BLANK1: &str = "BLANK1";
pub const ICON_RENDER_RESULT: &str = "RENDER_RESULT";
pub const ICON_DOT: &str = "DOT";

/// Render-slot menu: named slots keep their name, others are "Slot N";
/// the last-rendered slot gets the render icon while a render is active,
/// occupied slots a dot, empty slots a blank for alignment.
pub fn slot_menu(
    slots: &[RenderSlot],
    last_render_slot: i32,
    active_slot: i32,
    has_active_render: bool,
) -> Vec<MenuItem> {
    slots
        .iter()
        .enumerate()
        .map(|(id, slot)| {
            let label = if slot.name.is_empty() {
                format!("Slot {}", id + 1)
            } else {
                slot.name.clone()
            };
            let icon = if id as i32 == last_render_slot && has_active_render {
                ICON_RENDER_RESULT
            } else if slot.has_render {
                ICON_DOT
            } else {
                ICON_BLANK1
            };
            MenuItem { label, icon, value: id as i32, active: id as i32 == active_slot }
        })
        .collect()
}

/// Step the render slot in `direction` (+1/-1), skipping empty slots.
/// Always reports handled, matching the menu-step callback.
pub fn slot_menu_step(slots: &[RenderSlot], current: &mut i32, direction: i32) -> bool {
    let n = slots.len() as i32;
    if n > 0 {
        for step in 1..=n {
            let cand = (*current + direction.signum() * step).rem_euclid(n);
            if slots[cand as usize].has_render {
                *current = cand;
                break;
            }
        }
    }
    true
}

/// Fake layer name for a render result without layers: float buffers are
/// the composite, byte buffers a sequence strip.
pub fn layer_fake_name(has_float_data: bool, has_byte_data: bool) -> Option<&'static str> {
    if has_float_data {
        Some("Composite")
    } else if has_byte_data {
        Some("Sequence")
    } else {
        None
    }
}

pub fn layer_menu(layers: &[Layer], active: i32) -> Vec<MenuItem> {
    layers
        .iter()
        .enumerate()
        .map(|(i, l)| MenuItem {
            label: l.name.clone(),
            icon: ICON_BLANK1,
            value: i as i32,
            active: i as i32 == active,
        })
        .collect()
}

pub fn pass_menu(layer: Option<&Layer>, active: i32) -> Vec<MenuItem> {
    layer
        .map(|l| {
            l.passes
                .iter()
                .enumerate()
                .map(|(i, p)| MenuItem {
                    label: p.clone(),
                    icon: ICON_BLANK1,
                    value: i as i32,
                    active: i as i32 == active,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Step within a bounded index (layer/pass), clamping at both ends.
pub fn index_step(current: &mut i32, count: i32, direction: i32) -> bool {
    if count <= 0 {
        return true;
    }
    *current = (*current + direction.signum()).clamp(0, count - 1);
    true
}
pub fn layer_menu_step(iuser: &mut ImageUser, layer_count: i32, direction: i32) -> bool {
    let changed = index_step(&mut iuser.layer, layer_count, direction);
    iuser.pass = 0; // a new layer starts at its first pass
    changed
}
pub fn pass_menu_step(iuser: &mut ImageUser, pass_count: i32, direction: i32) -> bool {
    index_step(&mut iuser.pass, pass_count, direction)
}

/// View menu for render results and for multiview images.
pub fn view_menu(views: &[String], active: i32) -> Vec<MenuItem> {
    views
        .iter()
        .enumerate()
        .map(|(i, v)| MenuItem {
            label: v.clone(),
            icon: ICON_BLANK1,
            value: i as i32,
            active: i as i32 == active,
        })
        .collect()
}
pub fn view_menu_rr(views: &[String], iuser: &ImageUser) -> Vec<MenuItem> {
    view_menu(views, iuser.view)
}
pub fn view_menu_multiview(views: &[String], iuser: &ImageUser) -> Vec<MenuItem> {
    view_menu(views, iuser.multi_index)
}

/// Multiview callback: selecting a view updates both indices and asks
/// for a redraw + frame recalculation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateEffects {
    pub redraw: bool,
    pub frame_recalc: bool,
    pub rna_update: bool,
}
pub fn image_multi_cb(iuser: &mut ImageUser, view: i32) -> UpdateEffects {
    iuser.view = view;
    iuser.multi_index = view;
    UpdateEffects { redraw: true, frame_recalc: true, rna_update: true }
}
pub fn image_multiview_cb(iuser: &mut ImageUser, view: i32) -> UpdateEffects {
    image_multi_cb(iuser, view)
}
pub fn rna_update_cb() -> UpdateEffects {
    UpdateEffects { redraw: true, frame_recalc: false, rna_update: true }
}

/// Layer+pass button block visibility: only multilayer render results
/// with more than one layer or pass show both menus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayerPassButtons {
    pub show_layer: bool,
    pub show_pass: bool,
}
pub fn layer_pass_buttons(layers: &[Layer]) -> LayerPassButtons {
    LayerPassButtons {
        show_layer: layers.len() > 1,
        show_pass: layers.iter().any(|l| l.passes.len() > 1),
    }
}

/// A row in a UI template layout.
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutItem {
    Prop { property: &'static str, label: Option<&'static str> },
    Operator { idname: &'static str, label: &'static str, icon: &'static str },
    Label(String),
    Separator,
    Menu { kind: &'static str },
    Panel { idname: &'static str, label: &'static str, items: Vec<LayoutItem> },
}

fn prop(property: &'static str) -> LayoutItem {
    LayoutItem::Prop { property, label: None }
}

/// Image template: preview, name, source and the open/new operators.
pub fn template_image(has_image: bool, compact: bool) -> Vec<LayoutItem> {
    let mut items = vec![LayoutItem::Menu { kind: "image" }];
    if has_image {
        items.push(prop("source"));
        if !compact {
            items.push(prop("filepath"));
        }
    }
    items.push(LayoutItem::Operator {
        idname: "IMAGE_OT_open",
        label: "Open",
        icon: "FILE_FOLDER",
    });
    items.push(LayoutItem::Operator {
        idname: "IMAGE_OT_new",
        label: "New",
        icon: "ADD",
    });
    items
}

/// Image-format settings template, including the color-management panel.
pub fn template_image_settings(
    panel_idname: Option<&'static str>,
    show_color_management: bool,
) -> Vec<LayoutItem> {
    let mut items = vec![
        prop("file_format"),
        prop("color_mode"),
        prop("color_depth"),
        prop("compression"),
        prop("quality"),
    ];
    if show_color_management {
        items.push(LayoutItem::Panel {
            idname: panel_idname.unwrap_or("settings_color_management"),
            label: "Color Management",
            items: vec![
                LayoutItem::Separator,
                LayoutItem::Prop { property: "color_management", label: Some(" ") },
                prop("view_transform"),
                prop("look"),
                prop("exposure"),
                prop("gamma"),
            ],
        });
    }
    items
}

/// Stereo 3D settings template.
pub fn template_image_stereo3d() -> Vec<LayoutItem> {
    vec![prop("stereo_3d_format"), prop("display_mode"), prop("anaglyph_type"),
         prop("interlace_type"), prop("use_squeezed_frame")]
}

/// Views format template (multiview file naming).
pub fn template_views_format() -> Vec<LayoutItem> {
    vec![prop("views_format"), prop("use_multiview")]
}

/// Per-view list template.
pub fn template_image_views(views: &[String]) -> Vec<LayoutItem> {
    views
        .iter()
        .map(|v| LayoutItem::Label(v.clone()))
        .chain([LayoutItem::Operator {
            idname: "RENDER_OT_render",
            label: "Add View",
            icon: "ADD",
        }])
        .collect()
}

pub fn template_image_format_views(views: &[String]) -> Vec<LayoutItem> {
    let mut items = template_views_format();
    items.extend(template_image_views(views));
    items
}

/// Layers template: layer/pass menus when applicable.
pub fn template_image_layers(layers: &[Layer]) -> Vec<LayoutItem> {
    let b = layer_pass_buttons(layers);
    let mut items = Vec::new();
    if b.show_layer {
        items.push(LayoutItem::Menu { kind: "layer" });
    }
    if b.show_pass {
        items.push(LayoutItem::Menu { kind: "pass" });
    }
    items
}

/// Image info template rows.
pub fn template_image_info(
    size: (i32, i32),
    has_float: bool,
    source: &str,
    filepath: &str,
) -> Vec<LayoutItem> {
    vec![
        LayoutItem::Label(format!("{} x {}", size.0, size.1)),
        LayoutItem::Label(if has_float { "Float".into() } else { "Byte".into() }),
        LayoutItem::Label(source.to_string()),
        LayoutItem::Label(filepath.to_string()),
    ]
}

/// Metadata panel registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelType {
    pub idname: &'static str,
    pub label: &'static str,
    pub category: &'static str,
}
pub const METADATA_PANEL: PanelType =
    PanelType { idname: "IMAGE_PT_metadata", label: "Metadata", category: "Image" };

/// The metadata panel shows only when a buffer with metadata exists.
pub fn metadata_panel_poll(has_buffer: bool, has_metadata: bool) -> bool {
    has_buffer && has_metadata
}
pub fn metadata_panel_draw(metadata: &[(&str, &str)]) -> Vec<LayoutItem> {
    metadata
        .iter()
        .map(|(k, v)| LayoutItem::Label(format!("{k}: {v}")))
        .collect()
}

/// Panels registered for the sidebar region type.
pub fn image_buttons_register() -> Vec<PanelType> {
    vec![METADATA_PANEL]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_menu_labels_and_icons() {
        let slots = vec![
            RenderSlot { name: String::new(), has_render: true },
            RenderSlot { name: "Hero".into(), has_render: false },
        ];
        let menu = slot_menu(&slots, 0, 1, true);
        assert_eq!(menu[0].label, "Slot 1");
        assert_eq!(menu[0].icon, ICON_RENDER_RESULT);
        assert_eq!(menu[1].label, "Hero");
        assert!(menu[1].active);
        let mut cur = 0;
        slot_menu_step(&slots, &mut cur, 1);
        assert_eq!(cur, 0); // only slot 0 occupied: wraps back to it
    }

    #[test]
    fn fake_names_and_steps() {
        assert_eq!(layer_fake_name(true, true), Some("Composite"));
        assert_eq!(layer_fake_name(false, true), Some("Sequence"));
        assert_eq!(layer_fake_name(false, false), None);
        let mut u = ImageUser { layer: 0, pass: 3, ..Default::default() };
        layer_menu_step(&mut u, 2, 1);
        assert_eq!((u.layer, u.pass), (1, 0));
        layer_menu_step(&mut u, 2, 1);
        assert_eq!(u.layer, 1); // clamped
    }

    #[test]
    fn templates_and_panel() {
        assert!(template_image(true, false)
            .iter()
            .any(|i| matches!(i, LayoutItem::Operator { idname: "IMAGE_OT_open", .. })));
        let settings = template_image_settings(None, true);
        assert!(settings.iter().any(|i| matches!(
            i,
            LayoutItem::Panel { idname: "settings_color_management", .. }
        )));
        assert_eq!(image_buttons_register()[0].idname, "IMAGE_PT_metadata");
        assert!(metadata_panel_poll(true, true));
        assert!(!metadata_panel_poll(true, false));
    }
}

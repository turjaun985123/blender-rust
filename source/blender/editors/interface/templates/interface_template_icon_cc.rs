//! Icon templates: single icon button and enum icon-view popup grid.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_icon.cc";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: RNA enum items, block/button drawing";

pub const UI_UNIT_X: i32 = 20;
pub const UI_UNIT_Y: i32 = 20;
pub const ICON_NONE: i32 = 0;
pub const ICON_X: i32 = 2;
pub const ICON_VIEW_COLUMNS: i32 = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct IconButton {
    pub is_label: bool,
    pub is_block_menu: bool,
    pub icon: i32,
    pub w: i32,
    pub h: i32,
    pub preview: bool,
}

/// `template_icon`.
pub fn template_icon(icon_value: i32, icon_scale: f32) -> IconButton {
    IconButton {
        is_label: true,
        is_block_menu: false,
        icon: icon_value,
        w: (UI_UNIT_X as f32 * icon_scale) as i32,
        h: (UI_UNIT_Y as f32 * icon_scale) as i32,
        preview: true,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnumItem {
    pub name: String,
    pub value: i32,
    pub icon: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IconViewMenuArgs {
    pub ptr_id: usize,
    pub prop_id: usize,
    pub show_labels: bool,
    pub icon_scale: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IconViewCell {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub icon: i32,
    pub value: i32,
    pub label: Option<String>,
    pub preview: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IconViewMenu {
    pub cells: Vec<IconViewCell>,
    pub keep_loop: bool,
    pub popup_style: bool,
    pub direction_down: bool,
    pub bounds_padding: f32,
}

/// `icon_view_menu_cb`: 8-column grid, row height grows with labels.
pub fn icon_view_menu_cb(
    args: &IconViewMenuArgs,
    items: &[EnumItem],
    widget_unit: f32,
) -> IconViewMenu {
    let w = (UI_UNIT_X as f32 * args.icon_scale) as i32;
    let h = (UI_UNIT_X as f32 * (args.icon_scale + if args.show_labels { 1.0 } else { 0.0 })) as i32;
    let cells = items
        .iter()
        .enumerate()
        .map(|(a, item)| {
            let a = a as i32;
            IconViewCell {
                x: (a % ICON_VIEW_COLUMNS) * w,
                y: -(a / ICON_VIEW_COLUMNS) * h,
                w,
                h,
                icon: item.icon,
                value: item.value,
                label: if args.show_labels {
                    Some(item.name.clone())
                } else {
                    None
                },
                preview: true,
            }
        })
        .collect();
    IconViewMenu {
        cells,
        keep_loop: true, // BLOCK_LOOP
        popup_style: true,
        direction_down: true,
        bounds_padding: 0.3 * widget_unit,
    }
}

pub fn enum_icon_from_value(items: &[EnumItem], value: i32) -> i32 {
    items
        .iter()
        .find(|item| item.value == value)
        .map(|item| item.icon)
        .unwrap_or(ICON_NONE)
}

#[derive(Clone, Debug, PartialEq)]
pub struct IconViewButton {
    pub button: IconButton,
    pub menu_args: Option<IconViewMenuArgs>,
    pub warnings: Vec<String>,
}

/// `template_icon_view`: editable enum props get a block-menu button,
/// read-only ones a plain label; both show the current value's icon.
#[allow(clippy::too_many_arguments)]
pub fn template_icon_view(
    ptr_id: usize,
    prop_id: usize,
    prop_is_enum: bool,
    struct_name: &str,
    propname: &str,
    items: &[EnumItem],
    current_value: i32,
    editable: bool,
    show_labels: bool,
    icon_scale: f32,
    icon_scale_popup: f32,
) -> IconViewButton {
    if !prop_is_enum {
        return IconViewButton {
            button: template_icon(ICON_NONE, icon_scale),
            menu_args: None,
            warnings: vec![format!(
                "property of type Enum not found: {struct_name}.{propname}"
            )],
        };
    }
    let icon = enum_icon_from_value(items, current_value);
    if editable {
        IconViewButton {
            button: IconButton {
                is_label: false,
                is_block_menu: true,
                icon,
                w: (UI_UNIT_X as f32 * icon_scale) as i32,
                h: (UI_UNIT_Y as f32 * icon_scale) as i32,
                preview: true,
            },
            menu_args: Some(IconViewMenuArgs {
                ptr_id,
                prop_id,
                show_labels,
                icon_scale: icon_scale_popup,
            }),
            warnings: vec![],
        }
    } else {
        IconViewButton {
            button: template_icon(icon, icon_scale),
            menu_args: None,
            warnings: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn items() -> Vec<EnumItem> {
        (0..10)
            .map(|i| EnumItem {
                name: format!("Item{i}"),
                value: i,
                icon: 100 + i,
            })
            .collect()
    }
    #[test]
    fn icon_button_size() {
        let but = template_icon(42, 1.5);
        assert_eq!((but.w, but.h), (30, 30));
        assert!(but.is_label && but.preview);
    }
    #[test]
    fn menu_grid_wraps_at_eight() {
        let args = IconViewMenuArgs {
            ptr_id: 1,
            prop_id: 2,
            show_labels: true,
            icon_scale: 2.0,
        };
        let menu = icon_view_menu_cb(&args, &items(), 20.0);
        assert_eq!(menu.cells.len(), 10);
        assert_eq!((menu.cells[8].x, menu.cells[8].y), (0, -60));
        assert_eq!(menu.cells[0].label.as_deref(), Some("Item0"));
        let args = IconViewMenuArgs {
            show_labels: false,
            ..args
        };
        let menu = icon_view_menu_cb(&args, &items(), 20.0);
        assert_eq!(menu.cells[0].h, 40);
        assert!(menu.cells[0].label.is_none());
    }
    #[test]
    fn icon_view_editable_vs_readonly() {
        let view = template_icon_view(
            1, 2, true, "Brush", "blend", &items(), 3, true, false, 1.0, 2.0,
        );
        assert!(view.button.is_block_menu);
        assert_eq!(view.button.icon, 103);
        assert_eq!(view.menu_args.unwrap().icon_scale, 2.0);
        let view = template_icon_view(
            1, 2, true, "Brush", "blend", &items(), 3, false, false, 1.0, 2.0,
        );
        assert!(view.button.is_label);
        assert!(view.menu_args.is_none());
        let view = template_icon_view(
            1, 2, false, "Brush", "blend", &items(), 3, true, false, 1.0, 2.0,
        );
        assert_eq!(view.warnings.len(), 1);
    }
}

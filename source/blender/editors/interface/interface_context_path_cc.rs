//! Context-path breadcrumbs: building a path of RNA items and
//! rendering it as a row of buttons/labels separated by arrows.
//!
//! RNA name/icon lookup and layout execution are stand-ins: the
//! caller supplies the resolved name, type icon and user count, and
//! the template records layout actions instead of drawing.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_context_path.cc";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

/// Icon id for "no icon" (`ICON_NONE`); also the override sentinel.
pub const ICON_NONE: i32 = 0;
/// Separator / menu arrow icon (`ICON_RIGHTARROW_THIN` stand-in).
pub const ICON_RIGHTARROW_THIN: i32 = 1;

/// Emboss styles the breadcrumb row switches between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbossType {
    Normal,
    Pulldown,
}

/// Layout alignment (`LayoutAlign` subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutAlign {
    Left,
    Center,
    Right,
}

/// One breadcrumb entry (`ContextPathItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextPathItem {
    pub name: String,
    pub icon: i32,
    /// Number drawn as an indicator over the icon; for node trees
    /// this is the real user count, otherwise 1.
    pub icon_indicator_number: i32,
    /// Whether clicking the crumb navigates (`handle_func` set).
    pub has_handle: bool,
    /// Whether a drop-down menu hangs off the crumb (`menu_func`).
    pub has_menu: bool,
    /// Opaque menu argument token (`menu_arg`).
    pub menu_arg: u64,
}

/// RNA item being added, as resolved by the caller.
#[derive(Debug, Clone)]
pub struct RnaItem {
    /// Struct type name, e.g. `"NodeTree"`, `"Object"`.
    pub struct_name: String,
    /// Display name from `RNA_struct_name_get_alloc`; `None` models
    /// a null data pointer, which upstream silently skips.
    pub display_name: Option<String>,
    /// Icon from `RNA_struct_ui_icon`.
    pub type_icon: i32,
    /// `ID_REAL_USERS` for node-tree IDs; ignored otherwise.
    pub real_users: i32,
}

/// `context_path_add_generic`: append one crumb. A null pointer is
/// a no-op (the check lives here so callers stay terse); a blank
/// icon override falls back to the type icon; node trees report
/// their real user count as the indicator number.
pub fn context_path_add_generic(
    path: &mut Vec<ContextPathItem>,
    item: &RnaItem,
    icon_override: i32,
    has_handle: bool,
    has_menu: bool,
    menu_arg: u64,
) {
    let Some(name) = &item.display_name else {
        return;
    };
    let icon = if icon_override == ICON_NONE {
        item.type_icon
    } else {
        icon_override
    };
    let indicator = if item.struct_name == "NodeTree" {
        item.real_users
    } else {
        1
    };
    path.push(ContextPathItem {
        name: name.clone(),
        icon,
        icon_indicator_number: indicator,
        has_handle,
        has_menu,
        menu_arg,
    });
}

/// One recorded layout action from `template_breadcrumbs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreadcrumbAction {
    /// Outer row, aligned left, holding every crumb.
    BeginRow { align: LayoutAlign },
    /// Per-crumb sub-row, aligned left.
    BeginSubRow { align: LayoutAlign },
    SetEmboss(EmbossType),
    /// Clickable crumb (`Layout::button` with a handle function).
    Button { name: String, icon: i32 },
    /// Inert crumb (`uiItemL_ex` label).
    Label { name: String, icon: i32 },
    /// `button_icon_indicator_number_set` on the crumb button.
    SetIndicatorNumber(i32),
    /// Drop-down arrow menu (`Layout::menu_fn`).
    MenuArrow { icon: i32, menu_arg: u64 },
    /// Plain separator arrow between crumbs.
    SeparatorArrow { icon: i32 },
}

/// `template_breadcrumbs`: a left-aligned row; each crumb gets its
/// own left-aligned sub-row. Crumbs with a handle become pull-down
/// embossed buttons (pull-down adds left icon padding, keeping them
/// aligned with label icons), others plain labels. A menu crumb
/// gets an arrow menu; otherwise every crumb except the last gets
/// a separator arrow.
pub fn template_breadcrumbs(context_path: &[ContextPathItem]) -> Vec<BreadcrumbAction> {
    let mut actions = vec![BreadcrumbAction::BeginRow {
        align: LayoutAlign::Left,
    }];
    for (i, item) in context_path.iter().enumerate() {
        actions.push(BreadcrumbAction::BeginSubRow {
            align: LayoutAlign::Left,
        });
        if item.has_handle {
            actions.push(BreadcrumbAction::SetEmboss(EmbossType::Pulldown));
            actions.push(BreadcrumbAction::Button {
                name: item.name.clone(),
                icon: item.icon,
            });
        } else {
            actions.push(BreadcrumbAction::Label {
                name: item.name.clone(),
                icon: item.icon,
            });
        }
        actions.push(BreadcrumbAction::SetIndicatorNumber(
            item.icon_indicator_number,
        ));
        if item.has_menu {
            actions.push(BreadcrumbAction::SetEmboss(EmbossType::Pulldown));
            actions.push(BreadcrumbAction::MenuArrow {
                icon: ICON_RIGHTARROW_THIN,
                menu_arg: item.menu_arg,
            });
        } else if i + 1 < context_path.len() {
            actions.push(BreadcrumbAction::SeparatorArrow {
                icon: ICON_RIGHTARROW_THIN,
            });
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(struct_name: &str, name: Option<&str>) -> RnaItem {
        RnaItem {
            struct_name: struct_name.to_string(),
            display_name: name.map(str::to_string),
            type_icon: 42,
            real_users: 3,
        }
    }

    #[test]
    fn null_pointer_is_skipped() {
        let mut path = Vec::new();
        context_path_add_generic(&mut path, &item("Object", None), ICON_NONE, false, false, 0);
        assert!(path.is_empty());
    }

    #[test]
    fn icon_override_and_node_tree_users() {
        let mut path = Vec::new();
        context_path_add_generic(
            &mut path,
            &item("NodeTree", Some("Shader")),
            ICON_NONE,
            true,
            false,
            0,
        );
        assert_eq!(path[0].icon, 42);
        assert_eq!(path[0].icon_indicator_number, 3);
        context_path_add_generic(&mut path, &item("Object", Some("Cube")), 7, false, true, 9);
        assert_eq!(path[1].icon, 7);
        assert_eq!(path[1].icon_indicator_number, 1);
    }

    #[test]
    fn breadcrumbs_separators_and_menu() {
        let path = vec![
            ContextPathItem {
                name: "Scene".into(),
                icon: 1,
                icon_indicator_number: 1,
                has_handle: true,
                has_menu: false,
                menu_arg: 0,
            },
            ContextPathItem {
                name: "Cube".into(),
                icon: 2,
                icon_indicator_number: 1,
                has_handle: false,
                has_menu: true,
                menu_arg: 5,
            },
        ];
        let actions = template_breadcrumbs(&path);
        assert!(actions.contains(&BreadcrumbAction::SeparatorArrow {
            icon: ICON_RIGHTARROW_THIN
        }));
        assert!(actions.contains(&BreadcrumbAction::MenuArrow {
            icon: ICON_RIGHTARROW_THIN,
            menu_arg: 5
        }));
        // Last crumb has a menu, so exactly one separator total.
        assert_eq!(
            actions
                .iter()
                .filter(|a| matches!(a, BreadcrumbAction::SeparatorArrow { .. }))
                .count(),
            1
        );
        assert!(template_breadcrumbs(&[]).len() == 1);
    }
}

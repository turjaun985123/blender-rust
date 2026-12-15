//! Color-space selection menu (`UI_MT_color_space_select` upstream).
//!
//! The menu lists the color spaces of the color-management config,
//! grouped by their slash-separated *family* path: families below the
//! current level become sub-menus (the same menu type, re-invoked with
//! a deeper parent path in the context), spaces at the current level
//! become buttons that set the target RNA enum property to the space's
//! index and update it. At the root level a trailing "Working Space"
//! entry selects the `scene_linear` space.
//!
//! The grouping/sorting algorithm is implemented in full over
//! stand-in color spaces; the RNA property write and the live
//! menu/block construction are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_ops_color.cc";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str =
    "written-partial: live RNA enum set/update, OCIO config access, menu/block creation";

/// Menu type idname; sub-menus re-invoke this same type.
pub const COLORSPACE_MENU_ID: &str = "UI_MT_color_space_select";

/// Identifier of the working-space entry appended at the root level.
pub const WORKING_SPACE_IDENTIFIER: &str = "scene_linear";
pub const WORKING_SPACE_NAME: &str = "Working Space";
pub const WORKING_SPACE_DESCRIPTION: &str = "Working color space of the current file";

/// Menu type definition table entry, as registered upstream: the type
/// is context-dependent because its content comes from context values
/// (parent path, target pointer/property) rather than fixed data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuTypeDef {
    pub idname: &'static str,
    pub context_dependent: bool,
}

pub const COLOR_SPACE_SELECT_MENU: MenuTypeDef = MenuTypeDef {
    idname: COLORSPACE_MENU_ID,
    context_dependent: true,
};

/// Stand-in for one config color space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorSpace {
    /// Identifier/name used for the enum index lookup and label.
    pub name: String,
    /// Slash-separated family path, possibly empty.
    pub family: String,
    /// Tooltip description, possibly empty.
    pub description: String,
}

impl ColorSpace {
    pub fn new(name: &str, family: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            family: family.to_string(),
            description: description.to_string(),
        }
    }
}

/// Where the menu's target property comes from
/// (`colorspace_rna_details_from_context`): on first invocation the
/// active button supplies pointer/property and there is no parent
/// path; in a sub-menu the stored context values are reused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RnaDetailsSource {
    ActiveButton,
    StoredContext { parent_path: String },
}

/// Context values the menu reads and writes. The target is identified
/// by pointer description + property name, mirroring the
/// `colorspace_pointer_rna` / `colorspace_pointer_prop` /
/// `colorspace_parent_path` context entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ColorSpaceMenuContext {
    pub parent_path: Option<String>,
    pub pointer: Option<String>,
    pub property_name: Option<String>,
    /// Fallback from the active button, used when no parent path is
    /// stored yet.
    pub active_button_pointer: Option<String>,
    pub active_button_property: Option<String>,
}

/// Resolved target for one menu draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTarget {
    pub pointer: String,
    pub property_name: String,
    /// `None` at the root level.
    pub parent_path: Option<String>,
    pub source: RnaDetailsSource,
}

/// Resolve pointer/property/parent-path for a draw. Returns `None`
/// for an invalid context (no pointer or no property), in which case
/// upstream draws nothing.
pub fn colorspace_rna_details_from_context(
    context: &ColorSpaceMenuContext,
) -> Option<ResolvedTarget> {
    match &context.parent_path {
        None => {
            // First call: take the property from the active button.
            let pointer = context.active_button_pointer.clone()?;
            let property_name = context.active_button_property.clone()?;
            Some(ResolvedTarget {
                pointer,
                property_name,
                parent_path: None,
                source: RnaDetailsSource::ActiveButton,
            })
        }
        Some(parent_path) => {
            let pointer = context.pointer.clone()?;
            let property_name = context.property_name.clone()?;
            Some(ResolvedTarget {
                pointer,
                property_name,
                parent_path: Some(parent_path.clone()),
                source: RnaDetailsSource::StoredContext {
                    parent_path: parent_path.clone(),
                },
            })
        }
    }
}

/// One row of the drawn menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuRow {
    /// Sub-menu for a family directory below this level. Carries the
    /// context parent path the sub-menu must be invoked with.
    SubMenu {
        label: String,
        menu_idname: &'static str,
        context_parent_path: String,
    },
    /// Separator between the sub-menu group and the space buttons
    /// (only drawn when both groups are non-empty).
    Separator,
    /// Button selecting one color space.
    ColorSpaceButton {
        identifier: String,
        label: String,
        /// Quick tooltip; `None` when the description is empty.
        tooltip: Option<String>,
        /// Enum index the button writes (`..._get_named_index`).
        enum_index: i32,
    },
}

/// Recorded side effect of activating a color-space button: set the
/// enum property, then run its update callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    SetEnumProperty {
        pointer: String,
        property_name: String,
        enum_index: i32,
    },
    UpdateProperty {
        pointer: String,
        property_name: String,
    },
}

/// The drawn menu: rows plus the context values set on the column so
/// sub-menus can reuse them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorSpaceMenu {
    pub rows: Vec<MenuRow>,
    /// Context written for sub-menus (root parent path, pointer,
    /// property name).
    pub child_context: ColorSpaceMenuContext,
}

impl ColorSpaceMenu {
    /// Actions produced by activating the button at `row_index`.
    /// Non-button rows produce no actions.
    pub fn activate(&self, row_index: usize) -> Vec<MenuAction> {
        let (Some(pointer), Some(property_name)) = (
            self.child_context.pointer.clone(),
            self.child_context.property_name.clone(),
        ) else {
            return Vec::new();
        };
        match self.rows.get(row_index) {
            Some(MenuRow::ColorSpaceButton { enum_index, .. }) => vec![
                MenuAction::SetEnumProperty {
                    pointer: pointer.clone(),
                    property_name: property_name.clone(),
                    enum_index: *enum_index,
                },
                MenuAction::UpdateProperty {
                    pointer,
                    property_name,
                },
            ],
            _ => Vec::new(),
        }
    }
}

/// Group color spaces for one menu level, following the upstream
/// family-path walk:
///
/// - With a parent path, only families starting with it are
///   considered, and the prefix is stripped.
/// - An empty remainder means the space sits at this level.
/// - Otherwise the first path component of the remainder names a
///   sub-directory; sibling families that merely share a string
///   prefix (remainder not starting with `/` below the root) are
///   skipped.
/// - Sub-directories are deduplicated and sorted; spaces at this
///   level are sorted by name.
///
/// `named_index` stands in for the config's identifier -> enum index
/// lookup. Returns `None` when the context does not resolve.
pub fn colorspaces_menu_draw(
    context: &ColorSpaceMenuContext,
    color_spaces: &[ColorSpace],
    named_index: &dyn Fn(&str) -> i32,
) -> Option<ColorSpaceMenu> {
    let target = colorspace_rna_details_from_context(context)?;
    let parent_path = target.parent_path.as_deref();

    let mut subdirs: Vec<String> = Vec::new();
    let mut at_this_level: Vec<&ColorSpace> = Vec::new();

    for colorspace in color_spaces {
        let mut remaining: &str = &colorspace.family;
        if let Some(parent) = parent_path {
            let Some(stripped) = remaining.strip_prefix(parent) else {
                continue;
            };
            remaining = stripped;
        }
        if remaining.is_empty() {
            at_this_level.push(colorspace);
            continue;
        }
        // Position of the first non-slash character.
        match remaining.find(|c| c != '/') {
            Some(0) => {
                // Sibling with a similar prefix: only the root level
                // treats the first component as a sub-directory.
                if parent_path.is_some() {
                    continue;
                }
            }
            Some(pos) => {
                remaining = &remaining[pos..];
            }
            None => {
                // All slashes: no sub-directory name remains.
                continue;
            }
        }
        let dir = match remaining.find('/') {
            Some(pos) => &remaining[..pos],
            None => remaining,
        };
        if !dir.is_empty() && !subdirs.iter().any(|d| d == dir) {
            subdirs.push(dir.to_string());
        }
    }

    subdirs.sort();
    at_this_level.sort_by(|a, b| a.name.cmp(&b.name));

    // Root for child context paths: parent path plus a slash.
    let root = match parent_path {
        Some(parent) => format!("{parent}/"),
        None => String::new(),
    };

    let mut rows = Vec::new();
    for dir in &subdirs {
        rows.push(MenuRow::SubMenu {
            label: dir.clone(),
            menu_idname: COLORSPACE_MENU_ID,
            context_parent_path: format!("{root}{dir}"),
        });
    }
    if !subdirs.is_empty() && !at_this_level.is_empty() {
        rows.push(MenuRow::Separator);
    }
    for colorspace in &at_this_level {
        rows.push(color_space_button(
            &colorspace.name,
            &colorspace.name,
            &colorspace.description,
            named_index,
        ));
    }
    if parent_path.is_none() {
        rows.push(color_space_button(
            WORKING_SPACE_IDENTIFIER,
            WORKING_SPACE_NAME,
            WORKING_SPACE_DESCRIPTION,
            named_index,
        ));
    }

    Some(ColorSpaceMenu {
        rows,
        child_context: ColorSpaceMenuContext {
            parent_path: Some(root),
            pointer: Some(target.pointer),
            property_name: Some(target.property_name),
            active_button_pointer: None,
            active_button_property: None,
        },
    })
}

/// `colorspaces_menu_add_button`: a plain button with a blank icon,
/// the space name as label, and a quick tooltip when a description
/// exists. The click handler captures pointer/property/index.
fn color_space_button(
    identifier: &str,
    label: &str,
    description: &str,
    named_index: &dyn Fn(&str) -> i32,
) -> MenuRow {
    MenuRow::ColorSpaceButton {
        identifier: identifier.to_string(),
        label: label.to_string(),
        tooltip: if description.is_empty() {
            None
        } else {
            Some(description.to_string())
        },
        enum_index: named_index(identifier),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context_root() -> ColorSpaceMenuContext {
        ColorSpaceMenuContext {
            active_button_pointer: Some("Image.colorspace_settings".into()),
            active_button_property: Some("name".into()),
            ..Default::default()
        }
    }

    fn spaces() -> Vec<ColorSpace> {
        vec![
            ColorSpace::new("sRGB", "", "Display space"),
            ColorSpace::new("Linear Rec.709", "", ""),
            ColorSpace::new("ACEScg", "ACES", "ACES working space"),
            ColorSpace::new("ACES2065-1", "ACES", ""),
            ColorSpace::new("LogC", "Camera/ARRI", ""),
            ColorSpace::new("S-Log3", "Camera/Sony", ""),
            ColorSpace::new("XYZ", "CameraX", ""),
        ]
    }

    fn index_of(name: &str) -> i32 {
        match name {
            "sRGB" => 1,
            "Linear Rec.709" => 2,
            "ACEScg" => 3,
            "ACES2065-1" => 4,
            "scene_linear" => 0,
            _ => -1,
        }
    }

    #[test]
    fn root_level_groups_families_and_appends_working_space() {
        let menu = colorspaces_menu_draw(&context_root(), &spaces(), &index_of).unwrap();
        let labels: Vec<String> = menu
            .rows
            .iter()
            .map(|row| match row {
                MenuRow::SubMenu { label, .. } => format!("menu:{label}"),
                MenuRow::Separator => "---".into(),
                MenuRow::ColorSpaceButton { label, .. } => format!("but:{label}"),
            })
            .collect();
        assert_eq!(
            labels,
            vec![
                "menu:ACES",
                "menu:Camera",
                "menu:CameraX",
                "---",
                "but:Linear Rec.709",
                "but:sRGB",
                "but:Working Space",
            ]
        );
        // Child context carries the stored target for sub-menus.
        assert_eq!(menu.child_context.parent_path.as_deref(), Some(""));
        assert_eq!(menu.child_context.property_name.as_deref(), Some("name"));
    }

    #[test]
    fn sub_menu_level_lists_only_that_family() {
        let context = ColorSpaceMenuContext {
            parent_path: Some("ACES".into()),
            pointer: Some("Image.colorspace_settings".into()),
            property_name: Some("name".into()),
            ..Default::default()
        };
        let menu = colorspaces_menu_draw(&context, &spaces(), &index_of).unwrap();
        // Both ACES spaces, sorted by name; no separator, no working
        // space below the root.
        assert_eq!(menu.rows.len(), 2);
        assert!(matches!(
            &menu.rows[0],
            MenuRow::ColorSpaceButton { label, enum_index: 4, .. } if label == "ACES2065-1"
        ));
        assert!(matches!(
            &menu.rows[1],
            MenuRow::ColorSpaceButton { label, tooltip: Some(_), .. } if label == "ACEScg"
        ));
    }

    #[test]
    fn nested_family_becomes_deeper_sub_menu() {
        let context = ColorSpaceMenuContext {
            parent_path: Some("Camera".into()),
            pointer: Some("ptr".into()),
            property_name: Some("name".into()),
            ..Default::default()
        };
        let menu = colorspaces_menu_draw(&context, &spaces(), &index_of).unwrap();
        // "CameraX" is a sibling prefix and must be skipped here.
        assert_eq!(menu.rows.len(), 2);
        assert!(matches!(
            &menu.rows[0],
            MenuRow::SubMenu { label, context_parent_path, .. }
                if label == "ARRI" && context_parent_path == "Camera/ARRI"
        ));
        assert!(matches!(
            &menu.rows[1],
            MenuRow::SubMenu { label, .. } if label == "Sony"
        ));
    }

    #[test]
    fn invalid_context_draws_nothing() {
        let empty = ColorSpaceMenuContext::default();
        assert!(colorspaces_menu_draw(&empty, &spaces(), &index_of).is_none());
        let stored_without_target = ColorSpaceMenuContext {
            parent_path: Some("ACES".into()),
            ..Default::default()
        };
        assert!(colorspaces_menu_draw(&stored_without_target, &spaces(), &index_of).is_none());
    }

    #[test]
    fn activating_a_button_sets_then_updates() {
        let menu = colorspaces_menu_draw(&context_root(), &spaces(), &index_of).unwrap();
        // Row 5 is the sRGB button (enum index 1).
        assert_eq!(
            menu.activate(5),
            vec![
                MenuAction::SetEnumProperty {
                    pointer: "Image.colorspace_settings".into(),
                    property_name: "name".into(),
                    enum_index: 1,
                },
                MenuAction::UpdateProperty {
                    pointer: "Image.colorspace_settings".into(),
                    property_name: "name".into(),
                },
            ]
        );
        // Sub-menu and separator rows do nothing on activation.
        assert!(menu.activate(0).is_empty());
        assert!(menu.activate(3).is_empty());
        assert!(menu.activate(99).is_empty());
    }

    #[test]
    fn empty_description_means_no_tooltip() {
        let menu = colorspaces_menu_draw(&context_root(), &spaces(), &index_of).unwrap();
        assert!(matches!(
            &menu.rows[4],
            MenuRow::ColorSpaceButton { tooltip: None, .. }
        ));
        assert!(matches!(
            &menu.rows[6],
            MenuRow::ColorSpaceButton { identifier, tooltip: Some(tip), .. }
                if identifier == "scene_linear" && tip == WORKING_SPACE_DESCRIPTION
        ));
    }
}

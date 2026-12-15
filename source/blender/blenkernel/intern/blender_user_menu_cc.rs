//! Rust mirror of upstream `blender_user_menu.cc` (commit 7d892b4e):
//! the user-defined (quick favourites / pie) menu API.
//!
//! Upstream stores menus in intrusive `ListBase`s and allocates the item
//! payload by reinterpret-casting between `bUserMenuItem` and its `_Op`,
//! `_Menu` and `_Prop` extensions. Here the payload is a plain enum, which
//! gives the same observable behaviour (including freeing the operator
//! properties with the item) without unsafe casts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_user_menu.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Maximum length (without NUL) of the fixed DNA name/context buffers.
pub const USER_MENU_NAME_MAX: usize = 63;
/// Maximum length (without NUL) of `bUserMenuItem_Prop::context_data_path`.
pub const USER_MENU_PROP_PATH_MAX: usize = 255;

/// `eUserMenu_Type` from `DNA_userdef_types.h`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum UserMenuType {
    #[default]
    Sep = 1,
    Operator = 2,
    Menu = 3,
    Prop = 4,
}

/// Minimal ID-property stand-in: operator items own one of these and it is
/// released together with the item (`IDP_FreeProperty` upstream).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdProperty {
    pub name: String,
    pub value: String,
}

/// Payload of a menu item, one variant per `UserMenuType`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UserMenuItemKind {
    Sep,
    Operator {
        op_idname: String,
        prop: Option<Box<IdProperty>>,
        op_prop_enum: String,
        /// `wm::OpCallContext`, stored as a byte upstream.
        opcontext: u8,
    },
    Menu {
        mt_idname: String,
    },
    Prop {
        context_data_path: String,
        prop_id: String,
        prop_index: i32,
    },
}

impl UserMenuItemKind {
    pub fn menu_type(&self) -> UserMenuType {
        match self {
            Self::Sep => UserMenuType::Sep,
            Self::Operator { .. } => UserMenuType::Operator,
            Self::Menu { .. } => UserMenuType::Menu,
            Self::Prop { .. } => UserMenuType::Prop,
        }
    }
}

/// `bUserMenuItem` plus its type-specific extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserMenuItem {
    pub ui_name: String,
    pub kind: UserMenuItemKind,
}

impl UserMenuItem {
    pub fn menu_type(&self) -> UserMenuType {
        self.kind.menu_type()
    }
}

/// `bUserMenu`: one menu for a (space type, context) pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserMenu {
    pub space_type: u8,
    pub context: String,
    pub items: Vec<UserMenuItem>,
}

fn truncate(mut s: String, max: usize) -> String {
    // DNA buffers are byte arrays filled with STRNCPY; truncating on a char
    // boundary is the closest safe equivalent.
    while s.len() > max {
        s.pop();
    }
    s
}

/// `BKE_blender_user_menu_find`: first menu matching space type and context.
pub fn bke_blender_user_menu_find<'a>(
    menus: &'a [UserMenu],
    space_type: u8,
    context: &str,
) -> Option<&'a UserMenu> {
    menus
        .iter()
        .find(|um| um.space_type == space_type && um.context == context)
}

/// Mutable counterpart of [`bke_blender_user_menu_find`].
pub fn bke_blender_user_menu_find_mut<'a>(
    menus: &'a mut [UserMenu],
    space_type: u8,
    context: &str,
) -> Option<&'a mut UserMenu> {
    menus
        .iter_mut()
        .find(|um| um.space_type == space_type && um.context == context)
}

/// `BKE_blender_user_menu_ensure`: find, or create and prepend (`BLI_addhead`)
/// a new empty menu. Returns the index of the menu in `menus`.
pub fn bke_blender_user_menu_ensure(
    menus: &mut Vec<UserMenu>,
    space_type: u8,
    context: &str,
) -> usize {
    if let Some(index) = menus
        .iter()
        .position(|um| um.space_type == space_type && um.context == context)
    {
        return index;
    }
    menus.insert(
        0,
        UserMenu {
            space_type,
            context: truncate(context.to_owned(), USER_MENU_NAME_MAX),
            items: Vec::new(),
        },
    );
    0
}

/// `BKE_blender_user_menu_item_add`: append (`BLI_addtail`) a zero-initialised
/// item of the given type and return its index.
pub fn bke_blender_user_menu_item_add(
    items: &mut Vec<UserMenuItem>,
    menu_type: UserMenuType,
) -> usize {
    let kind = match menu_type {
        UserMenuType::Sep => UserMenuItemKind::Sep,
        UserMenuType::Operator => UserMenuItemKind::Operator {
            op_idname: String::new(),
            prop: None,
            op_prop_enum: String::new(),
            opcontext: 0,
        },
        UserMenuType::Menu => UserMenuItemKind::Menu {
            mt_idname: String::new(),
        },
        UserMenuType::Prop => UserMenuItemKind::Prop {
            context_data_path: String::new(),
            prop_id: String::new(),
            prop_index: 0,
        },
    };
    items.push(UserMenuItem {
        ui_name: String::new(),
        kind,
    });
    items.len() - 1
}

/// `BKE_blender_user_menu_item_free`: drop one item (its operator properties
/// are dropped with it). Returns the removed item for inspection.
pub fn bke_blender_user_menu_item_free(
    items: &mut Vec<UserMenuItem>,
    index: usize,
) -> Option<UserMenuItem> {
    if index < items.len() {
        Some(items.remove(index))
    } else {
        None
    }
}

/// `BKE_blender_user_menu_item_free_list`: free every item, leaving an empty
/// list. Returns how many items were freed.
pub fn bke_blender_user_menu_item_free_list(items: &mut Vec<UserMenuItem>) -> usize {
    let count = items.len();
    items.clear();
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_prepends_and_finds() {
        let mut menus = Vec::new();
        bke_blender_user_menu_ensure(&mut menus, b'V', "object");
        bke_blender_user_menu_ensure(&mut menus, b'V', "mesh");
        // New menus go to the head of the list.
        assert_eq!(menus[0].context, "mesh");
        assert_eq!(menus[1].context, "object");
        // Ensuring an existing pair does not duplicate it.
        let again = bke_blender_user_menu_ensure(&mut menus, b'V', "object");
        assert_eq!(menus.len(), 2);
        assert_eq!(menus[again].context, "object");
        assert!(bke_blender_user_menu_find(&menus, b'V', "object").is_some());
        assert!(bke_blender_user_menu_find(&menus, b'I', "object").is_none());
        assert!(bke_blender_user_menu_find(&menus, b'V', "curve").is_none());
    }

    #[test]
    fn item_add_free() {
        let mut items = Vec::new();
        bke_blender_user_menu_item_add(&mut items, UserMenuType::Sep);
        let op = bke_blender_user_menu_item_add(&mut items, UserMenuType::Operator);
        bke_blender_user_menu_item_add(&mut items, UserMenuType::Menu);
        bke_blender_user_menu_item_add(&mut items, UserMenuType::Prop);
        assert_eq!(items.len(), 4);
        assert_eq!(items[op].menu_type(), UserMenuType::Operator);
        let removed = bke_blender_user_menu_item_free(&mut items, op).unwrap();
        assert_eq!(removed.menu_type(), UserMenuType::Operator);
        assert_eq!(items.len(), 3);
        assert!(bke_blender_user_menu_item_free(&mut items, 99).is_none());
        assert_eq!(bke_blender_user_menu_item_free_list(&mut items), 3);
        assert!(items.is_empty());
    }
}

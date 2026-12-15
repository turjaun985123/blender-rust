//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender_user_menu.hh` (commit 7d892b4e).
//! User-defined quick menus stored in preferences.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender_user_menu.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: bUserMenu/bUserMenuItem reduced to the fields this header operations touch (DNA layout is DNA_userdef_types.h)";

/// User menu item type (upstream `eUserMenu_Type`, a `char` enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum UserMenuType {
    Operator = 0,
    Menu = 1,
    Property = 2,
}
impl UserMenuType {
    pub fn from_char(c: i8) -> Option<Self> {
        match c { 0 => Some(Self::Operator), 1 => Some(Self::Menu), 2 => Some(Self::Property), _ => None }
    }
}

/// One item in a user menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BUserMenuItem {
    pub item_type: UserMenuType,
    pub op_idname: String,
    pub prop_id: String,
    pub rna_path: String,
    pub label: String,
}
impl BUserMenuItem {
    pub fn new(item_type: UserMenuType) -> Self {
        Self { item_type, op_idname: String::new(), prop_id: String::new(),
               rna_path: String::new(), label: String::new() }
    }
}

/// A user menu for one space type and context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BUserMenu {
    pub space_type: i8,
    pub context: String,
    pub items: Vec<BUserMenuItem>,
}

pub fn bke_blender_user_menu_find<'a>(
    lb: &'a [BUserMenu], space_type: i8, context: &str,
) -> Option<&'a BUserMenu> {
    lb.iter().find(|m| m.space_type == space_type && m.context == context)
}
/// Find or append the menu for (`space_type`, `context`); returns index.
pub fn bke_blender_user_menu_ensure(lb: &mut Vec<BUserMenu>, space_type: i8, context: &str) -> usize {
    if let Some(i) = lb.iter().position(|m| m.space_type == space_type && m.context == context) {
        return i;
    }
    lb.push(BUserMenu { space_type, context: context.to_owned(), items: Vec::new() });
    lb.len() - 1
}
/// Append an item of `item_type`; returns its index in the list.
pub fn bke_blender_user_menu_item_add(lb: &mut Vec<BUserMenuItem>, item_type: UserMenuType) -> usize {
    lb.push(BUserMenuItem::new(item_type));
    lb.len() - 1
}
pub fn bke_blender_user_menu_item_free(_umi: BUserMenuItem) {}
pub fn bke_blender_user_menu_item_free_list(lb: &mut Vec<BUserMenuItem>) { lb.clear(); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn find_ensure_items() {
        let mut menus = Vec::new();
        let i = bke_blender_user_menu_ensure(&mut menus, 4, "object");
        assert_eq!(bke_blender_user_menu_ensure(&mut menus, 4, "object"), i);
        assert!(bke_blender_user_menu_find(&menus, 4, "object").is_some());
        assert!(bke_blender_user_menu_find(&menus, 4, "edit").is_none());
        let mut items = Vec::new();
        bke_blender_user_menu_item_add(&mut items, UserMenuType::Operator);
        assert_eq!(items.len(), 1);
        bke_blender_user_menu_item_free_list(&mut items);
        assert!(items.is_empty());
    }
}

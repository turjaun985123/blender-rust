//! Quick-favourites (user) menus: find/ensure, item add/find/remove, draw plan.
pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screen_user_menu.cc";
pub const ORIGINAL_LINES: u32 = 402;
pub const STATUS: &str = "written-partial: live RNA path resolution, asset-library loading and uiLayout drawing omitted";

pub const MENU_IDNAME: &str = "SCREEN_MT_user_menu";
pub const SPACE_TOPBAR: i32 = 18;
pub const SPACE_PROPERTIES: i32 = 4;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_NODE: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserMenuItemType { Operator, Menu, Prop, Separator }

#[derive(Clone, Debug, PartialEq)]
pub enum UserMenuItem {
    Operator { ui_name: String, op_idname: String, opcontext: i8,
               op_prop_enum: String, prop: Option<Vec<(String, String)>> },
    Menu { ui_name: String, mt_idname: String },
    Prop { ui_name: String, context_data_path: String, prop_id: String, prop_index: i32 },
}
impl UserMenuItem {
    pub fn item_type(&self) -> UserMenuItemType {
        match self { Self::Operator{..} => UserMenuItemType::Operator,
                     Self::Menu{..} => UserMenuItemType::Menu,
                     Self::Prop{..} => UserMenuItemType::Prop }
    }
    pub fn ui_name(&self) -> &str {
        match self { Self::Operator{ui_name,..}|Self::Menu{ui_name,..}|Self::Prop{ui_name,..} => ui_name }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserMenu { pub spacetype: i32, pub context: String, pub items: Vec<UserMenuItem> }

#[derive(Clone, Debug, Default)]
pub struct UserMenus { pub menus: Vec<UserMenu> }
impl UserMenus {
    pub fn find(&self, spacetype: i32, context: &str) -> Option<usize> {
        self.menus.iter().position(|m| m.spacetype == spacetype && m.context == context)
    }
    pub fn ensure(&mut self, spacetype: i32, context: &str) -> usize {
        if let Some(i) = self.find(spacetype, context) { return i; }
        self.menus.push(UserMenu { spacetype, context: context.into(), items: Vec::new() });
        self.menus.len() - 1
    }
}

/// `screen_menu_context_string`: node editor keys on tree idname, else mode.
pub fn screen_menu_context_string(spacetype: i32, node_tree_idname: &str, mode_string: &str) -> String {
    if spacetype == SPACE_NODE { node_tree_idname.into() } else { mode_string.into() }
}

/// `ED_screen_user_menus_find`: up to 3 menus — current space, topbar
/// (unless already topbar), properties (only from View3D). None if no space.
pub fn ed_screen_user_menus_find(
    menus: &UserMenus, space: Option<i32>, node_tree: &str, mode: &str,
) -> Option<[Option<usize>; 3]> {
    let spacetype = space?;
    let context = screen_menu_context_string(spacetype, node_tree, mode);
    Some([
        menus.find(spacetype, &context),
        if spacetype != SPACE_TOPBAR { menus.find(SPACE_TOPBAR, mode) } else { None },
        if spacetype == SPACE_VIEW3D { menus.find(SPACE_PROPERTIES, mode) } else { None },
    ])
}
pub fn ed_screen_user_menu_ensure(menus: &mut UserMenus, spacetype: i32, node_tree: &str, mode: &str) -> usize {
    let context = screen_menu_context_string(spacetype, node_tree, mode);
    menus.ensure(spacetype, &context)
}

fn props_equal(a: &Option<Vec<(String,String)>>, b: &Option<Vec<(String,String)>>, strict: bool) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            if strict { x == y }
            else { x.iter().all(|kv| y.contains(kv)) } // subset when not strict
        }
        _ => !strict,
    }
}

/// `ED_screen_user_menu_item_find_operator`: idname + opcontext must match;
/// property equality strict only when both sides carry props; a stored
/// op_prop_enum must match, empty stored enum matches anything.
pub fn find_operator(items: &[UserMenuItem], op_idname: &str,
                     prop: &Option<Vec<(String,String)>>, op_prop_enum: &str,
                     opcontext: i8) -> Option<usize> {
    items.iter().position(|it| match it {
        UserMenuItem::Operator { op_idname: id, opcontext: ctx, op_prop_enum: e, prop: p, .. } => {
            let strict = prop.is_some() && p.is_some();
            id == op_idname && *ctx == opcontext
                && props_equal(prop, p, strict)
                && (e.is_empty() || e == op_prop_enum)
        }
        _ => false,
    })
}
pub fn find_menu(items: &[UserMenuItem], mt_idname: &str) -> Option<usize> {
    items.iter().position(|it| matches!(it, UserMenuItem::Menu{mt_idname: id,..} if id == mt_idname))
}
pub fn find_prop(items: &[UserMenuItem], context_data_path: &str, prop_id: &str, prop_index: i32) -> Option<usize> {
    items.iter().position(|it| match it {
        UserMenuItem::Prop { context_data_path: c, prop_id: p, prop_index: i, .. } =>
            c == context_data_path && p == prop_id && *i == prop_index,
        _ => false,
    })
}

pub fn add_operator(items: &mut Vec<UserMenuItem>, ui_name: &str, op_idname: &str,
                    prop: Option<Vec<(String,String)>>, op_prop_enum: &str, opcontext: i8) -> usize {
    items.push(UserMenuItem::Operator { ui_name: ui_name.into(), op_idname: op_idname.into(),
        opcontext, op_prop_enum: op_prop_enum.into(), prop });
    items.len() - 1
}
pub fn add_menu(items: &mut Vec<UserMenuItem>, ui_name: &str, mt_idname: &str) -> usize {
    items.push(UserMenuItem::Menu { ui_name: ui_name.into(), mt_idname: mt_idname.into() });
    items.len() - 1
}
pub fn add_prop(items: &mut Vec<UserMenuItem>, ui_name: &str, context_data_path: &str,
                prop_id: &str, prop_index: i32) -> usize {
    items.push(UserMenuItem::Prop { ui_name: ui_name.into(),
        context_data_path: context_data_path.into(), prop_id: prop_id.into(), prop_index });
    items.len() - 1
}
pub fn remove_item(items: &mut Vec<UserMenuItem>, idx: usize) -> Option<UserMenuItem> {
    if idx < items.len() { Some(items.remove(idx)) } else { None }
}

/// Draw plan for one item (`screen_user_menu_draw` decision logic):
/// missing operator/menu/prop becomes a "Missing: ..." label; operator with
/// op_prop_enum draws as enum menu; asset-referencing operators are skipped
/// until libraries load, and skipped if the asset is online-only/missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawEntry {
    OperatorButton { ui_name: String, op_idname: String },
    OperatorEnumMenu { ui_name: String, op_idname: String, prop_enum: String },
    SubMenu { ui_name: String, mt_idname: String },
    PropField { ui_name: String, data_path: String, prop_id: String, prop_index: i32 },
    MissingLabel(String),
    Separator,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetRefState { NotAssetRef, LibrariesLoading, OnlineOnly, Missing, Ready }

pub fn draw_plan(items: &[UserMenuItem],
                 known_operators: &[&str], known_menus: &[&str],
                 resolvable_props: &[(&str, &str)],
                 asset_state: AssetRefState) -> Vec<DrawEntry> {
    let mut out = Vec::new();
    for it in items {
        match it {
            UserMenuItem::Operator { ui_name, op_idname, op_prop_enum, .. } => {
                if !known_operators.contains(&op_idname.as_str()) {
                    out.push(DrawEntry::MissingLabel(format!("Missing: {op_idname}")));
                } else if !op_prop_enum.is_empty() {
                    out.push(DrawEntry::OperatorEnumMenu { ui_name: ui_name.clone(),
                        op_idname: op_idname.clone(), prop_enum: op_prop_enum.clone() });
                } else if matches!(asset_state, AssetRefState::LibrariesLoading
                    | AssetRefState::OnlineOnly | AssetRefState::Missing) {
                    // handle_operator_asset_reference_props suppresses the row.
                    continue;
                } else {
                    out.push(DrawEntry::OperatorButton { ui_name: ui_name.clone(),
                        op_idname: op_idname.clone() });
                }
            }
            UserMenuItem::Menu { ui_name, mt_idname } => {
                if known_menus.contains(&mt_idname.as_str()) {
                    out.push(DrawEntry::SubMenu { ui_name: ui_name.clone(), mt_idname: mt_idname.clone() });
                } else {
                    out.push(DrawEntry::MissingLabel(format!("Missing: {mt_idname}")));
                }
            }
            UserMenuItem::Prop { ui_name, context_data_path, prop_id, prop_index } => {
                if resolvable_props.contains(&(context_data_path.as_str(), prop_id.as_str())) {
                    out.push(DrawEntry::PropField { ui_name: ui_name.clone(),
                        data_path: context_data_path.clone(), prop_id: prop_id.clone(),
                        prop_index: *prop_index });
                } else {
                    out.push(DrawEntry::MissingLabel(format!("Missing: {context_data_path}.{prop_id}")));
                }
            }
        }
    }
    out
}

/// Empty-menu placeholder labels shown upstream.
pub const EMPTY_LABELS: [&str; 2] = [
    "No menu items found",
    "Right click on buttons to add them to this menu",
];

pub struct MenuTypeDef { pub idname: &'static str, pub draw: &'static str, pub listener: &'static str }
pub const MENU_TYPE: MenuTypeDef = MenuTypeDef {
    idname: MENU_IDNAME, draw: "screen_user_menu_draw",
    listener: "asset_reading_region_listen_fn",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn find_three_menus() {
        let mut m = UserMenus::default();
        m.ensure(SPACE_VIEW3D, "OBJECT"); m.ensure(SPACE_TOPBAR, "OBJECT"); m.ensure(SPACE_PROPERTIES, "OBJECT");
        let found = ed_screen_user_menus_find(&m, Some(SPACE_VIEW3D), "", "OBJECT").unwrap();
        assert!(found.iter().all(|x| x.is_some()));
        let top = ed_screen_user_menus_find(&m, Some(SPACE_TOPBAR), "", "OBJECT").unwrap();
        assert!(top[1].is_none() && top[2].is_none());
        assert!(ed_screen_user_menus_find(&m, None, "", "OBJECT").is_none());
    }
    #[test] fn node_context_uses_tree() {
        assert_eq!(screen_menu_context_string(SPACE_NODE, "ShaderNodeTree", "OBJECT"), "ShaderNodeTree");
        assert_eq!(screen_menu_context_string(SPACE_VIEW3D, "x", "EDIT_MESH"), "EDIT_MESH");
    }
    #[test] fn operator_matching_rules() {
        let mut items = Vec::new();
        add_operator(&mut items, "Cube", "MESH_OT_primitive_cube_add", None, "", 0);
        assert_eq!(find_operator(&items, "MESH_OT_primitive_cube_add", &None, "anything", 0), Some(0));
        assert_eq!(find_operator(&items, "MESH_OT_primitive_cube_add", &None, "", 1), None);
        let mut items2 = Vec::new();
        add_operator(&mut items2, "Shade", "OBJECT_OT_shade_smooth",
                     Some(vec![("use_auto_smooth".into(), "true".into())]), "mode", 0);
        assert!(find_operator(&items2, "OBJECT_OT_shade_smooth",
            &Some(vec![("use_auto_smooth".into(), "true".into())]), "mode", 0).is_some());
        assert!(find_operator(&items2, "OBJECT_OT_shade_smooth",
            &Some(vec![("use_auto_smooth".into(), "false".into())]), "mode", 0).is_none());
        assert!(find_operator(&items2, "OBJECT_OT_shade_smooth", &None, "other", 0).is_none());
    }
    #[test] fn draw_plan_missing_and_asset_skip() {
        let mut items = Vec::new();
        add_operator(&mut items, "Gone", "XX_OT_gone", None, "", 0);
        add_menu(&mut items, "Add", "VIEW3D_MT_add");
        add_prop(&mut items, "Loc", "object", "location", 0);
        let plan = draw_plan(&items, &[], &["VIEW3D_MT_add"], &[], AssetRefState::Ready);
        assert_eq!(plan.len(), 3);
        assert!(matches!(&plan[0], DrawEntry::MissingLabel(s) if s.contains("XX_OT_gone")));
        assert!(matches!(&plan[2], DrawEntry::MissingLabel(s) if s == "Missing: object.location"));
        let mut items2 = Vec::new();
        add_operator(&mut items2, "Brush", "BRUSH_OT_asset_activate", None, "", 0);
        assert!(draw_plan(&items2, &["BRUSH_OT_asset_activate"], &[], &[],
                           AssetRefState::LibrariesLoading).is_empty());
    }
    #[test] fn add_find_remove_prop_menu() {
        let mut items = Vec::new();
        add_menu(&mut items, "Add", "VIEW3D_MT_add");
        add_prop(&mut items, "Loc", "object", "location", 2);
        assert_eq!(find_menu(&items, "VIEW3D_MT_add"), Some(0));
        assert_eq!(find_prop(&items, "object", "location", 2), Some(1));
        assert!(remove_item(&mut items, 0).is_some());
        assert_eq!(items.len(), 1);
    }
}

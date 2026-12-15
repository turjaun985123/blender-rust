//! Button/panel context menus: shortcut assignment, Quick
//! Favorites (user menu), and the big conditional menu built for
//! a hovered button (keyframes, drivers, overrides, reset/copy,
//! path/asset/link extras, docs, region tools).
//!
//! RNA/keymap/layout execution are stand-ins: the caller supplies
//! a resolved button snapshot, and builders return ordered menu
//! items (operator idname, label, icon, `all` flag) plus actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_context_menu.cc";
pub const ORIGINAL_LINES: u32 = 1524;
pub const STATUS: &str = "written-partial: live RNA/keymap/user-menu storage, Python label lookup and popup execution recorded as items/actions; developer edit-source entries summarized";

pub const ICON_NONE: i32 = 0;
pub const ICON_HAND: i32 = 1;
pub const ICON_KEY_HLT: i32 = 2;
pub const ICON_KEY_DEHLT: i32 = 3;
pub const ICON_GRAPH: i32 = 4;
pub const ICON_COPYDOWN: i32 = 5;
pub const ICON_DOWNLOAD: i32 = 6;
pub const ICON_VIEWZOOM: i32 = 7;
/// Separator char embedding a shortcut in a label (`UI_SEP_CHAR`).
pub const SEP_CHAR: char = '\x1f';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonType {
    Label,
    Image,
    Tab,
    Menu,
    ButMenu,
    SearchMenu,
    ViewItem,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyType {
    Boolean,
    Enum,
    Int,
    Float,
    String,
    Pointer,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertySubType {
    None,
    FilePath,
    DirPath,
    Other,
}

/// Button flag bits read by the menu builder.
pub mod but_flag {
    pub const DISABLED: u64 = 1 << 0;
    pub const ANIMATED_KEY: u64 = 1 << 1;
    pub const ANIMATED: u64 = 1 << 2;
    pub const DRIVEN: u64 = 1 << 3;
    pub const DYNAMIC_OVERRIDDEN: u64 = 1 << 4;
    pub const OVERRIDDEN: u64 = 1 << 5;
    pub const HAS_SEP_CHAR: u64 = 1 << 6;
}

/// Resolved button snapshot.
#[derive(Debug, Clone, Default)]
pub struct ButtonContext {
    pub button_type: Option<ButtonType>,
    pub flag: u64,
    pub title: String,
    pub draw_string: String,
    /// Operator button: idname + serialized properties.
    pub operator: Option<String>,
    pub operator_props: Vec<(String, String)>,
    pub op_context: String,
    /// RNA property button.
    pub has_rna: bool,
    pub property_type: Option<PropertyType>,
    pub property_subtype: PropertySubType,
    pub property_id: String,
    pub struct_id: String,
    pub rna_index: i32,
    pub array_length: usize,
    pub enum_flag: bool,
    pub enum_identifier: Option<String>,
    /// Full data path resolved from context, if resolvable.
    pub data_path: Option<String>,
    pub member_id_data_path: Option<String>,
    pub is_idprop: bool,
    pub anim_editable: bool,
    pub path_from_id_ok: bool,
    pub lib_overridable: bool,
    pub dyn_overridable: bool,
    pub owner_id_present: bool,
    /// Menu/panel/asset-shelf buttons.
    pub menu_type: Option<String>,
    pub panel_type: Option<String>,
    pub asset_shelf_type: Option<String>,
    pub enum_menu_operator: Option<(String, String)>,
    pub parent_enum: Option<Box<ButtonContext>>,
    pub in_menu_block: bool,
    /// Extras.
    pub tab_menu: Option<String>,
    pub opens_link: Option<String>,
    pub operator_filepath: Option<String>,
    pub filepath_exists: bool,
    pub filepath_is_file: bool,
    pub filepath_is_relative: bool,
    pub base_path: String,
    pub string_value: String,
    pub asset_online_only: bool,
    pub has_asset_reference: bool,
    pub is_node_tool: bool,
    pub view_item_menu: Vec<MenuItem>,
    pub can_mark_asset: bool,
    pub liboverride_menu_poll: bool,
    pub jump_target: bool,
    pub manual_id: Option<String>,
    pub developer_ui: bool,
    pub region_type: RegionType,
    pub space_is_properties: bool,
    pub block_is_popup: bool,
    pub inside_list_row: bool,
    pub list_menu_type: Option<String>,
    pub has_context_store: bool,
}

impl Default for PropertySubType {
    fn default() -> Self {
        PropertySubType::None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegionType {
    #[default]
    Window,
    Header,
    ToolHeader,
    NavBar,
    Footer,
    Ui,
    Tools,
    Other,
}

impl ButtonContext {
    pub fn is_array(&self) -> bool {
        self.array_length != 0
    }
    pub fn is_array_component(&self) -> bool {
        self.is_array() && self.rna_index != -1
    }
    pub fn is_whole_array(&self) -> bool {
        self.is_array() && self.rna_index == -1
    }
    pub fn is_anim(&self) -> bool {
        // Second, slower test: path from ID must check out.
        self.anim_editable && self.path_from_id_ok
    }
    fn flag(&self, f: u64) -> bool {
        self.flag & f != 0
    }
}

/// One menu row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    Separator,
    Label { text: String, icon: i32 },
    Operator {
        idname: String,
        label: String,
        icon: i32,
        /// `all` boolean property when the operator takes one.
        all: Option<bool>,
        props: Vec<(String, String)>,
    },
    /// Boolean/enum property row (`layout.prop`).
    Prop { property: String, label: String, icon: i32 },
    Menu { idname: String, label: String, icon: i32 },
    /// Callback button (e.g. Copy Link).
    Callback { label: String, icon: i32, action: String },
}

fn op(idname: &str, label: &str, icon: i32) -> MenuItem {
    MenuItem::Operator {
        idname: idname.to_string(),
        label: label.to_string(),
        icon,
        all: None,
        props: Vec::new(),
    }
}
fn op_all(idname: &str, label: &str, icon: i32, all: bool) -> MenuItem {
    MenuItem::Operator {
        idname: idname.to_string(),
        label: label.to_string(),
        icon,
        all: Some(all),
        props: Vec::new(),
    }
}

/// All/single pair used throughout for array components.
fn push_all_single(items: &mut Vec<MenuItem>, idname: &str, all_label: &str, single_label: &str, icon: i32) {
    items.push(op_all(idname, all_label, icon, true));
    items.push(op_all(idname, single_label, ICON_NONE, false));
}

/// Shortcut binding target: operator idname + IDProperty group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutTarget {
    pub idname: String,
    pub props: Vec<(String, String)>,
}

/// `shortcut_property_from_rna`.
pub fn shortcut_property_from_rna(but: &ButtonContext) -> Option<Vec<(String, String)>> {
    but.data_path
        .as_ref()
        .map(|p| vec![("data_path".to_string(), p.clone())])
}

/// `shortcut_property_from_rna_for_enum`: data path + enum value.
pub fn shortcut_property_from_rna_for_enum(
    parent: &ButtonContext,
    but: &ButtonContext,
) -> Option<Vec<(String, String)>> {
    let path = parent.data_path.as_ref()?;
    let identifier = but.enum_identifier.as_ref()?;
    Some(vec![
        ("data_path".to_string(), path.clone()),
        ("value".to_string(), identifier.clone()),
    ])
}

/// `shortcut_get_operator_property`: resolve which operator a
/// shortcut for this button would invoke, in upstream priority:
/// operator, boolean/enum RNA, enum-menu item, menu, asset shelf,
/// panel.
pub fn shortcut_get_operator_property(but: &ButtonContext) -> Option<ShortcutTarget> {
    if let Some(idname) = &but.operator {
        return Some(ShortcutTarget {
            idname: idname.clone(),
            props: but.operator_props.clone(),
        });
    }
    if but.has_rna {
        match but.property_type {
            Some(PropertyType::Boolean) => {
                return Some(ShortcutTarget {
                    idname: "WM_OT_context_toggle".into(),
                    props: shortcut_property_from_rna(but)?,
                });
            }
            Some(PropertyType::Enum) => {
                let is_enum_menu = but.button_type == Some(ButtonType::Menu) || but.enum_flag;
                let props = if is_enum_menu {
                    shortcut_property_from_rna(but)?
                } else {
                    shortcut_property_from_rna_for_enum(but, but)?
                };
                return Some(ShortcutTarget {
                    idname: if is_enum_menu {
                        "WM_OT_context_menu_enum".into()
                    } else {
                        "WM_OT_context_set_enum".into()
                    },
                    props,
                });
            }
            _ => {}
        }
    }
    if but.button_type == Some(ButtonType::ButMenu) && but.in_menu_block {
        if let Some(parent) = &but.parent_enum {
            if parent.property_type == Some(PropertyType::Enum) {
                return Some(ShortcutTarget {
                    idname: "WM_OT_context_set_enum".into(),
                    props: shortcut_property_from_rna_for_enum(parent, but)?,
                });
            }
        }
    }
    if let Some(mt) = &but.menu_type {
        return Some(ShortcutTarget {
            idname: "WM_OT_call_menu".into(),
            props: vec![("name".into(), mt.clone())],
        });
    }
    if let Some(shelf) = &but.asset_shelf_type {
        return Some(ShortcutTarget {
            idname: "WM_OT_call_asset_shelf_popover".into(),
            props: vec![("name".into(), shelf.clone())],
        });
    }
    if let Some(pt) = &but.panel_type {
        return Some(ShortcutTarget {
            idname: "WM_OT_call_panel".into(),
            props: vec![("name".into(), pt.clone())],
        });
    }
    None
}

/// Keymap item stand-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMapItem {
    pub idname: String,
    pub props: Vec<(String, String)>,
    pub event_type: String,
    pub is_keyboard: bool,
    pub keymap: String,
}

/// `shortcut_find`: active keymaps first, then the guessed keymap
/// (so e.g. Object Mode shortcuts show in Properties).
pub fn shortcut_find(
    target: &ShortcutTarget,
    active: &[KeyMapItem],
    guessed_keymap: Option<&str>,
    all_keymaps: &[KeyMapItem],
) -> Option<KeyMapItem> {
    let matches = |kmi: &KeyMapItem| kmi.idname == target.idname && kmi.props == target.props;
    if let Some(kmi) = active.iter().find(|k| matches(k)) {
        return Some(kmi.clone());
    }
    let km = guessed_keymap?;
    all_keymaps
        .iter()
        .find(|k| k.keymap == km && matches(k))
        .cloned()
}

/// `but_shortcut_name_func`: refresh the button's shortcut suffix,
/// stripping it when no binding exists.
pub fn but_shortcut_name(shortcut: Option<&str>) -> Option<String> {
    shortcut.map(str::to_string)
}

/// Shortcut edit popup (`menu_change_shortcut` /
/// `menu_add_shortcut`): hand label + full-event type property.
pub fn shortcut_popup_items(change: bool) -> Vec<MenuItem> {
    vec![
        MenuItem::Label {
            text: if change { "Change Shortcut...".into() } else { "Assign Shortcut...".into() },
            icon: ICON_HAND,
        },
        MenuItem::Prop {
            property: "type".into(),
            label: String::new(),
            icon: ICON_NONE,
        },
    ]
}

/// Actions from cancelling/removing a shortcut assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutAction {
    RemoveKeyMapItem { idname: String },
    RefreshButtonShortcut,
}
pub fn remove_shortcut(but: &ButtonContext) -> Vec<ShortcutAction> {
    match shortcut_get_operator_property(but) {
        Some(target) => vec![
            ShortcutAction::RemoveKeyMapItem { idname: target.idname },
            ShortcutAction::RefreshButtonShortcut,
        ],
        None => Vec::new(),
    }
}

/// `but_is_user_menu_compatible` (Quick Favorites).
pub fn but_is_user_menu_compatible(but: &ButtonContext) -> bool {
    if but.operator.is_some() {
        return true;
    }
    if but.has_rna && but.property_type == Some(PropertyType::Boolean) {
        return but.data_path.is_some();
    }
    but.menu_type.is_some() || but.enum_menu_operator.is_some()
}

/// User-menu (Quick Favorites) item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserMenuItem {
    Operator { idname: String, label: String, prop_id: String, context: String },
    Prop { label: String, data_path: String, prop_id: String, index: i32 },
    Menu { label: String, menu_type: String },
}

/// Property identifier for user-menu storage: idprops use the
/// Python path form, others the plain identifier.
fn user_menu_prop_id(but: &ButtonContext) -> String {
    if but.is_idprop {
        format!("[\"{}\"]", but.property_id)
    } else {
        but.property_id.clone()
    }
}

/// `but_user_menu_find`.
pub fn but_user_menu_find(but: &ButtonContext, items: &[UserMenuItem]) -> Option<usize> {
    if let Some(idname) = &but.operator {
        return items.iter().position(|item| {
            matches!(item, UserMenuItem::Operator { idname: i, context, .. }
                if i == idname && context == &but.op_context)
        });
    }
    if but.has_rna {
        let path = but.member_id_data_path.as_ref()?;
        let prop_id = user_menu_prop_id(but);
        return items.iter().position(|item| {
            matches!(item, UserMenuItem::Prop { data_path, prop_id: p, index, .. }
                if data_path == path && p == &prop_id && *index == but.rna_index)
        });
    }
    if let Some((idname, prop_id)) = &but.enum_menu_operator {
        return items.iter().position(|item| {
            matches!(item, UserMenuItem::Operator { idname: i, prop_id: p, .. }
                if i == idname && p == prop_id)
        });
    }
    if let Some(mt) = &but.menu_type {
        return items
            .iter()
            .position(|item| matches!(item, UserMenuItem::Menu { menu_type, .. } if menu_type == mt));
    }
    None
}

/// `but_user_menu_add`: label from draw string, falling back to
/// the operator name; RNA props ignore the draw string.
pub fn but_user_menu_add(but: &ButtonContext, operator_name: &str) -> Option<UserMenuItem> {
    if let Some(idname) = &but.operator {
        let label = if but.draw_string.is_empty() {
            operator_name.to_string()
        } else {
            but.draw_string.clone()
        };
        return Some(UserMenuItem::Operator {
            idname: idname.clone(),
            label,
            prop_id: String::new(),
            context: but.op_context.clone(),
        });
    }
    if but.has_rna {
        return Some(UserMenuItem::Prop {
            label: String::new(),
            data_path: but.member_id_data_path.clone()?,
            prop_id: user_menu_prop_id(but),
            index: but.rna_index,
        });
    }
    if let Some(mt) = &but.menu_type {
        return Some(UserMenuItem::Menu {
            label: but.draw_string.clone(),
            menu_type: mt.clone(),
        });
    }
    if let Some((idname, prop_id)) = &but.enum_menu_operator {
        return Some(UserMenuItem::Operator {
            idname: idname.clone(),
            label: operator_name.to_string(),
            prop_id: prop_id.clone(),
            context: but.op_context.clone(),
        });
    }
    None
}

/// Resolve a possibly-relative path against the owner ID base.
pub fn resolve_path(but: &ButtonContext, filepath: &str) -> Option<String> {
    if but.filepath_is_relative {
        if !but.owner_id_present || but.base_path.is_empty() {
            return None;
        }
        Some(format!("{}/{}", but.base_path.trim_end_matches('/'), filepath.trim_start_matches("//")))
    } else {
        Some(filepath.to_string())
    }
}

/// `but_menu_add_path_operators`: Open File / Open File Location
/// for existing file/dir paths. Returns whether anything added.
pub fn but_menu_add_path_operators(but: &ButtonContext, items: &mut Vec<MenuItem>) -> bool {
    let Some(filepath) = resolve_path(but, &but.string_value) else {
        return false;
    };
    if !but.filepath_exists {
        return false;
    }
    let (label, target) = if but.filepath_is_file {
        ("Open File", filepath.clone())
    } else {
        let dir = filepath.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or(filepath.clone());
        ("Open File Location", dir)
    };
    let mut item = op("WM_OT_path_open", label, ICON_NONE);
    if let MenuItem::Operator { props, .. } = &mut item {
        props.push(("filepath".into(), target));
    }
    items.push(item);
    true
}

/// Keyframe section.
fn add_keyframe_items(but: &ButtonContext, items: &mut Vec<MenuItem>) {
    if but.flag(but_flag::ANIMATED_KEY) {
        if but.is_array_component() {
            push_all_single(items, "ANIM_OT_keyframe_insert_button", "Replace Keyframes", "Replace Single Keyframe", ICON_KEY_HLT);
            push_all_single(items, "ANIM_OT_keyframe_delete_button", "Delete Keyframes", "Delete Single Keyframe", ICON_NONE);
        } else {
            items.push(op_all("ANIM_OT_keyframe_insert_button", "Replace Keyframe", ICON_KEY_HLT, true));
            items.push(op_all("ANIM_OT_keyframe_delete_button", "Delete Keyframe", ICON_NONE, true));
        }
        items.push(MenuItem::Separator);
    } else if but.flag(but_flag::DRIVEN) {
        // Driven properties get no insert items.
    } else if but.is_anim() {
        if but.is_array_component() {
            push_all_single(items, "ANIM_OT_keyframe_insert_button", "Insert Keyframes", "Insert Single Keyframe", ICON_KEY_HLT);
        } else {
            items.push(op_all("ANIM_OT_keyframe_insert_button", "Insert Keyframe", ICON_KEY_HLT, true));
        }
    }
    if but.flag(but_flag::ANIMATED) && but.struct_id != "NlaStrip" {
        if but.is_array_component() {
            push_all_single(items, "ANIM_OT_keyframe_clear_button", "Clear Keyframes", "Clear Single Keyframes", ICON_KEY_DEHLT);
        } else {
            items.push(op_all("ANIM_OT_keyframe_clear_button", "Clear Keyframes", ICON_KEY_DEHLT, true));
        }
    }
    if but.flag(but_flag::ANIMATED) {
        items.push(MenuItem::Separator);
        if but.is_array_component() {
            push_all_single(items, "ANIM_OT_view_curve_in_graph_editor", "View All in Graph Editor", "View Single in Graph Editor", ICON_GRAPH);
        } else {
            items.push(op_all("ANIM_OT_view_curve_in_graph_editor", "View in Graph Editor", ICON_GRAPH, true));
        }
        items.push(MenuItem::Separator);
    }
}

/// Driver section.
fn add_driver_items(but: &ButtonContext, can_paste_driver: bool, items: &mut Vec<MenuItem>) {
    if but.flag(but_flag::DRIVEN) {
        items.push(MenuItem::Separator);
        if but.is_array_component() {
            push_all_single(items, "ANIM_OT_driver_button_remove", "Delete Drivers", "Delete Single Driver", ICON_NONE);
        } else if but.is_whole_array() {
            items.push(op_all("ANIM_OT_driver_button_remove", "Delete Drivers", ICON_NONE, true));
            items.push(op("UI_OT_copy_driver_to_selected_button", "Copy All Drivers to Selected", ICON_NONE));
        } else {
            items.push(op_all("ANIM_OT_driver_button_remove", "Delete Driver", ICON_NONE, true));
        }
        if !but.is_whole_array() {
            items.push(op("UI_OT_copy_driver_to_selected_button", "Copy Drivers to Selected", ICON_NONE));
            items.push(op("ANIM_OT_copy_driver_button", "Copy Driver", ICON_NONE));
            if can_paste_driver {
                items.push(op("ANIM_OT_paste_driver_button", "Paste Driver", ICON_NONE));
            }
        }
        if but.is_array_component() {
            items.push(op("UI_OT_copy_driver_to_selected_button", "Copy Driver to Selected", ICON_NONE));
        }
        items.push(op("ANIM_OT_driver_button_edit", "Edit Driver...", ICON_NONE));
        items.push(op("SCREEN_OT_drivers_editor_show", "Open Drivers Editor", ICON_NONE));
        items.push(MenuItem::Separator);
    } else if but.flag(but_flag::ANIMATED_KEY | but_flag::ANIMATED) {
        // Animated but not driven: no add-driver items.
    } else if but.is_anim() {
        items.push(MenuItem::Separator);
        items.push(op("ANIM_OT_driver_button_add", "Add Driver...", ICON_NONE));
        if !but.is_whole_array() && can_paste_driver {
            items.push(op("ANIM_OT_paste_driver_button", "Paste Driver", ICON_NONE));
        }
        items.push(op("SCREEN_OT_drivers_editor_show", "Open Drivers Editor", ICON_NONE));
        items.push(MenuItem::Separator);
    }
    if but.is_anim() {
        items.push(MenuItem::Separator);
        if but.is_array_component() {
            push_all_single(items, "ANIM_OT_keyingset_button_add", "Add All to Keying Set", "Add Single to Keying Set", ICON_NONE);
        } else {
            items.push(op_all("ANIM_OT_keyingset_button_add", "Add to Keying Set", ICON_NONE, true));
        }
        items.push(op("ANIM_OT_keyingset_button_remove", "Remove from Keying Set", ICON_NONE));
        items.push(MenuItem::Separator);
    }
}

/// Override sections (dynamic + library).
fn add_override_items(but: &ButtonContext, items: &mut Vec<MenuItem>) {
    if but.dyn_overridable {
        items.push(MenuItem::Separator);
        if but.flag(but_flag::DYNAMIC_OVERRIDDEN) {
            items.push(op("UI_OT_dynamic_override_remove_button", "Remove Dynamic Override", ICON_NONE));
        } else {
            items.push(op_all("UI_OT_dynamic_override_add_button", "Add Dynamic Override", ICON_NONE, true));
        }
        items.push(MenuItem::Separator);
    }
    if but.lib_overridable {
        items.push(MenuItem::Separator);
        if but.flag(but_flag::OVERRIDDEN) {
            if but.is_array_component() {
                push_all_single(items, "UI_OT_override_remove_button", "Remove Overrides", "Remove Single Override", ICON_NONE);
            } else {
                items.push(op_all("UI_OT_override_remove_button", "Remove Override", ICON_NONE, true));
            }
        } else if but.is_array_component() {
            push_all_single(items, "UI_OT_override_add_button", "Add Overrides", "Add Single Override", ICON_NONE);
        } else {
            items.push(op_all("UI_OT_override_add_button", "Add Override", ICON_NONE, true));
        }
    }
}

/// Reset/copy/data-path section.
fn add_value_items(but: &ButtonContext, items: &mut Vec<MenuItem>) {
    items.push(MenuItem::Separator);
    if but.struct_id == "RenderSettings"
        && matches!(but.property_id.as_str(), "resolution_x" | "resolution_y")
    {
        items.push(op("RENDER_OT_swap_dimensions", "Swap Dimensions", ICON_NONE));
        items.push(MenuItem::Separator);
    }
    if but.is_array_component() {
        push_all_single(items, "UI_OT_reset_default_button", "Reset All to Default Values", "Reset Single to Default Value", ICON_NONE);
    } else {
        items.push(op_all("UI_OT_reset_default_button", "Reset to Default Value", ICON_NONE, true));
    }
    if but.is_idprop && !but.is_array() && matches!(but.property_type, Some(PropertyType::Int | PropertyType::Float)) {
        items.push(op("UI_OT_assign_default_button", "Assign Value as Default", ICON_NONE));
        items.push(MenuItem::Separator);
    }
    if but.is_array_component() {
        push_all_single(items, "UI_OT_copy_to_selected_button", "Copy All to Selected", "Copy Single to Selected", ICON_NONE);
    } else {
        items.push(op_all("UI_OT_copy_to_selected_button", "Copy to Selected", ICON_NONE, true));
    }
    items.push(op("UI_OT_copy_data_path_button", "Copy Data Path", ICON_NONE));
    if but.owner_id_present && !but.is_whole_array() {
        items.push(op("UI_OT_copy_data_path_button", "Copy Full Data Path", ICON_NONE));
        items.push(op("UI_OT_copy_as_driver_button", "Copy as New Driver", ICON_NONE));
    }
    items.push(MenuItem::Separator);
    if but.property_type == Some(PropertyType::String)
        && matches!(but.property_subtype, PropertySubType::FilePath | PropertySubType::DirPath)
        && but_menu_add_path_operators(but, items)
    {
        items.push(MenuItem::Separator);
    }
}

/// Full button context menu. `None` for label/image buttons.
/// `shortcut` is the existing binding, `user_menu` the Quick
/// Favorites state for this button.
pub fn popup_context_menu_for_button(
    but: &ButtonContext,
    can_paste_driver: bool,
    shortcut: Option<&KeyMapItem>,
    shortcut_assignable: bool,
    in_user_menu: Option<bool>,
) -> Option<Vec<MenuItem>> {
    if matches!(but.button_type, Some(ButtonType::Label | ButtonType::Image)) {
        return None;
    }
    let mut items = Vec::new();
    if but.flag(but_flag::DISABLED) {
        // Non-editable properties may still be dynamic-overridable.
        if but.has_rna && but.dyn_overridable {
            items.push(MenuItem::Separator);
            if but.flag(but_flag::DYNAMIC_OVERRIDDEN) {
                items.push(op("UI_OT_dynamic_override_remove_button", "Remove Dynamic Override", ICON_NONE));
            } else {
                items.push(op_all("UI_OT_dynamic_override_add_button", "Add Dynamic Override", ICON_NONE, true));
            }
        }
    } else if but.button_type == Some(ButtonType::Tab) {
        if let Some(menu) = &but.tab_menu {
            items.push(MenuItem::Menu { idname: menu.clone(), label: String::new(), icon: ICON_NONE });
            items.push(MenuItem::Separator);
        }
    } else if but.has_rna {
        add_keyframe_items(but, &mut items);
        add_driver_items(but, can_paste_driver, &mut items);
        add_override_items(but, &mut items);
        add_value_items(but, &mut items);
    } else if let Some(link) = &but.opens_link {
        items.push(MenuItem::Separator);
        items.push(MenuItem::Callback {
            label: "Copy Link".into(),
            icon: ICON_COPYDOWN,
            action: format!("copy_link:{link}"),
        });
        items.push(MenuItem::Separator);
    } else if let Some(filepath) = &but.operator_filepath {
        if but.filepath_exists && !filepath.is_empty() {
            let mut item = op("WM_OT_path_open", "Open File Location", ICON_NONE);
            if let MenuItem::Operator { props, .. } = &mut item {
                props.push(("filepath".into(), filepath.clone()));
            }
            items.push(item);
            items.push(MenuItem::Separator);
        }
    }

    // Asset / view-item extras.
    if but.operator.is_some() && (but.has_asset_reference || but.is_node_tool) {
        if but.asset_online_only {
            items.push(op("ASSET_OT_assets_download", "Download Asset", ICON_DOWNLOAD));
            items.push(MenuItem::Separator);
        }
        if but.button_type == Some(ButtonType::ViewItem) && !but.view_item_menu.is_empty() {
            items.extend(but.view_item_menu.iter().cloned());
            items.push(MenuItem::Separator);
        }
    }
    if but.operator.is_none() && but.menu_type.is_none() {
        if but.can_mark_asset {
            items.push(op("ASSET_OT_mark_single", "Mark as Asset", ICON_NONE));
            items.push(op("ASSET_OT_clear_single", "Clear Asset", ICON_NONE));
            items.push(MenuItem::Separator);
        }
        if but.liboverride_menu_poll {
            items.push(MenuItem::Menu {
                idname: "UI_MT_idtemplate_liboverride".into(),
                label: "Library Override".into(),
                icon: ICON_NONE,
            });
            items.push(MenuItem::Separator);
        }
    }
    if but.has_rna
        && (but.property_type == Some(PropertyType::Pointer)
            || (but.property_type == Some(PropertyType::String)
                && but.button_type == Some(ButtonType::SearchMenu)))
        && but.jump_target
    {
        items.push(op("UI_OT_jump_to_target_button", "Jump to Target", ICON_NONE));
        items.push(MenuItem::Separator);
    }

    // Quick Favorites.
    if let Some(found) = in_user_menu {
        if but_is_user_menu_compatible(but) {
            items.push(op(
                if found { "WM_OT_user_menu_remove" } else { "WM_OT_user_menu_add" },
                if found { "Remove from Quick Favorites" } else { "Add to Quick Favorites" },
                ICON_NONE,
            ));
            items.push(MenuItem::Separator);
        }
    }

    // Shortcut assignment.
    if shortcut_get_operator_property(but).is_some() {
        match shortcut {
            Some(kmi) if kmi.is_keyboard => {
                items.push(MenuItem::Callback {
                    label: "Change Shortcut...".into(),
                    icon: ICON_NONE,
                    action: "change_shortcut".into(),
                });
                items.push(MenuItem::Callback {
                    label: "Remove Shortcut".into(),
                    icon: ICON_NONE,
                    action: "remove_shortcut".into(),
                });
            }
            Some(_) => {
                items.push(MenuItem::Label { text: "Non-Keyboard Shortcut".into(), icon: ICON_NONE });
                items.push(MenuItem::Callback {
                    label: "Remove Shortcut".into(),
                    icon: ICON_NONE,
                    action: "remove_shortcut".into(),
                });
            }
            None if shortcut_assignable => {
                items.push(MenuItem::Callback {
                    label: "Assign Shortcut...".into(),
                    icon: ICON_NONE,
                    action: "assign_shortcut".into(),
                });
            }
            None => {}
        }
        items.push(MenuItem::Separator);
    }

    // Documentation.
    if but.manual_id.is_some() {
        items.push(op("WM_OT_doc_view_manual_ui_context", "Online Manual", ICON_NONE));
        if but.developer_ui {
            items.push(op("WM_OT_doc_view", "Online Python Reference", ICON_NONE));
        }
    }
    if but.operator.is_some() && but.developer_ui {
        items.push(op("UI_OT_copy_python_command_button", "Copy Python Command", ICON_NONE));
    }

    // Region tools, only outside popups.
    if !but.block_is_popup {
        match but.region_type {
            RegionType::Header | RegionType::ToolHeader => {
                items.push(MenuItem::Separator);
                items.push(MenuItem::Menu { idname: "header_tools".into(), label: "Header".into(), icon: ICON_NONE });
            }
            RegionType::NavBar => {
                items.push(MenuItem::Menu { idname: "navbar".into(), label: "Navigation Bar".into(), icon: ICON_NONE });
                if but.space_is_properties {
                    items.push(MenuItem::Menu { idname: "visible_tabs".into(), label: "Visible Tabs".into(), icon: ICON_NONE });
                }
            }
            RegionType::Footer => {
                items.push(MenuItem::Menu { idname: "footer_tools".into(), label: "Footer".into(), icon: ICON_NONE });
                items.push(MenuItem::Separator);
            }
            RegionType::Ui | RegionType::Tools => {
                items.push(MenuItem::Separator);
            }
            _ => {}
        }
    }
    if but.inside_list_row {
        if let Some(mt) = &but.list_menu_type {
            items.push(MenuItem::Menu { idname: mt.clone(), label: String::new(), icon: ICON_NONE });
        }
    }
    if but.developer_ui {
        items.push(MenuItem::Separator);
        items.push(op("UI_OT_editsource", "Edit Source", ICON_NONE));
    }
    Some(items)
}

/// Panel context menu result (`WM_UI_HANDLER_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerResult {
    Continue,
    Break,
}

#[derive(Debug, Clone, Default)]
pub struct PanelContext {
    pub category_tabs_visible: bool,
    pub has_parent: bool,
    pub uses_category_tabs: bool,
    pub uses_category_search: bool,
    pub can_be_pinned: bool,
    pub has_panel: bool,
}

/// `popup_context_menu_for_panel`: Sidebar menu with search, pin,
/// compact-tabs and region-flip entries.
pub fn popup_context_menu_for_panel(panel: &PanelContext) -> (HandlerResult, Vec<MenuItem>) {
    if !panel.category_tabs_visible || panel.has_parent || !panel.uses_category_tabs {
        return (HandlerResult::Continue, Vec::new());
    }
    let mut items = Vec::new();
    if panel.uses_category_search {
        items.push(op("UI_OT_region_start_filter", "Search...", ICON_VIEWZOOM));
        items.push(MenuItem::Separator);
    }
    if panel.has_panel && panel.can_be_pinned {
        items.push(MenuItem::Prop {
            property: "use_pin".into(),
            label: format!("Pin Panel{SEP_CHAR}Shift Left Mouse"),
            icon: ICON_NONE,
        });
        items.push(MenuItem::Separator);
    }
    items.push(MenuItem::Prop {
        property: "show_panel_tabs_compact".into(),
        label: "Compact Tabs".into(),
        icon: ICON_NONE,
    });
    items.push(MenuItem::Separator);
    items.push(MenuItem::Menu { idname: "region_flip".into(), label: "Flip Region".into(), icon: ICON_NONE });
    (HandlerResult::Break, items)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rna_but() -> ButtonContext {
        ButtonContext {
            button_type: Some(ButtonType::Other),
            has_rna: true,
            property_type: Some(PropertyType::Float),
            property_id: "location".into(),
            struct_id: "Object".into(),
            rna_index: 1,
            array_length: 3,
            anim_editable: true,
            path_from_id_ok: true,
            owner_id_present: true,
            data_path: Some("object.location".into()),
            ..ButtonContext::default()
        }
    }
    fn labels(items: &[MenuItem]) -> Vec<&str> {
        items
            .iter()
            .filter_map(|i| match i {
                MenuItem::Operator { label, .. } => Some(label.as_str()),
                MenuItem::Callback { label, .. } => Some(label.as_str()),
                _ => None,
            })
            .collect()
    }
    #[test]
    fn label_buttons_have_no_menu() {
        let but = ButtonContext { button_type: Some(ButtonType::Label), ..Default::default() };
        assert!(popup_context_menu_for_button(&but, false, None, false, None).is_none());
    }
    #[test]
    fn array_component_menu_sections() {
        let but = rna_but();
        let items = popup_context_menu_for_button(&but, true, None, false, None).unwrap();
        let l = labels(&items);
        assert!(l.contains(&"Insert Keyframes"));
        assert!(l.contains(&"Insert Single Keyframe"));
        assert!(l.contains(&"Add Driver..."));
        assert!(l.contains(&"Paste Driver"));
        assert!(l.contains(&"Reset All to Default Values"));
        assert!(l.contains(&"Copy Full Data Path"));
    }
    #[test]
    fn driven_menu_has_no_insert() {
        let mut but = rna_but();
        but.flag = but_flag::DRIVEN;
        let items = popup_context_menu_for_button(&but, false, None, false, None).unwrap();
        let l = labels(&items);
        assert!(l.contains(&"Delete Drivers"));
        assert!(!l.iter().any(|x| x.starts_with("Insert")));
    }
    #[test]
    fn shortcut_target_priority() {
        let mut but = ButtonContext {
            has_rna: true,
            property_type: Some(PropertyType::Boolean),
            data_path: Some("scene.use_nodes".into()),
            ..Default::default()
        };
        assert_eq!(shortcut_get_operator_property(&but).unwrap().idname, "WM_OT_context_toggle");
        but.operator = Some("OBJECT_OT_delete".into());
        assert_eq!(shortcut_get_operator_property(&but).unwrap().idname, "OBJECT_OT_delete");
        let enum_but = ButtonContext {
            has_rna: true,
            property_type: Some(PropertyType::Enum),
            data_path: Some("scene.render.engine".into()),
            enum_identifier: Some("CYCLES".into()),
            ..Default::default()
        };
        let target = shortcut_get_operator_property(&enum_but).unwrap();
        assert_eq!(target.idname, "WM_OT_context_set_enum");
        assert_eq!(target.props[1].1, "CYCLES");
    }
    #[test]
    fn user_menu_roundtrip_and_panel() {
        let but = ButtonContext {
            operator: Some("OBJECT_OT_delete".into()),
            draw_string: "Delete".into(),
            ..Default::default()
        };
        assert!(but_is_user_menu_compatible(&but));
        let item = but_user_menu_add(&but, "Delete Objects").unwrap();
        assert_eq!(but_user_menu_find(&but, &[item]), Some(0));
        let panel = PanelContext {
            category_tabs_visible: true,
            uses_category_tabs: true,
            uses_category_search: true,
            can_be_pinned: true,
            has_panel: true,
            ..Default::default()
        };
        let (result, items) = popup_context_menu_for_panel(&panel);
        assert_eq!(result, HandlerResult::Break);
        assert!(items.iter().any(|i| matches!(i, MenuItem::Prop { property, .. } if property == "use_pin")));
        let (result, _) = popup_context_menu_for_panel(&PanelContext::default());
        assert_eq!(result, HandlerResult::Continue);
    }
}

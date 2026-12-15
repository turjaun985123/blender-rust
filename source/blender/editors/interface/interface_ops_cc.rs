//! UI operators: copy data path / driver / Python command, reset and
//! assign defaults, library overrides, copy to selected, jump to
//! target, edit source, drops, and list/view item operators.
//!
//! The operator definition table mirrors upstream registration
//! (name, idname, description, flags, poll/exec/invoke). Execution
//! logic runs over stand-in context state — active button property,
//! selected targets, clipboard, overrides, view items — with RNA,
//! depsgraph, clipboard and window-manager effects recorded as
//! actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_ops.cc";
pub const ORIGINAL_LINES: u32 = 3670;
pub const STATUS: &str =
    "written-partial: live RNA/depsgraph/clipboard execution, Python edit-source, WM modal handlers";

use std::collections::{BTreeMap, BTreeSet};

/// Operator flag bits (`OPTYPE_*`).
pub mod op_flag {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const INTERNAL: u32 = 1 << 2;
}

/// How an operator is invoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpEntry {
    Exec,
    Invoke,
    ExecAndInvoke,
}

/// One operator definition (`wmOperatorType` registration).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub entry: OpEntry,
    pub has_poll: bool,
}

use op_flag as f;
use OpEntry::{Exec, ExecAndInvoke, Invoke};

/// All operators defined in this file, in upstream registration
/// order (`operatortypes_ui`), plus the override id-template menu.
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Copy Data Path", idname: "UI_OT_copy_data_path_button", description: "Copy the RNA data path for this property to the clipboard", flag: f::REGISTER, entry: Exec, has_poll: true },
    OperatorDef { name: "Copy as New Driver", idname: "UI_OT_copy_as_driver_button", description: "Copy this property as a new driver, to paste into another property", flag: f::REGISTER, entry: Exec, has_poll: true },
    OperatorDef { name: "Copy Python Command", idname: "UI_OT_copy_python_command_button", description: "Copy the Python command matching this button", flag: f::REGISTER, entry: Exec, has_poll: true },
    OperatorDef { name: "Reset to Default Value", idname: "UI_OT_reset_default_button", description: "Reset this property's value to its default value", flag: f::REGISTER, entry: Exec, has_poll: true },
    OperatorDef { name: "Assign Value as Default", idname: "UI_OT_assign_default_button", description: "Set this property's current value as the new default", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Unset Property", idname: "UI_OT_unset_property_button", description: "Clear the property and use default or generated value in operators", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Copy to Selected", idname: "UI_OT_copy_to_selected_button", description: "Copy this property to the selected objects/bones", flag: f::REGISTER | f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Copy Driver to Selected", idname: "UI_OT_copy_driver_to_selected_button", description: "Copy this property's driver to the selected objects/bones", flag: f::REGISTER | f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Jump to Target", idname: "UI_OT_jump_to_target_button", description: "Switch to the target object or bone", flag: f::REGISTER | f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Drop Color", idname: "UI_OT_drop_color", description: "Drop colors to buttons", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "Drop Name", idname: "UI_OT_drop_name", description: "Drop name to button", flag: f::UNDO | f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "Drop Material in Material slots", idname: "UI_OT_drop_material", description: "Drag material to Material slots in Properties", flag: f::REGISTER | f::UNDO | f::INTERNAL, entry: Exec, has_poll: true },
    OperatorDef { name: "Edit Source", idname: "UI_OT_editsource", description: "Edit UI source code of the active button", flag: 0, entry: Exec, has_poll: false },
    OperatorDef { name: "Reload Translation", idname: "UI_OT_reloadtranslation", description: "Force a full reload of UI translation", flag: 0, entry: Exec, has_poll: false },
    OperatorDef { name: "Press Button", idname: "UI_OT_button_execute", description: "Presses active button", flag: f::INTERNAL, entry: Invoke, has_poll: false },
    OperatorDef { name: "Clear Button String", idname: "UI_OT_button_string_clear", description: "Unsets the text of the active button", flag: f::INTERNAL, entry: Exec, has_poll: true },
    OperatorDef { name: "List Filter", idname: "UI_OT_list_start_filter", description: "Start entering filter text for the list in focus", flag: 0, entry: Invoke, has_poll: true },
    OperatorDef { name: "View Filter", idname: "UI_OT_view_start_filter", description: "Start entering filter text for the data-set in focus", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "View Drop", idname: "UI_OT_view_drop", description: "Drag and drop onto a data-set or item within the data-set", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "View Scroll", idname: "UI_OT_view_scroll", description: "Scroll the view", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "Rename View Item", idname: "UI_OT_view_item_rename", description: "Rename the active item in the data-set view", flag: f::INTERNAL, entry: Exec, has_poll: true },
    OperatorDef { name: "Select View Item", idname: "UI_OT_view_item_select", description: "Activate selected view item", flag: f::INTERNAL, entry: ExecAndInvoke, has_poll: true },
    OperatorDef { name: "Delete", idname: "UI_OT_view_item_delete", description: "Delete selected list item", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "View Navigate", idname: "UI_OT_view_item_navigate", description: "Walk and select view items in given direction", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "Focus Active Item", idname: "UI_OT_view_item_focus", description: "Bring active item into focus by scrolling the view", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "Scroll page", idname: "UI_OT_view_item_page_scroll", description: "Scroll the list to the next/previous page", flag: f::INTERNAL, entry: Invoke, has_poll: true },
    OperatorDef { name: "Add Override", idname: "UI_OT_override_add_button", description: "Create an override operation", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Remove Override", idname: "UI_OT_override_remove_button", description: "Remove an override operation", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Make Library Override", idname: "UI_OT_override_idtemplate_make", description: "Make a library override for the selected data-block", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Reset Library Override", idname: "UI_OT_override_idtemplate_reset", description: "Reset the selected local override to its linked reference values", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Clear Library Override", idname: "UI_OT_override_idtemplate_clear", description: "Clear the selected library override", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Add Dynamic Override", idname: "UI_OT_dynamic_override_add_button", description: "Create a dynamic override rule property", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Remove Dynamic Override", idname: "UI_OT_dynamic_override_remove_button", description: "Remove a dynamic override rule property", flag: f::UNDO, entry: Exec, has_poll: true },
    OperatorDef { name: "Show Filter", idname: "UI_OT_region_start_filter", description: "Shows and starts entering region filter text", flag: 0, entry: Exec, has_poll: true },
    OperatorDef { name: "Clear and Hide Filter", idname: "UI_OT_region_clear_filter", description: "Clear and hide the region search filter", flag: 0, entry: Exec, has_poll: true },
];

/// Look up an operator definition by idname.
pub fn operator_def(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|def| def.idname == idname)
}

/// The override id-template menu (`override_idtemplate_menu`):
/// Make / Reset / Clear entries.
pub const OVERRIDE_IDTEMPLATE_MENU: &[(&str, &str)] = &[
    ("UI_OT_override_idtemplate_make", "Make"),
    ("UI_OT_override_idtemplate_reset", "Reset"),
    ("UI_OT_override_idtemplate_clear", "Clear"),
];

/// Keymap registration (`keymap_ui`): the "User Interface" keymap in
/// the window region, plus eyedropper modal keymaps defined elsewhere.
pub const KEYMAP_NAME: &str = "User Interface";

/* ------------------------------------------------------------------ */
/* Context stand-ins                                                   */

/// Operator return status (`wmOperatorStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
    PassThrough,
}

/// Recorded side effects of operator execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpAction {
    ClipboardSet(String),
    ReportInfo(String),
    ReportWarning(String),
    PropertyUpdate { data_path: String },
    DepsgraphTagUpdate(String),
    UndoPush(String),
    RegionRedraw,
    RegionRedrawImmediate,
    ActivateButton,
    StartTextEdit(String),
    ReloadTranslation,
    OpenTextEditor { filepath: String, line: i32 },
    JumpToTarget(String),
    ScrollView { delta: i32 },
    FocusViewItem(usize),
}

/// The active button's RNA property, as resolved from context.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveButtonProperty {
    /// Owner data-block name, e.g. "Cube".
    pub owner_name: String,
    /// RNA path from the owner, e.g. "location".
    pub data_path: String,
    pub property_name: String,
    pub index: i32,
    pub is_array: bool,
    pub array_length: usize,
    /// Current values (one per channel; scalar has one).
    pub values: Vec<f64>,
    pub default_values: Vec<f64>,
    /// Whether the property is set (operator properties).
    pub is_set: bool,
    /// Whether the owner is a library override.
    pub owner_is_override: bool,
    /// Whether an override operation exists for this property.
    pub has_override: bool,
    /// Whether a dynamic override rule exists.
    pub has_dynamic_override: bool,
    /// Python command for the button, when it runs an operator.
    pub python_command: Option<String>,
    /// Driver expressions per channel, when driven.
    pub drivers: Vec<Option<String>>,
    /// Channels with keyframed animation (block driver pasting).
    pub animated_channels: BTreeSet<usize>,
}

impl ActiveButtonProperty {
    pub fn new(owner_name: &str, property_name: &str) -> Self {
        Self {
            owner_name: owner_name.to_string(),
            data_path: property_name.to_string(),
            property_name: property_name.to_string(),
            index: -1,
            is_array: false,
            array_length: 0,
            values: vec![0.0],
            default_values: vec![0.0],
            is_set: true,
            owner_is_override: false,
            has_override: false,
            has_dynamic_override: false,
            python_command: None,
            drivers: vec![None],
            animated_channels: BTreeSet::new(),
        }
    }

    /// Full data path including channel index, as copied upstream
    /// (index only when a single array element is addressed).
    pub fn full_data_path(&self) -> String {
        if self.is_array && self.index >= 0 {
            format!("{}[{}]", self.data_path, self.index)
        } else {
            self.data_path.clone()
        }
    }
}

/// A selected target for copy-to-selected operations.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedTarget {
    pub name: String,
    /// Property names this target has (matching check).
    pub properties: BTreeSet<String>,
    /// Values by property name.
    pub values: BTreeMap<String, Vec<f64>>,
    /// Driver expressions by property name and channel.
    pub drivers: BTreeMap<String, Vec<Option<String>>>,
    pub animated_channels: BTreeMap<String, BTreeSet<usize>>,
    pub is_active: bool,
}

impl SelectedTarget {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            properties: BTreeSet::new(),
            values: BTreeMap::new(),
            drivers: BTreeMap::new(),
            animated_channels: BTreeMap::new(),
            is_active: false,
        }
    }
}

/// One item of a data-set view (list/tree view operators).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewItem {
    pub name: String,
    pub selected: bool,
    pub active: bool,
    pub renamable: bool,
    pub deletable: bool,
}

impl ViewItem {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            selected: false,
            active: false,
            renamable: true,
            deletable: true,
        }
    }
}

/// Navigation direction for view items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn delta(self) -> i32 {
        match self {
            Direction::Up | Direction::Left => -1,
            Direction::Down | Direction::Right => 1,
        }
    }
}

/// Edit-source store: remembers which button is being edited so its
/// source location can be found again (`EditSourceStore`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditSourceStore {
    pub active_button_id: Option<u64>,
    /// Whether edit-source is enabled in preferences.
    pub enabled: bool,
}

impl EditSourceStore {
    pub fn active_but_set(&mut self, button_id: u64) {
        self.active_button_id = Some(button_id);
    }
    pub fn active_but_clear(&mut self) {
        self.active_button_id = None;
    }
    /// `editsource_active_but_test`: keep the stored button only if
    /// it still matches the given one.
    pub fn active_but_test(&mut self, button_id: Option<u64>) {
        if self.active_button_id != button_id {
            self.active_but_clear();
        }
    }
}

/// Operator execution context.
#[derive(Debug, Clone, Default)]
pub struct OpContext {
    pub active_property: Option<ActiveButtonProperty>,
    pub has_active_button: bool,
    pub active_button_text: Option<String>,
    pub region_active: bool,
    pub selected_targets: Vec<SelectedTarget>,
    pub clipboard: Option<String>,
    /// Driver clipboard: expressions copied by copy-as-driver.
    pub driver_clipboard: Vec<Option<String>>,
    pub view_items: Vec<ViewItem>,
    pub view_focused: bool,
    pub list_focused: bool,
    pub list_filter_visible: bool,
    pub region_filter_visible: bool,
    pub region_filter_text: String,
    pub view_scroll_offset: i32,
    pub view_page_size: usize,
    pub edit_source: EditSourceStore,
    /// Source location of the active button, for edit-source.
    pub button_source: Option<(String, i32)>,
    /// Drag payloads.
    pub drag_color: Option<[f32; 4]>,
    pub drag_name: Option<String>,
    pub drag_material: Option<String>,
    pub material_slots: Vec<Option<String>>,
    pub active_material_slot: usize,
    /// Jump target name, when the button points at an object/bone.
    pub jump_target: Option<String>,
    /// Library-override template state.
    pub idtemplate_is_override: bool,
    pub idtemplate_is_linked: bool,
}

/* ------------------------------------------------------------------ */
/* Polls                                                               */

/// Poll evaluation for the operators in this file.
pub fn operator_poll(idname: &str, context: &OpContext) -> bool {
    let has_prop = context.active_property.is_some();
    match idname {
        "UI_OT_copy_data_path_button" | "UI_OT_copy_python_command_button" => {
            has_prop
                || context
                    .active_property
                    .as_ref()
                    .is_some_and(|prop| prop.python_command.is_some())
        }
        "UI_OT_copy_as_driver_button" => context
            .active_property
            .as_ref()
            .is_some_and(|prop| prop.drivers.iter().any(|d| d.is_some()) || has_prop),
        "UI_OT_reset_default_button" | "UI_OT_assign_default_button" => has_prop,
        "UI_OT_unset_property_button" | "UI_OT_button_string_clear" | "UI_OT_drop_color" => {
            context.region_active
        }
        "UI_OT_override_add_button" => context
            .active_property
            .as_ref()
            .is_some_and(|prop| prop.owner_is_override && !prop.has_override),
        "UI_OT_override_remove_button" => context
            .active_property
            .as_ref()
            .is_some_and(|prop| prop.owner_is_override && prop.has_override),
        "UI_OT_override_idtemplate_make" => {
            context.idtemplate_is_linked && !context.idtemplate_is_override
        }
        "UI_OT_override_idtemplate_reset" | "UI_OT_override_idtemplate_clear" => {
            context.idtemplate_is_override
        }
        "UI_OT_dynamic_override_add_button" => context
            .active_property
            .as_ref()
            .is_some_and(|prop| !prop.has_dynamic_override),
        "UI_OT_dynamic_override_remove_button" => context
            .active_property
            .as_ref()
            .is_some_and(|prop| prop.has_dynamic_override),
        "UI_OT_copy_to_selected_button" | "UI_OT_copy_driver_to_selected_button" => {
            has_prop && !context.selected_targets.is_empty()
        }
        "UI_OT_jump_to_target_button" => context.jump_target.is_some(),
        "UI_OT_drop_name" => context.drag_name.is_some() && has_prop,
        "UI_OT_drop_material" => context.drag_material.is_some() && !context.material_slots.is_empty(),
        "UI_OT_list_start_filter" => context.list_focused,
        "UI_OT_view_start_filter"
        | "UI_OT_view_drop"
        | "UI_OT_view_scroll"
        | "UI_OT_view_item_select"
        | "UI_OT_view_item_delete"
        | "UI_OT_view_item_navigate"
        | "UI_OT_view_item_focus"
        | "UI_OT_view_item_page_scroll" => context.view_focused,
        "UI_OT_view_item_rename" => {
            context.view_focused
                && context
                    .view_items
                    .iter()
                    .any(|item| item.active && item.renamable)
        }
        "UI_OT_region_start_filter" => context.region_active,
        "UI_OT_region_clear_filter" => context.region_active && context.region_filter_visible,
        // No poll: always available.
        "UI_OT_editsource" | "UI_OT_reloadtranslation" | "UI_OT_button_execute" => true,
        _ => false,
    }
}

/* ------------------------------------------------------------------ */
/* Copy helpers                                                        */

/// `get_property_drivers` over the active property (see also the
/// ops test file): whole array, single element, or scalar.
pub fn get_property_drivers(
    prop: &ActiveButtonProperty,
    copy_entire_array: bool,
) -> (Vec<Option<String>>, bool) {
    if prop.is_array {
        let mut drivers = vec![None; prop.array_length];
        if copy_entire_array {
            for (channel, driver) in prop.drivers.iter().enumerate() {
                if channel < drivers.len() {
                    drivers[channel] = driver.clone();
                }
            }
            return (drivers, true);
        }
        if prop.index < 0 || prop.index as usize >= prop.array_length {
            return (Vec::new(), false);
        }
        match prop.drivers.get(prop.index as usize) {
            Some(Some(driver)) => {
                drivers[prop.index as usize] = Some(driver.clone());
                (drivers, true)
            }
            _ => (Vec::new(), false),
        }
    } else {
        match prop.drivers.first() {
            Some(Some(driver)) => (vec![Some(driver.clone())], false),
            _ => (Vec::new(), false),
        }
    }
}

/// `paste_property_drivers` onto a selected target. Animated
/// channels refuse drivers; empty source slots leave the target
/// untouched. Returns the number pasted.
pub fn paste_property_drivers(
    source: &[Option<String>],
    is_array: bool,
    target: &mut SelectedTarget,
    property_name: &str,
    array_length: usize,
) -> usize {
    let channel_count = if is_array { array_length } else { 1 };
    let animated = target
        .animated_channels
        .get(property_name)
        .cloned()
        .unwrap_or_default();
    let entry = target
        .drivers
        .entry(property_name.to_string())
        .or_insert_with(|| vec![None; channel_count]);
    if entry.len() < channel_count {
        entry.resize(channel_count, None);
    }
    let mut pasted = 0;
    for channel in 0..channel_count {
        if let Some(Some(driver)) = source.get(channel) {
            if animated.contains(&channel) {
                continue;
            }
            entry[channel] = Some(driver.clone());
            pasted += 1;
        }
    }
    pasted
}

/// `context_copy_to_selected_check`: a target can receive the
/// property when it has a property of the same name.
pub fn copy_to_selected_check(prop: &ActiveButtonProperty, target: &SelectedTarget) -> bool {
    target.properties.contains(&prop.property_name)
}

/// Copy the active property value to all matching selected targets
/// (`copy_to_selected_button`). With `all`, whole arrays copy;
/// otherwise only the addressed channel. Returns targets updated.
pub fn copy_to_selected(
    prop: &ActiveButtonProperty,
    targets: &mut [SelectedTarget],
    all: bool,
) -> usize {
    let mut updated = 0;
    for target in targets.iter_mut() {
        if target.is_active || !copy_to_selected_check(prop, target) {
            continue;
        }
        let entry = target
            .values
            .entry(prop.property_name.clone())
            .or_insert_with(|| vec![0.0; prop.values.len()]);
        if entry.len() < prop.values.len() {
            entry.resize(prop.values.len(), 0.0);
        }
        if all || !prop.is_array || prop.index < 0 {
            for (channel, value) in prop.values.iter().enumerate() {
                entry[channel] = *value;
            }
        } else if let Some(value) = prop.values.get(prop.index as usize) {
            entry[prop.index as usize] = *value;
        }
        updated += 1;
    }
    updated
}

/* ------------------------------------------------------------------ */
/* View item helpers                                                   */

/// Index of the active view item.
pub fn find_active_view_item(items: &[ViewItem]) -> Option<usize> {
    items.iter().position(|item| item.active)
}

/// `find_selected_neighbor_view_item`: nearest selected item in a
/// direction from `from`, for selection extension/deletion focus.
pub fn find_selected_neighbor_view_item(
    items: &[ViewItem],
    from: usize,
    direction: Direction,
) -> Option<usize> {
    let delta = direction.delta();
    let mut index = from as i32 + delta;
    while index >= 0 && (index as usize) < items.len() {
        if items[index as usize].selected {
            return Some(index as usize);
        }
        index += delta;
    }
    None
}

/// Select a view item (`view_item_click_select` core): plain click
/// selects only it and makes it active; extend adds to the
/// selection; range selects between the active item and it.
pub fn view_item_click_select(
    items: &mut [ViewItem],
    index: usize,
    extend: bool,
    range: bool,
) -> bool {
    if index >= items.len() {
        return false;
    }
    if range {
        if let Some(active) = find_active_view_item(items) {
            let (start, end) = if active <= index {
                (active, index)
            } else {
                (index, active)
            };
            for item in items.iter_mut() {
                item.selected = false;
            }
            for item in &mut items[start..=end] {
                item.selected = true;
            }
        } else {
            items[index].selected = true;
        }
    } else if extend {
        items[index].selected = !items[index].selected;
    } else {
        for item in items.iter_mut() {
            item.selected = false;
        }
        items[index].selected = true;
    }
    for item in items.iter_mut() {
        item.active = false;
    }
    items[index].active = true;
    true
}

/// Navigate selection by one step (`ui_view_item_navigate`): move
/// the active item, selecting it (extending with `extend`).
pub fn view_item_navigate(items: &mut [ViewItem], direction: Direction, extend: bool) -> bool {
    if items.is_empty() {
        return false;
    }
    let current = find_active_view_item(items).unwrap_or(0) as i32;
    let next = (current + direction.delta()).clamp(0, items.len() as i32 - 1) as usize;
    view_item_click_select(items, next, extend, false)
}

/// Page scroll (`ui_view_item_scroll_page`): move the active item by
/// a page in the given direction.
pub fn view_item_page_scroll(
    items: &mut [ViewItem],
    direction: Direction,
    page_size: usize,
) -> bool {
    if items.is_empty() {
        return false;
    }
    let current = find_active_view_item(items).unwrap_or(0) as i32;
    let step = direction.delta() * page_size.max(1) as i32;
    let next = (current + step).clamp(0, items.len() as i32 - 1) as usize;
    view_item_click_select(items, next, false, false)
}

/// Delete selected view items (`view_item_delete`): only deletable
/// items are removed; the neighbor becomes active. Returns the
/// number deleted.
pub fn view_item_delete(items: &mut Vec<ViewItem>) -> usize {
    let before = items.len();
    let active_index = find_active_view_item(items);
    items.retain(|item| !(item.selected && item.deletable));
    let deleted = before - items.len();
    if deleted > 0 && !items.is_empty() && find_active_view_item(items).is_none() {
        let index = active_index.unwrap_or(0).min(items.len() - 1);
        items[index].active = true;
        items[index].selected = true;
    }
    deleted
}

/// Scroll the view by whole items, clamped to the item range
/// (`view_scroll`).
pub fn view_scroll(offset: i32, delta: i32, item_count: usize, page_size: usize) -> i32 {
    let max_offset = (item_count as i32 - page_size.max(1) as i32).max(0);
    (offset + delta).clamp(0, max_offset)
}

/* ------------------------------------------------------------------ */
/* Execution                                                           */

/// Parameters some operators take (direction, extend, ...).
#[derive(Debug, Clone, Copy, Default)]
pub struct OpParams {
    pub direction: Option<Direction>,
    pub extend: bool,
    pub range: bool,
    /// Copy whole array instead of one channel.
    pub all: bool,
    pub scroll_delta: i32,
    pub view_item_index: Option<usize>,
}

/// Execute an operator by idname over the context. Poll failure
/// cancels without side effects.
pub fn operator_exec(
    idname: &str,
    context: &mut OpContext,
    params: &OpParams,
) -> (OperatorStatus, Vec<OpAction>) {
    if operator_def(idname).is_none() || !operator_poll(idname, context) {
        return (OperatorStatus::Cancelled, Vec::new());
    }
    let mut actions = Vec::new();
    let status = match idname {
        "UI_OT_copy_data_path_button" => {
            let prop = context.active_property.as_ref().unwrap();
            let path = prop.full_data_path();
            context.clipboard = Some(path.clone());
            actions.push(OpAction::ClipboardSet(path.clone()));
            actions.push(OpAction::ReportInfo(format!("Copied data path: {path}")));
            OperatorStatus::Finished
        }
        "UI_OT_copy_as_driver_button" => {
            let prop = context.active_property.as_ref().unwrap().clone();
            let (drivers, _) = get_property_drivers(&prop, params.all);
            if drivers.iter().all(|driver| driver.is_none()) {
                // No driver yet: copy the property itself as a driver
                // source (single-driver expression referencing it).
                context.driver_clipboard = vec![Some(format!(
                    "driver_from_path(\"{}\")",
                    prop.full_data_path()
                ))];
            } else {
                context.driver_clipboard = drivers;
            }
            actions.push(OpAction::ReportInfo("Copied as new driver".into()));
            OperatorStatus::Finished
        }
        "UI_OT_copy_python_command_button" => {
            match context
                .active_property
                .as_ref()
                .and_then(|prop| prop.python_command.clone())
            {
                Some(command) => {
                    context.clipboard = Some(command.clone());
                    actions.push(OpAction::ClipboardSet(command));
                    OperatorStatus::Finished
                }
                None => OperatorStatus::Cancelled,
            }
        }
        "UI_OT_reset_default_button" => {
            let prop = context.active_property.as_mut().unwrap();
            prop.values = prop.default_values.clone();
            actions.push(OpAction::PropertyUpdate {
                data_path: prop.full_data_path(),
            });
            actions.push(OpAction::UndoPush("Reset to Default Value".into()));
            OperatorStatus::Finished
        }
        "UI_OT_assign_default_button" => {
            let prop = context.active_property.as_mut().unwrap();
            prop.default_values = prop.values.clone();
            actions.push(OpAction::UndoPush("Assign Value as Default".into()));
            OperatorStatus::Finished
        }
        "UI_OT_unset_property_button" => {
            if let Some(prop) = context.active_property.as_mut() {
                prop.is_set = false;
                prop.values = prop.default_values.clone();
            }
            actions.push(OpAction::UndoPush("Unset Property".into()));
            OperatorStatus::Finished
        }
        "UI_OT_override_add_button" => {
            let prop = context.active_property.as_mut().unwrap();
            prop.has_override = true;
            actions.push(OpAction::UndoPush("Add Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_override_remove_button" => {
            let prop = context.active_property.as_mut().unwrap();
            prop.has_override = false;
            actions.push(OpAction::UndoPush("Remove Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_override_idtemplate_make" => {
            context.idtemplate_is_override = true;
            actions.push(OpAction::UndoPush("Make Library Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_override_idtemplate_reset" => {
            actions.push(OpAction::DepsgraphTagUpdate("override reset".into()));
            actions.push(OpAction::UndoPush("Reset Library Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_override_idtemplate_clear" => {
            context.idtemplate_is_override = false;
            actions.push(OpAction::UndoPush("Clear Library Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_dynamic_override_add_button" => {
            let prop = context.active_property.as_mut().unwrap();
            prop.has_dynamic_override = true;
            actions.push(OpAction::UndoPush("Add Dynamic Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_dynamic_override_remove_button" => {
            let prop = context.active_property.as_mut().unwrap();
            prop.has_dynamic_override = false;
            actions.push(OpAction::UndoPush("Remove Dynamic Override".into()));
            OperatorStatus::Finished
        }
        "UI_OT_copy_to_selected_button" => {
            let prop = context.active_property.as_ref().unwrap().clone();
            let updated = copy_to_selected(&prop, &mut context.selected_targets, params.all);
            if updated == 0 {
                actions.push(OpAction::ReportWarning(
                    "No selected targets with matching property".into(),
                ));
                OperatorStatus::Cancelled
            } else {
                actions.push(OpAction::DepsgraphTagUpdate(prop.property_name.clone()));
                actions.push(OpAction::UndoPush("Copy to Selected".into()));
                OperatorStatus::Finished
            }
        }
        "UI_OT_copy_driver_to_selected_button" => {
            let prop = context.active_property.as_ref().unwrap().clone();
            let (drivers, is_array) = get_property_drivers(&prop, params.all);
            if drivers.is_empty() {
                actions.push(OpAction::ReportWarning("No driver to copy".into()));
                OperatorStatus::Cancelled
            } else {
                let mut pasted = 0;
                for target in context.selected_targets.iter_mut() {
                    if target.is_active || !copy_to_selected_check(&prop, target) {
                        continue;
                    }
                    pasted += paste_property_drivers(
                        &drivers,
                        is_array,
                        target,
                        &prop.property_name,
                        prop.array_length,
                    );
                }
                if pasted == 0 {
                    OperatorStatus::Cancelled
                } else {
                    actions.push(OpAction::UndoPush("Copy Driver to Selected".into()));
                    OperatorStatus::Finished
                }
            }
        }
        "UI_OT_jump_to_target_button" => {
            let target = context.jump_target.clone().unwrap();
            actions.push(OpAction::JumpToTarget(target));
            actions.push(OpAction::UndoPush("Jump to Target".into()));
            OperatorStatus::Finished
        }
        "UI_OT_editsource" => match &context.button_source {
            Some((filepath, line)) if context.edit_source.enabled => {
                actions.push(OpAction::OpenTextEditor {
                    filepath: filepath.clone(),
                    line: *line,
                });
                OperatorStatus::Finished
            }
            _ => OperatorStatus::Cancelled,
        },
        "UI_OT_reloadtranslation" => {
            actions.push(OpAction::ReloadTranslation);
            actions.push(OpAction::RegionRedrawImmediate);
            OperatorStatus::Finished
        }
        "UI_OT_button_execute" => {
            if context.has_active_button {
                actions.push(OpAction::ActivateButton);
                OperatorStatus::Finished
            } else {
                OperatorStatus::Cancelled
            }
        }
        "UI_OT_button_string_clear" => {
            context.active_button_text = Some(String::new());
            actions.push(OpAction::RegionRedraw);
            OperatorStatus::Finished
        }
        "UI_OT_drop_color" => match context.drag_color {
            Some(color) => {
                if let Some(prop) = context.active_property.as_mut() {
                    for (channel, value) in prop.values.iter_mut().enumerate() {
                        if let Some(component) = color.get(channel) {
                            *value = *component as f64;
                        }
                    }
                    actions.push(OpAction::PropertyUpdate {
                        data_path: prop.full_data_path(),
                    });
                }
                OperatorStatus::Finished
            }
            None => OperatorStatus::Cancelled,
        },
        "UI_OT_drop_name" => match context.drag_name.clone() {
            Some(name) => {
                context.active_button_text = Some(name);
                actions.push(OpAction::UndoPush("Drop Name".into()));
                OperatorStatus::Finished
            }
            None => OperatorStatus::Cancelled,
        },
        "UI_OT_drop_material" => match context.drag_material.clone() {
            Some(material) => {
                let slot = context.active_material_slot;
                if slot < context.material_slots.len() {
                    context.material_slots[slot] = Some(material);
                    actions.push(OpAction::UndoPush("Drop Material".into()));
                    OperatorStatus::Finished
                } else {
                    OperatorStatus::Cancelled
                }
            }
            None => OperatorStatus::Cancelled,
        },
        "UI_OT_list_start_filter" => {
            // Unhide filter options and start text editing.
            context.list_filter_visible = true;
            actions.push(OpAction::StartTextEdit("list filter".into()));
            OperatorStatus::Finished
        }
        "UI_OT_view_start_filter" => {
            actions.push(OpAction::StartTextEdit("view filter".into()));
            OperatorStatus::Finished
        }
        "UI_OT_view_drop" => {
            actions.push(OpAction::RegionRedraw);
            OperatorStatus::Finished
        }
        "UI_OT_view_scroll" => {
            context.view_scroll_offset = view_scroll(
                context.view_scroll_offset,
                params.scroll_delta,
                context.view_items.len(),
                context.view_page_size,
            );
            actions.push(OpAction::ScrollView {
                delta: params.scroll_delta,
            });
            OperatorStatus::Finished
        }
        "UI_OT_view_item_rename" => {
            let index = find_active_view_item(&context.view_items).unwrap();
            actions.push(OpAction::StartTextEdit(context.view_items[index].name.clone()));
            OperatorStatus::Finished
        }
        "UI_OT_view_item_select" => {
            let index = params
                .view_item_index
                .or_else(|| find_active_view_item(&context.view_items));
            match index {
                Some(index)
                    if view_item_click_select(
                        &mut context.view_items,
                        index,
                        params.extend,
                        params.range,
                    ) =>
                {
                    OperatorStatus::Finished
                }
                _ => OperatorStatus::Cancelled,
            }
        }
        "UI_OT_view_item_delete" => {
            if view_item_delete(&mut context.view_items) > 0 {
                actions.push(OpAction::RegionRedraw);
                OperatorStatus::Finished
            } else {
                OperatorStatus::Cancelled
            }
        }
        "UI_OT_view_item_navigate" => {
            let direction = params.direction.unwrap_or(Direction::Down);
            if view_item_navigate(&mut context.view_items, direction, params.extend) {
                OperatorStatus::Finished
            } else {
                OperatorStatus::Cancelled
            }
        }
        "UI_OT_view_item_focus" => match find_active_view_item(&context.view_items) {
            Some(index) => {
                context.view_scroll_offset = view_scroll(
                    index as i32,
                    0,
                    context.view_items.len(),
                    context.view_page_size,
                );
                actions.push(OpAction::FocusViewItem(index));
                OperatorStatus::Finished
            }
            None => OperatorStatus::Cancelled,
        },
        "UI_OT_view_item_page_scroll" => {
            let direction = params.direction.unwrap_or(Direction::Down);
            if view_item_page_scroll(&mut context.view_items, direction, context.view_page_size) {
                OperatorStatus::Finished
            } else {
                OperatorStatus::Cancelled
            }
        }
        "UI_OT_region_start_filter" => {
            context.region_filter_visible = true;
            actions.push(OpAction::StartTextEdit("region filter".into()));
            OperatorStatus::Finished
        }
        "UI_OT_region_clear_filter" => {
            context.region_filter_visible = false;
            context.region_filter_text.clear();
            actions.push(OpAction::RegionRedraw);
            OperatorStatus::Finished
        }
        _ => OperatorStatus::Cancelled,
    };
    (status, actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context_with_prop() -> OpContext {
        let mut prop = ActiveButtonProperty::new("Cube", "location");
        prop.is_array = true;
        prop.array_length = 3;
        prop.index = 1;
        prop.values = vec![1.0, 2.0, 3.0];
        prop.default_values = vec![0.0, 0.0, 0.0];
        prop.drivers = vec![Some("0.0".into()), None, Some("2.0".into())];
        OpContext {
            active_property: Some(prop),
            region_active: true,
            ..Default::default()
        }
    }

    #[test]
    fn operator_table_is_complete_and_unique() {
        assert_eq!(OPERATORS.len(), 35);
        let mut idnames: Vec<&str> = OPERATORS.iter().map(|def| def.idname).collect();
        idnames.sort();
        idnames.dedup();
        assert_eq!(idnames.len(), OPERATORS.len());
        assert!(operator_def("UI_OT_copy_data_path_button").is_some());
        assert!(operator_def("UI_OT_nope").is_none());
        for (idname, _) in OVERRIDE_IDTEMPLATE_MENU {
            assert!(operator_def(idname).is_some());
        }
    }

    #[test]
    fn copy_data_path_and_python_command() {
        let mut context = context_with_prop();
        let (status, actions) =
            operator_exec("UI_OT_copy_data_path_button", &mut context, &OpParams::default());
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(context.clipboard.as_deref(), Some("location[1]"));
        assert!(actions
            .iter()
            .any(|action| matches!(action, OpAction::ClipboardSet(_))));

        context.active_property.as_mut().unwrap().python_command =
            Some("bpy.ops.object.add()".into());
        let (status, _) = operator_exec(
            "UI_OT_copy_python_command_button",
            &mut context,
            &OpParams::default(),
        );
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(context.clipboard.as_deref(), Some("bpy.ops.object.add()"));
    }

    #[test]
    fn reset_assign_unset_defaults() {
        let mut context = context_with_prop();
        operator_exec("UI_OT_assign_default_button", &mut context, &OpParams::default());
        assert_eq!(
            context.active_property.as_ref().unwrap().default_values,
            vec![1.0, 2.0, 3.0]
        );
        context.active_property.as_mut().unwrap().values = vec![9.0, 9.0, 9.0];
        operator_exec("UI_OT_reset_default_button", &mut context, &OpParams::default());
        assert_eq!(
            context.active_property.as_ref().unwrap().values,
            vec![1.0, 2.0, 3.0]
        );
        operator_exec("UI_OT_unset_property_button", &mut context, &OpParams::default());
        assert!(!context.active_property.as_ref().unwrap().is_set);
    }

    #[test]
    fn override_lifecycle_polls() {
        let mut context = context_with_prop();
        // Not an override owner: add/remove both poll-fail.
        assert!(!operator_poll("UI_OT_override_add_button", &context));
        context.active_property.as_mut().unwrap().owner_is_override = true;
        assert!(operator_poll("UI_OT_override_add_button", &context));
        operator_exec("UI_OT_override_add_button", &mut context, &OpParams::default());
        assert!(!operator_poll("UI_OT_override_add_button", &context));
        assert!(operator_poll("UI_OT_override_remove_button", &context));
        operator_exec("UI_OT_override_remove_button", &mut context, &OpParams::default());
        assert!(operator_poll("UI_OT_override_add_button", &context));

        // Id-template make/reset/clear.
        context.idtemplate_is_linked = true;
        assert!(operator_poll("UI_OT_override_idtemplate_make", &context));
        operator_exec(
            "UI_OT_override_idtemplate_make",
            &mut context,
            &OpParams::default(),
        );
        assert!(operator_poll("UI_OT_override_idtemplate_clear", &context));
        operator_exec(
            "UI_OT_override_idtemplate_clear",
            &mut context,
            &OpParams::default(),
        );
        assert!(!operator_poll("UI_OT_override_idtemplate_clear", &context));
    }

    #[test]
    fn copy_to_selected_and_driver() {
        let mut context = context_with_prop();
        let mut target = SelectedTarget::new("Suzanne");
        target.properties.insert("location".into());
        target.values.insert("location".into(), vec![0.0, 0.0, 0.0]);
        target
            .animated_channels
            .insert("location".into(), BTreeSet::from([2]));
        let mut unmatched = SelectedTarget::new("Camera");
        unmatched.properties.insert("rotation".into());
        context.selected_targets = vec![target, unmatched];

        // Single channel (index 1) copy.
        let (status, _) = operator_exec(
            "UI_OT_copy_to_selected_button",
            &mut context,
            &OpParams::default(),
        );
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(
            context.selected_targets[0].values["location"],
            vec![0.0, 2.0, 0.0]
        );

        // Whole-array driver copy; channel 2 is animated on target.
        let params = OpParams {
            all: true,
            ..Default::default()
        };
        let (status, _) = operator_exec("UI_OT_copy_driver_to_selected_button", &mut context, &params);
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(
            context.selected_targets[0].drivers["location"],
            vec![Some("0.0".to_string()), None, None]
        );
    }

    #[test]
    fn view_item_operators() {
        let mut context = OpContext {
            view_focused: true,
            view_page_size: 2,
            view_items: (0..5).map(|i| ViewItem::new(&format!("item{i}"))).collect(),
            ..Default::default()
        };
        context.view_items[0].active = true;
        context.view_items[0].selected = true;

        let params = OpParams {
            direction: Some(Direction::Down),
            ..Default::default()
        };
        operator_exec("UI_OT_view_item_navigate", &mut context, &params);
        assert_eq!(find_active_view_item(&context.view_items), Some(1));
        assert!(context.view_items[1].selected);
        assert!(!context.view_items[0].selected);

        operator_exec("UI_OT_view_item_page_scroll", &mut context, &params);
        assert_eq!(find_active_view_item(&context.view_items), Some(3));

        // Range select back to the start, then delete.
        let params = OpParams {
            view_item_index: Some(0),
            range: true,
            ..Default::default()
        };
        operator_exec("UI_OT_view_item_select", &mut context, &params);
        assert_eq!(
            context.view_items.iter().filter(|item| item.selected).count(),
            4
        );
        let (status, _) = operator_exec("UI_OT_view_item_delete", &mut context, &OpParams::default());
        assert_eq!(status, OperatorStatus::Finished);
        assert_eq!(context.view_items.len(), 1);
        assert_eq!(context.view_items[0].name, "item4");
    }

    #[test]
    fn drops_and_filters() {
        let mut context = context_with_prop();
        context.drag_color = Some([0.1, 0.2, 0.3, 1.0]);
        operator_exec("UI_OT_drop_color", &mut context, &OpParams::default());
        let values = &context.active_property.as_ref().unwrap().values;
        assert!((values[0] - 0.1).abs() < 1e-6);
        assert!((values[2] - 0.3).abs() < 1e-6);

        context.drag_material = Some("Steel".into());
        context.material_slots = vec![None, None];
        context.active_material_slot = 1;
        operator_exec("UI_OT_drop_material", &mut context, &OpParams::default());
        assert_eq!(context.material_slots[1].as_deref(), Some("Steel"));

        // Region filter show/clear poll cycle.
        assert!(!operator_poll("UI_OT_region_clear_filter", &context));
        operator_exec("UI_OT_region_start_filter", &mut context, &OpParams::default());
        assert!(context.region_filter_visible);
        context.region_filter_text = "loc".into();
        operator_exec("UI_OT_region_clear_filter", &mut context, &OpParams::default());
        assert!(!context.region_filter_visible);
        assert!(context.region_filter_text.is_empty());
    }

    #[test]
    fn poll_failure_cancels_without_side_effects() {
        let mut context = OpContext::default();
        let (status, actions) =
            operator_exec("UI_OT_copy_data_path_button", &mut context, &OpParams::default());
        assert_eq!(status, OperatorStatus::Cancelled);
        assert!(actions.is_empty());
        assert_eq!(context.clipboard, None);
        let (status, _) = operator_exec("UI_OT_unknown", &mut context, &OpParams::default());
        assert_eq!(status, OperatorStatus::Cancelled);
    }
}

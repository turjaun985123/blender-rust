//! RNA surface for UI types: UILayout, Panel, UIList, Header, Menu,
//! AssetShelf, FileHandler and the layout/textbox state structs.
//! Property/function/enum definitions are data tables; registration,
//! refinement, UIList filtering and layout accessors run on local models.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_ui.cc";
pub const ORIGINAL_LINES: usize = 2674;
pub const STATUS: &str = "written-partial: Python poll/draw callback invocation and RNA extension allocation need the RNA/Python runtime; WM screen/region traversal and notifier dispatch need WM; space/region/icon/asset-library-type enum tables and RNA_api_ui_layout functions are defined in other files";
/// Update callback applied to properties without their own (empty = none).
pub const FALLBACK_UPDATE: &str = "";

use std::collections::HashMap;

/// One entry of an RNA enum/flag item table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    /// Numeric value (`value_expr` keeps the upstream constant name).
    pub value: i64,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: i64,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA struct (type) definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub refine_func: &'static str,
    pub register_func: &'static str,
    pub unregister_func: &'static str,
    /// Remaining builder options, `;`-joined (translation context, nested, ...).
    pub flags: &'static str,
}

/// RNA property definition: kind/subtype, label/description, SDNA mapping,
/// ranges, default expression, enum table name, callbacks and builder flags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// bool/int/float/string/enum/enum_flag/float_array/int_array/pointer/collection.
    pub kind: &'static str,
    /// PROP_* subtype, empty when none was given.
    pub subtype: &'static str,
    /// Element count for arrays, -1 when not an array or dynamic.
    pub array_len: i64,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    /// Bit-flag constant name for boolean/enum-flag SDNA mappings.
    pub sdna_flag: &'static str,
    pub sdna_flag_value: Option<i64>,
    pub struct_type: &'static str,
    /// Enum item table name, empty for non-enum properties.
    pub items: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_expr: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<f64>,
    pub default_expr: &'static str,
    pub editable: Option<bool>,
    pub animatable: Option<bool>,
    pub never_null: bool,
    pub required: bool,
    /// "", "required" or "optional" (registerable on Python subclasses).
    pub registerable: &'static str,
    /// Update callback name and/or notifier flags, `|`-joined.
    pub update: &'static str,
    /// Getter/setter/itemf callback names, comma-joined.
    pub funcs: &'static str,
    pub maxlength: Option<i64>,
    /// Remaining builder options, `;`-joined.
    pub flags: &'static str,
}

/// RNA function definition; parameters live in `PARAM_DEFS` keyed by
/// `StructName.function_name` in their `struct_name` field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub registerable: &'static str,
    pub flags: &'static str,
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|s| s.name == name)
}
pub fn properties_of(struct_name: &str) -> Vec<&'static PropertyDef> {
    PROPERTY_DEFS.iter().filter(|p| p.struct_name == struct_name).collect()
}
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTY_DEFS
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn functions_of(struct_name: &str) -> Vec<&'static FunctionDef> {
    FUNCTION_DEFS.iter().filter(|f| f.struct_name == struct_name).collect()
}
pub fn params_of(struct_name: &str, function: &str) -> Vec<&'static PropertyDef> {
    let key = format!("{struct_name}.{function}");
    PARAM_DEFS.iter().filter(|p| p.struct_name == key).collect()
}
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}
pub fn enum_value(table: &str, identifier: &str) -> Option<i64> {
    enum_table(table)?.iter().find(|i| i.identifier == identifier).map(|i| i.value)
}
pub fn enum_identifier(table: &str, value: i64) -> Option<&'static str> {
    enum_table(table)?.iter().find(|i| i.value == value).map(|i| i.identifier)
}

/// Runtime value held by a local stand-in instance.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Enum(i64),
    EnumFlag(i64),
    FloatArray(Vec<f64>),
    IntArray(Vec<i64>),
    Pointer(Option<String>),
    Collection(Vec<String>),
}

impl PropertyDef {
    /// Parse the recorded default expression when it is a plain literal or a
    /// known enum constant of this property's table.
    pub fn default_value(&self) -> Option<Value> {
        let e = self.default_expr.trim();
        if e.is_empty() {
            return None;
        }
        match self.kind {
            "bool" => match e {
                "true" | "1" => Some(Value::Bool(true)),
                "false" | "0" => Some(Value::Bool(false)),
                _ => None,
            },
            "int" => e.parse::<i64>().ok().map(Value::Int),
            "float" => e.trim_end_matches('f').parse::<f64>().ok().map(Value::Float),
            "string" => Some(Value::Str(e.trim_matches('"').to_string())),
            "enum" | "enum_flag" => {
                if let Ok(v) = e.parse::<i64>() {
                    return Some(if self.kind == "enum" { Value::Enum(v) } else { Value::EnumFlag(v) });
                }
                let items = enum_table(self.items)?;
                items
                    .iter()
                    .find(|i| i.value_expr == e || i.identifier == e)
                    .map(|i| if self.kind == "enum" { Value::Enum(i.value) } else { Value::EnumFlag(i.value) })
            }
            _ => None,
        }
    }
    fn clamp(&self, v: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => v.clamp(lo, hi),
            None => v,
        }
    }
}

/// Local stand-in for an RNA struct instance: property values keyed by
/// identifier, plus the update callbacks / notifiers a set would trigger.
#[derive(Clone, Debug, Default)]
pub struct Instance {
    pub struct_name: String,
    pub values: HashMap<String, Value>,
    pub update_log: Vec<String>,
}

impl Instance {
    pub fn new(struct_name: &str) -> Self {
        Self { struct_name: struct_name.to_string(), values: HashMap::new(), update_log: Vec::new() }
    }
    pub fn get(&self, identifier: &str) -> Option<&Value> {
        self.values.get(identifier)
    }
    /// Seed every property of this struct that carries a literal default.
    pub fn apply_defaults(&mut self) {
        for def in properties_of(&self.struct_name.clone()) {
            if let Some(v) = def.default_value() {
                self.values.insert(def.identifier.to_string(), v);
            }
        }
    }
    /// Set a property with RNA-like validation: read-only properties are
    /// rejected, numbers are clamped to the hard range, enum values must be
    /// members of the local table when one is known, strings honour
    /// `maxlength`, and the update callback (or the file-wide fallback) is
    /// recorded. Returns the value actually stored.
    pub fn set(&mut self, identifier: &str, value: Value) -> Result<Value, String> {
        let def = find_property(&self.struct_name, identifier)
            .ok_or_else(|| format!("no property {identifier} on {}", self.struct_name))?;
        if def.editable == Some(false) {
            return Err(format!("{}.{} is read-only", self.struct_name, identifier));
        }
        let stored = match (def.kind, value) {
            ("bool", Value::Bool(b)) => Value::Bool(b),
            ("int", Value::Int(v)) => Value::Int(def.clamp(v as f64) as i64),
            ("float", Value::Float(v)) => Value::Float(def.clamp(v)),
            ("float", Value::Int(v)) => Value::Float(def.clamp(v as f64)),
            ("string", Value::Str(mut s)) => {
                if let Some(max) = def.maxlength {
                    if max > 0 {
                        s = s.chars().take(max as usize).collect();
                    }
                }
                Value::Str(s)
            }
            ("enum", Value::Enum(v)) => {
                if let Some(items) = enum_table(def.items) {
                    if !items.is_empty() && !items.iter().any(|i| i.value == v) {
                        return Err(format!("{v} is not a member of {}", def.items));
                    }
                }
                Value::Enum(v)
            }
            ("enum_flag", Value::EnumFlag(v)) => {
                if let Some(items) = enum_table(def.items) {
                    let known: i64 = items.iter().fold(0, |acc, i| acc | i.value);
                    if !items.is_empty() && v & !known != 0 {
                        return Err(format!("{v} has bits outside {}", def.items));
                    }
                }
                Value::EnumFlag(v)
            }
            ("float_array", Value::FloatArray(mut vs)) => {
                if def.array_len > 0 {
                    vs.truncate(def.array_len as usize);
                }
                for v in &mut vs {
                    *v = def.clamp(*v);
                }
                Value::FloatArray(vs)
            }
            ("int_array", Value::IntArray(mut vs)) => {
                if def.array_len > 0 {
                    vs.truncate(def.array_len as usize);
                }
                for v in &mut vs {
                    *v = def.clamp(*v as f64) as i64;
                }
                Value::IntArray(vs)
            }
            ("pointer", Value::Pointer(p)) => {
                if def.never_null && p.is_none() {
                    return Err(format!("{}.{} may not be null", self.struct_name, identifier));
                }
                Value::Pointer(p)
            }
            ("collection", Value::Collection(c)) => Value::Collection(c),
            (kind, other) => return Err(format!("value {other:?} does not match kind {kind}")),
        };
        self.values.insert(identifier.to_string(), stored.clone());
        if !def.update.is_empty() {
            self.update_log.push(def.update.to_string());
        } else if !FALLBACK_UPDATE.is_empty() {
            self.update_log.push(FALLBACK_UPDATE.to_string());
        }
        Ok(stored)
    }
    /// Reconstruct an SDNA flag word from the boolean properties mapped onto
    /// `sdna` field bits (honouring negative mappings).
    pub fn flag_word(&self, sdna: &str) -> i64 {
        let mut word = 0i64;
        for def in properties_of(&self.struct_name) {
            if def.kind == "bool" && def.sdna == sdna {
                if let (Some(bit), Some(Value::Bool(b))) =
                    (def.sdna_flag_value, self.values.get(def.identifier))
                {
                    let negative = def.flags.split(';').any(|f| f == "sdna_negative");
                    if *b != negative {
                        word |= bit;
                    }
                }
            }
        }
        word
    }
    /// Apply an SDNA flag word back onto the boolean properties.
    pub fn set_flag_word(&mut self, sdna: &str, word: i64) {
        for def in properties_of(&self.struct_name.clone()) {
            if def.kind == "bool" && def.sdna == sdna {
                if let Some(bit) = def.sdna_flag_value {
                    let negative = def.flags.split(';').any(|f| f == "sdna_negative");
                    let on = (word & bit) != 0;
                    self.values.insert(def.identifier.to_string(), Value::Bool(on != negative));
                }
            }
        }
    }
}

// ---- Enum item tables ----
pub const ALIGNMENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "int(ui::LayoutAlign::Expand)", identifier: "EXPAND", icon: 0, name: "Expand", description: "" },
    EnumItem { value: 1, value_expr: "int(ui::LayoutAlign::Left)", identifier: "LEFT", icon: 0, name: "Left", description: "" },
    EnumItem { value: 2, value_expr: "int(ui::LayoutAlign::Center)", identifier: "CENTER", icon: 0, name: "Center", description: "" },
    EnumItem { value: 3, value_expr: "int(ui::LayoutAlign::Right)", identifier: "RIGHT", icon: 0, name: "Right", description: "" },
];
pub const ASSET_SHELF_FLAG_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "ASSET_SHELF_TYPE_FLAG_NO_ASSET_DRAG", identifier: "NO_ASSET_DRAG", icon: 0, name: "No Asset Dragging", description: "Disable the default asset dragging on drag events. Useful for implementing custom dragging via custom key-map items." },
    EnumItem { value: 2, value_expr: "ASSET_SHELF_TYPE_FLAG_DEFAULT_VISIBLE", identifier: "DEFAULT_VISIBLE", icon: 0, name: "Visible by Default", description: "Unhide the asset shelf when it's available for the first time, otherwise it will be hidden" },
    EnumItem { value: 4, value_expr: "ASSET_SHELF_TYPE_FLAG_STORE_CATALOGS_IN_PREFS", identifier: "STORE_ENABLED_CATALOGS_IN_PREFERENCES", icon: 0, name: "Store Enabled Catalogs in Preferences", description: "Store the shelf's enabled catalogs in the preferences rather than the local asset shelf settings" },
    EnumItem { value: 8, value_expr: "ASSET_SHELF_TYPE_FLAG_ACTIVATE_FOR_CONTEXT_MENU", identifier: "ACTIVATE_FOR_CONTEXT_MENU", icon: 0, name: "", description: "When spawning a context menu for an asset, activate the asset and call `bl_activate_operator` if present, rather than just highlighting the asset" },
];
pub const DIRECTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "int(ui::LayoutDirection::Horizontal)", identifier: "HORIZONTAL", icon: 0, name: "Horizontal", description: "" },
    EnumItem { value: 0, value_expr: "int(ui::LayoutDirection::Vertical)", identifier: "VERTICAL", icon: 0, name: "Vertical", description: "" },
];
pub const EMBOSS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "int(ui::EmbossType::Emboss)", identifier: "NORMAL", icon: 0, name: "Regular", description: "Draw standard button emboss style" },
    EnumItem { value: 0, value_expr: "int(ui::EmbossType::None)", identifier: "NONE", icon: 0, name: "None", description: "Draw only text and icons" },
    EnumItem { value: 2, value_expr: "int(ui::EmbossType::Pulldown)", identifier: "PULLDOWN_MENU", icon: 0, name: "Pull-down Menu", description: "Draw pull-down menu style" },
    EnumItem { value: 3, value_expr: "int(ui::EmbossType::PieMenu)", identifier: "PIE_MENU", icon: 0, name: "Pie Menu", description: "Draw radial menu style" },
    EnumItem { value: 4, value_expr: "int(ui::EmbossType::NoneOrStatus)", identifier: "NONE_OR_STATUS", icon: 0, name: "None or Status", description: "Draw with no emboss unless the button has a coloring status like an animation state" },
];
pub const MENU_FLAG_ITEMS: &[EnumItem] = &[
    EnumItem { value: 2, value_expr: "int(MenuTypeFlag::SearchOnKeyPress)", identifier: "SEARCH_ON_KEY_PRESS", icon: 0, name: "Search on Key Press", description: "Open a menu search when a key pressed while the menu is open" },
];
pub const PANEL_FLAG_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "PANEL_TYPE_DEFAULT_CLOSED", identifier: "DEFAULT_CLOSED", icon: 0, name: "Default Closed", description: "Defines if the panel has to be open or collapsed at the time of its creation" },
    EnumItem { value: 2, value_expr: "PANEL_TYPE_NO_HEADER", identifier: "HIDE_HEADER", icon: 0, name: "Hide Header", description: "If set to False, the panel shows a header, which contains a clickable arrow to collapse the panel and the label (see bl_label)" },
    EnumItem { value: 16, value_expr: "PANEL_TYPE_INSTANCED", identifier: "INSTANCED", icon: 0, name: "Instanced Panel", description: "Multiple panels with this type can be used as part of a list depending on data external to the UI. Used to create panels for the modifiers and other stacks." },
    EnumItem { value: 4, value_expr: "PANEL_TYPE_HEADER_EXPAND", identifier: "HEADER_LAYOUT_EXPAND", icon: 0, name: "Expand Header Layout", description: "Allow buttons in the header to stretch and shrink to fill the entire layout width" },
];
pub const RNA_ENUM_OPERATOR_CONTEXT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "int(wmOpCallContext::InvokeDefault)", identifier: "INVOKE_DEFAULT", icon: 0, name: "Invoke Default", description: "" },
    EnumItem { value: 1, value_expr: "int(wmOpCallContext::InvokeRegionWin)", identifier: "INVOKE_REGION_WIN", icon: 0, name: "Invoke Region Window", description: "" },
    EnumItem { value: 2, value_expr: "int(wmOpCallContext::InvokeRegionChannels)", identifier: "INVOKE_REGION_CHANNELS", icon: 0, name: "Invoke Region Channels", description: "" },
    EnumItem { value: 3, value_expr: "int(wmOpCallContext::InvokeRegionPreview)", identifier: "INVOKE_REGION_PREVIEW", icon: 0, name: "Invoke Region Preview", description: "" },
    EnumItem { value: 4, value_expr: "int(wmOpCallContext::InvokeArea)", identifier: "INVOKE_AREA", icon: 0, name: "Invoke Area", description: "" },
    EnumItem { value: 5, value_expr: "int(wmOpCallContext::InvokeScreen)", identifier: "INVOKE_SCREEN", icon: 0, name: "Invoke Screen", description: "" },
    EnumItem { value: 6, value_expr: "int(wmOpCallContext::ExecDefault)", identifier: "EXEC_DEFAULT", icon: 0, name: "Exec Default", description: "" },
    EnumItem { value: 7, value_expr: "int(wmOpCallContext::ExecRegionWin)", identifier: "EXEC_REGION_WIN", icon: 0, name: "Exec Region Window", description: "" },
    EnumItem { value: 8, value_expr: "int(wmOpCallContext::ExecRegionChannels)", identifier: "EXEC_REGION_CHANNELS", icon: 0, name: "Exec Region Channels", description: "" },
    EnumItem { value: 9, value_expr: "int(wmOpCallContext::ExecRegionPreview)", identifier: "EXEC_REGION_PREVIEW", icon: 0, name: "Exec Region Preview", description: "" },
    EnumItem { value: 10, value_expr: "int(wmOpCallContext::ExecArea)", identifier: "EXEC_AREA", icon: 0, name: "Exec Area", description: "" },
    EnumItem { value: 11, value_expr: "int(wmOpCallContext::ExecScreen)", identifier: "EXEC_SCREEN", icon: 0, name: "Exec Screen", description: "" },
];
pub const RNA_ENUM_OPERATOR_CONTEXT_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "int(wmOpCallContext::InvokeDefault)", identifier: "INVOKE_DEFAULT", icon: 0, name: "Invoke Default", description: "" },
    EnumItem { value: 1, value_expr: "int(wmOpCallContext::InvokeRegionWin)", identifier: "INVOKE_REGION_WIN", icon: 0, name: "Invoke Region Window", description: "" },
    EnumItem { value: 2, value_expr: "int(wmOpCallContext::InvokeRegionChannels)", identifier: "INVOKE_REGION_CHANNELS", icon: 0, name: "Invoke Region Channels", description: "" },
    EnumItem { value: 3, value_expr: "int(wmOpCallContext::InvokeRegionPreview)", identifier: "INVOKE_REGION_PREVIEW", icon: 0, name: "Invoke Region Preview", description: "" },
    EnumItem { value: 4, value_expr: "int(wmOpCallContext::InvokeArea)", identifier: "INVOKE_AREA", icon: 0, name: "Invoke Area", description: "" },
    EnumItem { value: 5, value_expr: "int(wmOpCallContext::InvokeScreen)", identifier: "INVOKE_SCREEN", icon: 0, name: "Invoke Screen", description: "" },
    EnumItem { value: 6, value_expr: "int(wmOpCallContext::ExecDefault)", identifier: "EXEC_DEFAULT", icon: 0, name: "Exec Default", description: "" },
    EnumItem { value: 7, value_expr: "int(wmOpCallContext::ExecRegionWin)", identifier: "EXEC_REGION_WIN", icon: 0, name: "Exec Region Window", description: "" },
    EnumItem { value: 8, value_expr: "int(wmOpCallContext::ExecRegionChannels)", identifier: "EXEC_REGION_CHANNELS", icon: 0, name: "Exec Region Channels", description: "" },
    EnumItem { value: 9, value_expr: "int(wmOpCallContext::ExecRegionPreview)", identifier: "EXEC_REGION_PREVIEW", icon: 0, name: "Exec Region Preview", description: "" },
    EnumItem { value: 10, value_expr: "int(wmOpCallContext::ExecArea)", identifier: "EXEC_AREA", icon: 0, name: "Exec Area", description: "" },
    EnumItem { value: 11, value_expr: "int(wmOpCallContext::ExecScreen)", identifier: "EXEC_SCREEN", icon: 0, name: "Exec Screen", description: "" },
];
pub const RNA_ENUM_UILIST_LAYOUT_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "UILST_LAYOUT_DEFAULT", identifier: "DEFAULT", icon: 0, name: "Default Layout", description: "Use the default, multi-rows layout" },
    EnumItem { value: 1, value_expr: "UILST_LAYOUT_COMPACT", identifier: "COMPACT", icon: 0, name: "Compact Layout", description: "Use the compact, single-row layout" },
];
pub const RNA_ENUM_UILIST_LAYOUT_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "UILST_LAYOUT_DEFAULT", identifier: "DEFAULT", icon: 0, name: "Default Layout", description: "Use the default, multi-rows layout" },
    EnumItem { value: 1, value_expr: "UILST_LAYOUT_COMPACT", identifier: "COMPACT", icon: 0, name: "Compact Layout", description: "Use the compact, single-row layout" },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("alignment_items", ALIGNMENT_ITEMS),
    ("asset_shelf_flag_items", ASSET_SHELF_FLAG_ITEMS),
    ("direction_items", DIRECTION_ITEMS),
    ("emboss_items", EMBOSS_ITEMS),
    ("menu_flag_items", MENU_FLAG_ITEMS),
    ("panel_flag_items", PANEL_FLAG_ITEMS),
    ("rna_enum_operator_context_items", RNA_ENUM_OPERATOR_CONTEXT_ITEMS),
    ("rna_enum_operator_context_items_data", RNA_ENUM_OPERATOR_CONTEXT_ITEMS_DATA),
    ("rna_enum_uilist_layout_type_items", RNA_ENUM_UILIST_LAYOUT_TYPE_ITEMS),
    ("rna_enum_uilist_layout_type_items_data", RNA_ENUM_UILIST_LAYOUT_TYPE_ITEMS_DATA),
];
// ---- Struct definitions ----
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef { name: "UILayout", base: "", label: "UI Layout", description: "User interface layout in a panel or header", sdna: "ui::Layout", refine_func: "", register_func: "", unregister_func: "", flags: "" },
    StructDef { name: "Panel", base: "", label: "Panel", description: "Panel containing UI elements", sdna: "Panel", refine_func: "rna_Panel_refine", register_func: "rna_Panel_register", unregister_func: "rna_Panel_unregister", flags: "translation_context=BLT_I18NCONTEXT_DEFAULT_BPYRNA;public_namespace_inherit" },
    StructDef { name: "UIList", base: "", label: "UIList", description: "UI list containing the elements of a collection", sdna: "uiList", refine_func: "rna_UIList_refine", register_func: "rna_UIList_register", unregister_func: "rna_UIList_unregister", flags: "system_idprops_func=rna_UIList_idprops;no_datablock_idproperties;public_namespace_inherit" },
    StructDef { name: "Header", base: "", label: "Header", description: "Editor header containing UI elements", sdna: "Header", refine_func: "rna_Header_refine", register_func: "rna_Header_register", unregister_func: "rna_Header_unregister", flags: "public_namespace_inherit" },
    StructDef { name: "Menu", base: "", label: "Menu", description: "Editor menu containing buttons", sdna: "Menu", refine_func: "rna_Menu_refine", register_func: "rna_Menu_register", unregister_func: "rna_Menu_unregister", flags: "translation_context=BLT_I18NCONTEXT_DEFAULT_BPYRNA;public_namespace_inherit" },
    StructDef { name: "AssetShelf", base: "", label: "Asset Shelf", description: "Regions for quick access to assets", sdna: "", refine_func: "rna_AssetShelf_refine", register_func: "rna_AssetShelf_register", unregister_func: "rna_AssetShelf_unregister", flags: "translation_context=BLT_I18NCONTEXT_DEFAULT_BPYRNA;public_namespace_inherit" },
    StructDef { name: "FileHandler", base: "", label: "File Handler Type", description: "Extends functionality to operators that manages files, such as adding drag and drop support", sdna: "", refine_func: "rna_FileHandler_refine", register_func: "rna_FileHandler_register", unregister_func: "rna_FileHandler_unregister", flags: "translation_context=BLT_I18NCONTEXT_DEFAULT_BPYRNA;public_namespace_inherit" },
    StructDef { name: "LayoutPanelState", base: "", label: "", description: "", sdna: "", refine_func: "", register_func: "", unregister_func: "", flags: "" },
    StructDef { name: "TextboxState", base: "", label: "", description: "", sdna: "TextboxState", refine_func: "", register_func: "", unregister_func: "", flags: "" },
];
// ---- Property definitions ----
pub const PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "UILayout", identifier: "active", kind: "bool", subtype: "", array_len: -1, label: "Active", description: "When false, all items within this layout are grayed out. Values can still be changed and interactions are allowed", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_active_get,rna_UILayout_active_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "active_default", kind: "bool", subtype: "", array_len: -1, label: "Active Default", description: "When true, an operator button defined after this will be activated when pressing return(use with popup dialogs)", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_active_default_get,rna_UILayout_active_default_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "activate_init", kind: "bool", subtype: "", array_len: -1, label: "Activate on Init", description: "When true, buttons defined in popups will be activated on first display (use so you can type into a field without having to click on it first)", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_activate_init_get,rna_UILayout_activate_init_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "operator_context", kind: "enum", subtype: "", array_len: -1, label: "Operator Context", description: "Typically set to 'INVOKE_REGION_WIN', except some cases in :class:`bpy.types.Menu` when it's set to 'EXEC_REGION_WIN'.", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_operator_context_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_op_context_get,rna_UILayout_op_context_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "enabled", kind: "bool", subtype: "", array_len: -1, label: "Enabled", description: "When false, all items within this layout are grayed out. Values cannot be changed and interactions are disabled", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_enabled_get,rna_UILayout_enabled_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "alert", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_alert_get,rna_UILayout_alert_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "alignment", kind: "enum", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "alignment_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_alignment_get,rna_UILayout_alignment_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "direction", kind: "enum", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "direction_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_direction_get", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "scale_x", kind: "float", subtype: "PROP_UNSIGNED", array_len: -1, label: "Scale X", description: "Scale factor along the X for items in this (sub)layout", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_scale_x_get,rna_UILayout_scale_x_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "scale_y", kind: "float", subtype: "PROP_UNSIGNED", array_len: -1, label: "Scale Y", description: "Scale factor along the Y for items in this (sub)layout", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_scale_y_get,rna_UILayout_scale_y_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "ui_units_x", kind: "float", subtype: "PROP_UNSIGNED", array_len: -1, label: "Units X", description: "Fixed size along the X for items in this (sub)layout", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_units_x_get,rna_UILayout_units_x_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "ui_units_y", kind: "float", subtype: "PROP_UNSIGNED", array_len: -1, label: "Units Y", description: "Fixed size along the Y for items in this (sub)layout", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_units_y_get,rna_UILayout_units_y_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "emboss", kind: "enum", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "emboss_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_emboss_get,rna_UILayout_emboss_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "use_property_split", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_property_split_get,rna_UILayout_property_split_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "property_split_factor", kind: "float", subtype: "", array_len: -1, label: "Property Split Factor", description: "Factor used by the layout system when property split is enabled", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: Some((0.4, 0.4)), step: Some(1.0), precision: None, default_expr: "ui::Layout::PROPERTY_SPLIT_FACTOR", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UIlayout_property_split_factor_get", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UILayout", identifier: "use_property_decorate", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UILayout_property_decorate_get,rna_UILayout_property_decorate_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "layout", kind: "pointer", subtype: "", array_len: -1, label: "Layout", description: "Defines the structure of the panel in the UI", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "UILayout", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "text", kind: "string", subtype: "", array_len: -1, label: "Text", description: "Override for the panel label in the UI", sdna: "drawname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "custom_data", kind: "pointer", subtype: "", array_len: -1, label: "Custom Data", description: "Panel data", sdna: "runtime.custom_data_ptr", sdna_flag: "", sdna_flag_value: None, struct_type: "Constraint", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_Panel_custom_data_get,nullptr,rna_Panel_custom_data_typef", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "If this is set, the panel gets a custom ID, otherwise it takes the name of the class used to define the panel. For example, if the class name is \"OBJECT_PT_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_PT_hello\".", sdna: "type->idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_label", kind: "string", subtype: "", array_len: -1, label: "Label", description: "The panel label, shows up in the panel header at the right of the triangle used to collapse the panel", sdna: "type->label", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_translation_context", kind: "string", subtype: "", array_len: -1, label: "", description: "Specific translation context, only define when the label needs to be disambiguated from others using the exact same label", sdna: "type->translation_context", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "BLT_I18NCONTEXT_DEFAULT_BPYRNA", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_description", kind: "string", subtype: "", array_len: -1, label: "", description: "The panel tooltip", sdna: "type->description", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "nullptr,nullptr,rna_Panel_bl_description_set", maxlength: Some(1024), flags: "maxlength=RNA_DYN_DESCR_MAX;never_null=false" },
    PropertyDef { struct_name: "Panel", identifier: "bl_category", kind: "string", subtype: "", array_len: -1, label: "", description: "The category (tab) in which the panel will be displayed, when applicable", sdna: "type->category", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_icon", kind: "enum", subtype: "", array_len: -1, label: "Icon", description: "Icon override for the panel category tab", sdna: "type->icon", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_icon_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_icon_value", kind: "int", subtype: "", array_len: -1, label: "Icon Value", description: "Icon value override for the panel category tab", sdna: "type->icon", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_owner_id", kind: "string", subtype: "", array_len: -1, label: "", description: "The ID owning the data displayed in the panel, if any", sdna: "type->owner_id", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_space_type", kind: "enum", subtype: "", array_len: -1, label: "Space Type", description: "The space where the panel is going to be used in", sdna: "type->space_type", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_space_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_region_type", kind: "enum", subtype: "", array_len: -1, label: "Region Type", description: "The region where the panel is going to be used in", sdna: "type->region_type", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_region_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_context", kind: "string", subtype: "", array_len: -1, label: "Context", description: "The context in which the panel belongs to. (TODO: explain the possible combinations bl_context/bl_region_type/bl_space_type)", sdna: "type->context", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_options", kind: "enum_flag", subtype: "", array_len: -1, label: "Options", description: "Options for this panel type", sdna: "type->flag", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "panel_flag_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_parent_id", kind: "string", subtype: "", array_len: -1, label: "Parent ID Name", description: "If this is set, the panel becomes a sub-panel", sdna: "type->parent_id", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_ui_units_x", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "Units X", description: "When set, defines popup panel width", sdna: "type->ui_units_x", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "bl_order", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "Order", description: "Panels with lower numbers are default ordered before panels with higher numbers", sdna: "type->order", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "use_pin", kind: "bool", subtype: "", array_len: -1, label: "Pin Panel", description: "Show the panel on all tabs", sdna: "flag", sdna_flag: "PNL_PIN", sdna_flag_value: Some(32), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "NC_WINDOW", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel", identifier: "is_popover", kind: "bool", subtype: "", array_len: -1, label: "Popover", description: "", sdna: "flag", sdna_flag: "PNL_POPOVER", sdna_flag_value: Some(64), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "If this is set, the uilist gets a custom ID, otherwise it takes the name of the class used to define the uilist (for example, if the class name is \"OBJECT_UL_vgroups\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_UL_vgroups\")", sdna: "type->idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "list_id", kind: "string", subtype: "", array_len: -1, label: "List Name", description: "Identifier of the list, if any was passed to the \"list_id\" parameter of \"template_list()\"", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UIList_list_id_get,rna_UIList_list_id_length", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "layout_type", kind: "enum", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_uilist_layout_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "use_filter_show", kind: "bool", subtype: "", array_len: -1, label: "Show Filter", description: "Show filtering options", sdna: "filter_flag", sdna_flag: "UILST_FLT_SHOW", sdna_flag_value: Some(1), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "filter_name", kind: "string", subtype: "", array_len: -1, label: "Filter by Name", description: "Only show items matching this name (use '*' as wildcard)", sdna: "filter_byname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "textedit_update" },
    PropertyDef { struct_name: "UIList", identifier: "use_filter_invert", kind: "bool", subtype: "", array_len: -1, label: "Invert", description: "Invert filtering (show hidden items, and vice versa)", sdna: "filter_flag", sdna_flag: "UILST_FLT_EXCLUDE", sdna_flag_value: Some(1073741824), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "use_filter_sort_alpha", kind: "bool", subtype: "", array_len: -1, label: "Sort by Name", description: "Sort items by their name", sdna: "filter_sort_flag", sdna_flag: "UILST_FLT_SORT_ALPHA", sdna_flag_value: Some(1), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "icon=ICON_SORTALPHA" },
    PropertyDef { struct_name: "UIList", identifier: "use_filter_sort_reverse", kind: "bool", subtype: "", array_len: -1, label: "Reverse", description: "Reverse the order of shown items", sdna: "filter_sort_flag", sdna_flag: "UILST_FLT_SORT_REVERSE", sdna_flag_value: Some(2147483648), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "use_filter_sort_lock", kind: "bool", subtype: "", array_len: -1, label: "Lock Order", description: "Lock the order of shown items (user cannot change it)", sdna: "filter_sort_flag", sdna_flag: "UILST_FLT_SORT_LOCK", sdna_flag_value: Some(1073741824), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "bitflag_filter_item", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "FILTER_ITEM", description: "The value of the reserved bitflag 'FILTER_ITEM' (in filter_flags values)", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UIList_filter_const_FILTER_ITEM_get", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList", identifier: "bitflag_item_never_show", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "ITEM_NEVER_SHOW", description: "Skip the item from displaying in the list", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "rna_UIList_item_never_show", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Header", identifier: "layout", kind: "pointer", subtype: "", array_len: -1, label: "Layout", description: "Structure of the header in the UI", sdna: "layout", sdna_flag: "", sdna_flag_value: None, struct_type: "UILayout", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Header", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "If this is set, the header gets a custom ID, otherwise it takes the name of the class used to define the header; for example, if the class name is \"OBJECT_HT_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_HT_hello\"", sdna: "type->idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Header", identifier: "bl_space_type", kind: "enum", subtype: "", array_len: -1, label: "Space Type", description: "The space where the header is going to be used in", sdna: "type->space_type", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_space_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Header", identifier: "bl_region_type", kind: "enum", subtype: "", array_len: -1, label: "Region Type", description: "The region where the header is going to be used in (defaults to header region)", sdna: "type->region_type", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_region_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "RGN_TYPE_HEADER", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu", identifier: "layout", kind: "pointer", subtype: "", array_len: -1, label: "Layout", description: "Defines the structure of the menu in the UI", sdna: "layout", sdna_flag: "", sdna_flag_value: None, struct_type: "UILayout", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "If this is set, the menu gets a custom ID, otherwise it takes the name of the class used to define the menu (for example, if the class name is \"OBJECT_MT_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_MT_hello\")", sdna: "type->idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu", identifier: "bl_label", kind: "string", subtype: "", array_len: -1, label: "Label", description: "The menu label", sdna: "type->label", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu", identifier: "bl_translation_context", kind: "string", subtype: "", array_len: -1, label: "", description: "", sdna: "type->translation_context", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "BLT_I18NCONTEXT_DEFAULT_BPYRNA", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu", identifier: "bl_description", kind: "string", subtype: "", array_len: -1, label: "", description: "", sdna: "type->description", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "nullptr,nullptr,rna_Menu_bl_description_set", maxlength: Some(1024), flags: "maxlength=RNA_DYN_DESCR_MAX;never_null=false" },
    PropertyDef { struct_name: "Menu", identifier: "bl_owner_id", kind: "string", subtype: "", array_len: -1, label: "", description: "", sdna: "type->owner_id", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu", identifier: "bl_options", kind: "enum_flag", subtype: "", array_len: -1, label: "Options", description: "Options for this menu type", sdna: "type->flag", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "menu_flag_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "If this is set, the asset gets a custom ID, otherwise it takes the name of the class used to define the asset (for example, if the class name is \"OBJECT_AST_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_AST_hello\")", sdna: "type->idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "bl_space_type", kind: "enum", subtype: "", array_len: -1, label: "Space Type", description: "The space where the asset shelf will show up in. Ignored for popup asset shelves which can be displayed in any space.", sdna: "type->space_type", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_space_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "bl_options", kind: "enum_flag", subtype: "", array_len: -1, label: "Options", description: "Options for this asset shelf type", sdna: "type->flag", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "asset_shelf_flag_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "bl_activate_operator", kind: "string", subtype: "", array_len: -1, label: "Activate Operator", description: "Operator to call when activating an item with asset reference properties", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "rna_AssetShelf_activate_operator_get,rna_AssetShelf_activate_operator_length,rna_AssetShelf_activate_operator_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "bl_drag_operator", kind: "string", subtype: "", array_len: -1, label: "Drag Operator", description: "Operator to call when dragging an item with asset reference properties", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "rna_AssetShelf_drag_operator_get,rna_AssetShelf_drag_operator_length,rna_AssetShelf_drag_operator_set", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "bl_default_preview_size", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "Default Preview Size", description: "Default size of the asset preview thumbnails in pixels", sdna: "type->default_preview_size", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((32.0, 256.0)), range_expr: "32, 256", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_action", kind: "bool", subtype: "", array_len: -1, label: "Actions", description: "Show Action data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_AC", sdna_flag_value: Some(1), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_ACTION;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_armature", kind: "bool", subtype: "", array_len: -1, label: "Armatures", description: "Show Armature data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_AR", sdna_flag_value: Some(2), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_ARMATURE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_brush", kind: "bool", subtype: "", array_len: -1, label: "Brushes", description: "Show Brushes data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_BR", sdna_flag_value: Some(4), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_BRUSH_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_camera", kind: "bool", subtype: "", array_len: -1, label: "Cameras", description: "Show Camera data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_CA", sdna_flag_value: Some(8), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_CAMERA_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_cachefile", kind: "bool", subtype: "", array_len: -1, label: "Cache Files", description: "Show Cache File data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_CF", sdna_flag_value: Some(268435456), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_FILE;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_curve", kind: "bool", subtype: "", array_len: -1, label: "Curves", description: "Show Curve data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_CU_LEGACY", sdna_flag_value: Some(16), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_CURVE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_annotations", kind: "bool", subtype: "", array_len: -1, label: "Annotations", description: "Show Annotation data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_GD_LEGACY", sdna_flag_value: Some(32), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_OUTLINER_DATA_GREASEPENCIL;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_grease_pencil", kind: "bool", subtype: "", array_len: -1, label: "Grease Pencil", description: "Show Grease Pencil data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_GP", sdna_flag_value: Some(1099511627776), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_GREASEPENCIL;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_group", kind: "bool", subtype: "", array_len: -1, label: "Collections", description: "Show Collection data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_GR", sdna_flag_value: Some(64), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_GROUP;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_dynamic_override", kind: "bool", subtype: "", array_len: -1, label: "Dynamic Overrides", description: "Show Dynamic Override data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_OV", sdna_flag_value: Some(4398046511104), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_DYNAMIC_OVERRIDE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_curves", kind: "bool", subtype: "", array_len: -1, label: "Hair Curves", description: "Show/hide Curves data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_CV", sdna_flag_value: Some(4294967296), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_CURVES_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_image", kind: "bool", subtype: "", array_len: -1, label: "Images", description: "Show Image data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_IM", sdna_flag_value: Some(128), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_IMAGE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_light", kind: "bool", subtype: "", array_len: -1, label: "Lights", description: "Show Light data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_LA", sdna_flag_value: Some(256), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_LIGHT_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_light_probe", kind: "bool", subtype: "", array_len: -1, label: "Light Probes", description: "Show Light Probe data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_LP", sdna_flag_value: Some(2147483648), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_OUTLINER_DATA_LIGHTPROBE;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_linestyle", kind: "bool", subtype: "", array_len: -1, label: "Freestyle Linestyles", description: "Show Freestyle's Line Style data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_LS", sdna_flag_value: Some(512), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_LINE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_lattice", kind: "bool", subtype: "", array_len: -1, label: "Lattices", description: "Show Lattice data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_LT", sdna_flag_value: Some(1024), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_LATTICE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_material", kind: "bool", subtype: "", array_len: -1, label: "Materials", description: "Show Material data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_MA", sdna_flag_value: Some(2048), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_MATERIAL_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_metaball", kind: "bool", subtype: "", array_len: -1, label: "Metaballs", description: "Show Metaball data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_MB", sdna_flag_value: Some(4096), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_META_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_movie_clip", kind: "bool", subtype: "", array_len: -1, label: "Movie Clips", description: "Show Movie Clip data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_MC", sdna_flag_value: Some(8192), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_TRACKER;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_mesh", kind: "bool", subtype: "", array_len: -1, label: "Meshes", description: "Show Mesh data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_ME", sdna_flag_value: Some(16384), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_MESH_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_mask", kind: "bool", subtype: "", array_len: -1, label: "Masks", description: "Show Mask data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_MSK", sdna_flag_value: Some(32768), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_MOD_MASK;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_node_tree", kind: "bool", subtype: "", array_len: -1, label: "Node Trees", description: "Show Node Tree data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_NT", sdna_flag_value: Some(65536), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_NODETREE;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_object", kind: "bool", subtype: "", array_len: -1, label: "Objects", description: "Show Object data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_OB", sdna_flag_value: Some(131072), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_OBJECT_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_particle_settings", kind: "bool", subtype: "", array_len: -1, label: "Particles Settings", description: "Show Particle Settings data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_PA", sdna_flag_value: Some(134217728), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_PARTICLE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_palette", kind: "bool", subtype: "", array_len: -1, label: "Palettes", description: "Show Palette data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_PAL", sdna_flag_value: Some(262144), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_COLOR;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_paint_curve", kind: "bool", subtype: "", array_len: -1, label: "Paint Curves", description: "Show Paint Curve data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_PC", sdna_flag_value: Some(524288), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_CURVE_BEZCURVE;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_pointcloud", kind: "bool", subtype: "", array_len: -1, label: "Point Clouds", description: "Show/hide Point Cloud data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_PT", sdna_flag_value: Some(8589934592), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_POINTCLOUD_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_scene", kind: "bool", subtype: "", array_len: -1, label: "Scenes", description: "Show Scene data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_SCE", sdna_flag_value: Some(1048576), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_SCENE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_speaker", kind: "bool", subtype: "", array_len: -1, label: "Speakers", description: "Show Speaker data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_SPK", sdna_flag_value: Some(2097152), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_SPEAKER;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_sound", kind: "bool", subtype: "", array_len: -1, label: "Sounds", description: "Show Sound data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_SO", sdna_flag_value: Some(4194304), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_SOUND;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_texture", kind: "bool", subtype: "", array_len: -1, label: "Textures", description: "Show Texture data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_TE", sdna_flag_value: Some(8388608), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_TEXTURE_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_text", kind: "bool", subtype: "", array_len: -1, label: "Texts", description: "Show Text data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_TXT", sdna_flag_value: Some(16777216), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_TEXT;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_font", kind: "bool", subtype: "", array_len: -1, label: "Fonts", description: "Show Font data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_VF", sdna_flag_value: Some(33554432), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_FONT_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_volume", kind: "bool", subtype: "", array_len: -1, label: "Volumes", description: "Show/hide Volume data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_VO", sdna_flag_value: Some(17179869184), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_VOLUME_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_world", kind: "bool", subtype: "", array_len: -1, label: "Worlds", description: "Show World data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_WO", sdna_flag_value: Some(67108864), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_WORLD_DATA;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "filter_work_space", kind: "bool", subtype: "", array_len: -1, label: "Workspaces", description: "Show workspace data-blocks", sdna: "type->id_types_prefilter", sdna_flag: "FILTER_ID_WS", sdna_flag_value: Some(536870912), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "icon=item->icon;icon=ICON_WORKSPACE;expanded:rna_enum_id_type_filter_items" },
    PropertyDef { struct_name: "AssetShelf", identifier: "show_names", kind: "bool", subtype: "", array_len: -1, label: "Show Names", description: "Show the asset name together with the preview. Otherwise only the preview will be visible.", sdna: "settings.display_flag", sdna_flag: "ASSETSHELF_SHOW_NAMES", sdna_flag_value: Some(1), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "NC_SPACE | ND_REGIONS_ASSET_SHELF", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "preview_size", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "Preview Size", description: "Size of the asset preview thumbnails in pixels", sdna: "settings.preview_size", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((24.0, 256.0)), range_expr: "24, 256", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "NC_SPACE | ND_REGIONS_ASSET_SHELF", funcs: "", maxlength: None, flags: "default_func=rna_AssetShelf_preview_size_default" },
    PropertyDef { struct_name: "AssetShelf", identifier: "search_filter", kind: "string", subtype: "", array_len: -1, label: "Display Filter", description: "Filter assets by name", sdna: "settings.search_string", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "NC_SPACE | ND_REGIONS_ASSET_SHELF", funcs: "", maxlength: None, flags: "textedit_update" },
    PropertyDef { struct_name: "FileHandler", identifier: "bl_idname", kind: "string", subtype: "", array_len: -1, label: "ID Name", description: "If this is set, the file handler gets a custom ID, otherwise it takes the name of the class used to define the file handler (for example, if the class name is \"OBJECT_FH_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_FH_hello\")", sdna: "type->idname", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler", identifier: "bl_import_operator", kind: "string", subtype: "", array_len: -1, label: "Operator", description: "Operator that can handle import for files with the extensions given in bl_file_extensions", sdna: "type->import_operator", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler", identifier: "bl_export_operator", kind: "string", subtype: "", array_len: -1, label: "Operator", description: "Operator that can handle export for files with the extensions given in bl_file_extensions", sdna: "type->export_operator", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler", identifier: "bl_label", kind: "string", subtype: "", array_len: -1, label: "Label", description: "The file handler label", sdna: "type->label", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler", identifier: "bl_file_extensions", kind: "string", subtype: "", array_len: -1, label: "File Extensions", description: "Formatted string of file extensions supported by the file handler, each extension should start with a \".\" and be separated by \";\".\nFor Example: ``\".blend;.ble\"``", sdna: "type->file_extensions_str", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "required", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler", identifier: "bl_collection_import_enabled", kind: "bool", subtype: "", array_len: -1, label: "Collection Import Enabled", description: "Can the file handler be used for collection import", sdna: "type->collection_import_enabled", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "optional", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "LayoutPanelState", identifier: "is_open", kind: "bool", subtype: "", array_len: -1, label: "Is Open", description: "", sdna: "flag", sdna_flag: "LAYOUT_PANEL_STATE_FLAG_OPEN", sdna_flag_value: Some(1), struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "TextboxState", identifier: "visible_lines", kind: "int", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "TextboxState", identifier: "scroll", kind: "int", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: Some(false), animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf", identifier: "asset_library_reference", kind: "enum", subtype: "", array_len: -1, label: "Asset Library", description: "Choose the asset library to display assets from", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "rna_enum_asset_library_type_items", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "NC_SPACE | ND_REGIONS_ASSET_SHELF", funcs: "rna_AssetShelf_asset_library_get,rna_AssetShelf_asset_library_set,rna_asset_library_ui_reference_itemf", maxlength: None, flags: "" },
];
// ---- Function definitions ----
pub const FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Panel", identifier: "poll", callback: "", description: "If this method returns a non-null output, then the panel can be drawn", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "Panel", identifier: "draw", callback: "", description: "Draw UI elements into the panel UI layout", registerable: "required", flags: "" },
    FunctionDef { struct_name: "Panel", identifier: "draw_header", callback: "", description: "Draw UI elements into the panel's header UI layout", registerable: "optional", flags: "" },
    FunctionDef { struct_name: "Panel", identifier: "draw_header_preset", callback: "", description: "Draw UI elements for presets in the panel's header", registerable: "optional", flags: "" },
    FunctionDef { struct_name: "UIList", identifier: "draw_item", callback: "", description: "Draw an item in the list (NOTE: when you define your own draw_item function, you may want to check given 'item' is of the right type...)", registerable: "optional", flags: "" },
    FunctionDef { struct_name: "UIList", identifier: "draw_filter", callback: "", description: "Draw filtering options", registerable: "optional", flags: "" },
    FunctionDef { struct_name: "UIList", identifier: "filter_items", callback: "", description: "Filter and/or re-order items of the collection (output filter results in filter_flags, and reorder results in filter_neworder arrays)", registerable: "optional", flags: "" },
    FunctionDef { struct_name: "Header", identifier: "draw", callback: "", description: "Draw UI elements into the header UI layout", registerable: "required", flags: "" },
    FunctionDef { struct_name: "Menu", identifier: "poll", callback: "", description: "If this method returns a non-null output, then the menu can be drawn", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "Menu", identifier: "draw", callback: "", description: "Draw UI elements into the menu UI layout", registerable: "required", flags: "" },
    FunctionDef { struct_name: "AssetShelf", identifier: "poll", callback: "", description: "If this method returns a non-null output, the asset shelf will be visible", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "AssetShelf", identifier: "asset_poll", callback: "", description: "Determine if an asset should be visible in the asset shelf. If this method returns a non-null output, the asset will be visible.", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "AssetShelf", identifier: "get_active_asset", callback: "", description: "Return a reference to the asset that should be highlighted as active in the asset shelf", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "AssetShelf", identifier: "draw_context_menu", callback: "", description: "Draw UI elements into the context menu UI layout displayed on right click", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "FileHandler", identifier: "poll_drop", callback: "", description: "If this method returns True, can be used to handle the drop of a drag-and-drop action", registerable: "optional", flags: "no_self" },
    FunctionDef { struct_name: "FileHandler", identifier: "label_with_extensions", callback: "rna_FileHandler_label_with_extensions", description: "Return the label of the file handler with the given ID, with its file extensions", registerable: "", flags: "no_self" },
    FunctionDef { struct_name: "UILayout", identifier: "(layout API)", callback: "RNA_api_ui_layout", description: "Layout API functions defined in rna_ui_api.cc", registerable: "", flags: "external" },
];
// ---- Function parameters ----
pub const PARAM_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "Panel.poll", identifier: "visible", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "Panel.poll", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel.draw", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel.draw_header", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Panel.draw_header_preset", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "layout", kind: "pointer", subtype: "", array_len: -1, label: "", description: "Layout to draw the item", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "UILayout", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "data", kind: "pointer", subtype: "", array_len: -1, label: "", description: "Data from which to take Collection property", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AnyType", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "rna_pointer" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "item", kind: "pointer", subtype: "", array_len: -1, label: "", description: "Item of the collection property", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AnyType", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "rna_pointer" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "icon", kind: "int", subtype: "", array_len: -1, label: "", description: "Icon of the item in the collection", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 2147483647.0)), range_expr: "0, INT_MAX", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "active_data", kind: "pointer", subtype: "", array_len: -1, label: "", description: "Data from which to take property for the active element, None for lists that store the active item in the region", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AnyType", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "rna_pointer" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "active_property", kind: "string", subtype: "", array_len: -1, label: "", description: "Identifier of property in active_data, for the active element, empty when active_data is None", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "pyfunc_register_optional" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "index", kind: "int", subtype: "", array_len: -1, label: "", description: "Index of the item in the collection", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: Some((0.0, 2147483647.0)), range_expr: "0, INT_MAX", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_item", identifier: "flt_flag", kind: "int", subtype: "PROP_UNSIGNED", array_len: -1, label: "", description: "The filter-flag result for this item", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_filter", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.draw_filter", identifier: "layout", kind: "pointer", subtype: "", array_len: -1, label: "", description: "Layout to draw the item", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "UILayout", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: true, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.filter_items", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.filter_items", identifier: "data", kind: "pointer", subtype: "", array_len: -1, label: "", description: "Data from which to take Collection property", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AnyType", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "rna_pointer" },
    PropertyDef { struct_name: "UIList.filter_items", identifier: "property", kind: "string", subtype: "", array_len: -1, label: "", description: "Identifier of property in data, for the collection", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "UIList.filter_items", identifier: "filter_flags", kind: "int_array", subtype: "PROP_UNSIGNED", array_len: 1, label: "", description: "An array of filter flags, one for each item in the collection (NOTE: The upper 16 bits, including FILTER_ITEM, are reserved, only use the lower 16 bits for custom usages)", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "dynamic;function_output" },
    PropertyDef { struct_name: "UIList.filter_items", identifier: "filter_neworder", kind: "int_array", subtype: "PROP_UNSIGNED", array_len: 1, label: "", description: "An array of indices, one for each item in the collection, mapping the org index to the new one", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "dynamic;function_output" },
    PropertyDef { struct_name: "Header.draw", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu.poll", identifier: "visible", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "Menu.poll", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "Menu.draw", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf.poll", identifier: "visible", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "AssetShelf.poll", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf.asset_poll", identifier: "visible", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "AssetShelf.asset_poll", identifier: "asset", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The asset to test for visibility", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AssetRepresentation", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf.get_active_asset", identifier: "asset_reference", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The weak reference to the asset to be highlighted as active, or None", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AssetWeakReference", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "AssetShelf.draw_context_menu", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf.draw_context_menu", identifier: "asset", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The active asset", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "AssetRepresentation", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "AssetShelf.draw_context_menu", identifier: "layout", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The layout to draw into", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "UILayout", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler.poll_drop", identifier: "is_usable", kind: "bool", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "function_return" },
    PropertyDef { struct_name: "FileHandler.poll_drop", identifier: "context", kind: "pointer", subtype: "", array_len: -1, label: "", description: "The context", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "Context", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: None, flags: "" },
    PropertyDef { struct_name: "FileHandler.label_with_extensions", identifier: "idname", kind: "string", subtype: "", array_len: -1, label: "", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: true, registerable: "", update: "", funcs: "", maxlength: Some(0), flags: "maxlength=sizeof(bke::FileHandlerType::idname)" },
    PropertyDef { struct_name: "FileHandler.label_with_extensions", identifier: "result", kind: "string", subtype: "", array_len: -1, label: "result", description: "", sdna: "", sdna_flag: "", sdna_flag_value: None, struct_type: "", items: "", range: None, range_expr: "", soft_range: None, step: None, precision: None, default_expr: "", editable: None, animatable: None, never_null: false, required: false, registerable: "", update: "", funcs: "", maxlength: None, flags: "buffer=FH_MAX_FILE_EXTENSIONS_STR + OP_MAX_TYPENAME + 3;function_output" },
];

// ---- Runtime behaviour (local stand-in model) ----

pub const UILST_FLT_ITEM: i64 = 1 << 30;
pub const UILST_FLT_ITEM_NEVER_SHOW: i64 = 1 << 16;
pub const PNL_PIN: i64 = 1 << 5;
pub const PNL_POPOVER: i64 = 1 << 6;
pub const PNL_CATEGORY_FALLBACK: &str = "Misc";
pub const ASSET_SHELF_PREVIEW_SIZE_DEFAULT: i64 = 48;
/// `Layout::PROPERTY_SPLIT_FACTOR`.
pub const PROPERTY_SPLIT_FACTOR: f32 = 0.4;
/// Type `idname` buffers are `char[64]`; longer identifiers are rejected.
pub const TYPE_IDNAME_MAX: usize = 64;

/// Stand-in for `ui::Layout` state behind the UILayout accessors.
#[derive(Clone, Debug, PartialEq)]
pub struct UiLayout {
    pub active: bool,
    pub active_default: bool,
    pub activate_init: bool,
    pub alert: bool,
    pub enabled: bool,
    /// `wm::OpCallContext` value (see operator-context enum table).
    pub operator_context: i64,
    /// `ui::LayoutAlign` value.
    pub alignment: i64,
    /// `ui::LayoutDirection` value; read-only through RNA.
    pub direction: i64,
    pub scale_x: f32,
    pub scale_y: f32,
    pub ui_units_x: f32,
    pub ui_units_y: f32,
    /// `ui::EmbossType` value.
    pub emboss: i64,
    pub use_property_split: bool,
    pub use_property_decorate: bool,
}

impl Default for UiLayout {
    fn default() -> Self {
        Self {
            active: true,
            active_default: false,
            activate_init: false,
            alert: false,
            enabled: true,
            operator_context: 0,
            alignment: 0,
            direction: 1,
            scale_x: 1.0,
            scale_y: 1.0,
            ui_units_x: 0.0,
            ui_units_y: 0.0,
            emboss: 0,
            use_property_split: false,
            use_property_decorate: true,
        }
    }
}

impl UiLayout {
    pub fn property_split_factor(&self) -> f32 {
        PROPERTY_SPLIT_FACTOR
    }
}

/// One registered UI type (panel/menu/header/uilist/asset shelf/file
/// handler) in the local registry model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiType {
    /// Base RNA struct: Panel, Menu, Header, UIList, AssetShelf, FileHandler.
    pub base: String,
    pub bl_idname: String,
    pub bl_label: String,
    pub bl_description: String,
    pub bl_category: String,
    pub bl_parent_id: String,
    pub bl_order: i64,
    pub flag: i64,
    pub space_type: i64,
    pub region_type: i64,
    /// Which optional Python callbacks the class defined, in the order the
    /// register function probes them (poll, draw, draw_header, ...).
    pub have_function: Vec<bool>,
    pub builtin: bool,
    pub owner_id: String,
}

impl UiType {
    /// Refine step shared by all six registerable types.
    pub fn refine(&self) -> &str {
        if self.bl_idname.is_empty() {
            &self.base
        } else {
            &self.bl_idname
        }
    }
    /// `bl_description` may only be set while still empty (built-in types
    /// already carry one); the value is truncated to the dynamic limit.
    pub fn set_bl_description(&mut self, value: &str) -> Result<(), String> {
        if !self.bl_description.is_empty() {
            return Err("setting bl_description on a non-builtin type".into());
        }
        self.bl_description = value.chars().take(1024).collect();
        Ok(())
    }
}

/// Required `bl_idname` infix per registerable base type.
pub fn idname_infix(base: &str) -> Option<&'static str> {
    match base {
        "Panel" => Some("_PT_"),
        "UIList" => Some("_UL_"),
        "Header" => Some("_HT_"),
        "Menu" => Some("_MT_"),
        "AssetShelf" => Some("_AST_"),
        "FileHandler" => Some("_FH_"),
        _ => None,
    }
}

/// Registry implementing the shared register/unregister logic: validation,
/// idname length and infix checks, duplicate replacement (built-ins cannot
/// be replaced), panel parent lookup, category fallback, and panel
/// insertion ordered by `bl_order` with header-less panels last.
#[derive(Clone, Debug, Default)]
pub struct UiRegistry {
    pub types: Vec<UiType>,
    pub reports: Vec<String>,
    pub notifiers: Vec<&'static str>,
    /// (space_type, region_type) pairs that exist, for region lookup.
    pub regions: Vec<(i64, i64)>,
    /// Space types whose regions use categories.
    pub category_spaces: Vec<i64>,
}

impl UiRegistry {
    pub fn find(&self, base: &str, bl_idname: &str) -> Option<&UiType> {
        self.types.iter().find(|t| t.base == base && t.bl_idname == bl_idname)
    }
    fn region_exists(&self, space_type: i64, region_type: i64) -> bool {
        self.regions.is_empty() || self.regions.contains(&(space_type, region_type))
    }

    pub fn register(&mut self, identifier: &str, mut dummy: UiType, validate_ok: bool) -> Result<String, String> {
        let kind = dummy.base.to_lowercase();
        if !validate_ok {
            return Err(format!("Registering {kind} class: '{identifier}' failed validation"));
        }
        if identifier.len() >= TYPE_IDNAME_MAX {
            let msg = format!(
                "Registering {kind} class: '{identifier}' is too long, maximum length is {TYPE_IDNAME_MAX}"
            );
            self.reports.push(msg.clone());
            return Err(msg);
        }
        // Panel/Header registration resolves the region first.
        if matches!(dummy.base.as_str(), "Panel" | "Header")
            && !self.region_exists(dummy.space_type, dummy.region_type)
        {
            self.reports.push("Region not found in space type".into());
            return Err("Region not found in space type".into());
        }
        if dummy.base == "Panel" {
            if self.category_spaces.contains(&dummy.space_type) {
                if dummy.bl_category.is_empty() {
                    dummy.bl_category = PNL_CATEGORY_FALLBACK.into();
                }
            }
        }
        // Replace a previous registration with the same bl_idname.
        if let Some(existing) = self.find(&dummy.base, &dummy.bl_idname).cloned() {
            if existing.builtin {
                let msg = format!(
                    "Registering {kind} class: '{identifier}', bl_idname '{}' is built-in",
                    dummy.bl_idname
                );
                self.reports.push(msg.clone());
                return Err(msg);
            }
            self.reports.push(format!(
                "Registering {kind} class: '{identifier}', bl_idname '{}' has been registered before, unregistering previous",
                dummy.bl_idname
            ));
            self.unregister(&dummy.base, &dummy.bl_idname);
        }
        if let Some(infix) = idname_infix(&dummy.base) {
            if !dummy.bl_idname.contains(infix) {
                let msg = format!(
                    "Registering {kind} class: '{identifier}' bl_idname '{}' must contain '{infix}'",
                    dummy.bl_idname
                );
                self.reports.push(msg.clone());
                return Err(msg);
            }
        }
        if dummy.base == "Panel" && !dummy.bl_parent_id.is_empty() {
            if self.find("Panel", &dummy.bl_parent_id).is_none() {
                let msg = format!(
                    "Registering panel class: parent '{}' for '{}' not found",
                    dummy.bl_parent_id, dummy.bl_idname
                );
                self.reports.push(msg.clone());
                return Err(msg);
            }
        }
        let srna = dummy.bl_idname.clone();
        if dummy.base == "Panel" {
            // Insert by order; header-less panels sort after headed ones.
            const NO_HEADER: i64 = 1 << 1;
            let pos = self
                .types
                .iter()
                .rposition(|t| {
                    t.base == "Panel"
                        && !((dummy.flag & NO_HEADER) != 0 && (t.flag & NO_HEADER) == 0)
                        && t.bl_order <= dummy.bl_order
                })
                .map(|i| i + 1)
                .unwrap_or(0);
            self.types.insert(pos, dummy);
        } else {
            self.types.push(dummy);
        }
        self.notifiers.push("NC_WINDOW");
        Ok(srna)
    }

    pub fn unregister(&mut self, base: &str, bl_idname: &str) -> bool {
        let Some(pos) = self.types.iter().position(|t| t.base == base && t.bl_idname == bl_idname)
        else {
            return false;
        };
        if matches!(base, "Panel" | "Header") {
            let t = &self.types[pos];
            if !self.region_exists(t.space_type, t.region_type) {
                return false;
            }
        }
        self.types.remove(pos);
        // Children of an unregistered panel lose their parent link.
        for t in &mut self.types {
            if t.bl_parent_id == bl_idname {
                t.bl_parent_id.clear();
            }
        }
        self.notifiers.push("NC_WINDOW");
        true
    }

    /// Panel instances whose type was unregistered have it cleared,
    /// recursively through child panels.
    pub fn clear_panel_type_recursive(panel: &mut PanelInstance, type_idname: &str) {
        if panel.type_idname.as_deref() == Some(type_idname) {
            panel.type_idname = None;
        }
        for child in &mut panel.children {
            Self::clear_panel_type_recursive(child, type_idname);
        }
    }
}

/// Stand-in panel instance for the recursive type-clearing behaviour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelInstance {
    pub type_idname: Option<String>,
    pub children: Vec<PanelInstance>,
}

/// Result of the UIList `filter_items` transform.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterResult {
    pub filter_flags: Option<Vec<i64>>,
    pub items_shown: usize,
    /// New order restricted to shown items, renumbered to `0..items_shown`.
    pub filter_neworder: Option<Vec<i64>>,
}

/// Port of the post-processing in `uilist_filter_items`: validate returned
/// array lengths (wrong length discards that array), count shown items
/// (flagged with `UILST_FLT_ITEM` and not `UILST_FLT_ITEM_NEVER_SHOW`),
/// and compact/renumber the reorder array to shown items only.
pub fn uilist_filter_items(
    len: usize,
    filter_flags: Option<Vec<i64>>,
    filter_neworder: Option<Vec<i64>>,
    invert: bool,
) -> FilterResult {
    let flags = filter_flags.filter(|f| f.len() == len || f.is_empty());
    let mut neworder = filter_neworder.filter(|f| f.len() == len || f.is_empty());
    let visible = |flags: &[i64], i: usize| -> bool {
        let f = flags[i];
        let shown = (f & UILST_FLT_ITEM) != 0 && (f & UILST_FLT_ITEM_NEVER_SHOW) == 0;
        shown != invert
    };
    match flags {
        Some(flags) => {
            if let Some(order) = neworder.take() {
                let mut shown_order: Vec<i64> = Vec::new();
                for i in 0..len {
                    if visible(&flags, i) {
                        shown_order.push(order[i]);
                    }
                }
                let items_shown = shown_order.len();
                let mut renumbered = vec![0i64; items_shown];
                let mut prev = -1i64;
                for shown_idx in 0..items_shown {
                    let mut best: Option<usize> = None;
                    let mut best_val = len as i64;
                    for (i, &ni) in shown_order.iter().enumerate() {
                        if ni > prev && ni < best_val {
                            best = Some(i);
                            best_val = ni;
                        }
                    }
                    if let Some(t_idx) = best {
                        prev = best_val;
                        renumbered[t_idx] = shown_idx as i64;
                    }
                }
                FilterResult { filter_flags: Some(flags), items_shown, filter_neworder: Some(renumbered) }
            } else {
                let items_shown = (0..len).filter(|&i| visible(&flags, i)).count();
                FilterResult { filter_flags: Some(flags), items_shown, filter_neworder: None }
            }
        }
        None => FilterResult {
            filter_flags: None,
            items_shown: len,
            filter_neworder: neworder.filter(|o| o.len() == len),
        },
    }
}

/// Asset shelf preview-size default: the type's own default when set.
pub fn asset_shelf_preview_size_default(type_default: i64) -> i64 {
    if type_default != 0 {
        type_default
    } else {
        ASSET_SHELF_PREVIEW_SIZE_DEFAULT
    }
}

/// `label_with_extensions`: "Label (.ext1, .ext2)" style string built from
/// a file handler's label and `;`-separated extensions; empty when the
/// handler id is unknown.
pub fn file_handler_label_with_extensions(
    handlers: &[(&str, &str, &str)],
    idname: &str,
) -> String {
    match handlers.iter().find(|(id, _, _)| *id == idname) {
        Some((_, label, extensions)) => {
            let exts: Vec<&str> = extensions.split(';').filter(|e| !e.is_empty()).collect();
            if exts.is_empty() {
                return label.to_string();
            }
            // Collapse consecutive extensions sharing a >=3-letter prefix
            // (each at most one char longer than the prefix) to "prefix*".
            fn common_prefix(group: &[&str]) -> String {
                let mut prefix = group[0].to_string();
                for ext in &group[1..] {
                    let n = prefix.bytes().zip(ext.bytes()).take_while(|(a, b)| a == b).count();
                    prefix.truncate(n);
                }
                prefix
            }
            fn collapsible(group: &[&str]) -> bool {
                let prefix = common_prefix(group);
                let letters = prefix.len() - usize::from(prefix.starts_with('.'));
                letters >= 3 && group.iter().all(|e| e.len() <= prefix.len() + 1)
            }
            let mut parts: Vec<String> = Vec::new();
            let mut start = 0;
            while start < exts.len() {
                let mut size = 1;
                while start + size < exts.len() && collapsible(&exts[start..=start + size]) {
                    size += 1;
                }
                let group = &exts[start..start + size];
                if group.len() > 1 {
                    parts.push(format!("{}*", common_prefix(group)));
                } else {
                    parts.push(group[0].to_string());
                }
                start += size;
            }
            format!("{label} ({})", parts.join("/"))
        }
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(id: &str, order: i64) -> UiType {
        UiType { base: "Panel".into(), bl_idname: id.into(), bl_order: order, ..Default::default() }
    }

    #[test]
    fn structs_and_enums_defined() {
        for name in ["UILayout", "Panel", "UIList", "Header", "Menu", "AssetShelf", "FileHandler"] {
            assert!(find_struct(name).is_some(), "{name}");
        }
        assert_eq!(enum_value("rna_enum_operator_context_items", "INVOKE_REGION_WIN"), Some(1));
        assert_eq!(enum_value("rna_enum_operator_context_items", "EXEC_SCREEN"), Some(11));
        assert_eq!(enum_value("alignment_items", "CENTER"), Some(2));
        assert_eq!(enum_value("panel_flag_items", "DEFAULT_CLOSED"), Some(1));
        assert_eq!(enum_value("rna_enum_uilist_layout_type_items", "COMPACT"), Some(1));
        // AssetShelf ID-filter booleans are expanded from the filter table.
        let f = find_property("AssetShelf", "filter_mesh").expect("filter_mesh");
        assert_eq!(f.sdna, "type->id_types_prefilter");
        assert_eq!(f.registerable, "optional");
        let pin = find_property("Panel", "use_pin").unwrap();
        assert_eq!(pin.sdna_flag_value, Some(PNL_PIN));
    }

    #[test]
    fn layout_defaults_and_readonly_direction() {
        let layout = UiLayout::default();
        assert!(layout.active && layout.enabled);
        assert_eq!(layout.property_split_factor(), 0.4);
        let dir = find_property("UILayout", "direction").unwrap();
        assert_eq!(dir.editable, Some(false));
        let mut inst = Instance::new("UILayout");
        assert!(inst.set("direction", Value::Enum(0)).is_err());
        inst.set("alignment", Value::Enum(2)).unwrap();
        assert!(inst.set("alignment", Value::Enum(99)).is_err());
    }

    #[test]
    fn panel_register_order_category_parent() {
        let mut reg = UiRegistry { category_spaces: vec![4], ..Default::default() };
        let mut p = panel("OBJECT_PT_b", 2);
        p.space_type = 4;
        reg.register("B", p, true).unwrap();
        assert_eq!(reg.find("Panel", "OBJECT_PT_b").unwrap().bl_category, "Misc");
        let mut p = panel("OBJECT_PT_a", 1);
        p.space_type = 4;
        reg.register("A", p, true).unwrap();
        let ids: Vec<_> = reg.types.iter().map(|t| t.bl_idname.as_str()).collect();
        assert_eq!(ids, ["OBJECT_PT_a", "OBJECT_PT_b"]);
        // Missing parent and bad infix are rejected.
        let mut child = panel("OBJECT_PT_child", 3);
        child.bl_parent_id = "OBJECT_PT_missing".into();
        assert!(reg.register("C", child, true).is_err());
        assert!(reg.register("D", panel("OBJECT_XX_bad", 3), true).is_err());
        // Re-register replaces; unregister clears child parent links.
        let mut child = panel("OBJECT_PT_child", 3);
        child.bl_parent_id = "OBJECT_PT_a".into();
        reg.register("C", child, true).unwrap();
        assert!(reg.unregister("Panel", "OBJECT_PT_a"));
        assert_eq!(reg.find("Panel", "OBJECT_PT_child").unwrap().bl_parent_id, "");
    }

    #[test]
    fn builtin_cannot_be_replaced() {
        let mut reg = UiRegistry::default();
        let mut m = UiType { base: "Menu".into(), bl_idname: "OBJECT_MT_x".into(), builtin: true, ..Default::default() };
        reg.types.push(m.clone());
        m.builtin = false;
        assert!(reg.register("X", m, true).is_err());
    }

    #[test]
    fn filter_items_transform() {
        // Items 0,2 shown; reorder values renumbered among shown only.
        let flags = vec![UILST_FLT_ITEM, 0, UILST_FLT_ITEM, UILST_FLT_ITEM_NEVER_SHOW];
        let order = vec![2, 0, 1, 3];
        let r = uilist_filter_items(4, Some(flags), Some(order), false);
        assert_eq!(r.items_shown, 2);
        assert_eq!(r.filter_neworder, Some(vec![1, 0]));
        // Wrong-length arrays are discarded.
        let r = uilist_filter_items(3, Some(vec![1]), None, false);
        assert_eq!(r.items_shown, 3);
        assert!(r.filter_flags.is_none());
    }

    #[test]
    fn description_set_once_and_preview_default() {
        let mut t = panel("OBJECT_PT_x", 0);
        t.set_bl_description("hello").unwrap();
        assert!(t.set_bl_description("again").is_err());
        assert_eq!(asset_shelf_preview_size_default(0), 48);
        assert_eq!(asset_shelf_preview_size_default(96), 96);
        assert_eq!(
            file_handler_label_with_extensions(&[("FH_blend", "Blend", ".blend;.ble")], "FH_blend"),
            "Blend (.blend/.ble)"
        );
        assert_eq!(file_handler_label_with_extensions(&[], "FH_x"), "");
    }
}


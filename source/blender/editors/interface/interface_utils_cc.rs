//! Interface utilities: automatic RNA buttons, collection search,
//! report icons, float precision, online-manual ids, ensuring a
//! button is in view, and the modal button store (`ButStore`).
//!
//! RNA properties and buttons are stand-ins; button creation and
//! search-callback invocation are recorded as plans/actions, while
//! the selection, filtering, sorting and geometry logic is
//! implemented in full.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_utils.cc";
pub const ORIGINAL_LINES: u32 = 1048;
pub const STATUS: &str =
    "written-partial: live RNA property access, button/block creation, search callback invocation";

use std::cmp::Ordering;

/* ------------------------------------------------------------------ */
/* Automatic buttons from RNA properties                               */

/// RNA property types (`PropertyType` subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyType {
    Boolean,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
}

/// RNA property subtypes relevant to button choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertySubtype {
    None,
    Color,
    ColorGamma,
    Percentage,
    Factor,
    Password,
}

/// Property flag bits.
pub mod prop_flag {
    pub const HIDDEN: u32 = 1 << 0;
    pub const TEXTEDIT_UPDATE: u32 = 1 << 1;
    pub const ID_SELF_CHECK: u32 = 1 << 2;
}

/// String-search flag bits (`eStringPropertySearchFlag`).
pub mod string_search_flag {
    pub const SUPPORTED: u32 = 1 << 0;
    pub const SUGGESTION: u32 = 1 << 1;
    pub const SORT: u32 = 1 << 2;
}

/// Button types the automatic-button logic can create.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoButtonType {
    Checkbox,
    IconToggle,
    Num,
    NumSlider,
    Color,
    Menu,
    SearchMenu,
    Text,
    Label,
}

/// Button flag bits set by automatic creation.
pub mod auto_but_flag {
    pub const TEXTEDIT_UPDATE: u32 = 1 << 0;
    pub const VALUE_CLEAR: u32 = 1 << 1;
    pub const DISABLED: u32 = 1 << 2;
}

/// RNA property stand-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RnaProperty {
    pub identifier: String,
    pub ui_name: String,
    pub prop_type: PropertyType,
    pub subtype: PropertySubtype,
    pub flag: u32,
    /// Array length; 0 when not an array.
    pub array_length: usize,
    pub string_search_flag: u32,
    /// Icon of the pointed-to struct (pointer properties).
    pub pointer_icon: i32,
    /// Collection length (collection properties).
    pub collection_length: usize,
}

impl RnaProperty {
    pub fn new(identifier: &str, prop_type: PropertyType) -> Self {
        Self {
            identifier: identifier.to_string(),
            ui_name: identifier.to_string(),
            prop_type,
            subtype: PropertySubtype::None,
            flag: 0,
            array_length: 0,
            string_search_flag: 0,
            pointer_icon: 0,
            collection_length: 0,
        }
    }

    pub fn is_array(&self) -> bool {
        self.array_length > 0
    }
}

/// How the button is labeled: icon only, icon+text, or text only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonLabelKind {
    IconOnly,
    IconText,
    TextOnly,
}

/// Plan for one automatically created button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoButtonPlan {
    pub button_type: AutoButtonType,
    pub label_kind: ButtonLabelKind,
    pub name: Option<String>,
    pub icon: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// Property index the button binds (-1 for whole array/scalar).
    pub index: i32,
    pub flag: u32,
    /// Configure a search button (pointer/string-search properties).
    pub configure_search: bool,
    pub search_is_suggestion: bool,
}

/// Icon id for a plain dot; pointer buttons drop it to no icon.
pub const ICON_DOT: i32 = 1;
pub const ICON_NONE: i32 = 0;

fn label_kind(icon: i32, name: Option<&str>) -> ButtonLabelKind {
    if icon != ICON_NONE && name == Some("") {
        ButtonLabelKind::IconOnly
    } else if icon != ICON_NONE {
        ButtonLabelKind::IconText
    } else {
        ButtonLabelKind::TextOnly
    }
}

/// `uiDefAutoButR`: choose the button type for an RNA property.
///
/// - Boolean: checkbox, or icon toggle when an icon is given; a whole
///   boolean array gets no button.
/// - Int/float: number (or slider for percentage/factor); a whole
///   array only for color subtypes, as a color button.
/// - Enum: menu (or search menu via override).
/// - String: text, or search menu when string search is supported.
/// - Pointer: search menu with the struct icon (dot icon dropped).
/// - Collection: a disabled "N items" label.
#[allow(clippy::too_many_arguments)]
pub fn auto_button_plan(
    prop: &RnaProperty,
    index: i32,
    name: Option<&str>,
    icon: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    button_type_override: Option<AutoButtonType>,
) -> Option<AutoButtonPlan> {
    let mut plan = AutoButtonPlan {
        button_type: AutoButtonType::Label,
        label_kind: label_kind(icon, name),
        name: name.map(|name| name.to_string()),
        icon,
        x,
        y,
        width,
        height,
        index,
        flag: 0,
        configure_search: false,
        search_is_suggestion: false,
    };
    match prop.prop_type {
        PropertyType::Boolean => {
            if prop.is_array() && index == -1 {
                return None;
            }
            plan.button_type = if icon != ICON_NONE {
                AutoButtonType::IconToggle
            } else {
                AutoButtonType::Checkbox
            };
        }
        PropertyType::Int | PropertyType::Float => {
            if prop.is_array() && index == -1 {
                if matches!(
                    prop.subtype,
                    PropertySubtype::Color | PropertySubtype::ColorGamma
                ) {
                    plan.button_type = AutoButtonType::Color;
                } else {
                    return None;
                }
            } else if matches!(
                prop.subtype,
                PropertySubtype::Percentage | PropertySubtype::Factor
            ) {
                plan.button_type = AutoButtonType::NumSlider;
            } else {
                plan.button_type = button_type_override.unwrap_or(AutoButtonType::Num);
                debug_assert!(matches!(
                    plan.button_type,
                    AutoButtonType::Num | AutoButtonType::NumSlider
                ));
            }
            if prop.flag & prop_flag::TEXTEDIT_UPDATE != 0 {
                plan.flag |= auto_but_flag::TEXTEDIT_UPDATE;
            }
        }
        PropertyType::Enum => {
            plan.button_type = button_type_override.unwrap_or(AutoButtonType::Menu);
            debug_assert!(matches!(
                plan.button_type,
                AutoButtonType::Menu | AutoButtonType::SearchMenu
            ));
            // Icon+text enum buttons show no text upstream.
            if plan.label_kind == ButtonLabelKind::IconText {
                plan.name = None;
            }
        }
        PropertyType::String => {
            let search_flag = prop.string_search_flag;
            plan.button_type = if search_flag != 0 {
                AutoButtonType::SearchMenu
            } else {
                button_type_override.unwrap_or(AutoButtonType::Text)
            };
            debug_assert!(matches!(
                plan.button_type,
                AutoButtonType::SearchMenu | AutoButtonType::Text
            ));
            if search_flag != 0 {
                plan.configure_search = true;
                plan.search_is_suggestion =
                    search_flag & string_search_flag::SUGGESTION != 0;
            }
            if prop.flag & prop_flag::TEXTEDIT_UPDATE != 0 {
                plan.flag |= auto_but_flag::TEXTEDIT_UPDATE | auto_but_flag::VALUE_CLEAR;
            }
        }
        PropertyType::Pointer => {
            if plan.icon == ICON_NONE {
                plan.icon = prop.pointer_icon;
            }
            if plan.icon == ICON_DOT {
                plan.icon = ICON_NONE;
            }
            plan.button_type = AutoButtonType::SearchMenu;
            plan.label_kind = label_kind(plan.icon, name);
            plan.configure_search = true;
        }
        PropertyType::Collection => {
            plan.button_type = AutoButtonType::Label;
            plan.label_kind = ButtonLabelKind::TextOnly;
            plan.name = Some(format!("{} items", prop.collection_length));
            plan.flag |= auto_but_flag::DISABLED;
        }
    }
    Some(plan)
}

/// `uiDefAutoButsArrayR`: one button per array element, evenly
/// dividing the total width, inside an align group.
pub fn auto_buttons_array_plan(
    prop: &RnaProperty,
    icon: i32,
    x: i32,
    y: i32,
    total_width: i32,
    height: i32,
) -> Vec<AutoButtonPlan> {
    let len = prop.array_length;
    if len == 0 {
        return Vec::new();
    }
    let item_width = total_width / len as i32;
    (0..len)
        .filter_map(|i| {
            auto_button_plan(
                prop,
                i as i32,
                Some(""),
                icon,
                x + i as i32 * item_width,
                y,
                item_width,
                height,
                None,
            )
        })
        .collect()
}

/// Label alignment for automatic property buttons (`eButLabelAlign`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButLabelAlign {
    None,
    Column,
    SplitColumn,
}

/// Return flags of `uiDefAutoButsRNA` (`AutoPropButsReturn`).
pub mod auto_prop_buts {
    pub const NONE_ADDED: u32 = 1 << 0;
    pub const ANY_FAILED_CHECK: u32 = 1 << 1;
}

/// One row planned by `uiDefAutoButsRNA`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoPropRow {
    pub property: String,
    /// Label shown above/beside the button, if any.
    pub label: Option<String>,
    /// Property-split layout (label column + button column).
    pub use_property_split: bool,
    /// Compact item flag.
    pub compact: bool,
    /// Activate-init (focus) requested for this row.
    pub activate_init: bool,
}

/// `uiDefAutoButsRNA`: plan a button row per visible property.
/// Hidden properties are skipped; a failing check callback skips the
/// property and sets `ANY_FAILED_CHECK`. With column labels, booleans
/// keep their name on the button itself; split columns use property
/// split instead of a separate label.
pub fn auto_buttons_rna_plan(
    properties: &[RnaProperty],
    check_prop: Option<&dyn Fn(&RnaProperty) -> bool>,
    prop_activate_init: Option<&str>,
    label_align: ButLabelAlign,
    compact: bool,
) -> (Vec<AutoPropRow>, u32) {
    let mut return_info = auto_prop_buts::NONE_ADDED;
    let mut rows = Vec::new();
    for prop in properties {
        if prop.flag & prop_flag::HIDDEN != 0 {
            continue;
        }
        if let Some(check) = check_prop {
            if !check(prop) {
                return_info |= auto_prop_buts::ANY_FAILED_CHECK;
                continue;
            }
        }
        let is_boolean = prop.prop_type == PropertyType::Boolean && !prop.is_array();
        let (label, use_property_split) = match label_align {
            ButLabelAlign::Column => {
                if is_boolean {
                    (None, false)
                } else {
                    (Some(prop.ui_name.clone()), false)
                }
            }
            ButLabelAlign::SplitColumn => (Some(prop.ui_name.clone()), true),
            ButLabelAlign::None => (None, false),
        };
        let activate_init = prop_activate_init == Some(prop.identifier.as_str())
            && matches!(
                prop.prop_type,
                PropertyType::String | PropertyType::Int | PropertyType::Float
            );
        rows.push(AutoPropRow {
            property: prop.identifier.clone(),
            label,
            use_property_split,
            compact,
            activate_init,
        });
        return_info &= !auto_prop_buts::NONE_ADDED;
    }
    (rows, return_info)
}

/* ------------------------------------------------------------------ */
/* Collection search                                                   */

/// One candidate item for collection/string search
/// (`CollItemSearch` stand-in).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollItemSearch {
    /// Data identity (None for plain string-search results).
    pub data_id: Option<u64>,
    pub name: String,
    pub index: usize,
    pub icon: i32,
    pub name_prefix_offset: usize,
    pub is_id: bool,
    pub has_sep_char: bool,
    /// Library icon/name prefix for linked IDs, applied when the
    /// item has no ID icon of its own.
    pub library_icon: i32,
    pub library_prefixed_name: Option<String>,
    pub library_prefix_offset: usize,
}

impl CollItemSearch {
    pub fn new(name: &str) -> Self {
        Self {
            data_id: None,
            name: name.to_string(),
            index: 0,
            icon: ICON_NONE,
            name_prefix_offset: 0,
            is_id: false,
            has_sep_char: false,
            library_icon: ICON_NONE,
            library_prefixed_name: None,
            library_prefix_offset: 0,
        }
    }
}

/// A search result item as handed to the search UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResultItem {
    pub name: String,
    pub data_id: Option<u64>,
    pub icon: i32,
    pub has_sep_char: bool,
    pub name_prefix_offset: usize,
}

/// `add_collection_search_item`: when items have no ID icon and the
/// target does not require the exact data name, ID items get their
/// library icon and prefixed name. Returns the result item; upstream
/// stops adding when the search list is full, modeled by `capacity`.
pub fn add_collection_search_item(
    item: &mut CollItemSearch,
    requires_exact_data_name: bool,
    has_id_icon: bool,
) -> SearchResultItem {
    let mut name_prefix_offset = item.name_prefix_offset;
    if !has_id_icon && item.is_id && !requires_exact_data_name {
        item.icon = item.library_icon;
        if let Some(prefixed) = &item.library_prefixed_name {
            item.name = prefixed.clone();
            name_prefix_offset = item.library_prefix_offset;
        }
    }
    SearchResultItem {
        name: item.name.clone(),
        data_id: item.data_id,
        icon: item.icon,
        has_sep_char: item.has_sep_char,
        name_prefix_offset,
    }
}

/// Natural, case-insensitive string comparison
/// (`BLI_strcasecmp_natural`): digit runs compare numerically.
pub fn strcasecmp_natural(a: &str, b: &str) -> Ordering {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let (mut i, mut j) = (0, 0);
    while i < a_chars.len() && j < b_chars.len() {
        let (ca, cb) = (a_chars[i], b_chars[j]);
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let start_a = i;
            while i < a_chars.len() && a_chars[i].is_ascii_digit() {
                i += 1;
            }
            let start_b = j;
            while j < b_chars.len() && b_chars[j].is_ascii_digit() {
                j += 1;
            }
            let num_a: String = a_chars[start_a..i].iter().collect();
            let num_b: String = b_chars[start_b..j].iter().collect();
            let trimmed_a = num_a.trim_start_matches('0');
            let trimmed_b = num_b.trim_start_matches('0');
            let ordering = trimmed_a
                .len()
                .cmp(&trimmed_b.len())
                .then_with(|| trimmed_a.cmp(trimmed_b));
            if ordering != Ordering::Equal {
                return ordering;
            }
            // Equal numbers: fewer leading zeros first, then continue.
            let ordering = num_a.len().cmp(&num_b.len());
            if ordering != Ordering::Equal {
                return ordering;
            }
            continue;
        }
        let ordering = ca
            .to_ascii_lowercase()
            .cmp(&cb.to_ascii_lowercase());
        if ordering != Ordering::Equal {
            return ordering;
        }
        i += 1;
        j += 1;
    }
    (a_chars.len() - i).cmp(&(b_chars.len() - j))
}

/// Sort search candidates by natural name order and re-index them.
pub fn sort_collection_search_items(items: &mut [CollItemSearch]) {
    items.sort_by(|a, b| strcasecmp_natural(&a.name, &b.name));
    for (index, item) in items.iter_mut().enumerate() {
        item.index = index;
    }
}

/// Filter candidates by a search string: case-insensitive substring
/// match, ranked by match position then natural name order. (The
/// full StringSearch scoring lives in its own module upstream; this
/// is the observable filtering contract for the update callback.)
pub fn filter_collection_search_items<'a>(
    items: &'a [CollItemSearch],
    search: &str,
) -> Vec<&'a CollItemSearch> {
    if search.is_empty() {
        return items.iter().collect();
    }
    let needle = search.to_lowercase();
    let mut matched: Vec<(usize, &CollItemSearch)> = items
        .iter()
        .filter_map(|item| {
            item.name
                .to_lowercase()
                .find(&needle)
                .map(|position| (position, item))
        })
        .collect();
    matched.sort_by(|(pos_a, a), (pos_b, b)| {
        pos_a
            .cmp(pos_b)
            .then_with(|| strcasecmp_natural(&a.name, &b.name))
    });
    matched.into_iter().map(|(_, item)| item).collect()
}

/// Inputs describing one collection-search update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionSearchParams {
    /// Target is a pointer property (exact name not required).
    pub is_pointer_target: bool,
    /// First invocation: skip filtering, show everything.
    pub is_first: bool,
    /// Any item carried a real ID icon.
    pub has_id_icon: bool,
    /// Maximum items the search list accepts.
    pub capacity: usize,
}

/// `rna_collection_search_update_fn` result assembly: sort (when the
/// caller collected from a collection or sorting is requested),
/// filter unless first invocation, then add items up to capacity.
pub fn collection_search_results(
    items: &mut Vec<CollItemSearch>,
    search: &str,
    params: &CollectionSearchParams,
    sort_items: bool,
) -> Vec<SearchResultItem> {
    if sort_items {
        sort_collection_search_items(items);
    } else {
        for (index, item) in items.iter_mut().enumerate() {
            item.index = index;
        }
    }
    let requires_exact_data_name = !params.is_pointer_target;
    let mut results = Vec::new();
    if params.is_first {
        for item in items.iter_mut() {
            if results.len() >= params.capacity {
                break;
            }
            results.push(add_collection_search_item(
                item,
                requires_exact_data_name,
                params.has_id_icon,
            ));
        }
    } else {
        // Filter by index so items can still be mutated when adding.
        let matched_indices: Vec<usize> = {
            let matched = filter_collection_search_items(items, search);
            matched.iter().map(|item| item.index).collect()
        };
        for index in matched_indices {
            if results.len() >= params.capacity {
                break;
            }
            if let Some(item) = items.iter_mut().find(|item| item.index == index) {
                results.push(add_collection_search_item(
                    item,
                    requires_exact_data_name,
                    params.has_id_icon,
                ));
            }
        }
    }
    results
}

/* ------------------------------------------------------------------ */
/* Icons from IDs and reports                                          */

/// ID stand-in for icon lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdInfo {
    /// Two-letter ID type code ("OB", "ME", ...).
    pub type_code: String,
    /// Object type when this is an object ("EMPTY", "MESH", ...).
    pub object_type: Option<String>,
    /// Icon of the object's data, for non-empty objects.
    pub data_icon: Option<i32>,
    /// Struct UI icon for this ID type.
    pub struct_icon: i32,
}

pub const ICON_EMPTY_DATA: i32 = 2;

/// `icon_from_id`: empty objects get the empty-data icon, other
/// objects defer to their data, everything else uses its struct icon.
pub fn icon_from_id(id: Option<&IdInfo>) -> i32 {
    let Some(id) = id else {
        return ICON_NONE;
    };
    if id.type_code == "OB" {
        if id.object_type.as_deref() == Some("EMPTY") {
            return ICON_EMPTY_DATA;
        }
        return id.data_icon.unwrap_or(ICON_NONE);
    }
    id.struct_icon
}

/// Report type flag bits (`RPT_*` stand-ins).
pub mod report_type {
    pub const ERROR: u32 = 1 << 0;
    pub const WARNING: u32 = 1 << 1;
    pub const INFO: u32 = 1 << 2;
    pub const DEBUG: u32 = 1 << 3;
    pub const PROPERTY: u32 = 1 << 4;
    pub const OPERATOR: u32 = 1 << 5;
}

/// Icon ids for report types (symbolic stand-ins).
pub mod report_icon {
    pub const STATUS_ERROR_FILLED: i32 = 10;
    pub const STATUS_WARNING_FILLED: i32 = 11;
    pub const STATUS_INFO_FILLED: i32 = 12;
    pub const SYSTEM: i32 = 13;
    pub const OPTIONS: i32 = 14;
    pub const CHECKMARK: i32 = 15;
}

/// Theme color ids for report types (symbolic stand-ins).
pub mod report_color {
    pub const ERROR: i32 = 100;
    pub const WARNING: i32 = 101;
    pub const INFO: i32 = 102;
    pub const INFO_DEBUG: i32 = 103;
    pub const INFO_PROPERTY: i32 = 104;
    pub const INFO_OPERATOR: i32 = 105;
    pub const INFO_ERROR_TEXT: i32 = 106;
    pub const INFO_WARNING_TEXT: i32 = 107;
    pub const INFO_INFO_TEXT: i32 = 108;
    pub const INFO_DEBUG_TEXT: i32 = 109;
    pub const INFO_PROPERTY_TEXT: i32 = 110;
    pub const INFO_OPERATOR_TEXT: i32 = 111;
}

/// `icon_from_report_type`: error > warning > info > debug >
/// property > operator, defaulting to info.
pub fn icon_from_report_type(report: u32) -> i32 {
    use report_type as rt;
    if report & rt::ERROR != 0 {
        report_icon::STATUS_ERROR_FILLED
    } else if report & rt::WARNING != 0 {
        report_icon::STATUS_WARNING_FILLED
    } else if report & rt::INFO != 0 {
        report_icon::STATUS_INFO_FILLED
    } else if report & rt::DEBUG != 0 {
        report_icon::SYSTEM
    } else if report & rt::PROPERTY != 0 {
        report_icon::OPTIONS
    } else if report & rt::OPERATOR != 0 {
        report_icon::CHECKMARK
    } else {
        report_icon::STATUS_INFO_FILLED
    }
}

/// `icon_colorid_from_report_type` (default: warning).
pub fn icon_colorid_from_report_type(report: u32) -> i32 {
    use report_type as rt;
    if report & rt::ERROR != 0 {
        report_color::ERROR
    } else if report & rt::WARNING != 0 {
        report_color::WARNING
    } else if report & rt::INFO != 0 {
        report_color::INFO
    } else if report & rt::DEBUG != 0 {
        report_color::INFO_DEBUG
    } else if report & rt::PROPERTY != 0 {
        report_color::INFO_PROPERTY
    } else if report & rt::OPERATOR != 0 {
        report_color::INFO_OPERATOR
    } else {
        report_color::WARNING
    }
}

/// `UI_text_colorid_from_report_type` (default: warning text).
pub fn text_colorid_from_report_type(report: u32) -> i32 {
    use report_type as rt;
    if report & rt::ERROR != 0 {
        report_color::INFO_ERROR_TEXT
    } else if report & rt::WARNING != 0 {
        report_color::INFO_WARNING_TEXT
    } else if report & rt::INFO != 0 {
        report_color::INFO_INFO_TEXT
    } else if report & rt::DEBUG != 0 {
        report_color::INFO_DEBUG_TEXT
    } else if report & rt::PROPERTY != 0 {
        report_color::INFO_PROPERTY_TEXT
    } else if report & rt::OPERATOR != 0 {
        report_color::INFO_OPERATOR_TEXT
    } else {
        report_color::INFO_WARNING_TEXT
    }
}

/* ------------------------------------------------------------------ */
/* Float precision                                                     */

/// Maximum displayed decimal places (`UI_PRECISION_FLOAT_MAX`).
pub const PRECISION_FLOAT_MAX: i32 = 6;

/// `calc_float_precision`: for small values, extend precision so
/// significant digits are not rounded away (0.00001 must not display
/// as 0.00), showing up to a 3-digit span past the first significant
/// digit. Result clamped to [0, `PRECISION_FLOAT_MAX`].
pub fn calc_float_precision(mut prec: i32, value: f64) -> i32 {
    const POW10_NEG: [f64; 7] = [1e0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6];
    const MAX_POW: f64 = 10_000_000.0;
    debug_assert!(prec <= PRECISION_FLOAT_MAX);
    let value = value.abs();
    let prec_index = prec.clamp(0, PRECISION_FLOAT_MAX) as usize;
    if value < POW10_NEG[prec_index] && value > 1.0 / MAX_POW {
        let mut value_i = (value * MAX_POW).round() as i64;
        if value_i != 0 {
            const PREC_SPAN: i32 = 3;
            let mut prec_min = -1;
            let mut dec_flag = 0i32;
            let mut i = PRECISION_FLOAT_MAX;
            while i != 0 && value_i != 0 {
                if value_i % 10 != 0 {
                    dec_flag |= 1 << i;
                    prec_min = i;
                }
                value_i /= 10;
                i -= 1;
            }
            let mut test_prec = prec_min;
            dec_flag = (dec_flag >> (prec_min + 1)) & ((1 << PREC_SPAN) - 1);
            while dec_flag != 0 {
                test_prec += 1;
                dec_flag >>= 1;
            }
            prec = prec.max(test_prec);
        }
    }
    prec.clamp(0, PRECISION_FLOAT_MAX)
}

/* ------------------------------------------------------------------ */
/* Online manual id                                                    */

/// Button binding summary for manual-id lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualButton {
    pub rna_struct: Option<String>,
    pub rna_property: Option<String>,
    pub operator_idname: Option<String>,
}

/// Convert an operator idname to its Python form
/// (`WM_operator_py_idname`): `UI_OT_copy_data_path_button` becomes
/// `ui.copy_data_path_button`.
pub fn operator_py_idname(idname: &str) -> String {
    match idname.split_once("_OT_") {
        Some((prefix, rest)) => format!("{}.{}", prefix.to_lowercase(), rest),
        None => idname.to_lowercase(),
    }
}

/// `button_online_manual_id`: `Struct.property` for RNA buttons,
/// the Python operator idname for operator buttons.
pub fn button_online_manual_id(but: &ManualButton) -> Option<String> {
    if let (Some(struct_name), Some(property)) = (&but.rna_struct, &but.rna_property) {
        return Some(format!("{struct_name}.{property}"));
    }
    but.operator_idname
        .as_deref()
        .map(operator_py_idname)
}

/// `button_online_manual_id_from_active`.
pub fn button_online_manual_id_from_active(active: Option<&ManualButton>) -> Option<String> {
    active.and_then(button_online_manual_id)
}

/* ------------------------------------------------------------------ */
/* Ensure button in view                                               */

/// Float rectangle (`rctf` stand-in).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl RectF {
    pub fn new(xmin: f32, xmax: f32, ymin: f32, ymax: f32) -> Self {
        Self {
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> f32 {
        self.ymax - self.ymin
    }
    pub fn pad(&mut self, pad_x: f32, pad_y: f32) {
        self.xmin -= pad_x;
        self.xmax += pad_x;
        self.ymin -= pad_y;
        self.ymax += pad_y;
    }
}

/// `view2d_cur_ensure_rect_in_view`: shift the current view rect the
/// minimum amount so `rect` is inside it. Only one edge is corrected
/// per call (bottom, then top, then left, then right), matching
/// upstream; a rect larger than the view snaps to its min edge.
/// Returns whether anything changed.
pub fn view2d_cur_ensure_rect_in_view(cur: &mut RectF, rect: &RectF) -> bool {
    let rect_width = rect.size_x();
    let rect_height = rect.size_y();
    let cur_width = cur.size_x();
    let cur_height = cur.size_y();
    if cur.ymin > rect.ymin || rect_height > cur_height {
        cur.ymin = rect.ymin;
        cur.ymax = cur.ymin + cur_height;
        true
    } else if cur.ymax < rect.ymax {
        cur.ymax = rect.ymax;
        cur.ymin = cur.ymax - cur_height;
        true
    } else if cur.xmin > rect.xmin || rect_width > cur_width {
        cur.xmin = rect.xmin;
        cur.xmax = cur.xmin + cur_width;
        true
    } else if cur.xmax < rect.xmax {
        cur.xmax = rect.xmax;
        cur.xmin = cur.xmax - cur_width;
        true
    } else {
        false
    }
}

/// Recorded effects of `but_ensure_in_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnsureInViewAction {
    ViewChanged,
    TagRedrawNoRebuild,
}

/// `but_ensure_in_view`: pad the button rect (already in view space)
/// by half a unit and ensure it is visible. Uninitialized views are
/// left alone. Returns the new view rect and recorded actions.
pub fn but_ensure_in_view(
    view_initialized: bool,
    cur: RectF,
    button_view_rect: RectF,
    unit_x: f32,
) -> (RectF, Vec<EnsureInViewAction>) {
    if !view_initialized {
        return (cur, Vec::new());
    }
    let mut rect = button_view_rect;
    let margin = unit_x * 0.5;
    rect.pad(margin, margin);
    let mut cur = cur;
    if view2d_cur_ensure_rect_in_view(&mut cur, &rect) {
        (
            cur,
            vec![
                EnsureInViewAction::ViewChanged,
                EnsureInViewAction::TagRedrawNoRebuild,
            ],
        )
    } else {
        (cur, Vec::new())
    }
}

/* ------------------------------------------------------------------ */
/* Button store                                                        */

/// Modal button store (`ButStore`): registered button slots are kept
/// pointing at the current incarnation of a button across redraws,
/// or cleared when the button disappears. Slots and buttons are
/// identified by caller-chosen ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButStore {
    /// Block the store belongs to; `None` once cleared/invalid.
    pub block_id: Option<u64>,
    /// Registered slots: slot id -> current button id.
    pub items: Vec<(u64, Option<u64>)>,
}

impl ButStore {
    /// `butstore_create`.
    pub fn new(block_id: u64) -> Self {
        Self {
            block_id: Some(block_id),
            items: Vec::new(),
        }
    }

    /// `butstore_is_valid`.
    pub fn is_valid(&self) -> bool {
        self.block_id.is_some()
    }

    /// `butstore_register`: register a slot holding `button_id`.
    pub fn register(&mut self, slot_id: u64, button_id: u64) {
        self.items.push((slot_id, Some(button_id)));
    }

    /// `butstore_unregister`: remove a slot. Returns whether it was
    /// found (upstream asserts it must be).
    pub fn unregister(&mut self, slot_id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|(slot, _)| *slot != slot_id);
        self.items.len() != before
    }

    /// Current button of a slot, if registered and still present.
    pub fn slot_button(&self, slot_id: u64) -> Option<u64> {
        self.items
            .iter()
            .find(|(slot, _)| *slot == slot_id)
            .and_then(|(_, button)| *button)
    }
}

/// All button stores of a block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockButStores {
    pub stores: Vec<ButStore>,
}

impl BlockButStores {
    /// `butstore_is_registered`: any slot currently points at the
    /// button.
    pub fn is_registered(&self, button_id: u64) -> bool {
        self.stores
            .iter()
            .any(|store| store.items.iter().any(|(_, button)| *button == Some(button_id)))
    }

    /// `butstore_register_update`: repoint every slot referencing
    /// `button_src` to `button_dst`. Returns whether any matched.
    pub fn register_update(&mut self, button_dst: u64, button_src: u64) -> bool {
        let mut found = false;
        for store in &mut self.stores {
            for (_, button) in &mut store.items {
                if *button == Some(button_src) {
                    *button = Some(button_dst);
                    found = true;
                }
            }
        }
        found
    }

    /// `butstore_clear`: invalidate every store and clear its slots.
    pub fn clear(&mut self) {
        for store in &mut self.stores {
            store.block_id = None;
            for (_, button) in &mut store.items {
                *button = None;
            }
        }
    }

    /// `butstore_update`: move stores from the old block and remap
    /// each slot through `find_new` (old button id -> new button id,
    /// `None` when the button was removed). Stores already belonging
    /// to this block are left alone.
    pub fn update(
        &mut self,
        block_id: u64,
        old_block: Option<BlockButStores>,
        old_block_id: Option<u64>,
        find_new: &dyn Fn(u64) -> Option<u64>,
    ) {
        if let Some(old) = old_block {
            if !old.stores.is_empty() {
                self.stores.extend(old.stores);
            }
        }
        for store in &mut self.stores {
            if store.block_id.is_some() && store.block_id == old_block_id {
                store.block_id = Some(block_id);
                for (_, button) in &mut store.items {
                    if let Some(old_button) = *button {
                        *button = find_new(old_button);
                    }
                }
            }
        }
    }

    /// `butstore_free`: remove the store at `index`. When the passed
    /// block differs from the store's block, upstream frees from the
    /// store's own block (workaround for stores moved between
    /// blocks); here removal is by index either way.
    pub fn free(&mut self, index: usize) -> Option<ButStore> {
        if index < self.stores.len() {
            Some(self.stores.remove(index))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop(prop_type: PropertyType) -> RnaProperty {
        RnaProperty::new("prop", prop_type)
    }

    #[test]
    fn auto_button_type_selection() {
        // Boolean: checkbox, icon toggle with icon, no whole-array.
        let boolean = prop(PropertyType::Boolean);
        let plan = auto_button_plan(&boolean, -1, Some("Flag"), 0, 0, 0, 100, 20, None).unwrap();
        assert_eq!(plan.button_type, AutoButtonType::Checkbox);
        let plan = auto_button_plan(&boolean, -1, Some(""), 5, 0, 0, 20, 20, None).unwrap();
        assert_eq!(plan.button_type, AutoButtonType::IconToggle);
        assert_eq!(plan.label_kind, ButtonLabelKind::IconOnly);
        let mut bool_array = boolean.clone();
        bool_array.array_length = 3;
        assert!(auto_button_plan(&bool_array, -1, Some(""), 0, 0, 0, 60, 20, None).is_none());
        assert!(auto_button_plan(&bool_array, 1, Some(""), 0, 0, 0, 20, 20, None).is_some());

        // Float: slider for factor, color for color array.
        let mut factor = prop(PropertyType::Float);
        factor.subtype = PropertySubtype::Factor;
        factor.flag |= prop_flag::TEXTEDIT_UPDATE;
        let plan = auto_button_plan(&factor, -1, Some("F"), 0, 0, 0, 100, 20, None).unwrap();
        assert_eq!(plan.button_type, AutoButtonType::NumSlider);
        assert!(plan.flag & auto_but_flag::TEXTEDIT_UPDATE != 0);
        let mut color = prop(PropertyType::Float);
        color.subtype = PropertySubtype::Color;
        color.array_length = 4;
        let plan = auto_button_plan(&color, -1, Some("C"), 0, 0, 0, 100, 20, None).unwrap();
        assert_eq!(plan.button_type, AutoButtonType::Color);
        let mut vec3 = prop(PropertyType::Float);
        vec3.array_length = 3;
        assert!(auto_button_plan(&vec3, -1, Some("V"), 0, 0, 0, 100, 20, None).is_none());

        // String search and pointer search.
        let mut string = prop(PropertyType::String);
        string.string_search_flag = string_search_flag::SUPPORTED | string_search_flag::SUGGESTION;
        let plan = auto_button_plan(&string, -1, Some("S"), 0, 0, 0, 100, 20, None).unwrap();
        assert_eq!(plan.button_type, AutoButtonType::SearchMenu);
        assert!(plan.configure_search && plan.search_is_suggestion);
        let mut pointer = prop(PropertyType::Pointer);
        pointer.pointer_icon = ICON_DOT;
        let plan = auto_button_plan(&pointer, -1, Some("P"), 0, 0, 0, 100, 20, None).unwrap();
        assert_eq!(plan.icon, ICON_NONE);
        assert!(plan.configure_search);

        // Collection label.
        let mut collection = prop(PropertyType::Collection);
        collection.collection_length = 12;
        let plan = auto_button_plan(&collection, -1, None, 0, 0, 0, 100, 20, None).unwrap();
        assert_eq!(plan.name.as_deref(), Some("12 items"));
        assert!(plan.flag & auto_but_flag::DISABLED != 0);
    }

    #[test]
    fn auto_buttons_array_divides_width() {
        let mut vec3 = prop(PropertyType::Float);
        vec3.array_length = 3;
        let plans = auto_buttons_array_plan(&vec3, 0, 10, 0, 90, 20);
        assert_eq!(plans.len(), 3);
        assert_eq!(plans[0].x, 10);
        assert_eq!(plans[1].x, 40);
        assert_eq!(plans[2].width, 30);
        assert!(auto_buttons_array_plan(&prop(PropertyType::Float), 0, 0, 0, 90, 20).is_empty());
    }

    #[test]
    fn auto_buttons_rna_filtering_and_labels() {
        let mut hidden = RnaProperty::new("hidden", PropertyType::Float);
        hidden.flag |= prop_flag::HIDDEN;
        let boolean = RnaProperty::new("flag", PropertyType::Boolean);
        let name = RnaProperty::new("name", PropertyType::String);
        let size = RnaProperty::new("size", PropertyType::Float);
        let props = vec![hidden, boolean, name, size];

        let (rows, info) = auto_buttons_rna_plan(
            &props,
            Some(&|p: &RnaProperty| p.identifier != "size"),
            Some("name"),
            ButLabelAlign::Column,
            true,
        );
        assert_eq!(rows.len(), 2);
        assert!(info & auto_prop_buts::ANY_FAILED_CHECK != 0);
        assert_eq!(info & auto_prop_buts::NONE_ADDED, 0);
        // Boolean keeps its label on the button; string gets a column
        // label and activate-init.
        assert_eq!(rows[0].label, None);
        assert_eq!(rows[1].label.as_deref(), Some("name"));
        assert!(rows[1].activate_init);
        assert!(rows.iter().all(|row| row.compact));

        let (rows, info) = auto_buttons_rna_plan(&[], None, None, ButLabelAlign::None, false);
        assert!(rows.is_empty());
        assert_eq!(info, auto_prop_buts::NONE_ADDED);
    }

    #[test]
    fn natural_sort_and_search_filter() {
        let mut items: Vec<CollItemSearch> = ["Item10", "item2", "Item1", "apple"]
            .iter()
            .map(|name| CollItemSearch::new(name))
            .collect();
        sort_collection_search_items(&mut items);
        let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(names, vec!["apple", "Item1", "item2", "Item10"]);
        assert_eq!(items[3].index, 3);

        let matched = filter_collection_search_items(&items, "ITEM");
        assert_eq!(matched.len(), 3);
        let matched = filter_collection_search_items(&items, "tem1");
        assert_eq!(matched.len(), 2);
        assert!(filter_collection_search_items(&items, "zzz").is_empty());
    }

    #[test]
    fn collection_search_results_capacity_and_library_prefix() {
        let mut items: Vec<CollItemSearch> = (0..5)
            .map(|i| {
                let mut item = CollItemSearch::new(&format!("Cube{i}"));
                item.is_id = true;
                item.data_id = Some(i);
                item.library_icon = 77;
                item.library_prefixed_name = Some(format!("Lib | Cube{i}"));
                item.library_prefix_offset = 6;
                item
            })
            .collect();
        let params = CollectionSearchParams {
            is_pointer_target: true,
            is_first: true,
            has_id_icon: false,
            capacity: 3,
        };
        let results = collection_search_results(&mut items, "", &params, true);
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].name, "Lib | Cube0");
        assert_eq!(results[0].icon, 77);
        assert_eq!(results[0].name_prefix_offset, 6);
    }

    #[test]
    fn report_icon_and_color_priority() {
        assert_eq!(
            icon_from_report_type(report_type::ERROR | report_type::INFO),
            report_icon::STATUS_ERROR_FILLED
        );
        assert_eq!(
            icon_from_report_type(report_type::OPERATOR),
            report_icon::CHECKMARK
        );
        assert_eq!(icon_from_report_type(0), report_icon::STATUS_INFO_FILLED);
        assert_eq!(icon_colorid_from_report_type(0), report_color::WARNING);
        assert_eq!(
            text_colorid_from_report_type(report_type::DEBUG),
            report_color::INFO_DEBUG_TEXT
        );
        assert_eq!(icon_from_id(None), ICON_NONE);
        let empty = IdInfo {
            type_code: "OB".into(),
            object_type: Some("EMPTY".into()),
            data_icon: None,
            struct_icon: 3,
        };
        assert_eq!(icon_from_id(Some(&empty)), ICON_EMPTY_DATA);
    }

    #[test]
    fn float_precision_extension() {
        assert_eq!(calc_float_precision(2, 1.5), 2);
        assert_eq!(calc_float_precision(2, 0.0), 2);
        // Small values extend precision toward their significant
        // digits (upstream digit-span arithmetic).
        assert_eq!(calc_float_precision(2, 0.00001), 4);
        assert_eq!(calc_float_precision(2, 0.001001), 5);
        assert_eq!(calc_float_precision(2, -0.0001), 3);
        // Above the current precision's quantum: no extension.
        assert_eq!(calc_float_precision(2, 0.01001), 2);
        // Never beyond the maximum, never negative.
        assert_eq!(calc_float_precision(6, 0.0000001), 6);
        assert_eq!(calc_float_precision(0, 123.0), 0);
    }

    #[test]
    fn manual_id_lookup() {
        let rna_but = ManualButton {
            rna_struct: Some("Object".into()),
            rna_property: Some("location".into()),
            operator_idname: Some("OBJECT_OT_add".into()),
        };
        assert_eq!(
            button_online_manual_id(&rna_but).as_deref(),
            Some("Object.location")
        );
        let op_but = ManualButton {
            rna_struct: None,
            rna_property: None,
            operator_idname: Some("UI_OT_copy_data_path_button".into()),
        };
        assert_eq!(
            button_online_manual_id_from_active(Some(&op_but)).as_deref(),
            Some("ui.copy_data_path_button")
        );
        assert_eq!(button_online_manual_id_from_active(None), None);
    }

    #[test]
    fn ensure_rect_in_view_shifts_minimally() {
        let mut cur = RectF::new(0.0, 100.0, 0.0, 100.0);
        // Already inside: no change.
        assert!(!view2d_cur_ensure_rect_in_view(
            &mut cur,
            &RectF::new(10.0, 50.0, 10.0, 50.0)
        ));
        // Below: snap bottom edge.
        assert!(view2d_cur_ensure_rect_in_view(
            &mut cur,
            &RectF::new(10.0, 50.0, -20.0, 10.0)
        ));
        assert_eq!(cur.ymin, -20.0);
        assert_eq!(cur.ymax, 80.0);
        // Above: snap top edge.
        assert!(view2d_cur_ensure_rect_in_view(
            &mut cur,
            &RectF::new(10.0, 50.0, 90.0, 120.0)
        ));
        assert_eq!(cur.ymax, 120.0);
        assert_eq!(cur.ymin, 20.0);

        // Uninitialized view: untouched, no actions.
        let (view, actions) = but_ensure_in_view(
            false,
            RectF::new(0.0, 100.0, 0.0, 100.0),
            RectF::new(200.0, 220.0, 10.0, 30.0),
            20.0,
        );
        assert_eq!(view.xmin, 0.0);
        assert!(actions.is_empty());
        // Initialized: margin pads the rect before ensuring.
        let (view, actions) = but_ensure_in_view(
            true,
            RectF::new(0.0, 100.0, 0.0, 100.0),
            RectF::new(95.0, 115.0, 10.0, 30.0),
            20.0,
        );
        assert_eq!(view.xmax, 125.0); // 115 + 10 margin
        assert_eq!(actions.len(), 2);
    }

    #[test]
    fn butstore_lifecycle() {
        let mut stores = BlockButStores::default();
        let mut store = ButStore::new(1);
        store.register(10, 100);
        store.register(11, 101);
        assert!(store.is_valid());
        stores.stores.push(store);
        assert!(stores.is_registered(100));
        assert!(!stores.is_registered(999));

        // Repoint on button recreation.
        assert!(stores.register_update(200, 100));
        assert_eq!(stores.stores[0].slot_button(10), Some(200));
        assert!(!stores.register_update(201, 100));

        // Move to a new block, remapping through find_new.
        let old = std::mem::take(&mut stores);
        let mut new_stores = BlockButStores::default();
        new_stores.update(2, Some(old), Some(1), &|old_button| match old_button {
            200 => Some(300),
            _ => None, // removed button clears its slot
        });
        assert_eq!(new_stores.stores[0].block_id, Some(2));
        assert_eq!(new_stores.stores[0].slot_button(10), Some(300));
        assert_eq!(new_stores.stores[0].slot_button(11), None);

        // Unregister and clear.
        assert!(new_stores.stores[0].unregister(11));
        assert!(!new_stores.stores[0].unregister(11));
        new_stores.clear();
        assert!(!new_stores.stores[0].is_valid());
        assert_eq!(new_stores.stores[0].slot_button(10), None);
        assert!(new_stores.free(0).is_some());
        assert!(new_stores.free(0).is_none());
    }
}

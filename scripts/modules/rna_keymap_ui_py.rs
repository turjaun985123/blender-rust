//! Rust conversion of upstream Blender file `scripts/modules/rna_keymap_ui.py`.
//!
//! Module API (9 functions, 0 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/rna_keymap_ui.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 624;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy UI layout drawing omitted; operator-availability, search-table and hierarchy logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('draw_entry', 'draw_km', 'draw_kmi', 'draw_filtered', 'draw_hierarchy', 'draw_keymaps')"),
    ("_EVENT_TYPES", "set()"),
    ("_EVENT_TYPE_MAP", "{}"),
    ("_EVENT_TYPE_MAP_EXTRA", "{}"),
    ("_EVENT_TYPE_MAP_I18N", "{}"),
    ("_MODIFIER_ALIASES", "{}"),
    ("_VALUE_ALIASES", "{}"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("_is_operator_available", "idname"),
    ("_indented_layout", "layout, level"),
    ("draw_entry", "display_keymaps, entry, col, level"),
    ("draw_km", "display_keymaps, kc, km, children, layout, level"),
    ("draw_kmi", "display_keymaps, kc, km, kmi, layout, level"),
    ("_init_search_tables", ""),
    ("draw_filtered", "display_keymaps, filter_type, filter_text, layout"),
    ("draw_hierarchy", "display_keymaps, layout"),
    ("draw_keymaps", "context, layout"),
];

use std::collections::HashSet;

/// One keymap entry in stand-in form (operator + event description).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeymapEntry {
    pub keymap: String,
    pub operator: String,
    pub event_type: String,
    pub active: bool,
}

/// Whether an operator idname is available (mirrors
/// `_is_operator_available`'s lookup in the operator registry).
pub fn is_operator_available(operator: &str, available: &HashSet<String>) -> bool {
    available.contains(operator)
}

/// Build the search tables used by `draw_filtered`: operator idname and
/// keymap name mapped to entry indices (mirrors `_init_search_tables`).
pub fn init_search_tables(
    entries: &[KeymapEntry],
) -> (HashMap<String, Vec<usize>>, HashMap<String, Vec<usize>>) {
    let mut by_operator: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_keymap: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, entry) in entries.iter().enumerate() {
        by_operator.entry(entry.operator.clone()).or_default().push(i);
        by_keymap.entry(entry.keymap.clone()).or_default().push(i);
    }
    (by_operator, by_keymap)
}

/// Entries matching a filter string against operator or keymap name
/// (the filtering half of `draw_filtered`).
pub fn filter_entries<'a>(entries: &'a [KeymapEntry], filter: &str) -> Vec<&'a KeymapEntry> {
    let needle = filter.to_lowercase();
    entries
        .iter()
        .filter(|e| {
            needle.is_empty()
                || e.operator.to_lowercase().contains(&needle)
                || e.keymap.to_lowercase().contains(&needle)
        })
        .collect()
}

/// Group entries by keymap, preserving first-seen keymap order
/// (the hierarchy walk of `draw_hierarchy`/`draw_keymaps`).
pub fn hierarchy(entries: &[KeymapEntry]) -> Vec<(String, Vec<usize>)> {
    let mut order: Vec<String> = Vec::new();
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, entry) in entries.iter().enumerate() {
        if !groups.contains_key(&entry.keymap) {
            order.push(entry.keymap.clone());
        }
        groups.entry(entry.keymap.clone()).or_default().push(i);
    }
    order.into_iter().map(|name| {
        let indices = groups.remove(&name).unwrap_or_default();
        (name, indices)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<KeymapEntry> {
        vec![
            KeymapEntry { keymap: "Window".into(), operator: "wm.save_mainfile".into(), event_type: "S".into(), active: true },
            KeymapEntry { keymap: "3D View".into(), operator: "view3d.select".into(), event_type: "LEFTMOUSE".into(), active: true },
            KeymapEntry { keymap: "Window".into(), operator: "wm.quit_blender".into(), event_type: "Q".into(), active: true },
        ]
    }

    #[test]
    fn search_tables_and_filter() {
        let entries = entries();
        let (by_op, by_km) = init_search_tables(&entries);
        assert_eq!(by_op["wm.save_mainfile"], vec![0]);
        assert_eq!(by_km["Window"], vec![0, 2]);
        assert_eq!(filter_entries(&entries, "wm.").len(), 2);
        assert_eq!(hierarchy(&entries)[0].0, "Window");
        assert!(is_operator_available("wm.save_mainfile", &by_op.keys().cloned().collect()));
    }
}

/// Stand-in conversion of `_indented_layout`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn _indented_layout(layout: &str, level: &str) -> ModuleResult<String> {
    Ok(format!("_indented_layout({})", [layout, level].join(", ")))
}

/// Stand-in conversion of `draw_entry`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_entry(display_keymaps: &str, entry: &str, col: &str, level: &str) -> ModuleResult<String> {
    Ok(format!("draw_entry({})", [display_keymaps, entry, col, level].join(", ")))
}

/// Stand-in conversion of `draw_km`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_km(display_keymaps: &str, kc: &str, km: &str, children: &str, layout: &str, level: &str) -> ModuleResult<String> {
    Ok(format!("draw_km({})", [display_keymaps, kc, km, children, layout, level].join(", ")))
}

/// Stand-in conversion of `draw_kmi`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_kmi(display_keymaps: &str, kc: &str, km: &str, kmi: &str, layout: &str, level: &str) -> ModuleResult<String> {
    Ok(format!("draw_kmi({})", [display_keymaps, kc, km, kmi, layout, level].join(", ")))
}

/// Stand-in conversion of `draw_filtered`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_filtered(display_keymaps: &str, filter_type: &str, filter_text: &str, layout: &str) -> ModuleResult<String> {
    Ok(format!("draw_filtered({})", [display_keymaps, filter_type, filter_text, layout].join(", ")))
}

/// Stand-in conversion of `draw_hierarchy`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_hierarchy(display_keymaps: &str, layout: &str) -> ModuleResult<String> {
    Ok(format!("draw_hierarchy({})", [display_keymaps, layout].join(", ")))
}

/// Stand-in conversion of `draw_keymaps`.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn draw_keymaps(context: &str, layout: &str) -> ModuleResult<String> {
    Ok(format!("draw_keymaps({})", [context, layout].join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}

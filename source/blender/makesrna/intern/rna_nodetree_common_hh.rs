//! Shared node RNA header: runtime/definition declarations as data, plus
//! the item-array templates (remove/clear/move/active/name/new and the
//! socket/structure-type item filters) as generic functions over a local
//! item-array model.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodetree_common.hh";
pub const ORIGINAL_LINES: usize = 309;
pub const STATUS: &str = "written-partial: declarations whose definitions live in rna_nodetree.cc are captured as data; editor draw-color table and kernel socket-item internals are caller-supplied";

/// One entry of an RNA enum item table. `value` is resolved from the
/// DNA/RNA headers; `value_symbol` keeps the original constant name so the
/// mapping stays auditable. Separator/heading rows use value -1/-2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i64,
    pub value_symbol: &'static str,
    pub identifier: &'static str,
    pub icon_symbol: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// A named enum item table defined in this file.
#[derive(Clone, Copy, Debug)]
pub struct EnumTable {
    pub name: &'static str,
    pub defined_in: &'static str,
    pub items: &'static [EnumItem],
}

impl EnumTable {
    pub fn find_by_identifier(&self, identifier: &str) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }
    pub fn find_by_value(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.value == value && !item.identifier.is_empty())
    }
    /// Real (non-separator, non-heading) items only.
    pub fn real_items(&self) -> impl Iterator<Item = &'static EnumItem> {
        self.items.iter().filter(|item| !item.identifier.is_empty())
    }
}

/// Look up an enum table defined in this file by its C++ variable name.
pub fn enum_table(name: &str) -> Option<&'static EnumTable> {
    ENUM_TABLES.iter().find(|table| table.name == name)
}

/// Filter enum items the way the runtime item callbacks do: keep the items
/// whose value passes `supported`, preserving table order.
pub fn filter_enum_items(
    items: &[EnumItem],
    supported: impl Fn(&EnumItem) -> bool,
) -> Vec<EnumItem> {
    items.iter().copied().filter(|item| supported(item)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    FloatArray,
    IntArray,
    BoolArray,
    String,
    Enum,
    EnumFlag,
    Pointer,
    Collection,
}

/// Metadata for one RNA property (or one function parameter): identifier,
/// kind, SDNA backing field, label/description, enum table, hard/soft
/// ranges, default, update callback, accessor callbacks, and the full
/// builder chain as (method, arguments) pairs so no flag is lost.
#[derive(Clone, Copy, Debug)]
pub struct PropertyDef {
    pub identifier: &'static str,
    pub kind: PropKind,
    /// Extra `add_*` arguments (array dimensions, subtype, ...), verbatim.
    pub extra_args: &'static str,
    pub sdna: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub struct_type: Option<&'static str>,
    pub enum_items: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub default_value: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
}

impl PropertyDef {
    pub fn has_chain_method(&self, method: &str) -> bool {
        self.chain.iter().any(|(name, _)| *name == method)
    }
    pub fn chain_arg(&self, method: &str) -> Option<&'static str> {
        self.chain.iter().find(|(name, _)| *name == method).map(|(_, arg)| *arg)
    }
    pub fn is_required(&self) -> bool {
        self.has_chain_method("required")
    }
    pub fn is_output(&self) -> bool {
        self.has_chain_method("function_output") || self.has_chain_method("output")
    }
    pub fn is_return(&self) -> bool {
        self.has_chain_method("function_return")
    }
    /// Clamp a numeric value to the hard range, as RNA does on assignment.
    pub fn clamp_f64(&self, value: f64) -> f64 {
        match self.range {
            Some((lo, hi)) => value.clamp(lo.min(hi), lo.max(hi)),
            None => value,
        }
    }
    pub fn clamp_i64(&self, value: i64) -> i64 {
        self.clamp_f64(value as f64) as i64
    }
}

/// One RNA function: identifier, C callback name, description, builder
/// chain (use_context/use_reports/...) and its parameters.
#[derive(Clone, Copy, Debug)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
    pub params: &'static [PropertyDef],
}

impl FunctionDef {
    pub fn param(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.params.iter().find(|param| param.identifier == identifier)
    }
    pub fn required_params(&self) -> impl Iterator<Item = &'static PropertyDef> {
        self.params.iter().filter(|param| param.is_required())
    }
}

/// One struct definition group: either a named struct created with
/// `add_struct`, or the properties a `def_*` function adds to the struct
/// passed in (then `name` is empty and `defined_by` names the function).
#[derive(Clone, Copy, Debug)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub defined_by: &'static str,
    pub sdna_from: Option<(&'static str, &'static str)>,
    pub sdna: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub chain: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub functions: &'static [FunctionDef],
    /// Helper definition calls made while building this struct, as
    /// (function, arguments) — e.g. item-array common functions.
    pub helper_calls: &'static [(&'static str, &'static str)],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.properties.iter().find(|prop| prop.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FunctionDef> {
        self.functions.iter().find(|func| func.identifier == identifier)
    }
}

/// A `define(base, struct, def_fn)` node registration.
#[derive(Clone, Copy, Debug)]
pub struct Registration {
    pub base: &'static str,
    pub struct_name: &'static str,
    pub define_fn: Option<&'static str>,
}

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|def| def.name == name && !name.is_empty())
}

pub fn def_group(define_fn: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|def| def.defined_by == define_fn && def.name.is_empty())
}

pub fn registration(struct_name: &str) -> Option<&'static Registration> {
    REGISTRATIONS.iter().find(|reg| reg.struct_name == struct_name)
}

/// Properties a registration contributes: the named struct's own properties
/// plus those added by its `def_*` function, in definition order.
pub fn registration_properties(struct_name: &str) -> Vec<&'static PropertyDef> {
    let mut out = Vec::new();
    if let Some(def) = struct_def(struct_name) {
        out.extend(def.properties.iter());
    }
    if let Some(reg) = registration(struct_name) {
        if let Some(fn_name) = reg.define_fn {
            if let Some(group) = def_group(fn_name) {
                out.extend(group.properties.iter());
            }
        }
    }
    out
}

pub const ENUM_TABLES: &[EnumTable] = &[
];
pub const STRUCT_DEFS: &[StructDef] = &[
];
pub const REGISTRATIONS: &[Registration] = &[
];

// ---------------------------------------------------------------------------
// This header declares the shared node RNA surface and defines the item-array
// templates. The declarations are captured as data below; the templates are
// ported as generic functions over a local item-array model. Concrete
// definitions live in rna_nodetree.cc (a sibling file in this batch).
// ---------------------------------------------------------------------------

/// Runtime functions declared by the header (name, signature summary).
pub const RUNTIME_DECLARATIONS: &[(&str, &str)] = &[
    ("rna_Node_refine", "StructRNA *(PointerRNA *)"),
    ("rna_Node_path", "optional<string> (const PointerRNA *)"),
    ("rna_Node_unregister", "bool (Main *, StructRNA *)"),
    ("rna_Node_idprops", "IDProperty **(PointerRNA *)"),
    ("rna_Node_system_idprops", "IDProperty **(PointerRNA *)"),
    ("rna_ShaderNode_register", "StructRNA *(Main *, ReportList *, void *, const char *, StructValidateFunc, StructCallbackFunc, StructFreeFunc)"),
    ("rna_CompositorNode_register", "StructRNA *(Main *, ReportList *, void *, const char *, StructValidateFunc, StructCallbackFunc, StructFreeFunc)"),
    ("rna_TextureNode_register", "StructRNA *(Main *, ReportList *, void *, const char *, StructValidateFunc, StructCallbackFunc, StructFreeFunc)"),
    ("rna_GeometryNode_register", "StructRNA *(Main *, ReportList *, void *, const char *, StructValidateFunc, StructCallbackFunc, StructFreeFunc)"),
    ("rna_FunctionNode_register", "StructRNA *(Main *, ReportList *, void *, const char *, StructValidateFunc, StructCallbackFunc, StructFreeFunc)"),
    ("rna_Node_update", "void (Main *, Scene *, PointerRNA *)"),
    ("rna_Node_update_relations", "void (Main *, Scene *, PointerRNA *)"),
    ("rna_Node_socket_update", "void (Main *, Scene *, PointerRNA *)"),
    ("rna_ShaderNode_socket_update", "void (Main *, Scene *, PointerRNA *)"),
    ("rna_Node_is_registered_node_type", "bool (StructRNA *)"),
    ("rna_NodeInternal_input_template", "PointerRNA (StructRNA *, int)"),
    ("rna_NodeInternal_output_template", "PointerRNA (StructRNA *, int)"),
    ("rna_Node_paired_output_get", "PointerRNA (PointerRNA *)"),
    ("rna_Node_pair_with_output", "bool (ID *, bNode *, bContext *, ReportList *, bNode *)"),
    ("rna_Node_Viewer_shortcut_node_set", "void (PointerRNA *, int)"),
    ("itemf_function_check", "Span<EnumPropertyItem> (Span<EnumPropertyItem>, FunctionRef<bool(const EnumPropertyItem *)>, Vector<EnumPropertyItem> &)"),
    ("rna_NodeGroup_update", "void (Main *, Scene *, PointerRNA *)"),
    ("rna_NodeGroup_node_tree_set", "void (PointerRNA *, PointerRNA, ReportList *)"),
    ("rna_NodeGroup_node_tree_poll", "bool (PointerRNA *, PointerRNA)"),
];

/// Definition-side declarations (the non-runtime half of the header).
pub const DEFINE_DECLARATIONS: &[&str] = &[
    "define_specific_node",
    "def_group",
    "def_math",
    "def_mix_rgb",
    "def_rgb_curve",
    "def_time",
    "def_colorramp",
    "def_common_zone_input",
    "rna_def_node_item_array_common_functions",
    "rna_def_node_item_array_new_with_socket_and_name",
    "rna_def_node_item_array_socket_item_common",
];

/// Extern enum tables the header exposes.
pub const EXTERN_ENUM_TABLES: &[&str] = &["prop_shader_output_target_items", "prop_image_extension"];

pub const NTREE_GEOMETRY: i32 = 3;

/// NodeSocketInterfaceStructureType (DNA_node_tree_interface_types.h).
pub mod structure_type {
    pub const AUTO: i64 = 0;
    pub const SINGLE: i64 = 1;
    pub const DYNAMIC: i64 = 2;
    pub const FIELD: i64 = 3;
    pub const GRID: i64 = 4;
    pub const LIST: i64 = 5;
}

/// One item of a socket item array. `name` is optional because some
/// accessors have no name field (`has_name` upstream).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArrayItem {
    pub name: Option<String>,
    pub socket_type: i32,
    pub structure_type: i32,
}

/// Local model of the socket-items reference the templates operate on.
/// `events` stands in for the update tag + invariant pass + notifier.
#[derive(Clone, Debug, Default)]
pub struct ItemArray {
    pub items: Vec<ArrayItem>,
    pub active_index: i32,
    pub events: Vec<&'static str>,
}

impl ItemArray {
    fn tag_edited(&mut self) {
        self.events.push("tag_node_property");
        self.events.push("ensure_invariants");
        self.events.push("notifier_node_edited");
    }

    /// remove: locating the item is by identity upstream (pointer range);
    /// here by index, with the same error wording for a miss.
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.items.len() {
            return Err(match self.items.get(index).and_then(|item| item.name.as_ref()) {
                Some(name) => format!("Unable to locate item '{name}' in node"),
                None => "Unable to locate item in node".to_owned(),
            });
        }
        self.items.remove(index);
        // dna::array::remove_index keeps the active index in range.
        if self.active_index as usize >= self.items.len() {
            self.active_index = self.items.len() as i32 - 1;
        }
        self.tag_edited();
        Ok(())
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.active_index = -1;
        self.tag_edited();
    }

    /// move: out-of-range indices are silently ignored.
    pub fn move_item(&mut self, from_index: i32, to_index: i32) {
        let count = self.items.len() as i32;
        if from_index < 0 || to_index < 0 || from_index >= count || to_index >= count {
            return;
        }
        let item = self.items.remove(from_index as usize);
        self.items.insert(to_index as usize, item);
        self.tag_edited();
    }

    pub fn active_item(&self) -> Option<&ArrayItem> {
        if self.active_index >= 0 {
            self.items.get(self.active_index as usize)
        } else {
            None
        }
    }

    /// active setter: only an item inside the array takes effect.
    pub fn set_active(&mut self, index: Option<usize>) {
        if let Some(index) = index {
            if index < self.items.len() {
                self.active_index = index as i32;
            }
        }
    }

    fn unique_name(&self, desired: &str, skip: Option<usize>) -> String {
        let taken = |candidate: &str| {
            self.items.iter().enumerate().any(|(i, item)| {
                Some(i) != skip && item.name.as_deref() == Some(candidate)
            })
        };
        if !taken(desired) {
            return desired.to_owned();
        }
        for suffix in 1..1000 {
            let candidate = format!("{desired}.{suffix:03}");
            if !taken(&candidate) {
                return candidate;
            }
        }
        desired.to_owned()
    }

    /// Item name setter: rename and make unique within the array.
    pub fn set_item_name(&mut self, index: usize, value: &str) {
        let unique = self.unique_name(value, Some(index));
        self.items[index].name = Some(unique);
    }

    /// new(socket_type, name): refused when the accessor does not support
    /// the socket type in this tree type.
    pub fn new_with_socket_and_name(
        &mut self,
        socket_type: i32,
        name: &str,
        supports_socket_type: impl Fn(i32) -> bool,
    ) -> Result<usize, String> {
        if !supports_socket_type(socket_type) {
            return Err("Unable to create item with this socket type".to_owned());
        }
        let unique = self.unique_name(name, None);
        self.items.push(ArrayItem {
            name: Some(unique),
            socket_type,
            structure_type: structure_type::SINGLE as i32,
        });
        self.tag_edited();
        Ok(self.items.len() - 1)
    }
}

/// socket_type item callback: filter by accessor support in the tree type.
pub fn socket_type_items(
    items: &[EnumItem],
    supports_socket_type: impl Fn(i64) -> bool,
) -> Vec<EnumItem> {
    filter_enum_items(items, |item| supports_socket_type(item.value))
}

/// Structure-type item filter shared by socket items: single always, auto
/// never, dynamic/field/grid gated on field/grid support in geometry
/// trees, list never. Without an owning tree the dummy table is returned
/// (empty here).
pub fn structure_type_items(
    items: &[EnumItem],
    owner_tree_type: Option<i32>,
    supports_fields: bool,
    supports_grids: bool,
) -> Vec<EnumItem> {
    let Some(tree_type) = owner_tree_type else {
        return Vec::new();
    };
    let is_geometry = tree_type == NTREE_GEOMETRY;
    let fields = is_geometry && supports_fields;
    let grids = is_geometry && supports_grids;
    filter_enum_items(items, |item| match item.value {
        structure_type::SINGLE => true,
        structure_type::AUTO => false,
        structure_type::DYNAMIC => fields || grids,
        structure_type::FIELD => fields,
        structure_type::GRID => grids,
        structure_type::LIST => false,
        _ => false,
    })
}

/// Item color getter: the editor draw color of the item's socket type.
/// The color table itself lives in the editor module, so it is supplied
/// by the caller as a lookup by socket-type idname.
pub fn item_color(socket_type_idname: &str, draw_color: impl Fn(&str) -> [f32; 4]) -> [f32; 4] {
    draw_color(socket_type_idname)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> ArrayItem {
        ArrayItem { name: Some(name.to_owned()), socket_type: 0, structure_type: 1 }
    }

    #[test]
    fn declarations_captured() {
        assert_eq!(RUNTIME_DECLARATIONS.len(), 24);
        assert!(DEFINE_DECLARATIONS.contains(&"define_specific_node"));
        assert!(EXTERN_ENUM_TABLES.contains(&"prop_image_extension"));
    }

    #[test]
    fn remove_clear_move_and_active() {
        let mut array = ItemArray {
            items: vec![named("A"), named("B"), named("C")],
            active_index: 2,
            events: Vec::new(),
        };
        array.move_item(0, 2);
        assert_eq!(array.items[2].name.as_deref(), Some("A"));
        array.move_item(-1, 0);
        array.move_item(0, 99);
        array.remove(2).unwrap();
        assert_eq!(array.active_index, 1);
        assert!(array.remove(9).is_err());
        array.set_active(Some(0));
        assert_eq!(array.active_item().and_then(|i| i.name.as_deref()), Some("B"));
        array.set_active(Some(99));
        assert_eq!(array.active_index, 0);
        array.clear();
        assert!(array.items.is_empty());
        assert_eq!(array.active_index, -1);
    }

    #[test]
    fn new_item_checks_socket_type_and_uniquifies() {
        let mut array = ItemArray::default();
        assert!(array.new_with_socket_and_name(5, "Item", |_| false).is_err());
        array.new_with_socket_and_name(5, "Item", |_| true).unwrap();
        let second = array.new_with_socket_and_name(5, "Item", |_| true).unwrap();
        assert_eq!(array.items[second].name.as_deref(), Some("Item.001"));
        array.set_item_name(second, "Item");
        assert_eq!(array.items[second].name.as_deref(), Some("Item.001"));
    }

    #[test]
    fn structure_type_filter() {
        let items: Vec<EnumItem> = (0..=5)
            .map(|value| EnumItem {
                value,
                value_symbol: "",
                identifier: "X",
                icon_symbol: "0",
                name: "",
                description: "",
            })
            .collect();
        assert!(structure_type_items(&items, None, true, true).is_empty());
        let geo = structure_type_items(&items, Some(NTREE_GEOMETRY), false, true);
        let values: Vec<i64> = geo.iter().map(|i| i.value).collect();
        assert_eq!(
            values,
            vec![structure_type::SINGLE, structure_type::DYNAMIC, structure_type::GRID]
        );
    }
}


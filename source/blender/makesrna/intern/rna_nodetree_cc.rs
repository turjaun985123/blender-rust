//! Core node-tree RNA: Node/NodeTree/NodeLink/socket structs, item-array
//! definition helpers, common node definitions, and the runtime callbacks
//! for registration, tree/node/link/socket manipulation and accessors,
//! ported over local stand-in types. Enum tables carry header-resolved
//! values; property/function metadata keeps the full builder chain.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodetree.cc";
pub const ORIGINAL_LINES: usize = 5111;
pub const STATUS: &str = "written-partial: Python class validation/callback dispatch (poll/update/init/copy/free/draw), lazy-function debug graph dumping, depsgraph/notifier side effects, and kernel node/socket creation internals need the real runtime";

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
    EnumTable { name: "rna_enum_node_socket_in_out_items_data", defined_in: "", items: &[
        EnumItem { value: 1, value_symbol: "SOCK_IN", identifier: "IN", icon_symbol: "0", name: "Input", description: "" },
        EnumItem { value: 2, value_symbol: "SOCK_OUT", identifier: "OUT", icon_symbol: "0", name: "Output", description: "" },
    ] },
    EnumTable { name: "rna_enum_node_socket_data_type_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SOCK_FLOAT", identifier: "FLOAT", icon_symbol: "ICON_NODE_SOCKET_FLOAT", name: "Float", description: "" },
        EnumItem { value: 6, value_symbol: "SOCK_INT", identifier: "INT", icon_symbol: "ICON_NODE_SOCKET_INT", name: "Integer", description: "" },
        EnumItem { value: 4, value_symbol: "SOCK_BOOLEAN", identifier: "BOOLEAN", icon_symbol: "ICON_NODE_SOCKET_BOOLEAN", name: "Boolean", description: "" },
        EnumItem { value: 1, value_symbol: "SOCK_VECTOR", identifier: "VECTOR", icon_symbol: "ICON_NODE_SOCKET_VECTOR", name: "Vector", description: "" },
        EnumItem { value: 2, value_symbol: "SOCK_RGBA", identifier: "RGBA", icon_symbol: "ICON_NODE_SOCKET_RGBA", name: "Color", description: "" },
        EnumItem { value: 14, value_symbol: "SOCK_ROTATION", identifier: "ROTATION", icon_symbol: "ICON_NODE_SOCKET_ROTATION", name: "Rotation", description: "" },
        EnumItem { value: 16, value_symbol: "SOCK_MATRIX", identifier: "MATRIX", icon_symbol: "ICON_NODE_SOCKET_MATRIX", name: "Matrix", description: "" },
        EnumItem { value: 7, value_symbol: "SOCK_STRING", identifier: "STRING", icon_symbol: "ICON_NODE_SOCKET_STRING", name: "String", description: "" },
        EnumItem { value: 15, value_symbol: "SOCK_MENU", identifier: "MENU", icon_symbol: "ICON_NODE_SOCKET_MENU", name: "Menu", description: "" },
        EnumItem { value: 3, value_symbol: "SOCK_SHADER", identifier: "SHADER", icon_symbol: "ICON_NODE_SOCKET_SHADER", name: "Shader", description: "" },
        EnumItem { value: 8, value_symbol: "SOCK_OBJECT", identifier: "OBJECT", icon_symbol: "ICON_NODE_SOCKET_OBJECT", name: "Object", description: "" },
        EnumItem { value: 9, value_symbol: "SOCK_IMAGE", identifier: "IMAGE", icon_symbol: "ICON_NODE_SOCKET_IMAGE", name: "Image", description: "" },
        EnumItem { value: 10, value_symbol: "SOCK_GEOMETRY", identifier: "GEOMETRY", icon_symbol: "ICON_NODE_SOCKET_GEOMETRY", name: "Geometry", description: "" },
        EnumItem { value: 11, value_symbol: "SOCK_COLLECTION", identifier: "COLLECTION", icon_symbol: "ICON_NODE_SOCKET_COLLECTION", name: "Collection", description: "" },
        EnumItem { value: 12, value_symbol: "SOCK_TEXTURE", identifier: "TEXTURE", icon_symbol: "ICON_NODE_SOCKET_TEXTURE", name: "Texture", description: "" },
        EnumItem { value: 13, value_symbol: "SOCK_MATERIAL", identifier: "MATERIAL", icon_symbol: "ICON_NODE_SOCKET_MATERIAL", name: "Material", description: "" },
        EnumItem { value: 17, value_symbol: "SOCK_BUNDLE", identifier: "BUNDLE", icon_symbol: "ICON_NODE_SOCKET_BUNDLE", name: "Bundle", description: "" },
        EnumItem { value: 18, value_symbol: "SOCK_CLOSURE", identifier: "CLOSURE", icon_symbol: "ICON_NODE_SOCKET_CLOSURE", name: "Closure", description: "" },
        EnumItem { value: 19, value_symbol: "SOCK_FONT", identifier: "FONT", icon_symbol: "ICON_NODE_SOCKET_FONT", name: "Font", description: "" },
        EnumItem { value: 20, value_symbol: "SOCK_SCENE", identifier: "SCENE", icon_symbol: "ICON_NODE_SOCKET_SCENE", name: "Scene", description: "" },
        EnumItem { value: 21, value_symbol: "SOCK_TEXT_ID", identifier: "TEXT", icon_symbol: "ICON_NODE_SOCKET_TEXT", name: "Text", description: "" },
        EnumItem { value: 22, value_symbol: "SOCK_MASK", identifier: "MASK", icon_symbol: "ICON_NODE_SOCKET_MASK", name: "Mask", description: "" },
        EnumItem { value: 23, value_symbol: "SOCK_SOUND", identifier: "SOUND", icon_symbol: "ICON_NODE_SOCKET_SOUND", name: "Sound", description: "" },
        EnumItem { value: 24, value_symbol: "SOCK_INT_VECTOR", identifier: "INT_VECTOR", icon_symbol: "ICON_NODE_SOCKET_INT_VECTOR", name: "Integer Vector", description: "" },
        EnumItem { value: 25, value_symbol: "SOCK_DYNAMIC", identifier: "DYNAMIC", icon_symbol: "ICON_NODE_SOCKET_DYNAMIC", name: "Dynamic", description: "" },
    ] },
    EnumTable { name: "rna_enum_node_color_tag_items", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "int(bke::NodeColorTag::None)", identifier: "NONE", icon_symbol: "0", name: "None", description: "Default color tag for new nodes and node groups" },
        EnumItem { value: 1, value_symbol: "int(bke::NodeColorTag::Attribute)", identifier: "ATTRIBUTE", icon_symbol: "0", name: "Attribute", description: "" },
        EnumItem { value: 2, value_symbol: "int(bke::NodeColorTag::Color)", identifier: "COLOR", icon_symbol: "0", name: "Color", description: "" },
        EnumItem { value: 3, value_symbol: "int(bke::NodeColorTag::Converter)", identifier: "CONVERTER", icon_symbol: "0", name: "Converter", description: "" },
        EnumItem { value: 4, value_symbol: "int(bke::NodeColorTag::Distort)", identifier: "DISTORT", icon_symbol: "0", name: "Distort", description: "" },
        EnumItem { value: 5, value_symbol: "int(bke::NodeColorTag::Filter)", identifier: "FILTER", icon_symbol: "0", name: "Filter", description: "" },
        EnumItem { value: 6, value_symbol: "int(bke::NodeColorTag::Geometry)", identifier: "GEOMETRY", icon_symbol: "0", name: "Geometry", description: "" },
        EnumItem { value: 7, value_symbol: "int(bke::NodeColorTag::Input)", identifier: "INPUT", icon_symbol: "0", name: "Input", description: "" },
        EnumItem { value: 8, value_symbol: "int(bke::NodeColorTag::Matte)", identifier: "MATTE", icon_symbol: "0", name: "Matte", description: "" },
        EnumItem { value: 9, value_symbol: "int(bke::NodeColorTag::Output)", identifier: "OUTPUT", icon_symbol: "0", name: "Output", description: "" },
        EnumItem { value: 10, value_symbol: "int(bke::NodeColorTag::Script)", identifier: "SCRIPT", icon_symbol: "0", name: "Script", description: "" },
        EnumItem { value: 11, value_symbol: "int(bke::NodeColorTag::Shader)", identifier: "SHADER", icon_symbol: "0", name: "Shader", description: "" },
        EnumItem { value: 12, value_symbol: "int(bke::NodeColorTag::Texture)", identifier: "TEXTURE", icon_symbol: "0", name: "Texture", description: "" },
        EnumItem { value: 13, value_symbol: "int(bke::NodeColorTag::Vector)", identifier: "VECTOR", icon_symbol: "0", name: "Vector", description: "" },
        EnumItem { value: 14, value_symbol: "int(bke::NodeColorTag::Pattern)", identifier: "PATTERN", icon_symbol: "0", name: "Pattern", description: "" },
        EnumItem { value: 15, value_symbol: "int(bke::NodeColorTag::Interface)", identifier: "INTERFACE", icon_symbol: "0", name: "Interface", description: "" },
        EnumItem { value: 16, value_symbol: "int(bke::NodeColorTag::Group)", identifier: "GROUP", icon_symbol: "0", name: "Group", description: "" },
    ] },
    EnumTable { name: "rna_enum_node_math_items_data", defined_in: "", items: &[
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Functions\"), nullptr", description: "" },
        EnumItem { value: 0, value_symbol: "NODE_MATH_ADD", identifier: "ADD", icon_symbol: "0", name: "Add", description: "A + B" },
        EnumItem { value: 1, value_symbol: "NODE_MATH_SUBTRACT", identifier: "SUBTRACT", icon_symbol: "0", name: "Subtract", description: "A - B" },
        EnumItem { value: 2, value_symbol: "NODE_MATH_MULTIPLY", identifier: "MULTIPLY", icon_symbol: "0", name: "Multiply", description: "A * B" },
        EnumItem { value: 3, value_symbol: "NODE_MATH_DIVIDE", identifier: "DIVIDE", icon_symbol: "0", name: "Divide", description: "A / B" },
        EnumItem { value: 36, value_symbol: "NODE_MATH_MULTIPLY_ADD", identifier: "MULTIPLY_ADD", icon_symbol: "0", name: "Multiply Add", description: "A * B + C" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 10, value_symbol: "NODE_MATH_POWER", identifier: "POWER", icon_symbol: "0", name: "Power", description: "A power B" },
        EnumItem { value: 11, value_symbol: "NODE_MATH_LOGARITHM", identifier: "LOGARITHM", icon_symbol: "0", name: "Logarithm", description: "Logarithm A base B" },
        EnumItem { value: 23, value_symbol: "NODE_MATH_SQRT", identifier: "SQRT", icon_symbol: "0", name: "Square Root", description: "Square root of A" },
        EnumItem { value: 24, value_symbol: "NODE_MATH_INV_SQRT", identifier: "INVERSE_SQRT", icon_symbol: "0", name: "Inverse Square Root", description: "1 / Square root of A" },
        EnumItem { value: 18, value_symbol: "NODE_MATH_ABSOLUTE", identifier: "ABSOLUTE", icon_symbol: "0", name: "Absolute", description: "Magnitude of A" },
        EnumItem { value: 26, value_symbol: "NODE_MATH_EXPONENT", identifier: "EXPONENT", icon_symbol: "0", name: "Exponent", description: "exp(A)" },
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Comparison\"), nullptr", description: "" },
        EnumItem { value: 12, value_symbol: "NODE_MATH_MINIMUM", identifier: "MINIMUM", icon_symbol: "0", name: "Minimum", description: "The minimum from A and B" },
        EnumItem { value: 13, value_symbol: "NODE_MATH_MAXIMUM", identifier: "MAXIMUM", icon_symbol: "0", name: "Maximum", description: "The maximum from A and B" },
        EnumItem { value: 15, value_symbol: "NODE_MATH_LESS_THAN", identifier: "LESS_THAN", icon_symbol: "0", name: "Less Than", description: "1 if A < B else 0" },
        EnumItem { value: 16, value_symbol: "NODE_MATH_GREATER_THAN", identifier: "GREATER_THAN", icon_symbol: "0", name: "Greater Than", description: "1 if A > B else 0" },
        EnumItem { value: 25, value_symbol: "NODE_MATH_SIGN", identifier: "SIGN", icon_symbol: "0", name: "Sign", description: "Returns the sign of A" },
        EnumItem { value: 35, value_symbol: "NODE_MATH_COMPARE", identifier: "COMPARE", icon_symbol: "0", name: "Compare", description: "1 if (A == B) within tolerance C else 0" },
        EnumItem { value: 38, value_symbol: "NODE_MATH_SMOOTH_MIN", identifier: "SMOOTH_MIN", icon_symbol: "0", name: "Smooth Minimum", description: "The minimum from A and B with smoothing C" },
        EnumItem { value: 39, value_symbol: "NODE_MATH_SMOOTH_MAX", identifier: "SMOOTH_MAX", icon_symbol: "0", name: "Smooth Maximum", description: "The maximum from A and B with smoothing C" },
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Rounding\"), nullptr", description: "" },
        EnumItem { value: 14, value_symbol: "NODE_MATH_ROUND", identifier: "ROUND", icon_symbol: "0", name: "Round", description: "Round A to the nearest integer. Round upward if the fraction part is 0.5" },
        EnumItem { value: 20, value_symbol: "NODE_MATH_FLOOR", identifier: "FLOOR", icon_symbol: "0", name: "Floor", description: "The largest integer smaller than or equal A" },
        EnumItem { value: 21, value_symbol: "NODE_MATH_CEIL", identifier: "CEIL", icon_symbol: "0", name: "Ceil", description: "The smallest integer greater than or equal A" },
        EnumItem { value: 32, value_symbol: "NODE_MATH_TRUNC", identifier: "TRUNC", icon_symbol: "0", name: "Truncate", description: "The integer part of A, removing fractional digits" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 22, value_symbol: "NODE_MATH_FRACTION", identifier: "FRACT", icon_symbol: "0", name: "Fraction", description: "The fraction part of A" },
        EnumItem { value: 17, value_symbol: "NODE_MATH_MODULO", identifier: "MODULO", icon_symbol: "0", name: "Truncated Modulo", description: "The remainder of truncated division using fmod(A,B)" },
        EnumItem { value: 40, value_symbol: "NODE_MATH_FLOORED_MODULO", identifier: "FLOORED_MODULO", icon_symbol: "0", name: "Floored Modulo", description: "The remainder of floored division" },
        EnumItem { value: 34, value_symbol: "NODE_MATH_WRAP", identifier: "WRAP", icon_symbol: "0", name: "Wrap", description: "Wrap value to range, wrap(A,B)" },
        EnumItem { value: 33, value_symbol: "NODE_MATH_SNAP", identifier: "SNAP", icon_symbol: "0", name: "Snap", description: "Snap to increment, snap(A,B)" },
        EnumItem { value: 37, value_symbol: "NODE_MATH_PINGPONG", identifier: "PINGPONG", icon_symbol: "0", name: "Ping-Pong", description: "Wraps a value and reverses every other cycle (A,B)" },
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Trigonometric\"), nullptr", description: "" },
        EnumItem { value: 4, value_symbol: "NODE_MATH_SINE", identifier: "SINE", icon_symbol: "0", name: "Sine", description: "sin(A)" },
        EnumItem { value: 5, value_symbol: "NODE_MATH_COSINE", identifier: "COSINE", icon_symbol: "0", name: "Cosine", description: "cos(A)" },
        EnumItem { value: 6, value_symbol: "NODE_MATH_TANGENT", identifier: "TANGENT", icon_symbol: "0", name: "Tangent", description: "tan(A)" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 7, value_symbol: "NODE_MATH_ARCSINE", identifier: "ARCSINE", icon_symbol: "0", name: "Arcsine", description: "arcsin(A)" },
        EnumItem { value: 8, value_symbol: "NODE_MATH_ARCCOSINE", identifier: "ARCCOSINE", icon_symbol: "0", name: "Arccosine", description: "arccos(A)" },
        EnumItem { value: 9, value_symbol: "NODE_MATH_ARCTANGENT", identifier: "ARCTANGENT", icon_symbol: "0", name: "Arctangent", description: "arctan(A)" },
        EnumItem { value: 19, value_symbol: "NODE_MATH_ARCTAN2", identifier: "ARCTAN2", icon_symbol: "0", name: "Arctan2", description: "The signed angle arctan(A / B)" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 29, value_symbol: "NODE_MATH_SINH", identifier: "SINH", icon_symbol: "0", name: "Hyperbolic Sine", description: "sinh(A)" },
        EnumItem { value: 30, value_symbol: "NODE_MATH_COSH", identifier: "COSH", icon_symbol: "0", name: "Hyperbolic Cosine", description: "cosh(A)" },
        EnumItem { value: 31, value_symbol: "NODE_MATH_TANH", identifier: "TANH", icon_symbol: "0", name: "Hyperbolic Tangent", description: "tanh(A)" },
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Conversion\"), nullptr", description: "" },
        EnumItem { value: 27, value_symbol: "NODE_MATH_RADIANS", identifier: "RADIANS", icon_symbol: "0", name: "To Radians", description: "Convert from degrees to radians" },
        EnumItem { value: 28, value_symbol: "NODE_MATH_DEGREES", identifier: "DEGREES", icon_symbol: "0", name: "To Degrees", description: "Convert from radians to degrees" },
    ] },
    EnumTable { name: "rna_enum_node_boolean_math_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_BOOLEAN_MATH_AND", identifier: "AND", icon_symbol: "0", name: "And", description: "True when both inputs are true" },
        EnumItem { value: 1, value_symbol: "NODE_BOOLEAN_MATH_OR", identifier: "OR", icon_symbol: "0", name: "Or", description: "True when at least one input is true" },
        EnumItem { value: 2, value_symbol: "NODE_BOOLEAN_MATH_NOT", identifier: "NOT", icon_symbol: "0", name: "Not", description: "Opposite of the input" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 3, value_symbol: "NODE_BOOLEAN_MATH_NAND", identifier: "NAND", icon_symbol: "0", name: "Not And", description: "True when at least one input is false" },
        EnumItem { value: 4, value_symbol: "NODE_BOOLEAN_MATH_NOR", identifier: "NOR", icon_symbol: "0", name: "Nor", description: "True when both inputs are false" },
        EnumItem { value: 5, value_symbol: "NODE_BOOLEAN_MATH_XNOR", identifier: "XNOR", icon_symbol: "0", name: "Equal", description: "True when both inputs are equal (exclusive nor)" },
        EnumItem { value: 6, value_symbol: "NODE_BOOLEAN_MATH_XOR", identifier: "XOR", icon_symbol: "0", name: "Not Equal", description: "True when both inputs are different (exclusive or)" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 7, value_symbol: "NODE_BOOLEAN_MATH_IMPLY", identifier: "IMPLY", icon_symbol: "0", name: "Imply", description: "True unless the first input is true and the second is false" },
        EnumItem { value: 8, value_symbol: "NODE_BOOLEAN_MATH_NIMPLY", identifier: "NIMPLY", icon_symbol: "0", name: "Subtract", description: "True when the first input is true and the second is false (not imply)" },
    ] },
    EnumTable { name: "rna_enum_node_integer_math_items_data", defined_in: "", items: &[
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Functions\"), nullptr", description: "" },
        EnumItem { value: 0, value_symbol: "NODE_INTEGER_MATH_ADD", identifier: "ADD", icon_symbol: "0", name: "Add", description: "A + B" },
        EnumItem { value: 1, value_symbol: "NODE_INTEGER_MATH_SUBTRACT", identifier: "SUBTRACT", icon_symbol: "0", name: "Subtract", description: "A - B" },
        EnumItem { value: 2, value_symbol: "NODE_INTEGER_MATH_MULTIPLY", identifier: "MULTIPLY", icon_symbol: "0", name: "Multiply", description: "A * B" },
        EnumItem { value: 3, value_symbol: "NODE_INTEGER_MATH_DIVIDE", identifier: "DIVIDE", icon_symbol: "0", name: "Divide", description: "A / B" },
        EnumItem { value: 4, value_symbol: "NODE_INTEGER_MATH_MULTIPLY_ADD", identifier: "MULTIPLY_ADD", icon_symbol: "0", name: "Multiply Add", description: "A * B + C" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 7, value_symbol: "NODE_INTEGER_MATH_ABSOLUTE", identifier: "ABSOLUTE", icon_symbol: "0", name: "Absolute", description: "Non-negative value of A, abs(A)" },
        EnumItem { value: 12, value_symbol: "NODE_INTEGER_MATH_NEGATE", identifier: "NEGATE", icon_symbol: "0", name: "Negate", description: "-A" },
        EnumItem { value: 5, value_symbol: "NODE_INTEGER_MATH_POWER", identifier: "POWER", icon_symbol: "0", name: "Power", description: "A power B, pow(A,B)" },
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Comparison\"), nullptr", description: "" },
        EnumItem { value: 8, value_symbol: "NODE_INTEGER_MATH_MINIMUM", identifier: "MINIMUM", icon_symbol: "0", name: "Minimum", description: "The minimum value from A and B, min(A,B)" },
        EnumItem { value: 9, value_symbol: "NODE_INTEGER_MATH_MAXIMUM", identifier: "MAXIMUM", icon_symbol: "0", name: "Maximum", description: "The maximum value from A and B, max(A,B)" },
        EnumItem { value: 13, value_symbol: "NODE_INTEGER_MATH_SIGN", identifier: "SIGN", icon_symbol: "0", name: "Sign", description: "Return the sign of A, sign(A)" },
        EnumItem { value: -2, value_symbol: "RNA_ENUM_ITEM_HEADING", identifier: "", icon_symbol: "0", name: "CTX_N_(BLT_I18NCONTEXT_ID_NODETREE, \"Rounding\"), nullptr", description: "" },
        EnumItem { value: 16, value_symbol: "NODE_INTEGER_MATH_DIVIDE_ROUND", identifier: "DIVIDE_ROUND", icon_symbol: "0", name: "Divide Round", description: "Divide and round result toward zero" },
        EnumItem { value: 14, value_symbol: "NODE_INTEGER_MATH_DIVIDE_FLOOR", identifier: "DIVIDE_FLOOR", icon_symbol: "0", name: "Divide Floor", description: "Divide and floor to the largest integer smaller than or equal to the result" },
        EnumItem { value: 15, value_symbol: "NODE_INTEGER_MATH_DIVIDE_CEIL", identifier: "DIVIDE_CEIL", icon_symbol: "0", name: "Divide Ceiling", description: "Divide and ceil to the smallest integer greater than or equal to the result" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 6, value_symbol: "NODE_INTEGER_MATH_FLOORED_MODULO", identifier: "FLOORED_MODULO", icon_symbol: "0", name: "Floored Modulo", description: "Modulo that is periodic for both negative and positive operands" },
        EnumItem { value: 17, value_symbol: "NODE_INTEGER_MATH_MODULO", identifier: "MODULO", icon_symbol: "0", name: "Modulo", description: "Modulo which is the remainder of A / B" },
        EnumItem { value: -1, value_symbol: "RNA_ENUM_ITEM_SEPR", identifier: "", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 10, value_symbol: "NODE_INTEGER_MATH_GCD", identifier: "GCD", icon_symbol: "0", name: "Greatest Common Divisor", description: "The largest positive integer that divides into each of the values A and B, e.g. GCD(8,12) = 4" },
        EnumItem { value: 11, value_symbol: "NODE_INTEGER_MATH_LCM", identifier: "LCM", icon_symbol: "0", name: "Least Common Multiple", description: "The smallest positive integer that is divisible by both A and B, e.g. LCM(6,10) = 30" },
    ] },
    EnumTable { name: "rna_enum_node_compare_operation_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_COMPARE_LESS_THAN", identifier: "LESS_THAN", icon_symbol: "0", name: "Less Than", description: "True when the first input is smaller than second input" },
        EnumItem { value: 1, value_symbol: "NODE_COMPARE_LESS_EQUAL", identifier: "LESS_EQUAL", icon_symbol: "0", name: "Less Than or Equal", description: "True when the first input is smaller than the second input or equal" },
        EnumItem { value: 2, value_symbol: "NODE_COMPARE_GREATER_THAN", identifier: "GREATER_THAN", icon_symbol: "0", name: "Greater Than", description: "True when the first input is greater than the second input" },
        EnumItem { value: 3, value_symbol: "NODE_COMPARE_GREATER_EQUAL", identifier: "GREATER_EQUAL", icon_symbol: "0", name: "Greater Than or Equal", description: "True when the first input is greater than the second input or equal" },
        EnumItem { value: 4, value_symbol: "NODE_COMPARE_EQUAL", identifier: "EQUAL", icon_symbol: "0", name: "Equal", description: "True when both inputs are approximately equal" },
        EnumItem { value: 5, value_symbol: "NODE_COMPARE_NOT_EQUAL", identifier: "NOT_EQUAL", icon_symbol: "0", name: "Not Equal", description: "True when both inputs are not approximately equal" },
        EnumItem { value: 6, value_symbol: "NODE_COMPARE_COLOR_BRIGHTER", identifier: "BRIGHTER", icon_symbol: "0", name: "Brighter", description: "True when the first input is brighter" },
        EnumItem { value: 7, value_symbol: "NODE_COMPARE_COLOR_DARKER", identifier: "DARKER", icon_symbol: "0", name: "Darker", description: "True when the first input is darker" },
    ] },
    EnumTable { name: "rna_enum_node_combsep_color_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "NODE_COMBSEP_COLOR_RGB", identifier: "RGB", icon_symbol: "ICON_NONE", name: "RGB", description: "Use RGB (Red, Green, Blue) color processing" },
        EnumItem { value: 1, value_symbol: "NODE_COMBSEP_COLOR_HSV", identifier: "HSV", icon_symbol: "ICON_NONE", name: "HSV", description: "Use HSV (Hue, Saturation, Value) color processing" },
        EnumItem { value: 2, value_symbol: "NODE_COMBSEP_COLOR_HSL", identifier: "HSL", icon_symbol: "ICON_NONE", name: "HSL", description: "Use HSL (Hue, Saturation, Lightness) color processing" },
    ] },
    EnumTable { name: "rna_enum_node_geometry_mesh_circle_fill_type_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_MESH_CIRCLE_FILL_NONE", identifier: "NONE", icon_symbol: "0", name: "None", description: "" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_MESH_CIRCLE_FILL_NGON", identifier: "NGON", icon_symbol: "0", name: "N-Gon", description: "" },
        EnumItem { value: 2, value_symbol: "GEO_NODE_MESH_CIRCLE_FILL_TRIANGLE_FAN", identifier: "TRIANGLE_FAN", icon_symbol: "0", name: "Triangles", description: "" },
    ] },
    EnumTable { name: "rna_enum_geometry_nodes_gizmo_color_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_GIZMO_COLOR_PRIMARY", identifier: "PRIMARY", icon_symbol: "0", name: "Primary", description: "" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_GIZMO_COLOR_SECONDARY", identifier: "SECONDARY", icon_symbol: "0", name: "Secondary", description: "" },
        EnumItem { value: 2, value_symbol: "GEO_NODE_GIZMO_COLOR_X", identifier: "X", icon_symbol: "0", name: "X", description: "" },
        EnumItem { value: 3, value_symbol: "GEO_NODE_GIZMO_COLOR_Y", identifier: "Y", icon_symbol: "0", name: "Y", description: "" },
        EnumItem { value: 4, value_symbol: "GEO_NODE_GIZMO_COLOR_Z", identifier: "Z", icon_symbol: "0", name: "Z", description: "" },
    ] },
    EnumTable { name: "rna_enum_geometry_nodes_linear_gizmo_draw_style_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_ARROW", identifier: "ARROW", icon_symbol: "0", name: "Arrow", description: "" },
        EnumItem { value: 1, value_symbol: "GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_CROSS", identifier: "CROSS", icon_symbol: "0", name: "Cross", description: "" },
        EnumItem { value: 2, value_symbol: "GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_BOX", identifier: "BOX", icon_symbol: "0", name: "Box", description: "" },
    ] },
    EnumTable { name: "rna_enum_node_compositor_extension_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "CMP_NODE_EXTENSION_MODE_CLIP", identifier: "CLIP", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 1, value_symbol: "CMP_NODE_EXTENSION_MODE_EXTEND", identifier: "EXTEND", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 2, value_symbol: "CMP_NODE_EXTENSION_MODE_REPEAT", identifier: "REPEAT", icon_symbol: "0", name: "", description: "" },
    ] },
    EnumTable { name: "rna_enum_node_compositor_interpolation_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "CMP_NODE_INTERPOLATION_NEAREST", identifier: "NEAREST", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 1, value_symbol: "CMP_NODE_INTERPOLATION_BILINEAR", identifier: "BILINEAR", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 2, value_symbol: "CMP_NODE_INTERPOLATION_BICUBIC", identifier: "BICUBIC", icon_symbol: "0", name: "", description: "" },
        EnumItem { value: 3, value_symbol: "CMP_NODE_INTERPOLATION_ANISOTROPIC", identifier: "ANISOTROPIC", icon_symbol: "0", name: "", description: "" },
    ] },
    EnumTable { name: "prop_shader_output_target_items_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_OUTPUT_ALL", identifier: "ALL", icon_symbol: "0", name: "All", description: "Use shaders for all renderers and viewports, unless there exists a more specific output" },
        EnumItem { value: 1, value_symbol: "SHD_OUTPUT_EEVEE", identifier: "EEVEE", icon_symbol: "0", name: "EEVEE", description: "Use shaders for EEVEE renderer" },
        EnumItem { value: 2, value_symbol: "SHD_OUTPUT_CYCLES", identifier: "CYCLES", icon_symbol: "0", name: "Cycles", description: "Use shaders for Cycles renderer" },
    ] },
    EnumTable { name: "prop_image_extension_data", defined_in: "", items: &[
        EnumItem { value: 0, value_symbol: "SHD_IMAGE_EXTENSION_REPEAT", identifier: "REPEAT", icon_symbol: "0", name: "Repeat", description: "Cause the image to repeat horizontally and vertically" },
        EnumItem { value: 1, value_symbol: "SHD_IMAGE_EXTENSION_EXTEND", identifier: "EXTEND", icon_symbol: "0", name: "Extend", description: "Extend by repeating edge pixels of the image" },
        EnumItem { value: 2, value_symbol: "SHD_IMAGE_EXTENSION_CLIP", identifier: "CLIP", icon_symbol: "0", name: "Clip", description: "Clip to image size and set exterior pixels as transparent" },
        EnumItem { value: 3, value_symbol: "SHD_IMAGE_EXTENSION_MIRROR", identifier: "MIRROR", icon_symbol: "0", name: "Mirror", description: "Repeatedly flip the image horizontally and vertically" },
    ] },
    EnumTable { name: "warning_propagation_items", defined_in: "rna_def_node", items: &[
        EnumItem { value: 0, value_symbol: "NODE_WARNING_PROPAGATION_ALL", identifier: "ALL", icon_symbol: "0", name: "All Messages", description: "Propagate every info, error, and warning message upstream" },
        EnumItem { value: 3, value_symbol: "NODE_WARNING_PROPAGATION_ONLY_ERRORS_AND_WARNINGS", identifier: "ERRORS_AND_WARNINGS", icon_symbol: "0", name: "Errors and Warnings", description: "Propagate only error and warning messages upstream" },
        EnumItem { value: 2, value_symbol: "NODE_WARNING_PROPAGATION_ONLY_ERRORS", identifier: "ERRORS", icon_symbol: "0", name: "Errors", description: "Propagate only error messages upstream" },
        EnumItem { value: 1, value_symbol: "NODE_WARNING_PROPAGATION_NONE", identifier: "NONE", icon_symbol: "0", name: "None", description: "Do not propagate any messages upstream" },
    ] },
    EnumTable { name: "static_type_items", defined_in: "rna_def_nodetree", items: &[
        EnumItem { value: -2, value_symbol: "NTREE_UNDEFINED", identifier: "UNDEFINED", icon_symbol: "ICON_QUESTION", name: "Undefined", description: "Undefined type of nodes (can happen e.g. when a linked node tree goes missing)" },
        EnumItem { value: -1, value_symbol: "NTREE_CUSTOM", identifier: "CUSTOM", icon_symbol: "ICON_NONE", name: "Custom", description: "Custom nodes" },
        EnumItem { value: 0, value_symbol: "NTREE_SHADER", identifier: "SHADER", icon_symbol: "ICON_MATERIAL", name: "Shader", description: "Shader nodes" },
        EnumItem { value: 2, value_symbol: "NTREE_TEXTURE", identifier: "TEXTURE", icon_symbol: "ICON_TEXTURE", name: "Texture", description: "Texture nodes" },
        EnumItem { value: 1, value_symbol: "NTREE_COMPOSIT", identifier: "COMPOSITING", icon_symbol: "ICON_RENDERLAYERS", name: "Compositing", description: "Compositing nodes" },
        EnumItem { value: 3, value_symbol: "NTREE_GEOMETRY", identifier: "GEOMETRY", icon_symbol: "ICON_GEOMETRY_NODES", name: "Geometry", description: "Geometry nodes" },
    ] },
];
pub const STRUCT_DEFS: &[StructDef] = &[
    StructDef {
        name: "", base: None, defined_by: "",
        sdna_from: None, sdna: Some("bNode"), label: "", description: "", icon: "",
        chain: &[("sdna", "\"bNode\"")],
        properties: &[
            PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Result", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "false", update: "", funcs: "", chain: &[("default_value", "false"), ("label", "\"Result\""), ("description", "\"\""), ("function_return", "")] },
        ],
        functions: &[
            FunctionDef { identifier: "is_registered_node_type", callback: "rna_Node_is_registered_node_type", description: "True if a registered node type", chain: &[("description", "\"True if a registered node type\""), ("use_self_type", "")], params: &[
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Result", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Result\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "input_template", callback: "rna_NodeInternal_input_template", description: "Input socket template", chain: &[("description", "\"Input socket template\""), ("use_self_type", "")], params: &[
                PropertyDef { identifier: "index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: None, label: "Index", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Index\""), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("NodeInternalSocketTemplate"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeInternalSocketTemplate\""), ("rna_pointer", ""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "output_template", callback: "rna_NodeInternal_output_template", description: "Output socket template", chain: &[("description", "\"Output socket template\""), ("use_self_type", "")], params: &[
                PropertyDef { identifier: "index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: None, label: "Index", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Index\""), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("NodeInternalSocketTemplate"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeInternalSocketTemplate\""), ("rna_pointer", ""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[("add_struct_dynamic", "rna::add_struct(&RNA_blender_rna_get(), nt->idname, RNA_NodeTree)"), ("add_struct_dynamic", "rna::add_struct(&RNA_blender_rna_get(), nt->idname, basetype)"), ("add_struct_dynamic", "rna::add_struct(brna, struct_name, base_name)")],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_node_item_array_socket_item_common",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, item_update_func_ptr", funcs: "nullptr, nullptr, allocator.copy_string(name_set_func).c_str()", chain: &[("funcs", "nullptr, nullptr, allocator.copy_string(name_set_func).c_str()"), ("label", "\"Name\""), ("name_property", ""), ("update", "NC_NODE | NA_EDITED, item_update_func_ptr")] },
            PropertyDef { identifier: "socket_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Socket Type", description: "", struct_type: None, enum_items: Some("rna_enum_node_socket_data_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, item_update_func_ptr", funcs: "nullptr, nullptr, allocator.copy_string(socket_type_itemf).c_str()", chain: &[("items", "rna_enum_node_socket_data_type_items"), ("funcs", "nullptr, nullptr, allocator.copy_string(socket_type_itemf).c_str()"), ("label", "\"Socket Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, item_update_func_ptr")] },
            PropertyDef { identifier: "vector_socket_dimensions", kind: PropKind::Int, extra_args: "", sdna: Some("vector_socket_dimensions"), label: "Dimensions", description: "Dimensions of the vector socket", struct_type: None, enum_items: None, range: Some((2.0, 4.0)), soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, item_update_func_ptr", funcs: "", chain: &[("sdna", "\"vector_socket_dimensions\""), ("range", "2, 4"), ("animatable", "false"), ("label", "\"Dimensions\""), ("description", "\"Dimensions of the vector socket\""), ("update", "NC_NODE | NA_EDITED, item_update_func_ptr")] },
            PropertyDef { identifier: "color", kind: PropKind::FloatArray, extra_args: "4; PROP_COLOR_GAMMA", sdna: None, label: "Color", description: "Color of the corresponding socket type in the node editor", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "allocator.copy_string(color_get_func).c_str()", chain: &[("funcs", "allocator.copy_string(color_get_func).c_str()"), ("editable", "false"), ("label", "\"Color\""), ("description", "\"Color of the corresponding socket type in the node editor\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_node_item_array_common_functions",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "remove", callback: "", description: "Remove an item", chain: &[("description", "\"Remove an item\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Item", description: "The item to remove", struct_type: Some("item_name"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "item_name"), ("label", "\"Item\""), ("description", "\"The item to remove\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "clear", callback: "", description: "Remove all items", chain: &[("description", "\"Remove all items\""), ("use_self_id", ""), ("use_main", "")], params: &[
            ] },
            FunctionDef { identifier: "move", callback: "", description: "Move an item to another position", chain: &[("description", "\"Move an item to another position\""), ("use_self_id", ""), ("use_main", "")], params: &[
                PropertyDef { identifier: "from_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "From Index", description: "Index of the item to move", struct_type: None, enum_items: None, range: Some((0.0, 2147483647.0)), soft_range: Some((0.0, 10000.0)), default_value: "-1", update: "", funcs: "", chain: &[("label", "\"From Index\""), ("description", "\"Index of the item to move\""), ("default_value", "-1"), ("range", "0, INT_MAX"), ("soft_range", "0, 10000"), ("required", "")] },
                PropertyDef { identifier: "to_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "To Index", description: "Target index for the item", struct_type: None, enum_items: None, range: Some((0.0, 2147483647.0)), soft_range: Some((0.0, 10000.0)), default_value: "-1", update: "", funcs: "", chain: &[("label", "\"To Index\""), ("description", "\"Target index for the item\""), ("default_value", "-1"), ("range", "0, INT_MAX"), ("soft_range", "0, 10000"), ("required", "")] },
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_node_item_array_new_with_socket_and_name",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "", description: "Add an item at the end", chain: &[("description", "\"Add an item at the end\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "socket_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Socket Type", description: "Socket type of the item", struct_type: None, enum_items: Some("rna_enum_node_socket_data_type_items"), range: None, soft_range: None, default_value: "SOCK_GEOMETRY", update: "", funcs: "", chain: &[("label", "\"Socket Type\""), ("description", "\"Socket type of the item\""), ("items", "rna_enum_node_socket_data_type_items"), ("default_value", "SOCK_GEOMETRY"), ("required", "")] },
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Name\""), ("maxlength", "MAX_NAME"), ("required", "")] },
                PropertyDef { identifier: "item", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Item", description: "New item", struct_type: Some("item_name"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "item_name"), ("label", "\"Item\""), ("description", "\"New item\""), ("never_null", ""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_group_output",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "is_active_output", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_DO_OUTPUT"), label: "Active Output", description: "True if this node is used as the active group output", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, \"rna_GroupOutput_is_active_output_set\"", chain: &[("sdna", "\"flag\", NODE_DO_OUTPUT"), ("label", "\"Active Output\""), ("description", "\"True if this node is used as the active group output\""), ("funcs", "nullptr, \"rna_GroupOutput_is_active_output_set\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_group",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "node_tree", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Node Tree", description: "", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_NodeGroup_update\"", funcs: "nullptr, \"rna_NodeGroup_node_tree_set\", nullptr, \"rna_NodeGroup_node_tree_poll\"", chain: &[("sdna", "\"id\""), ("struct_type", "\"NodeTree\""), ("funcs", "nullptr, \"rna_NodeGroup_node_tree_set\", nullptr, \"rna_NodeGroup_node_tree_poll\""), ("editable", ""), ("overridable_library", ""), ("label", "\"Node Tree\""), ("update", "NC_NODE | NA_EDITED, \"rna_NodeGroup_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_custom_group",
        sdna_from: None, sdna: Some("bNode"), label: "", description: "", icon: "",
        chain: &[("label", "ui_name"), ("description", "ui_desc"), ("sdna", "\"bNode\""), ("register_funcs", "reg_func, \"rna_Node_unregister\", nullptr")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("add_struct_dynamic", "rna::add_struct(brna, struct_name, base_name)"), ("def_group", "brna, srna")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_frame",
        sdna_from: Some(("NodeFrame", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeFrame\", \"storage\""), ("translation_context", "BLT_I18NCONTEXT_ID_NODETREE")],
        properties: &[
            PropertyDef { identifier: "text", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Text", description: "", struct_type: Some("Text"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Text\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Text\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "shrink", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_FRAME_SHRINK"), label: "Shrink", description: "Shrink the frame to minimal bounding box", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"flag\", NODE_FRAME_SHRINK"), ("default_value", "true"), ("label", "\"Shrink\""), ("description", "\"Shrink the frame to minimal bounding box\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "label_size", kind: PropKind::Int, extra_args: "", sdna: Some("label_size"), label: "Label Font Size", description: "Font size to use for displaying the label", struct_type: None, enum_items: None, range: Some((8.0, 64.0)), soft_range: None, default_value: "20", update: "NC_NODE | ND_DISPLAY, \"rna_FrameNode_label_size_update\"", funcs: "", chain: &[("sdna", "\"label_size\""), ("range", "8, 64"), ("default_value", "20"), ("label", "\"Label Font Size\""), ("description", "\"Font size to use for displaying the label\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_FrameNode_label_size_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_math",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "operation", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Operation", description: "", struct_type: None, enum_items: Some("rna_enum_node_math_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_node_math_items"), ("label", "\"Operation\""), ("translation_context", "BLT_I18NCONTEXT_ID_NODETREE"), ("update", "NC_NODE | NA_EDITED, \"rna_ShaderNode_socket_update\""), ("animatable", "false")] },
            PropertyDef { identifier: "use_clamp", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2|SHD_MATH_CLAMP"), label: "Clamp", description: "Clamp result of the node to 0.0 to 1.0 range", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\", SHD_MATH_CLAMP"), ("label", "\"Clamp\""), ("description", "\"Clamp result of the node to 0.0 to 1.0 range\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_time",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "curve", kind: PropKind::Pointer, extra_args: "", sdna: Some("storage"), label: "Curve", description: "", struct_type: Some("CurveMapping"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"storage\""), ("struct_type", "\"CurveMapping\""), ("label", "\"Curve\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_rgb_curve",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mapping", kind: PropKind::Pointer, extra_args: "", sdna: Some("storage"), label: "Mapping", description: "", struct_type: Some("CurveMapping"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"storage\""), ("struct_type", "\"CurveMapping\""), ("label", "\"Mapping\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_colorramp",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "color_ramp", kind: PropKind::Pointer, extra_args: "", sdna: Some("storage"), label: "Color Ramp", description: "", struct_type: Some("ColorRamp"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"storage\""), ("struct_type", "\"ColorRamp\""), ("label", "\"Color Ramp\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_mix_rgb",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "blend_type", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Blending Mode", description: "", struct_type: None, enum_items: Some("rna_enum_ramp_blend_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_ramp_blend_items"), ("label", "\"Blending Mode\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "use_alpha", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2|SHD_MIXRGB_USE_ALPHA"), label: "Alpha", description: "Include alpha of second input in this operation", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\", SHD_MIXRGB_USE_ALPHA"), ("label", "\"Alpha\""), ("description", "\"Include alpha of second input in this operation\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "use_clamp", kind: PropKind::Bool, extra_args: "", sdna: Some("custom2|SHD_MIXRGB_CLAMP"), label: "Clamp", description: "Clamp result of the node to 0.0 to 1.0 range", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\", SHD_MIXRGB_CLAMP"), ("label", "\"Clamp\""), ("description", "\"Clamp result of the node to 0.0 to 1.0 range\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "CryptomatteEntry", base: None, defined_by: "def_cmp_cryptomatte_entry",
        sdna_from: None, sdna: Some("CryptomatteEntry"), label: "", description: "", icon: "",
        chain: &[("sdna", "\"CryptomatteEntry\"")],
        properties: &[
            PropertyDef { identifier: "encoded_hash", kind: PropKind::Float, extra_args: "", sdna: Some("encoded_hash"), label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false"), ("sdna", "\"encoded_hash\"")] },
            PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false"), ("label", "\"Name\""), ("name_property", "")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_common_zone_input",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "paired_output", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Paired Output", description: "Zone output node that this input node is paired with", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_paired_output_get\"", chain: &[("struct_type", "\"Node\""), ("editable", "false"), ("funcs", "\"rna_Node_paired_output_get\""), ("label", "\"Paired Output\""), ("description", "\"Zone output node that this input node is paired with\"")] },
        ],
        functions: &[
            FunctionDef { identifier: "pair_with_output", callback: "rna_Node_pair_with_output", description: "Pair a zone input node with an output node.", chain: &[("description", "\"Pair a zone input node with an output node.\""), ("use_self_id", ""), ("use_reports", ""), ("use_context", "")], params: &[
                PropertyDef { identifier: "output_node", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Output Node", description: "Zone output node to pair with", struct_type: Some("NodeInternal"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeInternal\""), ("label", "\"Output Node\""), ("description", "\"Zone output node to pair with\""), ("required", "")] },
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Result", description: "True if pairing the node was successful", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Result\""), ("description", "\"True if pairing the node was successful\""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_closure_input",
        sdna_from: Some(("NodeClosureInput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeClosureInput\", \"storage\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_common_zone_input", "brna, srna")],
    },
    StructDef {
        name: "NodeClosureInputItem", base: None, defined_by: "rna_def_closure_input_item",
        sdna_from: None, sdna: Some("NodeClosureInputItem"), label: "Closure Input Item", description: "", icon: "",
        chain: &[("label", "\"Closure Input Item\""), ("sdna", "\"NodeClosureInputItem\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Structure Type", description: "What kind of higher order types are expected to flow through this socket", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<ClosureInputItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<ClosureInputItemsAccessor>\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<ClosureInputItemsAccessor>\""), ("label", "\"Structure Type\""), ("description", "\"What kind of higher order types are expected to flow through this socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<ClosureInputItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"ClosureInputItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeClosureInputItems", base: None, defined_by: "rna_def_closure_input_items",
        sdna_from: None, sdna: Some("bNode"), label: "Closure Input Items", description: "", icon: "",
        chain: &[("label", "\"Closure Input Items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeClosureInputItem\", \"ClosureInputItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeClosureInputItem\", \"ClosureInputItemsAccessor\"")],
    },
    StructDef {
        name: "NodeClosureOutputItem", base: None, defined_by: "rna_def_closure_output_item",
        sdna_from: None, sdna: Some("NodeClosureOutputItem"), label: "Closure Output Item", description: "", icon: "",
        chain: &[("label", "\"Closure Output Item\""), ("sdna", "\"NodeClosureOutputItem\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Structure Type", description: "What kind of higher order types are expected to flow through this socket", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<ClosureOutputItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<ClosureOutputItemsAccessor>\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<ClosureOutputItemsAccessor>\""), ("label", "\"Structure Type\""), ("description", "\"What kind of higher order types are expected to flow through this socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<ClosureOutputItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"ClosureOutputItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeClosureOutputItems", base: None, defined_by: "rna_def_closure_output_items",
        sdna_from: None, sdna: Some("bNode"), label: "Closure Output Items", description: "", icon: "",
        chain: &[("label", "\"Closure Output Items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeClosureOutputItem\", \"ClosureOutputItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeClosureOutputItem\", \"ClosureOutputItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_closure_output",
        sdna_from: Some(("NodeClosureOutput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeClosureOutput\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "input_items", kind: PropKind::Collection, extra_args: "", sdna: Some("input_items.items|\"input_items.items_num\""), label: "", description: "", struct_type: Some("NodeClosureInputItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"input_items.items\", \"input_items.items_num\""), ("struct_type", "\"NodeClosureInputItem\""), ("srna", "\"NodeClosureInputItems\"")] },
            PropertyDef { identifier: "output_items", kind: PropKind::Collection, extra_args: "", sdna: Some("output_items.items|\"output_items.items_num\""), label: "", description: "", struct_type: Some("NodeClosureOutputItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"output_items.items\", \"output_items.items_num\""), ("struct_type", "\"NodeClosureOutputItem\""), ("srna", "\"NodeClosureOutputItems\"")] },
            PropertyDef { identifier: "active_input_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("input_items.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"input_items.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_output_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("output_items.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"output_items.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "define_signature", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_CLOSURE_FLAG_DEFINE_SIGNATURE"), label: "Define Signature", description: "This zone defines a closure signature that should be used by other nodes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", NODE_CLOSURE_FLAG_DEFINE_SIGNATURE"), ("label", "\"Define Signature\""), ("description", "\"This zone defines a closure signature that should be used by other nodes\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_closure_input_item", "brna"), ("rna_def_closure_input_items", "brna"), ("rna_def_closure_output_item", "brna"), ("rna_def_closure_output_items", "brna")],
    },
    StructDef {
        name: "NodeEvaluateClosureInputItem", base: None, defined_by: "rna_def_evaluate_closure_input_item",
        sdna_from: None, sdna: None, label: "Input Item", description: "", icon: "",
        chain: &[("label", "\"Input Item\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Structure Type", description: "What kind of higher order types are expected to flow through this socket", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<EvaluateClosureInputItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<EvaluateClosureInputItemsAccessor>\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<EvaluateClosureInputItemsAccessor>\""), ("label", "\"Structure Type\""), ("description", "\"What kind of higher order types are expected to flow through this socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<EvaluateClosureInputItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"EvaluateClosureInputItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeEvaluateClosureInputItems", base: None, defined_by: "rna_def_evaluate_closure_input_items",
        sdna_from: None, sdna: Some("bNode"), label: "Input Items", description: "", icon: "",
        chain: &[("label", "\"Input Items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeEvaluateClosureInputItem\", \"EvaluateClosureInputItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeEvaluateClosureInputItem\", \"EvaluateClosureInputItemsAccessor\"")],
    },
    StructDef {
        name: "NodeEvaluateClosureOutputItem", base: None, defined_by: "rna_def_evaluate_closure_output_item",
        sdna_from: None, sdna: None, label: "Output Item", description: "", icon: "",
        chain: &[("label", "\"Output Item\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Structure Type", description: "What kind of higher order types are expected to flow through this socket", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<EvaluateClosureOutputItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<EvaluateClosureOutputItemsAccessor>\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<EvaluateClosureOutputItemsAccessor>\""), ("label", "\"Structure Type\""), ("description", "\"What kind of higher order types are expected to flow through this socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<EvaluateClosureOutputItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"EvaluateClosureOutputItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeEvaluateClosureOutputItems", base: None, defined_by: "rna_def_evaluate_closure_output_items",
        sdna_from: None, sdna: Some("bNode"), label: "Output Items", description: "", icon: "",
        chain: &[("label", "\"Output Items\""), ("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeEvaluateClosureOutputItem\", \"EvaluateClosureOutputItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeEvaluateClosureOutputItem\", \"EvaluateClosureOutputItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_evaluate_closure",
        sdna_from: Some(("NodeEvaluateClosure", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeEvaluateClosure\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "input_items", kind: PropKind::Collection, extra_args: "", sdna: Some("input_items.items|\"input_items.items_num\""), label: "Input Items", description: "", struct_type: Some("NodeEvaluateClosureInputItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"input_items.items\", \"input_items.items_num\""), ("struct_type", "\"NodeEvaluateClosureInputItem\""), ("label", "\"Input Items\""), ("srna", "\"NodeEvaluateClosureInputItems\"")] },
            PropertyDef { identifier: "output_items", kind: PropKind::Collection, extra_args: "", sdna: Some("output_items.items|\"output_items.items_num\""), label: "Output Items", description: "", struct_type: Some("NodeEvaluateClosureOutputItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"output_items.items\", \"output_items.items_num\""), ("struct_type", "\"NodeEvaluateClosureOutputItem\""), ("label", "\"Output Items\""), ("srna", "\"NodeEvaluateClosureOutputItems\"")] },
            PropertyDef { identifier: "active_input_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("input_items.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"input_items.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "active_output_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("output_items.active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"output_items.active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "define_signature", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_EVALUATE_CLOSURE_FLAG_DEFINE_SIGNATURE"), label: "Define Signature", description: "This node defines a closure signature that should be used by other nodes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", NODE_EVALUATE_CLOSURE_FLAG_DEFINE_SIGNATURE"), ("label", "\"Define Signature\""), ("description", "\"This node defines a closure signature that should be used by other nodes\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE, \"rna_Node_update\"")] },
            PropertyDef { identifier: "closure_socket_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Closure Socket Type", description: "Built-in closure to show on the closure input", struct_type: None, enum_items: Some("rna_enum_socket_closure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("items", "rna_enum_socket_closure_type_items"), ("label", "\"Closure Socket Type\""), ("description", "\"Built-in closure to show on the closure input\""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_evaluate_closure_input_item", "brna"), ("rna_def_evaluate_closure_input_items", "brna"), ("rna_def_evaluate_closure_output_item", "brna"), ("rna_def_evaluate_closure_output_items", "brna")],
    },
    StructDef {
        name: "NodeCombineBundleItem", base: None, defined_by: "rna_def_combine_bundle_item",
        sdna_from: None, sdna: None, label: "Combine Bundle Item", description: "", icon: "",
        chain: &[("label", "\"Combine Bundle Item\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Structure Type", description: "What kind of higher order types are expected to flow through this socket", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<CombineBundleItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<CombineBundleItemsAccessor>\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<CombineBundleItemsAccessor>\""), ("label", "\"Structure Type\""), ("description", "\"What kind of higher order types are expected to flow through this socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<CombineBundleItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"CombineBundleItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeCombineBundleItems", base: None, defined_by: "rna_def_combine_bundle_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of combine bundle items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of combine bundle items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeCombineBundleItem\", \"CombineBundleItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeCombineBundleItem\", \"CombineBundleItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_combine_bundle",
        sdna_from: Some(("NodeCombineBundle", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeCombineBundle\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "bundle_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("NodeCombineBundleItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"NodeCombineBundleItem\""), ("label", "\"Items\""), ("srna", "\"NodeCombineBundleItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "define_signature", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_COMBINE_BUNDLE_FLAG_DEFINE_SIGNATURE"), label: "Define Signature", description: "This node defines a bundle signature that should be used by other nodes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", NODE_COMBINE_BUNDLE_FLAG_DEFINE_SIGNATURE"), ("label", "\"Define Signature\""), ("description", "\"This node defines a bundle signature that should be used by other nodes\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_combine_bundle_item", "brna"), ("rna_def_combine_bundle_items", "brna")],
    },
    StructDef {
        name: "NodeSeparateBundleItem", base: None, defined_by: "rna_def_separate_bundle_item",
        sdna_from: None, sdna: None, label: "Separate Bundle Item", description: "", icon: "",
        chain: &[("label", "\"Separate Bundle Item\"")],
        properties: &[
            PropertyDef { identifier: "structure_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Structure Type", description: "What kind of higher order types are expected to flow through this socket", struct_type: None, enum_items: Some("rna_enum_node_socket_structure_type_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<SeparateBundleItemsAccessor>\"", funcs: "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<SeparateBundleItemsAccessor>\"", chain: &[("items", "rna_enum_node_socket_structure_type_items"), ("funcs", "nullptr, nullptr, \"rna_Node_ItemArray_structure_type_itemf<SeparateBundleItemsAccessor>\""), ("label", "\"Structure Type\""), ("description", "\"What kind of higher order types are expected to flow through this socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_ItemArray_item_update<SeparateBundleItemsAccessor>\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_socket_item_common", "srna, \"SeparateBundleItemsAccessor\", true")],
    },
    StructDef {
        name: "NodeSeparateBundleItems", base: None, defined_by: "rna_def_separate_bundle_items",
        sdna_from: None, sdna: Some("bNode"), label: "Items", description: "Collection of separate bundle items", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "\"Items\""), ("description", "\"Collection of separate bundle items\"")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_item_array_new_with_socket_and_name", "srna, \"NodeSeparateBundleItem\", \"SeparateBundleItemsAccessor\""), ("rna_def_node_item_array_common_functions", "srna, \"NodeSeparateBundleItem\", \"SeparateBundleItemsAccessor\"")],
    },
    StructDef {
        name: "", base: None, defined_by: "def_separate_bundle",
        sdna_from: Some(("NodeSeparateBundle", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeSeparateBundle\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "bundle_items", kind: PropKind::Collection, extra_args: "", sdna: Some("items|\"items_num\""), label: "Items", description: "", struct_type: Some("NodeSeparateBundleItem"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"items\", \"items_num\""), ("struct_type", "\"NodeSeparateBundleItem\""), ("label", "\"Items\""), ("srna", "\"NodeSeparateBundleItems\"")] },
            PropertyDef { identifier: "active_index", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: Some("active_index"), label: "Active Item Index", description: "Index of the active item", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "", chain: &[("sdna", "\"active_index\""), ("label", "\"Active Item Index\""), ("description", "\"Index of the active item\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "define_signature", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_SEPARATE_BUNDLE_FLAG_DEFINE_SIGNATURE"), label: "Define Signature", description: "This node defines a bundle signature that should be used by other nodes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", NODE_SEPARATE_BUNDLE_FLAG_DEFINE_SIGNATURE"), ("label", "\"Define Signature\""), ("description", "\"This node defines a bundle signature that should be used by other nodes\""), ("animatable", "false"), ("no_deg_update", ""), ("update", "NC_NODE, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_separate_bundle_item", "brna"), ("rna_def_separate_bundle_items", "brna")],
    },
    StructDef {
        name: "ShaderNode", base: Some("NodeInternal"), defined_by: "rna_def_shader_node",
        sdna_from: None, sdna: Some("bNode"), label: "Shader Node", description: "Material shader node", icon: "",
        chain: &[("label", "\"Shader Node\""), ("description", "\"Material shader node\""), ("sdna", "\"bNode\""), ("register_funcs", "\"rna_ShaderNode_register\", \"rna_Node_unregister\", nullptr")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "CompositorNode", base: Some("NodeInternal"), defined_by: "rna_def_compositor_node",
        sdna_from: None, sdna: Some("bNode"), label: "Compositor Node", description: "", icon: "",
        chain: &[("label", "\"Compositor Node\""), ("sdna", "\"bNode\""), ("register_funcs", "\"rna_CompositorNode_register\", \"rna_Node_unregister\", nullptr")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("def_cmp_cryptomatte_entry", "brna")],
    },
    StructDef {
        name: "TextureNode", base: Some("NodeInternal"), defined_by: "rna_def_texture_node",
        sdna_from: None, sdna: Some("bNode"), label: "Texture Node", description: "", icon: "",
        chain: &[("label", "\"Texture Node\""), ("sdna", "\"bNode\""), ("register_funcs", "\"rna_TextureNode_register\", \"rna_Node_unregister\", nullptr")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "GeometryNode", base: Some("NodeInternal"), defined_by: "rna_def_geometry_node",
        sdna_from: None, sdna: Some("bNode"), label: "Geometry Node", description: "", icon: "",
        chain: &[("label", "\"Geometry Node\""), ("sdna", "\"bNode\""), ("register_funcs", "\"rna_GeometryNode_register\", \"rna_Node_unregister\", nullptr")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "FunctionNode", base: Some("NodeInternal"), defined_by: "rna_def_function_node",
        sdna_from: None, sdna: Some("bNode"), label: "Function Node", description: "", icon: "",
        chain: &[("label", "\"Function Node\""), ("sdna", "\"bNode\""), ("register_funcs", "\"rna_FunctionNode_register\", \"rna_Node_unregister\", nullptr")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_reroute",
        sdna_from: Some(("NodeReroute", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeReroute\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "socket_idname", kind: PropKind::String, extra_args: "", sdna: Some("type_idname"), label: "Type of socket", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "nullptr, nullptr, \"rna_reroute_node_socket_type_set\"", chain: &[("sdna", "\"type_idname\""), ("funcs", "nullptr, nullptr, \"rna_reroute_node_socket_type_set\""), ("label", "\"Type of socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_implicit_conversion",
        sdna_from: Some(("NodeImplicitConversion", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeImplicitConversion\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "socket_idname", kind: PropKind::String, extra_args: "", sdna: Some("type_idname"), label: "Type of socket", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "nullptr, nullptr, \"rna_implicit_conversion_node_socket_type_set\"", chain: &[("sdna", "\"type_idname\""), ("funcs", "nullptr, nullptr, \"rna_implicit_conversion_node_socket_type_set\""), ("label", "\"Type of socket\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
            PropertyDef { identifier: "data_type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Data Type", description: "", struct_type: None, enum_items: Some("rna_enum_node_socket_data_type_items"), range: None, soft_range: None, default_value: "SOCK_RGBA", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "\"rna_NodeImplicitConversion_data_type_get\", \"rna_NodeImplicitConversion_data_type_set\", \"rna_NodeImplicitConversion_data_type_itemf\"", chain: &[("items", "rna_enum_node_socket_data_type_items"), ("funcs", "\"rna_NodeImplicitConversion_data_type_get\", \"rna_NodeImplicitConversion_data_type_set\", \"rna_NodeImplicitConversion_data_type_itemf\""), ("default_value", "SOCK_RGBA"), ("label", "\"Data Type\""), ("animatable", "false"), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_comment",
        sdna_from: Some(("NodeComment", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"NodeComment\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "text", kind: PropKind::String, extra_args: "", sdna: None, label: "Text", description: "Text to show in the node", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED", funcs: "", chain: &[("label", "\"Text\""), ("description", "\"Text to show in the node\""), ("textedit_update", ""), ("update", "NC_NODE | NA_EDITED")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeInternalSocketTemplate", base: None, defined_by: "rna_def_internal_node",
        sdna_from: None, sdna: None, label: "Socket Template", description: "Type and default value of a node socket", icon: "",
        chain: &[("label", "\"Socket Template\""), ("description", "\"Type and default value of a node socket\"")],
        properties: &[
            PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "Name of the socket", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeInternalSocketTemplate_name_get\", \"rna_NodeInternalSocketTemplate_name_length\"", chain: &[("funcs", "\"rna_NodeInternalSocketTemplate_name_get\", \"rna_NodeInternalSocketTemplate_name_length\""), ("label", "\"Name\""), ("description", "\"Name of the socket\""), ("editable", "false")] },
            PropertyDef { identifier: "identifier", kind: PropKind::String, extra_args: "", sdna: None, label: "Identifier", description: "Identifier of the socket", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeInternalSocketTemplate_identifier_get\", \"rna_NodeInternalSocketTemplate_identifier_length\"", chain: &[("funcs", "\"rna_NodeInternalSocketTemplate_identifier_get\", \"rna_NodeInternalSocketTemplate_identifier_length\""), ("label", "\"Identifier\""), ("description", "\"Identifier of the socket\""), ("editable", "false")] },
            PropertyDef { identifier: "type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Type", description: "Data type of the socket", struct_type: None, enum_items: Some("rna_enum_node_socket_type_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeInternalSocketTemplate_type_get\"", chain: &[("funcs", "\"rna_NodeInternalSocketTemplate_type_get\""), ("items", "rna_enum_node_socket_type_items"), ("label", "\"Type\""), ("description", "\"Data type of the socket\""), ("editable", "false")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeInternal", base: Some("Node"), defined_by: "rna_def_internal_node",
        sdna_from: None, sdna: Some("bNode"), label: "", description: "", icon: "",
        chain: &[("sdna", "\"bNode\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "poll", callback: "rna_NodeInternal_poll", description: "If non-null output is returned, the node type can be added to the tree", chain: &[("description", "\"If non-null output is returned, the node type can be added to the tree\""), ("use_self_type", "")], params: &[
                PropertyDef { identifier: "visible", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("function_return", "")] },
                PropertyDef { identifier: "node_tree", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node Tree", description: "", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeTree\""), ("label", "\"Node Tree\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "poll_instance", callback: "rna_NodeInternal_poll_instance", description: "If non-null output is returned, the node can be added to the tree", chain: &[("description", "\"If non-null output is returned, the node can be added to the tree\"")], params: &[
                PropertyDef { identifier: "visible", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("function_return", "")] },
                PropertyDef { identifier: "node_tree", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node Tree", description: "", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeTree\""), ("label", "\"Node Tree\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "update", callback: "rna_NodeInternal_update", description: "Update on node graph topology changes (adding or removing nodes and links)", chain: &[("description", "\"Update on node graph topology changes (adding or removing nodes and links)\""), ("use_self_id", ""), ("use_main", ""), ("allow_write", "")], params: &[
            ] },
            FunctionDef { identifier: "draw_buttons", callback: "rna_NodeInternal_draw_buttons", description: "Draw node buttons", chain: &[("description", "\"Draw node buttons\""), ("use_self_id", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "layout", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Layout", description: "Layout in the UI", struct_type: Some("UILayout"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"UILayout\""), ("label", "\"Layout\""), ("description", "\"Layout in the UI\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "draw_buttons_ext", callback: "rna_NodeInternal_draw_buttons_ext", description: "Draw node buttons in the sidebar", chain: &[("description", "\"Draw node buttons in the sidebar\""), ("use_self_id", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "layout", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Layout", description: "Layout in the UI", struct_type: Some("UILayout"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"UILayout\""), ("label", "\"Layout\""), ("description", "\"Layout in the UI\""), ("never_null", ""), ("required", "")] },
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "rna_def_node_sockets_api",
        sdna_from: None, sdna: Some("bNode"), label: "", description: "Collection of Node Sockets", icon: "",
        chain: &[("sdna", "\"bNode\""), ("label", "uiname"), ("description", "\"Collection of Node Sockets\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "", description: "Add a socket to this node", chain: &[("description", "\"Add a socket to this node\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "type", kind: PropKind::String, extra_args: "", sdna: None, label: "Type", description: "Data type", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Type\""), ("description", "\"Data type\""), ("maxlength", "MAX_NAME"), ("required", "")] },
                PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Name\""), ("maxlength", "MAX_NAME"), ("required", "")] },
                PropertyDef { identifier: "identifier", kind: PropKind::String, extra_args: "", sdna: None, label: "Identifier", description: "Unique socket identifier", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Identifier\""), ("description", "\"Unique socket identifier\""), ("maxlength", "MAX_NAME")] },
                PropertyDef { identifier: "use_multi_input", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "Make the socket multi-input (valid for inputs only)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("description", "\"Make the socket multi-input (valid for inputs only)\"")] },
                PropertyDef { identifier: "socket", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "New socket", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("label", "\"\""), ("description", "\"New socket\""), ("never_null", ""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "remove", callback: "rna_Node_socket_remove", description: "Remove a socket from this node", chain: &[("description", "\"Remove a socket from this node\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "socket", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "The socket to remove", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("label", "\"\""), ("description", "\"The socket to remove\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "clear", callback: "", description: "Remove all sockets from this node", chain: &[("description", "\"Remove all sockets from this node\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
            ] },
            FunctionDef { identifier: "move", callback: "", description: "Move a socket to another position", chain: &[("description", "\"Move a socket to another position\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "from_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "From Index", description: "Index of the socket to move", struct_type: None, enum_items: None, range: Some((0.0, 2147483647.0)), soft_range: Some((0.0, 10000.0)), default_value: "-1", update: "", funcs: "", chain: &[("label", "\"From Index\""), ("description", "\"Index of the socket to move\""), ("default_value", "-1"), ("range", "0, INT_MAX"), ("soft_range", "0, 10000"), ("required", "")] },
                PropertyDef { identifier: "to_index", kind: PropKind::Int, extra_args: "", sdna: None, label: "To Index", description: "Target index for the socket", struct_type: None, enum_items: None, range: Some((0.0, 2147483647.0)), soft_range: Some((0.0, 10000.0)), default_value: "-1", update: "", funcs: "", chain: &[("label", "\"To Index\""), ("description", "\"Target index for the socket\""), ("default_value", "-1"), ("range", "0, INT_MAX"), ("soft_range", "0, 10000"), ("required", "")] },
            ] },
        ],
        helper_calls: &[("add_struct_dynamic", "rna::add_struct(brna, structtype)")],
    },
    StructDef {
        name: "NodePanelState", base: None, defined_by: "rna_def_node_panel_state",
        sdna_from: None, sdna: Some("bNodePanelState"), label: "Node Panel State", description: "Expansion state of a panel in a node", icon: "",
        chain: &[("sdna", "\"bNodePanelState\""), ("label", "\"Node Panel State\""), ("description", "\"Expansion state of a panel in a node\"")],
        properties: &[
            PropertyDef { identifier: "identifier", kind: PropKind::Int, extra_args: "", sdna: Some("identifier"), label: "Identifier", description: "Unique identifier matching the panel's persistent_uid", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"identifier\""), ("editable", "false"), ("label", "\"Identifier\""), ("description", "\"Unique identifier matching the panel's persistent_uid\"")] },
            PropertyDef { identifier: "is_collapsed", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_PANEL_COLLAPSED"), label: "Is Collapsed", description: "Whether the panel is collapsed", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"flag\", NODE_PANEL_COLLAPSED"), ("label", "\"Is Collapsed\""), ("description", "\"Whether the panel is collapsed\""), ("no_deg_update", ""), ("update", "NC_NODE | ND_DISPLAY")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "Node", base: None, defined_by: "rna_def_node",
        sdna_from: None, sdna: Some("bNode"), label: "Node", description: "Node in a node tree", icon: "ICON_NODE",
        chain: &[("label", "\"Node\""), ("description", "\"Node in a node tree\""), ("sdna", "\"bNode\""), ("icon", "ICON_NODE"), ("refine_func", "\"rna_Node_refine\""), ("path_func", "\"rna_Node_path\""), ("register_funcs", "\"rna_Node_register\", \"rna_Node_unregister\", nullptr"), ("idprops_func", "\"rna_Node_idprops\""), ("system_idprops_func", "\"rna_Node_system_idprops\"")],
        properties: &[
            PropertyDef { identifier: "type", kind: PropKind::String, extra_args: "", sdna: None, label: "Type", description: "Legacy unique node type identifier, redundant with bl_idname property", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_node_type_get\", \"rna_node_type_length\"", chain: &[("funcs", "\"rna_node_type_get\", \"rna_node_type_length\""), ("editable", "false"), ("label", "\"Type\""), ("description", "\"Legacy unique node type identifier, redundant with bl_idname property\"")] },
            PropertyDef { identifier: "location", kind: PropKind::FloatArray, extra_args: "2; PROP_XYZ", sdna: None, label: "Location", description: "Location of the node within its parent frame", struct_type: None, enum_items: None, range: Some((-1000000.0, 1000000.0)), soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "\"rna_Node_location_get\", \"rna_Node_location_set\"", chain: &[("funcs", "\"rna_Node_location_get\", \"rna_Node_location_set\""), ("range", "-1000000.0f, 1000000.0f"), ("label", "\"Location\""), ("description", "\"Location of the node within its parent frame\""), ("update", "NC_NODE, \"rna_Node_update\"")] },
            PropertyDef { identifier: "location_absolute", kind: PropKind::FloatArray, extra_args: "2; PROP_XYZ", sdna: Some("location"), label: "Absolute Location", description: "Location of the node in the entire canvas", struct_type: None, enum_items: None, range: Some((-1000000.0, 1000000.0)), soft_range: None, default_value: "", update: "NC_NODE, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"location\""), ("range", "-1000000.0f, 1000000.0f"), ("label", "\"Absolute Location\""), ("description", "\"Location of the node in the entire canvas\""), ("update", "NC_NODE, \"rna_Node_update\"")] },
            PropertyDef { identifier: "width", kind: PropKind::Float, extra_args: "PROP_XYZ", sdna: Some("width"), label: "Width", description: "Width of the node", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "nullptr, nullptr, \"rna_Node_width_range\"", chain: &[("sdna", "\"width\""), ("funcs", "nullptr, nullptr, \"rna_Node_width_range\""), ("label", "\"Width\""), ("description", "\"Width of the node\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "height", kind: PropKind::Float, extra_args: "PROP_XYZ", sdna: Some("height"), label: "Height", description: "Height of the node. This property holds true data only under certain circumstances, e.g. for a Frame node after the node graph was displayed. For most types of nodes, the displayed height is based on the node's contents and not reflected in this property.", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "nullptr, nullptr, \"rna_Node_height_range\"", chain: &[("sdna", "\"height\""), ("funcs", "nullptr, nullptr, \"rna_Node_height_range\""), ("label", "\"Height\""), ("description", "\"Height of the node. This property holds true data only under certain circumstances, \" \"e.g. for a Frame node after the node graph was displayed. For most types of nodes, \" \"the displayed height is based on the node's contents and not reflected in this \" \"property.\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "dimensions", kind: PropKind::FloatArray, extra_args: "2; PROP_XYZ_LENGTH", sdna: None, label: "Dimensions", description: "Absolute bounding box dimensions of the node after it was displayed", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_dimensions_get\"", chain: &[("funcs", "\"rna_Node_dimensions_get\""), ("label", "\"Dimensions\""), ("description", "\"Absolute bounding box dimensions of the node after it was displayed\""), ("editable", "false")] },
            PropertyDef { identifier: "name", kind: PropKind::String, extra_args: "", sdna: None, label: "Name", description: "Unique node identifier", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, nullptr, \"rna_Node_name_set\"", chain: &[("label", "\"Name\""), ("description", "\"Unique node identifier\""), ("name_property", ""), ("funcs", "nullptr, nullptr, \"rna_Node_name_set\""), ("editable_func", "\"rna_ID_owner_editable_if_in_bmain\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "label", kind: PropKind::String, extra_args: "", sdna: Some("label"), label: "Label", description: "Optional custom node label", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"label\""), ("label", "\"Label\""), ("description", "\"Optional custom node label\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "inputs", kind: PropKind::Collection, extra_args: "", sdna: Some("inputs"), label: "Inputs", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_NodeInputs_lookup_string\"", chain: &[("sdna", "\"inputs\""), ("funcs", "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_NodeInputs_lookup_string\""), ("struct_type", "\"NodeSocket\""), ("overridable_library", ""), ("label", "\"Inputs\""), ("hide_from_ui_workaround", "")] },
            PropertyDef { identifier: "outputs", kind: PropKind::Collection, extra_args: "", sdna: Some("outputs"), label: "Outputs", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_NodeOutputs_lookup_string\"", chain: &[("sdna", "\"outputs\""), ("funcs", "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_NodeOutputs_lookup_string\""), ("struct_type", "\"NodeSocket\""), ("overridable_library", ""), ("label", "\"Outputs\""), ("hide_from_ui_workaround", "")] },
            PropertyDef { identifier: "panel_states", kind: PropKind::Collection, extra_args: "", sdna: Some("panel_states_array|\"num_panel_states\""), label: "Panel States", description: "Expansion state of each panel in the node", struct_type: Some("NodePanelState"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"panel_states_array\", \"num_panel_states\""), ("struct_type", "\"NodePanelState\""), ("editable", "false"), ("label", "\"Panel States\""), ("description", "\"Expansion state of each panel in the node\"")] },
            PropertyDef { identifier: "internal_links", kind: PropKind::Collection, extra_args: "", sdna: None, label: "Internal Links", description: "Internal input-to-output connections for muting", struct_type: Some("NodeInternalLink"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_internal_links_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\"", chain: &[("funcs", "\"rna_Node_internal_links_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\""), ("struct_type", "\"NodeInternalLink\""), ("label", "\"Internal Links\""), ("description", "\"Internal input-to-output connections for muting\"")] },
            PropertyDef { identifier: "parent", kind: PropKind::Pointer, extra_args: "", sdna: Some("parent"), label: "Parent", description: "Parent this node is attached to, e.g. a Frame node", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "nullptr, \"rna_Node_parent_set\", nullptr, \"rna_Node_parent_poll\"", chain: &[("sdna", "\"parent\""), ("funcs", "nullptr, \"rna_Node_parent_set\", nullptr, \"rna_Node_parent_poll\""), ("editable", ""), ("no_ownership", ""), ("override_no_comparison", ""), ("struct_type", "\"Node\""), ("label", "\"Parent\""), ("description", "\"Parent this node is attached to, e.g. a Frame node\"")] },
            PropertyDef { identifier: "warning_propagation", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Warning Propagation", description: "The kinds of messages that should be propagated from this node to the parent group node", struct_type: None, enum_items: Some("warning_propagation_items"), range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("items", "warning_propagation_items"), ("label", "\"Warning Propagation\""), ("description", "\"The kinds of messages that should be propagated from this node to the parent group \" \"node\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "use_custom_color", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_CUSTOM_COLOR"), label: "Custom Color", description: "Use custom color for the node", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"flag\", NODE_CUSTOM_COLOR"), ("animatable", "false"), ("label", "\"Custom Color\""), ("description", "\"Use custom color for the node\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "color", kind: PropKind::FloatArray, extra_args: "3; PROP_COLOR_GAMMA", sdna: None, label: "Color", description: "Custom color of the node body", struct_type: None, enum_items: None, range: Some((0.0, 1.0)), soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("range", "0.0f, 1.0f"), ("label", "\"Color\""), ("description", "\"Custom color of the node body\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "color_tag", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Color Tag", description: "Node header color tag", struct_type: None, enum_items: Some("rna_enum_node_color_tag_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_color_tag_get\"", chain: &[("items", "rna_enum_node_color_tag_items"), ("funcs", "\"rna_Node_color_tag_get\""), ("label", "\"Color Tag\""), ("description", "\"Node header color tag\""), ("editable", "false")] },
            PropertyDef { identifier: "select", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|SELECT"), label: "Select", description: "Node selection state", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_SELECTED", funcs: "nullptr, \"rna_Node_select_set\"", chain: &[("sdna", "\"flag\", SELECT"), ("funcs", "nullptr, \"rna_Node_select_set\""), ("label", "\"Select\""), ("description", "\"Node selection state\""), ("update", "NC_NODE | NA_SELECTED")] },
            PropertyDef { identifier: "show_options", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_OPTIONS"), label: "Show Options", description: "Whether the node options are visible, e.g. the selected data-block of a node group node", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"flag\", NODE_OPTIONS"), ("label", "\"Show Options\""), ("description", "\"Whether the node options are visible, e.g. the selected data-block of a node group \" \"node\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "show_preview", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_PREVIEW"), label: "Show Preview", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"flag\", NODE_PREVIEW"), ("label", "\"Show Preview\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "hide", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_COLLAPSED"), label: "Collapse", description: "Node collapsed state", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY", funcs: "", chain: &[("sdna", "\"flag\", NODE_COLLAPSED"), ("label", "\"Collapse\""), ("description", "\"Node collapsed state\""), ("update", "NC_NODE | ND_DISPLAY")] },
            PropertyDef { identifier: "mute", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_MUTED"), label: "Mute", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "nullptr, \"rna_Node_mute_set\"", chain: &[("sdna", "\"flag\", NODE_MUTED"), ("funcs", "nullptr, \"rna_Node_mute_set\""), ("animatable", "false"), ("label", "\"Mute\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "show_texture", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_ACTIVE_TEXTURE"), label: "Show Texture", description: "Display node in viewport textured shading mode", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "\"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"flag\", NODE_ACTIVE_TEXTURE"), ("label", "\"Show Texture\""), ("description", "\"Display node in viewport textured shading mode\""), ("update", "\"rna_Node_update\"")] },
            PropertyDef { identifier: "bl_idname", kind: PropKind::String, extra_args: "", sdna: None, label: "ID Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_bl_idname_get\", \"rna_Node_bl_idname_length\", \"rna_Node_bl_idname_set\"", chain: &[("funcs", "\"rna_Node_bl_idname_get\", \"rna_Node_bl_idname_length\", \"rna_Node_bl_idname_set\""), ("registerable", ""), ("label", "\"ID Name\"")] },
            PropertyDef { identifier: "bl_label", kind: PropKind::String, extra_args: "", sdna: None, label: "Label", description: "The node label", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_bl_label_get\", \"rna_Node_bl_label_length\", \"rna_Node_bl_label_set\"", chain: &[("funcs", "\"rna_Node_bl_label_get\", \"rna_Node_bl_label_length\", \"rna_Node_bl_label_set\""), ("registerable", ""), ("label", "\"Label\""), ("description", "\"The node label\"")] },
            PropertyDef { identifier: "bl_description", kind: PropKind::String, extra_args: "PROP_TRANSLATION", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_Node_bl_description_get\", \"rna_Node_bl_description_length\", \"rna_Node_bl_description_set\"", chain: &[("funcs", "\"rna_Node_bl_description_get\", \"rna_Node_bl_description_length\", \"rna_Node_bl_description_set\""), ("registerable_optional", "")] },
            PropertyDef { identifier: "bl_icon", kind: PropKind::Enum, extra_args: "", sdna: Some("typeinfo->ui_icon"), label: "Icon", description: "The node icon", struct_type: None, enum_items: Some("rna_enum_icon_items"), range: None, soft_range: None, default_value: "ICON_NODE", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->ui_icon\""), ("items", "rna_enum_icon_items"), ("default_value", "ICON_NODE"), ("registerable_optional", ""), ("label", "\"Icon\""), ("description", "\"The node icon\"")] },
            PropertyDef { identifier: "bl_static_type", kind: PropKind::String, extra_args: "", sdna: None, label: "Static Type", description: "Legacy unique node type identifier, redundant with bl_idname property", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_node_type_get\", \"rna_node_type_length\"", chain: &[("funcs", "\"rna_node_type_get\", \"rna_node_type_length\""), ("editable", "false"), ("label", "\"Static Type\""), ("description", "\"Legacy unique node type identifier, redundant with bl_idname property\"")] },
            PropertyDef { identifier: "bl_width_default", kind: PropKind::Float, extra_args: "PROP_UNSIGNED", sdna: Some("typeinfo->default_width"), label: "Default Width", description: "Default width of the node when it is created", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->default_width\""), ("registerable_optional", ""), ("label", "\"Default Width\""), ("description", "\"Default width of the node when it is created\"")] },
            PropertyDef { identifier: "bl_width_min", kind: PropKind::Float, extra_args: "PROP_UNSIGNED", sdna: Some("typeinfo->minwidth"), label: "Minimum Width", description: "When changing the node's size, it has at least this width", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->minwidth\""), ("registerable_optional", ""), ("label", "\"Minimum Width\""), ("description", "\"When changing the node's size, it has at least this width\"")] },
            PropertyDef { identifier: "bl_width_max", kind: PropKind::Float, extra_args: "PROP_UNSIGNED", sdna: Some("typeinfo->maxwidth"), label: "Maximum Width", description: "When changing the node's size, it can have at most this width", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->maxwidth\""), ("registerable_optional", ""), ("label", "\"Maximum Width\""), ("description", "\"When changing the node's size, it can have at most this width\"")] },
            PropertyDef { identifier: "bl_height_default", kind: PropKind::Float, extra_args: "PROP_UNSIGNED", sdna: Some("typeinfo->height"), label: "Default Height", description: "Default height of the node when it is created (mostly unused, see Height)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->height\""), ("registerable_optional", ""), ("label", "\"Default Height\""), ("description", "\"Default height of the node when it is created (mostly unused, see Height)\"")] },
            PropertyDef { identifier: "bl_height_min", kind: PropKind::Float, extra_args: "PROP_UNSIGNED", sdna: Some("typeinfo->minheight"), label: "Minimum Height", description: "When changing the node's size, it has at least this height (mostly unused, see Height)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->minheight\""), ("registerable_optional", ""), ("label", "\"Minimum Height\""), ("description", "\"When changing the node's size, it has at least this height (mostly unused, see \" \"Height)\"")] },
            PropertyDef { identifier: "bl_height_max", kind: PropKind::Float, extra_args: "PROP_UNSIGNED", sdna: Some("typeinfo->maxheight"), label: "Maximum Height", description: "When changing the node's size, it can have at most this height (mostly unused, see Height)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->maxheight\""), ("registerable_optional", ""), ("label", "\"Maximum Height\""), ("description", "\"When changing the node's size, it can have at most this height \" \"(mostly unused, see Height)\"")] },
        ],
        functions: &[
            FunctionDef { identifier: "socket_value_update", callback: "rna_Node_socket_value_update", description: "Update after property changes", chain: &[("description", "\"Update after property changes\""), ("use_self_id", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "is_registered_node_type", callback: "rna_Node_is_registered_node_type", description: "True if a registered node type", chain: &[("description", "\"True if a registered node type\""), ("use_self_type", "")], params: &[
                PropertyDef { identifier: "result", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Result", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Result\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "poll", callback: "", description: "If non-null output is returned, the node type can be added to the tree", chain: &[("description", "\"If non-null output is returned, the node type can be added to the tree\""), ("no_self", ""), ("registerable", "")], params: &[
                PropertyDef { identifier: "visible", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("function_return", "")] },
                PropertyDef { identifier: "node_tree", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node Tree", description: "", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeTree\""), ("label", "\"Node Tree\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "poll_instance", callback: "", description: "If non-null output is returned, the node can be added to the tree", chain: &[("description", "\"If non-null output is returned, the node can be added to the tree\""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "visible", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("function_return", "")] },
                PropertyDef { identifier: "node_tree", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node Tree", description: "", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeTree\""), ("label", "\"Node Tree\""), ("required", "")] },
            ] },
            FunctionDef { identifier: "update", callback: "", description: "Update on node graph topology changes (adding or removing nodes and links)", chain: &[("description", "\"Update on node graph topology changes (adding or removing nodes and links)\""), ("use_self_id", ""), ("registerable_optional", ""), ("allow_write", "")], params: &[
            ] },
            FunctionDef { identifier: "insert_link", callback: "", description: "Handle creation of a link to or from the node", chain: &[("description", "\"Handle creation of a link to or from the node\""), ("use_self_id", ""), ("registerable_optional", ""), ("allow_write", "")], params: &[
                PropertyDef { identifier: "link", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Link", description: "Node link that will be inserted", struct_type: Some("NodeLink"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeLink\""), ("label", "\"Link\""), ("description", "\"Node link that will be inserted\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "init", callback: "", description: "Initialize a new instance of this node", chain: &[("description", "\"Initialize a new instance of this node\""), ("registerable_optional", ""), ("allow_write", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "copy", callback: "", description: "Initialize a new instance of this node from an existing node", chain: &[("description", "\"Initialize a new instance of this node from an existing node\""), ("registerable_optional", ""), ("allow_write", "")], params: &[
                PropertyDef { identifier: "node", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node", description: "Existing node to copy", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Node\""), ("label", "\"Node\""), ("description", "\"Existing node to copy\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "free", callback: "", description: "Clean up node on removal", chain: &[("description", "\"Clean up node on removal\""), ("registerable_optional", ""), ("allow_write", "")], params: &[
            ] },
            FunctionDef { identifier: "draw_buttons", callback: "", description: "Draw node buttons", chain: &[("description", "\"Draw node buttons\""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "layout", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Layout", description: "Layout in the UI", struct_type: Some("UILayout"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"UILayout\""), ("label", "\"Layout\""), ("description", "\"Layout in the UI\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "draw_buttons_ext", callback: "", description: "Draw node buttons in the sidebar", chain: &[("description", "\"Draw node buttons in the sidebar\""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "layout", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Layout", description: "Layout in the UI", struct_type: Some("UILayout"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"UILayout\""), ("label", "\"Layout\""), ("description", "\"Layout in the UI\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "draw_label", callback: "", description: "Returns a dynamic label string", chain: &[("description", "\"Returns a dynamic label string\""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "label", kind: PropKind::String, extra_args: "", sdna: None, label: "Label", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Label\""), ("buffer", "MAX_NAME"), ("function_output", "")] },
            ] },
            FunctionDef { identifier: "debug_zone_body_lazy_function_graph", callback: "rna_NodeTree_debug_zone_body_lazy_function_graph", description: "Get the internal lazy-function graph for the body of this zone", chain: &[("description", "\"Get the internal lazy-function graph for the body of this zone\""), ("use_self_id", ""), ("use_context", "")], params: &[
                PropertyDef { identifier: "dot_graph", kind: PropKind::String, extra_args: "", sdna: None, label: "Dot Graph", description: "Graph in dot format", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Dot Graph\""), ("description", "\"Graph in dot format\""), ("maxlength", "INT32_MAX"), ("allocated", ""), ("never_null", "false"), ("function_output", "")] },
            ] },
            FunctionDef { identifier: "debug_zone_lazy_function_graph", callback: "rna_NodeTree_debug_zone_lazy_function_graph", description: "Get the internal lazy-function graph for this zone", chain: &[("description", "\"Get the internal lazy-function graph for this zone\""), ("use_self_id", ""), ("use_context", "")], params: &[
                PropertyDef { identifier: "dot_graph", kind: PropKind::String, extra_args: "", sdna: None, label: "Dot Graph", description: "Graph in dot format", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Dot Graph\""), ("description", "\"Graph in dot format\""), ("maxlength", "INT32_MAX"), ("allocated", ""), ("never_null", "false"), ("function_output", "")] },
            ] },
        ],
        helper_calls: &[("rna_def_node_sockets_api", "brna, prop, SOCK_IN"), ("rna_def_node_sockets_api", "brna, prop, SOCK_OUT")],
    },
    StructDef {
        name: "NodeInternalLink", base: None, defined_by: "rna_def_node_internal_link",
        sdna_from: None, sdna: None, label: "Node Internal Link", description: "Internal link used by muted nodes to connect input to output sockets", icon: "",
        chain: &[("label", "\"Node Internal Link\""), ("description", "\"Internal link used by muted nodes to connect input to output sockets\"")],
        properties: &[
            PropertyDef { identifier: "from_socket", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "From Socket", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeInternalLink_from_socket_get\"", chain: &[("struct_type", "\"NodeSocket\""), ("editable", "false"), ("no_ownership", ""), ("override_no_comparison", ""), ("funcs", "\"rna_NodeInternalLink_from_socket_get\""), ("label", "\"From Socket\"")] },
            PropertyDef { identifier: "to_socket", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "To Socket", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeInternalLink_to_socket_get\"", chain: &[("struct_type", "\"NodeSocket\""), ("editable", "false"), ("no_ownership", ""), ("override_no_comparison", ""), ("funcs", "\"rna_NodeInternalLink_to_socket_get\""), ("label", "\"To Socket\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeLink", base: None, defined_by: "rna_def_node_link",
        sdna_from: None, sdna: Some("bNodeLink"), label: "NodeLink", description: "Link between nodes in a node tree", icon: "ICON_NODE",
        chain: &[("label", "\"NodeLink\""), ("description", "\"Link between nodes in a node tree\""), ("sdna", "\"bNodeLink\""), ("icon", "ICON_NODE")],
        properties: &[
            PropertyDef { identifier: "is_valid", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_LINK_VALID"), label: "Valid", description: "Link is valid", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED", funcs: "", chain: &[("sdna", "\"flag\", NODE_LINK_VALID"), ("label", "\"Valid\""), ("description", "\"Link is valid\""), ("update", "NC_NODE | NA_EDITED")] },
            PropertyDef { identifier: "is_muted", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NODE_LINK_MUTED"), label: "Muted", description: "Link is muted and can be ignored", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED", funcs: "", chain: &[("sdna", "\"flag\", NODE_LINK_MUTED"), ("label", "\"Muted\""), ("description", "\"Link is muted and can be ignored\""), ("update", "NC_NODE | NA_EDITED")] },
            PropertyDef { identifier: "from_node", kind: PropKind::Pointer, extra_args: "", sdna: Some("fromnode"), label: "From node", description: "", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"fromnode\""), ("struct_type", "\"Node\""), ("editable", "false"), ("no_ownership", ""), ("override_no_comparison", ""), ("label", "\"From node\"")] },
            PropertyDef { identifier: "to_node", kind: PropKind::Pointer, extra_args: "", sdna: Some("tonode"), label: "To node", description: "", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"tonode\""), ("struct_type", "\"Node\""), ("editable", "false"), ("no_ownership", ""), ("override_no_comparison", ""), ("label", "\"To node\"")] },
            PropertyDef { identifier: "from_socket", kind: PropKind::Pointer, extra_args: "", sdna: Some("fromsock"), label: "From socket", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"fromsock\""), ("struct_type", "\"NodeSocket\""), ("editable", "false"), ("no_ownership", ""), ("override_no_comparison", ""), ("label", "\"From socket\"")] },
            PropertyDef { identifier: "to_socket", kind: PropKind::Pointer, extra_args: "", sdna: Some("tosock"), label: "To socket", description: "", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"tosock\""), ("struct_type", "\"NodeSocket\""), ("editable", "false"), ("no_ownership", ""), ("override_no_comparison", ""), ("label", "\"To socket\"")] },
            PropertyDef { identifier: "is_hidden", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Is Hidden", description: "Link is hidden due to invisible sockets", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeLink_is_hidden_get\"", chain: &[("funcs", "\"rna_NodeLink_is_hidden_get\""), ("editable", "false"), ("override_no_comparison", ""), ("label", "\"Is Hidden\""), ("description", "\"Link is hidden due to invisible sockets\"")] },
            PropertyDef { identifier: "multi_input_sort_id", kind: PropKind::Int, extra_args: "PROP_UNSIGNED", sdna: None, label: "Multi Input Sort ID", description: "Used to sort multiple links coming into the same input. The highest ID is at the top.", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false"), ("label", "\"Multi Input Sort ID\""), ("description", "\"Used to sort multiple links coming into the same input. The highest ID is at the top.\"")] },
        ],
        functions: &[
            FunctionDef { identifier: "swap_multi_input_sort_id", callback: "rna_NodeLink_swap_multi_input_sort_id", description: "Swap the order of two links connected to the same multi-input socket", chain: &[("description", "\"Swap the order of two links connected to the same multi-input socket\""), ("use_self_id", ""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "other", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Other", description: "The other link. Must link to the same multi-input socket.", struct_type: Some("NodeLink"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeLink\""), ("label", "\"Other\""), ("description", "\"The other link. Must link to the same multi-input socket.\""), ("never_null", ""), ("required", "")] },
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "Nodes", base: None, defined_by: "rna_def_nodetree_nodes_api",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Nodes", description: "Collection of Nodes", icon: "",
        chain: &[("sdna", "\"bNodeTree\""), ("label", "\"Nodes\""), ("description", "\"Collection of Nodes\"")],
        properties: &[
            PropertyDef { identifier: "active", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Active Node", description: "Active node in this tree", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_SCENE | ND_OB_ACTIVE, \"rna_NodeTree_update\"", funcs: "\"rna_NodeTree_active_node_get\", \"rna_NodeTree_active_node_set\"", chain: &[("struct_type", "\"Node\""), ("funcs", "\"rna_NodeTree_active_node_get\", \"rna_NodeTree_active_node_set\""), ("editable", ""), ("never_unlink", ""), ("label", "\"Active Node\""), ("description", "\"Active node in this tree\""), ("update", "NC_SCENE | ND_OB_ACTIVE, \"rna_NodeTree_update\"")] },
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "rna_NodeTree_node_new", description: "Add a node to this node tree", chain: &[("description", "\"Add a node to this node tree\""), ("use_context", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "type", kind: PropKind::String, extra_args: "", sdna: None, label: "Type", description: "Type of node to add (Warning: should be same as node.bl_idname, not node.type!)", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Type\""), ("description", "\"Type of node to add (Warning: should be same as node.bl_idname, not node.type!)\""), ("maxlength", "MAX_NAME"), ("required", "")] },
                PropertyDef { identifier: "node", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "New node", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Node\""), ("label", "\"\""), ("description", "\"New node\""), ("never_null", ""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "remove", callback: "rna_NodeTree_node_remove", description: "Remove a node from this node tree", chain: &[("description", "\"Remove a node from this node tree\""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "node", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "The node to remove", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Node\""), ("label", "\"\""), ("description", "\"The node to remove\""), ("never_null", ""), ("required", ""), ("rna_pointer_ref", "")] },
            ] },
            FunctionDef { identifier: "clear", callback: "rna_NodeTree_node_clear", description: "Remove all nodes from this node tree", chain: &[("description", "\"Remove all nodes from this node tree\""), ("use_main", ""), ("use_reports", "")], params: &[
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeLinks", base: None, defined_by: "rna_def_nodetree_link_api",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Node Links", description: "Collection of Node Links", icon: "",
        chain: &[("sdna", "\"bNodeTree\""), ("label", "\"Node Links\""), ("description", "\"Collection of Node Links\"")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "new", callback: "rna_NodeTree_link_new", description: "Add a node link to this node tree", chain: &[("description", "\"Add a node link to this node tree\""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "input", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "The input socket", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("label", "\"\""), ("description", "\"The input socket\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "output", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "The output socket", struct_type: Some("NodeSocket"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeSocket\""), ("label", "\"\""), ("description", "\"The output socket\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "verify_limits", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Verify Limits", description: "Remove existing links if connection limit is exceeded", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "", funcs: "", chain: &[("label", "\"Verify Limits\""), ("description", "\"Remove existing links if connection limit is exceeded\""), ("default_value", "true")] },
                PropertyDef { identifier: "handle_dynamic_sockets", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Handle Dynamic Sockets", description: "Handle node specific features like virtual sockets", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Handle Dynamic Sockets\""), ("description", "\"Handle node specific features like virtual sockets\"")] },
                PropertyDef { identifier: "link", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "New node link", struct_type: Some("NodeLink"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeLink\""), ("label", "\"\""), ("description", "\"New node link\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "remove", callback: "rna_NodeTree_link_remove", description: "remove a node link from the node tree", chain: &[("description", "\"remove a node link from the node tree\""), ("use_main", ""), ("use_reports", "")], params: &[
                PropertyDef { identifier: "link", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "The node link to remove", struct_type: Some("NodeLink"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeLink\""), ("label", "\"\""), ("description", "\"The node link to remove\""), ("never_null", ""), ("required", ""), ("rna_pointer_ref", "")] },
            ] },
            FunctionDef { identifier: "clear", callback: "rna_NodeTree_link_clear", description: "remove all node links from the node tree", chain: &[("description", "\"remove all node links from the node tree\""), ("use_main", ""), ("use_reports", "")], params: &[
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "NodeTree", base: Some("ID"), defined_by: "rna_def_nodetree",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Node Tree", description: "Node tree consisting of linked nodes used for shading, textures and compositing", icon: "ICON_NODETREE",
        chain: &[("label", "\"Node Tree\""), ("description", "\"Node tree consisting of linked nodes used for shading, textures and compositing\""), ("sdna", "\"bNodeTree\""), ("icon", "ICON_NODETREE"), ("refine_func", "\"rna_NodeTree_refine\""), ("register_funcs", "\"rna_NodeTree_register\", \"rna_NodeTree_unregister\", nullptr")],
        properties: &[
            PropertyDef { identifier: "color_tag", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Color Tag", description: "Color tag of the node group which influences the header color", struct_type: None, enum_items: Some("rna_enum_node_color_tag_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "nullptr, nullptr, \"rna_NodeTree_color_tag_itemf\"", chain: &[("items", "rna_enum_node_color_tag_items"), ("funcs", "nullptr, nullptr, \"rna_NodeTree_color_tag_itemf\""), ("label", "\"Color Tag\""), ("description", "\"Color tag of the node group which influences the header color\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "default_group_node_width", kind: PropKind::Int, extra_args: "", sdna: None, label: "Default Group Node Width", description: "The width for newly created group nodes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "bke::NodeWidth::Default", update: "NC_NODE", funcs: "", chain: &[("default_value", "bke::NodeWidth::Default"), ("range", "bke::NodeWidth::GroupMin, bke::NodeWidth::DefaultMax"), ("label", "\"Default Group Node Width\""), ("description", "\"The width for newly created group nodes\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "view_center", kind: PropKind::FloatArray, extra_args: "2; PROP_XYZ", sdna: Some("view_center"), label: "View Center", description: "The current location (offset) of the view for this Node Tree", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"view_center\""), ("label", "\"View Center\""), ("description", "\"The current location (offset) of the view for this Node Tree\""), ("editable", "false")] },
            PropertyDef { identifier: "description", kind: PropKind::String, extra_args: "", sdna: None, label: "Description", description: "Description of the node tree", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "", chain: &[("label", "\"Description\""), ("description", "\"Description of the node tree\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "nodes", kind: PropKind::Collection, extra_args: "", sdna: Some("nodes"), label: "Nodes", description: "", struct_type: Some("Node"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"nodes\""), ("struct_type", "\"Node\""), ("overridable_library", ""), ("label", "\"Nodes\"")] },
            PropertyDef { identifier: "links", kind: PropKind::Collection, extra_args: "", sdna: Some("links"), label: "Links", description: "", struct_type: Some("NodeLink"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("sdna", "\"links\""), ("struct_type", "\"NodeLink\""), ("label", "\"Links\"")] },
            PropertyDef { identifier: "annotation", kind: PropKind::Pointer, extra_args: "", sdna: Some("gpd"), label: "Annotation", description: "Annotation data", struct_type: Some("Annotation"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE", funcs: "nullptr, nullptr, nullptr, \"rna_GPencil_datablocks_annotations_poll\"", chain: &[("sdna", "\"gpd\""), ("struct_type", "\"Annotation\""), ("funcs", "nullptr, nullptr, nullptr, \"rna_GPencil_datablocks_annotations_poll\""), ("editable", ""), ("id_refcount", ""), ("overridable_library", ""), ("label", "\"Annotation\""), ("description", "\"Annotation data\""), ("update", "NC_NODE")] },
            PropertyDef { identifier: "type", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Type", description: "Node Tree type (deprecated, bl_idname is the actual node tree type identifier)", struct_type: None, enum_items: Some("static_type_items"), range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("editable", "false"), ("items", "static_type_items"), ("label", "\"Type\""), ("description", "\"Node Tree type (deprecated, bl_idname is the actual node tree type identifier)\"")] },
            PropertyDef { identifier: "interface", kind: PropKind::Pointer, extra_args: "", sdna: Some("tree_interface"), label: "Interface", description: "Interface declaration for this node tree", struct_type: Some("NodeTreeInterface"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("never_null", ""), ("sdna", "\"tree_interface\""), ("struct_type", "\"NodeTreeInterface\""), ("editable", "false"), ("label", "\"Interface\""), ("description", "\"Interface declaration for this node tree\"")] },
            PropertyDef { identifier: "bl_idname", kind: PropKind::String, extra_args: "", sdna: None, label: "ID Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeTree_bl_idname_get\", \"rna_NodeTree_bl_idname_length\", \"rna_NodeTree_bl_idname_set\"", chain: &[("funcs", "\"rna_NodeTree_bl_idname_get\", \"rna_NodeTree_bl_idname_length\", \"rna_NodeTree_bl_idname_set\""), ("registerable", ""), ("label", "\"ID Name\"")] },
            PropertyDef { identifier: "bl_label", kind: PropKind::String, extra_args: "", sdna: None, label: "Label", description: "The node tree label", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeTree_bl_label_get\", \"rna_NodeTree_bl_label_length\", \"rna_NodeTree_bl_label_set\"", chain: &[("funcs", "\"rna_NodeTree_bl_label_get\", \"rna_NodeTree_bl_label_length\", \"rna_NodeTree_bl_label_set\""), ("registerable", ""), ("label", "\"Label\""), ("description", "\"The node tree label\"")] },
            PropertyDef { identifier: "bl_description", kind: PropKind::String, extra_args: "PROP_TRANSLATION", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "\"rna_NodeTree_bl_description_get\", \"rna_NodeTree_bl_description_length\", \"rna_NodeTree_bl_description_set\"", chain: &[("funcs", "\"rna_NodeTree_bl_description_get\", \"rna_NodeTree_bl_description_length\", \"rna_NodeTree_bl_description_set\""), ("registerable_optional", "")] },
            PropertyDef { identifier: "bl_icon", kind: PropKind::Enum, extra_args: "", sdna: Some("typeinfo->ui_icon"), label: "Icon", description: "The node tree icon", struct_type: None, enum_items: Some("rna_enum_icon_items"), range: None, soft_range: None, default_value: "ICON_NODETREE", update: "", funcs: "", chain: &[("sdna", "\"typeinfo->ui_icon\""), ("items", "rna_enum_icon_items"), ("default_value", "ICON_NODETREE"), ("registerable", ""), ("label", "\"Icon\""), ("description", "\"The node tree icon\"")] },
            PropertyDef { identifier: "bl_use_group_interface", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Use Group Interface", description: "Determines the visibility of some UI elements related to node groups", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "true", update: "", funcs: "", chain: &[("sdna_negative", "\"typeinfo->no_group_interface\", 1"), ("default_value", "true"), ("registerable_optional", ""), ("label", "\"Use Group Interface\""), ("description", "\"Determines the visibility of some UI elements related to node groups\"")] },
        ],
        functions: &[
            FunctionDef { identifier: "interface_update", callback: "rna_NodeTree_interface_update", description: "Updated node group interface", chain: &[("description", "\"Updated node group interface\"")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
            ] },
            FunctionDef { identifier: "contains_tree", callback: "rna_NodeTree_contains_tree", description: "Check if the node tree contains another. Used to avoid creating recursive node groups.", chain: &[("description", "\"Check if the node tree contains another. Used to avoid creating recursive node groups.\"")], params: &[
                PropertyDef { identifier: "sub_tree", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node Tree", description: "Node tree for recursive check", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeTree\""), ("label", "\"Node Tree\""), ("description", "\"Node tree for recursive check\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "contained", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("function_return", "")] },
            ] },
            FunctionDef { identifier: "poll", callback: "", description: "Check visibility in the editor", chain: &[("description", "\"Check visibility in the editor\""), ("no_self", ""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "visible", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "update", callback: "", description: "Update on editor changes", chain: &[("description", "\"Update on editor changes\""), ("registerable_optional", ""), ("allow_write", "")], params: &[
            ] },
            FunctionDef { identifier: "get_from_context", callback: "", description: "Get a node tree from the context", chain: &[("description", "\"Get a node tree from the context\""), ("no_self", ""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "context", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "", description: "", struct_type: Some("Context"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"Context\""), ("label", "\"\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "result_1", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node Tree", description: "Active node tree from context", struct_type: Some("NodeTree"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"NodeTree\""), ("label", "\"Node Tree\""), ("description", "\"Active node tree from context\""), ("function_output", "")] },
                PropertyDef { identifier: "result_2", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Owner ID", description: "ID data-block that owns the node tree", struct_type: Some("ID"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ID\""), ("label", "\"Owner ID\""), ("description", "\"ID data-block that owns the node tree\""), ("function_output", "")] },
                PropertyDef { identifier: "result_3", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "From ID", description: "Original ID data-block selected from the context", struct_type: Some("ID"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ID\""), ("label", "\"From ID\""), ("description", "\"Original ID data-block selected from the context\""), ("function_output", "")] },
            ] },
            FunctionDef { identifier: "valid_socket_type", callback: "", description: "Check if the socket type is valid for the node tree", chain: &[("description", "\"Check if the socket type is valid for the node tree\""), ("no_self", ""), ("registerable_optional", "")], params: &[
                PropertyDef { identifier: "idname", kind: PropKind::String, extra_args: "", sdna: None, label: "Socket Type", description: "Identifier of the socket type", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "NodeSocket", update: "", funcs: "", chain: &[("label", "\"Socket Type\""), ("description", "\"Identifier of the socket type\""), ("buffer", "MAX_NAME"), ("default_value", "\"NodeSocket\""), ("never_null", ""), ("required", "")] },
                PropertyDef { identifier: "valid", kind: PropKind::Bool, extra_args: "", sdna: None, label: "", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"\""), ("function_return", "")] },
            ] },
            FunctionDef { identifier: "debug_lazy_function_graph", callback: "rna_NodeTree_debug_lazy_function_graph", description: "Get the internal lazy-function graph for this node tree", chain: &[("description", "\"Get the internal lazy-function graph for this node tree\""), ("use_context", "")], params: &[
                PropertyDef { identifier: "dot_graph", kind: PropKind::String, extra_args: "", sdna: None, label: "Dot Graph", description: "Graph in dot format", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("label", "\"Dot Graph\""), ("description", "\"Graph in dot format\""), ("maxlength", "INT32_MAX"), ("allocated", ""), ("never_null", "false"), ("function_output", "")] },
            ] },
        ],
        helper_calls: &[("rna_def_animdata_common", "srna"), ("rna_def_nodetree_nodes_api", "brna, prop"), ("rna_def_nodetree_link_api", "brna, prop")],
    },
    StructDef {
        name: "CompositorNodeTree", base: Some("NodeTree"), defined_by: "rna_def_composite_nodetree",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Compositor Node Tree", description: "Node tree consisting of linked nodes used for compositing", icon: "ICON_RENDERLAYERS",
        chain: &[("label", "\"Compositor Node Tree\""), ("description", "\"Node tree consisting of linked nodes used for compositing\""), ("sdna", "\"bNodeTree\""), ("icon", "ICON_RENDERLAYERS")],
        properties: &[
            PropertyDef { identifier: "use_viewer_border", kind: PropKind::Bool, extra_args: "", sdna: Some("flag|NTREE_VIEWER_BORDER"), label: "Viewer Region", description: "Unused but kept for compatibility reasons. Use boundaries for viewer nodes and composite backdrop", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update\"", funcs: "", chain: &[("sdna", "\"flag\", NTREE_VIEWER_BORDER"), ("label", "\"Viewer Region\""), ("description", "\"Unused but kept for compatibility reasons. Use boundaries for viewer \" \"nodes and composite backdrop\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update\"")] },
            PropertyDef { identifier: "is_strip_modifier", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Strip Modifier", description: "The node group is used as a sequencer strip modifier", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_CompositorNodeTree_is_strip_modifier_get\", \"rna_CompositorNodeTree_is_strip_modifier_set\"", chain: &[("animatable", "false"), ("label", "\"Strip Modifier\""), ("description", "\"The node group is used as a sequencer strip modifier\""), ("funcs", "\"rna_CompositorNodeTree_is_strip_modifier_get\", \"rna_CompositorNodeTree_is_strip_modifier_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "allow_usage_in_scene_compositor_effect", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Scene Effect", description: "The node group can be used as a scene compositor effect", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_CompositorNodeTree_allow_usage_in_scene_compositor_effect_get\", \"rna_CompositorNodeTree_allow_usage_in_scene_compositor_effect_set\"", chain: &[("animatable", "false"), ("label", "\"Scene Effect\""), ("description", "\"The node group can be used as a scene compositor effect\""), ("funcs", "\"rna_CompositorNodeTree_allow_usage_in_scene_compositor_effect_get\", \"rna_CompositorNodeTree_allow_usage_in_scene_compositor_effect_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "ShaderNodeTree", base: Some("NodeTree"), defined_by: "rna_def_shader_nodetree",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Shader Node Tree", description: "Node tree consisting of linked nodes used for materials (and other shading data-blocks)", icon: "ICON_MATERIAL",
        chain: &[("label", "\"Shader Node Tree\""), ("description", "\"Node tree consisting of linked nodes used for materials (and other shading \" \"data-blocks)\""), ("sdna", "\"bNodeTree\""), ("icon", "ICON_MATERIAL")],
        properties: &[
        ],
        functions: &[
            FunctionDef { identifier: "get_output_node", callback: "ntreeShaderOutputNode", description: "Return active shader output node for the specified target", chain: &[("description", "\"Return active shader output node for the specified target\"")], params: &[
                PropertyDef { identifier: "target", kind: PropKind::Enum, extra_args: "", sdna: None, label: "Target", description: "", struct_type: None, enum_items: Some("prop_shader_output_target_items"), range: None, soft_range: None, default_value: "SHD_OUTPUT_ALL", update: "", funcs: "", chain: &[("label", "\"Target\""), ("items", "prop_shader_output_target_items"), ("default_value", "SHD_OUTPUT_ALL"), ("required", "")] },
                PropertyDef { identifier: "node", kind: PropKind::Pointer, extra_args: "", sdna: None, label: "Node", description: "", struct_type: Some("ShaderNode"), enum_items: None, range: None, soft_range: None, default_value: "", update: "", funcs: "", chain: &[("struct_type", "\"ShaderNode\""), ("label", "\"Node\""), ("function_return", "")] },
            ] },
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "TextureNodeTree", base: Some("NodeTree"), defined_by: "rna_def_texture_nodetree",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Texture Node Tree", description: "Node tree consisting of linked nodes used for textures", icon: "ICON_TEXTURE",
        chain: &[("label", "\"Texture Node Tree\""), ("description", "\"Node tree consisting of linked nodes used for textures\""), ("sdna", "\"bNodeTree\""), ("icon", "ICON_TEXTURE")],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "GeometryNodeTree", base: Some("NodeTree"), defined_by: "rna_def_geometry_nodetree",
        sdna_from: None, sdna: Some("bNodeTree"), label: "Geometry Node Tree", description: "Node tree consisting of linked nodes used for geometries", icon: "ICON_NODETREE",
        chain: &[("label", "\"Geometry Node Tree\""), ("description", "\"Node tree consisting of linked nodes used for geometries\""), ("sdna", "\"bNodeTree\""), ("icon", "ICON_NODETREE")],
        properties: &[
            PropertyDef { identifier: "is_tool", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Tool", description: "The node group is used as a tool", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_tool_get\", \"rna_GeometryNodeTree_is_tool_set\"", chain: &[("animatable", "false"), ("label", "\"Tool\""), ("description", "\"The node group is used as a tool\""), ("funcs", "\"rna_GeometryNodeTree_is_tool_get\", \"rna_GeometryNodeTree_is_tool_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "node_tool_idname", kind: PropKind::String, extra_args: "", sdna: None, label: "Node Tool Identifier", description: "Unique operator identifier for the node tool", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_node_tool_idname_get\", \"rna_GeometryNodeTree_node_tool_idname_length\", \"rna_GeometryNodeTree_node_tool_idname_set\"", chain: &[("animatable", "false"), ("label", "\"Node Tool Identifier\""), ("description", "\"Unique operator identifier for the node tool\""), ("funcs", "\"rna_GeometryNodeTree_node_tool_idname_get\", \"rna_GeometryNodeTree_node_tool_idname_length\", \"rna_GeometryNodeTree_node_tool_idname_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_modifier", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Modifier", description: "The node group is used as a geometry modifier", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_modifier_get\", \"rna_GeometryNodeTree_is_modifier_set\"", chain: &[("animatable", "false"), ("label", "\"Modifier\""), ("description", "\"The node group is used as a geometry modifier\""), ("funcs", "\"rna_GeometryNodeTree_is_modifier_get\", \"rna_GeometryNodeTree_is_modifier_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_mode_object", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Edit", description: "The node group is used in object mode", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_mode_object_get\", \"rna_GeometryNodeTree_is_mode_object_set\"", chain: &[("animatable", "false"), ("label", "\"Edit\""), ("description", "\"The node group is used in object mode\""), ("funcs", "\"rna_GeometryNodeTree_is_mode_object_get\", \"rna_GeometryNodeTree_is_mode_object_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_mode_edit", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Edit", description: "The node group is used in edit mode", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_mode_edit_get\", \"rna_GeometryNodeTree_is_mode_edit_set\"", chain: &[("animatable", "false"), ("label", "\"Edit\""), ("description", "\"The node group is used in edit mode\""), ("funcs", "\"rna_GeometryNodeTree_is_mode_edit_get\", \"rna_GeometryNodeTree_is_mode_edit_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_mode_sculpt", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Sculpt", description: "The node group is used in sculpt mode", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_mode_sculpt_get\", \"rna_GeometryNodeTree_is_mode_sculpt_set\"", chain: &[("animatable", "false"), ("label", "\"Sculpt\""), ("description", "\"The node group is used in sculpt mode\""), ("funcs", "\"rna_GeometryNodeTree_is_mode_sculpt_get\", \"rna_GeometryNodeTree_is_mode_sculpt_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_mode_paint", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Paint", description: "The node group is used in paint mode", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_mode_paint_get\", \"rna_GeometryNodeTree_is_mode_paint_set\"", chain: &[("animatable", "false"), ("label", "\"Paint\""), ("description", "\"The node group is used in paint mode\""), ("funcs", "\"rna_GeometryNodeTree_is_mode_paint_get\", \"rna_GeometryNodeTree_is_mode_paint_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_type_mesh", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Mesh", description: "The node group is used for meshes", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_type_mesh_get\", \"rna_GeometryNodeTree_is_type_mesh_set\"", chain: &[("animatable", "false"), ("label", "\"Mesh\""), ("description", "\"The node group is used for meshes\""), ("funcs", "\"rna_GeometryNodeTree_is_type_mesh_get\", \"rna_GeometryNodeTree_is_type_mesh_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_type_curve", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Curves", description: "The node group is used for curves", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_type_curve_get\", \"rna_GeometryNodeTree_is_type_curve_set\"", chain: &[("animatable", "false"), ("label", "\"Curves\""), ("description", "\"The node group is used for curves\""), ("funcs", "\"rna_GeometryNodeTree_is_type_curve_get\", \"rna_GeometryNodeTree_is_type_curve_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_type_pointcloud", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Point Cloud", description: "The node group is used for point clouds", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_type_pointcloud_get\", \"rna_GeometryNodeTree_is_type_pointcloud_set\"", chain: &[("animatable", "false"), ("label", "\"Point Cloud\""), ("description", "\"The node group is used for point clouds\""), ("funcs", "\"rna_GeometryNodeTree_is_type_pointcloud_get\", \"rna_GeometryNodeTree_is_type_pointcloud_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "use_wait_for_click", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Wait for Click", description: "Wait for mouse click input before running the operator from a menu", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_use_wait_for_click_get\", \"rna_GeometryNodeTree_use_wait_for_click_set\"", chain: &[("animatable", "false"), ("label", "\"Wait for Click\""), ("description", "\"Wait for mouse click input before running the operator from a menu\""), ("funcs", "\"rna_GeometryNodeTree_use_wait_for_click_get\", \"rna_GeometryNodeTree_use_wait_for_click_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "is_type_grease_pencil", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Grease Pencil", description: "The node group is used for Grease Pencil", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"", funcs: "\"rna_GeometryNodeTree_is_type_grease_pencil_get\", \"rna_GeometryNodeTree_is_type_grease_pencil_set\"", chain: &[("animatable", "false"), ("label", "\"Grease Pencil\""), ("description", "\"The node group is used for Grease Pencil\""), ("funcs", "\"rna_GeometryNodeTree_is_type_grease_pencil_get\", \"rna_GeometryNodeTree_is_type_grease_pencil_set\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update_asset\"")] },
            PropertyDef { identifier: "show_modifier_manage_panel", kind: PropKind::Bool, extra_args: "", sdna: None, label: "Show Manage Panel", description: "Turn on the option to display the manage panel when creating a modifier", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update\"", funcs: "\"rna_GeometryNodeTree_modifier_manage_panel_get\", \"rna_GeometryNodeTree_modifier_manage_panel_set\"", chain: &[("funcs", "\"rna_GeometryNodeTree_modifier_manage_panel_get\", \"rna_GeometryNodeTree_modifier_manage_panel_set\""), ("sdna_negative", "\"flag\""), ("animatable", "false"), ("label", "\"Show Manage Panel\""), ("description", "\"Turn on the option to display the manage panel when creating a modifier\""), ("update", "NC_NODE | ND_DISPLAY, \"rna_NodeTree_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "RNA_def_nodetree",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
        ],
        functions: &[
        ],
        helper_calls: &[("rna_def_node_panel_state", "brna"), ("rna_def_node", "brna"), ("rna_def_node_internal_link", "brna"), ("rna_def_node_link", "brna"), ("rna_def_internal_node", "brna"), ("rna_def_shader_node", "brna"), ("rna_def_compositor_node", "brna"), ("rna_def_texture_node", "brna"), ("rna_def_geometry_node", "brna"), ("rna_def_function_node", "brna"), ("rna_def_nodetree", "brna"), ("rna_def_composite_nodetree", "brna"), ("rna_def_shader_nodetree", "brna"), ("rna_def_texture_nodetree", "brna"), ("rna_def_geometry_nodetree", "brna"), ("rna_def_nodes", "brna"), ("def_custom_group", "brna, \"ShaderNodeCustomGroup\", \"ShaderNode\", \"Shader Custom Group\", \"Custom Shader Group Node for Python nodes\", \"rna_ShaderNodeCustomGroup_register\""), ("def_custom_group", "brna, \"CompositorNodeCustomGroup\", \"CompositorNode\", \"Compositor Custom Group\", \"Custom Compositor Group Node for Python nodes\", \"rna_CompositorNodeCustomGroup_register\""), ("def_custom_group", "brna, \"NodeCustomGroup\", \"Node\", \"Custom Group\", \"Base node type for custom registered node group types\", \"rna_NodeCustomGroup_register\""), ("def_custom_group", "brna, \"GeometryNodeCustomGroup\", \"GeometryNode\", \"Geometry Custom Group\", \"Custom Geometry Group Node for Python nodes\", \"rna_GeometryNodeCustomGroup_register\"")],
    },
];
pub const REGISTRATIONS: &[Registration] = &[
    Registration { base: "NodeInternal", struct_name: "NodeFrame", define_fn: Some("def_frame") },
    Registration { base: "NodeInternal", struct_name: "NodeGroup", define_fn: Some("def_group") },
    Registration { base: "NodeInternal", struct_name: "NodeGroupInput", define_fn: Some("def_group_input") },
    Registration { base: "NodeInternal", struct_name: "NodeGroupOutput", define_fn: Some("def_group_output") },
    Registration { base: "NodeInternal", struct_name: "NodeReroute", define_fn: Some("def_reroute") },
    Registration { base: "NodeInternal", struct_name: "NodeImplicitConversion", define_fn: Some("def_implicit_conversion") },
    Registration { base: "NodeInternal", struct_name: "NodeComment", define_fn: Some("def_comment") },
    Registration { base: "NodeInternal", struct_name: "NodeClosureInput", define_fn: Some("def_closure_input") },
    Registration { base: "NodeInternal", struct_name: "NodeClosureOutput", define_fn: Some("def_closure_output") },
    Registration { base: "NodeInternal", struct_name: "NodeCombineBundle", define_fn: Some("def_combine_bundle") },
    Registration { base: "NodeInternal", struct_name: "NodeEnableOutput", define_fn: None },
    Registration { base: "NodeInternal", struct_name: "NodeEvaluateClosure", define_fn: Some("def_evaluate_closure") },
    Registration { base: "NodeInternal", struct_name: "NodeGetBundleItem", define_fn: None },
    Registration { base: "NodeInternal", struct_name: "NodeGetNestedBundlePaths", define_fn: None },
    Registration { base: "NodeInternal", struct_name: "NodeJoinBundle", define_fn: None },
    Registration { base: "NodeInternal", struct_name: "NodeSeparateBundle", define_fn: Some("def_separate_bundle") },
    Registration { base: "NodeInternal", struct_name: "NodeStoreBundleItem", define_fn: None },
    Registration { base: "ShaderNode", struct_name: "ShaderNodeCustomGroup", define_fn: Some("def_custom_group") },
    Registration { base: "CompositorNode", struct_name: "CompositorNodeCustomGroup", define_fn: Some("def_custom_group") },
    Registration { base: "Node", struct_name: "NodeCustomGroup", define_fn: Some("def_custom_group") },
    Registration { base: "GeometryNode", struct_name: "GeometryNodeCustomGroup", define_fn: Some("def_custom_group") },
];

// ---------------------------------------------------------------------------
// Runtime callbacks, ported over local stand-in types. Python class
// validation/callbacks, lazy-function debug graphs and depsgraph tagging
// need the real runtime; the registry, tree/node/link/socket manipulation
// and accessor logic here are the file's own.
// ---------------------------------------------------------------------------

pub mod ntree_type {
    pub const SHADER: i32 = 0;
    pub const COMPOSIT: i32 = 1;
    pub const TEXTURE: i32 = 2;
    pub const GEOMETRY: i32 = 3;
    pub const CUSTOM: i32 = -1;
}
pub mod node_legacy {
    pub const CUSTOM: i32 = -1;
    pub const UNDEFINED: i32 = -2;
    pub const FRAME: i32 = 5;
    pub const CUSTOM_GROUP: i32 = 9;
    pub const SH_TEX_IMAGE: i32 = 143;
    pub const SH_TEX_ENVIRONMENT: i32 = 157;
    pub const SH_SCRIPT: i32 = 171;
    pub const CMP_OUTPUT_FILE: i32 = 223;
    pub const SH_MAP_RANGE: i32 = 702;
    pub const SH_MIX: i32 = 713;
}
pub const NODE_DO_OUTPUT: i32 = 64;
pub const NODE_MUTED: i32 = 512;
pub const NODE_SELECT: i32 = 1;
pub const NODE_CLASS_OUTPUT: i32 = 1;
pub const SOCK_IN: i32 = 1;
pub const SOCK_OUT: i32 = 2;
pub const SOCK_HIDDEN: i32 = 2;
pub const SOCK_MULTI_INPUT: i32 = 2048;
pub const SOCK_CUSTOM: i32 = -1;
pub const NODE_VIEWER_SHORTCUT_NONE: i32 = 0;
/// DNA idname/name buffers are 64 bytes including the terminator.
pub const IDNAME_MAX: usize = 64;

/// NodeColorTag values (BKE_node.hh).
pub mod color_tag {
    pub const NONE: i64 = 0;
    pub const ATTRIBUTE: i64 = 1;
    pub const DISTORT: i64 = 4;
    pub const FILTER: i64 = 5;
    pub const GEOMETRY: i64 = 6;
    pub const MATTE: i64 = 8;
    pub const SCRIPT: i64 = 10;
    pub const SHADER: i64 = 11;
    pub const PATTERN: i64 = 14;
    pub const INTERFACE: i64 = 15;
    pub const GROUP: i64 = 16;
}

/// Color-tag item callback: some tags only appear in matching tree types,
/// pattern/interface/group never appear in the menu.
pub fn color_tag_items(items: &[EnumItem], tree_type: i32) -> Vec<EnumItem> {
    filter_enum_items(items, |item| match item.value {
        color_tag::ATTRIBUTE | color_tag::GEOMETRY => tree_type == ntree_type::GEOMETRY,
        color_tag::SHADER | color_tag::SCRIPT => tree_type == ntree_type::SHADER,
        color_tag::DISTORT | color_tag::FILTER | color_tag::MATTE => {
            tree_type == ntree_type::COMPOSIT
        }
        color_tag::PATTERN | color_tag::INTERFACE | color_tag::GROUP => false,
        _ => true,
    })
}

/// A registered node/tree/socket type as the runtime sees it.
#[derive(Clone, Debug, Default)]
pub struct TypeInfo {
    pub idname: String,
    pub ui_name: String,
    pub ui_description: String,
    pub ui_icon: i32,
    pub type_legacy: i32,
    pub enum_name_legacy: Option<String>,
    pub nclass: i32,
    pub no_muting: bool,
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub default_width: f32,
    pub height: f32,
    /// True when an RNA struct exists for the type (rna_ext.srna).
    pub has_rna_struct: bool,
    /// True for Python-registered types (rna_ext.data present).
    pub has_python_data: bool,
    /// Which optional callbacks the class defined, in registration order.
    pub have_function: Vec<bool>,
}

impl TypeInfo {
    pub fn is_builtin(&self) -> bool {
        !self.has_python_data
    }
    pub fn is_registered_node_type(&self) -> bool {
        self.has_rna_struct
    }
    /// Legacy `type` string: CUSTOM / CUSTOM GROUP / UNDEFINED, else the
    /// legacy enum name, else the idname.
    pub fn legacy_type(&self) -> String {
        match self.type_legacy {
            node_legacy::CUSTOM => "CUSTOM".to_owned(),
            node_legacy::CUSTOM_GROUP => "CUSTOM GROUP".to_owned(),
            node_legacy::UNDEFINED => "UNDEFINED".to_owned(),
            _ => self.enum_name_legacy.clone().unwrap_or_else(|| self.idname.clone()),
        }
    }
    // bl_idname / bl_label / bl_description get+length+set triples.
    pub fn bl_idname(&self) -> &str {
        &self.idname
    }
    pub fn set_bl_idname(&mut self, value: &str) {
        self.idname = value.to_owned();
    }
    pub fn bl_label(&self) -> &str {
        &self.ui_name
    }
    pub fn set_bl_label(&mut self, value: &str) {
        self.ui_name = value.to_owned();
    }
    pub fn bl_description(&self) -> &str {
        &self.ui_description
    }
    pub fn set_bl_description(&mut self, value: &str) {
        self.ui_description = value.to_owned();
    }
    /// Size sanitize from node registration.
    pub fn sanitize_sizes(&mut self) {
        if self.max_width < self.min_width {
            self.max_width = self.min_width;
        }
        if self.max_height < self.min_height {
            self.max_height = self.min_height;
        }
        self.default_width = self.default_width.clamp(self.min_width, self.max_width);
        self.height = self.height.clamp(self.min_height, self.max_height);
    }
    pub fn width_range(&self) -> (f32, f32, f32, f32) {
        (self.min_width, self.max_width, self.min_width, self.max_width)
    }
    pub fn height_range(&self) -> (f32, f32, f32, f32) {
        (self.min_height, self.max_height, self.min_height, self.max_height)
    }
}

/// Registry of types, standing in for the global node/tree/socket type lists.
#[derive(Clone, Debug, Default)]
pub struct TypeRegistry {
    pub tree_types: Vec<TypeInfo>,
    pub socket_types: Vec<SocketTypeInfo>,
    pub node_types: Vec<TypeInfo>,
    /// idname alias -> real idname.
    pub aliases: Vec<(String, String)>,
    pub events: Vec<&'static str>,
}

#[derive(Clone, Debug, Default)]
pub struct SocketTypeInfo {
    pub idname: String,
    pub base_type: i32,
    pub subtype: i32,
    pub label: String,
    pub description: String,
    pub icon: i32,
}

impl TypeRegistry {
    pub fn tree_idname_to_enum(&self, idname: &str) -> i32 {
        self.tree_types
            .iter()
            .position(|nt| nt.idname == idname)
            .map_or(-1, |i| i as i32)
    }
    pub fn tree_type_from_enum(&self, value: i32) -> Option<&TypeInfo> {
        if value < 0 {
            None
        } else {
            self.tree_types.get(value as usize)
        }
    }
    pub fn tree_type_items(&self, poll: impl Fn(&TypeInfo) -> bool) -> Vec<EnumItem> {
        self.tree_types
            .iter()
            .enumerate()
            .filter(|(_, nt)| poll(nt))
            .map(|(i, _)| EnumItem {
                value: i as i64,
                value_symbol: "",
                identifier: "",
                icon_symbol: "",
                name: "",
                description: "",
            })
            .collect()
    }
    /// Socket idname to enum: custom sockets use their own index, regular
    /// ones the index of their base type; unknown idnames give -1.
    pub fn socket_idname_to_enum(&self, idname: &str) -> i32 {
        let Some(socket_type) = self.socket_types.iter().find(|st| st.idname == idname) else {
            return -1;
        };
        if socket_type.base_type == SOCK_CUSTOM {
            return self
                .socket_types
                .iter()
                .position(|st| st.idname == idname)
                .map_or(-1, |i| i as i32);
        }
        self.socket_types
            .iter()
            .position(|st| st.base_type == socket_type.base_type && st.subtype == 0)
            .map_or(-1, |i| i as i32)
    }
    pub fn socket_type_from_enum(&self, value: i32) -> Option<&SocketTypeInfo> {
        if value < 0 {
            None
        } else {
            self.socket_types.get(value as usize)
        }
    }
    pub fn find_node_type(&self, idname: &str) -> Option<&TypeInfo> {
        self.node_types.iter().find(|nt| nt.idname == idname)
    }
    pub fn resolve_alias<'a>(&'a self, idname: &'a str) -> &'a str {
        self.aliases
            .iter()
            .find(|(alias, _)| alias == idname)
            .map_or(idname, |(_, real)| real.as_str())
    }

    /// Node class registration (rna_Node_register_base): validates the
    /// identifier length, refuses to shadow builtins, unregisters a previous
    /// Python type with the same idname, then sanitizes sizes.
    pub fn register_node_type(
        &mut self,
        identifier: &str,
        mut new_type: TypeInfo,
    ) -> Result<usize, String> {
        if identifier.len() >= IDNAME_MAX {
            return Err(format!(
                "Registering node class: '{identifier}' is too long, maximum length is {IDNAME_MAX}"
            ));
        }
        if let Some(existing) = self.node_types.iter().position(|nt| nt.idname == new_type.idname)
        {
            if self.node_types[existing].is_builtin() {
                return Err(format!(
                    "Registering node class: '{identifier}', bl_idname '{}' is a builtin node",
                    new_type.idname
                ));
            }
            self.events.push("unregister_previous");
            self.node_types.remove(existing);
        }
        new_type.has_rna_struct = true;
        new_type.has_python_data = true;
        new_type.sanitize_sizes();
        self.node_types.push(new_type);
        self.events.push("notifier_node_edited");
        Ok(self.node_types.len() - 1)
    }

    /// Unregister: builtins and unknown types refuse.
    pub fn unregister_node_type(&mut self, idname: &str) -> bool {
        let Some(index) = self.node_types.iter().position(|nt| nt.idname == idname) else {
            return false;
        };
        if self.node_types[index].is_builtin() {
            return false;
        }
        self.node_types.remove(index);
        self.events.push("notifier_node_edited");
        true
    }

    /// Node-tree class registration: same length rule; a previous type with
    /// the same idname is unregistered first (no builtin refusal here).
    pub fn register_tree_type(
        &mut self,
        identifier: &str,
        mut new_type: TypeInfo,
    ) -> Result<usize, String> {
        if identifier.len() >= IDNAME_MAX {
            return Err(format!(
                "Registering node tree class: '{identifier}' is too long, maximum length is {IDNAME_MAX}"
            ));
        }
        if let Some(existing) = self.tree_types.iter().position(|nt| nt.idname == new_type.idname)
        {
            self.events.push("unregister_previous");
            self.tree_types.remove(existing);
        }
        new_type.type_legacy = ntree_type::CUSTOM;
        new_type.has_rna_struct = true;
        new_type.has_python_data = true;
        self.tree_types.push(new_type);
        self.events.push("notifier_node_edited");
        Ok(self.tree_types.len() - 1)
    }

    pub fn unregister_tree_type(&mut self, idname: &str) -> bool {
        let Some(index) = self.tree_types.iter().position(|nt| nt.idname == idname) else {
            return false;
        };
        self.tree_types.remove(index);
        self.events.push("notifier_node_edited");
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct Socket {
    pub name: String,
    pub identifier: String,
    pub in_out: i32,
    pub socket_type: i32,
    pub flag: i32,
    /// Maximum number of links (upstream link limit).
    pub link_limit: usize,
    pub available: bool,
}

impl Socket {
    pub fn is_available(&self) -> bool {
        self.available
    }
    pub fn is_multi_input(&self) -> bool {
        self.flag & SOCK_MULTI_INPUT != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub name: String,
    pub identifier: i32,
    pub idname: String,
    pub type_legacy: i32,
    pub nclass: i32,
    pub flag: i32,
    pub location: [f32; 2],
    pub parent: Option<usize>,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
    pub custom1: i32,
    pub color_tag: i32,
    pub width: f32,
    pub height: f32,
    /// Referenced group tree idname, for group nodes.
    pub group_tree: Option<String>,
    /// Zone pairing: identifier of the paired output node.
    pub paired_output_id: Option<i32>,
    /// Storage type idname for reroute / implicit-conversion nodes.
    pub storage_type_idname: String,
    /// Image-user storage identity, for the image-user RNA path.
    pub has_image_user: bool,
}

impl Node {
    pub fn is_frame(&self) -> bool {
        self.type_legacy == node_legacy::FRAME
    }
    pub fn is_group_output(&self) -> bool {
        self.idname == "NodeGroupOutput"
    }
    pub fn set_selected(&mut self, value: bool) {
        if value {
            self.flag |= NODE_SELECT;
        } else {
            self.flag &= !NODE_SELECT;
        }
    }
    pub fn set_mute(&mut self, value: bool, no_muting: bool) {
        if !no_muting {
            if value {
                self.flag |= NODE_MUTED;
            } else {
                self.flag &= !NODE_MUTED;
            }
        }
    }
    pub fn dimensions(&self) -> [f32; 2] {
        [self.width, self.height]
    }
    /// RNA path with the name escaped for quotes/backslashes.
    pub fn rna_path(&self) -> String {
        format!("nodes[\"{}\"]", escape_name(&self.name))
    }
}

pub fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Link {
    pub from_node: usize,
    pub from_socket: usize,
    pub to_node: usize,
    pub to_socket: usize,
    pub multi_input_sort_id: i32,
}

#[derive(Clone, Debug, Default)]
pub struct GeometryAssetTraits {
    pub flag: i32,
    pub node_tool_idname: Option<String>,
}

pub mod geo_asset_flag {
    pub const TOOL: i32 = 1;
    pub const OBJECT: i32 = 128;
    pub const EDIT: i32 = 2;
    pub const SCULPT: i32 = 4;
    pub const PAINT: i32 = 1024;
    pub const MESH: i32 = 8;
    pub const CURVE: i32 = 16;
    pub const POINTCLOUD: i32 = 32;
    pub const WAIT_FOR_CURSOR: i32 = 256;
    pub const GREASE_PENCIL: i32 = 512;
    pub const MODIFIER: i32 = 64;
    pub const HIDE_MODIFIER_MANAGE_PANEL: i32 = 2048;
}
pub mod compositor_asset_flag {
    pub const STRIP_MODIFIER: i32 = 1;
    pub const SCENE_EFFECT: i32 = 2;
}

#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub name: String,
    pub idname: String,
    pub tree_type: i32,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub active: Option<usize>,
    /// Whether the tree type is registered (rna_NodeTree_check).
    pub type_registered: bool,
    pub compositor_traits: Option<i32>,
    pub geometry_traits: Option<GeometryAssetTraits>,
    pub events: Vec<&'static str>,
}

impl NodeTree {
    pub fn check(&self) -> Result<(), String> {
        if self.type_registered {
            Ok(())
        } else {
            Err(format!(
                "Node tree '{}' has undefined type {}",
                self.name, self.idname
            ))
        }
    }

    fn tag_edited(&mut self) {
        self.events.push("ensure_invariants");
        self.events.push("notifier_node_edited");
    }

    /// nodes.new: alias resolution, undefined-type and poll errors.
    pub fn node_new(
        &mut self,
        registry: &TypeRegistry,
        type_idname: &str,
        poll: impl Fn(&TypeInfo, &NodeTree) -> Option<String>,
    ) -> Result<usize, String> {
        self.check()?;
        let resolved = registry.resolve_alias(type_idname);
        let Some(ntype) = registry.find_node_type(resolved) else {
            return Err(format!("Node type {resolved} undefined"));
        };
        if let Some(hint) = poll(ntype, self) {
            return Err(format!(
                "Cannot add node of type {resolved} to node tree '{}'\n  {hint}",
                self.name
            ));
        }
        let identifier = self.nodes.iter().map(|n| n.identifier).max().unwrap_or(0) + 1;
        self.nodes.push(Node {
            name: resolved.to_owned(),
            identifier,
            idname: resolved.to_owned(),
            type_legacy: ntype.type_legacy,
            nclass: ntype.nclass,
            ..Node::default()
        });
        self.tag_edited();
        Ok(self.nodes.len() - 1)
    }

    pub fn node_remove(&mut self, index: usize) -> Result<(), String> {
        self.check()?;
        if index >= self.nodes.len() {
            return Err("Unable to locate node in node tree".to_owned());
        }
        let name = self.nodes[index].name.clone();
        let _ = name;
        self.nodes.remove(index);
        self.links.retain(|link| link.from_node != index && link.to_node != index);
        for link in &mut self.links {
            if link.from_node > index {
                link.from_node -= 1;
            }
            if link.to_node > index {
                link.to_node -= 1;
            }
        }
        for node in &mut self.nodes {
            if let Some(parent) = node.parent {
                if parent == index {
                    node.parent = None;
                } else if parent > index {
                    node.parent = Some(parent - 1);
                }
            }
        }
        if self.active == Some(index) {
            self.active = None;
        }
        self.tag_edited();
        Ok(())
    }

    pub fn node_clear(&mut self) -> Result<(), String> {
        self.check()?;
        self.nodes.clear();
        self.links.clear();
        self.active = None;
        self.tag_edited();
        Ok(())
    }

    pub fn active_node(&self) -> Option<usize> {
        self.active.filter(|index| *index < self.nodes.len())
    }

    /// Active-node setter: output nodes (except file output) also become the
    /// exclusive active output of their type; anything else clears active.
    pub fn set_active_node(&mut self, index: Option<usize>) {
        match index {
            Some(index) if index < self.nodes.len() => {
                self.active = Some(index);
                let node = &self.nodes[index];
                if node.nclass == NODE_CLASS_OUTPUT
                    && node.type_legacy != node_legacy::CMP_OUTPUT_FILE
                {
                    let type_legacy = node.type_legacy;
                    for other in &mut self.nodes {
                        if other.type_legacy == type_legacy {
                            other.flag &= !NODE_DO_OUTPUT;
                        }
                    }
                    self.nodes[index].flag |= NODE_DO_OUTPUT;
                    self.events.push("tag_active_output_changed");
                }
            }
            _ => self.active = None,
        }
    }

    /// Viewer shortcut: no two viewer nodes share a shortcut value.
    pub fn viewer_shortcut_set(&mut self, index: usize, value: i32) {
        for (i, node) in self.nodes.iter_mut().enumerate() {
            if i != index
                && matches!(node.idname.as_str(), "CompositorNodeViewer" | "GeometryNodeViewer")
                && node.custom1 == value
            {
                node.custom1 = NODE_VIEWER_SHORTCUT_NONE;
            }
        }
        self.nodes[index].custom1 = value;
    }

    fn socket(&self, node: usize, in_out: i32, socket: usize) -> Option<&Socket> {
        let node = self.nodes.get(node)?;
        if in_out == SOCK_IN {
            node.inputs.get(socket)
        } else {
            node.outputs.get(socket)
        }
    }

    fn count_socket_links(&self, node: usize, in_out: i32, socket: usize) -> usize {
        self.links
            .iter()
            .filter(|link| {
                if in_out == SOCK_OUT {
                    link.from_node == node && link.from_socket == socket
                } else {
                    link.to_node == node && link.to_socket == socket
                }
            })
            .count()
    }

    /// links.new: direction check + swap, optional link-limit enforcement
    /// (removing existing links of an over-limit socket, deduping
    /// multi-input duplicates), and unhiding both sockets.
    pub fn link_new(
        &mut self,
        mut from: (usize, usize, i32),
        mut to: (usize, usize, i32),
        verify_limits: bool,
    ) -> Result<usize, String> {
        self.check()?;
        if self.socket(from.0, from.2, from.1).is_none()
            || self.socket(to.0, to.2, to.1).is_none()
        {
            return Err("Unable to locate socket in node tree".to_owned());
        }
        if from.2 == to.2 {
            return Err("Same input/output direction of sockets".to_owned());
        }
        if from.2 == SOCK_IN {
            std::mem::swap(&mut from, &mut to);
        }
        if verify_limits {
            for (node, socket, in_out) in [from, to] {
                let limit = self.socket(node, in_out, socket).map_or(0, |s| s.link_limit);
                if self.count_socket_links(node, in_out, socket) + 1 > limit {
                    self.links.retain(|link| {
                        if in_out == SOCK_OUT {
                            !(link.from_node == node && link.from_socket == socket)
                        } else {
                            !(link.to_node == node && link.to_socket == socket)
                        }
                    });
                }
            }
            let multi = self.socket(to.0, SOCK_IN, to.1).is_some_and(|s| s.is_multi_input());
            if multi {
                self.links.retain(|link| {
                    !(link.from_node == from.0
                        && link.from_socket == from.1
                        && link.to_node == to.0
                        && link.to_socket == to.1)
                });
            }
        }
        self.links.push(Link {
            from_node: from.0,
            from_socket: from.1,
            to_node: to.0,
            to_socket: to.1,
            multi_input_sort_id: 0,
        });
        self.nodes[from.0].outputs[from.1].flag &= !SOCK_HIDDEN;
        self.nodes[to.0].inputs[to.1].flag &= !SOCK_HIDDEN;
        self.tag_edited();
        Ok(self.links.len() - 1)
    }

    pub fn link_remove(&mut self, index: usize) -> Result<(), String> {
        self.check()?;
        if index >= self.links.len() {
            return Err("Unable to locate link in node tree".to_owned());
        }
        self.links.remove(index);
        self.tag_edited();
        Ok(())
    }

    pub fn link_clear(&mut self) -> Result<(), String> {
        self.check()?;
        self.links.clear();
        self.tag_edited();
        Ok(())
    }

    /// A link is hidden when either endpoint socket is hidden.
    pub fn link_is_hidden(&self, link: &Link) -> bool {
        let from_hidden = self
            .socket(link.from_node, SOCK_OUT, link.from_socket)
            .is_some_and(|s| s.flag & SOCK_HIDDEN != 0);
        let to_hidden = self
            .socket(link.to_node, SOCK_IN, link.to_socket)
            .is_some_and(|s| s.flag & SOCK_HIDDEN != 0);
        from_hidden || to_hidden
    }

    /// Swap multi-input sort ids; links must share the target socket.
    pub fn link_swap_multi_input_sort_id(&mut self, a: usize, b: usize) -> Result<(), String> {
        if self.links[a].to_node != self.links[b].to_node
            || self.links[a].to_socket != self.links[b].to_socket
        {
            return Err("The links must be siblings".to_owned());
        }
        let tmp = self.links[a].multi_input_sort_id;
        self.links[a].multi_input_sort_id = self.links[b].multi_input_sort_id;
        self.links[b].multi_input_sort_id = tmp;
        self.events.push("tag_link_changed");
        self.tag_edited();
        Ok(())
    }

    /// Location relative to the parent frame.
    pub fn node_location(&self, index: usize) -> [f32; 2] {
        let node = &self.nodes[index];
        let offset = node
            .parent
            .and_then(|parent| self.nodes.get(parent))
            .map_or([0.0, 0.0], |parent| parent.location);
        [node.location[0] - offset[0], node.location[1] - offset[1]]
    }

    /// Setting a frame's location moves its children (recursively) by the
    /// same delta.
    pub fn set_node_location(&mut self, index: usize, value: [f32; 2]) {
        let offset = self.nodes[index]
            .parent
            .and_then(|parent| self.nodes.get(parent))
            .map_or([0.0, 0.0], |parent| parent.location);
        let new_location = [value[0] + offset[0], value[1] + offset[1]];
        if self.nodes[index].is_frame() {
            let delta = [
                new_location[0] - self.nodes[index].location[0],
                new_location[1] - self.nodes[index].location[1],
            ];
            self.move_children(index, delta);
        }
        self.nodes[index].location = new_location;
    }

    fn move_children(&mut self, frame: usize, delta: [f32; 2]) {
        let children: Vec<usize> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.parent == Some(frame))
            .map(|(i, _)| i)
            .collect();
        for child in children {
            self.nodes[child].location[0] += delta[0];
            self.nodes[child].location[1] += delta[1];
            if self.nodes[child].is_frame() {
                self.move_children(child, delta);
            }
        }
    }

    fn is_parent_and_child(&self, node: usize, parent: usize) -> bool {
        let mut current = Some(parent);
        while let Some(index) = current {
            if index == node {
                return true;
            }
            current = self.nodes.get(index).and_then(|n| n.parent);
        }
        false
    }

    pub fn node_parent_poll(&self, node: usize, parent: usize) -> bool {
        if !self.nodes[parent].is_frame() {
            return false;
        }
        if self.nodes[node].is_frame() && self.is_parent_and_child(node, parent) {
            return false;
        }
        true
    }

    /// Parent setter: None detaches; only frames in the same tree qualify,
    /// and cycles are refused. Returns whether the parent changed.
    pub fn set_node_parent(
        &mut self,
        node: usize,
        parent: Option<usize>,
        same_tree: bool,
    ) -> bool {
        let Some(parent) = parent else {
            self.nodes[node].parent = None;
            return true;
        };
        if !self.nodes[parent].is_frame()
            || self.is_parent_and_child(node, parent)
            || !same_tree
        {
            return false;
        }
        self.nodes[node].parent = Some(parent);
        true
    }

    /// Rename with uniquification; returns (old, new) for path fixing.
    pub fn set_node_name(&mut self, index: usize, value: &str) -> (String, String) {
        let old = self.nodes[index].name.clone();
        let mut unique = value.to_owned();
        let mut suffix = 1;
        while self
            .nodes
            .iter()
            .enumerate()
            .any(|(i, node)| i != index && node.name == unique)
        {
            unique = format!("{value}.{suffix:03}");
            suffix += 1;
        }
        self.nodes[index].name = unique.clone();
        (old, unique)
    }

    /// Socket lookup by key: identifier first (unless the node type forbids
    /// it), then name; unavailable sockets are skipped.
    pub fn find_socket_by_key(&self, node: usize, in_out: i32, key: &str) -> Option<usize> {
        let node_ref = &self.nodes[node];
        let sockets = if in_out == SOCK_IN { &node_ref.inputs } else { &node_ref.outputs };
        let allow_identifier = !matches!(
            node_ref.type_legacy,
            node_legacy::SH_MIX | node_legacy::SH_MAP_RANGE
        );
        if allow_identifier {
            if let Some(index) = sockets
                .iter()
                .position(|s| s.is_available() && s.identifier == key)
            {
                return Some(index);
            }
        }
        sockets.iter().position(|s| s.is_available() && s.name == key)
    }

    fn allow_adding_sockets(node: &Node) -> bool {
        matches!(node.type_legacy, node_legacy::CUSTOM | node_legacy::SH_SCRIPT)
    }
    fn allow_changing_sockets(node: &Node) -> bool {
        matches!(
            node.type_legacy,
            node_legacy::CUSTOM | node_legacy::SH_SCRIPT | node_legacy::CMP_OUTPUT_FILE
        )
    }

    pub fn inputs_new(
        &mut self,
        node: usize,
        socket_type: i32,
        name: &str,
        identifier: Option<&str>,
        use_multi_input: bool,
    ) -> Result<usize, String> {
        if !Self::allow_adding_sockets(&self.nodes[node]) {
            return Err("Cannot add socket to built-in node".to_owned());
        }
        let mut socket = Socket {
            name: name.to_owned(),
            identifier: identifier.unwrap_or(name).to_owned(),
            in_out: SOCK_IN,
            socket_type,
            flag: if use_multi_input { SOCK_MULTI_INPUT } else { 0 },
            link_limit: usize::MAX,
            available: true,
        };
        if use_multi_input {
            socket.flag |= SOCK_MULTI_INPUT;
        }
        self.nodes[node].inputs.push(socket);
        self.tag_edited();
        Ok(self.nodes[node].inputs.len() - 1)
    }

    pub fn outputs_new(
        &mut self,
        node: usize,
        socket_type: i32,
        name: &str,
        identifier: Option<&str>,
        use_multi_input: bool,
    ) -> Result<usize, String> {
        if !Self::allow_adding_sockets(&self.nodes[node]) {
            return Err("Cannot add socket to built-in node".to_owned());
        }
        if use_multi_input {
            return Err("Output sockets cannot be multi-input".to_owned());
        }
        self.nodes[node].outputs.push(Socket {
            name: name.to_owned(),
            identifier: identifier.unwrap_or(name).to_owned(),
            in_out: SOCK_OUT,
            socket_type,
            flag: 0,
            link_limit: usize::MAX,
            available: true,
        });
        self.tag_edited();
        Ok(self.nodes[node].outputs.len() - 1)
    }

    pub fn socket_remove(&mut self, node: usize, in_out: i32, socket: usize) -> Result<(), String> {
        if !Self::allow_changing_sockets(&self.nodes[node]) {
            return Err("Unable to remove socket from built-in node".to_owned());
        }
        let sockets = if in_out == SOCK_IN {
            &mut self.nodes[node].inputs
        } else {
            &mut self.nodes[node].outputs
        };
        if socket >= sockets.len() {
            return Err("Unable to locate socket in node".to_owned());
        }
        sockets.remove(socket);
        self.tag_edited();
        Ok(())
    }

    pub fn sockets_clear(&mut self, node: usize, in_out: i32) -> Result<(), String> {
        if !Self::allow_changing_sockets(&self.nodes[node]) {
            return Err("Unable to remove sockets from built-in node".to_owned());
        }
        if in_out == SOCK_IN {
            self.nodes[node].inputs.clear();
        } else {
            self.nodes[node].outputs.clear();
        }
        self.tag_edited();
        Ok(())
    }

    /// Socket move with the original's insert-before/after semantics.
    pub fn sockets_move(
        &mut self,
        node: usize,
        in_out: i32,
        from_index: i32,
        to_index: i32,
    ) -> Result<(), String> {
        if !Self::allow_changing_sockets(&self.nodes[node]) {
            return Err("Unable to move sockets in built-in node".to_owned());
        }
        if from_index == to_index || from_index < 0 || to_index < 0 {
            return Ok(());
        }
        let sockets = if in_out == SOCK_IN {
            &mut self.nodes[node].inputs
        } else {
            &mut self.nodes[node].outputs
        };
        let (from, to) = (from_index as usize, to_index as usize);
        if from >= sockets.len() || to >= sockets.len() {
            return Ok(());
        }
        let socket = sockets.remove(from);
        sockets.insert(to, socket);
        self.events.push("tag_node_property");
        self.tag_edited();
        Ok(())
    }

    /// Group-output active setter: exclusive among group outputs.
    pub fn group_output_set_active(&mut self, index: usize, value: bool) {
        if value {
            for node in &mut self.nodes {
                if node.is_group_output() {
                    node.flag &= !NODE_DO_OUTPUT;
                }
            }
            self.nodes[index].flag |= NODE_DO_OUTPUT;
        } else {
            self.nodes[index].flag &= !NODE_DO_OUTPUT;
        }
    }

    /// Zone pairing: the output must be of the zone's output type and not
    /// already paired with another input.
    pub fn pair_with_output(
        &mut self,
        input: usize,
        output: usize,
        output_type_legacy: i32,
    ) -> Result<(), String> {
        if self.nodes[output].type_legacy != output_type_legacy {
            return Err(format!(
                "Cannot pair zone input node {} with {} because it does not have the same zone type",
                self.nodes[input].name, self.nodes[output].name
            ));
        }
        let output_id = self.nodes[output].identifier;
        for (i, node) in self.nodes.iter().enumerate() {
            if i != input && node.paired_output_id == Some(output_id) {
                return Err(format!(
                    "The output node {} is already paired with {}",
                    self.nodes[output].name, node.name
                ));
            }
        }
        self.nodes[input].paired_output_id = Some(output_id);
        self.events.push("tag_node_property");
        self.tag_edited();
        Ok(())
    }

    pub fn paired_output(&self, input: usize) -> Option<usize> {
        let id = self.nodes[input].paired_output_id?;
        self.nodes.iter().position(|node| node.identifier == id)
    }

    /// Image-user RNA path, only for shader/custom trees and image nodes.
    pub fn image_user_path(&self, node: usize) -> Option<String> {
        if !matches!(self.tree_type, ntree_type::SHADER | ntree_type::CUSTOM) {
            return None;
        }
        let node_ref = &self.nodes[node];
        if !matches!(
            node_ref.type_legacy,
            node_legacy::SH_TEX_ENVIRONMENT | node_legacy::SH_TEX_IMAGE
        ) || !node_ref.has_image_user
        {
            return None;
        }
        Some(format!("nodes[\"{}\"].image_user", escape_name(&node_ref.name)))
    }

    // Asset-trait flag accessors: reading without traits is false, writing
    // allocates the traits block.
    pub fn compositor_trait_get(&self, flag: i32) -> bool {
        self.compositor_traits.is_some_and(|traits| traits & flag != 0)
    }
    pub fn compositor_trait_set(&mut self, flag: i32, value: bool) {
        let traits = self.compositor_traits.get_or_insert(0);
        if value {
            *traits |= flag;
        } else {
            *traits &= !flag;
        }
    }
    pub fn geometry_trait_get(&self, flag: i32) -> bool {
        self.geometry_traits
            .as_ref()
            .is_some_and(|traits| traits.flag & flag != 0)
    }
    pub fn geometry_trait_set(&mut self, flag: i32, value: bool) {
        let traits = self.geometry_traits.get_or_insert_with(GeometryAssetTraits::default);
        if value {
            traits.flag |= flag;
        } else {
            traits.flag &= !flag;
        }
    }
    /// modifier_manage_panel is the negation of the hide flag.
    pub fn modifier_manage_panel_get(&self) -> bool {
        !self.geometry_trait_get(geo_asset_flag::HIDE_MODIFIER_MANAGE_PANEL)
    }
    pub fn modifier_manage_panel_set(&mut self, value: bool) {
        self.geometry_trait_set(geo_asset_flag::HIDE_MODIFIER_MANAGE_PANEL, !value);
    }
    pub fn node_tool_idname(&self) -> &str {
        self.geometry_traits
            .as_ref()
            .and_then(|traits| traits.node_tool_idname.as_deref())
            .unwrap_or("")
    }
    pub fn set_node_tool_idname(&mut self, value: Option<&str>) {
        let traits = self.geometry_traits.get_or_insert_with(GeometryAssetTraits::default);
        traits.node_tool_idname = match value {
            Some(text) if !text.is_empty() => Some(text.to_owned()),
            _ => None,
        };
    }
}

/// Group node_tree poll: same tree type, plus the group poll itself
/// (cycle check etc. lives in the kernel and is supplied by the caller).
pub fn group_node_tree_poll(
    owner_tree_type: i32,
    group_tree_type: i32,
    group_poll: bool,
) -> bool {
    group_tree_type == owner_tree_type && group_poll
}

/// Reroute / implicit-conversion socket-type setter validation.
pub fn socket_type_set_valid(
    value: Option<&str>,
    found: Option<&SocketTypeInfo>,
    tree_valid_socket_type: Option<bool>,
) -> bool {
    if value.is_none() {
        return false;
    }
    let Some(socket_type) = found else {
        return false;
    };
    if socket_type.subtype != 0 {
        return false;
    }
    tree_valid_socket_type.unwrap_or(true)
}

/// Implicit-conversion data_type get: unknown type idname reads as custom.
pub fn implicit_conversion_data_type(found: Option<&SocketTypeInfo>) -> i32 {
    found.map_or(SOCK_CUSTOM, |socket_type| socket_type.base_type)
}

/// Socket template access: templates end at the first negative type.
pub fn socket_template<'a>(templates: &'a [(i32, String, String)], index: usize) -> Option<&'a (i32, String, String)> {
    let mut i = 0;
    for template in templates {
        if template.0 < 0 {
            return None;
        }
        if i == index {
            return Some(template);
        }
        i += 1;
    }
    None
}

/// Whether `tree` (transitively, through group nodes) contains `sub_tree`.
pub fn contains_tree(
    tree: &NodeTree,
    sub_tree_idname: &str,
    lookup: impl Fn(&str) -> Option<NodeTree>,
) -> bool {
    let mut stack: Vec<NodeTree> = vec![tree.clone()];
    let mut seen: Vec<String> = Vec::new();
    while let Some(current) = stack.pop() {
        for node in &current.nodes {
            if let Some(group) = &node.group_tree {
                if group == sub_tree_idname {
                    return true;
                }
                if !seen.contains(group) {
                    seen.push(group.clone());
                    if let Some(sub) = lookup(group) {
                        stack.push(sub);
                    }
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_with_nodes() -> NodeTree {
        NodeTree {
            name: "Tree".into(),
            idname: "ShaderNodeTree".into(),
            tree_type: ntree_type::SHADER,
            type_registered: true,
            ..NodeTree::default()
        }
    }

    #[test]
    fn color_tag_filtering() {
        let items: Vec<EnumItem> = [0, 1, 6, 11, 14, 16]
            .iter()
            .map(|value| EnumItem {
                value: *value,
                value_symbol: "",
                identifier: "X",
                icon_symbol: "0",
                name: "",
                description: "",
            })
            .collect();
        assert_eq!(color_tag_items(&items, ntree_type::GEOMETRY).len(), 3);
        assert_eq!(color_tag_items(&items, ntree_type::SHADER).len(), 2);
    }

    #[test]
    fn node_new_alias_and_undefined() {
        let mut registry = TypeRegistry::default();
        registry.node_types.push(TypeInfo { idname: "ShaderNodeMath".into(), ..Default::default() });
        registry.aliases.push(("OldMath".into(), "ShaderNodeMath".into()));
        let mut tree = tree_with_nodes();
        assert!(tree.node_new(&registry, "OldMath", |_, _| None).is_ok());
        assert!(tree.node_new(&registry, "Nope", |_, _| None).is_err());
        tree.type_registered = false;
        assert!(tree.node_new(&registry, "ShaderNodeMath", |_, _| None).is_err());
    }

    #[test]
    fn link_direction_swap_and_limits() {
        let mut tree = tree_with_nodes();
        let mut a = Node { name: "A".into(), ..Default::default() };
        a.outputs.push(Socket { name: "Out".into(), identifier: "Out".into(), in_out: SOCK_OUT, link_limit: 1, available: true, flag: SOCK_HIDDEN, ..Default::default() });
        let mut b = Node { name: "B".into(), ..Default::default() };
        b.inputs.push(Socket { name: "In".into(), identifier: "In".into(), in_out: SOCK_IN, link_limit: 1, available: true, ..Default::default() });
        tree.nodes = vec![a, b];
        // Passed input-first: swapped internally.
        tree.link_new((1, 0, SOCK_IN), (0, 0, SOCK_OUT), true).unwrap();
        assert_eq!(tree.links[0].from_node, 0);
        assert_eq!(tree.nodes[0].outputs[0].flag & SOCK_HIDDEN, 0);
        assert!(tree.link_new((0, 0, SOCK_OUT), (1, 0, SOCK_OUT), true).is_err());
    }

    #[test]
    fn frame_location_moves_children() {
        let mut tree = tree_with_nodes();
        tree.nodes = vec![
            Node { name: "Frame".into(), type_legacy: node_legacy::FRAME, location: [10.0, 10.0], ..Default::default() },
            Node { name: "Child".into(), location: [15.0, 12.0], parent: Some(0), ..Default::default() },
        ];
        assert_eq!(tree.node_location(1), [5.0, 2.0]);
        tree.set_node_location(0, [20.0, 10.0]);
        assert_eq!(tree.nodes[1].location, [25.0, 12.0]);
        assert_eq!(tree.node_location(1), [5.0, 2.0]);
    }

    #[test]
    fn socket_lookup_identifier_rules() {
        let mut tree = tree_with_nodes();
        let mut node = Node { name: "Mix".into(), type_legacy: node_legacy::SH_MIX, ..Default::default() };
        node.inputs.push(Socket { name: "Factor".into(), identifier: "Factor_Float".into(), in_out: SOCK_IN, available: true, ..Default::default() });
        tree.nodes = vec![node];
        // Mix nodes forbid identifier lookup.
        assert_eq!(tree.find_socket_by_key(0, SOCK_IN, "Factor_Float"), None);
        assert_eq!(tree.find_socket_by_key(0, SOCK_IN, "Factor"), Some(0));
    }

    #[test]
    fn registration_rules() {
        let mut registry = TypeRegistry::default();
        registry.node_types.push(TypeInfo { idname: "Builtin".into(), ..Default::default() });
        let dup = TypeInfo { idname: "Builtin".into(), ..Default::default() };
        assert!(registry.register_node_type("MyNode", dup).is_err());
        let long = "x".repeat(IDNAME_MAX);
        assert!(registry.register_node_type(&long, TypeInfo::default()).is_err());
        let mine = TypeInfo { idname: "MyNode".into(), min_width: 100.0, max_width: 50.0, default_width: 500.0, ..Default::default() };
        registry.register_node_type("MyNode", mine).unwrap();
        let stored = registry.find_node_type("MyNode").unwrap();
        assert_eq!(stored.max_width, 100.0);
        assert_eq!(stored.default_width, 100.0);
        assert!(registry.unregister_node_type("MyNode"));
        assert!(!registry.unregister_node_type("Builtin"));
    }

    #[test]
    fn asset_traits_allocate_on_write() {
        let mut tree = tree_with_nodes();
        assert!(!tree.geometry_trait_get(geo_asset_flag::TOOL));
        assert!(tree.modifier_manage_panel_get());
        tree.geometry_trait_set(geo_asset_flag::TOOL, true);
        assert!(tree.geometry_trait_get(geo_asset_flag::TOOL));
        tree.modifier_manage_panel_set(false);
        assert!(!tree.modifier_manage_panel_get());
        assert_eq!(tree.node_tool_idname(), "");
        tree.set_node_tool_idname(Some("my.tool"));
        assert_eq!(tree.node_tool_idname(), "my.tool");
        tree.set_node_tool_idname(Some(""));
        assert_eq!(tree.node_tool_idname(), "");
    }

    #[test]
    fn defs_cover_core_structs() {
        for name in ["Node", "NodeTree", "NodeLink", "GeometryNodeTree"] {
            assert!(struct_def(name).is_some(), "missing {name}");
        }
        assert!(registration("NodeFrame").is_some());
        let node = struct_def("Node").unwrap();
        assert!(node.property("name").is_some() || node.property("label").is_some());
    }
}


//! Texture-node RNA definitions.
//!
//! Definition-only upstream file: all 36 node registrations and the
//! properties its def functions add, with ranges, defaults, SDNA fields
//! and update callbacks. Shared def functions (group/math/mix/curve/time/
//! color-ramp) are declared in the common header and defined in
//! rna_nodetree.cc; registrations here reference them by name.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_nodes_texture.cc";
pub const ORIGINAL_LINES: usize = 168;
pub const STATUS: &str = "written";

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
    StructDef {
        name: "", base: None, defined_by: "def_texture",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "texture", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Texture", description: "", struct_type: Some("Texture"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"", funcs: "", chain: &[("sdna", "\"id\""), ("struct_type", "\"Texture\""), ("editable", ""), ("overridable_library", ""), ("label", "\"Texture\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update_relations\"")] },
            PropertyDef { identifier: "node_output", kind: PropKind::Int, extra_args: "", sdna: Some("custom1"), label: "Node Output", description: "For node-based textures, which output node to use", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("label", "\"Node Output\""), ("description", "\"For node-based textures, which output node to use\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_tex_combsep_color",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "mode", kind: PropKind::Enum, extra_args: "", sdna: Some("custom1"), label: "Mode", description: "Mode of color processing", struct_type: None, enum_items: Some("rna_enum_node_combsep_color_items"), range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("items", "rna_enum_node_combsep_color_items"), ("label", "\"Mode\""), ("description", "\"Mode of color processing\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_socket_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_tex_output",
        sdna_from: Some(("TexNodeOutput", "storage")), sdna: None, label: "", description: "", icon: "",
        chain: &[("sdna_from", "\"TexNodeOutput\", \"storage\"")],
        properties: &[
            PropertyDef { identifier: "filepath", kind: PropKind::String, extra_args: "", sdna: Some("name"), label: "Output Name", description: "", struct_type: None, enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"name\""), ("label", "\"Output Name\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_tex_image",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "image", kind: PropKind::Pointer, extra_args: "", sdna: Some("id"), label: "Image", description: "", struct_type: Some("Image"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"", chain: &[("sdna", "\"id\""), ("struct_type", "\"Image\""), ("editable", ""), ("overridable_library", ""), ("label", "\"Image\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\""), ("funcs", "nullptr, nullptr, nullptr, \"rna_Image_no_renderresult_or_viewer_poll\"")] },
            PropertyDef { identifier: "image_user", kind: PropKind::Pointer, extra_args: "", sdna: Some("storage"), label: "Image User", description: "Parameters defining the image duration, offset and related settings", struct_type: Some("ImageUser"), enum_items: None, range: None, soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"storage\""), ("struct_type", "\"ImageUser\""), ("label", "\"Image User\""), ("description", "\"Parameters defining the image duration, offset and related settings\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
    StructDef {
        name: "", base: None, defined_by: "def_tex_bricks",
        sdna_from: None, sdna: None, label: "", description: "", icon: "",
        chain: &[],
        properties: &[
            PropertyDef { identifier: "offset", kind: PropKind::Float, extra_args: "", sdna: Some("custom3"), label: "Offset Amount", description: "Determines the brick offset of the various rows", struct_type: None, enum_items: None, range: Some((0.0, 1.0)), soft_range: None, default_value: "0.5f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom3\""), ("range", "0.0f, 1.0f"), ("default_value", "0.5f"), ("label", "\"Offset Amount\""), ("description", "\"Determines the brick offset of the various rows\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "offset_frequency", kind: PropKind::Int, extra_args: "", sdna: Some("custom1"), label: "Offset Frequency", description: "Offset every N rows", struct_type: None, enum_items: None, range: Some((2.0, 99.0)), soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom1\""), ("range", "2, 99"), ("label", "\"Offset Frequency\""), ("description", "\"Offset every N rows\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "squash", kind: PropKind::Float, extra_args: "", sdna: Some("custom4"), label: "Squash Amount", description: "Factor to adjust the brick's width for particular rows determined by the Offset Frequency", struct_type: None, enum_items: None, range: Some((0.0, 99.0)), soft_range: None, default_value: "1.0f", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom4\""), ("range", "0.0f, 99.0f"), ("default_value", "1.0f"), ("label", "\"Squash Amount\""), ("description", "\"Factor to adjust the brick's width for particular rows determined by the Offset \" \"Frequency\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
            PropertyDef { identifier: "squash_frequency", kind: PropKind::Int, extra_args: "", sdna: Some("custom2"), label: "Squash Frequency", description: "Squash every N rows", struct_type: None, enum_items: None, range: Some((2.0, 99.0)), soft_range: None, default_value: "", update: "NC_NODE | NA_EDITED, \"rna_Node_update\"", funcs: "", chain: &[("sdna", "\"custom2\""), ("range", "2, 99"), ("label", "\"Squash Frequency\""), ("description", "\"Squash every N rows\""), ("update", "NC_NODE | NA_EDITED, \"rna_Node_update\"")] },
        ],
        functions: &[
        ],
        helper_calls: &[],
    },
];
pub const REGISTRATIONS: &[Registration] = &[
    Registration { base: "TextureNode", struct_name: "TextureNodeAt", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeBricks", define_fn: Some("def_tex_bricks") },
    Registration { base: "TextureNode", struct_name: "TextureNodeChecker", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeCombineColor", define_fn: Some("def_tex_combsep_color") },
    Registration { base: "TextureNode", struct_name: "TextureNodeCompose", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeCoordinates", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeCurveRGB", define_fn: Some("def_rgb_curve") },
    Registration { base: "TextureNode", struct_name: "TextureNodeCurveTime", define_fn: Some("def_time") },
    Registration { base: "TextureNode", struct_name: "TextureNodeDecompose", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeDistance", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeHueSaturation", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeImage", define_fn: Some("def_tex_image") },
    Registration { base: "TextureNode", struct_name: "TextureNodeInvert", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeMath", define_fn: Some("def_math") },
    Registration { base: "TextureNode", struct_name: "TextureNodeMixRGB", define_fn: Some("def_mix_rgb") },
    Registration { base: "TextureNode", struct_name: "TextureNodeOutput", define_fn: Some("def_tex_output") },
    Registration { base: "TextureNode", struct_name: "TextureNodeRGBToBW", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeRotate", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeScale", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeSeparateColor", define_fn: Some("def_tex_combsep_color") },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexBlend", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexClouds", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexDistNoise", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexMagic", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexMarble", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexMusgrave", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexNoise", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexStucci", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexture", define_fn: Some("def_texture") },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexVoronoi", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTexWood", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeTranslate", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeValToNor", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeValToRGB", define_fn: Some("def_colorramp") },
    Registration { base: "TextureNode", struct_name: "TextureNodeViewer", define_fn: None },
    Registration { base: "TextureNode", struct_name: "TextureNodeGroup", define_fn: Some("def_group") },
];

// The original file is definition-only (no runtime callbacks): every node
// struct is registered through `define` with an optional def function whose
// properties are captured in STRUCT_DEFS above.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_texture_nodes_registered() {
        assert_eq!(REGISTRATIONS.len(), 36);
        assert!(REGISTRATIONS.iter().all(|reg| reg.base == "TextureNode"));
        assert!(registration("TextureNodeGroup").is_some());
    }

    #[test]
    fn brick_properties_have_ranges_and_defaults() {
        let props = registration_properties("TextureNodeBricks");
        let offset = props.iter().find(|p| p.identifier == "offset").expect("offset");
        assert_eq!(offset.range, Some((0.0, 1.0)));
        assert_eq!(offset.default_value, "0.5f");
        assert_eq!(offset.clamp_f64(2.0), 1.0);
        let freq = props.iter().find(|p| p.identifier == "offset_frequency").expect("freq");
        assert_eq!(freq.clamp_i64(1), 2);
    }

    #[test]
    fn texture_pointer_is_editable_and_overridable() {
        let props = registration_properties("TextureNodeTexture");
        let texture = props.iter().find(|p| p.identifier == "texture").expect("texture");
        assert_eq!(texture.kind, PropKind::Pointer);
        assert_eq!(texture.struct_type, Some("Texture"));
        assert!(texture.has_chain_method("editable"));
        assert!(texture.has_chain_method("overridable_library"));
    }
}


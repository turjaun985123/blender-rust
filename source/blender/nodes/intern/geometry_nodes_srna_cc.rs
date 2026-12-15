//! Rust port of `source/blender/nodes/intern/geometry_nodes_srna.cc` (upstream 7d892b4e).
//! Generated RNA structure for geometry-nodes modifier properties: input-type
//! enum items, inputs/outputs/panels struct shapes and RNA path formatting,
//! over stand-ins for RNA/IDProperty data.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_srna.cc";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str = "written-partial: real RNA registration, depsgraph tagging and IDProperty traversal omitted (stand-in structs)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GeometryNodesInputType {
    Fallback = 0,
    Value = 1,
    Attribute = 2,
    Layer = 3,
    BuiltinClosure = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}

pub const INPUT_TYPE_ITEM_FALLBACK: EnumPropertyItem = EnumPropertyItem {
    value: GeometryNodesInputType::Fallback as i32,
    identifier: "FALLBACK",
    icon: 0,
    name: "Fallback",
    description: "Fallback",
};
pub const INPUT_TYPE_ITEM_VALUE: EnumPropertyItem = EnumPropertyItem {
    value: GeometryNodesInputType::Value as i32,
    identifier: "VALUE",
    icon: 0,
    name: "Value",
    description: "Pass a single value",
};
pub const INPUT_TYPE_ITEM_ATTRIBUTE: EnumPropertyItem = EnumPropertyItem {
    value: GeometryNodesInputType::Attribute as i32,
    identifier: "ATTRIBUTE",
    icon: 0,
    name: "Attribute",
    description: "Pass an attribute",
};
pub const INPUT_TYPE_ITEM_LAYER: EnumPropertyItem = EnumPropertyItem {
    value: GeometryNodesInputType::Layer as i32,
    identifier: "LAYER",
    icon: 0,
    name: "Layer",
    description: "Pass a layer selection",
};
pub const INPUT_TYPE_ITEM_BUILTIN_CLOSURE: EnumPropertyItem = EnumPropertyItem {
    value: GeometryNodesInputType::BuiltinClosure as i32,
    identifier: "BUILTIN_CLOSURE",
    icon: 0,
    name: "Built-in Closure",
    description: "Pass a built-in closure (like a curve mapping or color ramp)",
};

pub const INPUT_TYPE_ITEMS_FALLBACK: &[EnumPropertyItem] = &[INPUT_TYPE_ITEM_FALLBACK];
pub const INPUT_TYPE_ITEMS_VALUE: &[EnumPropertyItem] = &[INPUT_TYPE_ITEM_VALUE];
pub const INPUT_TYPE_ITEMS_VALUE_OR_ATTRIBUTE: &[EnumPropertyItem] =
    &[INPUT_TYPE_ITEM_VALUE, INPUT_TYPE_ITEM_ATTRIBUTE];
pub const INPUT_TYPE_ITEMS_VALUE_OR_ATTRIBUTE_OR_LAYER: &[EnumPropertyItem] =
    &[INPUT_TYPE_ITEM_VALUE, INPUT_TYPE_ITEM_ATTRIBUTE, INPUT_TYPE_ITEM_LAYER];
pub const INPUT_TYPE_ITEMS_FALLBACK_OR_BUILTIN_CLOSURE: &[EnumPropertyItem] =
    &[INPUT_TYPE_ITEM_FALLBACK, INPUT_TYPE_ITEM_BUILTIN_CLOSURE];

/// Escape a name for embedding in a quoted RNA path (quotes/backslashes).
pub fn str_escape(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

pub fn rna_nodes_modifier_property_input_path(modifier_name: &str, identifier: &str) -> String {
    format!("modifiers[\"{}\"].properties.inputs.{}", str_escape(modifier_name), identifier)
}
pub fn rna_nodes_modifier_property_output_path(modifier_name: &str, identifier: &str) -> String {
    format!("modifiers[\"{}\"].properties.outputs.{}", str_escape(modifier_name), identifier)
}

/// Find modifier owning a system property: ancestor chain first, then scan of
/// the object's modifiers' system properties (by property id).
pub fn find_modifier_data_from_system_property<'a>(
    ancestors: &[(&'a str, bool)], // (modifier name, is_modifier_struct)
    object_modifiers: &[(&'a str, &[u64])],
    property_id: u64,
) -> Option<&'a str> {
    for (name, is_modifier) in ancestors {
        if *is_modifier {
            return Some(name);
        }
    }
    for (name, props) in object_modifiers {
        if props.contains(&property_id) {
            return Some(name);
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceSocket {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub socket_type: String,
    pub default_attribute_name: String,
    pub supports_attributes: bool,
    pub has_input_srna: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfacePanel {
    pub identifier: String,
    pub default_closed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SrnaProperty {
    pub identifier: String,
    pub label: String,
    pub description: String,
    pub default_string: Option<String>,
    pub default_bool: Option<bool>,
    pub overridable_library: bool,
    pub force_geometry_eval: bool,
    pub no_deg_update: bool,
}

impl SrnaProperty {
    fn pointer(identifier: &str, label: &str) -> Self {
        Self {
            identifier: identifier.into(),
            label: label.into(),
            description: String::new(),
            default_string: None,
            default_bool: None,
            overridable_library: true,
            force_geometry_eval: false,
            no_deg_update: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedStruct {
    pub identifier: String,
    pub base: &'static str,
    pub properties: Vec<SrnaProperty>,
}

/// Inputs struct: one pointer per interface input socket that yields an SRNA.
pub fn create_inputs_srna(inputs: &[InterfaceSocket]) -> GeneratedStruct {
    GeneratedStruct {
        identifier: "GeometryNodesInterfaceInputs".into(),
        base: "PropertyGroup",
        properties: inputs
            .iter()
            .map(|s| SrnaProperty::pointer(&s.identifier, &s.name))
            .collect(),
    }
}

/// Outputs struct: only attribute-supporting outputs get an `attribute_name`
/// string property (default omitted when empty), geometry-eval forced.
pub fn create_outputs_srna(outputs: &[InterfaceSocket]) -> (GeneratedStruct, Vec<GeneratedStruct>) {
    let mut inner = Vec::new();
    let mut props = Vec::new();
    for output in outputs {
        if !output.supports_attributes {
            continue;
        }
        inner.push(GeneratedStruct {
            identifier: output.identifier.clone(),
            base: "PropertyGroup",
            properties: vec![SrnaProperty {
                identifier: "attribute_name".into(),
                label: output.name.clone(),
                description: output.description.clone(),
                default_string: if output.default_attribute_name.is_empty() {
                    None
                } else {
                    Some(output.default_attribute_name.clone())
                },
                default_bool: None,
                overridable_library: true,
                force_geometry_eval: true,
                no_deg_update: false,
            }],
        });
        props.push(SrnaProperty::pointer(&output.identifier, &output.name));
    }
    (
        GeneratedStruct {
            identifier: "GeometryNodesInterfaceOutputs".into(),
            base: "PropertyGroup",
            properties: props,
        },
        inner,
    )
}

/// Panels struct: `open_<identifier>` bool, default = not default-closed,
/// no depsgraph update.
pub fn create_panels_srna(panels: &[InterfacePanel]) -> GeneratedStruct {
    GeneratedStruct {
        identifier: "GeometryNodesInterfacePanels".into(),
        base: "PropertyGroup",
        properties: panels
            .iter()
            .map(|p| SrnaProperty {
                identifier: format!("open_{}", p.identifier),
                label: "Is Open".into(),
                description: String::new(),
                default_string: None,
                default_bool: Some(!p.default_closed),
                overridable_library: false,
                force_geometry_eval: false,
                no_deg_update: true,
            })
            .collect(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedTreeSrnaData {
    pub properties_struct: GeneratedStruct,
    pub inputs: GeneratedStruct,
    pub outputs: GeneratedStruct,
    pub output_inners: Vec<GeneratedStruct>,
    pub panels: GeneratedStruct,
}

/// Top-level `GeometryNodesModifierInterface` with inputs/outputs/panels pointers.
pub fn create_geometry_nodes_rna_for_modifier(
    inputs: &[InterfaceSocket],
    outputs: &[InterfaceSocket],
    panels: &[InterfacePanel],
) -> GeneratedTreeSrnaData {
    let inputs_s = create_inputs_srna(inputs);
    let (outputs_s, inners) = create_outputs_srna(outputs);
    let panels_s = create_panels_srna(panels);
    let mut top = GeneratedStruct {
        identifier: "GeometryNodesModifierInterface".into(),
        base: "NodesModifierProperties",
        properties: Vec::new(),
    };
    for (id, label, desc) in [
        ("inputs", "Inputs", "Settings for input sockets"),
        ("outputs", "Outputs", "Settings for output sockets"),
        ("panels", "Panels", "Settings for panels"),
    ] {
        let mut p = SrnaProperty::pointer(id, label);
        p.description = desc.into();
        top.properties.push(p);
    }
    GeneratedTreeSrnaData {
        properties_struct: top,
        inputs: inputs_s,
        outputs: outputs_s,
        output_inners: inners,
        panels: panels_s,
    }
}

/// Property update callback: tags owner ID for geometry recalculation.
pub fn geometry_nodes_property_update(owner_id: &str) -> (&str, &'static str) {
    (owner_id, "ID_RECALC_GEOMETRY")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sock(id: &str, supports: bool, default_attr: &str) -> InterfaceSocket {
        InterfaceSocket {
            identifier: id.into(),
            name: id.into(),
            description: String::new(),
            socket_type: "NodeSocketFloat".into(),
            default_attribute_name: default_attr.into(),
            supports_attributes: supports,
            has_input_srna: true,
        }
    }
    #[test]
    fn enum_items() {
        assert_eq!(INPUT_TYPE_ITEMS_VALUE_OR_ATTRIBUTE_OR_LAYER.len(), 3);
        assert_eq!(INPUT_TYPE_ITEM_BUILTIN_CLOSURE.value, 4);
        assert_eq!(INPUT_TYPE_ITEMS_FALLBACK[0].identifier, "FALLBACK");
    }
    #[test]
    fn paths_escape() {
        assert_eq!(
            rna_nodes_modifier_property_input_path("My \"Mod\"", "Socket_1"),
            "modifiers[\"My \\\"Mod\\\"\"].properties.inputs.Socket_1"
        );
        assert!(rna_nodes_modifier_property_output_path("M", "S").contains(".outputs.S"));
    }
    #[test]
    fn generated_structs() {
        let data = create_geometry_nodes_rna_for_modifier(
            &[sock("In", true, "")],
            &[sock("Out", true, "attr"), sock("Geo", false, "")],
            &[InterfacePanel { identifier: "P".into(), default_closed: true }],
        );
        assert_eq!(data.properties_struct.properties.len(), 3);
        assert_eq!(data.outputs.properties.len(), 1);
        assert_eq!(data.output_inners[0].properties[0].default_string, Some("attr".into()));
        assert_eq!(data.panels.properties[0].identifier, "open_P");
        assert_eq!(data.panels.properties[0].default_bool, Some(false));
        assert!(data.panels.properties[0].no_deg_update);
    }
    #[test]
    fn find_modifier() {
        assert_eq!(
            find_modifier_data_from_system_property(&[("A", false), ("B", true)], &[], 1),
            Some("B")
        );
        assert_eq!(
            find_modifier_data_from_system_property(&[], &[("M", &[7, 8])], 8),
            Some("M")
        );
        assert_eq!(find_modifier_data_from_system_property(&[], &[], 1), None);
    }
}

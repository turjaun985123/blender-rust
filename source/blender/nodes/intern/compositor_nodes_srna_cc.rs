//! Rust port of `source/blender/nodes/intern/compositor_nodes_srna.cc`
//! (upstream 7d892b4e). Generated RNA for compositor node-group inputs
//! on sequencer strip modifiers/effects: input-type enum items, RNA
//! path construction, and the inputs/panels struct layout. RNA objects
//! are stand-in records; names, labels and path formats mirror upstream.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/compositor_nodes_srna.cc";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str =
    "written-partial: real RNA struct generation and sequencer strip lookup omitted (record stand-ins)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CompositorNodesInputType {
    Fallback = 0,
    Value = 1,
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
    value: CompositorNodesInputType::Fallback as i32,
    identifier: "FALLBACK",
    icon: 0,
    name: "Fallback",
    description: "Fallback",
};
pub const INPUT_TYPE_ITEM_VALUE: EnumPropertyItem = EnumPropertyItem {
    value: CompositorNodesInputType::Value as i32,
    identifier: "VALUE",
    icon: 0,
    name: "Value",
    description: "Pass a single value",
};

pub const COMPOSITOR_NODES_INPUT_TYPE_ITEMS_FALLBACK: &[EnumPropertyItem] =
    &[INPUT_TYPE_ITEM_FALLBACK];
pub const COMPOSITOR_NODES_INPUT_TYPE_ITEMS_VALUE: &[EnumPropertyItem] =
    &[INPUT_TYPE_ITEM_VALUE];

/// Escape a name for embedding in an RNA path (quotes/backslashes).
pub fn escape_rna_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Strip names carry a 2-char ID prefix upstream (`strip->name + 2`).
pub fn strip_display_name(id_name: &str) -> &str {
    id_name.get(2..).unwrap_or(id_name)
}

pub fn modifier_property_input_path(
    strip_id_name: &str,
    modifier_name: &str,
    identifier: &str,
) -> String {
    format!(
        "sequence_editor.strips_all[\"{}\"].modifiers[\"{}\"].properties.inputs.{}",
        escape_rna_name(strip_display_name(strip_id_name)),
        escape_rna_name(modifier_name),
        identifier
    )
}

pub fn effect_property_input_path(strip_id_name: &str, identifier: &str) -> String {
    format!(
        "sequence_editor.strips_all[\"{}\"].properties.inputs.{}",
        escape_rna_name(strip_display_name(strip_id_name)),
        identifier
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceSocketStandIn {
    pub identifier: String,
    pub name: String,
    /// Whether the socket type provides compositor input SRNA.
    pub has_input_srna: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfacePanelStandIn {
    pub identifier: String,
    pub default_closed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SrnaProperty {
    pub identifier: String,
    pub label: String,
    pub description: Option<String>,
    pub struct_type: Option<String>,
    pub default_bool: Option<bool>,
    pub overridable_library: bool,
    pub no_deg_update: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedStruct {
    pub identifier: String,
    pub base: String,
    pub properties: Vec<SrnaProperty>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedTreeSrna {
    pub properties_struct: GeneratedStruct,
    pub inputs_struct: GeneratedStruct,
    pub panels_struct: GeneratedStruct,
    pub socket_structs: Vec<GeneratedStruct>,
}

fn pointer_property(identifier: &str, label: &str, description: &str, struct_type: &str) -> SrnaProperty {
    SrnaProperty {
        identifier: identifier.to_string(),
        label: label.to_string(),
        description: Some(description.to_string()),
        struct_type: Some(struct_type.to_string()),
        default_bool: None,
        overridable_library: true,
        no_deg_update: false,
    }
}

/// Create the generated RNA layout. Outputs get no SRNA upstream (unused
/// by the compositor). `properties_base` is the modifier/effect
/// properties struct identifier.
pub fn create_compositor_nodes_rna(
    inputs: &[InterfaceSocketStandIn],
    panels: &[InterfacePanelStandIn],
    properties_base: &str,
) -> GeneratedTreeSrna {
    let mut socket_structs = Vec::new();
    let mut inputs_struct = GeneratedStruct {
        identifier: "CompositorNodesInterfaceInputs".to_string(),
        base: "PropertyGroup".to_string(),
        properties: Vec::new(),
    };
    for socket in inputs {
        socket_structs.push(GeneratedStruct {
            identifier: socket.identifier.clone(),
            base: "PropertyGroup".to_string(),
            properties: Vec::new(),
        });
        inputs_struct.properties.push(SrnaProperty {
            identifier: socket.identifier.clone(),
            label: socket.name.clone(),
            description: None,
            struct_type: Some(socket.identifier.clone()),
            default_bool: None,
            overridable_library: false,
            no_deg_update: false,
        });
    }

    let mut panels_struct = GeneratedStruct {
        identifier: "CompositorNodesInterfacePanels".to_string(),
        base: "PropertyGroup".to_string(),
        properties: Vec::new(),
    };
    for panel in panels {
        panels_struct.properties.push(SrnaProperty {
            identifier: format!("open_{}", panel.identifier),
            label: "Is Open".to_string(),
            description: None,
            struct_type: None,
            default_bool: Some(!panel.default_closed),
            overridable_library: false,
            no_deg_update: true,
        });
    }

    let properties_struct = GeneratedStruct {
        identifier: "CompositorNodesInterface".to_string(),
        base: properties_base.to_string(),
        properties: vec![
            pointer_property(
                "inputs",
                "Inputs",
                "Settings for input sockets",
                "CompositorNodesInterfaceInputs",
            ),
            pointer_property(
                "panels",
                "Panels",
                "Settings for panels",
                "CompositorNodesInterfacePanels",
            ),
        ],
    };

    GeneratedTreeSrna { properties_struct, inputs_struct, panels_struct, socket_structs }
}

pub const MODIFIER_PROPERTIES_STRUCT: &str = "SequencerCompositorModifierProperties";
pub const EFFECT_PROPERTIES_STRUCT: &str = "SequencerCompositorEffectProperties";

pub fn create_compositor_nodes_rna_for_strip_modifier(
    inputs: &[InterfaceSocketStandIn],
    panels: &[InterfacePanelStandIn],
) -> GeneratedTreeSrna {
    create_compositor_nodes_rna(inputs, panels, MODIFIER_PROPERTIES_STRUCT)
}

pub fn create_compositor_nodes_rna_for_effect(
    inputs: &[InterfaceSocketStandIn],
    panels: &[InterfacePanelStandIn],
) -> GeneratedTreeSrna {
    create_compositor_nodes_rna(inputs, panels, EFFECT_PROPERTIES_STRUCT)
}

/// Find strip/modifier owning a system property: ancestor lookup first,
/// then a scan of all strips' modifiers (stand-in records).
pub fn find_strip_and_modifier<'a>(
    ancestor: Option<(&'a str, &'a str)>,
    strips: &[(&'a str, Vec<(&'a str, Vec<u64>)>)],
    property_id: u64,
) -> Option<(&'a str, &'a str)> {
    if let Some(found) = ancestor {
        return Some(found);
    }
    for (strip, modifiers) in strips {
        for (modifier, properties) in modifiers {
            if properties.contains(&property_id) {
                return Some((strip, modifier));
            }
        }
    }
    None
}

/// Find the compositor-effect strip owning a system property.
pub fn find_effect_strip<'a>(
    ancestor: Option<&'a str>,
    strips: &[(&'a str, bool, Vec<u64>)], // (name, is compositor effect, property ids)
    property_id: u64,
) -> Option<&'a str> {
    if let Some(strip) = ancestor {
        return Some(strip);
    }
    strips
        .iter()
        .find(|(_, is_effect, properties)| *is_effect && properties.contains(&property_id))
        .map(|(name, _, _)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_items() {
        assert_eq!(COMPOSITOR_NODES_INPUT_TYPE_ITEMS_FALLBACK[0].identifier, "FALLBACK");
        assert_eq!(COMPOSITOR_NODES_INPUT_TYPE_ITEMS_VALUE[0].value, 1);
        assert_eq!(
            COMPOSITOR_NODES_INPUT_TYPE_ITEMS_VALUE[0].description,
            "Pass a single value"
        );
    }

    #[test]
    fn paths() {
        assert_eq!(
            modifier_property_input_path("SQStrip", "Blur", "socket_1"),
            "sequence_editor.strips_all[\"Strip\"].modifiers[\"Blur\"].properties.inputs.socket_1"
        );
        assert_eq!(
            effect_property_input_path("SQStrip", "socket_1"),
            "sequence_editor.strips_all[\"Strip\"].properties.inputs.socket_1"
        );
    }

    #[test]
    fn generated_layout() {
        let inputs = vec![InterfaceSocketStandIn {
            identifier: "socket_1".into(),
            name: "Factor".into(),
            has_input_srna: true,
        }];
        let panels = vec![InterfacePanelStandIn {
            identifier: "panel_1".into(),
            default_closed: true,
        }];
        let generated = create_compositor_nodes_rna_for_strip_modifier(&inputs, &panels);
        assert_eq!(generated.properties_struct.base, MODIFIER_PROPERTIES_STRUCT);
        assert_eq!(generated.properties_struct.properties.len(), 2);
        assert_eq!(generated.inputs_struct.properties[0].label, "Factor");
        assert_eq!(generated.panels_struct.properties[0].identifier, "open_panel_1");
        assert_eq!(generated.panels_struct.properties[0].default_bool, Some(false));
        assert!(generated.panels_struct.properties[0].no_deg_update);
    }
}

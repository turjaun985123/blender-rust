//! Rust port of `source/blender/nodes/intern/scene_compositor_effect_inputs_srna.cc`: generated RNA for scene compositor effect inputs/panels.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/scene_compositor_effect_inputs_srna.cc";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: generated RNA structs represented as definition records";

pub const INTERFACE_STRUCT: &str = "SceneCompositorEffectInterface";
pub const INPUTS_STRUCT: &str = "SceneCompositorEffectInterfaceInputs";
pub const PANELS_STRUCT: &str = "SceneCompositorEffectInterfacePanels";
pub const NODE_INTERFACE_PANEL_DEFAULT_CLOSED: u32 = 1 << 0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceSocket { pub identifier: String, pub name: String, pub socket_type: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfacePanel { pub identifier: String, pub flag: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterfaceItem { Socket(InterfaceSocket), Panel(InterfacePanel) }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaProperty {
    pub identifier: String, pub label: String, pub description: String,
    pub kind: RnaKind, pub overridable_library: bool, pub no_deg_update: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RnaKind { Pointer { struct_name: String }, Bool { default_value: bool } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaStruct {
    pub name: String, pub base: String,
    pub properties: Vec<RnaProperty>, pub has_path_func: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeneratedTreeSrnaData {
    pub structs: Vec<RnaStruct>,
    pub properties_struct: Option<String>,
}

/// Escape a name for embedding in an RNA path string.
pub fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}
/// `compositor_effects["<effect>"].properties.inputs.<identifier>`
pub fn input_property_path(effect_name: &str, identifier: &str) -> String {
    format!("compositor_effects[\"{}\"].properties.inputs.{}", escape_name(effect_name), identifier)
}
fn get_input_socket_struct_rna(socket: &InterfaceSocket, generated: &mut GeneratedTreeSrnaData) -> String {
    generated.structs.push(RnaStruct {
        name: socket.identifier.clone(), base: "PropertyGroup".into(),
        properties: Vec::new(), has_path_func: true,
    });
    socket.identifier.clone()
}
fn create_inputs_srna(inputs: &[InterfaceSocket], generated: &mut GeneratedTreeSrnaData) -> String {
    let mut props = Vec::new();
    for socket in inputs {
        let struct_name = get_input_socket_struct_rna(socket, generated);
        props.push(RnaProperty {
            identifier: socket.identifier.clone(), label: socket.name.clone(),
            description: String::new(), kind: RnaKind::Pointer { struct_name },
            overridable_library: true, no_deg_update: false,
        });
    }
    generated.structs.push(RnaStruct { name: INPUTS_STRUCT.into(), base: "PropertyGroup".into(),
        properties: props, has_path_func: false });
    INPUTS_STRUCT.into()
}
fn create_panels_srna(items: &[InterfaceItem], generated: &mut GeneratedTreeSrnaData) -> String {
    let mut props = Vec::new();
    for item in items {
        if let InterfaceItem::Panel(panel) = item {
            props.push(RnaProperty {
                identifier: format!("open_{}", panel.identifier), label: "Is Open".into(),
                description: String::new(),
                kind: RnaKind::Bool { default_value: panel.flag & NODE_INTERFACE_PANEL_DEFAULT_CLOSED == 0 },
                overridable_library: false, no_deg_update: true,
            });
        }
    }
    generated.structs.push(RnaStruct { name: PANELS_STRUCT.into(), base: "PropertyGroup".into(),
        properties: props, has_path_func: false });
    PANELS_STRUCT.into()
}
/// Build the full generated RNA: interface struct with `inputs` and `panels` pointers.
pub fn create_scene_compositor_effect_inputs_srna(
    inputs: &[InterfaceSocket], items: &[InterfaceItem]) -> GeneratedTreeSrnaData {
    let mut generated = GeneratedTreeSrnaData::default();
    let inputs_struct = create_inputs_srna(inputs, &mut generated);
    let panels_struct = create_panels_srna(items, &mut generated);
    generated.structs.push(RnaStruct {
        name: INTERFACE_STRUCT.into(), base: "SceneCompositorEffectProperties".into(),
        has_path_func: false,
        properties: vec![
            RnaProperty { identifier: "inputs".into(), label: "Inputs".into(),
                description: "Settings for input sockets".into(),
                kind: RnaKind::Pointer { struct_name: inputs_struct },
                overridable_library: true, no_deg_update: false },
            RnaProperty { identifier: "panels".into(), label: "Panels".into(),
                description: "Settings for panels".into(),
                kind: RnaKind::Pointer { struct_name: panels_struct },
                overridable_library: true, no_deg_update: false },
        ],
    });
    generated.properties_struct = Some(INTERFACE_STRUCT.into());
    generated
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn generated_structs() {
        let inputs = vec![InterfaceSocket{identifier:"Image".into(),name:"Image".into(),socket_type:"NodeSocketColor".into()}];
        let items = vec![InterfaceItem::Panel(InterfacePanel{identifier:"p1".into(),flag:0}),
                         InterfaceItem::Panel(InterfacePanel{identifier:"p2".into(),flag:NODE_INTERFACE_PANEL_DEFAULT_CLOSED})];
        let g = create_scene_compositor_effect_inputs_srna(&inputs, &items);
        assert_eq!(g.properties_struct.as_deref(), Some(INTERFACE_STRUCT));
        let panels = g.structs.iter().find(|s| s.name == PANELS_STRUCT).unwrap();
        assert_eq!(panels.properties[0].identifier, "open_p1");
        assert_eq!(panels.properties[0].kind, RnaKind::Bool{default_value:true});
        assert_eq!(panels.properties[1].kind, RnaKind::Bool{default_value:false});
        assert_eq!(input_property_path("My \"Effect\"", "Image"),
                   "compositor_effects[\"My \\\"Effect\\\"\"].properties.inputs.Image");
    }
}

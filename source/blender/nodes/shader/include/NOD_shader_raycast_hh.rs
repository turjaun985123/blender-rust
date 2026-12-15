//! Rust port of `source/blender/nodes/shader/include/NOD_shader_raycast.hh`: sample-attribute socket-item accessor for the raycast shader node.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/include/NOD_shader_raycast.hh";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: blend write/read of items and RNA struct pointer substituted by named declarations";

/// Socket datatypes (DNA_node_types.h values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SocketDatatype { Float = 0, Vector = 1, Rgba = 2, Shader = 3, Boolean = 4, Int = 6 }
/// Custom-data types used by the items (DNA_customdata_types.h values).
pub const CD_PROP_FLOAT: i32 = 10;
pub const CD_PROP_COLOR: i32 = 47;
pub const CD_PROP_FLOAT3: i32 = 48;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeRaycastSampleAttributeItem {
    pub data_type: i8, pub identifier: i32, pub name: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeShaderRaycast {
    pub sample_attribute_items: Vec<NodeRaycastSampleAttributeItem>,
    pub active_index: i32,
    pub next_identifier: i32,
}

pub struct RaycastSampleAttributeItemsAccessor;
impl RaycastSampleAttributeItemsAccessor {
    pub const NODE_IDNAME: &'static str = "ShaderNodeRaycast";
    pub const HAS_TYPE: bool = true;
    pub const HAS_NAME: bool = true;
    pub const HAS_SINGLE_IDENTIFIER_STR: bool = false;
    pub const OP_ADD_ITEM: &'static str = "NODE_OT_sample_attribute_items_item_add";
    pub const OP_REMOVE_ITEM: &'static str = "NODE_OT_sample_attribute_items_item_remove";
    pub const OP_MOVE_ITEM: &'static str = "NODE_OT_sample_attribute_items_item_move";
    pub const UI_LIST: &'static str = "NODE_UL_capture_items_list";
    pub const RNA_ITEMS: &'static str = "sample_attribute_items";
    pub const RNA_ACTIVE_INDEX: &'static str = "active_index";
    /// Blend file IO entry points (declared upstream, defined elsewhere).
    pub const BLEND_WRITE_ITEM: &'static str = "blend_write_item";
    pub const BLEND_READ_DATA_ITEM: &'static str = "blend_read_data_item";

    pub fn copy_item(src: &NodeRaycastSampleAttributeItem) -> NodeRaycastSampleAttributeItem {
        src.clone() // the name string is duplicated, as upstream duplicates it
    }
    pub fn destruct_item(item: &mut NodeRaycastSampleAttributeItem) { item.name = None; }
    pub fn get_socket_type(item: &NodeRaycastSampleAttributeItem) -> Option<SocketDatatype> {
        custom_data_type_to_socket_type(item.data_type as i32)
    }
    pub fn supports_socket_type(socket_type: SocketDatatype) -> bool {
        matches!(socket_type, SocketDatatype::Float | SocketDatatype::Vector | SocketDatatype::Rgba)
    }
    /// Initialize an item from a socket type and name: assigns the next
    /// identifier and makes the name unique among the node's items.
    pub fn init_with_socket_type_and_name(storage: &mut NodeShaderRaycast,
                                          socket_type: SocketDatatype, name: &str)
        -> NodeRaycastSampleAttributeItem {
        let data_type = socket_type_to_custom_data_type(socket_type)
            .expect("supported socket type") as i8;
        let identifier = storage.next_identifier;
        storage.next_identifier += 1;
        let unique = make_unique_name(storage, name);
        NodeRaycastSampleAttributeItem { data_type, identifier, name: Some(unique) }
    }
    pub fn input_socket_identifier_for_item(item: &NodeRaycastSampleAttributeItem) -> String {
        format!("Value_{}", item.identifier)
    }
    pub fn output_socket_identifier_for_item(item: &NodeRaycastSampleAttributeItem) -> String {
        format!("Attribute_{}", item.identifier)
    }
    pub fn output_socket_identifier_for_item_alpha(item: &NodeRaycastSampleAttributeItem) -> String {
        debug_assert_eq!(item.data_type as i32, CD_PROP_COLOR);
        format!("Attribute_{}_Alpha", item.identifier)
    }
}

fn make_unique_name(storage: &NodeShaderRaycast, name: &str) -> String {
    let taken = |candidate: &str| storage.sample_attribute_items.iter()
        .any(|i| i.name.as_deref() == Some(candidate));
    if !taken(name) { return name.to_string(); }
    let mut suffix = 1;
    loop {
        let candidate = format!("{name}.{suffix:03}");
        if !taken(&candidate) { return candidate; }
        suffix += 1;
    }
}
pub fn custom_data_type_to_socket_type(data_type: i32) -> Option<SocketDatatype> {
    match data_type {
        CD_PROP_FLOAT => Some(SocketDatatype::Float),
        CD_PROP_FLOAT3 => Some(SocketDatatype::Vector),
        CD_PROP_COLOR => Some(SocketDatatype::Rgba),
        _ => None,
    }
}
pub fn socket_type_to_custom_data_type(socket_type: SocketDatatype) -> Option<i32> {
    match socket_type {
        SocketDatatype::Float => Some(CD_PROP_FLOAT),
        SocketDatatype::Vector => Some(CD_PROP_FLOAT3),
        SocketDatatype::Rgba => Some(CD_PROP_COLOR),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn accessor() {
        let mut storage = NodeShaderRaycast::default();
        let item = RaycastSampleAttributeItemsAccessor::init_with_socket_type_and_name(
            &mut storage, SocketDatatype::Rgba, "col");
        assert_eq!(item.identifier, 0);
        assert_eq!(RaycastSampleAttributeItemsAccessor::output_socket_identifier_for_item_alpha(&item),
                   "Attribute_0_Alpha");
        assert!(RaycastSampleAttributeItemsAccessor::supports_socket_type(SocketDatatype::Float));
        assert!(!RaycastSampleAttributeItemsAccessor::supports_socket_type(SocketDatatype::Int));
    }
}

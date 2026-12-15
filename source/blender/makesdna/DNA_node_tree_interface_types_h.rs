// Rust port of upstream Blender DNA header `DNA_node_tree_interface_types.h` (makesdna).
//
// DNA structs are the on-disk `.blend` data definitions: field order and the
// explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
// intent (alignment/padding) matches the C++ definition. C++ pointers become
// `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
// stored as remapped addresses, not inline data. Enums are transparent
// newtypes over their C++ underlying type so flag combinations and values
// without a named variant stay representable, exactly as in C++.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_node_tree_interface_types.h";
pub const ORIGINAL_LINES: usize = 523;
pub const STATUS: &str = "written-partial: C++ method declarations (definitions live outside this header) not ported — bNodeTreeInterfaceItem: set_selected; bNodeTreeInterfaceSocket: description, init_from_socket_instance, name, set_socket_type, socket_color, socket_typeinfo, update_socket_type; bNodeTreeInterfacePanel: add_item, clear, contains, contains_recursive, description, find_parent_recursive, find_valid_insert_position_for_item, foreach_item, header_toggle_socket, insert_item, item_at_index, item_index, item_position, items, items_range, move_item, name, remove_item; bNodeTreeInterface: active_item, active_item_set, add_item_copy, add_panel, add_socket, clear_items, copy_data, ensure_items_cache, find_item, find_item_index, find_item_parent, find_item_position, foreach_id, foreach_item, free_data, get_item_at_index, init_data, input_index_by_identifier, insert_item_copy, insert_panel, insert_socket, items_cache_is_available, move_item, move_item_to_parent, output_index_by_identifier, read_data, remove_item, requires_dependent_tree_updates, reset_interface_changed, tag_interface_changed, tag_item_property_changed, tag_items_changed, tag_items_changed_generic, tag_missing_runtime_data, write";

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct BlendDataReader { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct BlendWriter { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ID { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct IDProperty { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct LibraryForeachIDData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeSocket { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeSocketType { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTreeInterfaceRuntime { pub _placeholder: [u8; 0] }

/// DNA enum `NodeTreeInterfaceItemType` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeTreeInterfaceItemType(pub i8);
impl NodeTreeInterfaceItemType {
    pub const Panel: Self = Self((0) as i8);
    pub const Socket: Self = Self((1) as i8);
}
impl core::ops::BitOr for NodeTreeInterfaceItemType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeTreeInterfaceItemType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeTreeInterfaceItemType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeTreeInterfaceItemType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeTreeInterfaceItemType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeTreeInterfaceItemType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `bNodeTreeInterfaceItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeTreeInterfaceItem {
    pub item_type: NodeTreeInterfaceItemType,
    pub _pad: [u8; 7],
}
impl Default for bNodeTreeInterfaceItem {
    fn default() -> Self {
        Self {
            item_type: NodeTreeInterfaceItemType((NodeTreeInterfaceItemType::Panel.0) as i8),
            _pad: [0; 7],
        }
    }
}

/// DNA enum `NodeTreeInterfaceSocketFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeTreeInterfaceSocketFlag(pub i32);
impl NodeTreeInterfaceSocketFlag {
    pub const NODE_INTERFACE_SOCKET_INPUT: Self = Self((1 << 0) as i32);
    pub const NODE_INTERFACE_SOCKET_OUTPUT: Self = Self((1 << 1) as i32);
    pub const NODE_INTERFACE_SOCKET_HIDE_VALUE: Self = Self((1 << 2) as i32);
    pub const NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER: Self = Self((1 << 3) as i32);
    pub const NODE_INTERFACE_SOCKET_COMPACT: Self = Self((1 << 4) as i32);
    pub const NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY: Self = Self((1 << 5) as i32);
    pub const NODE_INTERFACE_SOCKET_LAYER_SELECTION: Self = Self((1 << 6) as i32);
    pub const NODE_INTERFACE_SOCKET_INSPECT: Self = Self((1 << 7) as i32);
    pub const NODE_INTERFACE_SOCKET_PANEL_TOGGLE: Self = Self((1 << 8) as i32);
    pub const NODE_INTERFACE_SOCKET_MENU_EXPANDED: Self = Self((1 << 9) as i32);
    pub const NODE_INTERFACE_SOCKET_OPTIONAL_LABEL: Self = Self((1 << 10) as i32);
    pub const NODE_INTERFACE_SOCKET_SELECT: Self = Self((1 << 11) as i32);
    pub const NODE_INTERFACE_SOCKET_ALWAYS_EXPANDED: Self = Self((1 << 12) as i32);
}
impl core::ops::BitOr for NodeTreeInterfaceSocketFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeTreeInterfaceSocketFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeTreeInterfaceSocketFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeTreeInterfaceSocketFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeTreeInterfaceSocketFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeTreeInterfaceSocketFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeSocketInterfaceStructureType` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeSocketInterfaceStructureType(pub i8);
impl NodeSocketInterfaceStructureType {
    pub const Auto: Self = Self((0) as i8);
    pub const Single: Self = Self((1) as i8);
    pub const Dynamic: Self = Self((2) as i8);
    pub const Field: Self = Self((3) as i8);
    pub const Grid: Self = Self((4) as i8);
    pub const List: Self = Self((5) as i8);
}
impl core::ops::BitOr for NodeSocketInterfaceStructureType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeSocketInterfaceStructureType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeSocketInterfaceStructureType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeSocketInterfaceStructureType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeSocketInterfaceStructureType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeSocketInterfaceStructureType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `StructureType` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct StructureType(pub i8);
impl StructureType {
    pub const Single: Self = Self(((NodeSocketInterfaceStructureType::Single.0)) as i8);
    pub const Dynamic: Self = Self(((NodeSocketInterfaceStructureType::Dynamic.0)) as i8);
    pub const Field: Self = Self(((NodeSocketInterfaceStructureType::Field.0)) as i8);
    pub const Grid: Self = Self(((NodeSocketInterfaceStructureType::Grid.0)) as i8);
    pub const List: Self = Self(((NodeSocketInterfaceStructureType::List.0)) as i8);
}
impl core::ops::BitOr for StructureType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for StructureType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for StructureType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for StructureType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for StructureType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for StructureType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeTreeInterfacePanelFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeTreeInterfacePanelFlag(pub i32);
impl NodeTreeInterfacePanelFlag {
    pub const NODE_INTERFACE_PANEL_DEFAULT_CLOSED: Self = Self((1 << 0) as i32);
    pub const NODE_INTERFACE_PANEL_ALLOW_CHILD_PANELS_LEGACY: Self = Self((1 << 1) as i32);
    pub const NODE_INTERFACE_PANEL_ALLOW_SOCKETS_AFTER_PANELS: Self = Self((1 << 2) as i32);
    pub const NODE_INTERFACE_PANEL_IS_COLLAPSED: Self = Self((1 << 3) as i32);
    pub const NODE_INTERFACE_PANEL_SELECT: Self = Self((1 << 4) as i32);
}
impl core::ops::BitOr for NodeTreeInterfacePanelFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeTreeInterfacePanelFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeTreeInterfacePanelFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeTreeInterfacePanelFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeTreeInterfacePanelFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeTreeInterfacePanelFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeDefaultInputType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeDefaultInputType(pub i16);
impl NodeDefaultInputType {
    pub const NODE_DEFAULT_INPUT_VALUE: Self = Self((0) as i16);
    pub const NODE_DEFAULT_INPUT_INDEX_FIELD: Self = Self((1) as i16);
    pub const NODE_DEFAULT_INPUT_ID_INDEX_FIELD: Self = Self((2) as i16);
    pub const NODE_DEFAULT_INPUT_NORMAL_FIELD: Self = Self((3) as i16);
    pub const NODE_DEFAULT_INPUT_POSITION_FIELD: Self = Self((4) as i16);
    pub const NODE_DEFAULT_INPUT_INSTANCE_TRANSFORM_FIELD: Self = Self((5) as i16);
    pub const NODE_DEFAULT_INPUT_HANDLE_LEFT_FIELD: Self = Self((6) as i16);
    pub const NODE_DEFAULT_INPUT_HANDLE_RIGHT_FIELD: Self = Self((7) as i16);
    pub const NODE_DEFAULT_INPUT_SCENE_FRAME: Self = Self((8) as i16);
    pub const NODE_DEFAULT_INPUT_UNIFORM_IMAGE_COORDINATES: Self = Self((9) as i16);
    pub const NODE_DEFAULT_INPUT_SELF_OBJECT: Self = Self((10) as i16);
}
impl core::ops::BitOr for NodeDefaultInputType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeDefaultInputType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeDefaultInputType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeDefaultInputType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeDefaultInputType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeDefaultInputType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `bNodeTreeInterfaceSocket`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct bNodeTreeInterfaceSocket {
    pub item: bNodeTreeInterfaceItem,
    pub name_: Option<Box<[u8]>>,
    pub description_: Option<Box<[u8]>>,
    pub socket_type: Option<Box<[u8]>>,
    pub flag: NodeTreeInterfaceSocketFlag,
    pub attribute_domain: i16,
    pub default_input: NodeDefaultInputType,
    pub default_attribute_name: Option<Box<[u8]>>,
    pub identifier: Option<Box<[u8]>>,
    pub socket_data: Option<Box<core::ffi::c_void>>,
    pub properties: Option<Box<IDProperty>>,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub is_pixel_socket_forward_compat: i8,
    pub _pad: [u8; 6],
}
impl Default for bNodeTreeInterfaceSocket {
    fn default() -> Self {
        Self {
            item: Default::default(),
            name_: None,
            description_: None,
            socket_type: None,
            flag: NodeTreeInterfaceSocketFlag(0),
            attribute_domain: (0) as i16,
            default_input: NodeDefaultInputType((NodeDefaultInputType::NODE_DEFAULT_INPUT_VALUE.0) as i16),
            default_attribute_name: None,
            identifier: None,
            socket_data: None,
            properties: None,
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            is_pixel_socket_forward_compat: 0,
            _pad: [0; 6],
        }
    }
}

/// DNA struct `bNodeTreeInterfacePanel`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeTreeInterfacePanel {
    pub item: bNodeTreeInterfaceItem,
    pub name_: Option<Box<[u8]>>,
    pub description_: Option<Box<[u8]>>,
    pub flag: NodeTreeInterfacePanelFlag,
    pub _pad: [u8; 4],
    pub items_array: Option<Box<Option<Box<bNodeTreeInterfaceItem>>>>,
    pub items_num: i32,
    pub identifier: i32,
}
impl Default for bNodeTreeInterfacePanel {
    fn default() -> Self {
        Self {
            item: Default::default(),
            name_: None,
            description_: None,
            flag: NodeTreeInterfacePanelFlag(0),
            _pad: [0; 4],
            items_array: None,
            items_num: (0) as i32,
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `bNodeTreeInterface`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeTreeInterface {
    pub root_panel: bNodeTreeInterfacePanel,
    pub active_index: i32,
    pub next_uid: i32,
    pub runtime: Option<Box<bNodeTreeInterfaceRuntime>>,
}
impl Default for bNodeTreeInterface {
    fn default() -> Self {
        Self {
            root_panel: Default::default(),
            active_index: (0) as i32,
            next_uid: (0) as i32,
            runtime: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = bNodeTreeInterfaceItem::default();
        let _ = bNodeTreeInterfaceSocket::default();
        let _ = bNodeTreeInterfacePanel::default();
        let _ = bNodeTreeInterface::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(NodeTreeInterfaceItemType::Panel.0, 0 as i8);
        assert_eq!(NodeTreeInterfaceItemType::Socket.0, 1 as i8);
        assert_eq!(NodeTreeInterfaceSocketFlag::NODE_INTERFACE_SOCKET_INPUT.0, 1 as i32);
        assert_eq!(NodeTreeInterfaceSocketFlag::NODE_INTERFACE_SOCKET_OUTPUT.0, 2 as i32);
        assert_eq!(NodeTreeInterfaceSocketFlag::NODE_INTERFACE_SOCKET_HIDE_VALUE.0, 4 as i32);
        assert_eq!(NodeSocketInterfaceStructureType::Auto.0, 0 as i8);
        assert_eq!(NodeSocketInterfaceStructureType::Single.0, 1 as i8);
        assert_eq!(NodeSocketInterfaceStructureType::Dynamic.0, 2 as i8);
        assert_eq!(StructureType::Single.0, 1 as i8);
        assert_eq!(StructureType::Dynamic.0, 2 as i8);
        assert_eq!(StructureType::Field.0, 3 as i8);
        assert_eq!(NodeTreeInterfacePanelFlag::NODE_INTERFACE_PANEL_DEFAULT_CLOSED.0, 1 as i32);
        assert_eq!(NodeTreeInterfacePanelFlag::NODE_INTERFACE_PANEL_ALLOW_CHILD_PANELS_LEGACY.0, 2 as i32);
        assert_eq!(NodeTreeInterfacePanelFlag::NODE_INTERFACE_PANEL_ALLOW_SOCKETS_AFTER_PANELS.0, 4 as i32);
        assert_eq!(NodeDefaultInputType::NODE_DEFAULT_INPUT_VALUE.0, 0 as i16);
        assert_eq!(NodeDefaultInputType::NODE_DEFAULT_INPUT_INDEX_FIELD.0, 1 as i16);
        assert_eq!(NodeDefaultInputType::NODE_DEFAULT_INPUT_ID_INDEX_FIELD.0, 2 as i16);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for bNodeTreeInterfaceSocket {
    fn clone(&self) -> Self {
        Self { item: self.item.clone(), name_: self.name_.clone(), description_: self.description_.clone(), socket_type: self.socket_type.clone(), flag: self.flag.clone(), attribute_domain: self.attribute_domain.clone(), default_input: self.default_input.clone(), default_attribute_name: self.default_attribute_name.clone(), identifier: self.identifier.clone(), socket_data: None, properties: self.properties.clone(), structure_type: self.structure_type.clone(), is_pixel_socket_forward_compat: self.is_pixel_socket_forward_compat.clone(), _pad: self._pad.clone() }
    }
}
impl PartialEq for bNodeTreeInterfaceSocket {
    fn eq(&self, other: &Self) -> bool {
        self.item == other.item && self.name_ == other.name_ && self.description_ == other.description_ && self.socket_type == other.socket_type && self.flag == other.flag && self.attribute_domain == other.attribute_domain && self.default_input == other.default_input && self.default_attribute_name == other.default_attribute_name && self.identifier == other.identifier && match (&self.socket_data, &other.socket_data) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.properties == other.properties && self.structure_type == other.structure_type && self.is_pixel_socket_forward_compat == other.is_pixel_socket_forward_compat && self._pad == other._pad
    }
}

// Rust port of upstream Blender DNA header `DNA_node_types.h` (makesdna).
//
// DNA structs are the on-disk `.blend` data definitions: field order and the
// explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
// intent (alignment/padding) matches the C++ definition. C++ pointers become
// `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
// stored as remapped addresses, not inline data. Enums are transparent
// newtypes over their C++ underlying type so flag combinations and values
// without a named variant stay representable, exactly as in C++.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_node_types.h";
pub const ORIGINAL_LINES: usize = 4063;
pub const STATUS: &str = "written-partial: embedded neighbour struct(s) as zero-size placeholders (layout/size not reproduced): ColorManagedViewSettings, ColorMapping, ID, ImageFormatData, ImageUser, TexMapping, TextboxState, bNodeTreeInterface; C++ method declarations (definitions live outside this header) not ported — bNodeSocket: affects_node_output, default_value_typed, directly_linked_links, directly_linked_sockets, identifier_ustr, index, index_in_all_inputs, index_in_all_outputs, index_in_tree, inferred_socket_visibility, internal_link_input, is_available, is_directly_linked, is_icon_visible, is_inactive, is_input, is_logically_linked, is_multi_input, is_output, is_panel_collapsed, is_user_hidden, is_visible, logically_linked_sockets, may_be_field, owner_node, owner_tree; bNodePanelState: has_visible_content, is_collapsed, is_parent_collapsed; bNode: declaration, direct_children_in_frame, index, input_by_identifier, input_socket, input_socket_indices_in_all_inputs, input_socket_indices_in_tree, input_sockets, internal_links, is_custom_group, is_dangling_reroute, is_frame, is_group, is_group_input, is_group_output, is_muted, is_reroute, is_selected, is_type, is_undefined, label_or_name, output_by_identifier, output_socket, output_socket_indices_in_all_outputs, output_socket_indices_in_tree, output_sockets, owner_tree, panel_states, socket_by_decl; bNodeLink: is_available, is_muted, is_used; bNestedNodePath: hash, operator==; bNodeTree: all_input_sockets, all_links, all_nodes, all_output_sockets, all_sockets, ensure_interface_cache, ensure_topology_cache, find_nested_node, find_nested_node_ref, group_input_nodes, group_nodes, group_output_node, has_available_link_cycle, has_undefined_nodes_or_sockets, interface_input_index, interface_input_index_by_identifier, interface_inputs, interface_item_index, interface_items, interface_output_index, interface_output_index_by_identifier, interface_outputs, nested_node_ref_from_node_id_path, nested_node_refs_span, node_by_id, node_id_path_from_nested_node_ref, nodes_by_type, root_frames, toposort_left_to_right, toposort_right_to_left, zones; bNodeSocketValueMenu: has_conflict; NodeEnumDefinition: items; NodeGeometrySimulationOutput: items_span; NodeGeometryRepeatOutput: items_span; NodeIndexSwitch: items_span; NodeCombineList: items_span; NodeGeometryRasterizePoints: items_span";

/// Build a fixed-size DNA char array from a byte string, zero-padded
/// (the C++ `char name[N] = "..."` initializer).
pub const fn dna_char_array<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < s.len() && i < N { out[i] = s[i]; i += 1; }
    out
}

/// DNA intrusive doubly-linked list head (first/last node handles).
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: Option<Box<T>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBase {
    pub first: Option<Box<OpaqueListNode>>,
    pub last: Option<Box<OpaqueListNode>>,
}
/// Placeholder node type for the untyped `ListBase`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OpaqueListNode { pub _placeholder: [u8; 0] }

/// Neighbour DNA value type duplicated locally (rctf).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct rctf { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct AnimData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Collection { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ColorBand { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ColorManagedViewSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ColorMapping { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct CurveMapping { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ID { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct IDProperty { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ImBuf { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Image { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ImageFormatData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ImageUser { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct IndexRange { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Mask { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Material { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MutableSpan { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct NodeDeclaration { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Object { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct PreviewImage { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct RuntimeNodeEnumItems { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Scene { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SocketDeclaration { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Span { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct StringRef { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct StringRefNull { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Tex { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct TexMapping { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Text { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct TextboxState { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct VFont { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bGPdata { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeInternalLink { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeRuntime { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeSocketRuntime { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeSocketType { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTreeInterface { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTreeRuntime { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTreeType { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTreeZone { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTreeZones { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeType { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bSound { pub _placeholder: [u8; 0] }

// Constants from `#define`s in the original header.
pub const NODE_MAXSTR: i32 = 64;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_ALL: i32 = ((NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X.0 | NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y.0 | NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z.0)) as i32;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_ALL: i32 = ((NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X.0 | NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y.0 | NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z.0)) as i32;
pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_ALL: i32 = ((NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X.0 | NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y.0 | NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z.0)) as i32;
pub const SHD_SHEEN_ASHIKHMIN: i32 = 0;
pub const SHD_SHEEN_MICROFIBER: i32 = 1;
pub const CMP_NODE_MASK_MBLUR_SAMPLES_MAX: i32 = 64;

/// DNA enum `NodeSocketInterfaceStructureType` (C++ underlying type `int8_t`) (duplicated from DNA_node_tree_interface_types.h).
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

/// DNA enum `eNodeStack_Datatype` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeStack_Datatype(pub i16);
impl eNodeStack_Datatype {
    pub const NS_OSA_VECTORS: Self = Self((1) as i16);
    pub const NS_OSA_VALUES: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodeStack_Datatype { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeStack_Datatype { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeStack_Datatype { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeStack_Datatype { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeStack_Datatype { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeStack_Datatype { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSocket_ConversionRule` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSocket_ConversionRule(pub i16);
impl eNodeSocket_ConversionRule {
    pub const NS_CR_CENTER: Self = Self((0) as i16);
    pub const NS_CR_NONE: Self = Self((1) as i16);
    pub const NS_CR_FIT_WIDTH: Self = Self((2) as i16);
    pub const NS_CR_FIT_HEIGHT: Self = Self((3) as i16);
    pub const NS_CR_FIT: Self = Self((4) as i16);
    pub const NS_CR_STRETCH: Self = Self((5) as i16);
}
impl core::ops::BitOr for eNodeSocket_ConversionRule { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSocket_ConversionRule { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSocket_ConversionRule { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSocket_ConversionRule { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSocket_ConversionRule { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSocket_ConversionRule { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSocketDatatype` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSocketDatatype(pub i16);
impl eNodeSocketDatatype {
    pub const SOCK_CUSTOM: Self = Self((- 1) as i16);
    pub const SOCK_FLOAT: Self = Self((0) as i16);
    pub const SOCK_VECTOR: Self = Self((1) as i16);
    pub const SOCK_RGBA: Self = Self((2) as i16);
    pub const SOCK_SHADER: Self = Self((3) as i16);
    pub const SOCK_BOOLEAN: Self = Self((4) as i16);
    pub const SOCK_INT: Self = Self((6) as i16);
    pub const SOCK_STRING: Self = Self((7) as i16);
    pub const SOCK_OBJECT: Self = Self((8) as i16);
    pub const SOCK_IMAGE: Self = Self((9) as i16);
    pub const SOCK_GEOMETRY: Self = Self((10) as i16);
    pub const SOCK_COLLECTION: Self = Self((11) as i16);
    pub const SOCK_TEXTURE: Self = Self((12) as i16);
    pub const SOCK_MATERIAL: Self = Self((13) as i16);
    pub const SOCK_ROTATION: Self = Self((14) as i16);
    pub const SOCK_MENU: Self = Self((15) as i16);
    pub const SOCK_MATRIX: Self = Self((16) as i16);
    pub const SOCK_BUNDLE: Self = Self((17) as i16);
    pub const SOCK_CLOSURE: Self = Self((18) as i16);
    pub const SOCK_FONT: Self = Self((19) as i16);
    pub const SOCK_SCENE: Self = Self((20) as i16);
    pub const SOCK_TEXT_ID: Self = Self((21) as i16);
    pub const SOCK_MASK: Self = Self((22) as i16);
    pub const SOCK_SOUND: Self = Self((23) as i16);
    pub const SOCK_INT_VECTOR: Self = Self((24) as i16);
    pub const SOCK_DYNAMIC: Self = Self((25) as i16);
}
impl core::ops::BitOr for eNodeSocketDatatype { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSocketDatatype { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSocketDatatype { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSocketDatatype { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSocketDatatype { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSocketDatatype { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSocketDisplayShape` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSocketDisplayShape(pub i8);
impl eNodeSocketDisplayShape {
    pub const SOCK_DISPLAY_SHAPE_CIRCLE: Self = Self((0) as i8);
    pub const SOCK_DISPLAY_SHAPE_SQUARE: Self = Self((1) as i8);
    pub const SOCK_DISPLAY_SHAPE_DIAMOND: Self = Self((2) as i8);
    pub const SOCK_DISPLAY_SHAPE_CIRCLE_DOT: Self = Self((3) as i8);
    pub const SOCK_DISPLAY_SHAPE_SQUARE_DOT: Self = Self((4) as i8);
    pub const SOCK_DISPLAY_SHAPE_DIAMOND_DOT: Self = Self((5) as i8);
    pub const SOCK_DISPLAY_SHAPE_LINE: Self = Self((6) as i8);
    pub const SOCK_DISPLAY_SHAPE_VOLUME_GRID: Self = Self((7) as i8);
    pub const SOCK_DISPLAY_SHAPE_LIST: Self = Self((8) as i8);
}
impl core::ops::BitOr for eNodeSocketDisplayShape { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSocketDisplayShape { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSocketDisplayShape { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSocketDisplayShape { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSocketDisplayShape { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSocketDisplayShape { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSocketInOut` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSocketInOut(pub i16);
impl eNodeSocketInOut {
    pub const SOCK_IN: Self = Self((1 << 0) as i16);
    pub const SOCK_OUT: Self = Self((1 << 1) as i16);
}
impl core::ops::BitOr for eNodeSocketInOut { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSocketInOut { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSocketInOut { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSocketInOut { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSocketInOut { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSocketInOut { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSocketFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSocketFlag(pub i16);
impl eNodeSocketFlag {
    pub const SOCK_SELECT: Self = Self(((1 << 0)) as i16);
    pub const SOCK_HIDDEN: Self = Self(((1 << 1)) as i16);
    pub const SOCK_IS_LINKED: Self = Self(((1 << 2)) as i16);
    pub const SOCK_UNAVAIL: Self = Self(((1 << 3)) as i16);
    pub const SOCK_GIZMO_PIN: Self = Self(((1 << 4)) as i16);
    pub const SOCK_COLLAPSED: Self = Self(((1 << 6)) as i16);
    pub const SOCK_HIDE_VALUE: Self = Self(((1 << 7)) as i16);
    pub const SOCK_AUTO_HIDDEN__DEPRECATED: Self = Self(((1 << 8)) as i16);
    pub const SOCK_NO_INTERNAL_LINK_LEGACY: Self = Self(((1 << 9)) as i16);
    pub const SOCK_COMPACT_LEGACY: Self = Self(((1 << 10)) as i16);
    pub const SOCK_MULTI_INPUT: Self = Self(((1 << 11)) as i16);
    pub const SOCK_HIDE_LABEL_LEGACY: Self = Self(((1 << 12)) as i16);
    pub const SOCK_HIDE_IN_MODIFIER: Self = Self(((1 << 13)) as i16);
    pub const SOCK_PANEL_COLLAPSED: Self = Self(((1 << 14)) as i16);
}
impl core::ops::BitOr for eNodeSocketFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSocketFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSocketFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSocketFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSocketFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSocketFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodePanelFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodePanelFlag(pub i8);
impl eNodePanelFlag {
    pub const NODE_PANEL_COLLAPSED: Self = Self(((1 << 0)) as i8);
    pub const NODE_PANEL_PARENT_COLLAPSED: Self = Self(((1 << 1)) as i8);
    pub const NODE_PANEL_CONTENT_VISIBLE: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for eNodePanelFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodePanelFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodePanelFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodePanelFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodePanelFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodePanelFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eViewerNodeShortcut` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eViewerNodeShortcut(pub i32);
impl eViewerNodeShortcut {
    pub const NODE_VIEWER_SHORTCUT_NONE: Self = Self((0) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_1: Self = Self((1) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_2: Self = Self((2) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_3: Self = Self((3) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_4: Self = Self((4) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_5: Self = Self((5) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_6: Self = Self((6) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_7: Self = Self((7) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_8: Self = Self((8) as i32);
    pub const NODE_VIEWER_SHORTCUT_SLOT_9: Self = Self((9) as i32);
}
impl core::ops::BitOr for eViewerNodeShortcut { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewerNodeShortcut { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewerNodeShortcut { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewerNodeShortcut { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eViewerNodeShortcut { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eViewerNodeShortcut { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeWarningPropagation` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeWarningPropagation(pub i8);
impl NodeWarningPropagation {
    pub const NODE_WARNING_PROPAGATION_ALL: Self = Self((0) as i8);
    pub const NODE_WARNING_PROPAGATION_NONE: Self = Self((1) as i8);
    pub const NODE_WARNING_PROPAGATION_ONLY_ERRORS: Self = Self((2) as i8);
    pub const NODE_WARNING_PROPAGATION_ONLY_ERRORS_AND_WARNINGS: Self = Self((3) as i8);
}
impl core::ops::BitOr for NodeWarningPropagation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeWarningPropagation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeWarningPropagation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeWarningPropagation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeWarningPropagation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeWarningPropagation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNode_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNode_Flag(pub i32);
impl eNode_Flag {
    pub const NODE_SELECT: Self = Self((1 << 0) as i32);
    pub const NODE_OPTIONS: Self = Self((1 << 1) as i32);
    pub const NODE_PREVIEW: Self = Self((1 << 2) as i32);
    pub const NODE_COLLAPSED: Self = Self((1 << 3) as i32);
    pub const NODE_ACTIVE: Self = Self((1 << 4) as i32);
    pub const NODE_DO_OUTPUT: Self = Self((1 << 6) as i32);
    pub const NODE_TEST: Self = Self((1 << 8) as i32);
    pub const NODE_MUTED: Self = Self((1 << 9) as i32);
    pub const NODE_ACTIVE_TEXTURE: Self = Self((1 << 14) as i32);
    pub const NODE_CUSTOM_COLOR: Self = Self((1 << 15) as i32);
    pub const NODE_INIT: Self = Self((1 << 16) as i32);
    pub const NODE_ACTIVE_PAINT_CANVAS: Self = Self((1 << 19) as i32);
}
impl core::ops::BitOr for eNode_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNode_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNode_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNode_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNode_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNode_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNode_Update` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNode_Update(pub i16);
impl eNode_Update {
    pub const NODE_UPDATE_ID: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNode_Update { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNode_Update { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNode_Update { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNode_Update { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNode_Update { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNode_Update { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeLink_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeLink_Flag(pub i32);
impl eNodeLink_Flag {
    pub const NODE_LINK_INSERT_TARGET: Self = Self((1 << 0) as i32);
    pub const NODE_LINK_VALID: Self = Self((1 << 1) as i32);
    pub const NODE_LINK_TEST: Self = Self((1 << 2) as i32);
    pub const NODE_LINK_TEMP_HIGHLIGHT: Self = Self((1 << 3) as i32);
    pub const NODE_LINK_MUTED: Self = Self((1 << 4) as i32);
    pub const NODE_LINK_INSERT_TARGET_INVALID: Self = Self((1 << 5) as i32);
}
impl core::ops::BitOr for eNodeLink_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeLink_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeLink_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeLink_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeLink_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeLink_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeTree_Type` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeTree_Type(pub i32);
impl eNodeTree_Type {
    pub const NTREE_UNDEFINED: Self = Self((- 2) as i32);
    pub const NTREE_CUSTOM: Self = Self((- 1) as i32);
    pub const NTREE_SHADER: Self = Self((0) as i32);
    pub const NTREE_COMPOSIT: Self = Self((1) as i32);
    pub const NTREE_TEXTURE: Self = Self((2) as i32);
    pub const NTREE_GEOMETRY: Self = Self((3) as i32);
}
impl core::ops::BitOr for eNodeTree_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeTree_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeTree_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeTree_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeTree_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeTree_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeTree_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeTree_Flag(pub i32);
impl eNodeTree_Flag {
    pub const NTREE_DS_EXPAND: Self = Self((1 << 0) as i32);
    pub const NTREE_UNUSED_2: Self = Self((1 << 2) as i32);
    pub const NTREE_VIEWER_BORDER: Self = Self((1 << 4) as i32);
    pub const NTREE_IS_GPU_SHADER_INTERNAL: Self = Self((1 << 6) as i32);
}
impl core::ops::BitOr for eNodeTree_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeTree_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeTree_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeTree_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeTree_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeTree_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeTreeRuntimeFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeTreeRuntimeFlag(pub i32);
impl eNodeTreeRuntimeFlag {
    pub const NTREE_RUNTIME_FLAG_HAS_IMAGE_ANIMATION: Self = Self((1 << 0) as i32);
    pub const NTREE_RUNTIME_FLAG_HAS_MATERIAL_OUTPUT: Self = Self((1 << 1) as i32);
    pub const NTREE_RUNTIME_FLAG_HAS_SIMULATION_ZONE: Self = Self((1 << 2) as i32);
}
impl core::ops::BitOr for eNodeTreeRuntimeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeTreeRuntimeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeTreeRuntimeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeTreeRuntimeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeTreeRuntimeFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeTreeRuntimeFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeAssetTraitFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeAssetTraitFlag(pub i32);
impl GeometryNodeAssetTraitFlag {
    pub const GEO_NODE_ASSET_TOOL: Self = Self(((1 << 0)) as i32);
    pub const GEO_NODE_ASSET_EDIT: Self = Self(((1 << 1)) as i32);
    pub const GEO_NODE_ASSET_SCULPT: Self = Self(((1 << 2)) as i32);
    pub const GEO_NODE_ASSET_MESH: Self = Self(((1 << 3)) as i32);
    pub const GEO_NODE_ASSET_CURVE: Self = Self(((1 << 4)) as i32);
    pub const GEO_NODE_ASSET_POINTCLOUD: Self = Self(((1 << 5)) as i32);
    pub const GEO_NODE_ASSET_MODIFIER: Self = Self(((1 << 6)) as i32);
    pub const GEO_NODE_ASSET_OBJECT: Self = Self(((1 << 7)) as i32);
    pub const GEO_NODE_ASSET_WAIT_FOR_CURSOR: Self = Self(((1 << 8)) as i32);
    pub const GEO_NODE_ASSET_GREASE_PENCIL: Self = Self(((1 << 9)) as i32);
    pub const GEO_NODE_ASSET_PAINT: Self = Self(((1 << 10)) as i32);
    pub const GEO_NODE_ASSET_HIDE_MODIFIER_MANAGE_PANEL: Self = Self(((1 << 11)) as i32);
}
impl core::ops::BitOr for GeometryNodeAssetTraitFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeAssetTraitFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeAssetTraitFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeAssetTraitFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeAssetTraitFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeAssetTraitFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CompositorNodeAssetTraitFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CompositorNodeAssetTraitFlag(pub i32);
impl CompositorNodeAssetTraitFlag {
    pub const COMPOSIT_NODE_ASSET_STRIP_MODIFIER: Self = Self(((1 << 0)) as i32);
    pub const COMPOSIT_NODE_ASSET_SCENE_EFFECT: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for CompositorNodeAssetTraitFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CompositorNodeAssetTraitFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CompositorNodeAssetTraitFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CompositorNodeAssetTraitFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CompositorNodeAssetTraitFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CompositorNodeAssetTraitFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeMaskType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeMaskType(pub i32);
impl CMPNodeMaskType {
    pub const CMP_NODE_MASKTYPE_ADD: Self = Self((0) as i32);
    pub const CMP_NODE_MASKTYPE_SUBTRACT: Self = Self((1) as i32);
    pub const CMP_NODE_MASKTYPE_MULTIPLY: Self = Self((2) as i32);
    pub const CMP_NODE_MASKTYPE_NOT: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeMaskType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeMaskType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeMaskType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeMaskType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeMaskType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeMaskType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeDilateErodeMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeDilateErodeMethod(pub i32);
impl CMPNodeDilateErodeMethod {
    pub const CMP_NODE_DILATE_ERODE_STEP: Self = Self((0) as i32);
    pub const CMP_NODE_DILATE_ERODE_DISTANCE_THRESHOLD: Self = Self((1) as i32);
    pub const CMP_NODE_DILATE_ERODE_DISTANCE: Self = Self((2) as i32);
    pub const CMP_NODE_DILATE_ERODE_DISTANCE_FEATHER: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeDilateErodeMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeDilateErodeMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeDilateErodeMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeDilateErodeMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeDilateErodeMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeDilateErodeMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeInpaint_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeInpaint_Type(pub i16);
impl eNodeInpaint_Type {
    pub const CMP_NODE_INPAINT_SIMPLE: Self = Self((0) as i16);
}
impl core::ops::BitOr for eNodeInpaint_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeInpaint_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeInpaint_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeInpaint_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeInpaint_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeInpaint_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeMaskFlags` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeMaskFlags(pub i32);
impl CMPNodeMaskFlags {
    pub const CMP_NODE_MASK_FLAG_NO_FEATHER: Self = Self(((1 << 1)) as i32);
    pub const CMP_NODE_MASK_FLAG_MOTION_BLUR: Self = Self(((1 << 2)) as i32);
    pub const CMP_NODE_MASK_FLAG_SIZE_FIXED: Self = Self(((1 << 8)) as i32);
    pub const CMP_NODE_MASK_FLAG_SIZE_FIXED_SCENE: Self = Self(((1 << 9)) as i32);
}
impl core::ops::BitOr for CMPNodeMaskFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeMaskFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeMaskFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeMaskFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeMaskFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeMaskFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeGlareQuality` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeGlareQuality(pub i32);
impl CMPNodeGlareQuality {
    pub const CMP_NODE_GLARE_QUALITY_HIGH: Self = Self((0) as i32);
    pub const CMP_NODE_GLARE_QUALITY_MEDIUM: Self = Self((1) as i32);
    pub const CMP_NODE_GLARE_QUALITY_LOW: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeGlareQuality { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeGlareQuality { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeGlareQuality { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeGlareQuality { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeGlareQuality { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeGlareQuality { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGeometryViewerItemFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryViewerItemFlag(pub i32);
impl NodeGeometryViewerItemFlag {
    pub const NODE_GEO_VIEWER_ITEM_FLAG_AUTO_REMOVE: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for NodeGeometryViewerItemFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryViewerItemFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryViewerItemFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryViewerItemFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryViewerItemFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryViewerItemFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeClosureFlag` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeClosureFlag(pub u8);
impl NodeClosureFlag {
    pub const NODE_CLOSURE_FLAG_DEFINE_SIGNATURE: Self = Self(((1 << 0)) as u8);
}
impl core::ops::BitOr for NodeClosureFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeClosureFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeClosureFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeClosureFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeClosureFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeClosureFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeEvaluateClosureFlag` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeEvaluateClosureFlag(pub u8);
impl NodeEvaluateClosureFlag {
    pub const NODE_EVALUATE_CLOSURE_FLAG_DEFINE_SIGNATURE: Self = Self(((1 << 0)) as u8);
}
impl core::ops::BitOr for NodeEvaluateClosureFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeEvaluateClosureFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeEvaluateClosureFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeEvaluateClosureFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeEvaluateClosureFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeEvaluateClosureFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGeometryTransformGizmoFlag` (C++ underlying type `uint32_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryTransformGizmoFlag(pub u32);
impl NodeGeometryTransformGizmoFlag {
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X: Self = Self((1 << 0) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y: Self = Self((1 << 1) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z: Self = Self((1 << 2) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X: Self = Self((1 << 3) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y: Self = Self((1 << 4) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z: Self = Self((1 << 5) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X: Self = Self((1 << 6) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y: Self = Self((1 << 7) as u32);
    pub const GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z: Self = Self((1 << 8) as u32);
}
impl core::ops::BitOr for NodeGeometryTransformGizmoFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryTransformGizmoFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryTransformGizmoFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryTransformGizmoFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryTransformGizmoFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryTransformGizmoFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGeometryBakeItemFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryBakeItemFlag(pub i32);
impl NodeGeometryBakeItemFlag {
    pub const GEO_NODE_BAKE_ITEM_IS_ATTRIBUTE: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for NodeGeometryBakeItemFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryBakeItemFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryBakeItemFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryBakeItemFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryBakeItemFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryBakeItemFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeCombineBundleFlag` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeCombineBundleFlag(pub u8);
impl NodeCombineBundleFlag {
    pub const NODE_COMBINE_BUNDLE_FLAG_DEFINE_SIGNATURE: Self = Self(((1 << 0)) as u8);
}
impl core::ops::BitOr for NodeCombineBundleFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeCombineBundleFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeCombineBundleFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeCombineBundleFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeCombineBundleFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeCombineBundleFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeSeparateBundleFlag` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeSeparateBundleFlag(pub u8);
impl NodeSeparateBundleFlag {
    pub const NODE_SEPARATE_BUNDLE_FLAG_DEFINE_SIGNATURE: Self = Self(((1 << 0)) as u8);
}
impl core::ops::BitOr for NodeSeparateBundleFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeSeparateBundleFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeSeparateBundleFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeSeparateBundleFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeSeparateBundleFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeSeparateBundleFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeScript_Mode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeScript_Mode(pub i8);
impl eNodeScript_Mode {
    pub const NODE_SCRIPT_INTERNAL: Self = Self((0) as i8);
    pub const NODE_SCRIPT_EXTERNAL: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeScript_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeScript_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeScript_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeScript_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeScript_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeScript_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeScript_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeScript_Flag(pub i8);
impl eNodeScript_Flag {
    pub const NODE_SCRIPT_AUTO_UPDATE: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeScript_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeScript_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeScript_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeScript_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeScript_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeScript_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeIES_Mode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeIES_Mode(pub i8);
impl eNodeIES_Mode {
    pub const NODE_IES_INTERNAL: Self = Self((0) as i8);
    pub const NODE_IES_EXTERNAL: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeIES_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeIES_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeIES_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeIES_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeIES_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeIES_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeFrame_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeFrame_Flag(pub i8);
impl eNodeFrame_Flag {
    pub const NODE_FRAME_SHRINK: Self = Self((1) as i8);
    pub const NODE_FRAME_RESIZEABLE: Self = Self((2) as i8);
}
impl core::ops::BitOr for eNodeFrame_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeFrame_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeFrame_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeFrame_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeFrame_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeFrame_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeProxy_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeProxy_Flag(pub i8);
impl eNodeProxy_Flag {
    pub const NODE_PROXY_AUTOTYPE: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeProxy_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeProxy_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeProxy_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeProxy_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeProxy_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeProxy_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeConductiveFresnel_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeConductiveFresnel_Type(pub i16);
impl eNodeConductiveFresnel_Type {
    pub const SHD_PHYSICAL_CONDUCTOR: Self = Self((0) as i16);
    pub const SHD_CONDUCTOR_F82: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeConductiveFresnel_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeConductiveFresnel_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeConductiveFresnel_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeConductiveFresnel_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeConductiveFresnel_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeConductiveFresnel_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeGlossy_Dist` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeGlossy_Dist(pub i16);
impl eNodeGlossy_Dist {
    pub const SHD_GLOSSY_BECKMANN: Self = Self((0) as i16);
    pub const SHD_GLOSSY_SHARP_DEPRECATED: Self = Self((1) as i16);
    pub const SHD_GLOSSY_GGX: Self = Self((2) as i16);
    pub const SHD_GLOSSY_ASHIKHMIN_SHIRLEY: Self = Self((3) as i16);
    pub const SHD_GLOSSY_MULTI_GGX: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeGlossy_Dist { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeGlossy_Dist { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeGlossy_Dist { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeGlossy_Dist { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeGlossy_Dist { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeGlossy_Dist { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeLightEval_Mode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeLightEval_Mode(pub i16);
impl eNodeLightEval_Mode {
    pub const SHD_LIGHT_EVAL_DIFFUSE: Self = Self((0) as i16);
    pub const SHD_LIGHT_EVAL_GLOSSY: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeLightEval_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeLightEval_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeLightEval_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeLightEval_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeLightEval_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeLightEval_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeVectorTransform_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeVectorTransform_Type(pub i16);
impl eNodeVectorTransform_Type {
    pub const SHD_VECT_TRANSFORM_TYPE_VECTOR: Self = Self((0) as i16);
    pub const SHD_VECT_TRANSFORM_TYPE_POINT: Self = Self((1) as i16);
    pub const SHD_VECT_TRANSFORM_TYPE_NORMAL: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodeVectorTransform_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeVectorTransform_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeVectorTransform_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeVectorTransform_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeVectorTransform_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeVectorTransform_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeVectorTransform_Space` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeVectorTransform_Space(pub i16);
impl eNodeVectorTransform_Space {
    pub const SHD_VECT_TRANSFORM_SPACE_WORLD: Self = Self((0) as i16);
    pub const SHD_VECT_TRANSFORM_SPACE_OBJECT: Self = Self((1) as i16);
    pub const SHD_VECT_TRANSFORM_SPACE_CAMERA: Self = Self((2) as i16);
    pub const SHD_VECT_TRANSFORM_SPACE_LIGHT: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeVectorTransform_Space { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeVectorTransform_Space { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeVectorTransform_Space { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeVectorTransform_Space { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeVectorTransform_Space { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeVectorTransform_Space { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeShader_AttributeType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeShader_AttributeType(pub i16);
impl eNodeShader_AttributeType {
    pub const SHD_ATTRIBUTE_GEOMETRY: Self = Self((0) as i16);
    pub const SHD_ATTRIBUTE_OBJECT: Self = Self((1) as i16);
    pub const SHD_ATTRIBUTE_INSTANCER: Self = Self((2) as i16);
    pub const SHD_ATTRIBUTE_VIEW_LAYER: Self = Self((3) as i16);
    pub const SHD_ATTRIBUTE_LIGHT: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeShader_AttributeType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeShader_AttributeType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeShader_AttributeType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeShader_AttributeType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeShader_AttributeType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeShader_AttributeType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeToon_Mode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeToon_Mode(pub i16);
impl eNodeToon_Mode {
    pub const SHD_TOON_DIFFUSE: Self = Self((0) as i16);
    pub const SHD_TOON_GLOSSY: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeToon_Mode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeToon_Mode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeToon_Mode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeToon_Mode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeToon_Mode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeToon_Mode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeHair_Component` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeHair_Component(pub i16);
impl eNodeHair_Component {
    pub const SHD_HAIR_REFLECTION: Self = Self((0) as i16);
    pub const SHD_HAIR_TRANSMISSION: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeHair_Component { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeHair_Component { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeHair_Component { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeHair_Component { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeHair_Component { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeHair_Component { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodePrincipledHair_Model` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodePrincipledHair_Model(pub i16);
impl eNodePrincipledHair_Model {
    pub const SHD_PRINCIPLED_HAIR_CHIANG: Self = Self((0) as i16);
    pub const SHD_PRINCIPLED_HAIR_HUANG: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodePrincipledHair_Model { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodePrincipledHair_Model { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodePrincipledHair_Model { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodePrincipledHair_Model { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodePrincipledHair_Model { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodePrincipledHair_Model { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodePrincipledHair_Param` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodePrincipledHair_Param(pub i16);
impl eNodePrincipledHair_Param {
    pub const SHD_PRINCIPLED_HAIR_REFLECTANCE: Self = Self((0) as i16);
    pub const SHD_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION: Self = Self((1) as i16);
    pub const SHD_PRINCIPLED_HAIR_DIRECT_ABSORPTION: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodePrincipledHair_Param { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodePrincipledHair_Param { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodePrincipledHair_Param { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodePrincipledHair_Param { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodePrincipledHair_Param { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodePrincipledHair_Param { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeBlend_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeBlend_Type(pub i16);
impl eNodeBlend_Type {
    pub const SHD_BLEND_LINEAR: Self = Self((0) as i16);
    pub const SHD_BLEND_QUADRATIC: Self = Self((1) as i16);
    pub const SHD_BLEND_EASING: Self = Self((2) as i16);
    pub const SHD_BLEND_DIAGONAL: Self = Self((3) as i16);
    pub const SHD_BLEND_RADIAL: Self = Self((4) as i16);
    pub const SHD_BLEND_QUADRATIC_SPHERE: Self = Self((5) as i16);
    pub const SHD_BLEND_SPHERICAL: Self = Self((6) as i16);
}
impl core::ops::BitOr for eNodeBlend_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeBlend_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeBlend_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeBlend_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeBlend_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeBlend_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeNoise_Basis` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeNoise_Basis(pub i16);
impl eNodeNoise_Basis {
    pub const SHD_NOISE_PERLIN: Self = Self((0) as i16);
    pub const SHD_NOISE_VORONOI_F1: Self = Self((1) as i16);
    pub const SHD_NOISE_VORONOI_F2: Self = Self((2) as i16);
    pub const SHD_NOISE_VORONOI_F3: Self = Self((3) as i16);
    pub const SHD_NOISE_VORONOI_F4: Self = Self((4) as i16);
    pub const SHD_NOISE_VORONOI_F2_F1: Self = Self((5) as i16);
    pub const SHD_NOISE_VORONOI_CRACKLE: Self = Self((6) as i16);
    pub const SHD_NOISE_CELL_NOISE: Self = Self((7) as i16);
}
impl core::ops::BitOr for eNodeNoise_Basis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeNoise_Basis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeNoise_Basis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeNoise_Basis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeNoise_Basis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeNoise_Basis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeNoise_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeNoise_Type(pub i16);
impl eNodeNoise_Type {
    pub const SHD_NOISE_SOFT: Self = Self((0) as i16);
    pub const SHD_NOISE_HARD: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeNoise_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeNoise_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeNoise_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeNoise_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeNoise_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeNoise_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeVoronoi_Dist` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeVoronoi_Dist(pub i16);
impl eNodeVoronoi_Dist {
    pub const SHD_VORONOI_EUCLIDEAN: Self = Self((0) as i16);
    pub const SHD_VORONOI_MANHATTAN: Self = Self((1) as i16);
    pub const SHD_VORONOI_CHEBYCHEV: Self = Self((2) as i16);
    pub const SHD_VORONOI_MINKOWSKI: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeVoronoi_Dist { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeVoronoi_Dist { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeVoronoi_Dist { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeVoronoi_Dist { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeVoronoi_Dist { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeVoronoi_Dist { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeVoronoi_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeVoronoi_Type(pub i16);
impl eNodeVoronoi_Type {
    pub const SHD_VORONOI_F1: Self = Self((0) as i16);
    pub const SHD_VORONOI_F2: Self = Self((1) as i16);
    pub const SHD_VORONOI_SMOOTH_F1: Self = Self((2) as i16);
    pub const SHD_VORONOI_DISTANCE_TO_EDGE: Self = Self((3) as i16);
    pub const SHD_VORONOI_N_SPHERE_RADIUS: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeVoronoi_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeVoronoi_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeVoronoi_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeVoronoi_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeVoronoi_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeVoronoi_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeMusgrave_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeMusgrave_Type(pub i16);
impl eNodeMusgrave_Type {
    pub const SHD_MUSGRAVE_MULTIFRACTAL: Self = Self((0) as i16);
    pub const SHD_MUSGRAVE_FBM: Self = Self((1) as i16);
    pub const SHD_MUSGRAVE_HYBRID_MULTIFRACTAL: Self = Self((2) as i16);
    pub const SHD_MUSGRAVE_RIDGED_MULTIFRACTAL: Self = Self((3) as i16);
    pub const SHD_MUSGRAVE_HETERO_TERRAIN: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeMusgrave_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeMusgrave_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeMusgrave_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeMusgrave_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeMusgrave_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeMusgrave_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeNoiseTexture_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeNoiseTexture_Type(pub i16);
impl eNodeNoiseTexture_Type {
    pub const SHD_NOISE_MULTIFRACTAL: Self = Self((0) as i16);
    pub const SHD_NOISE_FBM: Self = Self((1) as i16);
    pub const SHD_NOISE_HYBRID_MULTIFRACTAL: Self = Self((2) as i16);
    pub const SHD_NOISE_RIDGED_MULTIFRACTAL: Self = Self((3) as i16);
    pub const SHD_NOISE_HETERO_TERRAIN: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeNoiseTexture_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeNoiseTexture_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeNoiseTexture_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeNoiseTexture_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeNoiseTexture_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeNoiseTexture_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeWave_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeWave_Type(pub i16);
impl eNodeWave_Type {
    pub const SHD_WAVE_BANDS: Self = Self((0) as i16);
    pub const SHD_WAVE_RINGS: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeWave_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeWave_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeWave_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeWave_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeWave_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeWave_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeWave_BandsDir` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeWave_BandsDir(pub i16);
impl eNodeWave_BandsDir {
    pub const SHD_WAVE_BANDS_DIRECTION_X: Self = Self((0) as i16);
    pub const SHD_WAVE_BANDS_DIRECTION_Y: Self = Self((1) as i16);
    pub const SHD_WAVE_BANDS_DIRECTION_Z: Self = Self((2) as i16);
    pub const SHD_WAVE_BANDS_DIRECTION_DIAGONAL: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeWave_BandsDir { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeWave_BandsDir { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeWave_BandsDir { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeWave_BandsDir { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeWave_BandsDir { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeWave_BandsDir { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeWave_RingsDir` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeWave_RingsDir(pub i16);
impl eNodeWave_RingsDir {
    pub const SHD_WAVE_RINGS_DIRECTION_X: Self = Self((0) as i16);
    pub const SHD_WAVE_RINGS_DIRECTION_Y: Self = Self((1) as i16);
    pub const SHD_WAVE_RINGS_DIRECTION_Z: Self = Self((2) as i16);
    pub const SHD_WAVE_RINGS_DIRECTION_SPHERICAL: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeWave_RingsDir { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeWave_RingsDir { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeWave_RingsDir { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeWave_RingsDir { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeWave_RingsDir { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeWave_RingsDir { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeWave_Profile` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeWave_Profile(pub i16);
impl eNodeWave_Profile {
    pub const SHD_WAVE_PROFILE_SIN: Self = Self((0) as i16);
    pub const SHD_WAVE_PROFILE_SAW: Self = Self((1) as i16);
    pub const SHD_WAVE_PROFILE_TRI: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodeWave_Profile { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeWave_Profile { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeWave_Profile { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeWave_Profile { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeWave_Profile { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeWave_Profile { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSky_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSky_Type(pub i16);
impl eNodeSky_Type {
    pub const SHD_SKY_PREETHAM: Self = Self((0) as i16);
    pub const SHD_SKY_HOSEK: Self = Self((1) as i16);
    pub const SHD_SKY_SINGLE_SCATTERING: Self = Self((2) as i16);
    pub const SHD_SKY_MULTIPLE_SCATTERING: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeSky_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSky_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSky_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSky_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSky_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSky_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeProj_Env` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeProj_Env(pub i16);
impl eNodeProj_Env {
    pub const SHD_PROJ_EQUIRECTANGULAR: Self = Self((0) as i16);
    pub const SHD_PROJ_MIRROR_BALL: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeProj_Env { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeProj_Env { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeProj_Env { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeProj_Env { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeProj_Env { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeProj_Env { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGaborType` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGaborType(pub i8);
impl NodeGaborType {
    pub const SHD_GABOR_TYPE_2D: Self = Self((0) as i8);
    pub const SHD_GABOR_TYPE_3D: Self = Self((1) as i8);
}
impl core::ops::BitOr for NodeGaborType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGaborType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGaborType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGaborType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGaborType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGaborType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeImage_Extension` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeImage_Extension(pub i16);
impl eNodeImage_Extension {
    pub const SHD_IMAGE_EXTENSION_REPEAT: Self = Self((0) as i16);
    pub const SHD_IMAGE_EXTENSION_EXTEND: Self = Self((1) as i16);
    pub const SHD_IMAGE_EXTENSION_CLIP: Self = Self((2) as i16);
    pub const SHD_IMAGE_EXTENSION_MIRROR: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeImage_Extension { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeImage_Extension { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeImage_Extension { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeImage_Extension { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeImage_Extension { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeImage_Extension { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeProj_Image` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeProj_Image(pub i16);
impl eNodeProj_Image {
    pub const SHD_PROJ_FLAT: Self = Self((0) as i16);
    pub const SHD_PROJ_BOX: Self = Self((1) as i16);
    pub const SHD_PROJ_SPHERE: Self = Self((2) as i16);
    pub const SHD_PROJ_TUBE: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeProj_Image { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeProj_Image { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeProj_Image { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeProj_Image { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeProj_Image { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeProj_Image { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeInterp_Image` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeInterp_Image(pub i16);
impl eNodeInterp_Image {
    pub const SHD_INTERP_LINEAR: Self = Self((0) as i16);
    pub const SHD_INTERP_CLOSEST: Self = Self((1) as i16);
    pub const SHD_INTERP_CUBIC: Self = Self((2) as i16);
    pub const SHD_INTERP_SMART: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeInterp_Image { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeInterp_Image { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeInterp_Image { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeInterp_Image { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeInterp_Image { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeInterp_Image { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeTangent_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeTangent_Type(pub i16);
impl eNodeTangent_Type {
    pub const SHD_TANGENT_RADIAL: Self = Self((0) as i16);
    pub const SHD_TANGENT_UVMAP: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeTangent_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeTangent_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeTangent_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeTangent_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeTangent_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeTangent_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeTangent_Axis` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeTangent_Axis(pub i16);
impl eNodeTangent_Axis {
    pub const SHD_TANGENT_AXIS_X: Self = Self((0) as i16);
    pub const SHD_TANGENT_AXIS_Y: Self = Self((1) as i16);
    pub const SHD_TANGENT_AXIS_Z: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodeTangent_Axis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeTangent_Axis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeTangent_Axis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeTangent_Axis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeTangent_Axis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeTangent_Axis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSpace_Normal` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSpace_Normal(pub i16);
impl eNodeSpace_Normal {
    pub const SHD_SPACE_TANGENT: Self = Self((0) as i16);
    pub const SHD_SPACE_OBJECT: Self = Self((1) as i16);
    pub const SHD_SPACE_WORLD: Self = Self((2) as i16);
    pub const SHD_SPACE_BLENDER_OBJECT: Self = Self((3) as i16);
    pub const SHD_SPACE_BLENDER_WORLD: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeSpace_Normal { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSpace_Normal { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSpace_Normal { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSpace_Normal { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSpace_Normal { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSpace_Normal { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeNormalMap_Convention` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeNormalMap_Convention(pub i16);
impl eNodeNormalMap_Convention {
    pub const SHD_NORMAL_MAP_CONVENTION_OPENGL: Self = Self((0) as i16);
    pub const SHD_NORMAL_MAP_CONVENTION_DIRECTX: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeNormalMap_Convention { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeNormalMap_Convention { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeNormalMap_Convention { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeNormalMap_Convention { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeNormalMap_Convention { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeNormalMap_Convention { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeNormalMap_Base` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeNormalMap_Base(pub i16);
impl eNodeNormalMap_Base {
    pub const SHD_NORMAL_MAP_BASE_ORIGINAL: Self = Self((0) as i16);
    pub const SHD_NORMAL_MAP_BASE_DISPLACED: Self = Self((1) as i16);
}
impl core::ops::BitOr for eNodeNormalMap_Base { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeNormalMap_Base { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeNormalMap_Base { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeNormalMap_Base { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeNormalMap_Base { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeNormalMap_Base { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeAO_Flag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeAO_Flag(pub i16);
impl eNodeAO_Flag {
    pub const SHD_AO_INSIDE: Self = Self((1) as i16);
    pub const SHD_AO_LOCAL: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodeAO_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeAO_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeAO_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeAO_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeAO_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeAO_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeMapping_VectorType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeMapping_VectorType(pub i16);
impl eNodeMapping_VectorType {
    pub const NODE_MAPPING_TYPE_POINT: Self = Self((0) as i16);
    pub const NODE_MAPPING_TYPE_TEXTURE: Self = Self((1) as i16);
    pub const NODE_MAPPING_TYPE_VECTOR: Self = Self((2) as i16);
    pub const NODE_MAPPING_TYPE_NORMAL: Self = Self((3) as i16);
}
impl core::ops::BitOr for eNodeMapping_VectorType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeMapping_VectorType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeMapping_VectorType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeMapping_VectorType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeMapping_VectorType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeMapping_VectorType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeVectorRotate_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeVectorRotate_Type(pub i16);
impl eNodeVectorRotate_Type {
    pub const NODE_VECTOR_ROTATE_TYPE_AXIS: Self = Self((0) as i16);
    pub const NODE_VECTOR_ROTATE_TYPE_AXIS_X: Self = Self((1) as i16);
    pub const NODE_VECTOR_ROTATE_TYPE_AXIS_Y: Self = Self((2) as i16);
    pub const NODE_VECTOR_ROTATE_TYPE_AXIS_Z: Self = Self((3) as i16);
    pub const NODE_VECTOR_ROTATE_TYPE_EULER_XYZ: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeVectorRotate_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeVectorRotate_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeVectorRotate_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeVectorRotate_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeVectorRotate_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeVectorRotate_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeShader_MathClamp` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeShader_MathClamp(pub i8);
impl eNodeShader_MathClamp {
    pub const SHD_MATH_CLAMP: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeShader_MathClamp { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeShader_MathClamp { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeShader_MathClamp { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeShader_MathClamp { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeShader_MathClamp { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeShader_MathClamp { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeMathOperation` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeMathOperation(pub i32);
impl NodeMathOperation {
    pub const NODE_MATH_ADD: Self = Self((0) as i32);
    pub const NODE_MATH_SUBTRACT: Self = Self((1) as i32);
    pub const NODE_MATH_MULTIPLY: Self = Self((2) as i32);
    pub const NODE_MATH_DIVIDE: Self = Self((3) as i32);
    pub const NODE_MATH_SINE: Self = Self((4) as i32);
    pub const NODE_MATH_COSINE: Self = Self((5) as i32);
    pub const NODE_MATH_TANGENT: Self = Self((6) as i32);
    pub const NODE_MATH_ARCSINE: Self = Self((7) as i32);
    pub const NODE_MATH_ARCCOSINE: Self = Self((8) as i32);
    pub const NODE_MATH_ARCTANGENT: Self = Self((9) as i32);
    pub const NODE_MATH_POWER: Self = Self((10) as i32);
    pub const NODE_MATH_LOGARITHM: Self = Self((11) as i32);
    pub const NODE_MATH_MINIMUM: Self = Self((12) as i32);
    pub const NODE_MATH_MAXIMUM: Self = Self((13) as i32);
    pub const NODE_MATH_ROUND: Self = Self((14) as i32);
    pub const NODE_MATH_LESS_THAN: Self = Self((15) as i32);
    pub const NODE_MATH_GREATER_THAN: Self = Self((16) as i32);
    pub const NODE_MATH_MODULO: Self = Self((17) as i32);
    pub const NODE_MATH_ABSOLUTE: Self = Self((18) as i32);
    pub const NODE_MATH_ARCTAN2: Self = Self((19) as i32);
    pub const NODE_MATH_FLOOR: Self = Self((20) as i32);
    pub const NODE_MATH_CEIL: Self = Self((21) as i32);
    pub const NODE_MATH_FRACTION: Self = Self((22) as i32);
    pub const NODE_MATH_SQRT: Self = Self((23) as i32);
    pub const NODE_MATH_INV_SQRT: Self = Self((24) as i32);
    pub const NODE_MATH_SIGN: Self = Self((25) as i32);
    pub const NODE_MATH_EXPONENT: Self = Self((26) as i32);
    pub const NODE_MATH_RADIANS: Self = Self((27) as i32);
    pub const NODE_MATH_DEGREES: Self = Self((28) as i32);
    pub const NODE_MATH_SINH: Self = Self((29) as i32);
    pub const NODE_MATH_COSH: Self = Self((30) as i32);
    pub const NODE_MATH_TANH: Self = Self((31) as i32);
    pub const NODE_MATH_TRUNC: Self = Self((32) as i32);
    pub const NODE_MATH_SNAP: Self = Self((33) as i32);
    pub const NODE_MATH_WRAP: Self = Self((34) as i32);
    pub const NODE_MATH_COMPARE: Self = Self((35) as i32);
    pub const NODE_MATH_MULTIPLY_ADD: Self = Self((36) as i32);
    pub const NODE_MATH_PINGPONG: Self = Self((37) as i32);
    pub const NODE_MATH_SMOOTH_MIN: Self = Self((38) as i32);
    pub const NODE_MATH_SMOOTH_MAX: Self = Self((39) as i32);
    pub const NODE_MATH_FLOORED_MODULO: Self = Self((40) as i32);
}
impl core::ops::BitOr for NodeMathOperation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeMathOperation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeMathOperation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeMathOperation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeMathOperation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeMathOperation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeVectorMathOperation` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeVectorMathOperation(pub i32);
impl NodeVectorMathOperation {
    pub const NODE_VECTOR_MATH_ADD: Self = Self((0) as i32);
    pub const NODE_VECTOR_MATH_SUBTRACT: Self = Self((1) as i32);
    pub const NODE_VECTOR_MATH_MULTIPLY: Self = Self((2) as i32);
    pub const NODE_VECTOR_MATH_DIVIDE: Self = Self((3) as i32);
    pub const NODE_VECTOR_MATH_CROSS_PRODUCT: Self = Self((4) as i32);
    pub const NODE_VECTOR_MATH_PROJECT: Self = Self((5) as i32);
    pub const NODE_VECTOR_MATH_REFLECT: Self = Self((6) as i32);
    pub const NODE_VECTOR_MATH_DOT_PRODUCT: Self = Self((7) as i32);
    pub const NODE_VECTOR_MATH_DISTANCE: Self = Self((8) as i32);
    pub const NODE_VECTOR_MATH_LENGTH: Self = Self((9) as i32);
    pub const NODE_VECTOR_MATH_SCALE: Self = Self((10) as i32);
    pub const NODE_VECTOR_MATH_NORMALIZE: Self = Self((11) as i32);
    pub const NODE_VECTOR_MATH_SNAP: Self = Self((12) as i32);
    pub const NODE_VECTOR_MATH_FLOOR: Self = Self((13) as i32);
    pub const NODE_VECTOR_MATH_CEIL: Self = Self((14) as i32);
    pub const NODE_VECTOR_MATH_MODULO: Self = Self((15) as i32);
    pub const NODE_VECTOR_MATH_FRACTION: Self = Self((16) as i32);
    pub const NODE_VECTOR_MATH_ABSOLUTE: Self = Self((17) as i32);
    pub const NODE_VECTOR_MATH_MINIMUM: Self = Self((18) as i32);
    pub const NODE_VECTOR_MATH_MAXIMUM: Self = Self((19) as i32);
    pub const NODE_VECTOR_MATH_WRAP: Self = Self((20) as i32);
    pub const NODE_VECTOR_MATH_SINE: Self = Self((21) as i32);
    pub const NODE_VECTOR_MATH_COSINE: Self = Self((22) as i32);
    pub const NODE_VECTOR_MATH_TANGENT: Self = Self((23) as i32);
    pub const NODE_VECTOR_MATH_REFRACT: Self = Self((24) as i32);
    pub const NODE_VECTOR_MATH_FACEFORWARD: Self = Self((25) as i32);
    pub const NODE_VECTOR_MATH_MULTIPLY_ADD: Self = Self((26) as i32);
    pub const NODE_VECTOR_MATH_POWER: Self = Self((27) as i32);
    pub const NODE_VECTOR_MATH_SIGN: Self = Self((28) as i32);
    pub const NODE_VECTOR_MATH_ROUND: Self = Self((29) as i32);
}
impl core::ops::BitOr for NodeVectorMathOperation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeVectorMathOperation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeVectorMathOperation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeVectorMathOperation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeVectorMathOperation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeVectorMathOperation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeBooleanMathOperation` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeBooleanMathOperation(pub i32);
impl NodeBooleanMathOperation {
    pub const NODE_BOOLEAN_MATH_AND: Self = Self((0) as i32);
    pub const NODE_BOOLEAN_MATH_OR: Self = Self((1) as i32);
    pub const NODE_BOOLEAN_MATH_NOT: Self = Self((2) as i32);
    pub const NODE_BOOLEAN_MATH_NAND: Self = Self((3) as i32);
    pub const NODE_BOOLEAN_MATH_NOR: Self = Self((4) as i32);
    pub const NODE_BOOLEAN_MATH_XNOR: Self = Self((5) as i32);
    pub const NODE_BOOLEAN_MATH_XOR: Self = Self((6) as i32);
    pub const NODE_BOOLEAN_MATH_IMPLY: Self = Self((7) as i32);
    pub const NODE_BOOLEAN_MATH_NIMPLY: Self = Self((8) as i32);
}
impl core::ops::BitOr for NodeBooleanMathOperation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeBooleanMathOperation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeBooleanMathOperation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeBooleanMathOperation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeBooleanMathOperation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeBooleanMathOperation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeShaderMixMode` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeShaderMixMode(pub i8);
impl NodeShaderMixMode {
    pub const NODE_MIX_MODE_UNIFORM: Self = Self((0) as i8);
    pub const NODE_MIX_MODE_NON_UNIFORM: Self = Self((1) as i8);
}
impl core::ops::BitOr for NodeShaderMixMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeShaderMixMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeShaderMixMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeShaderMixMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeShaderMixMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeShaderMixMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeCompareMode` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeCompareMode(pub i8);
impl NodeCompareMode {
    pub const NODE_COMPARE_MODE_ELEMENT: Self = Self((0) as i8);
    pub const NODE_COMPARE_MODE_LENGTH: Self = Self((1) as i8);
    pub const NODE_COMPARE_MODE_AVERAGE: Self = Self((2) as i8);
    pub const NODE_COMPARE_MODE_DOT_PRODUCT: Self = Self((3) as i8);
    pub const NODE_COMPARE_MODE_DIRECTION: Self = Self((4) as i8);
}
impl core::ops::BitOr for NodeCompareMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeCompareMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeCompareMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeCompareMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeCompareMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeCompareMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeCompareOperation` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeCompareOperation(pub i8);
impl NodeCompareOperation {
    pub const NODE_COMPARE_LESS_THAN: Self = Self((0) as i8);
    pub const NODE_COMPARE_LESS_EQUAL: Self = Self((1) as i8);
    pub const NODE_COMPARE_GREATER_THAN: Self = Self((2) as i8);
    pub const NODE_COMPARE_GREATER_EQUAL: Self = Self((3) as i8);
    pub const NODE_COMPARE_EQUAL: Self = Self((4) as i8);
    pub const NODE_COMPARE_NOT_EQUAL: Self = Self((5) as i8);
    pub const NODE_COMPARE_COLOR_BRIGHTER: Self = Self((6) as i8);
    pub const NODE_COMPARE_COLOR_DARKER: Self = Self((7) as i8);
}
impl core::ops::BitOr for NodeCompareOperation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeCompareOperation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeCompareOperation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeCompareOperation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeCompareOperation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeCompareOperation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeIntegerMathOperation` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeIntegerMathOperation(pub i32);
impl NodeIntegerMathOperation {
    pub const NODE_INTEGER_MATH_ADD: Self = Self((0) as i32);
    pub const NODE_INTEGER_MATH_SUBTRACT: Self = Self((1) as i32);
    pub const NODE_INTEGER_MATH_MULTIPLY: Self = Self((2) as i32);
    pub const NODE_INTEGER_MATH_DIVIDE: Self = Self((3) as i32);
    pub const NODE_INTEGER_MATH_MULTIPLY_ADD: Self = Self((4) as i32);
    pub const NODE_INTEGER_MATH_POWER: Self = Self((5) as i32);
    pub const NODE_INTEGER_MATH_FLOORED_MODULO: Self = Self((6) as i32);
    pub const NODE_INTEGER_MATH_ABSOLUTE: Self = Self((7) as i32);
    pub const NODE_INTEGER_MATH_MINIMUM: Self = Self((8) as i32);
    pub const NODE_INTEGER_MATH_MAXIMUM: Self = Self((9) as i32);
    pub const NODE_INTEGER_MATH_GCD: Self = Self((10) as i32);
    pub const NODE_INTEGER_MATH_LCM: Self = Self((11) as i32);
    pub const NODE_INTEGER_MATH_NEGATE: Self = Self((12) as i32);
    pub const NODE_INTEGER_MATH_SIGN: Self = Self((13) as i32);
    pub const NODE_INTEGER_MATH_DIVIDE_FLOOR: Self = Self((14) as i32);
    pub const NODE_INTEGER_MATH_DIVIDE_CEIL: Self = Self((15) as i32);
    pub const NODE_INTEGER_MATH_DIVIDE_ROUND: Self = Self((16) as i32);
    pub const NODE_INTEGER_MATH_MODULO: Self = Self((17) as i32);
}
impl core::ops::BitOr for NodeIntegerMathOperation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeIntegerMathOperation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeIntegerMathOperation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeIntegerMathOperation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeIntegerMathOperation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeIntegerMathOperation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `FloatToIntRoundingMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct FloatToIntRoundingMode(pub i32);
impl FloatToIntRoundingMode {
    pub const FN_NODE_FLOAT_TO_INT_ROUND: Self = Self((0) as i32);
    pub const FN_NODE_FLOAT_TO_INT_FLOOR: Self = Self((1) as i32);
    pub const FN_NODE_FLOAT_TO_INT_CEIL: Self = Self((2) as i32);
    pub const FN_NODE_FLOAT_TO_INT_TRUNCATE: Self = Self((3) as i32);
}
impl core::ops::BitOr for FloatToIntRoundingMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FloatToIntRoundingMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FloatToIntRoundingMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for FloatToIntRoundingMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for FloatToIntRoundingMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for FloatToIntRoundingMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeClamp_Type` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeClamp_Type(pub i8);
impl eNodeClamp_Type {
    pub const NODE_CLAMP_MINMAX: Self = Self((0) as i8);
    pub const NODE_CLAMP_RANGE: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeClamp_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeClamp_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeClamp_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeClamp_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeClamp_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeClamp_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeMapRange_Type` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeMapRange_Type(pub i8);
impl eNodeMapRange_Type {
    pub const NODE_MAP_RANGE_LINEAR: Self = Self((0) as i8);
    pub const NODE_MAP_RANGE_STEPPED: Self = Self((1) as i8);
    pub const NODE_MAP_RANGE_SMOOTHSTEP: Self = Self((2) as i8);
    pub const NODE_MAP_RANGE_SMOOTHERSTEP: Self = Self((3) as i8);
}
impl core::ops::BitOr for eNodeMapRange_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeMapRange_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeMapRange_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeMapRange_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeMapRange_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeMapRange_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeShader_MixRgbFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeShader_MixRgbFlag(pub i8);
impl eNodeShader_MixRgbFlag {
    pub const SHD_MIXRGB_USE_ALPHA: Self = Self((1) as i8);
    pub const SHD_MIXRGB_CLAMP: Self = Self((2) as i8);
}
impl core::ops::BitOr for eNodeShader_MixRgbFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeShader_MixRgbFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeShader_MixRgbFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeShader_MixRgbFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeShader_MixRgbFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeShader_MixRgbFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeSubsurface_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeSubsurface_Type(pub i16);
impl eNodeSubsurface_Type {
    pub const SHD_SUBSURFACE_COMPATIBLE: Self = Self((0) as i16);
    pub const SHD_SUBSURFACE_CUBIC: Self = Self((1) as i16);
    pub const SHD_SUBSURFACE_GAUSSIAN: Self = Self((2) as i16);
    pub const SHD_SUBSURFACE_BURLEY: Self = Self((3) as i16);
    pub const SHD_SUBSURFACE_RANDOM_WALK_LEGACY: Self = Self((4) as i16);
    pub const SHD_SUBSURFACE_RANDOM_WALK_SKIN: Self = Self((5) as i16);
    pub const SHD_SUBSURFACE_RANDOM_WALK: Self = Self((6) as i16);
}
impl core::ops::BitOr for eNodeSubsurface_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeSubsurface_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeSubsurface_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeSubsurface_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeSubsurface_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeSubsurface_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeBlur_Aspect` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeBlur_Aspect(pub i16);
impl eNodeBlur_Aspect {
    pub const CMP_NODE_BLUR_ASPECT_NONE: Self = Self((0) as i16);
    pub const CMP_NODE_BLUR_ASPECT_Y: Self = Self((1) as i16);
    pub const CMP_NODE_BLUR_ASPECT_X: Self = Self((2) as i16);
}
impl core::ops::BitOr for eNodeBlur_Aspect { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeBlur_Aspect { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeBlur_Aspect { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeBlur_Aspect { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeBlur_Aspect { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeBlur_Aspect { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeTranslateRepeatAxis` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeTranslateRepeatAxis(pub i32);
impl CMPNodeTranslateRepeatAxis {
    pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_NONE: Self = Self((0) as i32);
    pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_X: Self = Self((1) as i32);
    pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_Y: Self = Self((2) as i32);
    pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_XY: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeTranslateRepeatAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeTranslateRepeatAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeTranslateRepeatAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeTranslateRepeatAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeTranslateRepeatAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeTranslateRepeatAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPExtensionMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPExtensionMode(pub i32);
impl CMPExtensionMode {
    pub const CMP_NODE_EXTENSION_MODE_CLIP: Self = Self((0) as i32);
    pub const CMP_NODE_EXTENSION_MODE_EXTEND: Self = Self((1) as i32);
    pub const CMP_NODE_EXTENSION_MODE_REPEAT: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPExtensionMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPExtensionMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPExtensionMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPExtensionMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPExtensionMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPExtensionMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeCompositor_OutputFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeCompositor_OutputFlag(pub i8);
impl eNodeCompositor_OutputFlag {
    pub const CMP_NODE_OUTPUT_IGNORE_ALPHA: Self = Self((1) as i8);
}
impl core::ops::BitOr for eNodeCompositor_OutputFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeCompositor_OutputFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeCompositor_OutputFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeCompositor_OutputFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeCompositor_OutputFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeCompositor_OutputFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeColorBalanceMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeColorBalanceMethod(pub i32);
impl CMPNodeColorBalanceMethod {
    pub const CMP_NODE_COLOR_BALANCE_LGG: Self = Self((0) as i32);
    pub const CMP_NODE_COLOR_BALANCE_ASC_CDL: Self = Self((1) as i32);
    pub const CMP_NODE_COLOR_BALANCE_WHITEPOINT: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeColorBalanceMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeColorBalanceMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeColorBalanceMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeColorBalanceMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeColorBalanceMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeColorBalanceMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeAlphaConvertMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeAlphaConvertMode(pub i32);
impl CMPNodeAlphaConvertMode {
    pub const CMP_NODE_ALPHA_CONVERT_PREMULTIPLY: Self = Self((0) as i32);
    pub const CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeAlphaConvertMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeAlphaConvertMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeAlphaConvertMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeAlphaConvertMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeAlphaConvertMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeAlphaConvertMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeDistanceMatteColorSpace` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeDistanceMatteColorSpace(pub i32);
impl CMPNodeDistanceMatteColorSpace {
    pub const CMP_NODE_DISTANCE_MATTE_COLOR_SPACE_RGBA: Self = Self((0) as i32);
    pub const CMP_NODE_DISTANCE_MATTE_COLOR_SPACE_YCCA: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeDistanceMatteColorSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeDistanceMatteColorSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeDistanceMatteColorSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeDistanceMatteColorSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeDistanceMatteColorSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeDistanceMatteColorSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeColorSpillLimitAlgorithm` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeColorSpillLimitAlgorithm(pub i32);
impl CMPNodeColorSpillLimitAlgorithm {
    pub const CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_SINGLE: Self = Self((0) as i32);
    pub const CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeColorSpillLimitAlgorithm { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeColorSpillLimitAlgorithm { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeColorSpillLimitAlgorithm { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeColorSpillLimitAlgorithm { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeColorSpillLimitAlgorithm { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeColorSpillLimitAlgorithm { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeChannelMatteLimitAlgorithm` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeChannelMatteLimitAlgorithm(pub i32);
impl CMPNodeChannelMatteLimitAlgorithm {
    pub const CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_SINGLE: Self = Self((0) as i32);
    pub const CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeChannelMatteLimitAlgorithm { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeChannelMatteLimitAlgorithm { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeChannelMatteLimitAlgorithm { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeChannelMatteLimitAlgorithm { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeChannelMatteLimitAlgorithm { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeChannelMatteLimitAlgorithm { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeFlipMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeFlipMode(pub i32);
impl CMPNodeFlipMode {
    pub const CMP_NODE_FLIP_X: Self = Self((0) as i32);
    pub const CMP_NODE_FLIP_Y: Self = Self((1) as i32);
    pub const CMP_NODE_FLIP_X_Y: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeFlipMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeFlipMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeFlipMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeFlipMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeFlipMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeFlipMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeScaleMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeScaleMethod(pub i32);
impl CMPNodeScaleMethod {
    pub const CMP_NODE_SCALE_RELATIVE: Self = Self((0) as i32);
    pub const CMP_NODE_SCALE_ABSOLUTE: Self = Self((1) as i32);
    pub const CMP_NODE_SCALE_RENDER_PERCENT: Self = Self((2) as i32);
    pub const CMP_NODE_SCALE_RENDER_SIZE: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeScaleMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeScaleMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeScaleMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeScaleMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeScaleMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeScaleMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeScaleRenderSizeMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeScaleRenderSizeMethod(pub i32);
impl CMPNodeScaleRenderSizeMethod {
    pub const CMP_NODE_SCALE_RENDER_SIZE_STRETCH: Self = Self((0) as i32);
    pub const CMP_NODE_SCALE_RENDER_SIZE_FIT: Self = Self((1) as i32);
    pub const CMP_NODE_SCALE_RENDER_SIZE_CROP: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeScaleRenderSizeMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeScaleRenderSizeMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeScaleRenderSizeMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeScaleRenderSizeMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeScaleRenderSizeMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeScaleRenderSizeMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeFilterMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeFilterMethod(pub i32);
impl CMPNodeFilterMethod {
    pub const CMP_NODE_FILTER_SOFT: Self = Self((0) as i32);
    pub const CMP_NODE_FILTER_SHARP_BOX: Self = Self((1) as i32);
    pub const CMP_NODE_FILTER_LAPLACE: Self = Self((2) as i32);
    pub const CMP_NODE_FILTER_SOBEL: Self = Self((3) as i32);
    pub const CMP_NODE_FILTER_PREWITT: Self = Self((4) as i32);
    pub const CMP_NODE_FILTER_KIRSCH: Self = Self((5) as i32);
    pub const CMP_NODE_FILTER_SHADOW: Self = Self((6) as i32);
    pub const CMP_NODE_FILTER_SHARP_DIAMOND: Self = Self((7) as i32);
}
impl core::ops::BitOr for CMPNodeFilterMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeFilterMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeFilterMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeFilterMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeFilterMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeFilterMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeLevelsChannel` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeLevelsChannel(pub i32);
impl CMPNodeLevelsChannel {
    pub const CMP_NODE_LEVLES_LUMINANCE: Self = Self((1) as i32);
    pub const CMP_NODE_LEVLES_RED: Self = Self((2) as i32);
    pub const CMP_NODE_LEVLES_GREEN: Self = Self((3) as i32);
    pub const CMP_NODE_LEVLES_BLUE: Self = Self((4) as i32);
    pub const CMP_NODE_LEVLES_LUMINANCE_BT709: Self = Self((5) as i32);
}
impl core::ops::BitOr for CMPNodeLevelsChannel { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeLevelsChannel { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeLevelsChannel { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeLevelsChannel { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeLevelsChannel { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeLevelsChannel { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeToneMapType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeToneMapType(pub i32);
impl CMPNodeToneMapType {
    pub const CMP_NODE_TONE_MAP_SIMPLE: Self = Self((0) as i32);
    pub const CMP_NODE_TONE_MAP_PHOTORECEPTOR: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeToneMapType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeToneMapType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeToneMapType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeToneMapType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeToneMapType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeToneMapType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeTrackPositionMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeTrackPositionMode(pub i32);
impl CMPNodeTrackPositionMode {
    pub const CMP_NODE_TRACK_POSITION_ABSOLUTE: Self = Self((0) as i32);
    pub const CMP_NODE_TRACK_POSITION_RELATIVE_START: Self = Self((1) as i32);
    pub const CMP_NODE_TRACK_POSITION_RELATIVE_FRAME: Self = Self((2) as i32);
    pub const CMP_NODE_TRACK_POSITION_ABSOLUTE_FRAME: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeTrackPositionMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeTrackPositionMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeTrackPositionMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeTrackPositionMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeTrackPositionMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeTrackPositionMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeGlareType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeGlareType(pub i32);
impl CMPNodeGlareType {
    pub const CMP_NODE_GLARE_SIMPLE_STAR: Self = Self((0) as i32);
    pub const CMP_NODE_GLARE_FOG_GLOW: Self = Self((1) as i32);
    pub const CMP_NODE_GLARE_STREAKS: Self = Self((2) as i32);
    pub const CMP_NODE_GLARE_GHOST: Self = Self((3) as i32);
    pub const CMP_NODE_GLARE_BLOOM: Self = Self((4) as i32);
    pub const CMP_NODE_GLARE_SUN_BEAMS: Self = Self((5) as i32);
    pub const CMP_NODE_GLARE_KERNEL: Self = Self((6) as i32);
}
impl core::ops::BitOr for CMPNodeGlareType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeGlareType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeGlareType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeGlareType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeGlareType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeGlareType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeKuwahara` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeKuwahara(pub i32);
impl CMPNodeKuwahara {
    pub const CMP_NODE_KUWAHARA_CLASSIC: Self = Self((0) as i32);
    pub const CMP_NODE_KUWAHARA_ANISOTROPIC: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeKuwahara { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeKuwahara { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeKuwahara { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeKuwahara { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeKuwahara { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeKuwahara { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeInterpolation` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeInterpolation(pub i32);
impl CMPNodeInterpolation {
    pub const CMP_NODE_INTERPOLATION_NEAREST: Self = Self((0) as i32);
    pub const CMP_NODE_INTERPOLATION_BILINEAR: Self = Self((1) as i32);
    pub const CMP_NODE_INTERPOLATION_BICUBIC: Self = Self((2) as i32);
    pub const CMP_NODE_INTERPOLATION_ANISOTROPIC: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeInterpolation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeInterpolation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeInterpolation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeInterpolation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeInterpolation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeInterpolation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeSetAlphaMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeSetAlphaMode(pub i32);
impl CMPNodeSetAlphaMode {
    pub const CMP_NODE_SETALPHA_MODE_APPLY: Self = Self((0) as i32);
    pub const CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeSetAlphaMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeSetAlphaMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeSetAlphaMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeSetAlphaMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeSetAlphaMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeSetAlphaMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeBlurType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeBlurType(pub i32);
impl CMPNodeBlurType {
    pub const CMP_NODE_BLUR_TYPE_BOX: Self = Self((0) as i32);
    pub const CMP_NODE_BLUR_TYPE_TENT: Self = Self((1) as i32);
    pub const CMP_NODE_BLUR_TYPE_QUAD: Self = Self((2) as i32);
    pub const CMP_NODE_BLUR_TYPE_CUBIC: Self = Self((3) as i32);
    pub const CMP_NODE_BLUR_TYPE_CATROM: Self = Self((4) as i32);
    pub const CMP_NODE_BLUR_TYPE_GAUSS: Self = Self((5) as i32);
    pub const CMP_NODE_BLUR_TYPE_MITCH: Self = Self((6) as i32);
    pub const CMP_NODE_BLUR_TYPE_FAST_GAUSS: Self = Self((7) as i32);
}
impl core::ops::BitOr for CMPNodeBlurType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeBlurType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeBlurType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeBlurType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeBlurType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeBlurType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeDenoisePrefilter` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeDenoisePrefilter(pub i32);
impl CMPNodeDenoisePrefilter {
    pub const CMP_NODE_DENOISE_PREFILTER_FAST: Self = Self((0) as i32);
    pub const CMP_NODE_DENOISE_PREFILTER_NONE: Self = Self((1) as i32);
    pub const CMP_NODE_DENOISE_PREFILTER_ACCURATE: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeDenoisePrefilter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeDenoisePrefilter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeDenoisePrefilter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeDenoisePrefilter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeDenoisePrefilter { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeDenoisePrefilter { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeDenoiseQuality` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeDenoiseQuality(pub i32);
impl CMPNodeDenoiseQuality {
    pub const CMP_NODE_DENOISE_QUALITY_SCENE: Self = Self((0) as i32);
    pub const CMP_NODE_DENOISE_QUALITY_HIGH: Self = Self((1) as i32);
    pub const CMP_NODE_DENOISE_QUALITY_BALANCED: Self = Self((2) as i32);
    pub const CMP_NODE_DENOISE_QUALITY_FAST: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeDenoiseQuality { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeDenoiseQuality { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeDenoiseQuality { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeDenoiseQuality { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeDenoiseQuality { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeDenoiseQuality { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeCombSepColorMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeCombSepColorMode(pub u8);
impl CMPNodeCombSepColorMode {
    pub const CMP_NODE_COMBSEP_COLOR_RGB: Self = Self((0) as u8);
    pub const CMP_NODE_COMBSEP_COLOR_HSV: Self = Self((1) as u8);
    pub const CMP_NODE_COMBSEP_COLOR_HSL: Self = Self((2) as u8);
    pub const CMP_NODE_COMBSEP_COLOR_YCC: Self = Self((3) as u8);
    pub const CMP_NODE_COMBSEP_COLOR_YUV: Self = Self((4) as u8);
}
impl core::ops::BitOr for CMPNodeCombSepColorMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeCombSepColorMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeCombSepColorMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeCombSepColorMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeCombSepColorMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeCombSepColorMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeCryptomatteSource` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeCryptomatteSource(pub i32);
impl CMPNodeCryptomatteSource {
    pub const CMP_NODE_CRYPTOMATTE_SOURCE_RENDER: Self = Self((0) as i32);
    pub const CMP_NODE_CRYPTOMATTE_SOURCE_IMAGE: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeCryptomatteSource { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeCryptomatteSource { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeCryptomatteSource { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeCryptomatteSource { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeCryptomatteSource { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeCryptomatteSource { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeChannelMatteColorSpace` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeChannelMatteColorSpace(pub i32);
impl CMPNodeChannelMatteColorSpace {
    pub const CMP_NODE_CHANNEL_MATTE_CS_RGB: Self = Self((0) as i32);
    pub const CMP_NODE_CHANNEL_MATTE_CS_HSV: Self = Self((1) as i32);
    pub const CMP_NODE_CHANNEL_MATTE_CS_YUV: Self = Self((2) as i32);
    pub const CMP_NODE_CHANNEL_MATTE_CS_YCC: Self = Self((3) as i32);
}
impl core::ops::BitOr for CMPNodeChannelMatteColorSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeChannelMatteColorSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeChannelMatteColorSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeChannelMatteColorSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeChannelMatteColorSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeChannelMatteColorSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeLensDistortionType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeLensDistortionType(pub i32);
impl CMPNodeLensDistortionType {
    pub const CMP_NODE_LENS_DISTORTION_RADIAL: Self = Self((0) as i32);
    pub const CMP_NODE_LENS_DISTORTION_HORIZONTAL: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeLensDistortionType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeLensDistortionType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeLensDistortionType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeLensDistortionType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeLensDistortionType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeLensDistortionType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeAlphaOverOperationType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeAlphaOverOperationType(pub i32);
impl CMPNodeAlphaOverOperationType {
    pub const CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER: Self = Self((0) as i32);
    pub const CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER: Self = Self((1) as i32);
    pub const CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeAlphaOverOperationType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeAlphaOverOperationType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeAlphaOverOperationType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeAlphaOverOperationType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeAlphaOverOperationType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeAlphaOverOperationType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeRelativeToPixelDataType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeRelativeToPixelDataType(pub i32);
impl CMPNodeRelativeToPixelDataType {
    pub const CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT: Self = Self((0) as i32);
    pub const CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_VECTOR: Self = Self((1) as i32);
}
impl core::ops::BitOr for CMPNodeRelativeToPixelDataType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeRelativeToPixelDataType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeRelativeToPixelDataType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeRelativeToPixelDataType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeRelativeToPixelDataType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeRelativeToPixelDataType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeRelativeToPixelReferenceDimension` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeRelativeToPixelReferenceDimension(pub i32);
impl CMPNodeRelativeToPixelReferenceDimension {
    pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_PER_DIMENSION: Self = Self((0) as i32);
    pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X: Self = Self((1) as i32);
    pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y: Self = Self((2) as i32);
    pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_GREATER: Self = Self((3) as i32);
    pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_SMALLER: Self = Self((4) as i32);
    pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_DIAGONAL: Self = Self((5) as i32);
}
impl core::ops::BitOr for CMPNodeRelativeToPixelReferenceDimension { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeRelativeToPixelReferenceDimension { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeRelativeToPixelReferenceDimension { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeRelativeToPixelReferenceDimension { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeRelativeToPixelReferenceDimension { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeRelativeToPixelReferenceDimension { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeStringToImageHorizontalAlignment` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeStringToImageHorizontalAlignment(pub i32);
impl CMPNodeStringToImageHorizontalAlignment {
    pub const CMP_NODE_STRING_TO_IMAGE_HORIZONTAL_ALIGNMENT_LEFT: Self = Self((0) as i32);
    pub const CMP_NODE_STRING_TO_IMAGE_HORIZONTAL_ALIGNMENT_CENTER: Self = Self((1) as i32);
    pub const CMP_NODE_STRING_TO_IMAGE_HORIZONTAL_ALIGNMENT_RIGHT: Self = Self((2) as i32);
}
impl core::ops::BitOr for CMPNodeStringToImageHorizontalAlignment { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeStringToImageHorizontalAlignment { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeStringToImageHorizontalAlignment { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeStringToImageHorizontalAlignment { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeStringToImageHorizontalAlignment { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeStringToImageHorizontalAlignment { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CMPNodeStringToImageVerticalAlignment` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CMPNodeStringToImageVerticalAlignment(pub i32);
impl CMPNodeStringToImageVerticalAlignment {
    pub const CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_TOP: Self = Self((0) as i32);
    pub const CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_TOP_BASELINE: Self = Self((1) as i32);
    pub const CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_MIDDLE: Self = Self((2) as i32);
    pub const CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_BOTTOM_BASELINE: Self = Self((3) as i32);
    pub const CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_BOTTOM: Self = Self((4) as i32);
}
impl core::ops::BitOr for CMPNodeStringToImageVerticalAlignment { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CMPNodeStringToImageVerticalAlignment { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CMPNodeStringToImageVerticalAlignment { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CMPNodeStringToImageVerticalAlignment { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CMPNodeStringToImageVerticalAlignment { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CMPNodeStringToImageVerticalAlignment { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eNodeScattering_PhaseFunc` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eNodeScattering_PhaseFunc(pub i16);
impl eNodeScattering_PhaseFunc {
    pub const SHD_PHASE_HENYEY_GREENSTEIN: Self = Self((0) as i16);
    pub const SHD_PHASE_FOURNIER_FORAND: Self = Self((1) as i16);
    pub const SHD_PHASE_DRAINE: Self = Self((2) as i16);
    pub const SHD_PHASE_RAYLEIGH: Self = Self((3) as i16);
    pub const SHD_PHASE_MIE: Self = Self((4) as i16);
}
impl core::ops::BitOr for eNodeScattering_PhaseFunc { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNodeScattering_PhaseFunc { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNodeScattering_PhaseFunc { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eNodeScattering_PhaseFunc { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eNodeScattering_PhaseFunc { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNodeScattering_PhaseFunc { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeShaderOutputTarget` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeShaderOutputTarget(pub i32);
impl NodeShaderOutputTarget {
    pub const SHD_OUTPUT_ALL: Self = Self((0) as i32);
    pub const SHD_OUTPUT_EEVEE: Self = Self((1) as i32);
    pub const SHD_OUTPUT_CYCLES: Self = Self((2) as i32);
}
impl core::ops::BitOr for NodeShaderOutputTarget { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeShaderOutputTarget { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeShaderOutputTarget { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeShaderOutputTarget { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeShaderOutputTarget { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeShaderOutputTarget { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeProximityTargetType` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeProximityTargetType(pub u8);
impl GeometryNodeProximityTargetType {
    pub const GEO_NODE_PROX_TARGET_POINTS: Self = Self((0) as u8);
    pub const GEO_NODE_PROX_TARGET_EDGES: Self = Self((1) as u8);
    pub const GEO_NODE_PROX_TARGET_FACES: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeProximityTargetType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeProximityTargetType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeProximityTargetType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeProximityTargetType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeProximityTargetType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeProximityTargetType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurvePrimitiveCircleMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurvePrimitiveCircleMode(pub i32);
impl GeometryNodeCurvePrimitiveCircleMode {
    pub const GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_POINTS: Self = Self((0) as i32);
    pub const GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_RADIUS: Self = Self((1) as i32);
}
impl core::ops::BitOr for GeometryNodeCurvePrimitiveCircleMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurvePrimitiveCircleMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurvePrimitiveCircleMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurvePrimitiveCircleMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurvePrimitiveCircleMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurvePrimitiveCircleMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveHandleType` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveHandleType(pub u8);
impl GeometryNodeCurveHandleType {
    pub const GEO_NODE_CURVE_HANDLE_FREE: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_HANDLE_AUTO: Self = Self((1) as u8);
    pub const GEO_NODE_CURVE_HANDLE_VECTOR: Self = Self((2) as u8);
    pub const GEO_NODE_CURVE_HANDLE_ALIGN: Self = Self((3) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveHandleType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveHandleType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveHandleType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveHandleType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveHandleType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveHandleType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveHandleMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveHandleMode(pub u8);
impl GeometryNodeCurveHandleMode {
    pub const GEO_NODE_CURVE_HANDLE_LEFT: Self = Self(((1 << 0)) as u8);
    pub const GEO_NODE_CURVE_HANDLE_RIGHT: Self = Self(((1 << 1)) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveHandleMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveHandleMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveHandleMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveHandleMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveHandleMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveHandleMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeDistributePointsInVolumeMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeDistributePointsInVolumeMode(pub i32);
impl GeometryNodeDistributePointsInVolumeMode {
    pub const GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME_DENSITY_RANDOM: Self = Self((0) as i32);
    pub const GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME_DENSITY_GRID: Self = Self((1) as i32);
}
impl core::ops::BitOr for GeometryNodeDistributePointsInVolumeMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeDistributePointsInVolumeMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeDistributePointsInVolumeMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeDistributePointsInVolumeMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeDistributePointsInVolumeMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeDistributePointsInVolumeMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeDistributePointsOnFacesMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeDistributePointsOnFacesMode(pub i32);
impl GeometryNodeDistributePointsOnFacesMode {
    pub const GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM: Self = Self((0) as i32);
    pub const GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_POISSON: Self = Self((1) as i32);
}
impl core::ops::BitOr for GeometryNodeDistributePointsOnFacesMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeDistributePointsOnFacesMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeDistributePointsOnFacesMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeDistributePointsOnFacesMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeDistributePointsOnFacesMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeDistributePointsOnFacesMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeExtrudeMeshMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeExtrudeMeshMode(pub u8);
impl GeometryNodeExtrudeMeshMode {
    pub const GEO_NODE_EXTRUDE_MESH_VERTICES: Self = Self((0) as u8);
    pub const GEO_NODE_EXTRUDE_MESH_EDGES: Self = Self((1) as u8);
    pub const GEO_NODE_EXTRUDE_MESH_FACES: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeExtrudeMeshMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeExtrudeMeshMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeExtrudeMeshMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeExtrudeMeshMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeExtrudeMeshMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeExtrudeMeshMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `FunctionNodeRotateEulerType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct FunctionNodeRotateEulerType(pub i32);
impl FunctionNodeRotateEulerType {
    pub const FN_NODE_ROTATE_EULER_TYPE_EULER: Self = Self((0) as i32);
    pub const FN_NODE_ROTATE_EULER_TYPE_AXIS_ANGLE: Self = Self((1) as i32);
}
impl core::ops::BitOr for FunctionNodeRotateEulerType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FunctionNodeRotateEulerType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FunctionNodeRotateEulerType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for FunctionNodeRotateEulerType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for FunctionNodeRotateEulerType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for FunctionNodeRotateEulerType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `FunctionNodeRotateEulerSpace` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct FunctionNodeRotateEulerSpace(pub i32);
impl FunctionNodeRotateEulerSpace {
    pub const FN_NODE_ROTATE_EULER_SPACE_OBJECT: Self = Self((0) as i32);
    pub const FN_NODE_ROTATE_EULER_SPACE_LOCAL: Self = Self((1) as i32);
}
impl core::ops::BitOr for FunctionNodeRotateEulerSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FunctionNodeRotateEulerSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FunctionNodeRotateEulerSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for FunctionNodeRotateEulerSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for FunctionNodeRotateEulerSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for FunctionNodeRotateEulerSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeAlignEulerToVectorAxis` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeAlignEulerToVectorAxis(pub i32);
impl NodeAlignEulerToVectorAxis {
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_X: Self = Self((0) as i32);
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_Y: Self = Self((1) as i32);
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_Z: Self = Self((2) as i32);
}
impl core::ops::BitOr for NodeAlignEulerToVectorAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeAlignEulerToVectorAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeAlignEulerToVectorAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeAlignEulerToVectorAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeAlignEulerToVectorAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeAlignEulerToVectorAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeAlignEulerToVectorPivotAxis` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeAlignEulerToVectorPivotAxis(pub i32);
impl NodeAlignEulerToVectorPivotAxis {
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_AUTO: Self = Self((0) as i32);
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_X: Self = Self((1) as i32);
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Y: Self = Self((2) as i32);
    pub const FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Z: Self = Self((3) as i32);
}
impl core::ops::BitOr for NodeAlignEulerToVectorPivotAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeAlignEulerToVectorPivotAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeAlignEulerToVectorPivotAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeAlignEulerToVectorPivotAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeAlignEulerToVectorPivotAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeAlignEulerToVectorPivotAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeTransformSpace` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeTransformSpace(pub u8);
impl GeometryNodeTransformSpace {
    pub const GEO_NODE_TRANSFORM_SPACE_ORIGINAL: Self = Self((0) as u8);
    pub const GEO_NODE_TRANSFORM_SPACE_RELATIVE: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeTransformSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeTransformSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeTransformSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeTransformSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeTransformSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeTransformSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodePointsToVolumeResolutionMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodePointsToVolumeResolutionMode(pub u8);
impl GeometryNodePointsToVolumeResolutionMode {
    pub const GEO_NODE_POINTS_TO_VOLUME_RESOLUTION_MODE_AMOUNT: Self = Self((0) as u8);
    pub const GEO_NODE_POINTS_TO_VOLUME_RESOLUTION_MODE_SIZE: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodePointsToVolumeResolutionMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodePointsToVolumeResolutionMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodePointsToVolumeResolutionMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodePointsToVolumeResolutionMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodePointsToVolumeResolutionMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodePointsToVolumeResolutionMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeMeshCircleFillType` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeMeshCircleFillType(pub u8);
impl GeometryNodeMeshCircleFillType {
    pub const GEO_NODE_MESH_CIRCLE_FILL_NONE: Self = Self((0) as u8);
    pub const GEO_NODE_MESH_CIRCLE_FILL_NGON: Self = Self((1) as u8);
    pub const GEO_NODE_MESH_CIRCLE_FILL_TRIANGLE_FAN: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeMeshCircleFillType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeMeshCircleFillType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeMeshCircleFillType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeMeshCircleFillType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeMeshCircleFillType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeMeshCircleFillType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeMergeByDistanceMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeMergeByDistanceMode(pub u8);
impl GeometryNodeMergeByDistanceMode {
    pub const GEO_NODE_MERGE_BY_DISTANCE_MODE_ALL: Self = Self((0) as u8);
    pub const GEO_NODE_MERGE_BY_DISTANCE_MODE_CONNECTED: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeMergeByDistanceMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeMergeByDistanceMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeMergeByDistanceMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeMergeByDistanceMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeMergeByDistanceMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeMergeByDistanceMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeUVUnwrapMethod` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeUVUnwrapMethod(pub u8);
impl GeometryNodeUVUnwrapMethod {
    pub const GEO_NODE_UV_UNWRAP_METHOD_ANGLE_BASED: Self = Self((0) as u8);
    pub const GEO_NODE_UV_UNWRAP_METHOD_CONFORMAL: Self = Self((1) as u8);
    pub const GEO_NODE_UV_UNWRAP_METHOD_MINIMUM_STRETCH: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeUVUnwrapMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeUVUnwrapMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeUVUnwrapMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeUVUnwrapMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeUVUnwrapMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeUVUnwrapMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeRealizeInstanceFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeRealizeInstanceFlag(pub i32);
impl GeometryNodeRealizeInstanceFlag {
    pub const GEO_NODE_REALIZE_TO_POINT_DOMAIN: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for GeometryNodeRealizeInstanceFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeRealizeInstanceFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeRealizeInstanceFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeRealizeInstanceFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeRealizeInstanceFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeRealizeInstanceFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeMeshLineMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeMeshLineMode(pub u8);
impl GeometryNodeMeshLineMode {
    pub const GEO_NODE_MESH_LINE_MODE_END_POINTS: Self = Self((0) as u8);
    pub const GEO_NODE_MESH_LINE_MODE_OFFSET: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeMeshLineMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeMeshLineMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeMeshLineMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeMeshLineMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeMeshLineMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeMeshLineMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeMeshLineCountMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeMeshLineCountMode(pub u8);
impl GeometryNodeMeshLineCountMode {
    pub const GEO_NODE_MESH_LINE_COUNT_TOTAL: Self = Self((0) as u8);
    pub const GEO_NODE_MESH_LINE_COUNT_RESOLUTION: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeMeshLineCountMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeMeshLineCountMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeMeshLineCountMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeMeshLineCountMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeMeshLineCountMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeMeshLineCountMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurvePrimitiveArcMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurvePrimitiveArcMode(pub u8);
impl GeometryNodeCurvePrimitiveArcMode {
    pub const GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_POINTS: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_RADIUS: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurvePrimitiveArcMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurvePrimitiveArcMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurvePrimitiveArcMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurvePrimitiveArcMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurvePrimitiveArcMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurvePrimitiveArcMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurvePrimitiveLineMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurvePrimitiveLineMode(pub u8);
impl GeometryNodeCurvePrimitiveLineMode {
    pub const GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_POINTS: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_DIRECTION: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurvePrimitiveLineMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurvePrimitiveLineMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurvePrimitiveLineMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurvePrimitiveLineMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurvePrimitiveLineMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurvePrimitiveLineMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurvePrimitiveQuadMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurvePrimitiveQuadMode(pub u8);
impl GeometryNodeCurvePrimitiveQuadMode {
    pub const GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_RECTANGLE: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_PARALLELOGRAM: Self = Self((1) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_TRAPEZOID: Self = Self((2) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_KITE: Self = Self((3) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_POINTS: Self = Self((4) as u8);
}
impl core::ops::BitOr for GeometryNodeCurvePrimitiveQuadMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurvePrimitiveQuadMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurvePrimitiveQuadMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurvePrimitiveQuadMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurvePrimitiveQuadMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurvePrimitiveQuadMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurvePrimitiveBezierSegmentMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurvePrimitiveBezierSegmentMode(pub u8);
impl GeometryNodeCurvePrimitiveBezierSegmentMode {
    pub const GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_POSITION: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_OFFSET: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurvePrimitiveBezierSegmentMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurvePrimitiveBezierSegmentMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurvePrimitiveBezierSegmentMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurvePrimitiveBezierSegmentMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurvePrimitiveBezierSegmentMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurvePrimitiveBezierSegmentMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveResampleMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveResampleMode(pub u8);
impl GeometryNodeCurveResampleMode {
    pub const GEO_NODE_CURVE_RESAMPLE_COUNT: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_RESAMPLE_LENGTH: Self = Self((1) as u8);
    pub const GEO_NODE_CURVE_RESAMPLE_EVALUATED: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveResampleMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveResampleMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveResampleMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveResampleMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveResampleMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveResampleMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveSampleMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveSampleMode(pub u8);
impl GeometryNodeCurveSampleMode {
    pub const GEO_NODE_CURVE_SAMPLE_FACTOR: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_SAMPLE_LENGTH: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveSampleMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveSampleMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveSampleMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveSampleMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveSampleMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveSampleMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveFilletMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveFilletMode(pub u8);
impl GeometryNodeCurveFilletMode {
    pub const GEO_NODE_CURVE_FILLET_BEZIER: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_FILLET_POLY: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveFilletMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveFilletMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveFilletMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveFilletMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveFilletMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveFilletMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeAttributeTransferMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeAttributeTransferMode(pub u8);
impl GeometryNodeAttributeTransferMode {
    pub const GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST_FACE_INTERPOLATED: Self = Self((0) as u8);
    pub const GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST: Self = Self((1) as u8);
    pub const GEO_NODE_ATTRIBUTE_TRANSFER_INDEX: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeAttributeTransferMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeAttributeTransferMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeAttributeTransferMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeAttributeTransferMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeAttributeTransferMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeAttributeTransferMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeRaycastMapMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeRaycastMapMode(pub u8);
impl GeometryNodeRaycastMapMode {
    pub const GEO_NODE_RAYCAST_INTERPOLATED: Self = Self((0) as u8);
    pub const GEO_NODE_RAYCAST_NEAREST: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeRaycastMapMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeRaycastMapMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeRaycastMapMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeRaycastMapMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeRaycastMapMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeRaycastMapMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveFillMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveFillMode(pub u8);
impl GeometryNodeCurveFillMode {
    pub const GEO_NODE_CURVE_FILL_MODE_TRIANGULATED: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_FILL_MODE_NGONS: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveFillMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveFillMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveFillMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveFillMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveFillMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveFillMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeCurveFillRule` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeCurveFillRule(pub u8);
impl GeometryNodeCurveFillRule {
    pub const GEO_NODE_CURVE_FILL_RULE_EVEN_ODD: Self = Self((0) as u8);
    pub const GEO_NODE_CURVE_FILL_RULE_NON_ZERO: Self = Self((1) as u8);
}
impl core::ops::BitOr for GeometryNodeCurveFillRule { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeCurveFillRule { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeCurveFillRule { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeCurveFillRule { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeCurveFillRule { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeCurveFillRule { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeMeshToPointsMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeMeshToPointsMode(pub u8);
impl GeometryNodeMeshToPointsMode {
    pub const GEO_NODE_MESH_TO_POINTS_VERTICES: Self = Self((0) as u8);
    pub const GEO_NODE_MESH_TO_POINTS_EDGES: Self = Self((1) as u8);
    pub const GEO_NODE_MESH_TO_POINTS_FACES: Self = Self((2) as u8);
    pub const GEO_NODE_MESH_TO_POINTS_CORNERS: Self = Self((3) as u8);
}
impl core::ops::BitOr for GeometryNodeMeshToPointsMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeMeshToPointsMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeMeshToPointsMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeMeshToPointsMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeMeshToPointsMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeMeshToPointsMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeStringToCurvesOverflowMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeStringToCurvesOverflowMode(pub u8);
impl GeometryNodeStringToCurvesOverflowMode {
    pub const GEO_NODE_STRING_TO_CURVES_MODE_OVERFLOW: Self = Self((0) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_MODE_SCALE_TO_FIT: Self = Self((1) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_MODE_TRUNCATE: Self = Self((2) as u8);
}
impl core::ops::BitOr for GeometryNodeStringToCurvesOverflowMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeStringToCurvesOverflowMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeStringToCurvesOverflowMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeStringToCurvesOverflowMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeStringToCurvesOverflowMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeStringToCurvesOverflowMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeStringToCurvesAlignXMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeStringToCurvesAlignXMode(pub u8);
impl GeometryNodeStringToCurvesAlignXMode {
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_X_LEFT: Self = Self((0) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_X_CENTER: Self = Self((1) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_X_RIGHT: Self = Self((2) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_X_JUSTIFY: Self = Self((3) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_X_FLUSH: Self = Self((4) as u8);
}
impl core::ops::BitOr for GeometryNodeStringToCurvesAlignXMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeStringToCurvesAlignXMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeStringToCurvesAlignXMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeStringToCurvesAlignXMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeStringToCurvesAlignXMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeStringToCurvesAlignXMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeStringToCurvesAlignYMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeStringToCurvesAlignYMode(pub u8);
impl GeometryNodeStringToCurvesAlignYMode {
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_Y_TOP_BASELINE: Self = Self((0) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_Y_TOP: Self = Self((1) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_Y_MIDDLE: Self = Self((2) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_Y_BOTTOM_BASELINE: Self = Self((3) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_ALIGN_Y_BOTTOM: Self = Self((4) as u8);
}
impl core::ops::BitOr for GeometryNodeStringToCurvesAlignYMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeStringToCurvesAlignYMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeStringToCurvesAlignYMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeStringToCurvesAlignYMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeStringToCurvesAlignYMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeStringToCurvesAlignYMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeStringToCurvesPivotMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeStringToCurvesPivotMode(pub u8);
impl GeometryNodeStringToCurvesPivotMode {
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_MIDPOINT: Self = Self((0) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_TOP_LEFT: Self = Self((1) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_TOP_CENTER: Self = Self((2) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_TOP_RIGHT: Self = Self((3) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_BOTTOM_LEFT: Self = Self((4) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_BOTTOM_CENTER: Self = Self((5) as u8);
    pub const GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_BOTTOM_RIGHT: Self = Self((6) as u8);
}
impl core::ops::BitOr for GeometryNodeStringToCurvesPivotMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeStringToCurvesPivotMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeStringToCurvesPivotMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeStringToCurvesPivotMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeStringToCurvesPivotMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeStringToCurvesPivotMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeDeleteGeometryMode` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeDeleteGeometryMode(pub i8);
impl GeometryNodeDeleteGeometryMode {
    pub const GEO_NODE_DELETE_GEOMETRY_MODE_ALL: Self = Self((0) as i8);
    pub const GEO_NODE_DELETE_GEOMETRY_MODE_EDGE_FACE: Self = Self((1) as i8);
    pub const GEO_NODE_DELETE_GEOMETRY_MODE_ONLY_FACE: Self = Self((2) as i8);
}
impl core::ops::BitOr for GeometryNodeDeleteGeometryMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeDeleteGeometryMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeDeleteGeometryMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeDeleteGeometryMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeDeleteGeometryMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeDeleteGeometryMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeScaleElementsMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeScaleElementsMode(pub i32);
impl GeometryNodeScaleElementsMode {
    pub const GEO_NODE_SCALE_ELEMENTS_UNIFORM: Self = Self((0) as i32);
    pub const GEO_NODE_SCALE_ELEMENTS_SINGLE_AXIS: Self = Self((1) as i32);
}
impl core::ops::BitOr for GeometryNodeScaleElementsMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeScaleElementsMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeScaleElementsMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeScaleElementsMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeScaleElementsMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeScaleElementsMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeCombSepColorMode` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeCombSepColorMode(pub i8);
impl NodeCombSepColorMode {
    pub const NODE_COMBSEP_COLOR_RGB: Self = Self((0) as i8);
    pub const NODE_COMBSEP_COLOR_HSV: Self = Self((1) as i8);
    pub const NODE_COMBSEP_COLOR_HSL: Self = Self((2) as i8);
}
impl core::ops::BitOr for NodeCombSepColorMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeCombSepColorMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeCombSepColorMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeCombSepColorMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeCombSepColorMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeCombSepColorMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeGizmoColor` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeGizmoColor(pub i32);
impl GeometryNodeGizmoColor {
    pub const GEO_NODE_GIZMO_COLOR_PRIMARY: Self = Self((0) as i32);
    pub const GEO_NODE_GIZMO_COLOR_SECONDARY: Self = Self((1) as i32);
    pub const GEO_NODE_GIZMO_COLOR_X: Self = Self((2) as i32);
    pub const GEO_NODE_GIZMO_COLOR_Y: Self = Self((3) as i32);
    pub const GEO_NODE_GIZMO_COLOR_Z: Self = Self((4) as i32);
}
impl core::ops::BitOr for GeometryNodeGizmoColor { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeGizmoColor { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeGizmoColor { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeGizmoColor { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeGizmoColor { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeGizmoColor { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodeLinearGizmoDrawStyle` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodeLinearGizmoDrawStyle(pub i32);
impl GeometryNodeLinearGizmoDrawStyle {
    pub const GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_ARROW: Self = Self((0) as i32);
    pub const GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_CROSS: Self = Self((1) as i32);
    pub const GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_BOX: Self = Self((2) as i32);
}
impl core::ops::BitOr for GeometryNodeLinearGizmoDrawStyle { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodeLinearGizmoDrawStyle { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodeLinearGizmoDrawStyle { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodeLinearGizmoDrawStyle { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodeLinearGizmoDrawStyle { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodeLinearGizmoDrawStyle { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGeometryTransformMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryTransformMode(pub i32);
impl NodeGeometryTransformMode {
    pub const GEO_NODE_TRANSFORM_MODE_COMPONENTS: Self = Self((0) as i32);
    pub const GEO_NODE_TRANSFORM_MODE_MATRIX: Self = Self((1) as i32);
}
impl core::ops::BitOr for NodeGeometryTransformMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryTransformMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryTransformMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryTransformMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryTransformMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryTransformMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGeometryMergeLayersMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryMergeLayersMode(pub i32);
impl NodeGeometryMergeLayersMode {
    pub const GEO_NODE_MERGE_LAYERS_BY_NAME: Self = Self((0) as i32);
    pub const GEO_NODE_MERGE_LAYERS_BY_ID: Self = Self((1) as i32);
}
impl core::ops::BitOr for NodeGeometryMergeLayersMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryMergeLayersMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryMergeLayersMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryMergeLayersMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryMergeLayersMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryMergeLayersMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodeGeometryGreasePencilStrokeType` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryGreasePencilStrokeType(pub i8);
impl NodeGeometryGreasePencilStrokeType {
    pub const GEO_NODE_GREASE_PENCIL_STROKE: Self = Self((0) as i8);
    pub const GEO_NODE_GREASE_PENCIL_FILL: Self = Self((1) as i8);
    pub const GEO_NODE_GREASE_PENCIL_BOTH: Self = Self((2) as i8);
}
impl core::ops::BitOr for NodeGeometryGreasePencilStrokeType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryGreasePencilStrokeType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryGreasePencilStrokeType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryGreasePencilStrokeType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryGreasePencilStrokeType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryGreasePencilStrokeType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `bNodeStack`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct bNodeStack {
    pub vec: [f32; 4],
    pub min: f32,
    pub max: f32,
    pub data: Option<Box<core::ffi::c_void>>,
    pub hasinput: i16,
    pub hasoutput: i16,
    pub datatype: eNodeStack_Datatype,
    pub sockettype: i16,
    pub is_copy: i16,
    pub external: i16,
    pub _pad: [u8; 4],
}
impl Default for bNodeStack {
    fn default() -> Self {
        Self {
            vec: [0.0; 4],
            min: 0.0,
            max: 0.0,
            data: None,
            hasinput: (0) as i16,
            hasoutput: (0) as i16,
            datatype: eNodeStack_Datatype(0),
            sockettype: (0) as i16,
            is_copy: (0) as i16,
            external: (0) as i16,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `bNodeSocket`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct bNodeSocket {
    pub next: Option<Box<bNodeSocket>>,
    pub prev: Option<Box<bNodeSocket>>,
    pub prop: Option<Box<IDProperty>>,
    pub identifier: [u8; 64],
    pub name: [u8; 64],
    pub storage: Option<Box<core::ffi::c_void>>,
    pub r#type: eNodeSocketDatatype,
    pub flag: eNodeSocketFlag,
    pub limit: i16,
    pub in_out: eNodeSocketInOut,
    pub typeinfo: Option<Box<bNodeSocketType>>,
    pub idname: [u8; 64],
    pub default_value: Option<Box<core::ffi::c_void>>,
    pub stack_index: i32,
    pub display_shape: eNodeSocketDisplayShape,
    pub attribute_domain: i8,
    pub _pad: [u8; 2],
    pub label: [u8; 64],
    pub description: [u8; 64],
    pub default_attribute_name: Option<Box<[u8]>>,
    pub own_index: i32, // deprecated in the original, kept for file compatibility
    pub to_index: i32, // deprecated in the original, kept for file compatibility
    pub link: Option<Box<bNodeLink>>,
    pub ns: bNodeStack, // deprecated in the original, kept for file compatibility
    pub runtime: Option<Box<bNodeSocketRuntime>>,
}
impl Default for bNodeSocket {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            prop: None,
            identifier: dna_char_array::<64>(b""),
            name: dna_char_array::<64>(b""),
            storage: None,
            r#type: eNodeSocketDatatype(0),
            flag: eNodeSocketFlag(0),
            limit: (0) as i16,
            in_out: eNodeSocketInOut(0),
            typeinfo: None,
            idname: dna_char_array::<64>(b""),
            default_value: None,
            stack_index: (0) as i32,
            display_shape: eNodeSocketDisplayShape((eNodeSocketDisplayShape::SOCK_DISPLAY_SHAPE_CIRCLE.0) as i8),
            attribute_domain: (0) as i8,
            _pad: [0; 2],
            label: dna_char_array::<64>(b""),
            description: dna_char_array::<64>(b""),
            default_attribute_name: None,
            own_index: (0) as i32,
            to_index: (0) as i32,
            link: None,
            ns: Default::default(),
            runtime: None,
        }
    }
}

/// DNA struct `bNodePanelState`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodePanelState {
    pub identifier: i32,
    pub flag: eNodePanelFlag,
    pub _pad: [u8; 3],
}
impl Default for bNodePanelState {
    fn default() -> Self {
        Self {
            identifier: (0) as i32,
            flag: eNodePanelFlag(0),
            _pad: [0; 3],
        }
    }
}

/// DNA struct `bNode`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct bNode {
    pub next: Option<Box<bNode>>,
    pub prev: Option<Box<bNode>>,
    pub inputs: ListBaseT<bNodeSocket>,
    pub outputs: ListBaseT<bNodeSocket>,
    pub name: [u8; 64],
    pub identifier: i32,
    pub flag: eNode_Flag,
    pub idname: [u8; 64],
    pub typeinfo: Option<Box<bNodeType>>,
    pub type_legacy: i16,
    pub ui_order: i16,
    pub custom1: i16,
    pub custom2: i16,
    pub custom3: f32,
    pub custom4: f32,
    pub warning_propagation: NodeWarningPropagation,
    pub _pad: [u8; 7],
    pub id: Option<Box<ID>>,
    pub storage: Option<Box<core::ffi::c_void>>,
    pub prop: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub parent: Option<Box<bNode>>,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub locx_legacy: f32,
    pub locy_legacy: f32,
    pub offsetx_legacy: f32,
    pub offsety_legacy: f32,
    pub label: [u8; 64],
    pub color: [f32; 3],
    pub num_panel_states: i32,
    pub panel_states_array: Option<Box<bNodePanelState>>,
    pub runtime: Option<Box<bNodeRuntime>>,
}
impl Default for bNode {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            inputs: Default::default(),
            outputs: Default::default(),
            name: dna_char_array::<64>(b""),
            identifier: (0) as i32,
            flag: eNode_Flag(0),
            idname: dna_char_array::<64>(b""),
            typeinfo: None,
            type_legacy: (0) as i16,
            ui_order: (0) as i16,
            custom1: (0) as i16,
            custom2: (0) as i16,
            custom3: 0.0,
            custom4: 0.0,
            warning_propagation: NodeWarningPropagation((NodeWarningPropagation::NODE_WARNING_PROPAGATION_ALL.0) as i8),
            _pad: [0; 7],
            id: None,
            storage: None,
            prop: None,
            system_properties: None,
            parent: None,
            location: [0.0; 2],
            width: 0.0,
            height: 0.0,
            locx_legacy: 0.0,
            locy_legacy: 0.0,
            offsetx_legacy: 0.0,
            offsety_legacy: 0.0,
            label: dna_char_array::<64>(b""),
            color: [0.0; 3],
            num_panel_states: (0) as i32,
            panel_states_array: None,
            runtime: None,
        }
    }
}

/// DNA struct `bNodeInstanceKey`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeInstanceKey {
    pub value: u32,
    pub operator: bool,
}
impl Default for bNodeInstanceKey {
    fn default() -> Self {
        Self {
            value: (0) as u32,
            operator: false,
        }
    }
}

/// DNA struct `bNodeLink`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeLink {
    pub next: Option<Box<bNodeLink>>,
    pub prev: Option<Box<bNodeLink>>,
    pub fromnode: Option<Box<bNode>>,
    pub tonode: Option<Box<bNode>>,
    pub fromsock: Option<Box<bNodeSocket>>,
    pub tosock: Option<Box<bNodeSocket>>,
    pub flag: eNodeLink_Flag,
    pub multi_input_sort_id: i32,
}
impl Default for bNodeLink {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            fromnode: None,
            tonode: None,
            fromsock: None,
            tosock: None,
            flag: eNodeLink_Flag(0),
            multi_input_sort_id: (0) as i32,
        }
    }
}

/// DNA struct `bNestedNodePath`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNestedNodePath {
    pub node_id: i32,
    pub id_in_node: i32,
}
impl Default for bNestedNodePath {
    fn default() -> Self {
        Self {
            node_id: (0) as i32,
            id_in_node: (0) as i32,
        }
    }
}

/// DNA struct `bNestedNodeRef`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNestedNodeRef {
    pub id: i32,
    pub _pad: [u8; 4],
    pub path: bNestedNodePath,
}
impl Default for bNestedNodeRef {
    fn default() -> Self {
        Self {
            id: (0) as i32,
            _pad: [0; 4],
            path: core::array::from_fn(|_| Default::default()),
        }
    }
}

/// DNA struct `bNodeTree`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeTree {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
    pub owner_id: Option<Box<ID>>,
    pub typeinfo: Option<Box<bNodeTreeType>>,
    pub idname: [u8; 64],
    pub description: Option<Box<[u8]>>,
    pub gpd: Option<Box<bGPdata>>,
    pub view_center: [f32; 2],
    pub view_width: f32,
    pub next_node_identifier_seed: u32,
    pub nodes: ListBaseT<bNode>,
    pub links: ListBaseT<bNodeLink>,
    pub r#type: eNodeTree_Type,
    pub cur_index: i32,
    pub flag: eNodeTree_Flag,
    pub chunksize: i32, // deprecated in the original, kept for file compatibility
    pub execution_mode: i32, // deprecated in the original, kept for file compatibility
    pub precision: i32, // deprecated in the original, kept for file compatibility
    pub color_tag: i32,
    pub default_group_node_width: i32,
    pub viewer_border: rctf,
    pub inputs_legacy: ListBaseT<bNodeSocket>, // deprecated in the original, kept for file compatibility
    pub outputs_legacy: ListBaseT<bNodeSocket>, // deprecated in the original, kept for file compatibility
    pub tree_interface: bNodeTreeInterface,
    pub active_viewer_key: bNodeInstanceKey,
    pub nested_node_refs_num: i32,
    pub nested_node_refs: Option<Box<bNestedNodeRef>>,
    pub geometry_node_asset_traits: Option<Box<GeometryNodeAssetTraits>>,
    pub compositor_node_asset_traits: Option<Box<CompositorNodeAssetTraits>>,
    pub preview: Option<Box<PreviewImage>>,
    pub runtime: Option<Box<bNodeTreeRuntime>>,
}
impl bNodeTree {
    /// ID type code (ID_NT = MAKE_ID2 in DNA_ID_enums.h).
    pub const ID_TYPE: i32 = 21582;
}
impl Default for bNodeTree {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
            owner_id: None,
            typeinfo: None,
            idname: dna_char_array::<64>(b""),
            description: None,
            gpd: None,
            view_center: [0.0; 2],
            view_width: 0.0,
            next_node_identifier_seed: (0) as u32,
            nodes: Default::default(),
            links: Default::default(),
            r#type: eNodeTree_Type(0),
            cur_index: (0) as i32,
            flag: eNodeTree_Flag(0),
            chunksize: (0) as i32,
            execution_mode: (0) as i32,
            precision: (0) as i32,
            color_tag: (0) as i32,
            default_group_node_width: (0) as i32,
            viewer_border: Default::default(),
            inputs_legacy: Default::default(),
            outputs_legacy: Default::default(),
            tree_interface: Default::default(),
            active_viewer_key: Default::default(),
            nested_node_refs_num: (0) as i32,
            nested_node_refs: None,
            geometry_node_asset_traits: None,
            compositor_node_asset_traits: None,
            preview: None,
            runtime: None,
        }
    }
}

/// DNA struct `bNodeSocketValueInt`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueInt {
    pub subtype: i32,
    pub value: i32,
    pub min: i32,
    pub max: i32,
}
impl Default for bNodeSocketValueInt {
    fn default() -> Self {
        Self {
            subtype: (0) as i32,
            value: (0) as i32,
            min: (0) as i32,
            max: (0) as i32,
        }
    }
}

/// DNA struct `bNodeSocketValueFloat`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueFloat {
    pub subtype: i32,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub precision: i32,
}
impl Default for bNodeSocketValueFloat {
    fn default() -> Self {
        Self {
            subtype: (0) as i32,
            value: 0.0,
            min: 0.0,
            max: 0.0,
            step: 0.1,
            precision: (3) as i32,
        }
    }
}

/// DNA struct `bNodeSocketValueBoolean`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueBoolean {
    pub value: i8,
}
impl Default for bNodeSocketValueBoolean {
    fn default() -> Self {
        Self {
            value: (0) as i8,
        }
    }
}

/// DNA struct `bNodeSocketValueVector`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueVector {
    pub subtype: i32,
    pub value: [f32; 4],
    pub min: f32,
    pub max: f32,
    pub dimensions: i32,
}
impl Default for bNodeSocketValueVector {
    fn default() -> Self {
        Self {
            subtype: (0) as i32,
            value: [0.0; 4],
            min: 0.0,
            max: 0.0,
            dimensions: (0) as i32,
        }
    }
}

/// DNA struct `bNodeSocketValueIntVector`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueIntVector {
    pub subtype: i32,
    pub value: [i32; 3],
    pub min: i32,
    pub max: i32,
    pub dimensions: i32,
}
impl Default for bNodeSocketValueIntVector {
    fn default() -> Self {
        Self {
            subtype: (0) as i32,
            value: [0; 3],
            min: (0) as i32,
            max: (0) as i32,
            dimensions: (0) as i32,
        }
    }
}

/// DNA struct `bNodeSocketValueRotation`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueRotation {
    pub value_euler: [f32; 3],
}
impl Default for bNodeSocketValueRotation {
    fn default() -> Self {
        Self {
            value_euler: [0.0; 3],
        }
    }
}

/// DNA struct `bNodeSocketValueRGBA`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueRGBA {
    pub value: [f32; 4],
}
impl Default for bNodeSocketValueRGBA {
    fn default() -> Self {
        Self {
            value: [0.0; 4],
        }
    }
}

/// DNA struct `bNodeSocketValueString`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueString {
    pub subtype: i32,
    pub _pad: [u8; 4],
    pub value: [u8; 1024],
}
impl Default for bNodeSocketValueString {
    fn default() -> Self {
        Self {
            subtype: (0) as i32,
            _pad: [0; 4],
            value: dna_char_array::<1024>(b""),
        }
    }
}

/// DNA struct `bNodeSocketValueObject`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueObject {
    pub value: Option<Box<Object>>,
}
impl Default for bNodeSocketValueObject {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueImage`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueImage {
    pub value: Option<Box<Image>>,
}
impl Default for bNodeSocketValueImage {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueCollection`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueCollection {
    pub value: Option<Box<Collection>>,
}
impl Default for bNodeSocketValueCollection {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueTexture`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueTexture {
    pub value: Option<Box<Tex>>,
}
impl Default for bNodeSocketValueTexture {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueMaterial`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueMaterial {
    pub value: Option<Box<Material>>,
}
impl Default for bNodeSocketValueMaterial {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueFont`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueFont {
    pub value: Option<Box<VFont>>,
}
impl Default for bNodeSocketValueFont {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueScene`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueScene {
    pub value: Option<Box<Scene>>,
}
impl Default for bNodeSocketValueScene {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueText`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueText {
    pub value: Option<Box<Text>>,
}
impl Default for bNodeSocketValueText {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueMask`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueMask {
    pub value: Option<Box<Mask>>,
}
impl Default for bNodeSocketValueMask {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueSound`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueSound {
    pub value: Option<Box<bSound>>,
}
impl Default for bNodeSocketValueSound {
    fn default() -> Self {
        Self {
            value: None,
        }
    }
}

/// DNA struct `bNodeSocketValueMenu`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueMenu {
    pub value: i32,
    pub runtime_flag: i32,
    pub enum_items: Option<Box<RuntimeNodeEnumItems>>,
}
impl Default for bNodeSocketValueMenu {
    fn default() -> Self {
        Self {
            value: (0) as i32,
            runtime_flag: (0) as i32,
            enum_items: None,
        }
    }
}

/// DNA enum `ClosureSocketValueType` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ClosureSocketValueType(pub u8);
impl ClosureSocketValueType {
    pub const None: Self = Self((0) as u8);
    pub const FloatCurve: Self = Self((1) as u8);
    pub const VectorCurves: Self = Self((2) as u8);
    pub const RGBCurves: Self = Self((3) as u8);
    pub const ColorRamp: Self = Self((4) as u8);
}
impl core::ops::BitOr for ClosureSocketValueType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ClosureSocketValueType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ClosureSocketValueType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ClosureSocketValueType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ClosureSocketValueType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ClosureSocketValueType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `bNodeSocketValueClosure`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct bNodeSocketValueClosure {
    pub r#type: ClosureSocketValueType,
    pub _pad: [u8; 7],
    pub curve_mapping: Option<Box<CurveMapping>>,
    pub color_ramp: Option<Box<ColorBand>>,
}
impl Default for bNodeSocketValueClosure {
    fn default() -> Self {
        Self {
            r#type: ClosureSocketValueType((ClosureSocketValueType::None.0) as u8),
            _pad: [0; 7],
            curve_mapping: None,
            color_ramp: None,
        }
    }
}

/// DNA struct `GeometryNodeAssetTraits`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeAssetTraits {
    pub flag: i32,
    pub _pad: [u8; 4],
    pub node_tool_idname: Option<Box<[u8]>>,
}
impl Default for GeometryNodeAssetTraits {
    fn default() -> Self {
        Self {
            flag: (0) as i32,
            _pad: [0; 4],
            node_tool_idname: None,
        }
    }
}

/// DNA struct `CompositorNodeAssetTraits`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CompositorNodeAssetTraits {
    pub flag: i32,
    pub _pad: [u8; 4],
}
impl Default for CompositorNodeAssetTraits {
    fn default() -> Self {
        Self {
            flag: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeFrame`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeFrame {
    pub label_size: i16,
}
impl Default for NodeFrame {
    fn default() -> Self {
        Self {
            label_size: (0) as i16,
        }
    }
}

/// DNA struct `NodeReroute`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeReroute {
}
impl Default for NodeReroute {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeImplicitConversion`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeImplicitConversion {
}
impl Default for NodeImplicitConversion {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeImageAnim`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeImageAnim {
    pub sfra: i32, // deprecated in the original, kept for file compatibility
    pub nr: i32, // deprecated in the original, kept for file compatibility
    pub cyclic: i8, // deprecated in the original, kept for file compatibility
    pub movie: i8, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 2],
}
impl Default for NodeImageAnim {
    fn default() -> Self {
        Self {
            sfra: (0) as i32,
            nr: (0) as i32,
            cyclic: (0) as i8,
            movie: (0) as i8,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `ColorCorrectionData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct ColorCorrectionData {
    pub contrast: f32, // deprecated in the original, kept for file compatibility
    pub gamma: f32, // deprecated in the original, kept for file compatibility
    pub gain: f32, // deprecated in the original, kept for file compatibility
    pub lift: f32, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 4],
}
impl Default for ColorCorrectionData {
    fn default() -> Self {
        Self {
            contrast: 0.0,
            gamma: 0.0,
            gain: 0.0,
            lift: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeColorCorrection`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeColorCorrection {
    pub shadows: ColorCorrectionData, // deprecated in the original, kept for file compatibility
    pub midtones: ColorCorrectionData, // deprecated in the original, kept for file compatibility
    pub highlights: ColorCorrectionData, // deprecated in the original, kept for file compatibility
    pub startmidtones: f32, // deprecated in the original, kept for file compatibility
    pub endmidtones: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeColorCorrection {
    fn default() -> Self {
        Self {
            shadows: Default::default(),
            midtones: Default::default(),
            highlights: Default::default(),
            startmidtones: 0.0,
            endmidtones: 0.0,
        }
    }
}

/// DNA struct `NodeBokehImage`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeBokehImage {
    pub flaps: i32, // deprecated in the original, kept for file compatibility
    pub rounding: f32, // deprecated in the original, kept for file compatibility
    pub catadioptric: f32, // deprecated in the original, kept for file compatibility
    pub lensshift: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeBokehImage {
    fn default() -> Self {
        Self {
            flaps: (0) as i32,
            rounding: 0.0,
            catadioptric: 0.0,
            lensshift: 0.0,
        }
    }
}

/// DNA struct `NodeBoxMask`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeBoxMask {
    pub y: f32, // deprecated in the original, kept for file compatibility
    pub rotation: f32, // deprecated in the original, kept for file compatibility
    pub height: f32, // deprecated in the original, kept for file compatibility
    pub width: f32, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 4],
}
impl Default for NodeBoxMask {
    fn default() -> Self {
        Self {
            y: 0.0,
            rotation: 0.0,
            height: 0.0,
            width: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeEllipseMask`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEllipseMask {
    pub y: f32, // deprecated in the original, kept for file compatibility
    pub rotation: f32, // deprecated in the original, kept for file compatibility
    pub height: f32, // deprecated in the original, kept for file compatibility
    pub width: f32, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 4],
}
impl Default for NodeEllipseMask {
    fn default() -> Self {
        Self {
            y: 0.0,
            rotation: 0.0,
            height: 0.0,
            width: 0.0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeImageLayer`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeImageLayer {
    pub pass_name: [u8; 64],
}
impl Default for NodeImageLayer {
    fn default() -> Self {
        Self {
            pass_name: dna_char_array::<64>(b""),
        }
    }
}

/// DNA struct `NodeBlurData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeBlurData {
    pub sizey: i16, // deprecated in the original, kept for file compatibility
    pub samples: i16, // deprecated in the original, kept for file compatibility
    pub maxspeed: i16, // deprecated in the original, kept for file compatibility
    pub minspeed: i16, // deprecated in the original, kept for file compatibility
    pub relative: i16, // deprecated in the original, kept for file compatibility
    pub aspect: i16, // deprecated in the original, kept for file compatibility
    pub curved: i16, // deprecated in the original, kept for file compatibility
    pub fac: f32, // deprecated in the original, kept for file compatibility
    pub percentx: f32, // deprecated in the original, kept for file compatibility
    pub percenty: f32, // deprecated in the original, kept for file compatibility
    pub filtertype: i16, // deprecated in the original, kept for file compatibility
    pub bokeh: i8, // deprecated in the original, kept for file compatibility
    pub gamma: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeBlurData {
    fn default() -> Self {
        Self {
            sizey: (0) as i16,
            samples: (0) as i16,
            maxspeed: (0) as i16,
            minspeed: (0) as i16,
            relative: (0) as i16,
            aspect: (0) as i16,
            curved: (0) as i16,
            fac: 0.0,
            percentx: 0.0,
            percenty: 0.0,
            filtertype: (0) as i16,
            bokeh: (0) as i8,
            gamma: (0) as i8,
        }
    }
}

/// DNA struct `NodeDBlurData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeDBlurData {
    pub center_y: f32, // deprecated in the original, kept for file compatibility
    pub distance: f32, // deprecated in the original, kept for file compatibility
    pub angle: f32, // deprecated in the original, kept for file compatibility
    pub spin: f32, // deprecated in the original, kept for file compatibility
    pub zoom: f32, // deprecated in the original, kept for file compatibility
    pub iter: i16, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 2],
}
impl Default for NodeDBlurData {
    fn default() -> Self {
        Self {
            center_y: 0.0,
            distance: 0.0,
            angle: 0.0,
            spin: 0.0,
            zoom: 0.0,
            iter: (0) as i16,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `NodeBilateralBlurData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeBilateralBlurData {
    pub sigma_space: f32, // deprecated in the original, kept for file compatibility
    pub iter: i16, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 2],
}
impl Default for NodeBilateralBlurData {
    fn default() -> Self {
        Self {
            sigma_space: 0.0,
            iter: (0) as i16,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `NodeKuwaharaData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeKuwaharaData {
    pub variation: i16, // deprecated in the original, kept for file compatibility
    pub uniformity: i32, // deprecated in the original, kept for file compatibility
    pub sharpness: f32, // deprecated in the original, kept for file compatibility
    pub eccentricity: f32, // deprecated in the original, kept for file compatibility
    pub high_precision: i8, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 3],
}
impl Default for NodeKuwaharaData {
    fn default() -> Self {
        Self {
            variation: (0) as i16,
            uniformity: (0) as i32,
            sharpness: 0.0,
            eccentricity: 0.0,
            high_precision: (0) as i8,
            _pad: [0; 3],
        }
    }
}

/// DNA struct `NodeAntiAliasingData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeAntiAliasingData {
    pub contrast_limit: f32, // deprecated in the original, kept for file compatibility
    pub corner_rounding: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeAntiAliasingData {
    fn default() -> Self {
        Self {
            contrast_limit: 0.0,
            corner_rounding: 0.0,
        }
    }
}

/// DNA struct `NodeHueSat`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeHueSat {
    pub sat: f32, // deprecated in the original, kept for file compatibility
    pub val: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeHueSat {
    fn default() -> Self {
        Self {
            sat: 0.0,
            val: 0.0,
        }
    }
}

/// DNA struct `NodeImageFile`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeImageFile {
    pub im_format: ImageFormatData,
    pub sfra: i32,
    pub efra: i32,
}
impl Default for NodeImageFile {
    fn default() -> Self {
        Self {
            im_format: Default::default(),
            sfra: (0) as i32,
            efra: (0) as i32,
        }
    }
}

/// DNA struct `NodeCompositorFileOutputItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCompositorFileOutputItem {
    pub identifier: i32,
    pub socket_type: eNodeSocketDatatype,
    pub vector_socket_dimensions: i8,
    pub override_node_format: i8,
    pub save_as_render: i8,
    pub _pad: [u8; 7],
    pub name: Option<Box<[u8]>>,
    pub format: ImageFormatData,
}
impl Default for NodeCompositorFileOutputItem {
    fn default() -> Self {
        Self {
            identifier: (0) as i32,
            socket_type: eNodeSocketDatatype(0),
            vector_socket_dimensions: (0) as i8,
            override_node_format: (0) as i8,
            save_as_render: (0) as i8,
            _pad: [0; 7],
            name: None,
            format: Default::default(),
        }
    }
}

/// DNA struct `NodeCompositorFileOutput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCompositorFileOutput {
    pub file_name: Option<Box<[u8]>>,
    pub format: ImageFormatData,
    pub items: Option<Box<NodeCompositorFileOutputItem>>,
    pub items_count: i32,
    pub active_item_index: i32,
    pub save_as_render: i8,
    pub use_file_extension: i8,
    pub _pad: [u8; 6],
}
impl Default for NodeCompositorFileOutput {
    fn default() -> Self {
        Self {
            file_name: None,
            format: Default::default(),
            items: None,
            items_count: (0) as i32,
            active_item_index: (0) as i32,
            save_as_render: (0) as i8,
            use_file_extension: (0) as i8,
            _pad: [0; 6],
        }
    }
}

/// DNA struct `NodeImageMultiFileSocket`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeImageMultiFileSocket {
    pub use_node_format: i16, // deprecated in the original, kept for file compatibility
    pub save_as_render: i8, // deprecated in the original, kept for file compatibility
    pub _pad1: [u8; 3],
    pub path: [u8; 1024], // deprecated in the original, kept for file compatibility
    pub format: ImageFormatData, // deprecated in the original, kept for file compatibility
    pub layer: [u8; 62], // deprecated in the original, kept for file compatibility
    pub _pad2: [u8; 2],
}
impl Default for NodeImageMultiFileSocket {
    fn default() -> Self {
        Self {
            use_node_format: (0) as i16,
            save_as_render: (0) as i8,
            _pad1: [0; 3],
            path: [0; 1024],
            format: Default::default(),
            layer: [0; 62],
            _pad2: [0; 2],
        }
    }
}

/// DNA struct `NodeChroma`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeChroma {
    pub t2: f32, // deprecated in the original, kept for file compatibility
    pub t3: f32, // deprecated in the original, kept for file compatibility
    pub fsize: f32, // deprecated in the original, kept for file compatibility
    pub fstrength: f32, // deprecated in the original, kept for file compatibility
    pub falpha: f32, // deprecated in the original, kept for file compatibility
    pub key: [f32; 4], // deprecated in the original, kept for file compatibility
    pub algorithm: i16, // deprecated in the original, kept for file compatibility
    pub channel: i16, // deprecated in the original, kept for file compatibility
}
impl Default for NodeChroma {
    fn default() -> Self {
        Self {
            t2: 0.0,
            t3: 0.0,
            fsize: 0.0,
            fstrength: 0.0,
            falpha: 0.0,
            key: [0.0; 4],
            algorithm: (0) as i16,
            channel: (0) as i16,
        }
    }
}

/// DNA struct `NodeTwoXYs`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTwoXYs {
    pub x2: i16, // deprecated in the original, kept for file compatibility
    pub y1: i16, // deprecated in the original, kept for file compatibility
    pub y2: i16, // deprecated in the original, kept for file compatibility
    pub fac_x1: f32, // deprecated in the original, kept for file compatibility
    pub fac_x2: f32, // deprecated in the original, kept for file compatibility
    pub fac_y1: f32, // deprecated in the original, kept for file compatibility
    pub fac_y2: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeTwoXYs {
    fn default() -> Self {
        Self {
            x2: (0) as i16,
            y1: (0) as i16,
            y2: (0) as i16,
            fac_x1: 0.0,
            fac_x2: 0.0,
            fac_y1: 0.0,
            fac_y2: 0.0,
        }
    }
}

/// DNA struct `NodeTwoFloats`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTwoFloats {
    pub y: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeTwoFloats {
    fn default() -> Self {
        Self {
            y: 0.0,
        }
    }
}

/// DNA struct `NodeVertexCol`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeVertexCol {
}
impl Default for NodeVertexCol {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeCMPCombSepColor`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCMPCombSepColor {
    pub ycc_mode: u8,
}
impl Default for NodeCMPCombSepColor {
    fn default() -> Self {
        Self {
            ycc_mode: (0) as u8,
        }
    }
}

/// DNA struct `NodeDefocus`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeDefocus {
    pub gamco: i8, // deprecated in the original, kept for file compatibility
    pub no_zbuf: i8,
    pub _pad0: i8,
    pub fstop: f32,
    pub maxblur: f32,
    pub scale: f32,
    pub rotation: f32,
}
impl Default for NodeDefocus {
    fn default() -> Self {
        Self {
            gamco: (0) as i8,
            no_zbuf: (1) as i8,
            _pad0: 0,
            fstop: 0.0,
            maxblur: 0.0,
            scale: 0.0,
            rotation: 0.0,
        }
    }
}

/// DNA struct `NodeScriptDict`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct NodeScriptDict {
    pub node: Option<Box<core::ffi::c_void>>,
}
impl Default for NodeScriptDict {
    fn default() -> Self {
        Self {
            node: None,
        }
    }
}

/// DNA struct `NodeGlare`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGlare {
    pub quality: i8, // deprecated in the original, kept for file compatibility
    pub iter: i8, // deprecated in the original, kept for file compatibility
    pub angle: i8, // deprecated in the original, kept for file compatibility
    pub _pad0: i8,
    pub size: i8, // deprecated in the original, kept for file compatibility
    pub star_45: i8, // deprecated in the original, kept for file compatibility
    pub streaks: i8, // deprecated in the original, kept for file compatibility
    pub colmod: f32, // deprecated in the original, kept for file compatibility
    pub mix: f32, // deprecated in the original, kept for file compatibility
    pub threshold: f32, // deprecated in the original, kept for file compatibility
    pub fade: f32, // deprecated in the original, kept for file compatibility
    pub angle_ofs: f32, // deprecated in the original, kept for file compatibility
    pub _pad1: [u8; 4],
}
impl Default for NodeGlare {
    fn default() -> Self {
        Self {
            quality: (0) as i8,
            iter: (0) as i8,
            angle: (0) as i8,
            _pad0: 0,
            size: (0) as i8,
            star_45: (0) as i8,
            streaks: (0) as i8,
            colmod: 0.0,
            mix: 0.0,
            threshold: 0.0,
            fade: 0.0,
            angle_ofs: 0.0,
            _pad1: [0; 4],
        }
    }
}

/// DNA struct `NodeTonemap`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTonemap {
    pub offset: f32, // deprecated in the original, kept for file compatibility
    pub gamma: f32, // deprecated in the original, kept for file compatibility
    pub f: f32, // deprecated in the original, kept for file compatibility
    pub m: f32, // deprecated in the original, kept for file compatibility
    pub a: f32, // deprecated in the original, kept for file compatibility
    pub c: f32, // deprecated in the original, kept for file compatibility
    pub r#type: i32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeTonemap {
    fn default() -> Self {
        Self {
            offset: 0.0,
            gamma: 0.0,
            f: 0.0,
            m: 0.0,
            a: 0.0,
            c: 0.0,
            r#type: (0) as i32,
        }
    }
}

/// DNA struct `NodeLensDist`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeLensDist {
    pub proj: i16, // deprecated in the original, kept for file compatibility
    pub fit: i16, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 2],
    pub distortion_type: i32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeLensDist {
    fn default() -> Self {
        Self {
            proj: (0) as i16,
            fit: (0) as i16,
            _pad: [0; 2],
            distortion_type: (0) as i32,
        }
    }
}

/// DNA struct `NodeColorBalance`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeColorBalance {
    pub offset: [f32; 3], // deprecated in the original, kept for file compatibility
    pub power: [f32; 3], // deprecated in the original, kept for file compatibility
    pub offset_basis: f32, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 4],
    pub lift: [f32; 3], // deprecated in the original, kept for file compatibility
    pub gamma: [f32; 3], // deprecated in the original, kept for file compatibility
    pub gain: [f32; 3], // deprecated in the original, kept for file compatibility
    pub input_temperature: f32, // deprecated in the original, kept for file compatibility
    pub input_tint: f32, // deprecated in the original, kept for file compatibility
    pub output_temperature: f32, // deprecated in the original, kept for file compatibility
    pub output_tint: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeColorBalance {
    fn default() -> Self {
        Self {
            offset: [0.0; 3],
            power: [0.0; 3],
            offset_basis: 0.0,
            _pad: [0; 4],
            lift: [0.0; 3],
            gamma: [0.0; 3],
            gain: [0.0; 3],
            input_temperature: 0.0,
            input_tint: 0.0,
            output_temperature: 0.0,
            output_tint: 0.0,
        }
    }
}

/// DNA struct `NodeColorspill`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeColorspill {
    pub unspill: i16, // deprecated in the original, kept for file compatibility
    pub limscale: f32, // deprecated in the original, kept for file compatibility
    pub uspillr: f32, // deprecated in the original, kept for file compatibility
    pub uspillg: f32, // deprecated in the original, kept for file compatibility
    pub uspillb: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeColorspill {
    fn default() -> Self {
        Self {
            unspill: (0) as i16,
            limscale: 0.0,
            uspillr: 0.0,
            uspillg: 0.0,
            uspillb: 0.0,
        }
    }
}

/// DNA struct `NodeConvertColorSpace`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeConvertColorSpace {
    pub from_interop_id: [u8; 64],
    pub to_color_space: [u8; 64],
    pub to_interop_id: [u8; 64],
}
impl Default for NodeConvertColorSpace {
    fn default() -> Self {
        Self {
            from_interop_id: dna_char_array::<64>(b""),
            to_color_space: dna_char_array::<64>(b""),
            to_interop_id: dna_char_array::<64>(b""),
        }
    }
}

/// DNA struct `NodeConvertToDisplay`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeConvertToDisplay {
    pub view_settings: ColorManagedViewSettings,
}
impl Default for NodeConvertToDisplay {
    fn default() -> Self {
        Self {
            view_settings: Default::default(),
        }
    }
}

/// DNA struct `NodeDilateErode`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeDilateErode {
}
impl Default for NodeDilateErode {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeMask`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeMask {
    pub size_y: i32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeMask {
    fn default() -> Self {
        Self {
            size_y: (0) as i32,
        }
    }
}

/// DNA struct `NodeSetAlpha`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeSetAlpha {
}
impl Default for NodeSetAlpha {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeTexBase`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexBase {
    pub tex_mapping: TexMapping,
    pub color_mapping: ColorMapping,
}
impl Default for NodeTexBase {
    fn default() -> Self {
        Self {
            tex_mapping: Default::default(),
            color_mapping: Default::default(),
        }
    }
}

/// DNA struct `NodeTexSky`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexSky {
    pub sky_model: i32,
    pub sun_direction: [f32; 3],
    pub turbidity: f32,
    pub ground_albedo: f32,
    pub sun_size: f32,
    pub sun_intensity: f32,
    pub sun_elevation: f32,
    pub sun_rotation: f32,
    pub altitude: f32,
    pub air_density: f32,
    pub aerosol_density: f32,
    pub ozone_density: f32,
    pub sun_disc: i8,
    pub _pad: [u8; 7],
}
impl Default for NodeTexSky {
    fn default() -> Self {
        Self {
            sky_model: (0) as i32,
            sun_direction: [0.0, 0.0, 1.0],
            turbidity: 0.0,
            ground_albedo: 0.0,
            sun_size: 0.0,
            sun_intensity: 0.0,
            sun_elevation: 0.0,
            sun_rotation: 0.0,
            altitude: 0.0,
            air_density: 0.0,
            aerosol_density: 0.0,
            ozone_density: 0.0,
            sun_disc: (0) as i8,
            _pad: [0; 7],
        }
    }
}

/// DNA struct `NodeTexImage`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexImage {
    pub iuser: ImageUser,
    pub color_space: i32, // deprecated in the original, kept for file compatibility
    pub projection: i32,
    pub projection_blend: f32,
    pub interpolation: i32,
    pub extension: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeTexImage {
    fn default() -> Self {
        Self {
            iuser: Default::default(),
            color_space: (0) as i32,
            projection: (0) as i32,
            projection_blend: 0.0,
            interpolation: (0) as i32,
            extension: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeTexChecker`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexChecker {
}
impl Default for NodeTexChecker {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeTexBrick`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexBrick {
    pub offset_freq: i32,
    pub squash_freq: i32,
    pub offset: f32,
    pub squash: f32,
}
impl Default for NodeTexBrick {
    fn default() -> Self {
        Self {
            offset_freq: (0) as i32,
            squash_freq: (0) as i32,
            offset: 0.0,
            squash: 0.0,
        }
    }
}

/// DNA struct `NodeTexEnvironment`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexEnvironment {
    pub iuser: ImageUser,
    pub color_space: i32, // deprecated in the original, kept for file compatibility
    pub projection: i32,
    pub interpolation: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeTexEnvironment {
    fn default() -> Self {
        Self {
            iuser: Default::default(),
            color_space: (0) as i32,
            projection: (0) as i32,
            interpolation: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeTexGabor`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexGabor {
    pub r#type: NodeGaborType,
    pub _pad: [u8; 7],
}
impl Default for NodeTexGabor {
    fn default() -> Self {
        Self {
            r#type: NodeGaborType((NodeGaborType::SHD_GABOR_TYPE_2D.0) as i8),
            _pad: [0; 7],
        }
    }
}

/// DNA struct `NodeTexGradient`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexGradient {
    pub gradient_type: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeTexGradient {
    fn default() -> Self {
        Self {
            gradient_type: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeTexNoise`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexNoise {
    pub dimensions: i32,
    pub r#type: u8,
    pub normalize: u8,
    pub _pad: [u8; 2],
}
impl Default for NodeTexNoise {
    fn default() -> Self {
        Self {
            dimensions: (0) as i32,
            r#type: (0) as u8,
            normalize: (0) as u8,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `NodeTexVoronoi`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexVoronoi {
    pub dimensions: i32,
    pub feature: i32,
    pub distance: i32,
    pub normalize: i32,
    pub coloring: i32, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 4],
}
impl Default for NodeTexVoronoi {
    fn default() -> Self {
        Self {
            dimensions: (0) as i32,
            feature: (0) as i32,
            distance: (0) as i32,
            normalize: (0) as i32,
            coloring: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeTexMusgrave`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexMusgrave {
    pub musgrave_type: i32, // deprecated in the original, kept for file compatibility
    pub dimensions: i32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeTexMusgrave {
    fn default() -> Self {
        Self {
            musgrave_type: (0) as i32,
            dimensions: (0) as i32,
        }
    }
}

/// DNA struct `NodeTexWave`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexWave {
    pub wave_type: i32,
    pub bands_direction: i32,
    pub rings_direction: i32,
    pub wave_profile: i32,
}
impl Default for NodeTexWave {
    fn default() -> Self {
        Self {
            wave_type: (0) as i32,
            bands_direction: (0) as i32,
            rings_direction: (0) as i32,
            wave_profile: (0) as i32,
        }
    }
}

/// DNA struct `NodeTexMagic`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTexMagic {
    pub depth: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeTexMagic {
    fn default() -> Self {
        Self {
            depth: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeShaderAttribute`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderAttribute {
    pub r#type: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeShaderAttribute {
    fn default() -> Self {
        Self {
            r#type: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeShaderVectTransform`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderVectTransform {
    pub convert_from: i32,
    pub convert_to: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeShaderVectTransform {
    fn default() -> Self {
        Self {
            convert_from: (0) as i32,
            convert_to: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeShaderPrincipled`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderPrincipled {
    pub _pad: [u8; 3],
}
impl Default for NodeShaderPrincipled {
    fn default() -> Self {
        Self {
            _pad: [0; 3],
        }
    }
}

/// DNA struct `NodeShaderHairPrincipled`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderHairPrincipled {
    pub parametrization: i16,
    pub _pad: [u8; 4],
}
impl Default for NodeShaderHairPrincipled {
    fn default() -> Self {
        Self {
            parametrization: (0) as i16,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `TexNodeOutput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct TexNodeOutput {
}
impl Default for TexNodeOutput {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeKeyingScreenData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeKeyingScreenData {
    pub smoothness: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeKeyingScreenData {
    fn default() -> Self {
        Self {
            smoothness: 0.0,
        }
    }
}

/// DNA struct `NodeKeyingData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeKeyingData {
    pub despill_factor: f32, // deprecated in the original, kept for file compatibility
    pub despill_balance: f32, // deprecated in the original, kept for file compatibility
    pub edge_kernel_radius: i32, // deprecated in the original, kept for file compatibility
    pub edge_kernel_tolerance: f32, // deprecated in the original, kept for file compatibility
    pub clip_black: f32, // deprecated in the original, kept for file compatibility
    pub clip_white: f32, // deprecated in the original, kept for file compatibility
    pub dilate_distance: i32, // deprecated in the original, kept for file compatibility
    pub feather_distance: i32, // deprecated in the original, kept for file compatibility
    pub feather_falloff: i32, // deprecated in the original, kept for file compatibility
    pub blur_pre: i32, // deprecated in the original, kept for file compatibility
    pub blur_post: i32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeKeyingData {
    fn default() -> Self {
        Self {
            despill_factor: 0.0,
            despill_balance: 0.0,
            edge_kernel_radius: (0) as i32,
            edge_kernel_tolerance: 0.0,
            clip_black: 0.0,
            clip_white: 0.0,
            dilate_distance: (0) as i32,
            feather_distance: (0) as i32,
            feather_falloff: (0) as i32,
            blur_pre: (0) as i32,
            blur_post: (0) as i32,
        }
    }
}

/// DNA struct `NodeTrackPosData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTrackPosData {
    pub track_name: [u8; 64],
}
impl Default for NodeTrackPosData {
    fn default() -> Self {
        Self {
            track_name: dna_char_array::<64>(b""),
        }
    }
}

/// DNA struct `NodeTransformData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTransformData {
    pub extension_x: i8, // deprecated in the original, kept for file compatibility
    pub extension_y: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeTransformData {
    fn default() -> Self {
        Self {
            extension_x: (0) as i8,
            extension_y: (0) as i8,
        }
    }
}

/// DNA struct `NodeTranslateData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeTranslateData {
    pub relative: i8, // deprecated in the original, kept for file compatibility
    pub extension_x: i16, // deprecated in the original, kept for file compatibility
    pub extension_y: i16, // deprecated in the original, kept for file compatibility
    pub interpolation: i16, // deprecated in the original, kept for file compatibility
}
impl Default for NodeTranslateData {
    fn default() -> Self {
        Self {
            relative: (0) as i8,
            extension_x: (0) as i16,
            extension_y: (0) as i16,
            interpolation: (0) as i16,
        }
    }
}

/// DNA struct `NodeRotateData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeRotateData {
    pub extension_x: i8, // deprecated in the original, kept for file compatibility
    pub extension_y: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeRotateData {
    fn default() -> Self {
        Self {
            extension_x: (0) as i8,
            extension_y: (0) as i8,
        }
    }
}

/// DNA struct `NodeScaleData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeScaleData {
    pub extension_x: i8, // deprecated in the original, kept for file compatibility
    pub extension_y: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeScaleData {
    fn default() -> Self {
        Self {
            extension_x: (0) as i8,
            extension_y: (0) as i8,
        }
    }
}

/// DNA struct `NodeCornerPinData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCornerPinData {
    pub extension_x: i8, // deprecated in the original, kept for file compatibility
    pub extension_y: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeCornerPinData {
    fn default() -> Self {
        Self {
            extension_x: (0) as i8,
            extension_y: (0) as i8,
        }
    }
}

/// DNA struct `NodeDisplaceData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeDisplaceData {
    pub extension_x: i8, // deprecated in the original, kept for file compatibility
    pub extension_y: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeDisplaceData {
    fn default() -> Self {
        Self {
            extension_x: (0) as i8,
            extension_y: (0) as i8,
        }
    }
}

/// DNA struct `NodeMapUVData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeMapUVData {
    pub extension_x: i8, // deprecated in the original, kept for file compatibility
    pub extension_y: i8, // deprecated in the original, kept for file compatibility
}
impl Default for NodeMapUVData {
    fn default() -> Self {
        Self {
            extension_x: (0) as i8,
            extension_y: (0) as i8,
        }
    }
}

/// DNA struct `NodePlaneTrackDeformData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodePlaneTrackDeformData {
    pub plane_track_name: [u8; 64],
    pub flag: i8, // deprecated in the original, kept for file compatibility
    pub motion_blur_samples: i8, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 2],
    pub motion_blur_shutter: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodePlaneTrackDeformData {
    fn default() -> Self {
        Self {
            plane_track_name: dna_char_array::<64>(b""),
            flag: (0) as i8,
            motion_blur_samples: (0) as i8,
            _pad: [0; 2],
            motion_blur_shutter: 0.0,
        }
    }
}

/// DNA struct `NodeShaderScript`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderScript {
    pub flag: i32,
    pub filepath: [u8; 1024],
    pub bytecode_hash: [u8; 64],
    pub bytecode: Option<Box<[u8]>>,
}
impl Default for NodeShaderScript {
    fn default() -> Self {
        Self {
            flag: (0) as i32,
            filepath: dna_char_array::<1024>(b""),
            bytecode_hash: dna_char_array::<64>(b""),
            bytecode: None,
        }
    }
}

/// DNA struct `NodeShaderTangent`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderTangent {
    pub axis: i32,
    pub uv_map: [u8; 64],
}
impl Default for NodeShaderTangent {
    fn default() -> Self {
        Self {
            axis: (0) as i32,
            uv_map: dna_char_array::<64>(b""),
        }
    }
}

/// DNA struct `NodeShaderNormalMap`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderNormalMap {
    pub uv_map: [u8; 64],
    pub convention: i8,
    pub base: i8,
    pub _pad: [u8; 6],
}
impl Default for NodeShaderNormalMap {
    fn default() -> Self {
        Self {
            uv_map: dna_char_array::<64>(b""),
            convention: (eNodeNormalMap_Convention::SHD_NORMAL_MAP_CONVENTION_OPENGL.0) as i8,
            base: (eNodeNormalMap_Base::SHD_NORMAL_MAP_BASE_DISPLACED.0) as i8,
            _pad: [0; 6],
        }
    }
}

/// DNA struct `NodeRadialTiling`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeRadialTiling {
    pub _pad: [u8; 7],
}
impl Default for NodeRadialTiling {
    fn default() -> Self {
        Self {
            _pad: [0; 7],
        }
    }
}

/// DNA struct `NodeShaderUVMap`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderUVMap {
}
impl Default for NodeShaderUVMap {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeShaderVertexColor`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderVertexColor {
}
impl Default for NodeShaderVertexColor {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeShaderTexIES`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderTexIES {
    pub filepath: [u8; 1024],
}
impl Default for NodeShaderTexIES {
    fn default() -> Self {
        Self {
            filepath: dna_char_array::<1024>(b""),
        }
    }
}

/// DNA struct `NodeShaderOutputAOV`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderOutputAOV {
}
impl Default for NodeShaderOutputAOV {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeSunBeams`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeSunBeams {
    pub ray_length: f32, // deprecated in the original, kept for file compatibility
}
impl Default for NodeSunBeams {
    fn default() -> Self {
        Self {
            ray_length: 0.0,
        }
    }
}

/// DNA struct `CryptomatteEntry`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CryptomatteEntry {
    pub encoded_hash: f32,
    pub name: [u8; 64],
    pub _pad: [u8; 4],
}
impl Default for CryptomatteEntry {
    fn default() -> Self {
        Self {
            encoded_hash: 0.0,
            name: dna_char_array::<64>(b""),
            _pad: [0; 4],
        }
    }
}

/// DNA struct `CryptomatteLayer`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CryptomatteLayer {
    pub name: [u8; 64],
}
impl Default for CryptomatteLayer {
    fn default() -> Self {
        Self {
            name: dna_char_array::<64>(b""),
        }
    }
}

/// DNA struct `NodeCryptomatte_Runtime`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCryptomatte_Runtime {
    pub add: [f32; 3],
    pub remove: [f32; 3],
}
impl Default for NodeCryptomatte_Runtime {
    fn default() -> Self {
        Self {
            add: [1.0, 1.0, 1.0],
            remove: [1.0, 1.0, 1.0],
        }
    }
}

/// DNA struct `NodeCryptomatte`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCryptomatte {
    pub entries: ListBaseT<CryptomatteEntry>,
    pub layer_name: [u8; 64],
    pub matte_id: Option<Box<[u8]>>,
    pub inputs_num: i32,
    pub _pad: [u8; 4],
    pub runtime: NodeCryptomatte_Runtime,
}
impl Default for NodeCryptomatte {
    fn default() -> Self {
        Self {
            entries: Default::default(),
            layer_name: dna_char_array::<64>(b""),
            matte_id: None,
            inputs_num: (0) as i32,
            _pad: [0; 4],
            runtime: Default::default(),
        }
    }
}

/// DNA struct `NodeDenoise`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeDenoise {
    pub prefilter: i8, // deprecated in the original, kept for file compatibility
    pub quality: i8, // deprecated in the original, kept for file compatibility
    pub _pad: [u8; 1],
}
impl Default for NodeDenoise {
    fn default() -> Self {
        Self {
            prefilter: (0) as i8,
            quality: (0) as i8,
            _pad: [0; 1],
        }
    }
}

/// DNA struct `NodeMapRange`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeMapRange {
    pub interpolation_type: u8,
    pub clamp: u8,
    pub _pad: [u8; 5],
}
impl Default for NodeMapRange {
    fn default() -> Self {
        Self {
            interpolation_type: (0) as u8,
            clamp: (0) as u8,
            _pad: [0; 5],
        }
    }
}

/// DNA struct `NodeRandomValue`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeRandomValue {
}
impl Default for NodeRandomValue {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeAccumulateField`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeAccumulateField {
    pub domain: u8,
}
impl Default for NodeAccumulateField {
    fn default() -> Self {
        Self {
            domain: (0) as u8,
        }
    }
}

/// DNA struct `NodeInputBool`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputBool {
}
impl Default for NodeInputBool {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeInputInt`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputInt {
}
impl Default for NodeInputInt {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeInputMenu`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputMenu {
}
impl Default for NodeInputMenu {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeInputRotation`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputRotation {
}
impl Default for NodeInputRotation {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeInputVector`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputVector {
    pub dimensions: i32,
}
impl Default for NodeInputVector {
    fn default() -> Self {
        Self {
            dimensions: (3) as i32,
        }
    }
}

/// DNA struct `NodeInputIntVector`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputIntVector {
    pub dimensions: i32,
}
impl Default for NodeInputIntVector {
    fn default() -> Self {
        Self {
            dimensions: (3) as i32,
        }
    }
}

/// DNA struct `NodeInputColor`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputColor {
}
impl Default for NodeInputColor {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeInputString`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeInputString {
    pub textbox_state: TextboxState,
}
impl Default for NodeInputString {
    fn default() -> Self {
        Self {
            textbox_state: Default::default(),
        }
    }
}

/// DNA struct `NodeGeometryExtrudeMesh`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryExtrudeMesh {
}
impl Default for NodeGeometryExtrudeMesh {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryObjectInfo`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryObjectInfo {
}
impl Default for NodeGeometryObjectInfo {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryPointsToVolume`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryPointsToVolume {
}
impl Default for NodeGeometryPointsToVolume {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCollectionInfo`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCollectionInfo {
}
impl Default for NodeGeometryCollectionInfo {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryProximity`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryProximity {
}
impl Default for NodeGeometryProximity {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryVolumeToMesh`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryVolumeToMesh {
}
impl Default for NodeGeometryVolumeToMesh {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryMeshToVolume`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMeshToVolume {
}
impl Default for NodeGeometryMeshToVolume {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometrySubdivisionSurface`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometrySubdivisionSurface {
    pub boundary_smooth: u8,
}
impl Default for NodeGeometrySubdivisionSurface {
    fn default() -> Self {
        Self {
            boundary_smooth: (0) as u8,
        }
    }
}

/// DNA struct `NodeGeometryMeshCircle`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMeshCircle {
}
impl Default for NodeGeometryMeshCircle {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryMeshCylinder`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMeshCylinder {
}
impl Default for NodeGeometryMeshCylinder {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryMeshCone`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMeshCone {
}
impl Default for NodeGeometryMeshCone {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryMergeByDistance`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMergeByDistance {
}
impl Default for NodeGeometryMergeByDistance {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryMeshLine`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMeshLine {
    pub count_mode: GeometryNodeMeshLineCountMode,
}
impl Default for NodeGeometryMeshLine {
    fn default() -> Self {
        Self {
            count_mode: GeometryNodeMeshLineCountMode((GeometryNodeMeshLineCountMode::GEO_NODE_MESH_LINE_COUNT_TOTAL.0) as u8),
        }
    }
}

/// DNA struct `NodeSwitch`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeSwitch {
}
impl Default for NodeSwitch {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeEnumItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEnumItem {
    pub name: Option<Box<[u8]>>,
    pub description: Option<Box<[u8]>>,
    pub identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeEnumItem {
    fn default() -> Self {
        Self {
            name: None,
            description: None,
            identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeEnumDefinition`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEnumDefinition {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: u32,
    pub _pad: [u8; 4],
}
impl Default for NodeEnumDefinition {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as u32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeMenuSwitch`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeMenuSwitch {
    pub data_type: eNodeSocketDatatype,
    pub _pad: [u8; 6],
}
impl Default for NodeMenuSwitch {
    fn default() -> Self {
        Self {
            data_type: eNodeSocketDatatype(0),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `NodeGeometryCurveSplineType`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveSplineType {
}
impl Default for NodeGeometryCurveSplineType {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometrySetCurveHandlePositions`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometrySetCurveHandlePositions {
}
impl Default for NodeGeometrySetCurveHandlePositions {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurveSetHandles`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveSetHandles {
    pub mode: GeometryNodeCurveHandleMode,
}
impl Default for NodeGeometryCurveSetHandles {
    fn default() -> Self {
        Self {
            mode: GeometryNodeCurveHandleMode(0),
        }
    }
}

/// DNA struct `NodeGeometryCurveSelectHandles`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveSelectHandles {
    pub mode: GeometryNodeCurveHandleMode,
}
impl Default for NodeGeometryCurveSelectHandles {
    fn default() -> Self {
        Self {
            mode: GeometryNodeCurveHandleMode(0),
        }
    }
}

/// DNA struct `NodeGeometryCurvePrimitiveArc`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurvePrimitiveArc {
}
impl Default for NodeGeometryCurvePrimitiveArc {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurvePrimitiveLine`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurvePrimitiveLine {
}
impl Default for NodeGeometryCurvePrimitiveLine {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurvePrimitiveBezierSegment`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurvePrimitiveBezierSegment {
}
impl Default for NodeGeometryCurvePrimitiveBezierSegment {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurvePrimitiveCircle`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurvePrimitiveCircle {
}
impl Default for NodeGeometryCurvePrimitiveCircle {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurvePrimitiveQuad`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurvePrimitiveQuad {
}
impl Default for NodeGeometryCurvePrimitiveQuad {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurveResample`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveResample {
    pub keep_last_segment: u8,
}
impl Default for NodeGeometryCurveResample {
    fn default() -> Self {
        Self {
            keep_last_segment: (0) as u8,
        }
    }
}

/// DNA struct `NodeGeometryCurveFillet`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveFillet {
}
impl Default for NodeGeometryCurveFillet {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurveTrim`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveTrim {
}
impl Default for NodeGeometryCurveTrim {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurveToPoints`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveToPoints {
}
impl Default for NodeGeometryCurveToPoints {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryCurveSample`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveSample {
    pub use_all_curves: i8,
    pub data_type: i8,
    pub _pad: [u8; 1],
}
impl Default for NodeGeometryCurveSample {
    fn default() -> Self {
        Self {
            use_all_curves: (0) as i8,
            data_type: (0) as i8,
            _pad: [0; 1],
        }
    }
}

/// DNA struct `NodeGeometryTransferAttribute`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryTransferAttribute {
    pub domain: i8,
    pub mode: GeometryNodeAttributeTransferMode,
    pub _pad: [u8; 1],
}
impl Default for NodeGeometryTransferAttribute {
    fn default() -> Self {
        Self {
            domain: (0) as i8,
            mode: GeometryNodeAttributeTransferMode((GeometryNodeAttributeTransferMode::GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST_FACE_INTERPOLATED.0) as u8),
            _pad: [0; 1],
        }
    }
}

/// DNA struct `NodeGeometrySampleIndex`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometrySampleIndex {
    pub domain: i8,
    pub clamp: i8,
    pub _pad: [u8; 1],
}
impl Default for NodeGeometrySampleIndex {
    fn default() -> Self {
        Self {
            domain: (0) as i8,
            clamp: (0) as i8,
            _pad: [0; 1],
        }
    }
}

/// DNA struct `NodeRaycastSampleAttributeItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeRaycastSampleAttributeItem {
    pub data_type: i8,
    pub _pad: [u8; 3],
    pub identifier: i32,
    pub name: Option<Box<[u8]>>,
}
impl Default for NodeRaycastSampleAttributeItem {
    fn default() -> Self {
        Self {
            data_type: (0) as i8,
            _pad: [0; 3],
            identifier: 0,
            name: None,
        }
    }
}

/// DNA struct `NodeGeometryRaycast`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryRaycast {
    pub data_type: i8,
}
impl Default for NodeGeometryRaycast {
    fn default() -> Self {
        Self {
            data_type: (0) as i8,
        }
    }
}

/// DNA struct `NodeShaderRaycast`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderRaycast {
    pub next_identifier: i32,
    pub sample_attribute_items: Option<Box<NodeRaycastSampleAttributeItem>>,
    pub sample_attribute_items_num: i32,
    pub active_index: i32,
}
impl Default for NodeShaderRaycast {
    fn default() -> Self {
        Self {
            next_identifier: (0) as i32,
            sample_attribute_items: None,
            sample_attribute_items_num: (0) as i32,
            active_index: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometryCurveFill`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryCurveFill {
    pub fill_rule: GeometryNodeCurveFillRule,
}
impl Default for NodeGeometryCurveFill {
    fn default() -> Self {
        Self {
            fill_rule: GeometryNodeCurveFillRule((GeometryNodeCurveFillRule::GEO_NODE_CURVE_FILL_RULE_EVEN_ODD.0) as u8),
        }
    }
}

/// DNA struct `NodeGeometryMeshToPoints`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMeshToPoints {
}
impl Default for NodeGeometryMeshToPoints {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryAttributeCaptureItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryAttributeCaptureItem {
    pub data_type: i8,
    pub _pad: [u8; 3],
    pub identifier: i32,
    pub name: Option<Box<[u8]>>,
}
impl Default for NodeGeometryAttributeCaptureItem {
    fn default() -> Self {
        Self {
            data_type: (0) as i8,
            _pad: [0; 3],
            identifier: (0) as i32,
            name: None,
        }
    }
}

/// DNA struct `NodeGeometryAttributeCapture`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryAttributeCapture {
    pub domain: i8,
    pub _pad: [u8; 2],
    pub next_identifier: i32,
    pub capture_items: Option<Box<NodeGeometryAttributeCaptureItem>>,
    pub capture_items_num: i32,
    pub active_index: i32,
}
impl Default for NodeGeometryAttributeCapture {
    fn default() -> Self {
        Self {
            domain: (0) as i8,
            _pad: [0; 2],
            next_identifier: (0) as i32,
            capture_items: None,
            capture_items_num: (0) as i32,
            active_index: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometryStoreNamedAttribute`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryStoreNamedAttribute {
    pub domain: i8,
}
impl Default for NodeGeometryStoreNamedAttribute {
    fn default() -> Self {
        Self {
            domain: (0) as i8,
        }
    }
}

/// DNA struct `NodeGeometryInputNamedAttribute`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryInputNamedAttribute {
}
impl Default for NodeGeometryInputNamedAttribute {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryStringToCurves`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryStringToCurves {
    pub align_x: GeometryNodeStringToCurvesAlignXMode,
    pub align_y: GeometryNodeStringToCurvesAlignYMode,
    pub pivot_mode: GeometryNodeStringToCurvesPivotMode,
}
impl Default for NodeGeometryStringToCurves {
    fn default() -> Self {
        Self {
            align_x: GeometryNodeStringToCurvesAlignXMode((GeometryNodeStringToCurvesAlignXMode::GEO_NODE_STRING_TO_CURVES_ALIGN_X_LEFT.0) as u8),
            align_y: GeometryNodeStringToCurvesAlignYMode((GeometryNodeStringToCurvesAlignYMode::GEO_NODE_STRING_TO_CURVES_ALIGN_Y_TOP_BASELINE.0) as u8),
            pivot_mode: GeometryNodeStringToCurvesPivotMode((GeometryNodeStringToCurvesPivotMode::GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_MIDPOINT.0) as u8),
        }
    }
}

/// DNA struct `NodeGeometryDeleteGeometry`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryDeleteGeometry {
    pub mode: GeometryNodeDeleteGeometryMode,
}
impl Default for NodeGeometryDeleteGeometry {
    fn default() -> Self {
        Self {
            mode: GeometryNodeDeleteGeometryMode((GeometryNodeDeleteGeometryMode::GEO_NODE_DELETE_GEOMETRY_MODE_ALL.0) as i8),
        }
    }
}

/// DNA struct `NodeGeometryDuplicateElements`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryDuplicateElements {
}
impl Default for NodeGeometryDuplicateElements {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryMergeLayers`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryMergeLayers {
}
impl Default for NodeGeometryMergeLayers {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometrySeparateGeometry`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometrySeparateGeometry {
}
impl Default for NodeGeometrySeparateGeometry {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryImageTexture`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryImageTexture {
    pub extension: i8,
}
impl Default for NodeGeometryImageTexture {
    fn default() -> Self {
        Self {
            extension: (0) as i8,
        }
    }
}

/// DNA struct `NodeGeometryViewerItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryViewerItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub flag: u8,
    pub _pad: [u8; 1],
    pub identifier: i32,
}
impl Default for NodeGeometryViewerItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            flag: (0) as u8,
            _pad: [0; 1],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometryViewer`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryViewer {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub data_type_legacy: i8,
    pub domain: i8,
    pub _pad: [u8; 2],
}
impl Default for NodeGeometryViewer {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            data_type_legacy: (0) as i8,
            domain: (0) as i8,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `NodeGeometryUVUnwrap`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryUVUnwrap {
}
impl Default for NodeGeometryUVUnwrap {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeSimulationItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeSimulationItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub attribute_domain: i16,
    pub identifier: i32,
}
impl Default for NodeSimulationItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            attribute_domain: (0) as i16,
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometrySimulationInput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometrySimulationInput {
}
impl Default for NodeGeometrySimulationInput {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometrySimulationOutput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometrySimulationOutput {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: i32,
}
impl Default for NodeGeometrySimulationOutput {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: 0,
        }
    }
}

/// DNA struct `NodeRepeatItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeRepeatItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub _pad: [u8; 2],
    pub identifier: i32,
}
impl Default for NodeRepeatItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            _pad: [0; 2],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometryRepeatInput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryRepeatInput {
}
impl Default for NodeGeometryRepeatInput {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryRepeatOutput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryRepeatOutput {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub inspection_index: i32,
}
impl Default for NodeGeometryRepeatOutput {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            inspection_index: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometryForeachGeometryElementInput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryForeachGeometryElementInput {
}
impl Default for NodeGeometryForeachGeometryElementInput {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeForeachGeometryElementInputItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeForeachGeometryElementInputItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub _pad: [u8; 2],
    pub identifier: i32,
}
impl Default for NodeForeachGeometryElementInputItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            _pad: [0; 2],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeForeachGeometryElementMainItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeForeachGeometryElementMainItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub _pad: [u8; 2],
    pub identifier: i32,
}
impl Default for NodeForeachGeometryElementMainItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            _pad: [0; 2],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeForeachGeometryElementGenerationItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeForeachGeometryElementGenerationItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub domain: u8,
    pub _pad: [u8; 1],
    pub identifier: i32,
}
impl Default for NodeForeachGeometryElementGenerationItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            domain: (0) as u8,
            _pad: [0; 1],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeForeachGeometryElementInputItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeForeachGeometryElementInputItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeForeachGeometryElementInputItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeForeachGeometryElementMainItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeForeachGeometryElementMainItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeForeachGeometryElementMainItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeForeachGeometryElementGenerationItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeForeachGeometryElementGenerationItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeForeachGeometryElementGenerationItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeGeometryForeachGeometryElementOutput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryForeachGeometryElementOutput {
    pub main_items: NodeForeachGeometryElementMainItems,
    pub generation_items: NodeForeachGeometryElementGenerationItems,
    pub inspection_index: i32,
    pub domain: u8,
    pub _pad: [u8; 3],
}
impl Default for NodeGeometryForeachGeometryElementOutput {
    fn default() -> Self {
        Self {
            main_items: Default::default(),
            generation_items: Default::default(),
            inspection_index: (0) as i32,
            domain: (0) as u8,
            _pad: [0; 3],
        }
    }
}

/// DNA struct `NodeClosureInput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeClosureInput {
}
impl Default for NodeClosureInput {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeClosureInputItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeClosureInputItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
    pub identifier: i32,
}
impl Default for NodeClosureInputItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeClosureOutputItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeClosureOutputItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
    pub identifier: i32,
}
impl Default for NodeClosureOutputItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeClosureInputItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeClosureInputItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeClosureInputItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeClosureOutputItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeClosureOutputItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeClosureOutputItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeClosureOutput`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeClosureOutput {
    pub output_items: NodeClosureOutputItems,
    pub flag: NodeClosureFlag,
    pub _pad: [u8; 7],
}
impl Default for NodeClosureOutput {
    fn default() -> Self {
        Self {
            output_items: Default::default(),
            flag: NodeClosureFlag(0),
            _pad: [0; 7],
        }
    }
}

/// DNA struct `NodeEvaluateClosureInputItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEvaluateClosureInputItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
    pub identifier: i32,
}
impl Default for NodeEvaluateClosureInputItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeEvaluateClosureOutputItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEvaluateClosureOutputItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
    pub identifier: i32,
}
impl Default for NodeEvaluateClosureOutputItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeEvaluateClosureInputItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEvaluateClosureInputItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeEvaluateClosureInputItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeEvaluateClosureOutputItems`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEvaluateClosureOutputItems {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeEvaluateClosureOutputItems {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            active_index: (0) as i32,
            next_identifier: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeEvaluateClosure`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeEvaluateClosure {
    pub output_items: NodeEvaluateClosureOutputItems,
    pub flag: NodeEvaluateClosureFlag,
    pub closure_socket_type: ClosureSocketValueType,
    pub _pad: [u8; 6],
}
impl Default for NodeEvaluateClosure {
    fn default() -> Self {
        Self {
            output_items: Default::default(),
            flag: NodeEvaluateClosureFlag(0),
            closure_socket_type: ClosureSocketValueType((ClosureSocketValueType::None.0) as u8),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `IndexSwitchItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct IndexSwitchItem {
    pub identifier: i32,
}
impl Default for IndexSwitchItem {
    fn default() -> Self {
        Self {
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeIndexSwitch`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeIndexSwitch {
    pub items_num: i32,
    pub next_identifier: i32,
    pub data_type: eNodeSocketDatatype,
    pub _pad: [u8; 6],
}
impl Default for NodeIndexSwitch {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            next_identifier: (0) as i32,
            data_type: eNodeSocketDatatype(0),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `CombineListItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CombineListItem {
    pub identifier: i32,
}
impl Default for CombineListItem {
    fn default() -> Self {
        Self {
            identifier: (0) as i32,
        }
    }
}

/// DNA struct `NodeCombineList`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCombineList {
    pub items_num: i32,
    pub next_identifier: i32,
    pub data_type: eNodeSocketDatatype,
    pub _pad: [u8; 6],
}
impl Default for NodeCombineList {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            next_identifier: (0) as i32,
            data_type: eNodeSocketDatatype(0),
            _pad: [0; 6],
        }
    }
}

/// DNA struct `GeometryNodeFieldToGridItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeFieldToGridItem {
    pub data_type: eNodeSocketDatatype,
    pub _pad: [u8; 2],
    pub identifier: i32,
    pub name: Option<Box<[u8]>>,
}
impl Default for GeometryNodeFieldToGridItem {
    fn default() -> Self {
        Self {
            data_type: eNodeSocketDatatype(0),
            _pad: [0; 2],
            identifier: (0) as i32,
            name: None,
        }
    }
}

/// DNA struct `GeometryNodeFieldToGrid`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeFieldToGrid {
    pub _pad: [u8; 2],
    pub next_identifier: i32,
    pub items: Option<Box<GeometryNodeFieldToGridItem>>,
    pub items_num: i32,
    pub active_index: i32,
}
impl Default for GeometryNodeFieldToGrid {
    fn default() -> Self {
        Self {
            _pad: [0; 2],
            next_identifier: (0) as i32,
            items: None,
            items_num: (0) as i32,
            active_index: (0) as i32,
        }
    }
}

/// DNA struct `GeometryNodeFieldToListItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeFieldToListItem {
    pub socket_type: eNodeSocketDatatype,
    pub _pad: [u8; 2],
    pub identifier: i32,
    pub name: Option<Box<[u8]>>,
}
impl Default for GeometryNodeFieldToListItem {
    fn default() -> Self {
        Self {
            socket_type: eNodeSocketDatatype((eNodeSocketDatatype::SOCK_FLOAT.0) as i16),
            _pad: [0; 2],
            identifier: (0) as i32,
            name: None,
        }
    }
}

/// DNA struct `GeometryNodeFieldToList`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeFieldToList {
    pub _pad: [u8; 4],
    pub next_identifier: i32,
    pub items: Option<Box<GeometryNodeFieldToListItem>>,
    pub items_num: i32,
    pub active_index: i32,
}
impl Default for GeometryNodeFieldToList {
    fn default() -> Self {
        Self {
            _pad: [0; 4],
            next_identifier: (0) as i32,
            items: None,
            items_num: (0) as i32,
            active_index: (0) as i32,
        }
    }
}

/// DNA struct `GeometryNodeClosureToListItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeClosureToListItem {
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
    pub identifier: i32,
    pub name: Option<Box<[u8]>>,
}
impl Default for GeometryNodeClosureToListItem {
    fn default() -> Self {
        Self {
            socket_type: eNodeSocketDatatype((eNodeSocketDatatype::SOCK_FLOAT.0) as i16),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
            identifier: (0) as i32,
            name: None,
        }
    }
}

/// DNA struct `GeometryNodeClosureToList`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GeometryNodeClosureToList {
    pub _pad: [u8; 4],
    pub next_identifier: i32,
    pub items: Option<Box<GeometryNodeClosureToListItem>>,
    pub items_num: i32,
    pub active_index: i32,
}
impl Default for GeometryNodeClosureToList {
    fn default() -> Self {
        Self {
            _pad: [0; 4],
            next_identifier: (0) as i32,
            items: None,
            items_num: (0) as i32,
            active_index: (0) as i32,
        }
    }
}

/// DNA struct `NodeGeometryDistributePointsInVolume`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryDistributePointsInVolume {
}
impl Default for NodeGeometryDistributePointsInVolume {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryRasterizePointsItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryRasterizePointsItem {
    pub name: Option<Box<[u8]>>,
    pub r#type: i16,
    pub _pad1: [u8; 2],
    pub identifier: i32,
}
impl Default for NodeGeometryRasterizePointsItem {
    fn default() -> Self {
        Self {
            name: None,
            r#type: 0,
            _pad1: [0; 2],
            identifier: 0,
        }
    }
}

/// DNA enum `NodeGeometryRasterizePointsItemType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodeGeometryRasterizePointsItemType(pub i32);
impl NodeGeometryRasterizePointsItemType {
    pub const GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_SCALAR: Self = Self((0) as i32);
    pub const GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_VECTOR: Self = Self((1) as i32);
}
impl core::ops::BitOr for NodeGeometryRasterizePointsItemType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodeGeometryRasterizePointsItemType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodeGeometryRasterizePointsItemType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodeGeometryRasterizePointsItemType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodeGeometryRasterizePointsItemType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodeGeometryRasterizePointsItemType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `NodeGeometryRasterizePoints`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryRasterizePoints {
    pub items_num: i32,
    pub active_index: i32,
    pub next_identifier: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeGeometryRasterizePoints {
    fn default() -> Self {
        Self {
            items_num: 0,
            active_index: 0,
            next_identifier: 0,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeFunctionCompare`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeFunctionCompare {
    pub mode: NodeCompareMode,
    pub data_type: eNodeSocketDatatype,
}
impl Default for NodeFunctionCompare {
    fn default() -> Self {
        Self {
            mode: NodeCompareMode((NodeCompareMode::NODE_COMPARE_MODE_ELEMENT.0) as i8),
            data_type: eNodeSocketDatatype(0),
        }
    }
}

/// DNA struct `NodeCombSepColor`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCombSepColor {
}
impl Default for NodeCombSepColor {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeShaderMix`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeShaderMix {
    pub factor_mode: NodeShaderMixMode,
    pub clamp_factor: i8,
    pub clamp_result: i8,
    pub blend_type: i8,
    pub _pad: [u8; 2],
}
impl Default for NodeShaderMix {
    fn default() -> Self {
        Self {
            factor_mode: NodeShaderMixMode((NodeShaderMixMode::NODE_MIX_MODE_UNIFORM.0) as i8),
            clamp_factor: (0) as i8,
            clamp_result: (0) as i8,
            blend_type: (0) as i8,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `NodeGeometryLinearGizmo`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryLinearGizmo {
    pub draw_style: GeometryNodeLinearGizmoDrawStyle,
}
impl Default for NodeGeometryLinearGizmo {
    fn default() -> Self {
        Self {
            draw_style: GeometryNodeLinearGizmoDrawStyle((GeometryNodeLinearGizmoDrawStyle::GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_ARROW.0) as i32),
        }
    }
}

/// DNA struct `NodeGeometryDialGizmo`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryDialGizmo {
}
impl Default for NodeGeometryDialGizmo {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryTransformGizmo`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryTransformGizmo {
}
impl Default for NodeGeometryTransformGizmo {
    fn default() -> Self {
        Self {
        }
    }
}

/// DNA struct `NodeGeometryBakeItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryBakeItem {
    pub name: Option<Box<[u8]>>,
    pub socket_type: eNodeSocketDatatype,
    pub attribute_domain: i16,
    pub identifier: i32,
    pub flag: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeGeometryBakeItem {
    fn default() -> Self {
        Self {
            name: None,
            socket_type: eNodeSocketDatatype(0),
            attribute_domain: (0) as i16,
            identifier: (0) as i32,
            flag: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeGeometryBake`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryBake {
    pub items_num: i32,
    pub next_identifier: i32,
    pub active_index: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeGeometryBake {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            next_identifier: (0) as i32,
            active_index: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeCombineBundleItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCombineBundleItem {
    pub name: Option<Box<[u8]>>,
    pub identifier: i32,
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
}
impl Default for NodeCombineBundleItem {
    fn default() -> Self {
        Self {
            name: None,
            identifier: (0) as i32,
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
        }
    }
}

/// DNA struct `NodeCombineBundle`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeCombineBundle {
    pub items_num: i32,
    pub next_identifier: i32,
    pub active_index: i32,
    pub flag: NodeCombineBundleFlag,
    pub _pad: [u8; 3],
}
impl Default for NodeCombineBundle {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            next_identifier: (0) as i32,
            active_index: (0) as i32,
            flag: NodeCombineBundleFlag(0),
            _pad: [0; 3],
        }
    }
}

/// DNA struct `NodeSeparateBundleItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeSeparateBundleItem {
    pub name: Option<Box<[u8]>>,
    pub identifier: i32,
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: [u8; 1],
}
impl Default for NodeSeparateBundleItem {
    fn default() -> Self {
        Self {
            name: None,
            identifier: (0) as i32,
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: [0; 1],
        }
    }
}

/// DNA struct `NodeSeparateBundle`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeSeparateBundle {
    pub items_num: i32,
    pub next_identifier: i32,
    pub active_index: i32,
    pub flag: NodeSeparateBundleFlag,
    pub _pad: [u8; 3],
}
impl Default for NodeSeparateBundle {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            next_identifier: (0) as i32,
            active_index: (0) as i32,
            flag: NodeSeparateBundleFlag(0),
            _pad: [0; 3],
        }
    }
}

/// DNA struct `NodeFunctionFormatStringItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeFunctionFormatStringItem {
    pub name: Option<Box<[u8]>>,
    pub identifier: i32,
    pub socket_type: eNodeSocketDatatype,
    pub _pad: [u8; 2],
}
impl Default for NodeFunctionFormatStringItem {
    fn default() -> Self {
        Self {
            name: None,
            identifier: (0) as i32,
            socket_type: eNodeSocketDatatype(0),
            _pad: [0; 2],
        }
    }
}

/// DNA struct `NodeFunctionFormatString`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeFunctionFormatString {
    pub items_num: i32,
    pub next_identifier: i32,
    pub active_index: i32,
    pub _pad: [u8; 4],
}
impl Default for NodeFunctionFormatString {
    fn default() -> Self {
        Self {
            items_num: (0) as i32,
            next_identifier: (0) as i32,
            active_index: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodeGeometryListGetItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGeometryListGetItem {
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: i8,
}
impl Default for NodeGeometryListGetItem {
    fn default() -> Self {
        Self {
            socket_type: eNodeSocketDatatype((eNodeSocketDatatype::SOCK_FLOAT.0) as i16),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: 0,
        }
    }
}

/// DNA struct `NodeGetBundleItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeGetBundleItem {
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: i8,
}
impl Default for NodeGetBundleItem {
    fn default() -> Self {
        Self {
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: 0,
        }
    }
}

/// DNA struct `NodeStoreBundleItem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeStoreBundleItem {
    pub socket_type: eNodeSocketDatatype,
    pub structure_type: NodeSocketInterfaceStructureType,
    pub _pad: i8,
}
impl Default for NodeStoreBundleItem {
    fn default() -> Self {
        Self {
            socket_type: eNodeSocketDatatype(0),
            structure_type: NodeSocketInterfaceStructureType((NodeSocketInterfaceStructureType::Auto.0) as i8),
            _pad: 0,
        }
    }
}

/// DNA struct `NodeComment`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodeComment {
    pub text: Option<Box<[u8]>>,
    pub textbox_state_node: TextboxState,
    pub textbox_state_panel: TextboxState,
}
impl Default for NodeComment {
    fn default() -> Self {
        Self {
            text: None,
            textbox_state_node: Default::default(),
            textbox_state_panel: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = bNodeStack::default();
        let _ = bNodeSocket::default();
        let _ = bNodePanelState::default();
        let _ = bNode::default();
        let _ = bNodeInstanceKey::default();
        let _ = bNodeLink::default();
        let _ = bNestedNodePath::default();
        let _ = bNestedNodeRef::default();
        let _ = bNodeTree::default();
        let _ = bNodeSocketValueInt::default();
        let _ = bNodeSocketValueFloat::default();
        let _ = bNodeSocketValueBoolean::default();
        let _ = bNodeSocketValueVector::default();
        let _ = bNodeSocketValueIntVector::default();
        let _ = bNodeSocketValueRotation::default();
        let _ = bNodeSocketValueRGBA::default();
        let _ = bNodeSocketValueString::default();
        let _ = bNodeSocketValueObject::default();
        let _ = bNodeSocketValueImage::default();
        let _ = bNodeSocketValueCollection::default();
        let _ = bNodeSocketValueTexture::default();
        let _ = bNodeSocketValueMaterial::default();
        let _ = bNodeSocketValueFont::default();
        let _ = bNodeSocketValueScene::default();
        let _ = bNodeSocketValueText::default();
        let _ = bNodeSocketValueMask::default();
        let _ = bNodeSocketValueSound::default();
        let _ = bNodeSocketValueMenu::default();
        let _ = bNodeSocketValueClosure::default();
        let _ = GeometryNodeAssetTraits::default();
        let _ = CompositorNodeAssetTraits::default();
        let _ = NodeFrame::default();
        let _ = NodeReroute::default();
        let _ = NodeImplicitConversion::default();
        let _ = NodeImageAnim::default();
        let _ = ColorCorrectionData::default();
        let _ = NodeColorCorrection::default();
        let _ = NodeBokehImage::default();
        let _ = NodeBoxMask::default();
        let _ = NodeEllipseMask::default();
        let _ = NodeImageLayer::default();
        let _ = NodeBlurData::default();
        let _ = NodeDBlurData::default();
        let _ = NodeBilateralBlurData::default();
        let _ = NodeKuwaharaData::default();
        let _ = NodeAntiAliasingData::default();
        let _ = NodeHueSat::default();
        let _ = NodeImageFile::default();
        let _ = NodeCompositorFileOutputItem::default();
        let _ = NodeCompositorFileOutput::default();
        let _ = NodeImageMultiFileSocket::default();
        let _ = NodeChroma::default();
        let _ = NodeTwoXYs::default();
        let _ = NodeTwoFloats::default();
        let _ = NodeVertexCol::default();
        let _ = NodeCMPCombSepColor::default();
        let _ = NodeDefocus::default();
        let _ = NodeScriptDict::default();
        let _ = NodeGlare::default();
        let _ = NodeTonemap::default();
        let _ = NodeLensDist::default();
        let _ = NodeColorBalance::default();
        let _ = NodeColorspill::default();
        let _ = NodeConvertColorSpace::default();
        let _ = NodeConvertToDisplay::default();
        let _ = NodeDilateErode::default();
        let _ = NodeMask::default();
        let _ = NodeSetAlpha::default();
        let _ = NodeTexBase::default();
        let _ = NodeTexSky::default();
        let _ = NodeTexImage::default();
        let _ = NodeTexChecker::default();
        let _ = NodeTexBrick::default();
        let _ = NodeTexEnvironment::default();
        let _ = NodeTexGabor::default();
        let _ = NodeTexGradient::default();
        let _ = NodeTexNoise::default();
        let _ = NodeTexVoronoi::default();
        let _ = NodeTexMusgrave::default();
        let _ = NodeTexWave::default();
        let _ = NodeTexMagic::default();
        let _ = NodeShaderAttribute::default();
        let _ = NodeShaderVectTransform::default();
        let _ = NodeShaderPrincipled::default();
        let _ = NodeShaderHairPrincipled::default();
        let _ = TexNodeOutput::default();
        let _ = NodeKeyingScreenData::default();
        let _ = NodeKeyingData::default();
        let _ = NodeTrackPosData::default();
        let _ = NodeTransformData::default();
        let _ = NodeTranslateData::default();
        let _ = NodeRotateData::default();
        let _ = NodeScaleData::default();
        let _ = NodeCornerPinData::default();
        let _ = NodeDisplaceData::default();
        let _ = NodeMapUVData::default();
        let _ = NodePlaneTrackDeformData::default();
        let _ = NodeShaderScript::default();
        let _ = NodeShaderTangent::default();
        let _ = NodeShaderNormalMap::default();
        let _ = NodeRadialTiling::default();
        let _ = NodeShaderUVMap::default();
        let _ = NodeShaderVertexColor::default();
        let _ = NodeShaderTexIES::default();
        let _ = NodeShaderOutputAOV::default();
        let _ = NodeSunBeams::default();
        let _ = CryptomatteEntry::default();
        let _ = CryptomatteLayer::default();
        let _ = NodeCryptomatte_Runtime::default();
        let _ = NodeCryptomatte::default();
        let _ = NodeDenoise::default();
        let _ = NodeMapRange::default();
        let _ = NodeRandomValue::default();
        let _ = NodeAccumulateField::default();
        let _ = NodeInputBool::default();
        let _ = NodeInputInt::default();
        let _ = NodeInputMenu::default();
        let _ = NodeInputRotation::default();
        let _ = NodeInputVector::default();
        let _ = NodeInputIntVector::default();
        let _ = NodeInputColor::default();
        let _ = NodeInputString::default();
        let _ = NodeGeometryExtrudeMesh::default();
        let _ = NodeGeometryObjectInfo::default();
        let _ = NodeGeometryPointsToVolume::default();
        let _ = NodeGeometryCollectionInfo::default();
        let _ = NodeGeometryProximity::default();
        let _ = NodeGeometryVolumeToMesh::default();
        let _ = NodeGeometryMeshToVolume::default();
        let _ = NodeGeometrySubdivisionSurface::default();
        let _ = NodeGeometryMeshCircle::default();
        let _ = NodeGeometryMeshCylinder::default();
        let _ = NodeGeometryMeshCone::default();
        let _ = NodeGeometryMergeByDistance::default();
        let _ = NodeGeometryMeshLine::default();
        let _ = NodeSwitch::default();
        let _ = NodeEnumItem::default();
        let _ = NodeEnumDefinition::default();
        let _ = NodeMenuSwitch::default();
        let _ = NodeGeometryCurveSplineType::default();
        let _ = NodeGeometrySetCurveHandlePositions::default();
        let _ = NodeGeometryCurveSetHandles::default();
        let _ = NodeGeometryCurveSelectHandles::default();
        let _ = NodeGeometryCurvePrimitiveArc::default();
        let _ = NodeGeometryCurvePrimitiveLine::default();
        let _ = NodeGeometryCurvePrimitiveBezierSegment::default();
        let _ = NodeGeometryCurvePrimitiveCircle::default();
        let _ = NodeGeometryCurvePrimitiveQuad::default();
        let _ = NodeGeometryCurveResample::default();
        let _ = NodeGeometryCurveFillet::default();
        let _ = NodeGeometryCurveTrim::default();
        let _ = NodeGeometryCurveToPoints::default();
        let _ = NodeGeometryCurveSample::default();
        let _ = NodeGeometryTransferAttribute::default();
        let _ = NodeGeometrySampleIndex::default();
        let _ = NodeRaycastSampleAttributeItem::default();
        let _ = NodeGeometryRaycast::default();
        let _ = NodeShaderRaycast::default();
        let _ = NodeGeometryCurveFill::default();
        let _ = NodeGeometryMeshToPoints::default();
        let _ = NodeGeometryAttributeCaptureItem::default();
        let _ = NodeGeometryAttributeCapture::default();
        let _ = NodeGeometryStoreNamedAttribute::default();
        let _ = NodeGeometryInputNamedAttribute::default();
        let _ = NodeGeometryStringToCurves::default();
        let _ = NodeGeometryDeleteGeometry::default();
        let _ = NodeGeometryDuplicateElements::default();
        let _ = NodeGeometryMergeLayers::default();
        let _ = NodeGeometrySeparateGeometry::default();
        let _ = NodeGeometryImageTexture::default();
        let _ = NodeGeometryViewerItem::default();
        let _ = NodeGeometryViewer::default();
        let _ = NodeGeometryUVUnwrap::default();
        let _ = NodeSimulationItem::default();
        let _ = NodeGeometrySimulationInput::default();
        let _ = NodeGeometrySimulationOutput::default();
        let _ = NodeRepeatItem::default();
        let _ = NodeGeometryRepeatInput::default();
        let _ = NodeGeometryRepeatOutput::default();
        let _ = NodeGeometryForeachGeometryElementInput::default();
        let _ = NodeForeachGeometryElementInputItem::default();
        let _ = NodeForeachGeometryElementMainItem::default();
        let _ = NodeForeachGeometryElementGenerationItem::default();
        let _ = NodeForeachGeometryElementInputItems::default();
        let _ = NodeForeachGeometryElementMainItems::default();
        let _ = NodeForeachGeometryElementGenerationItems::default();
        let _ = NodeGeometryForeachGeometryElementOutput::default();
        let _ = NodeClosureInput::default();
        let _ = NodeClosureInputItem::default();
        let _ = NodeClosureOutputItem::default();
        let _ = NodeClosureInputItems::default();
        let _ = NodeClosureOutputItems::default();
        let _ = NodeClosureOutput::default();
        let _ = NodeEvaluateClosureInputItem::default();
        let _ = NodeEvaluateClosureOutputItem::default();
        let _ = NodeEvaluateClosureInputItems::default();
        let _ = NodeEvaluateClosureOutputItems::default();
        let _ = NodeEvaluateClosure::default();
        let _ = IndexSwitchItem::default();
        let _ = NodeIndexSwitch::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eNodeStack_Datatype::NS_OSA_VECTORS.0, 1 as i16);
        assert_eq!(eNodeStack_Datatype::NS_OSA_VALUES.0, 2 as i16);
        assert_eq!(eNodeSocket_ConversionRule::NS_CR_CENTER.0, 0 as i16);
        assert_eq!(eNodeSocket_ConversionRule::NS_CR_NONE.0, 1 as i16);
        assert_eq!(eNodeSocket_ConversionRule::NS_CR_FIT_WIDTH.0, 2 as i16);
        assert_eq!(eNodeSocketDatatype::SOCK_CUSTOM.0, -1 as i16);
        assert_eq!(eNodeSocketDatatype::SOCK_FLOAT.0, 0 as i16);
        assert_eq!(eNodeSocketDatatype::SOCK_VECTOR.0, 1 as i16);
        assert_eq!(eNodeSocketDisplayShape::SOCK_DISPLAY_SHAPE_CIRCLE.0, 0 as i8);
        assert_eq!(eNodeSocketDisplayShape::SOCK_DISPLAY_SHAPE_SQUARE.0, 1 as i8);
        assert_eq!(eNodeSocketDisplayShape::SOCK_DISPLAY_SHAPE_DIAMOND.0, 2 as i8);
        assert_eq!(eNodeSocketInOut::SOCK_IN.0, 1 as i16);
        assert_eq!(eNodeSocketInOut::SOCK_OUT.0, 2 as i16);
        assert_eq!(eNodeSocketFlag::SOCK_SELECT.0, 1 as i16);
        assert_eq!(eNodeSocketFlag::SOCK_HIDDEN.0, 2 as i16);
        assert_eq!(eNodeSocketFlag::SOCK_IS_LINKED.0, 4 as i16);
        assert_eq!(eNodePanelFlag::NODE_PANEL_COLLAPSED.0, 1 as i8);
        assert_eq!(eNodePanelFlag::NODE_PANEL_PARENT_COLLAPSED.0, 2 as i8);
        assert_eq!(eNodePanelFlag::NODE_PANEL_CONTENT_VISIBLE.0, 4 as i8);
        assert_eq!(eViewerNodeShortcut::NODE_VIEWER_SHORTCUT_NONE.0, 0 as i32);
        assert_eq!(eViewerNodeShortcut::NODE_VIEWER_SHORTCUT_SLOT_1.0, 1 as i32);
        assert_eq!(eViewerNodeShortcut::NODE_VIEWER_SHORTCUT_SLOT_2.0, 2 as i32);
        assert_eq!(NodeWarningPropagation::NODE_WARNING_PROPAGATION_ALL.0, 0 as i8);
        assert_eq!(NodeWarningPropagation::NODE_WARNING_PROPAGATION_NONE.0, 1 as i8);
        assert_eq!(NodeWarningPropagation::NODE_WARNING_PROPAGATION_ONLY_ERRORS.0, 2 as i8);
        assert_eq!(eNode_Flag::NODE_SELECT.0, 1 as i32);
        assert_eq!(eNode_Flag::NODE_OPTIONS.0, 2 as i32);
        assert_eq!(eNode_Flag::NODE_PREVIEW.0, 4 as i32);
        assert_eq!(eNode_Update::NODE_UPDATE_ID.0, 1 as i16);
        assert_eq!(eNodeLink_Flag::NODE_LINK_INSERT_TARGET.0, 1 as i32);
        assert_eq!(eNodeLink_Flag::NODE_LINK_VALID.0, 2 as i32);
        assert_eq!(eNodeLink_Flag::NODE_LINK_TEST.0, 4 as i32);
        assert_eq!(eNodeTree_Type::NTREE_UNDEFINED.0, -2 as i32);
        assert_eq!(eNodeTree_Type::NTREE_CUSTOM.0, -1 as i32);
        assert_eq!(eNodeTree_Type::NTREE_SHADER.0, 0 as i32);
        assert_eq!(eNodeTree_Flag::NTREE_DS_EXPAND.0, 1 as i32);
        assert_eq!(eNodeTree_Flag::NTREE_UNUSED_2.0, 4 as i32);
        assert_eq!(eNodeTree_Flag::NTREE_VIEWER_BORDER.0, 16 as i32);
        assert_eq!(eNodeTreeRuntimeFlag::NTREE_RUNTIME_FLAG_HAS_IMAGE_ANIMATION.0, 1 as i32);
        assert_eq!(eNodeTreeRuntimeFlag::NTREE_RUNTIME_FLAG_HAS_MATERIAL_OUTPUT.0, 2 as i32);
        assert_eq!(eNodeTreeRuntimeFlag::NTREE_RUNTIME_FLAG_HAS_SIMULATION_ZONE.0, 4 as i32);
        assert_eq!(GeometryNodeAssetTraitFlag::GEO_NODE_ASSET_TOOL.0, 1 as i32);
        assert_eq!(GeometryNodeAssetTraitFlag::GEO_NODE_ASSET_EDIT.0, 2 as i32);
        assert_eq!(GeometryNodeAssetTraitFlag::GEO_NODE_ASSET_SCULPT.0, 4 as i32);
        assert_eq!(CompositorNodeAssetTraitFlag::COMPOSIT_NODE_ASSET_STRIP_MODIFIER.0, 1 as i32);
        assert_eq!(CompositorNodeAssetTraitFlag::COMPOSIT_NODE_ASSET_SCENE_EFFECT.0, 2 as i32);
        assert_eq!(CMPNodeMaskType::CMP_NODE_MASKTYPE_ADD.0, 0 as i32);
        assert_eq!(CMPNodeMaskType::CMP_NODE_MASKTYPE_SUBTRACT.0, 1 as i32);
        assert_eq!(CMPNodeMaskType::CMP_NODE_MASKTYPE_MULTIPLY.0, 2 as i32);
        assert_eq!(CMPNodeDilateErodeMethod::CMP_NODE_DILATE_ERODE_STEP.0, 0 as i32);
        assert_eq!(CMPNodeDilateErodeMethod::CMP_NODE_DILATE_ERODE_DISTANCE_THRESHOLD.0, 1 as i32);
        assert_eq!(CMPNodeDilateErodeMethod::CMP_NODE_DILATE_ERODE_DISTANCE.0, 2 as i32);
        assert_eq!(eNodeInpaint_Type::CMP_NODE_INPAINT_SIMPLE.0, 0 as i16);
        assert_eq!(CMPNodeMaskFlags::CMP_NODE_MASK_FLAG_NO_FEATHER.0, 2 as i32);
        assert_eq!(CMPNodeMaskFlags::CMP_NODE_MASK_FLAG_MOTION_BLUR.0, 4 as i32);
        assert_eq!(CMPNodeMaskFlags::CMP_NODE_MASK_FLAG_SIZE_FIXED.0, 256 as i32);
        assert_eq!(CMPNodeGlareQuality::CMP_NODE_GLARE_QUALITY_HIGH.0, 0 as i32);
        assert_eq!(CMPNodeGlareQuality::CMP_NODE_GLARE_QUALITY_MEDIUM.0, 1 as i32);
        assert_eq!(CMPNodeGlareQuality::CMP_NODE_GLARE_QUALITY_LOW.0, 2 as i32);
        assert_eq!(NodeGeometryViewerItemFlag::NODE_GEO_VIEWER_ITEM_FLAG_AUTO_REMOVE.0, 1 as i32);
        assert_eq!(NodeClosureFlag::NODE_CLOSURE_FLAG_DEFINE_SIGNATURE.0, 1 as u8);
        assert_eq!(NodeEvaluateClosureFlag::NODE_EVALUATE_CLOSURE_FLAG_DEFINE_SIGNATURE.0, 1 as u8);
        assert_eq!(NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X.0, 1 as u32);
        assert_eq!(NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y.0, 2 as u32);
        assert_eq!(NodeGeometryTransformGizmoFlag::GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z.0, 4 as u32);
        assert_eq!(NodeGeometryBakeItemFlag::GEO_NODE_BAKE_ITEM_IS_ATTRIBUTE.0, 1 as i32);
        assert_eq!(NodeCombineBundleFlag::NODE_COMBINE_BUNDLE_FLAG_DEFINE_SIGNATURE.0, 1 as u8);
        assert_eq!(NodeSeparateBundleFlag::NODE_SEPARATE_BUNDLE_FLAG_DEFINE_SIGNATURE.0, 1 as u8);
        assert_eq!(eNodeScript_Mode::NODE_SCRIPT_INTERNAL.0, 0 as i8);
        assert_eq!(eNodeScript_Mode::NODE_SCRIPT_EXTERNAL.0, 1 as i8);
        assert_eq!(eNodeScript_Flag::NODE_SCRIPT_AUTO_UPDATE.0, 1 as i8);
        assert_eq!(eNodeIES_Mode::NODE_IES_INTERNAL.0, 0 as i8);
        assert_eq!(eNodeIES_Mode::NODE_IES_EXTERNAL.0, 1 as i8);
        assert_eq!(eNodeFrame_Flag::NODE_FRAME_SHRINK.0, 1 as i8);
        assert_eq!(eNodeFrame_Flag::NODE_FRAME_RESIZEABLE.0, 2 as i8);
        assert_eq!(eNodeProxy_Flag::NODE_PROXY_AUTOTYPE.0, 1 as i8);
        assert_eq!(eNodeConductiveFresnel_Type::SHD_PHYSICAL_CONDUCTOR.0, 0 as i16);
        assert_eq!(eNodeConductiveFresnel_Type::SHD_CONDUCTOR_F82.0, 1 as i16);
        assert_eq!(eNodeGlossy_Dist::SHD_GLOSSY_BECKMANN.0, 0 as i16);
        assert_eq!(eNodeGlossy_Dist::SHD_GLOSSY_SHARP_DEPRECATED.0, 1 as i16);
        assert_eq!(eNodeGlossy_Dist::SHD_GLOSSY_GGX.0, 2 as i16);
        assert_eq!(eNodeLightEval_Mode::SHD_LIGHT_EVAL_DIFFUSE.0, 0 as i16);
        assert_eq!(eNodeLightEval_Mode::SHD_LIGHT_EVAL_GLOSSY.0, 1 as i16);
        assert_eq!(eNodeVectorTransform_Type::SHD_VECT_TRANSFORM_TYPE_VECTOR.0, 0 as i16);
        assert_eq!(eNodeVectorTransform_Type::SHD_VECT_TRANSFORM_TYPE_POINT.0, 1 as i16);
        assert_eq!(eNodeVectorTransform_Type::SHD_VECT_TRANSFORM_TYPE_NORMAL.0, 2 as i16);
        assert_eq!(eNodeVectorTransform_Space::SHD_VECT_TRANSFORM_SPACE_WORLD.0, 0 as i16);
        assert_eq!(eNodeVectorTransform_Space::SHD_VECT_TRANSFORM_SPACE_OBJECT.0, 1 as i16);
        assert_eq!(eNodeVectorTransform_Space::SHD_VECT_TRANSFORM_SPACE_CAMERA.0, 2 as i16);
        assert_eq!(eNodeShader_AttributeType::SHD_ATTRIBUTE_GEOMETRY.0, 0 as i16);
        assert_eq!(eNodeShader_AttributeType::SHD_ATTRIBUTE_OBJECT.0, 1 as i16);
        assert_eq!(eNodeShader_AttributeType::SHD_ATTRIBUTE_INSTANCER.0, 2 as i16);
        assert_eq!(eNodeToon_Mode::SHD_TOON_DIFFUSE.0, 0 as i16);
        assert_eq!(eNodeToon_Mode::SHD_TOON_GLOSSY.0, 1 as i16);
        assert_eq!(eNodeHair_Component::SHD_HAIR_REFLECTION.0, 0 as i16);
        assert_eq!(eNodeHair_Component::SHD_HAIR_TRANSMISSION.0, 1 as i16);
        assert_eq!(eNodePrincipledHair_Model::SHD_PRINCIPLED_HAIR_CHIANG.0, 0 as i16);
        assert_eq!(eNodePrincipledHair_Model::SHD_PRINCIPLED_HAIR_HUANG.0, 1 as i16);
        assert_eq!(eNodePrincipledHair_Param::SHD_PRINCIPLED_HAIR_REFLECTANCE.0, 0 as i16);
        assert_eq!(eNodePrincipledHair_Param::SHD_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION.0, 1 as i16);
        assert_eq!(eNodePrincipledHair_Param::SHD_PRINCIPLED_HAIR_DIRECT_ABSORPTION.0, 2 as i16);
        assert_eq!(eNodeBlend_Type::SHD_BLEND_LINEAR.0, 0 as i16);
        assert_eq!(eNodeBlend_Type::SHD_BLEND_QUADRATIC.0, 1 as i16);
        assert_eq!(eNodeBlend_Type::SHD_BLEND_EASING.0, 2 as i16);
        assert_eq!(eNodeNoise_Basis::SHD_NOISE_PERLIN.0, 0 as i16);
        assert_eq!(eNodeNoise_Basis::SHD_NOISE_VORONOI_F1.0, 1 as i16);
        assert_eq!(eNodeNoise_Basis::SHD_NOISE_VORONOI_F2.0, 2 as i16);
        assert_eq!(eNodeNoise_Type::SHD_NOISE_SOFT.0, 0 as i16);
        assert_eq!(eNodeNoise_Type::SHD_NOISE_HARD.0, 1 as i16);
        assert_eq!(eNodeVoronoi_Dist::SHD_VORONOI_EUCLIDEAN.0, 0 as i16);
        assert_eq!(eNodeVoronoi_Dist::SHD_VORONOI_MANHATTAN.0, 1 as i16);
        assert_eq!(eNodeVoronoi_Dist::SHD_VORONOI_CHEBYCHEV.0, 2 as i16);
        assert_eq!(eNodeVoronoi_Type::SHD_VORONOI_F1.0, 0 as i16);
        assert_eq!(eNodeVoronoi_Type::SHD_VORONOI_F2.0, 1 as i16);
        assert_eq!(eNodeVoronoi_Type::SHD_VORONOI_SMOOTH_F1.0, 2 as i16);
        assert_eq!(eNodeMusgrave_Type::SHD_MUSGRAVE_MULTIFRACTAL.0, 0 as i16);
        assert_eq!(eNodeMusgrave_Type::SHD_MUSGRAVE_FBM.0, 1 as i16);
        assert_eq!(eNodeMusgrave_Type::SHD_MUSGRAVE_HYBRID_MULTIFRACTAL.0, 2 as i16);
        assert_eq!(eNodeNoiseTexture_Type::SHD_NOISE_MULTIFRACTAL.0, 0 as i16);
        assert_eq!(eNodeNoiseTexture_Type::SHD_NOISE_FBM.0, 1 as i16);
        assert_eq!(eNodeNoiseTexture_Type::SHD_NOISE_HYBRID_MULTIFRACTAL.0, 2 as i16);
        assert_eq!(eNodeWave_Type::SHD_WAVE_BANDS.0, 0 as i16);
        assert_eq!(eNodeWave_Type::SHD_WAVE_RINGS.0, 1 as i16);
        assert_eq!(eNodeWave_BandsDir::SHD_WAVE_BANDS_DIRECTION_X.0, 0 as i16);
        assert_eq!(eNodeWave_BandsDir::SHD_WAVE_BANDS_DIRECTION_Y.0, 1 as i16);
        assert_eq!(eNodeWave_BandsDir::SHD_WAVE_BANDS_DIRECTION_Z.0, 2 as i16);
        assert_eq!(eNodeWave_RingsDir::SHD_WAVE_RINGS_DIRECTION_X.0, 0 as i16);
        assert_eq!(eNodeWave_RingsDir::SHD_WAVE_RINGS_DIRECTION_Y.0, 1 as i16);
        assert_eq!(eNodeWave_RingsDir::SHD_WAVE_RINGS_DIRECTION_Z.0, 2 as i16);
        assert_eq!(eNodeWave_Profile::SHD_WAVE_PROFILE_SIN.0, 0 as i16);
        assert_eq!(eNodeWave_Profile::SHD_WAVE_PROFILE_SAW.0, 1 as i16);
        assert_eq!(eNodeWave_Profile::SHD_WAVE_PROFILE_TRI.0, 2 as i16);
        assert_eq!(eNodeSky_Type::SHD_SKY_PREETHAM.0, 0 as i16);
        assert_eq!(eNodeSky_Type::SHD_SKY_HOSEK.0, 1 as i16);
        assert_eq!(eNodeSky_Type::SHD_SKY_SINGLE_SCATTERING.0, 2 as i16);
        assert_eq!(eNodeProj_Env::SHD_PROJ_EQUIRECTANGULAR.0, 0 as i16);
        assert_eq!(eNodeProj_Env::SHD_PROJ_MIRROR_BALL.0, 1 as i16);
        assert_eq!(NodeGaborType::SHD_GABOR_TYPE_2D.0, 0 as i8);
        assert_eq!(NodeGaborType::SHD_GABOR_TYPE_3D.0, 1 as i8);
        assert_eq!(eNodeImage_Extension::SHD_IMAGE_EXTENSION_REPEAT.0, 0 as i16);
        assert_eq!(eNodeImage_Extension::SHD_IMAGE_EXTENSION_EXTEND.0, 1 as i16);
        assert_eq!(eNodeImage_Extension::SHD_IMAGE_EXTENSION_CLIP.0, 2 as i16);
        assert_eq!(eNodeProj_Image::SHD_PROJ_FLAT.0, 0 as i16);
        assert_eq!(eNodeProj_Image::SHD_PROJ_BOX.0, 1 as i16);
        assert_eq!(eNodeProj_Image::SHD_PROJ_SPHERE.0, 2 as i16);
        assert_eq!(eNodeInterp_Image::SHD_INTERP_LINEAR.0, 0 as i16);
        assert_eq!(eNodeInterp_Image::SHD_INTERP_CLOSEST.0, 1 as i16);
        assert_eq!(eNodeInterp_Image::SHD_INTERP_CUBIC.0, 2 as i16);
        assert_eq!(eNodeTangent_Type::SHD_TANGENT_RADIAL.0, 0 as i16);
        assert_eq!(eNodeTangent_Type::SHD_TANGENT_UVMAP.0, 1 as i16);
        assert_eq!(eNodeTangent_Axis::SHD_TANGENT_AXIS_X.0, 0 as i16);
        assert_eq!(eNodeTangent_Axis::SHD_TANGENT_AXIS_Y.0, 1 as i16);
        assert_eq!(eNodeTangent_Axis::SHD_TANGENT_AXIS_Z.0, 2 as i16);
        assert_eq!(eNodeSpace_Normal::SHD_SPACE_TANGENT.0, 0 as i16);
        assert_eq!(eNodeSpace_Normal::SHD_SPACE_OBJECT.0, 1 as i16);
        assert_eq!(eNodeSpace_Normal::SHD_SPACE_WORLD.0, 2 as i16);
        assert_eq!(eNodeNormalMap_Convention::SHD_NORMAL_MAP_CONVENTION_OPENGL.0, 0 as i16);
        assert_eq!(eNodeNormalMap_Convention::SHD_NORMAL_MAP_CONVENTION_DIRECTX.0, 1 as i16);
        assert_eq!(eNodeNormalMap_Base::SHD_NORMAL_MAP_BASE_ORIGINAL.0, 0 as i16);
        assert_eq!(eNodeNormalMap_Base::SHD_NORMAL_MAP_BASE_DISPLACED.0, 1 as i16);
        assert_eq!(eNodeAO_Flag::SHD_AO_INSIDE.0, 1 as i16);
        assert_eq!(eNodeAO_Flag::SHD_AO_LOCAL.0, 2 as i16);
        assert_eq!(eNodeMapping_VectorType::NODE_MAPPING_TYPE_POINT.0, 0 as i16);
        assert_eq!(eNodeMapping_VectorType::NODE_MAPPING_TYPE_TEXTURE.0, 1 as i16);
        assert_eq!(eNodeMapping_VectorType::NODE_MAPPING_TYPE_VECTOR.0, 2 as i16);
        assert_eq!(eNodeVectorRotate_Type::NODE_VECTOR_ROTATE_TYPE_AXIS.0, 0 as i16);
        assert_eq!(eNodeVectorRotate_Type::NODE_VECTOR_ROTATE_TYPE_AXIS_X.0, 1 as i16);
        assert_eq!(eNodeVectorRotate_Type::NODE_VECTOR_ROTATE_TYPE_AXIS_Y.0, 2 as i16);
        assert_eq!(eNodeShader_MathClamp::SHD_MATH_CLAMP.0, 1 as i8);
        assert_eq!(NodeMathOperation::NODE_MATH_ADD.0, 0 as i32);
        assert_eq!(NodeMathOperation::NODE_MATH_SUBTRACT.0, 1 as i32);
        assert_eq!(NodeMathOperation::NODE_MATH_MULTIPLY.0, 2 as i32);
        assert_eq!(NodeVectorMathOperation::NODE_VECTOR_MATH_ADD.0, 0 as i32);
        assert_eq!(NodeVectorMathOperation::NODE_VECTOR_MATH_SUBTRACT.0, 1 as i32);
        assert_eq!(NodeVectorMathOperation::NODE_VECTOR_MATH_MULTIPLY.0, 2 as i32);
        assert_eq!(NodeBooleanMathOperation::NODE_BOOLEAN_MATH_AND.0, 0 as i32);
        assert_eq!(NodeBooleanMathOperation::NODE_BOOLEAN_MATH_OR.0, 1 as i32);
        assert_eq!(NodeBooleanMathOperation::NODE_BOOLEAN_MATH_NOT.0, 2 as i32);
        assert_eq!(NodeShaderMixMode::NODE_MIX_MODE_UNIFORM.0, 0 as i8);
        assert_eq!(NodeShaderMixMode::NODE_MIX_MODE_NON_UNIFORM.0, 1 as i8);
        assert_eq!(NodeCompareMode::NODE_COMPARE_MODE_ELEMENT.0, 0 as i8);
        assert_eq!(NodeCompareMode::NODE_COMPARE_MODE_LENGTH.0, 1 as i8);
        assert_eq!(NodeCompareMode::NODE_COMPARE_MODE_AVERAGE.0, 2 as i8);
        assert_eq!(NodeCompareOperation::NODE_COMPARE_LESS_THAN.0, 0 as i8);
        assert_eq!(NodeCompareOperation::NODE_COMPARE_LESS_EQUAL.0, 1 as i8);
        assert_eq!(NodeCompareOperation::NODE_COMPARE_GREATER_THAN.0, 2 as i8);
        assert_eq!(NodeIntegerMathOperation::NODE_INTEGER_MATH_ADD.0, 0 as i32);
        assert_eq!(NodeIntegerMathOperation::NODE_INTEGER_MATH_SUBTRACT.0, 1 as i32);
        assert_eq!(NodeIntegerMathOperation::NODE_INTEGER_MATH_MULTIPLY.0, 2 as i32);
        assert_eq!(FloatToIntRoundingMode::FN_NODE_FLOAT_TO_INT_ROUND.0, 0 as i32);
        assert_eq!(FloatToIntRoundingMode::FN_NODE_FLOAT_TO_INT_FLOOR.0, 1 as i32);
        assert_eq!(FloatToIntRoundingMode::FN_NODE_FLOAT_TO_INT_CEIL.0, 2 as i32);
        assert_eq!(eNodeClamp_Type::NODE_CLAMP_MINMAX.0, 0 as i8);
        assert_eq!(eNodeClamp_Type::NODE_CLAMP_RANGE.0, 1 as i8);
        assert_eq!(eNodeMapRange_Type::NODE_MAP_RANGE_LINEAR.0, 0 as i8);
        assert_eq!(eNodeMapRange_Type::NODE_MAP_RANGE_STEPPED.0, 1 as i8);
        assert_eq!(eNodeMapRange_Type::NODE_MAP_RANGE_SMOOTHSTEP.0, 2 as i8);
        assert_eq!(eNodeShader_MixRgbFlag::SHD_MIXRGB_USE_ALPHA.0, 1 as i8);
        assert_eq!(eNodeShader_MixRgbFlag::SHD_MIXRGB_CLAMP.0, 2 as i8);
        assert_eq!(eNodeSubsurface_Type::SHD_SUBSURFACE_COMPATIBLE.0, 0 as i16);
        assert_eq!(eNodeSubsurface_Type::SHD_SUBSURFACE_CUBIC.0, 1 as i16);
        assert_eq!(eNodeSubsurface_Type::SHD_SUBSURFACE_GAUSSIAN.0, 2 as i16);
        assert_eq!(eNodeBlur_Aspect::CMP_NODE_BLUR_ASPECT_NONE.0, 0 as i16);
        assert_eq!(eNodeBlur_Aspect::CMP_NODE_BLUR_ASPECT_Y.0, 1 as i16);
        assert_eq!(eNodeBlur_Aspect::CMP_NODE_BLUR_ASPECT_X.0, 2 as i16);
        assert_eq!(CMPNodeTranslateRepeatAxis::CMP_NODE_TRANSLATE_REPEAT_AXIS_NONE.0, 0 as i32);
        assert_eq!(CMPNodeTranslateRepeatAxis::CMP_NODE_TRANSLATE_REPEAT_AXIS_X.0, 1 as i32);
        assert_eq!(CMPNodeTranslateRepeatAxis::CMP_NODE_TRANSLATE_REPEAT_AXIS_Y.0, 2 as i32);
        assert_eq!(CMPExtensionMode::CMP_NODE_EXTENSION_MODE_CLIP.0, 0 as i32);
        assert_eq!(CMPExtensionMode::CMP_NODE_EXTENSION_MODE_EXTEND.0, 1 as i32);
        assert_eq!(CMPExtensionMode::CMP_NODE_EXTENSION_MODE_REPEAT.0, 2 as i32);
        assert_eq!(eNodeCompositor_OutputFlag::CMP_NODE_OUTPUT_IGNORE_ALPHA.0, 1 as i8);
        assert_eq!(CMPNodeColorBalanceMethod::CMP_NODE_COLOR_BALANCE_LGG.0, 0 as i32);
        assert_eq!(CMPNodeColorBalanceMethod::CMP_NODE_COLOR_BALANCE_ASC_CDL.0, 1 as i32);
        assert_eq!(CMPNodeColorBalanceMethod::CMP_NODE_COLOR_BALANCE_WHITEPOINT.0, 2 as i32);
        assert_eq!(CMPNodeAlphaConvertMode::CMP_NODE_ALPHA_CONVERT_PREMULTIPLY.0, 0 as i32);
        assert_eq!(CMPNodeAlphaConvertMode::CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY.0, 1 as i32);
        assert_eq!(CMPNodeDistanceMatteColorSpace::CMP_NODE_DISTANCE_MATTE_COLOR_SPACE_RGBA.0, 0 as i32);
        assert_eq!(CMPNodeDistanceMatteColorSpace::CMP_NODE_DISTANCE_MATTE_COLOR_SPACE_YCCA.0, 1 as i32);
        assert_eq!(CMPNodeColorSpillLimitAlgorithm::CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_SINGLE.0, 0 as i32);
        assert_eq!(CMPNodeColorSpillLimitAlgorithm::CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE.0, 1 as i32);
        assert_eq!(CMPNodeChannelMatteLimitAlgorithm::CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_SINGLE.0, 0 as i32);
        assert_eq!(CMPNodeChannelMatteLimitAlgorithm::CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX.0, 1 as i32);
        assert_eq!(CMPNodeFlipMode::CMP_NODE_FLIP_X.0, 0 as i32);
        assert_eq!(CMPNodeFlipMode::CMP_NODE_FLIP_Y.0, 1 as i32);
        assert_eq!(CMPNodeFlipMode::CMP_NODE_FLIP_X_Y.0, 2 as i32);
        assert_eq!(CMPNodeScaleMethod::CMP_NODE_SCALE_RELATIVE.0, 0 as i32);
        assert_eq!(CMPNodeScaleMethod::CMP_NODE_SCALE_ABSOLUTE.0, 1 as i32);
        assert_eq!(CMPNodeScaleMethod::CMP_NODE_SCALE_RENDER_PERCENT.0, 2 as i32);
        assert_eq!(CMPNodeScaleRenderSizeMethod::CMP_NODE_SCALE_RENDER_SIZE_STRETCH.0, 0 as i32);
        assert_eq!(CMPNodeScaleRenderSizeMethod::CMP_NODE_SCALE_RENDER_SIZE_FIT.0, 1 as i32);
        assert_eq!(CMPNodeScaleRenderSizeMethod::CMP_NODE_SCALE_RENDER_SIZE_CROP.0, 2 as i32);
        assert_eq!(CMPNodeFilterMethod::CMP_NODE_FILTER_SOFT.0, 0 as i32);
        assert_eq!(CMPNodeFilterMethod::CMP_NODE_FILTER_SHARP_BOX.0, 1 as i32);
        assert_eq!(CMPNodeFilterMethod::CMP_NODE_FILTER_LAPLACE.0, 2 as i32);
        assert_eq!(CMPNodeLevelsChannel::CMP_NODE_LEVLES_LUMINANCE.0, 1 as i32);
        assert_eq!(CMPNodeLevelsChannel::CMP_NODE_LEVLES_RED.0, 2 as i32);
        assert_eq!(CMPNodeLevelsChannel::CMP_NODE_LEVLES_GREEN.0, 3 as i32);
        assert_eq!(CMPNodeToneMapType::CMP_NODE_TONE_MAP_SIMPLE.0, 0 as i32);
        assert_eq!(CMPNodeToneMapType::CMP_NODE_TONE_MAP_PHOTORECEPTOR.0, 1 as i32);
        assert_eq!(CMPNodeTrackPositionMode::CMP_NODE_TRACK_POSITION_ABSOLUTE.0, 0 as i32);
        assert_eq!(CMPNodeTrackPositionMode::CMP_NODE_TRACK_POSITION_RELATIVE_START.0, 1 as i32);
        assert_eq!(CMPNodeTrackPositionMode::CMP_NODE_TRACK_POSITION_RELATIVE_FRAME.0, 2 as i32);
        assert_eq!(CMPNodeGlareType::CMP_NODE_GLARE_SIMPLE_STAR.0, 0 as i32);
        assert_eq!(CMPNodeGlareType::CMP_NODE_GLARE_FOG_GLOW.0, 1 as i32);
        assert_eq!(CMPNodeGlareType::CMP_NODE_GLARE_STREAKS.0, 2 as i32);
        assert_eq!(CMPNodeKuwahara::CMP_NODE_KUWAHARA_CLASSIC.0, 0 as i32);
        assert_eq!(CMPNodeKuwahara::CMP_NODE_KUWAHARA_ANISOTROPIC.0, 1 as i32);
        assert_eq!(CMPNodeInterpolation::CMP_NODE_INTERPOLATION_NEAREST.0, 0 as i32);
        assert_eq!(CMPNodeInterpolation::CMP_NODE_INTERPOLATION_BILINEAR.0, 1 as i32);
        assert_eq!(CMPNodeInterpolation::CMP_NODE_INTERPOLATION_BICUBIC.0, 2 as i32);
        assert_eq!(CMPNodeSetAlphaMode::CMP_NODE_SETALPHA_MODE_APPLY.0, 0 as i32);
        assert_eq!(CMPNodeSetAlphaMode::CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA.0, 1 as i32);
        assert_eq!(CMPNodeBlurType::CMP_NODE_BLUR_TYPE_BOX.0, 0 as i32);
        assert_eq!(CMPNodeBlurType::CMP_NODE_BLUR_TYPE_TENT.0, 1 as i32);
        assert_eq!(CMPNodeBlurType::CMP_NODE_BLUR_TYPE_QUAD.0, 2 as i32);
        assert_eq!(CMPNodeDenoisePrefilter::CMP_NODE_DENOISE_PREFILTER_FAST.0, 0 as i32);
        assert_eq!(CMPNodeDenoisePrefilter::CMP_NODE_DENOISE_PREFILTER_NONE.0, 1 as i32);
        assert_eq!(CMPNodeDenoisePrefilter::CMP_NODE_DENOISE_PREFILTER_ACCURATE.0, 2 as i32);
        assert_eq!(CMPNodeDenoiseQuality::CMP_NODE_DENOISE_QUALITY_SCENE.0, 0 as i32);
        assert_eq!(CMPNodeDenoiseQuality::CMP_NODE_DENOISE_QUALITY_HIGH.0, 1 as i32);
        assert_eq!(CMPNodeDenoiseQuality::CMP_NODE_DENOISE_QUALITY_BALANCED.0, 2 as i32);
        assert_eq!(CMPNodeCombSepColorMode::CMP_NODE_COMBSEP_COLOR_RGB.0, 0 as u8);
        assert_eq!(CMPNodeCombSepColorMode::CMP_NODE_COMBSEP_COLOR_HSV.0, 1 as u8);
        assert_eq!(CMPNodeCombSepColorMode::CMP_NODE_COMBSEP_COLOR_HSL.0, 2 as u8);
        assert_eq!(CMPNodeCryptomatteSource::CMP_NODE_CRYPTOMATTE_SOURCE_RENDER.0, 0 as i32);
        assert_eq!(CMPNodeCryptomatteSource::CMP_NODE_CRYPTOMATTE_SOURCE_IMAGE.0, 1 as i32);
        assert_eq!(CMPNodeChannelMatteColorSpace::CMP_NODE_CHANNEL_MATTE_CS_RGB.0, 0 as i32);
        assert_eq!(CMPNodeChannelMatteColorSpace::CMP_NODE_CHANNEL_MATTE_CS_HSV.0, 1 as i32);
        assert_eq!(CMPNodeChannelMatteColorSpace::CMP_NODE_CHANNEL_MATTE_CS_YUV.0, 2 as i32);
        assert_eq!(CMPNodeLensDistortionType::CMP_NODE_LENS_DISTORTION_RADIAL.0, 0 as i32);
        assert_eq!(CMPNodeLensDistortionType::CMP_NODE_LENS_DISTORTION_HORIZONTAL.0, 1 as i32);
        assert_eq!(CMPNodeAlphaOverOperationType::CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER.0, 0 as i32);
        assert_eq!(CMPNodeAlphaOverOperationType::CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER.0, 1 as i32);
        assert_eq!(CMPNodeAlphaOverOperationType::CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER.0, 2 as i32);
        assert_eq!(CMPNodeRelativeToPixelDataType::CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT.0, 0 as i32);
        assert_eq!(CMPNodeRelativeToPixelDataType::CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_VECTOR.0, 1 as i32);
        assert_eq!(CMPNodeRelativeToPixelReferenceDimension::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_PER_DIMENSION.0, 0 as i32);
        assert_eq!(CMPNodeRelativeToPixelReferenceDimension::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X.0, 1 as i32);
        assert_eq!(CMPNodeRelativeToPixelReferenceDimension::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y.0, 2 as i32);
        assert_eq!(CMPNodeStringToImageHorizontalAlignment::CMP_NODE_STRING_TO_IMAGE_HORIZONTAL_ALIGNMENT_LEFT.0, 0 as i32);
        assert_eq!(CMPNodeStringToImageHorizontalAlignment::CMP_NODE_STRING_TO_IMAGE_HORIZONTAL_ALIGNMENT_CENTER.0, 1 as i32);
        assert_eq!(CMPNodeStringToImageHorizontalAlignment::CMP_NODE_STRING_TO_IMAGE_HORIZONTAL_ALIGNMENT_RIGHT.0, 2 as i32);
        assert_eq!(CMPNodeStringToImageVerticalAlignment::CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_TOP.0, 0 as i32);
        assert_eq!(CMPNodeStringToImageVerticalAlignment::CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_TOP_BASELINE.0, 1 as i32);
        assert_eq!(CMPNodeStringToImageVerticalAlignment::CMP_NODE_STRING_TO_IMAGE_VERTICAL_ALIGNMENT_MIDDLE.0, 2 as i32);
        assert_eq!(eNodeScattering_PhaseFunc::SHD_PHASE_HENYEY_GREENSTEIN.0, 0 as i16);
        assert_eq!(eNodeScattering_PhaseFunc::SHD_PHASE_FOURNIER_FORAND.0, 1 as i16);
        assert_eq!(eNodeScattering_PhaseFunc::SHD_PHASE_DRAINE.0, 2 as i16);
        assert_eq!(NodeShaderOutputTarget::SHD_OUTPUT_ALL.0, 0 as i32);
        assert_eq!(NodeShaderOutputTarget::SHD_OUTPUT_EEVEE.0, 1 as i32);
        assert_eq!(NodeShaderOutputTarget::SHD_OUTPUT_CYCLES.0, 2 as i32);
        assert_eq!(GeometryNodeProximityTargetType::GEO_NODE_PROX_TARGET_POINTS.0, 0 as u8);
        assert_eq!(GeometryNodeProximityTargetType::GEO_NODE_PROX_TARGET_EDGES.0, 1 as u8);
        assert_eq!(GeometryNodeProximityTargetType::GEO_NODE_PROX_TARGET_FACES.0, 2 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveCircleMode::GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_POINTS.0, 0 as i32);
        assert_eq!(GeometryNodeCurvePrimitiveCircleMode::GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_RADIUS.0, 1 as i32);
        assert_eq!(GeometryNodeCurveHandleType::GEO_NODE_CURVE_HANDLE_FREE.0, 0 as u8);
        assert_eq!(GeometryNodeCurveHandleType::GEO_NODE_CURVE_HANDLE_AUTO.0, 1 as u8);
        assert_eq!(GeometryNodeCurveHandleType::GEO_NODE_CURVE_HANDLE_VECTOR.0, 2 as u8);
        assert_eq!(GeometryNodeCurveHandleMode::GEO_NODE_CURVE_HANDLE_LEFT.0, 1 as u8);
        assert_eq!(GeometryNodeCurveHandleMode::GEO_NODE_CURVE_HANDLE_RIGHT.0, 2 as u8);
        assert_eq!(GeometryNodeDistributePointsInVolumeMode::GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME_DENSITY_RANDOM.0, 0 as i32);
        assert_eq!(GeometryNodeDistributePointsInVolumeMode::GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME_DENSITY_GRID.0, 1 as i32);
        assert_eq!(GeometryNodeDistributePointsOnFacesMode::GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM.0, 0 as i32);
        assert_eq!(GeometryNodeDistributePointsOnFacesMode::GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_POISSON.0, 1 as i32);
        assert_eq!(GeometryNodeExtrudeMeshMode::GEO_NODE_EXTRUDE_MESH_VERTICES.0, 0 as u8);
        assert_eq!(GeometryNodeExtrudeMeshMode::GEO_NODE_EXTRUDE_MESH_EDGES.0, 1 as u8);
        assert_eq!(GeometryNodeExtrudeMeshMode::GEO_NODE_EXTRUDE_MESH_FACES.0, 2 as u8);
        assert_eq!(FunctionNodeRotateEulerType::FN_NODE_ROTATE_EULER_TYPE_EULER.0, 0 as i32);
        assert_eq!(FunctionNodeRotateEulerType::FN_NODE_ROTATE_EULER_TYPE_AXIS_ANGLE.0, 1 as i32);
        assert_eq!(FunctionNodeRotateEulerSpace::FN_NODE_ROTATE_EULER_SPACE_OBJECT.0, 0 as i32);
        assert_eq!(FunctionNodeRotateEulerSpace::FN_NODE_ROTATE_EULER_SPACE_LOCAL.0, 1 as i32);
        assert_eq!(NodeAlignEulerToVectorAxis::FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_X.0, 0 as i32);
        assert_eq!(NodeAlignEulerToVectorAxis::FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_Y.0, 1 as i32);
        assert_eq!(NodeAlignEulerToVectorAxis::FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_Z.0, 2 as i32);
        assert_eq!(NodeAlignEulerToVectorPivotAxis::FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_AUTO.0, 0 as i32);
        assert_eq!(NodeAlignEulerToVectorPivotAxis::FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_X.0, 1 as i32);
        assert_eq!(NodeAlignEulerToVectorPivotAxis::FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Y.0, 2 as i32);
        assert_eq!(GeometryNodeTransformSpace::GEO_NODE_TRANSFORM_SPACE_ORIGINAL.0, 0 as u8);
        assert_eq!(GeometryNodeTransformSpace::GEO_NODE_TRANSFORM_SPACE_RELATIVE.0, 1 as u8);
        assert_eq!(GeometryNodePointsToVolumeResolutionMode::GEO_NODE_POINTS_TO_VOLUME_RESOLUTION_MODE_AMOUNT.0, 0 as u8);
        assert_eq!(GeometryNodePointsToVolumeResolutionMode::GEO_NODE_POINTS_TO_VOLUME_RESOLUTION_MODE_SIZE.0, 1 as u8);
        assert_eq!(GeometryNodeMeshCircleFillType::GEO_NODE_MESH_CIRCLE_FILL_NONE.0, 0 as u8);
        assert_eq!(GeometryNodeMeshCircleFillType::GEO_NODE_MESH_CIRCLE_FILL_NGON.0, 1 as u8);
        assert_eq!(GeometryNodeMeshCircleFillType::GEO_NODE_MESH_CIRCLE_FILL_TRIANGLE_FAN.0, 2 as u8);
        assert_eq!(GeometryNodeMergeByDistanceMode::GEO_NODE_MERGE_BY_DISTANCE_MODE_ALL.0, 0 as u8);
        assert_eq!(GeometryNodeMergeByDistanceMode::GEO_NODE_MERGE_BY_DISTANCE_MODE_CONNECTED.0, 1 as u8);
        assert_eq!(GeometryNodeUVUnwrapMethod::GEO_NODE_UV_UNWRAP_METHOD_ANGLE_BASED.0, 0 as u8);
        assert_eq!(GeometryNodeUVUnwrapMethod::GEO_NODE_UV_UNWRAP_METHOD_CONFORMAL.0, 1 as u8);
        assert_eq!(GeometryNodeUVUnwrapMethod::GEO_NODE_UV_UNWRAP_METHOD_MINIMUM_STRETCH.0, 2 as u8);
        assert_eq!(GeometryNodeRealizeInstanceFlag::GEO_NODE_REALIZE_TO_POINT_DOMAIN.0, 1 as i32);
        assert_eq!(GeometryNodeMeshLineMode::GEO_NODE_MESH_LINE_MODE_END_POINTS.0, 0 as u8);
        assert_eq!(GeometryNodeMeshLineMode::GEO_NODE_MESH_LINE_MODE_OFFSET.0, 1 as u8);
        assert_eq!(GeometryNodeMeshLineCountMode::GEO_NODE_MESH_LINE_COUNT_TOTAL.0, 0 as u8);
        assert_eq!(GeometryNodeMeshLineCountMode::GEO_NODE_MESH_LINE_COUNT_RESOLUTION.0, 1 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveArcMode::GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_POINTS.0, 0 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveArcMode::GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_RADIUS.0, 1 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveLineMode::GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_POINTS.0, 0 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveLineMode::GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_DIRECTION.0, 1 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveQuadMode::GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_RECTANGLE.0, 0 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveQuadMode::GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_PARALLELOGRAM.0, 1 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveQuadMode::GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_TRAPEZOID.0, 2 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveBezierSegmentMode::GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_POSITION.0, 0 as u8);
        assert_eq!(GeometryNodeCurvePrimitiveBezierSegmentMode::GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_OFFSET.0, 1 as u8);
        assert_eq!(GeometryNodeCurveResampleMode::GEO_NODE_CURVE_RESAMPLE_COUNT.0, 0 as u8);
        assert_eq!(GeometryNodeCurveResampleMode::GEO_NODE_CURVE_RESAMPLE_LENGTH.0, 1 as u8);
        assert_eq!(GeometryNodeCurveResampleMode::GEO_NODE_CURVE_RESAMPLE_EVALUATED.0, 2 as u8);
        assert_eq!(GeometryNodeCurveSampleMode::GEO_NODE_CURVE_SAMPLE_FACTOR.0, 0 as u8);
        assert_eq!(GeometryNodeCurveSampleMode::GEO_NODE_CURVE_SAMPLE_LENGTH.0, 1 as u8);
        assert_eq!(GeometryNodeCurveFilletMode::GEO_NODE_CURVE_FILLET_BEZIER.0, 0 as u8);
        assert_eq!(GeometryNodeCurveFilletMode::GEO_NODE_CURVE_FILLET_POLY.0, 1 as u8);
        assert_eq!(GeometryNodeAttributeTransferMode::GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST_FACE_INTERPOLATED.0, 0 as u8);
        assert_eq!(GeometryNodeAttributeTransferMode::GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST.0, 1 as u8);
        assert_eq!(GeometryNodeAttributeTransferMode::GEO_NODE_ATTRIBUTE_TRANSFER_INDEX.0, 2 as u8);
        assert_eq!(GeometryNodeRaycastMapMode::GEO_NODE_RAYCAST_INTERPOLATED.0, 0 as u8);
        assert_eq!(GeometryNodeRaycastMapMode::GEO_NODE_RAYCAST_NEAREST.0, 1 as u8);
        assert_eq!(GeometryNodeCurveFillMode::GEO_NODE_CURVE_FILL_MODE_TRIANGULATED.0, 0 as u8);
        assert_eq!(GeometryNodeCurveFillMode::GEO_NODE_CURVE_FILL_MODE_NGONS.0, 1 as u8);
        assert_eq!(GeometryNodeCurveFillRule::GEO_NODE_CURVE_FILL_RULE_EVEN_ODD.0, 0 as u8);
        assert_eq!(GeometryNodeCurveFillRule::GEO_NODE_CURVE_FILL_RULE_NON_ZERO.0, 1 as u8);
        assert_eq!(GeometryNodeMeshToPointsMode::GEO_NODE_MESH_TO_POINTS_VERTICES.0, 0 as u8);
        assert_eq!(GeometryNodeMeshToPointsMode::GEO_NODE_MESH_TO_POINTS_EDGES.0, 1 as u8);
        assert_eq!(GeometryNodeMeshToPointsMode::GEO_NODE_MESH_TO_POINTS_FACES.0, 2 as u8);
        assert_eq!(GeometryNodeStringToCurvesOverflowMode::GEO_NODE_STRING_TO_CURVES_MODE_OVERFLOW.0, 0 as u8);
        assert_eq!(GeometryNodeStringToCurvesOverflowMode::GEO_NODE_STRING_TO_CURVES_MODE_SCALE_TO_FIT.0, 1 as u8);
        assert_eq!(GeometryNodeStringToCurvesOverflowMode::GEO_NODE_STRING_TO_CURVES_MODE_TRUNCATE.0, 2 as u8);
        assert_eq!(GeometryNodeStringToCurvesAlignXMode::GEO_NODE_STRING_TO_CURVES_ALIGN_X_LEFT.0, 0 as u8);
        assert_eq!(GeometryNodeStringToCurvesAlignXMode::GEO_NODE_STRING_TO_CURVES_ALIGN_X_CENTER.0, 1 as u8);
        assert_eq!(GeometryNodeStringToCurvesAlignXMode::GEO_NODE_STRING_TO_CURVES_ALIGN_X_RIGHT.0, 2 as u8);
        assert_eq!(GeometryNodeStringToCurvesAlignYMode::GEO_NODE_STRING_TO_CURVES_ALIGN_Y_TOP_BASELINE.0, 0 as u8);
        assert_eq!(GeometryNodeStringToCurvesAlignYMode::GEO_NODE_STRING_TO_CURVES_ALIGN_Y_TOP.0, 1 as u8);
        assert_eq!(GeometryNodeStringToCurvesAlignYMode::GEO_NODE_STRING_TO_CURVES_ALIGN_Y_MIDDLE.0, 2 as u8);
        assert_eq!(GeometryNodeStringToCurvesPivotMode::GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_MIDPOINT.0, 0 as u8);
        assert_eq!(GeometryNodeStringToCurvesPivotMode::GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_TOP_LEFT.0, 1 as u8);
        assert_eq!(GeometryNodeStringToCurvesPivotMode::GEO_NODE_STRING_TO_CURVES_PIVOT_MODE_TOP_CENTER.0, 2 as u8);
        assert_eq!(GeometryNodeDeleteGeometryMode::GEO_NODE_DELETE_GEOMETRY_MODE_ALL.0, 0 as i8);
        assert_eq!(GeometryNodeDeleteGeometryMode::GEO_NODE_DELETE_GEOMETRY_MODE_EDGE_FACE.0, 1 as i8);
        assert_eq!(GeometryNodeDeleteGeometryMode::GEO_NODE_DELETE_GEOMETRY_MODE_ONLY_FACE.0, 2 as i8);
        assert_eq!(GeometryNodeScaleElementsMode::GEO_NODE_SCALE_ELEMENTS_UNIFORM.0, 0 as i32);
        assert_eq!(GeometryNodeScaleElementsMode::GEO_NODE_SCALE_ELEMENTS_SINGLE_AXIS.0, 1 as i32);
        assert_eq!(NodeCombSepColorMode::NODE_COMBSEP_COLOR_RGB.0, 0 as i8);
        assert_eq!(NodeCombSepColorMode::NODE_COMBSEP_COLOR_HSV.0, 1 as i8);
        assert_eq!(NodeCombSepColorMode::NODE_COMBSEP_COLOR_HSL.0, 2 as i8);
        assert_eq!(GeometryNodeGizmoColor::GEO_NODE_GIZMO_COLOR_PRIMARY.0, 0 as i32);
        assert_eq!(GeometryNodeGizmoColor::GEO_NODE_GIZMO_COLOR_SECONDARY.0, 1 as i32);
        assert_eq!(GeometryNodeGizmoColor::GEO_NODE_GIZMO_COLOR_X.0, 2 as i32);
        assert_eq!(GeometryNodeLinearGizmoDrawStyle::GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_ARROW.0, 0 as i32);
        assert_eq!(GeometryNodeLinearGizmoDrawStyle::GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_CROSS.0, 1 as i32);
        assert_eq!(GeometryNodeLinearGizmoDrawStyle::GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_BOX.0, 2 as i32);
        assert_eq!(NodeGeometryTransformMode::GEO_NODE_TRANSFORM_MODE_COMPONENTS.0, 0 as i32);
        assert_eq!(NodeGeometryTransformMode::GEO_NODE_TRANSFORM_MODE_MATRIX.0, 1 as i32);
        assert_eq!(NodeGeometryMergeLayersMode::GEO_NODE_MERGE_LAYERS_BY_NAME.0, 0 as i32);
        assert_eq!(NodeGeometryMergeLayersMode::GEO_NODE_MERGE_LAYERS_BY_ID.0, 1 as i32);
        assert_eq!(NodeGeometryGreasePencilStrokeType::GEO_NODE_GREASE_PENCIL_STROKE.0, 0 as i8);
        assert_eq!(NodeGeometryGreasePencilStrokeType::GEO_NODE_GREASE_PENCIL_FILL.0, 1 as i8);
        assert_eq!(NodeGeometryGreasePencilStrokeType::GEO_NODE_GREASE_PENCIL_BOTH.0, 2 as i8);
        assert_eq!(ClosureSocketValueType::None.0, 0 as u8);
        assert_eq!(ClosureSocketValueType::FloatCurve.0, 1 as u8);
        assert_eq!(ClosureSocketValueType::VectorCurves.0, 2 as u8);
        assert_eq!(NodeGeometryRasterizePointsItemType::GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_SCALAR.0, 0 as i32);
        assert_eq!(NodeGeometryRasterizePointsItemType::GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_VECTOR.0, 1 as i32);
        assert_eq!(NodeSocketInterfaceStructureType::Auto.0, 0 as i8);
        assert_eq!(NodeSocketInterfaceStructureType::Single.0, 1 as i8);
        assert_eq!(NodeSocketInterfaceStructureType::Dynamic.0, 2 as i8);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for bNodeStack {
    fn clone(&self) -> Self {
        Self { vec: self.vec.clone(), min: self.min.clone(), max: self.max.clone(), data: None, hasinput: self.hasinput.clone(), hasoutput: self.hasoutput.clone(), datatype: self.datatype.clone(), sockettype: self.sockettype.clone(), is_copy: self.is_copy.clone(), external: self.external.clone(), _pad: self._pad.clone() }
    }
}
impl PartialEq for bNodeStack {
    fn eq(&self, other: &Self) -> bool {
        self.vec == other.vec && self.min == other.min && self.max == other.max && match (&self.data, &other.data) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.hasinput == other.hasinput && self.hasoutput == other.hasoutput && self.datatype == other.datatype && self.sockettype == other.sockettype && self.is_copy == other.is_copy && self.external == other.external && self._pad == other._pad
    }
}
impl Clone for bNodeSocket {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), prop: self.prop.clone(), identifier: self.identifier.clone(), name: self.name.clone(), storage: None, r#type: self.r#type.clone(), flag: self.flag.clone(), limit: self.limit.clone(), in_out: self.in_out.clone(), typeinfo: self.typeinfo.clone(), idname: self.idname.clone(), default_value: None, stack_index: self.stack_index.clone(), display_shape: self.display_shape.clone(), attribute_domain: self.attribute_domain.clone(), _pad: self._pad.clone(), label: self.label.clone(), description: self.description.clone(), default_attribute_name: self.default_attribute_name.clone(), own_index: self.own_index.clone(), to_index: self.to_index.clone(), link: self.link.clone(), ns: self.ns.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for bNodeSocket {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.prop == other.prop && self.identifier == other.identifier && self.name == other.name && match (&self.storage, &other.storage) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.r#type == other.r#type && self.flag == other.flag && self.limit == other.limit && self.in_out == other.in_out && self.typeinfo == other.typeinfo && self.idname == other.idname && match (&self.default_value, &other.default_value) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.stack_index == other.stack_index && self.display_shape == other.display_shape && self.attribute_domain == other.attribute_domain && self._pad == other._pad && self.label == other.label && self.description == other.description && self.default_attribute_name == other.default_attribute_name && self.own_index == other.own_index && self.to_index == other.to_index && self.link == other.link && self.ns == other.ns && self.runtime == other.runtime
    }
}
impl Clone for bNode {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), inputs: self.inputs.clone(), outputs: self.outputs.clone(), name: self.name.clone(), identifier: self.identifier.clone(), flag: self.flag.clone(), idname: self.idname.clone(), typeinfo: self.typeinfo.clone(), type_legacy: self.type_legacy.clone(), ui_order: self.ui_order.clone(), custom1: self.custom1.clone(), custom2: self.custom2.clone(), custom3: self.custom3.clone(), custom4: self.custom4.clone(), warning_propagation: self.warning_propagation.clone(), _pad: self._pad.clone(), id: self.id.clone(), storage: None, prop: self.prop.clone(), system_properties: self.system_properties.clone(), parent: self.parent.clone(), location: self.location.clone(), width: self.width.clone(), height: self.height.clone(), locx_legacy: self.locx_legacy.clone(), locy_legacy: self.locy_legacy.clone(), offsetx_legacy: self.offsetx_legacy.clone(), offsety_legacy: self.offsety_legacy.clone(), label: self.label.clone(), color: self.color.clone(), num_panel_states: self.num_panel_states.clone(), panel_states_array: self.panel_states_array.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for bNode {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.inputs == other.inputs && self.outputs == other.outputs && self.name == other.name && self.identifier == other.identifier && self.flag == other.flag && self.idname == other.idname && self.typeinfo == other.typeinfo && self.type_legacy == other.type_legacy && self.ui_order == other.ui_order && self.custom1 == other.custom1 && self.custom2 == other.custom2 && self.custom3 == other.custom3 && self.custom4 == other.custom4 && self.warning_propagation == other.warning_propagation && self._pad == other._pad && self.id == other.id && match (&self.storage, &other.storage) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.prop == other.prop && self.system_properties == other.system_properties && self.parent == other.parent && self.location == other.location && self.width == other.width && self.height == other.height && self.locx_legacy == other.locx_legacy && self.locy_legacy == other.locy_legacy && self.offsetx_legacy == other.offsetx_legacy && self.offsety_legacy == other.offsety_legacy && self.label == other.label && self.color == other.color && self.num_panel_states == other.num_panel_states && self.panel_states_array == other.panel_states_array && self.runtime == other.runtime
    }
}
impl Clone for NodeScriptDict {
    fn clone(&self) -> Self {
        Self { node: None }
    }
}
impl PartialEq for NodeScriptDict {
    fn eq(&self, other: &Self) -> bool {
        match (&self.node, &other.node) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}

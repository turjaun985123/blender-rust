// Rust port of upstream Blender file `source/blender/blenkernel/intern/node.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//
// Core node-tree data: type registries (tree/node/socket types and
// aliases), nodes, sockets with typed default values, links, and the
// editing operations over them (add/copy/remove, unique names and ids,
// chain/parent iteration, internal relinking, output selection,
// instance keys, static socket-type naming, and the socket-type
// conversion tables). Nodes/sockets are identified by stable ids
// where upstream compares pointers; registries are explicit values
// instead of process globals.
//
// Omissions: blend-file read/write including legacy socket storage and
// forward-compat pixel subtypes; ID foreach/liblink, path foreach and
// working-space colour callbacks; RNA struct registration, asset
// metadata properties and socket declaration updates; node storage
// copy/free callbacks and ID-property copying; depsgraph update
// tagging; localized node groups; experimental-type renaming;
// implicit type conversion when moving socket default values
// (same-type move only); zone-aware backwards chain iteration.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node.cc";
pub const ORIGINAL_LINES: u32 = 6652;
pub const STATUS: &str = "written-partial: blend IO and legacy storage; ID/path/colour foreach; RNA and asset metadata; declaration updates; storage callbacks; depsgraph tagging; localized groups; implicit value conversion; zone chain iteration";

use std::collections::{HashMap, HashSet};

// ---- DNA constants (DNA_node_types.h / BKE_node.hh, verified) ----
pub const SOCK_CUSTOM: i16 = -1;
pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;
pub const SOCK_RGBA: i16 = 2;
pub const SOCK_SHADER: i16 = 3;
pub const SOCK_BOOLEAN: i16 = 4;
pub const SOCK_INT: i16 = 6;
pub const SOCK_STRING: i16 = 7;
pub const SOCK_OBJECT: i16 = 8;
pub const SOCK_IMAGE: i16 = 9;
pub const SOCK_GEOMETRY: i16 = 10;
pub const SOCK_COLLECTION: i16 = 11;
pub const SOCK_TEXTURE: i16 = 12;
pub const SOCK_MATERIAL: i16 = 13;
pub const SOCK_ROTATION: i16 = 14;
pub const SOCK_MENU: i16 = 15;
pub const SOCK_MATRIX: i16 = 16;
pub const SOCK_BUNDLE: i16 = 17;
pub const SOCK_CLOSURE: i16 = 18;
pub const SOCK_FONT: i16 = 19;
pub const SOCK_SCENE: i16 = 20;
pub const SOCK_TEXT_ID: i16 = 21;
pub const SOCK_MASK: i16 = 22;
pub const SOCK_SOUND: i16 = 23;
pub const SOCK_INT_VECTOR: i16 = 24;
pub const SOCK_DYNAMIC: i16 = 25;

pub const SOCK_IN: i16 = 1 << 0;
pub const SOCK_OUT: i16 = 1 << 1;

pub const SOCK_SELECT: i32 = 1 << 0;
pub const SOCK_HIDDEN: i32 = 1 << 1;
pub const SOCK_IS_LINKED: i32 = 1 << 2;
pub const SOCK_UNAVAIL: i32 = 1 << 3;
pub const SOCK_COLLAPSED: i32 = 1 << 6;
pub const SOCK_HIDE_VALUE: i32 = 1 << 7;
pub const SOCK_MULTI_INPUT: i32 = 1 << 11;

pub const NODE_SELECT: i32 = 1 << 0;
pub const NODE_OPTIONS: i32 = 1 << 1;
pub const NODE_PREVIEW: i32 = 1 << 2;
pub const NODE_COLLAPSED: i32 = 1 << 3;
pub const NODE_ACTIVE: i32 = 1 << 4;
pub const NODE_DO_OUTPUT: i32 = 1 << 6;
pub const NODE_TEST: i32 = 1 << 8;
pub const NODE_MUTED: i32 = 1 << 9;
pub const NODE_ACTIVE_TEXTURE: i32 = 1 << 14;
pub const NODE_CUSTOM_COLOR: i32 = 1 << 15;
pub const NODE_INIT: i32 = 1 << 16;
pub const NODE_ACTIVE_PAINT_CANVAS: i32 = 1 << 19;

pub const NODE_LINK_INSERT_TARGET: i32 = 1 << 0;
pub const NODE_LINK_VALID: i32 = 1 << 1;
pub const NODE_LINK_TEST: i32 = 1 << 2;
pub const NODE_LINK_TEMP_HIGHLIGHT: i32 = 1 << 3;
pub const NODE_LINK_MUTED: i32 = 1 << 4;
pub const NODE_LINK_INSERT_TARGET_INVALID: i32 = 1 << 5;

pub const NTREE_UNDEFINED: i32 = -2;
pub const NTREE_CUSTOM: i32 = -1;
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;

pub const NODE_UNDEFINED: i16 = -2;
pub const NODE_CUSTOM: i16 = -1;

pub const NODE_CLASS_INPUT: i16 = 0;
pub const NODE_CLASS_OUTPUT: i16 = 1;
pub const NODE_CLASS_OP_COLOR: i16 = 3;
pub const NODE_CLASS_OP_VECTOR: i16 = 4;
pub const NODE_CLASS_OP_FILTER: i16 = 5;
pub const NODE_CLASS_GROUP: i16 = 6;
pub const NODE_CLASS_CONVERTER: i16 = 8;
pub const NODE_CLASS_MATTE: i16 = 9;
pub const NODE_CLASS_DISTORT: i16 = 10;
pub const NODE_CLASS_PATTERN: i16 = 12;
pub const NODE_CLASS_TEXTURE: i16 = 13;
pub const NODE_CLASS_SCRIPT: i16 = 32;
pub const NODE_CLASS_INTERFACE: i16 = 33;
pub const NODE_CLASS_SHADER: i16 = 40;
pub const NODE_CLASS_GEOMETRY: i16 = 41;
pub const NODE_CLASS_ATTRIBUTE: i16 = 42;
pub const NODE_CLASS_LAYOUT: i16 = 100;

pub const NODE_VIEWER_SHORTCUT_NONE: i32 = 0;
pub const NODE_UPDATE_ID: i32 = 1;

// Property subtypes (RNA_types.hh, verified; unit bits in high half).
pub const PROP_NONE: i32 = 0;
pub const PROP_FILEPATH: i32 = 1;
pub const PROP_PIXEL: i32 = 12;
pub const PROP_UNSIGNED: i32 = 13;
pub const PROP_PERCENTAGE: i32 = 14;
pub const PROP_FACTOR: i32 = 15;
pub const PROP_ANGLE: i32 = 16 | (5 << 16);
pub const PROP_TIME: i32 = 17 | (6 << 16);
pub const PROP_TIME_ABSOLUTE: i32 = 17 | (7 << 16);
pub const PROP_DISTANCE: i32 = 18 | (1 << 16);
pub const PROP_TRANSLATION: i32 = 21 | (1 << 16);
pub const PROP_DIRECTION: i32 = 22;
pub const PROP_VELOCITY: i32 = 23 | (8 << 16);
pub const PROP_ACCELERATION: i32 = 24 | (9 << 16);
pub const PROP_EULER: i32 = 26 | (5 << 16);
pub const PROP_XYZ: i32 = 29;
pub const PROP_WAVELENGTH: i32 = 44 | (13 << 16);
pub const PROP_COLOR_TEMPERATURE: i32 = 45 | (14 << 16);
pub const PROP_FREQUENCY: i32 = 46 | (15 << 16);
pub const PROP_MASS: i32 = 49 | (4 << 16);
pub const PROP_WAVELENGTH_UM: i32 = 50 | (16 << 16);

static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Make `name` unique against `taken` with a numeric suffix.
pub fn uniquename(name: &str, taken: &[String], delim: char) -> String {
    if !taken.iter().any(|t| t == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = if delim == '.' {
            format!("{name}.{i:03}")
        } else {
            format!("{name}{delim}{i}")
        };
        if !taken.iter().any(|t| t == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

// ---- Socket default values ----

/// Typed socket default value. ID-valued sockets store the referenced
/// data-block id; menu/closure carry their runtime payloads inline.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Float { value: f32, subtype: i32, min: f32, max: f32 },
    Int { value: i32, subtype: i32, min: i32, max: i32 },
    Boolean(bool),
    Vector { value: [f32; 4], dimensions: i32, subtype: i32, min: f32, max: f32 },
    IntVector { value: [i32; 4], dimensions: i32, subtype: i32, min: i32, max: i32 },
    Rgba([f32; 4]),
    Rotation([f32; 3]),
    Str { value: String, subtype: i32 },
    Id { datatype: i16, id: Option<u64> },
    Menu { value: i32, enum_items: Option<Vec<i32>>, runtime_flag: u8 },
    Closure { kind: i32, has_curve_mapping: bool, has_color_ramp: bool },
}

const ID_DATATYPES: [i16; 10] = [
    SOCK_OBJECT, SOCK_IMAGE, SOCK_COLLECTION, SOCK_TEXTURE, SOCK_MATERIAL, SOCK_FONT,
    SOCK_SCENE, SOCK_TEXT_ID, SOCK_MASK, SOCK_SOUND,
];

pub fn socket_type_is_id(datatype: i16) -> bool {
    ID_DATATYPES.contains(&datatype)
}

/// Fresh default value for a datatype (upstream `socket_value_new` +
/// per-type init). Types without storage yield `None`.
pub fn socket_value_new(datatype: i16, subtype: i32) -> Option<SocketValue> {
    Some(match datatype {
        SOCK_FLOAT => SocketValue::Float {
            value: 0.0,
            subtype,
            min: f32::MIN,
            max: f32::MAX,
        },
        SOCK_INT => SocketValue::Int { value: 0, subtype, min: i32::MIN, max: i32::MAX },
        SOCK_BOOLEAN => SocketValue::Boolean(false),
        SOCK_VECTOR => SocketValue::Vector {
            value: [0.0; 4],
            dimensions: 3,
            subtype,
            min: f32::MIN,
            max: f32::MAX,
        },
        SOCK_INT_VECTOR => SocketValue::IntVector {
            value: [0; 4],
            dimensions: 3,
            subtype,
            min: i32::MIN,
            max: i32::MAX,
        },
        SOCK_RGBA => SocketValue::Rgba([0.0, 0.0, 0.0, 1.0]),
        SOCK_ROTATION => SocketValue::Rotation([0.0; 3]),
        SOCK_STRING => SocketValue::Str { value: String::new(), subtype },
        SOCK_MENU => SocketValue::Menu { value: -1, enum_items: None, runtime_flag: 0 },
        SOCK_CLOSURE => SocketValue::Closure {
            kind: 0,
            has_curve_mapping: false,
            has_color_ramp: false,
        },
        t if socket_type_is_id(t) => SocketValue::Id { datatype: t, id: None },
        _ => return None,
    })
}

impl SocketValue {
    pub fn datatype(&self) -> i16 {
        match self {
            SocketValue::Float { .. } => SOCK_FLOAT,
            SocketValue::Int { .. } => SOCK_INT,
            SocketValue::Boolean(_) => SOCK_BOOLEAN,
            SocketValue::Vector { .. } => SOCK_VECTOR,
            SocketValue::IntVector { .. } => SOCK_INT_VECTOR,
            SocketValue::Rgba(_) => SOCK_RGBA,
            SocketValue::Rotation(_) => SOCK_ROTATION,
            SocketValue::Str { .. } => SOCK_STRING,
            SocketValue::Id { datatype, .. } => *datatype,
            SocketValue::Menu { .. } => SOCK_MENU,
            SocketValue::Closure { .. } => SOCK_CLOSURE,
        }
    }

    /// Referenced data-block id, for ID-valued sockets.
    pub fn id_ref(&self) -> Option<u64> {
        match self {
            SocketValue::Id { id, .. } => *id,
            _ => None,
        }
    }

    pub fn set_subtype(&mut self, subtype: i32) {
        match self {
            SocketValue::Float { subtype: s, .. }
            | SocketValue::Int { subtype: s, .. }
            | SocketValue::Vector { subtype: s, .. }
            | SocketValue::Str { subtype: s, .. } => *s = subtype,
            _ => {}
        }
    }
}

fn hash_combine(seed: u64, value: u64) -> u64 {
    // FNV-1a style mixing; upstream uses its own default hash, so hash
    // values are not expected to match across implementations.
    let mut hash = seed ^ value;
    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    hash ^ (hash >> 32)
}

fn hash_f32s(values: &[f32]) -> u64 {
    let mut hash = values.len() as u64;
    for v in values {
        hash = hash_combine(hash, u64::from(v.to_bits()));
    }
    hash
}

/// Hash of a socket's default value (upstream
/// `socket_default_value_hash`): type plus evaluation-relevant fields.
pub fn socket_default_value_hash(datatype: i16, value: Option<&SocketValue>) -> u64 {
    let Some(value) = value else {
        return hash_combine(datatype as u64, 0);
    };
    let value_hash = match value {
        SocketValue::Float { value, .. } => u64::from(value.to_bits()),
        SocketValue::Int { value, .. } => *value as u64,
        SocketValue::Boolean(b) => u64::from(*b),
        SocketValue::Rgba(v) => hash_f32s(v),
        SocketValue::Rotation(v) => hash_f32s(v),
        SocketValue::Vector { value, dimensions, .. } => {
            hash_f32s(&value[..(*dimensions).clamp(0, 4) as usize])
        }
        SocketValue::IntVector { value, dimensions, .. } => {
            let mut hash = *dimensions as u64;
            for v in &value[..(*dimensions).clamp(0, 4) as usize] {
                hash = hash_combine(hash, *v as u64);
            }
            hash
        }
        SocketValue::Str { value, .. } => {
            value.bytes().fold(0u64, |h, b| hash_combine(h, u64::from(b)))
        }
        SocketValue::Menu { value, .. } => *value as u64,
        SocketValue::Id { id, .. } => id.unwrap_or(0),
        SocketValue::Closure { .. } => 0,
    };
    hash_combine(hash_combine(datatype as u64, 1), value_hash)
}

/// Equality of default values, ignoring UI-only fields (subtype,
/// min/max) and runtime data, as upstream.
pub fn socket_default_value_equal(
    type_a: i16,
    a: Option<&SocketValue>,
    type_b: i16,
    b: Option<&SocketValue>,
) -> bool {
    if type_a != type_b {
        return false;
    }
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => match (a, b) {
            (SocketValue::Float { value: x, .. }, SocketValue::Float { value: y, .. }) => x == y,
            (SocketValue::Int { value: x, .. }, SocketValue::Int { value: y, .. }) => x == y,
            (SocketValue::Boolean(x), SocketValue::Boolean(y)) => x == y,
            (SocketValue::Rgba(x), SocketValue::Rgba(y)) => x == y,
            (SocketValue::Rotation(x), SocketValue::Rotation(y)) => x == y,
            (
                SocketValue::Vector { value: x, dimensions: dx, .. },
                SocketValue::Vector { value: y, dimensions: dy, .. },
            ) => dx == dy && x[..*dx as usize] == y[..*dy as usize],
            (
                SocketValue::IntVector { value: x, dimensions: dx, .. },
                SocketValue::IntVector { value: y, dimensions: dy, .. },
            ) => dx == dy && x[..*dx as usize] == y[..*dy as usize],
            (SocketValue::Str { value: x, .. }, SocketValue::Str { value: y, .. }) => x == y,
            (SocketValue::Menu { value: x, .. }, SocketValue::Menu { value: y, .. }) => x == y,
            (SocketValue::Id { id: x, .. }, SocketValue::Id { id: y, .. }) => x == y,
            _ => false,
        },
        _ => false,
    }
}

// ---- Sockets, nodes, links, trees ----

#[derive(Clone, Debug, PartialEq)]
pub struct NodeSocket {
    pub id: u64,
    pub identifier: String,
    pub name: String,
    pub label: String,
    pub idname: String,
    pub datatype: i16,
    pub in_out: i16,
    pub flag: i32,
    pub limit: i32,
    pub default_value: Option<SocketValue>,
    pub default_attribute_name: Option<String>,
    pub short_label: Option<String>,
    pub translation_context: Option<String>,
    /// Label supplied by a socket declaration, when one exists.
    pub declaration_label: Option<String>,
    pub has_declaration: bool,
}

impl NodeSocket {
    pub fn is_input(&self) -> bool {
        self.in_out == SOCK_IN
    }
    pub fn is_output(&self) -> bool {
        self.in_out == SOCK_OUT
    }
    pub fn is_available(&self) -> bool {
        self.flag & SOCK_UNAVAIL == 0
    }
    pub fn is_visible(&self) -> bool {
        self.flag & SOCK_HIDDEN == 0 && self.is_available()
    }
    pub fn is_multi_input(&self) -> bool {
        self.flag & SOCK_MULTI_INPUT != 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: u64,
    /// Stable per-tree identifier (`bNode::identifier`).
    pub identifier: i32,
    pub name: String,
    pub label: String,
    pub idname: String,
    pub type_legacy: i16,
    pub nclass: i16,
    pub flag: i32,
    pub custom: [i32; 4],
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub parent: Option<u64>,
    pub inputs: Vec<NodeSocket>,
    pub outputs: Vec<NodeSocket>,
    /// Referenced data-block (group tree, image, object, ...).
    pub id_ref: Option<u64>,
    /// Name of the storage struct, when the node type has storage.
    pub storage_name: Option<String>,
    pub has_storage: bool,
    /// (input socket id, output socket id) pairs for muted-node relink.
    pub internal_links: Vec<(u64, u64)>,
    pub ui_order: i32,
    pub draw_bounds: [f32; 4],
    pub update_flag: i32,
    pub is_frame: bool,
    pub is_reroute: bool,
    pub is_group: bool,
    pub is_group_input: bool,
    pub is_group_output: bool,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            id: next_id(),
            identifier: 0,
            name: String::new(),
            label: String::new(),
            idname: String::new(),
            type_legacy: NODE_UNDEFINED,
            nclass: NODE_CLASS_CONVERTER,
            flag: 0,
            custom: [0; 4],
            location: [0.0; 2],
            width: 140.0,
            height: 100.0,
            parent: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            id_ref: None,
            storage_name: None,
            has_storage: false,
            internal_links: Vec::new(),
            ui_order: 0,
            draw_bounds: [0.0; 4],
            update_flag: 0,
            is_frame: false,
            is_reroute: false,
            is_group: false,
            is_group_input: false,
            is_group_output: false,
        }
    }
}

impl Node {
    pub fn is_selected(&self) -> bool {
        self.flag & NODE_SELECT != 0
    }
    pub fn sockets(&self, in_out: i16) -> &[NodeSocket] {
        if in_out == SOCK_IN { &self.inputs } else { &self.outputs }
    }
    pub fn sockets_mut(&mut self, in_out: i16) -> &mut Vec<NodeSocket> {
        if in_out == SOCK_IN { &mut self.inputs } else { &mut self.outputs }
    }
    pub fn find_socket(&self, socket_id: u64) -> Option<&NodeSocket> {
        self.inputs.iter().chain(self.outputs.iter()).find(|s| s.id == socket_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeLink {
    pub from_node: u64,
    pub from_sock: u64,
    pub to_node: u64,
    pub to_sock: u64,
    pub flag: i32,
    pub multi_input_sort_id: i32,
}

impl NodeLink {
    pub fn is_muted(&self) -> bool {
        self.flag & NODE_LINK_MUTED != 0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InterfaceSocket {
    pub identifier: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeTree {
    pub name: String,
    pub idname: String,
    pub tree_type: i32,
    pub nodes: Vec<Node>,
    pub links: Vec<NodeLink>,
    pub interface_inputs: Vec<InterfaceSocket>,
    pub interface_outputs: Vec<InterfaceSocket>,
    pub next_node_identifier_seed: u64,
    pub owner_id: Option<u64>,
    pub embedded: bool,
}

impl Default for NodeTree {
    fn default() -> Self {
        Self {
            name: String::new(),
            idname: String::new(),
            tree_type: NTREE_UNDEFINED,
            nodes: Vec::new(),
            links: Vec::new(),
            interface_inputs: Vec::new(),
            interface_outputs: Vec::new(),
            next_node_identifier_seed: 1,
            owner_id: None,
            embedded: false,
        }
    }
}

impl NodeTree {
    pub fn new(name: &str, idname: &str) -> Self {
        Self { name: name.to_string(), idname: idname.to_string(), ..Self::default() }
    }

    pub fn node(&self, node_id: u64) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == node_id)
    }
    pub fn node_mut(&mut self, node_id: u64) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == node_id)
    }
    pub fn socket(&self, socket_id: u64) -> Option<&NodeSocket> {
        self.nodes.iter().find_map(|n| n.find_socket(socket_id))
    }
    pub fn socket_mut(&mut self, socket_id: u64) -> Option<&mut NodeSocket> {
        self.nodes.iter_mut().find_map(|n| {
            n.inputs
                .iter_mut()
                .chain(n.outputs.iter_mut())
                .find(|s| s.id == socket_id)
        })
    }
    /// Owning node of a socket (upstream `node_find_node`).
    pub fn find_node_of_socket(&self, socket_id: u64) -> Option<u64> {
        self.nodes
            .iter()
            .find(|n| n.find_socket(socket_id).is_some())
            .map(|n| n.id)
    }
}

// ---- Type registry ----

#[derive(Clone, Debug, PartialEq)]
pub struct NodeTreeType {
    pub idname: String,
    pub tree_type: i32,
    /// Datatypes accepted by this tree type; `None` accepts all.
    pub valid_socket_types: Option<Vec<i16>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeType {
    pub idname: String,
    pub ui_name: String,
    pub ui_description: String,
    pub type_legacy: i16,
    pub nclass: i16,
    pub default_width: f32,
    pub height: f32,
    pub minheight: f32,
    pub maxheight: f32,
    pub enum_name_legacy: String,
    pub storage_name: Option<String>,
    /// Tree types this node may be added to; empty means any.
    pub poll_tree_types: Vec<i32>,
    pub is_frame: bool,
    pub is_reroute: bool,
    pub is_group: bool,
    pub is_group_input: bool,
    pub is_group_output: bool,
    /// Socket templates applied when a node of this type is created.
    pub input_templates: Vec<SocketTemplate>,
    pub output_templates: Vec<SocketTemplate>,
}

impl Default for NodeType {
    fn default() -> Self {
        Self {
            idname: String::new(),
            ui_name: String::new(),
            ui_description: String::new(),
            type_legacy: NODE_UNDEFINED,
            nclass: NODE_CLASS_CONVERTER,
            default_width: 140.0,
            height: 100.0,
            minheight: 30.0,
            maxheight: f32::MAX,
            enum_name_legacy: String::new(),
            storage_name: None,
            poll_tree_types: Vec::new(),
            is_frame: false,
            is_reroute: false,
            is_group: false,
            is_group_input: false,
            is_group_output: false,
            input_templates: Vec::new(),
            output_templates: Vec::new(),
        }
    }
}

impl NodeType {
    pub fn poll(&self, tree: &NodeTree) -> bool {
        self.poll_tree_types.is_empty() || self.poll_tree_types.contains(&tree.tree_type)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketTemplate {
    pub datatype: i16,
    pub subtype: i32,
    pub name: String,
    pub identifier: String,
}

impl SocketTemplate {
    pub fn new(datatype: i16, name: &str) -> Self {
        Self {
            datatype,
            subtype: PROP_NONE,
            name: name.to_string(),
            identifier: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeSocketType {
    pub idname: String,
    pub label: String,
    pub datatype: i16,
    pub subtype: i32,
    pub is_standard: bool,
    pub use_link_limits_of_type: bool,
    pub input_link_limit: i32,
    pub output_link_limit: i32,
    pub base_cpp_type_name: Option<String>,
}

impl Default for NodeSocketType {
    fn default() -> Self {
        Self {
            idname: String::new(),
            label: String::new(),
            datatype: SOCK_CUSTOM,
            subtype: PROP_NONE,
            is_standard: false,
            use_link_limits_of_type: false,
            input_link_limit: 1,
            output_link_limit: 0xFFF,
            base_cpp_type_name: None,
        }
    }
}

/// The three type registries plus node-type aliases. Upstream these
/// are process globals; here they are one explicit value.
#[derive(Clone, Debug, Default)]
pub struct NodeRegistry {
    pub tree_types: Vec<NodeTreeType>,
    pub node_types: Vec<NodeType>,
    pub socket_types: Vec<NodeSocketType>,
    pub aliases: HashMap<String, String>,
    next_legacy_type: i32,
}

impl NodeRegistry {
    pub fn new() -> Self {
        Self { next_legacy_type: 10_000, ..Self::default() }
    }

    pub fn tree_type_add(&mut self, tree_type: NodeTreeType) {
        if let Some(existing) = self.tree_types.iter_mut().find(|t| t.idname == tree_type.idname) {
            *existing = tree_type;
        } else {
            self.tree_types.push(tree_type);
        }
    }

    pub fn tree_type_find(&self, idname: &str) -> Option<&NodeTreeType> {
        self.tree_types.iter().find(|t| t.idname == idname)
    }

    pub fn tree_type_find_builtin(&self, tree_type: i32) -> Option<&NodeTreeType> {
        self.tree_types.iter().find(|t| t.tree_type == tree_type)
    }

    pub fn tree_type_free_link(&mut self, idname: &str) {
        self.tree_types.retain(|t| t.idname != idname);
    }

    pub fn register_node_type(&mut self, mut node_type: NodeType) {
        debug_assert!(!node_type.idname.is_empty());
        if node_type.enum_name_legacy.is_empty() {
            node_type.enum_name_legacy = node_type.idname.clone();
        }
        if let Some(existing) = self.node_types.iter_mut().find(|t| t.idname == node_type.idname) {
            *existing = node_type;
        } else {
            self.node_types.push(node_type);
        }
    }

    pub fn unregister_node_type(&mut self, idname: &str) {
        self.node_types.retain(|t| t.idname != idname);
    }

    pub fn node_type_find(&self, idname: &str) -> Option<&NodeType> {
        self.node_types.iter().find(|t| t.idname == idname)
    }

    pub fn register_alias(&mut self, node_type_idname: &str, alias: &str) {
        self.aliases.insert(alias.to_string(), node_type_idname.to_string());
    }

    /// Resolve an alias to its idname; unknown names pass through.
    pub fn node_type_find_alias<'a>(&'a self, alias: &'a str) -> &'a str {
        self.aliases.get(alias).map_or(alias, String::as_str)
    }

    pub fn register_socket_type(&mut self, socket_type: NodeSocketType) {
        if let Some(existing) =
            self.socket_types.iter_mut().find(|t| t.idname == socket_type.idname)
        {
            *existing = socket_type;
        } else {
            self.socket_types.push(socket_type);
        }
    }

    pub fn unregister_socket_type(&mut self, idname: &str) {
        self.socket_types.retain(|t| t.idname != idname);
    }

    pub fn socket_type_find(&self, idname: &str) -> Option<&NodeSocketType> {
        self.socket_types.iter().find(|t| t.idname == idname)
    }

    pub fn socket_type_find_static(&self, datatype: i16, subtype: i32) -> Option<&NodeSocketType> {
        let idname = node_static_socket_type(datatype, subtype, None)?;
        self.socket_type_find(&idname)
    }

    /// Clear every registry (upstream `node_system_exit`).
    pub fn system_exit(&mut self) {
        self.aliases.clear();
        self.node_types.clear();
        self.socket_types.clear();
        self.tree_types.clear();
    }

    fn next_auto_legacy_type(&mut self) -> i16 {
        let value = self.next_legacy_type;
        self.next_legacy_type += 1;
        value.min(i32::from(i16::MAX)) as i16
    }

    /// Initialise a built-in node type (upstream `node_type_base`):
    /// converter class, default height range, auto legacy type.
    pub fn node_type_base(&mut self, idname: &str, legacy_type: Option<i16>) -> NodeType {
        NodeType {
            idname: idname.to_string(),
            type_legacy: legacy_type.unwrap_or_else(|| self.next_auto_legacy_type()),
            nclass: NODE_CLASS_CONVERTER,
            height: 100.0,
            minheight: 30.0,
            maxheight: f32::MAX,
            ..NodeType::default()
        }
    }

    /// Initialise a custom (Python-registered) node type.
    pub fn node_type_base_custom(
        &self,
        idname: &str,
        name: &str,
        enum_name: &str,
        nclass: i16,
    ) -> NodeType {
        NodeType {
            idname: idname.to_string(),
            ui_name: name.to_string(),
            type_legacy: NODE_CUSTOM,
            nclass,
            enum_name_legacy: enum_name.to_string(),
            height: 100.0,
            minheight: 30.0,
            maxheight: f32::MAX,
            ..NodeType::default()
        }
    }
}

pub fn node_tree_is_registered(registry: &NodeRegistry, tree: &NodeTree) -> bool {
    registry.tree_type_find(&tree.idname).is_some()
}

pub fn node_socket_is_registered(registry: &NodeRegistry, socket: &NodeSocket) -> bool {
    registry.socket_type_find(&socket.idname).is_some()
}

pub fn node_is_static_socket_type(socket_type: &NodeSocketType) -> bool {
    socket_type.is_standard
}

/// Display label of a socket type, falling back to its idname.
pub fn node_socket_type_label(socket_type: &NodeSocketType) -> &str {
    if socket_type.label.is_empty() {
        &socket_type.idname
    } else {
        &socket_type.label
    }
}

/// Give socket templates unique identifiers derived from their names
/// (upstream `node_type_socket_templates`).
pub fn node_type_socket_templates(node_type: &mut NodeType) {
    for templates in [&mut node_type.input_templates, &mut node_type.output_templates] {
        for template in templates.iter_mut() {
            template.identifier = template.name.clone();
        }
        for i in 0..templates.len() {
            let taken: Vec<String> = templates
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, t)| t.identifier.clone())
                .collect();
            templates[i].identifier =
                uniquename(&templates[i].identifier.clone(), &taken, '_');
        }
    }
}

pub fn node_type_storage(node_type: &mut NodeType, storage_name: Option<&str>) {
    node_type.storage_name = storage_name.map(str::to_string);
}

// ---- Static socket type naming ----

fn float_subtype_suffix(subtype: i32) -> &'static str {
    match subtype {
        PROP_UNSIGNED => "FloatUnsigned",
        PROP_PERCENTAGE => "FloatPercentage",
        PROP_FACTOR => "FloatFactor",
        PROP_MASS => "FloatMass",
        PROP_ANGLE => "FloatAngle",
        PROP_TIME => "FloatTime",
        PROP_TIME_ABSOLUTE => "FloatTimeAbsolute",
        PROP_DISTANCE => "FloatDistance",
        PROP_WAVELENGTH => "FloatWavelength",
        PROP_COLOR_TEMPERATURE => "FloatColorTemperature",
        PROP_FREQUENCY => "FloatFrequency",
        PROP_PIXEL => "FloatPixel",
        PROP_WAVELENGTH_UM => "FloatWavelengthUm",
        _ => "Float",
    }
}

fn int_subtype_suffix(subtype: i32) -> &'static str {
    match subtype {
        PROP_UNSIGNED => "IntUnsigned",
        PROP_PERCENTAGE => "IntPercentage",
        PROP_FACTOR => "IntFactor",
        PROP_PIXEL => "IntPixel",
        _ => "Int",
    }
}

fn vector_subtype_name(subtype: i32) -> &'static str {
    match subtype {
        PROP_FACTOR => "VectorFactor",
        PROP_PERCENTAGE => "VectorPercentage",
        PROP_TRANSLATION => "VectorTranslation",
        PROP_DIRECTION => "VectorDirection",
        PROP_VELOCITY => "VectorVelocity",
        PROP_ACCELERATION => "VectorAcceleration",
        PROP_EULER => "VectorEuler",
        PROP_XYZ => "VectorXYZ",
        PROP_PIXEL => "VectorPixel",
        _ => "Vector",
    }
}

fn int_vector_subtype_name(subtype: i32) -> &'static str {
    match subtype {
        PROP_UNSIGNED => "IntVectorUnsigned",
        PROP_FACTOR => "IntVectorFactor",
        PROP_PERCENTAGE => "IntVectorPercentage",
        PROP_PIXEL => "IntVectorPixel",
        _ => "IntVector",
    }
}

fn static_socket_suffix(datatype: i16, subtype: i32, dimensions: Option<i32>) -> Option<String> {
    Some(match datatype {
        SOCK_FLOAT => float_subtype_suffix(subtype).to_string(),
        SOCK_INT => int_subtype_suffix(subtype).to_string(),
        SOCK_BOOLEAN => "Bool".to_string(),
        SOCK_ROTATION => "Rotation".to_string(),
        SOCK_MATRIX => "Matrix".to_string(),
        SOCK_VECTOR => {
            let base = vector_subtype_name(subtype);
            match dimensions {
                None | Some(3) => base.to_string(),
                Some(2) => format!("{base}2D"),
                Some(4) => format!("{base}4D"),
                _ => "Vector".to_string(),
            }
        }
        SOCK_INT_VECTOR => {
            let base = int_vector_subtype_name(subtype);
            match dimensions {
                None | Some(3) => format!("{base}3D"),
                Some(2) => format!("{base}2D"),
                _ => "IntVector3D".to_string(),
            }
        }
        SOCK_RGBA => "Color".to_string(),
        SOCK_STRING => {
            if subtype == PROP_FILEPATH {
                "StringFilePath".to_string()
            } else {
                "String".to_string()
            }
        }
        SOCK_SHADER => "Shader".to_string(),
        SOCK_OBJECT => "Object".to_string(),
        SOCK_IMAGE => "Image".to_string(),
        SOCK_GEOMETRY => "Geometry".to_string(),
        SOCK_COLLECTION => "Collection".to_string(),
        SOCK_TEXTURE => "Texture".to_string(),
        SOCK_MATERIAL => "Material".to_string(),
        SOCK_FONT => "Font".to_string(),
        SOCK_SCENE => "Scene".to_string(),
        SOCK_TEXT_ID => "Text".to_string(),
        SOCK_MASK => "Mask".to_string(),
        SOCK_SOUND => "Sound".to_string(),
        SOCK_MENU => "Menu".to_string(),
        SOCK_BUNDLE => "Bundle".to_string(),
        SOCK_CLOSURE => "Closure".to_string(),
        SOCK_DYNAMIC => "Dynamic".to_string(),
        _ => return None,
    })
}

/// Idname of the built-in socket type for a datatype/subtype pair.
pub fn node_static_socket_type(
    datatype: i16,
    subtype: i32,
    dimensions: Option<i32>,
) -> Option<String> {
    static_socket_suffix(datatype, subtype, dimensions).map(|s| format!("NodeSocket{s}"))
}

/// Idname of the tree-interface socket type for a datatype/subtype pair.
pub fn node_static_socket_interface_type(
    datatype: i16,
    subtype: i32,
    dimensions: Option<i32>,
) -> Option<String> {
    static_socket_suffix(datatype, subtype, dimensions)
        .map(|s| format!("NodeTreeInterfaceSocket{s}"))
}

pub fn node_static_socket_label(datatype: i16) -> Option<&'static str> {
    Some(match datatype {
        SOCK_FLOAT => "Float",
        SOCK_INT => "Integer",
        SOCK_BOOLEAN => "Boolean",
        SOCK_ROTATION => "Rotation",
        SOCK_MATRIX => "Matrix",
        SOCK_VECTOR => "Vector",
        SOCK_RGBA => "Color",
        SOCK_STRING => "String",
        SOCK_SHADER => "Shader",
        SOCK_OBJECT => "Object",
        SOCK_IMAGE => "Image",
        SOCK_GEOMETRY => "Geometry",
        SOCK_COLLECTION => "Collection",
        SOCK_TEXTURE => "Texture",
        SOCK_MATERIAL => "Material",
        SOCK_FONT => "Font",
        SOCK_SCENE => "Scene",
        SOCK_TEXT_ID => "Text",
        SOCK_MASK => "Mask",
        SOCK_SOUND => "Sound",
        SOCK_MENU => "Menu",
        SOCK_BUNDLE => "Bundle",
        SOCK_CLOSURE => "Closure",
        SOCK_INT_VECTOR => "Integer Vector",
        SOCK_DYNAMIC => "Dynamic",
        _ => return None,
    })
}

// ---- Adding sockets and nodes ----

fn make_socket(
    existing: &[NodeSocket],
    in_out: i16,
    idname: &str,
    identifier: &str,
    name: &str,
) -> NodeSocket {
    let seed = if identifier.is_empty() { name } else { identifier };
    let taken: Vec<String> = existing.iter().map(|s| s.identifier.clone()).collect();
    NodeSocket {
        id: next_id(),
        identifier: uniquename(seed, &taken, '_'),
        name: name.to_string(),
        label: String::new(),
        idname: idname.to_string(),
        datatype: SOCK_CUSTOM,
        in_out,
        flag: SOCK_COLLAPSED,
        limit: if in_out == SOCK_IN { 1 } else { 0xFFF },
        default_value: None,
        default_attribute_name: None,
        short_label: None,
        translation_context: None,
        declaration_label: None,
        has_declaration: false,
    }
}

/// Add a socket of a registered type to a node; returns its id.
pub fn node_add_socket(
    registry: &NodeRegistry,
    node: &mut Node,
    in_out: i16,
    idname: &str,
    identifier: &str,
    name: &str,
) -> u64 {
    let socket_type = registry.socket_type_find(idname);
    let mut socket = make_socket(node.sockets(in_out), in_out, idname, identifier, name);
    if let Some(socket_type) = socket_type {
        socket.datatype = socket_type.datatype;
        socket.default_value = socket_value_new(socket_type.datatype, socket_type.subtype);
    }
    let id = socket.id;
    node.sockets_mut(in_out).push(socket);
    id
}

/// Add a socket by static datatype/subtype; `None` for unknown types.
pub fn node_add_static_socket(
    registry: &NodeRegistry,
    node: &mut Node,
    in_out: i16,
    datatype: i16,
    subtype: i32,
    identifier: &str,
    name: &str,
) -> Option<u64> {
    let idname = node_static_socket_type(datatype, subtype, None)?;
    let id = node_add_socket(registry, node, in_out, &idname, identifier, name);
    if let Some(socket) = node.sockets_mut(in_out).iter_mut().find(|s| s.id == id) {
        socket.datatype = datatype;
        if socket.default_value.is_none() {
            socket.default_value = socket_value_new(datatype, subtype);
        }
    }
    Some(id)
}

/// Change a socket's type, reallocating its default value only when
/// the datatype changes (otherwise just the subtype is updated).
pub fn node_modify_socket_type(
    registry: &NodeRegistry,
    socket: &mut NodeSocket,
    idname: &str,
) -> bool {
    let Some(socket_type) = registry.socket_type_find(idname) else {
        return false;
    };
    let (datatype, subtype) = (socket_type.datatype, socket_type.subtype);
    if socket.default_value.is_some() {
        if socket.datatype != datatype {
            socket.default_value = socket_value_new(datatype, subtype);
        } else if let Some(value) = &mut socket.default_value {
            value.set_subtype(subtype);
        }
    }
    socket.idname = idname.to_string();
    socket.datatype = datatype;
    true
}

pub fn node_modify_socket_type_static(
    registry: &NodeRegistry,
    socket: &mut NodeSocket,
    datatype: i16,
    subtype: i32,
) -> bool {
    match node_static_socket_type(datatype, subtype, None) {
        Some(idname) => node_modify_socket_type(registry, socket, &idname),
        None => false,
    }
}

/// Remove a socket and every link touching it.
pub fn node_remove_socket(tree: &mut NodeTree, node_id: u64, socket_id: u64) {
    tree.links.retain(|l| l.from_sock != socket_id && l.to_sock != socket_id);
    if let Some(node) = tree.node_mut(node_id) {
        node.inputs.retain(|s| s.id != socket_id);
        node.outputs.retain(|s| s.id != socket_id);
    }
}

/// Find a socket by identifier on one side of a node.
pub fn node_find_socket<'a>(node: &'a Node, in_out: i16, identifier: &str) -> Option<&'a NodeSocket> {
    node.sockets(in_out).iter().find(|s| s.identifier == identifier)
}

/// Find an available socket by name on one side of a node.
pub fn node_find_enabled_socket<'a>(
    node: &'a Node,
    in_out: i16,
    name: &str,
) -> Option<&'a NodeSocket> {
    node.sockets(in_out).iter().find(|s| s.is_available() && s.name == name)
}

pub fn node_find_node_by_name<'a>(tree: &'a NodeTree, name: &str) -> Option<&'a Node> {
    tree.nodes.iter().find(|n| n.name == name)
}

pub fn node_find_interface_input_by_identifier<'a>(
    tree: &'a NodeTree,
    identifier: &str,
) -> Option<&'a InterfaceSocket> {
    tree.interface_inputs.iter().find(|s| s.identifier == identifier)
}

pub fn node_find_interface_output_by_identifier<'a>(
    tree: &'a NodeTree,
    identifier: &str,
) -> Option<&'a InterfaceSocket> {
    tree.interface_outputs.iter().find(|s| s.identifier == identifier)
}

/// Make a node's name unique within the tree.
pub fn node_unique_name(tree: &NodeTree, node: &mut Node) {
    if node.name.is_empty() {
        node.name = "Node".to_string();
    }
    let taken: Vec<String> = tree
        .nodes
        .iter()
        .filter(|n| n.id != node.id)
        .map(|n| n.name.clone())
        .collect();
    node.name = uniquename(&node.name.clone(), &taken, '.');
}

/// Assign a fresh positive per-tree identifier (deterministic LCG in
/// place of upstream's seeded RNG; uniqueness is what matters).
pub fn node_unique_id(tree: &mut NodeTree, node_id: u64) {
    let used: HashSet<i32> = tree.nodes.iter().map(|n| n.identifier).collect();
    let mut seed = tree.next_node_identifier_seed;
    let identifier = loop {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let candidate = (seed >> 33) as i32;
        if candidate > 0 && !used.contains(&candidate) {
            break candidate;
        }
    };
    tree.next_node_identifier_seed = seed.wrapping_add(1);
    if let Some(node) = tree.node_mut(node_id) {
        node.identifier = identifier;
    }
}

/// Add a node of a registered type, with its template sockets.
pub fn node_add_node(
    registry: &NodeRegistry,
    tree: &mut NodeTree,
    idname: &str,
    unique_identifier: Option<i32>,
) -> u64 {
    let node_type = registry.node_type_find(idname).cloned();
    let mut node = Node { idname: idname.to_string(), ..Node::default() };
    if let Some(node_type) = &node_type {
        node.type_legacy = node_type.type_legacy;
        node.nclass = node_type.nclass;
        node.width = node_type.default_width;
        node.height = node_type.height;
        node.storage_name = node_type.storage_name.clone();
        node.has_storage = node_type.storage_name.is_some();
        node.is_frame = node_type.is_frame;
        node.is_reroute = node_type.is_reroute;
        node.is_group = node_type.is_group;
        node.is_group_input = node_type.is_group_input;
        node.is_group_output = node_type.is_group_output;
        node.name = if node_type.ui_name.is_empty() {
            idname.to_string()
        } else {
            node_type.ui_name.clone()
        };
    }
    node.ui_order = tree.nodes.len() as i32 + 1;
    let node_id = node.id;
    tree.nodes.push(node);
    match unique_identifier {
        Some(identifier) => {
            if let Some(node) = tree.node_mut(node_id) {
                node.identifier = identifier;
            }
        }
        None => node_unique_id(tree, node_id),
    }
    if let Some(node_type) = node_type {
        if let Some(pos) = tree.nodes.iter().position(|n| n.id == node_id) {
            let mut node = std::mem::take(&mut tree.nodes[pos]);
            node_unique_name(tree, &mut node);
            for template in &node_type.input_templates {
                node_add_static_socket(
                    registry,
                    &mut node,
                    SOCK_IN,
                    template.datatype,
                    template.subtype,
                    &template.identifier,
                    &template.name,
                );
            }
            for template in &node_type.output_templates {
                node_add_static_socket(
                    registry,
                    &mut node,
                    SOCK_OUT,
                    template.datatype,
                    template.subtype,
                    &template.identifier,
                    &template.name,
                );
            }
            tree.nodes[pos] = node;
        }
    }
    node_id
}

/// Add a node by legacy type, honouring the type's poll.
pub fn node_add_static_node(
    registry: &NodeRegistry,
    tree: &mut NodeTree,
    type_legacy: i16,
) -> Option<u64> {
    let idname = registry
        .node_types
        .iter()
        .find(|t| t.type_legacy == type_legacy && t.poll(tree))
        .map(|t| t.idname.clone())?;
    Some(node_add_node(registry, tree, &idname, None))
}

/// Copy a node (optionally into another tree), returning the new node
/// id and the old-socket-id to new-socket-id mapping.
pub fn node_copy_with_mapping(
    dst_tree: Option<&mut NodeTree>,
    src: &Node,
    dst_unique_name: Option<&str>,
    dst_unique_identifier: Option<i32>,
    allow_duplicate_names: bool,
) -> (Node, HashMap<u64, u64>) {
    let mut socket_map = HashMap::new();
    let mut copy = src.clone();
    copy.id = next_id();
    copy.parent = None;
    for sockets in [&mut copy.inputs, &mut copy.outputs] {
        for socket in sockets.iter_mut() {
            let old_id = socket.id;
            socket.id = next_id();
            socket_map.insert(old_id, socket.id);
        }
    }
    copy.internal_links = src
        .internal_links
        .iter()
        .filter_map(|(i, o)| Some((*socket_map.get(i)?, *socket_map.get(o)?)))
        .collect();
    if let Some(name) = dst_unique_name {
        copy.name = name.to_string();
    }
    if let Some(tree) = dst_tree {
        if dst_unique_name.is_none() && !allow_duplicate_names {
            node_unique_name(tree, &mut copy);
        }
        let copy_id = copy.id;
        tree.nodes.push(copy);
        match dst_unique_identifier {
            Some(identifier) => {
                if let Some(node) = tree.node_mut(copy_id) {
                    node.identifier = identifier;
                }
            }
            None => node_unique_id(tree, copy_id),
        }
        let node = tree.node(copy_id).unwrap().clone();
        (node, socket_map)
    } else {
        if let Some(identifier) = dst_unique_identifier {
            copy.identifier = identifier;
        }
        (copy, socket_map)
    }
}

/// Copy a whole tree, remapping links and parents to the copies
/// (upstream `node_tree_copy_tree` via ID copy).
pub fn node_tree_copy_tree(src: &NodeTree) -> NodeTree {
    let mut dst = src.clone();
    dst.nodes.clear();
    dst.links.clear();
    let mut node_map: HashMap<u64, u64> = HashMap::new();
    let mut socket_map: HashMap<u64, u64> = HashMap::new();
    for node in &src.nodes {
        let (copy, map) = node_copy_with_mapping(
            Some(&mut dst),
            node,
            None,
            Some(node.identifier),
            true,
        );
        node_map.insert(node.id, copy.id);
        socket_map.extend(map);
    }
    for node in &mut dst.nodes {
        // Parents were cleared by the copy; restore via the map below.
        let _ = node;
    }
    for (src_node, dst_node) in src.nodes.iter().zip(dst.nodes.iter_mut()) {
        dst_node.parent = src_node.parent.and_then(|p| node_map.get(&p).copied());
    }
    dst.links = src
        .links
        .iter()
        .filter_map(|link| {
            Some(NodeLink {
                from_node: *node_map.get(&link.from_node)?,
                from_sock: *socket_map.get(&link.from_sock)?,
                to_node: *node_map.get(&link.to_node)?,
                to_sock: *socket_map.get(&link.to_sock)?,
                flag: link.flag,
                multi_input_sort_id: link.multi_input_sort_id,
            })
        })
        .collect();
    dst
}

/// Create a tree value (upstream `node_tree_add_tree` and variants;
/// Main/library ownership is represented by the embedded/owner fields).
pub fn node_tree_add_tree(name: &str, idname: &str) -> NodeTree {
    NodeTree::new(name, idname)
}

pub fn node_tree_add_tree_embedded(name: &str, idname: &str, owner_id: u64) -> NodeTree {
    NodeTree { owner_id: Some(owner_id), embedded: true, ..NodeTree::new(name, idname) }
}

// ---- Links ----

pub fn node_count_socket_links(tree: &NodeTree, socket_id: u64) -> usize {
    tree.links
        .iter()
        .filter(|l| l.from_sock == socket_id || l.to_sock == socket_id)
        .count()
}

/// Add a link, flipping the endpoints when given input-first.
/// Returns the link index, or `None` for same-direction sockets.
pub fn node_add_link(
    tree: &mut NodeTree,
    from_node: u64,
    from_sock: u64,
    to_node: u64,
    to_sock: u64,
) -> Option<usize> {
    let from_dir = tree.socket(from_sock)?.in_out;
    let to_dir = tree.socket(to_sock)?.in_out;
    let (from_node, from_sock, to_node, to_sock) = match (from_dir, to_dir) {
        (SOCK_OUT, SOCK_IN) => (from_node, from_sock, to_node, to_sock),
        (SOCK_IN, SOCK_OUT) => (to_node, to_sock, from_node, from_sock),
        _ => return None,
    };
    let multi_input = tree.socket(to_sock).is_some_and(|s| s.is_multi_input());
    tree.links.push(NodeLink {
        from_node,
        from_sock,
        to_node,
        to_sock,
        flag: NODE_LINK_VALID,
        multi_input_sort_id: 0,
    });
    let index = tree.links.len() - 1;
    if multi_input {
        tree.links[index].multi_input_sort_id =
            node_count_socket_links(tree, to_sock) as i32 - 1;
    }
    Some(index)
}

fn adjust_multi_input_indices(tree: &mut NodeTree, socket_id: u64, deleted_index: i32) {
    for link in &mut tree.links {
        if link.to_sock == socket_id && link.multi_input_sort_id > deleted_index {
            link.multi_input_sort_id -= 1;
        }
    }
}

pub fn node_remove_link(tree: &mut NodeTree, index: usize) {
    if index >= tree.links.len() {
        return;
    }
    let link = tree.links.remove(index);
    if tree.socket(link.to_sock).is_some_and(|s| s.is_multi_input()) {
        adjust_multi_input_indices(tree, link.to_sock, link.multi_input_sort_id);
    }
}

pub fn node_link_set_mute(tree: &mut NodeTree, index: usize, muted: bool) -> bool {
    let Some(link) = tree.links.get_mut(index) else { return false };
    let was_muted = link.is_muted();
    if muted {
        link.flag |= NODE_LINK_MUTED;
    } else {
        link.flag &= !NODE_LINK_MUTED;
    }
    was_muted != muted
}

pub fn node_remove_socket_links(tree: &mut NodeTree, socket_id: u64) {
    let mut i = 0;
    while i < tree.links.len() {
        if tree.links[i].from_sock == socket_id || tree.links[i].to_sock == socket_id {
            node_remove_link(tree, i);
        } else {
            i += 1;
        }
    }
}

pub fn node_unlink_node(tree: &mut NodeTree, node_id: u64) {
    let mut i = 0;
    while i < tree.links.len() {
        if tree.links[i].from_node == node_id || tree.links[i].to_node == node_id {
            node_remove_link(tree, i);
        } else {
            i += 1;
        }
    }
}

/// Remove links between a frame and its children (upstream
/// `node_unlink_attached`).
pub fn node_unlink_attached(tree: &mut NodeTree, parent_id: u64) {
    let children: HashSet<u64> = tree
        .nodes
        .iter()
        .filter(|n| n.parent == Some(parent_id))
        .map(|n| n.id)
        .collect();
    let mut i = 0;
    while i < tree.links.len() {
        let link = tree.links[i];
        let attached = (link.from_node == parent_id && children.contains(&link.to_node))
            || (link.to_node == parent_id && children.contains(&link.from_node));
        if attached {
            node_remove_link(tree, i);
        } else {
            i += 1;
        }
    }
}

pub fn node_link_is_hidden(tree: &NodeTree, link: &NodeLink) -> bool {
    let from_visible = tree.socket(link.from_sock).is_some_and(|s| s.is_visible());
    let to_visible = tree.socket(link.to_sock).is_some_and(|s| s.is_visible());
    !(from_visible && to_visible)
}

fn check_link_selected_backward(
    tree: &NodeTree,
    link: &NodeLink,
    visited: &mut HashSet<u64>,
) -> bool {
    let Some(node) = tree.node(link.from_node) else { return false };
    if node.is_selected() {
        return true;
    }
    if !node.is_reroute || !visited.insert(node.id) {
        return false;
    }
    let Some(input) = node.inputs.first() else { return false };
    let input_id = input.id;
    tree.links
        .iter()
        .filter(|l| l.to_sock == input_id)
        .any(|prev| check_link_selected_backward(tree, prev, visited))
}

fn check_link_selected_forward(
    tree: &NodeTree,
    link: &NodeLink,
    visited: &mut HashSet<u64>,
) -> bool {
    let Some(node) = tree.node(link.to_node) else { return false };
    if node.is_selected() {
        return true;
    }
    if !node.is_reroute || !visited.insert(node.id) {
        return false;
    }
    let Some(output) = node.outputs.first() else { return false };
    let output_id = output.id;
    tree.links
        .iter()
        .filter(|l| l.from_sock == output_id)
        .any(|next| check_link_selected_forward(tree, next, visited))
}

/// A link counts as selected when either end (through reroutes) is.
pub fn node_link_is_selected(tree: &NodeTree, link: &NodeLink) -> bool {
    check_link_selected_backward(tree, link, &mut HashSet::new())
        || check_link_selected_forward(tree, link, &mut HashSet::new())
}

/// Bypass a (muted) node: redirect its outgoing links to whatever feeds
/// its internally-linked inputs, then drop its incoming links.
pub fn node_internal_relink(tree: &mut NodeTree, node_id: u64) {
    let internal: Vec<(u64, u64)> = tree
        .node(node_id)
        .map(|n| n.internal_links.clone())
        .unwrap_or_default();
    let mut duplicates: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < tree.links.len() {
        let link = tree.links[i];
        if link.from_node != node_id {
            i += 1;
            continue;
        }
        let internal_input = internal
            .iter()
            .find(|(_, out)| *out == link.from_sock)
            .map(|(input, _)| *input);
        let from_link = internal_input.and_then(|input| {
            tree.links.iter().find(|l| l.to_sock == input).copied()
        });
        let Some(from_link) = from_link else {
            node_remove_link(tree, i);
            continue;
        };
        if tree.socket(link.to_sock).is_some_and(|s| s.is_multi_input()) {
            for (j, other) in tree.links.iter().enumerate() {
                if j != i && other.from_sock == from_link.from_sock && other.to_sock == link.to_sock
                {
                    duplicates.push(j);
                }
            }
        }
        tree.links[i].from_node = from_link.from_node;
        tree.links[i].from_sock = from_link.from_sock;
        if from_link.flag & NODE_LINK_VALID == 0 {
            tree.links[i].flag &= !NODE_LINK_VALID;
        }
        if from_link.flag & NODE_LINK_MUTED != 0 {
            tree.links[i].flag |= NODE_LINK_MUTED;
        }
        i += 1;
    }
    duplicates.sort_unstable();
    duplicates.dedup();
    for &index in duplicates.iter().rev() {
        node_remove_link(tree, index);
    }
    let mut i = 0;
    while i < tree.links.len() {
        if tree.links[i].to_node == node_id {
            node_remove_link(tree, i);
        } else {
            i += 1;
        }
    }
}

// ---- Parents, chains, positions ----

pub fn node_find_root_parent(tree: &NodeTree, node_id: u64) -> Option<u64> {
    let mut current = tree.node(node_id)?;
    while let Some(parent) = current.parent {
        current = tree.node(parent)?;
    }
    if current.is_frame {
        Some(current.id)
    } else {
        None
    }
}

pub fn node_is_parent_and_child(tree: &NodeTree, parent_id: u64, child_id: u64) -> bool {
    let mut current = Some(child_id);
    while let Some(id) = current {
        if id == parent_id {
            return true;
        }
        current = tree.node(id).and_then(|n| n.parent);
    }
    false
}

pub fn node_attach_node(tree: &mut NodeTree, node_id: u64, parent_id: u64) -> bool {
    let parent_is_frame = tree.node(parent_id).is_some_and(|n| n.is_frame);
    if !parent_is_frame || node_is_parent_and_child(tree, parent_id, node_id) {
        return false;
    }
    if let Some(node) = tree.node_mut(node_id) {
        node.parent = Some(parent_id);
        true
    } else {
        false
    }
}

pub fn node_detach_node(tree: &mut NodeTree, node_id: u64) {
    if let Some(node) = tree.node_mut(node_id) {
        node.parent = None;
    }
}

pub fn node_parents_iterator(
    tree: &NodeTree,
    node_id: u64,
    callback: &mut dyn FnMut(u64) -> bool,
) {
    let mut current = tree.node(node_id).and_then(|n| n.parent);
    while let Some(parent) = current {
        if !callback(parent) {
            return;
        }
        current = tree.node(parent).and_then(|n| n.parent);
    }
}

/// Walk valid links downstream (or upstream when `reversed`) from a
/// node, invoking `callback(from, to)`; false stops the walk.
pub fn node_chain_iterator(
    tree: &NodeTree,
    start_id: u64,
    reversed: bool,
    callback: &mut dyn FnMut(u64, u64) -> bool,
) {
    for link in &tree.links {
        if link.flag & NODE_LINK_VALID == 0 {
            continue;
        }
        let matches = if reversed {
            link.to_node == start_id
        } else {
            link.from_node == start_id
        };
        if !matches {
            continue;
        }
        if !callback(link.from_node, link.to_node) {
            return;
        }
        let next = if reversed { link.from_node } else { link.to_node };
        node_chain_iterator(tree, next, reversed, callback);
    }
}

/// Walk upstream through input links, visiting each node once
/// (zone input/output pairing is omitted).
pub fn node_chain_iterator_backwards(
    tree: &NodeTree,
    start_id: u64,
    callback: &mut dyn FnMut(u64, u64) -> bool,
) {
    let mut visited: HashSet<u64> = HashSet::new();
    let mut stack = vec![start_id];
    while let Some(node_id) = stack.pop() {
        let Some(node) = tree.node(node_id) else { continue };
        let input_ids: Vec<u64> = node.inputs.iter().map(|s| s.id).collect();
        for input_id in input_ids {
            for link in tree.links.iter().filter(|l| l.to_sock == input_id) {
                if link.flag & NODE_LINK_VALID == 0 || !visited.insert(link.from_node) {
                    continue;
                }
                if !callback(link.from_node, link.to_node) {
                    return;
                }
                stack.push(link.from_node);
            }
        }
    }
}

/// Position `from_node` beside `to_node`, aligned to the sockets.
pub fn node_position_relative(
    tree: &mut NodeTree,
    from_node_id: u64,
    to_node_id: u64,
    from_sock_id: Option<u64>,
    to_sock_id: u64,
    widget_unit: f32,
) {
    let Some(to_node) = tree.node(to_node_id).cloned() else { return };
    let Some(to_sock) = tree.socket(to_sock_id).cloned() else { return };
    let (offset_x, mut tot_sock_idx) = if to_sock.in_out == SOCK_IN {
        let from_width = tree.node(from_node_id).map_or(140.0, |n| n.width);
        let index = to_node.inputs.iter().position(|s| s.id == to_sock_id).unwrap_or(0);
        (-(from_width + 50.0), to_node.outputs.len() + index)
    } else {
        let index = to_node.outputs.iter().position(|s| s.id == to_sock_id).unwrap_or(0);
        (to_node.width + 50.0, index)
    };
    let mut offset_y = widget_unit * tot_sock_idx as f32;
    if let (Some(from_sock_id), Some(from_node)) = (from_sock_id, tree.node(from_node_id)) {
        if let Some(from_sock) = from_node.find_socket(from_sock_id) {
            tot_sock_idx = if from_sock.in_out == SOCK_IN {
                from_node.outputs.len()
                    + from_node.inputs.iter().position(|s| s.id == from_sock_id).unwrap_or(0)
            } else {
                from_node.outputs.iter().position(|s| s.id == from_sock_id).unwrap_or(0)
            };
            offset_y -= widget_unit * tot_sock_idx as f32;
        }
    }
    if let Some(from_node) = tree.node_mut(from_node_id) {
        from_node.location = [to_node.location[0] + offset_x, to_node.location[1] - offset_y];
    }
}

/// Recursively position upstream nodes beside their consumers.
pub fn node_position_propagate(tree: &mut NodeTree, node_id: u64, widget_unit: f32) {
    let inputs: Vec<u64> = tree
        .node(node_id)
        .map(|n| n.inputs.iter().map(|s| s.id).collect())
        .unwrap_or_default();
    for input_id in inputs {
        let link = tree.links.iter().find(|l| l.to_sock == input_id).copied();
        if let Some(link) = link {
            node_position_relative(
                tree,
                link.from_node,
                link.to_node,
                Some(link.from_sock),
                link.to_sock,
                widget_unit,
            );
            node_position_propagate(tree, link.from_node, widget_unit);
        }
    }
}

// ---- Removing nodes, output selection, active state ----

pub fn node_remove_node(tree: &mut NodeTree, node_id: u64) -> Option<Node> {
    node_unlink_node(tree, node_id);
    for node in &mut tree.nodes {
        if node.parent == Some(node_id) {
            node.parent = None;
        }
    }
    let pos = tree.nodes.iter().position(|n| n.id == node_id)?;
    Some(tree.nodes.remove(pos))
}

pub fn nodes_remove(tree: &mut NodeTree, node_ids: &[u64]) {
    for &node_id in node_ids {
        node_remove_node(tree, node_id);
    }
}

/// Keep at most one active output per output-node type (and per viewer
/// shortcut), activating one when none is, except in geometry trees.
pub fn node_tree_set_output(tree: &mut NodeTree) {
    let is_compositor = tree.tree_type == NTREE_COMPOSIT;
    let is_geometry = tree.tree_type == NTREE_GEOMETRY;
    let is_viewer = |node: &Node| {
        matches!(node.idname.as_str(), "CompositorNodeViewer" | "GeometryNodeViewer")
    };
    for i in 0..tree.nodes.len() {
        if tree.nodes[i].nclass == NODE_CLASS_OUTPUT
            && tree.nodes[i].idname != "CompositorNodeOutputFile"
        {
            let node_type = tree.nodes[i].type_legacy;
            let node_is_output = is_viewer(&tree.nodes[i]);
            let mut output = 0;
            for j in 0..tree.nodes.len() {
                if tree.nodes[j].nclass != NODE_CLASS_OUTPUT {
                    continue;
                }
                let viewer_case = (is_compositor || is_geometry)
                    && is_viewer(&tree.nodes[j])
                    && node_is_output;
                let has_same_shortcut = viewer_case
                    && i != j
                    && tree.nodes[j].custom[0] == tree.nodes[i].custom[0]
                    && tree.nodes[j].custom[0] != NODE_VIEWER_SHORTCUT_NONE;
                if tree.nodes[j].type_legacy == node_type || viewer_case {
                    if tree.nodes[j].flag & NODE_DO_OUTPUT != 0 {
                        output += 1;
                        if output > 1 {
                            tree.nodes[j].flag &= !NODE_DO_OUTPUT;
                        }
                    }
                }
                if has_same_shortcut {
                    tree.nodes[j].custom[0] = NODE_VIEWER_SHORTCUT_NONE;
                }
            }
            if output == 0 && !is_geometry {
                tree.nodes[i].flag |= NODE_DO_OUTPUT;
            }
        }
        if tree.nodes[i].is_group_output {
            let mut output = 0;
            for node in &mut tree.nodes {
                if !node.is_group_output {
                    continue;
                }
                if node.flag & NODE_DO_OUTPUT != 0 {
                    output += 1;
                    if output > 1 {
                        node.flag &= !NODE_DO_OUTPUT;
                    }
                }
            }
            if output == 0 {
                tree.nodes[i].flag |= NODE_DO_OUTPUT;
            }
        }
    }
}

pub fn node_tree_node_flag_set(tree: &mut NodeTree, flag: i32, enable: bool) {
    for node in &mut tree.nodes {
        if enable {
            node.flag |= flag;
        } else {
            node.flag &= !flag;
        }
    }
}

/// Whether `tree` (transitively, through group nodes referencing trees
/// by name in `trees_by_name`) contains the named tree.
pub fn node_tree_contains_tree(
    tree: &NodeTree,
    target_name: &str,
    trees_by_name: &HashMap<String, NodeTree>,
) -> bool {
    fn search(
        tree: &NodeTree,
        target: &str,
        all: &HashMap<String, NodeTree>,
        seen: &mut HashSet<String>,
    ) -> bool {
        if tree.name == target {
            return true;
        }
        for node in &tree.nodes {
            if !node.is_group {
                continue;
            }
            let Some(group_name) = node
                .id_ref
                .and_then(|_| all.keys().find(|name| name.as_str() == node.label))
            else {
                continue;
            };
            if !seen.insert(group_name.clone()) {
                continue;
            }
            if let Some(sub) = all.get(group_name) {
                if search(sub, target, all, seen) {
                    return true;
                }
            }
        }
        false
    }
    search(tree, target_name, trees_by_name, &mut HashSet::new())
}

pub fn node_get_active(tree: &NodeTree) -> Option<u64> {
    tree.nodes.iter().find(|n| n.flag & NODE_ACTIVE != 0).map(|n| n.id)
}

/// Select/deselect a node; deselecting also clears socket selection.
/// Returns whether anything changed.
pub fn node_set_selected(node: &mut Node, select: bool) -> bool {
    let mut changed = select != node.is_selected();
    if select {
        node.flag |= NODE_SELECT;
        return changed;
    }
    node.flag &= !NODE_SELECT;
    for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
        changed |= socket.flag & SOCK_SELECT != 0;
        socket.flag &= !SOCK_SELECT;
    }
    changed
}

pub fn node_clear_active(tree: &mut NodeTree) {
    for node in &mut tree.nodes {
        node.flag &= !NODE_ACTIVE;
    }
}

/// Make one node the tree's active node, clearing the flag elsewhere.
pub fn node_set_active(tree: &mut NodeTree, node_id: u64) {
    for node in &mut tree.nodes {
        node.flag &= !NODE_ACTIVE;
    }
    if let Some(node) = tree.node_mut(node_id) {
        node.flag |= NODE_ACTIVE;
    }
}

pub fn node_set_socket_availability(tree: &mut NodeTree, socket_id: u64, is_available: bool) {
    if let Some(socket) = tree.socket_mut(socket_id) {
        if is_available == socket.is_available() {
            return;
        }
        if is_available {
            socket.flag &= !SOCK_UNAVAIL;
        } else {
            socket.flag |= SOCK_UNAVAIL;
        }
    }
}

pub fn node_socket_link_limit(registry: &NodeRegistry, socket: &NodeSocket) -> i32 {
    if socket.is_multi_input() {
        return 4095;
    }
    match registry.socket_type_find(&socket.idname) {
        Some(socket_type) if socket_type.use_link_limits_of_type => {
            if socket.in_out == SOCK_IN {
                socket_type.input_link_limit
            } else {
                socket_type.output_link_limit
            }
        }
        _ => socket.limit,
    }
}

pub fn node_dimensions_get(node: &Node) -> [f32; 2] {
    [
        node.draw_bounds[2] - node.draw_bounds[0],
        node.draw_bounds[3] - node.draw_bounds[1],
    ]
}

pub fn node_tag_update_id(node: &mut Node) {
    node.update_flag |= NODE_UPDATE_ID;
}

// ---- Node hashing / equality (deduplication) ----

pub fn node_storage_hash(node: &Node) -> u64 {
    hash_combine(node.type_legacy as u64, u64::from(node.has_storage))
}

pub fn node_storage_equal(a: &Node, b: &Node) -> bool {
    a.type_legacy == b.type_legacy && !a.has_storage && !b.has_storage
}

pub fn node_hash_no_storage(node: &Node) -> u64 {
    let mut hash = node.idname.bytes().fold(0u64, |h, byte| hash_combine(h, u64::from(byte)));
    for custom in node.custom {
        hash = hash_combine(hash, custom as u64);
    }
    hash_combine(hash, node.id_ref.unwrap_or(0))
}

pub fn node_equal_no_storage(a: &Node, b: &Node) -> bool {
    a.idname == b.idname && a.custom == b.custom && a.id_ref == b.id_ref
}

pub fn node_hash_common(node: &Node) -> u64 {
    hash_combine(node_hash_no_storage(node), node_storage_hash(node))
}

pub fn node_equal_common(a: &Node, b: &Node) -> bool {
    node_equal_no_storage(a, b) && node_storage_equal(a, b)
}

// ---- Instance keys, labels, colour tags ----

pub const NODE_INSTANCE_KEY_BASE: u64 = 5381;
pub const NODE_INSTANCE_KEY_NONE: u64 = 0;

fn node_hash_int_str(mut hash: u64, text: &str) -> u64 {
    for byte in text.bytes() {
        hash = hash.wrapping_mul(33) ^ u64::from(byte);
    }
    hash.wrapping_mul(33)
}

/// djb2-xor instance key from tree and node names.
pub fn node_instance_key(parent_key: u64, tree_name: &str, node_name: Option<&str>) -> u64 {
    let key = node_hash_int_str(parent_key, tree_name);
    match node_name {
        Some(name) => node_hash_int_str(key, name),
        None => key,
    }
}

pub fn node_label(registry: &NodeRegistry, node: &Node) -> String {
    if !node.label.is_empty() {
        return node.label.clone();
    }
    registry
        .node_type_find(&node.idname)
        .map(|t| t.ui_name.clone())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| node.idname.clone())
}

pub fn node_socket_short_label(socket: &NodeSocket) -> Option<&str> {
    if socket.has_declaration {
        socket.short_label.as_deref().filter(|label| !label.is_empty())
    } else {
        None
    }
}

pub fn node_socket_label(socket: &NodeSocket) -> &str {
    if !socket.has_declaration {
        if socket.label.is_empty() {
            &socket.name
        } else {
            &socket.label
        }
    } else if let Some(label) = &socket.declaration_label {
        label
    } else {
        &socket.name
    }
}

pub fn node_socket_translation_context(socket: &NodeSocket) -> Option<&str> {
    if socket.has_declaration {
        socket.translation_context.as_deref()
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeColorTag {
    None,
    Input,
    Output,
    Color,
    Vector,
    Filter,
    Converter,
    Matte,
    Distort,
    Pattern,
    Texture,
    Script,
    Interface,
    Shader,
    Geometry,
    Attribute,
    Group,
}

pub fn node_color_tag(node: &Node) -> NodeColorTag {
    match node.nclass {
        NODE_CLASS_INPUT => NodeColorTag::Input,
        NODE_CLASS_OUTPUT => NodeColorTag::Output,
        NODE_CLASS_OP_COLOR => NodeColorTag::Color,
        NODE_CLASS_OP_VECTOR => NodeColorTag::Vector,
        NODE_CLASS_OP_FILTER => NodeColorTag::Filter,
        NODE_CLASS_CONVERTER => NodeColorTag::Converter,
        NODE_CLASS_MATTE => NodeColorTag::Matte,
        NODE_CLASS_DISTORT => NodeColorTag::Distort,
        NODE_CLASS_PATTERN => NodeColorTag::Pattern,
        NODE_CLASS_TEXTURE => NodeColorTag::Texture,
        NODE_CLASS_SCRIPT => NodeColorTag::Script,
        NODE_CLASS_INTERFACE => NodeColorTag::Interface,
        NODE_CLASS_SHADER => NodeColorTag::Shader,
        NODE_CLASS_GEOMETRY => NodeColorTag::Geometry,
        NODE_CLASS_ATTRIBUTE => NodeColorTag::Attribute,
        NODE_CLASS_GROUP => NodeColorTag::Group,
        _ => NodeColorTag::None,
    }
}

// ---- Type conversion tables ----

// CustomData type ids (DNA_customdata_types.h, verified).
pub const CD_PROP_FLOAT: i32 = 10;
pub const CD_PROP_INT8: i32 = 45;
pub const CD_PROP_INT32: i32 = 11;
pub const CD_PROP_FLOAT2: i32 = 49;
pub const CD_PROP_FLOAT3: i32 = 48;
pub const CD_PROP_FLOAT4: i32 = 24;
pub const CD_PROP_BOOL: i32 = 50;
pub const CD_PROP_COLOR: i32 = 47;
pub const CD_PROP_BYTE_COLOR: i32 = 17;
pub const CD_PROP_QUATERNION: i32 = 52;
pub const CD_PROP_FLOAT4X4: i32 = 20;
pub const CD_PROP_STRING: i32 = 12;

pub fn socket_type_to_custom_data_type(datatype: i16) -> Option<i32> {
    Some(match datatype {
        SOCK_FLOAT => CD_PROP_FLOAT,
        SOCK_VECTOR => CD_PROP_FLOAT3,
        SOCK_RGBA => CD_PROP_COLOR,
        SOCK_BOOLEAN => CD_PROP_BOOL,
        SOCK_ROTATION => CD_PROP_QUATERNION,
        SOCK_MATRIX => CD_PROP_FLOAT4X4,
        SOCK_INT => CD_PROP_INT32,
        SOCK_STRING => CD_PROP_STRING,
        _ => return None,
    })
}

pub fn custom_data_type_to_socket_type(cd_type: i32) -> Option<i16> {
    Some(match cd_type {
        CD_PROP_FLOAT => SOCK_FLOAT,
        CD_PROP_INT8 | CD_PROP_INT32 => SOCK_INT,
        CD_PROP_FLOAT2 | CD_PROP_FLOAT3 | CD_PROP_FLOAT4 => SOCK_VECTOR,
        CD_PROP_BOOL => SOCK_BOOLEAN,
        CD_PROP_COLOR | CD_PROP_BYTE_COLOR => SOCK_RGBA,
        CD_PROP_QUATERNION => SOCK_ROTATION,
        CD_PROP_FLOAT4X4 => SOCK_MATRIX,
        _ => return None,
    })
}

/// Name of the geometry-nodes base C++ type for a socket datatype.
pub fn socket_type_to_geo_nodes_base_cpp_type(datatype: i16) -> Option<&'static str> {
    Some(match datatype {
        SOCK_FLOAT => "float",
        SOCK_INT => "int",
        SOCK_RGBA => "ColorGeometry4f",
        SOCK_BOOLEAN => "bool",
        SOCK_VECTOR => "float3",
        SOCK_ROTATION => "Quaternion",
        SOCK_MATRIX => "float4x4",
        SOCK_BUNDLE => "BundlePtr",
        SOCK_CLOSURE => "ClosurePtr",
        SOCK_MENU => "MenuValue",
        SOCK_STRING => "string",
        SOCK_GEOMETRY => "GeometrySet",
        SOCK_MATERIAL => "Material*",
        SOCK_TEXTURE => "Tex*",
        SOCK_OBJECT => "Object*",
        SOCK_COLLECTION => "Collection*",
        SOCK_IMAGE => "Image*",
        SOCK_FONT => "VFont*",
        SOCK_SCENE => "Scene*",
        SOCK_TEXT_ID => "Text*",
        SOCK_MASK => "Mask*",
        SOCK_SOUND => "bSound*",
        _ => return None,
    })
}

pub fn geo_nodes_base_cpp_type_to_socket_type(type_name: &str) -> Option<i16> {
    Some(match type_name {
        "float" => SOCK_FLOAT,
        "int" => SOCK_INT,
        "float2" | "float3" | "float4" => SOCK_VECTOR,
        "ColorGeometry4f" => SOCK_RGBA,
        "bool" => SOCK_BOOLEAN,
        "Quaternion" => SOCK_ROTATION,
        "MenuValue" => SOCK_MENU,
        "float4x4" => SOCK_MATRIX,
        "string" => SOCK_STRING,
        "BundlePtr" => SOCK_BUNDLE,
        "ClosurePtr" => SOCK_CLOSURE,
        "GeometrySet" => SOCK_GEOMETRY,
        "Material*" => SOCK_MATERIAL,
        "Tex*" => SOCK_TEXTURE,
        "Object*" => SOCK_OBJECT,
        "Collection*" => SOCK_COLLECTION,
        "Image*" => SOCK_IMAGE,
        "VFont*" => SOCK_FONT,
        "Scene*" => SOCK_SCENE,
        "Text*" => SOCK_TEXT_ID,
        "Mask*" => SOCK_MASK,
        "bSound*" => SOCK_SOUND,
        _ => return None,
    })
}

pub const VOLUME_GRID_BOOLEAN: i32 = 1;
pub const VOLUME_GRID_FLOAT: i32 = 2;
pub const VOLUME_GRID_INT: i32 = 4;
pub const VOLUME_GRID_VECTOR_FLOAT: i32 = 7;

pub fn socket_type_to_grid_type(datatype: i16) -> Option<i32> {
    Some(match datatype {
        SOCK_BOOLEAN => VOLUME_GRID_BOOLEAN,
        SOCK_FLOAT => VOLUME_GRID_FLOAT,
        SOCK_INT => VOLUME_GRID_INT,
        SOCK_VECTOR => VOLUME_GRID_VECTOR_FLOAT,
        _ => return None,
    })
}

pub fn grid_type_to_socket_type(grid_type: i32) -> Option<i16> {
    Some(match grid_type {
        VOLUME_GRID_BOOLEAN => SOCK_BOOLEAN,
        VOLUME_GRID_FLOAT => SOCK_FLOAT,
        VOLUME_GRID_INT => SOCK_INT,
        VOLUME_GRID_VECTOR_FLOAT => SOCK_VECTOR,
        _ => return None,
    })
}

/// Move a default value between sockets of the same datatype
/// (implicit conversion between different types is omitted).
pub fn node_socket_move_default_value(tree: &mut NodeTree, src_id: u64, dst_id: u64) -> bool {
    let (Some(src), Some(dst)) = (tree.socket(src_id).cloned(), tree.socket(dst_id).cloned())
    else {
        return false;
    };
    if src.is_multi_input() || src.datatype != dst.datatype {
        return false;
    }
    let src_node = tree.find_node_of_socket(src_id);
    let dst_node = tree.find_node_of_socket(dst_id);
    let reroute = [src_node, dst_node]
        .into_iter()
        .flatten()
        .any(|id| tree.node(id).is_some_and(|n| n.is_reroute));
    if reroute {
        return false;
    }
    if let Some(dst_socket) = tree.socket_mut(dst_id) {
        dst_socket.default_value = src.default_value;
        true
    } else {
        false
    }
}

// ---- Tree iteration over a Main-like collection ----

/// One embedded-tree owner slot, in upstream iteration order:
/// node groups, scenes, materials, textures, lights, worlds, line styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeOwnerKind {
    NodeGroup,
    Scene,
    Material,
    Texture,
    Light,
    World,
    LineStyle,
}

#[derive(Clone, Debug, Default)]
pub struct NodeTreeIterStore {
    pub entries: Vec<(TreeOwnerKind, String)>,
    pub index: usize,
}

impl NodeTreeIterStore {
    pub fn new(entries: Vec<(TreeOwnerKind, String)>) -> Self {
        // Stable sort into upstream owner-kind order.
        let order = |kind: TreeOwnerKind| match kind {
            TreeOwnerKind::NodeGroup => 0,
            TreeOwnerKind::Scene => 1,
            TreeOwnerKind::Material => 2,
            TreeOwnerKind::Texture => 3,
            TreeOwnerKind::Light => 4,
            TreeOwnerKind::World => 5,
            TreeOwnerKind::LineStyle => 6,
        };
        let mut entries = entries;
        entries.sort_by_key(|(kind, _)| order(*kind));
        Self { entries, index: 0 }
    }

    pub fn step(&mut self) -> Option<(TreeOwnerKind, &str)> {
        let (kind, name) = self.entries.get(self.index)?;
        self.index += 1;
        Some((*kind, name.as_str()))
    }
}

/// Which owner kinds can embed a node tree (upstream
/// `node_tree_ptr_from_id`).
pub fn node_tree_owner_kinds() -> [TreeOwnerKind; 6] {
    [
        TreeOwnerKind::Material,
        TreeOwnerKind::Light,
        TreeOwnerKind::World,
        TreeOwnerKind::Texture,
        TreeOwnerKind::Scene,
        TreeOwnerKind::LineStyle,
    ]
}

/// Adjust render-layer indices after a layer is removed. `scene_id`
/// identifies the scene the render-layer nodes reference.
pub fn node_tree_remove_layer_n(
    tree: &mut NodeTree,
    scene_id: u64,
    layer_index: i32,
    render_layers_type: i16,
) {
    debug_assert!(layer_index != -1);
    for node in &mut tree.nodes {
        if node.type_legacy == render_layers_type && node.id_ref == Some(scene_id) {
            if node.custom[0] == layer_index {
                node.custom[0] = 0;
            } else if node.custom[0] > layer_index {
                node.custom[0] -= 1;
            }
        }
    }
}

pub fn node_tree_type_supports_socket_type_static(
    registry: &NodeRegistry,
    tree_type: i32,
    datatype: i16,
) -> bool {
    let Some(tree_type) = registry.tree_type_find_builtin(tree_type) else {
        return false;
    };
    if registry.socket_type_find_static(datatype, PROP_NONE).is_none() {
        return false;
    }
    match &tree_type.valid_socket_types {
        Some(valid) => valid.contains(&datatype),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry_with_basics() -> NodeRegistry {
        let mut registry = NodeRegistry::new();
        for (datatype, subtype) in [(SOCK_FLOAT, PROP_NONE), (SOCK_VECTOR, PROP_NONE)] {
            let idname = node_static_socket_type(datatype, subtype, None).unwrap();
            registry.register_socket_type(NodeSocketType {
                idname,
                datatype,
                subtype,
                is_standard: true,
                ..NodeSocketType::default()
            });
        }
        let mut value_node = registry.node_type_base("ShaderNodeValue", Some(100));
        value_node.ui_name = "Value".to_string();
        value_node.nclass = NODE_CLASS_INPUT;
        value_node.output_templates = vec![SocketTemplate::new(SOCK_FLOAT, "Value")];
        node_type_socket_templates(&mut value_node);
        registry.register_node_type(value_node);
        let mut math_node = registry.node_type_base("ShaderNodeMath", Some(101));
        math_node.ui_name = "Math".to_string();
        math_node.input_templates = vec![
            SocketTemplate::new(SOCK_FLOAT, "Value"),
            SocketTemplate::new(SOCK_FLOAT, "Value"),
        ];
        math_node.output_templates = vec![SocketTemplate::new(SOCK_FLOAT, "Value")];
        node_type_socket_templates(&mut math_node);
        registry.register_node_type(math_node);
        registry
    }

    #[test]
    fn static_socket_names_and_labels() {
        assert_eq!(
            node_static_socket_type(SOCK_FLOAT, PROP_FACTOR, None).unwrap(),
            "NodeSocketFloatFactor"
        );
        assert_eq!(
            node_static_socket_type(SOCK_VECTOR, PROP_TRANSLATION, Some(2)).unwrap(),
            "NodeSocketVectorTranslation2D"
        );
        assert_eq!(
            node_static_socket_interface_type(SOCK_INT, PROP_NONE, None).unwrap(),
            "NodeTreeInterfaceSocketInt"
        );
        assert!(node_static_socket_type(SOCK_CUSTOM, PROP_NONE, None).is_none());
        assert_eq!(node_static_socket_label(SOCK_RGBA), Some("Color"));
    }

    #[test]
    fn add_nodes_link_and_copy_tree() {
        let registry = registry_with_basics();
        let mut tree = NodeTree::new("Shader", "ShaderNodeTree");
        tree.tree_type = NTREE_SHADER;
        let value = node_add_node(&registry, &mut tree, "ShaderNodeValue", None);
        let math = node_add_node(&registry, &mut tree, "ShaderNodeMath", None);
        assert_ne!(tree.node(value).unwrap().identifier, tree.node(math).unwrap().identifier);
        // Duplicate template names got unique identifiers.
        let math_node = tree.node(math).unwrap();
        assert_ne!(math_node.inputs[0].identifier, math_node.inputs[1].identifier);
        let out = tree.node(value).unwrap().outputs[0].id;
        let input = tree.node(math).unwrap().inputs[0].id;
        assert!(node_add_link(&mut tree, value, out, math, input).is_some());
        // Same-direction link is rejected.
        let math_out = tree.node(math).unwrap().outputs[0].id;
        assert!(node_add_link(&mut tree, value, out, math, math_out).is_none());
        assert_eq!(node_count_socket_links(&tree, input), 1);

        let copy = node_tree_copy_tree(&tree);
        assert_eq!(copy.nodes.len(), 2);
        assert_eq!(copy.links.len(), 1);
        assert_ne!(copy.nodes[0].id, tree.nodes[0].id);
        assert_eq!(copy.nodes[0].identifier, tree.nodes[0].identifier);
    }

    #[test]
    fn socket_value_defaults_hash_equal() {
        let a = socket_value_new(SOCK_RGBA, PROP_NONE).unwrap();
        assert_eq!(a, SocketValue::Rgba([0.0, 0.0, 0.0, 1.0]));
        let b = socket_value_new(SOCK_MENU, PROP_NONE).unwrap();
        assert!(matches!(b, SocketValue::Menu { value: -1, .. }));
        assert!(socket_value_new(SOCK_GEOMETRY, PROP_NONE).is_none());
        assert!(socket_default_value_equal(SOCK_RGBA, Some(&a), SOCK_RGBA, Some(&a)));
        assert!(!socket_default_value_equal(SOCK_RGBA, Some(&a), SOCK_FLOAT, Some(&a)));
        assert_eq!(
            socket_default_value_hash(SOCK_RGBA, Some(&a)),
            socket_default_value_hash(SOCK_RGBA, Some(&a))
        );
    }

    #[test]
    fn chain_and_internal_relink() {
        let registry = registry_with_basics();
        let mut tree = NodeTree::new("T", "ShaderNodeTree");
        let a = node_add_node(&registry, &mut tree, "ShaderNodeValue", None);
        let b = node_add_node(&registry, &mut tree, "ShaderNodeMath", None);
        let c = node_add_node(&registry, &mut tree, "ShaderNodeMath", None);
        let a_out = tree.node(a).unwrap().outputs[0].id;
        let b_in = tree.node(b).unwrap().inputs[0].id;
        let b_out = tree.node(b).unwrap().outputs[0].id;
        let c_in = tree.node(c).unwrap().inputs[0].id;
        node_add_link(&mut tree, a, a_out, b, b_in);
        node_add_link(&mut tree, b, b_out, c, c_in);
        let mut seen = Vec::new();
        node_chain_iterator(&tree, a, false, &mut |from, to| {
            seen.push((from, to));
            true
        });
        assert_eq!(seen, vec![(a, b), (b, c)]);
        // Bypassing b reconnects a directly to c.
        tree.node_mut(b).unwrap().internal_links = vec![(b_in, b_out)];
        node_internal_relink(&mut tree, b);
        assert_eq!(tree.links.len(), 1);
        assert_eq!(tree.links[0].from_node, a);
        assert_eq!(tree.links[0].to_node, c);
    }

    #[test]
    fn output_selection_and_active() {
        let mut tree = NodeTree::new("T", "ShaderNodeTree");
        tree.tree_type = NTREE_SHADER;
        for _ in 0..2 {
            tree.nodes.push(Node {
                nclass: NODE_CLASS_OUTPUT,
                type_legacy: 200,
                idname: "ShaderNodeOutputMaterial".to_string(),
                ..Node::default()
            });
        }
        node_tree_set_output(&mut tree);
        let active_outputs = tree
            .nodes
            .iter()
            .filter(|n| n.flag & NODE_DO_OUTPUT != 0)
            .count();
        assert_eq!(active_outputs, 1);
        let first = tree.nodes[0].id;
        node_set_active(&mut tree, first);
        assert_eq!(node_get_active(&tree), Some(first));
    }

    #[test]
    fn instance_key_and_conversions() {
        assert_ne!(
            node_instance_key(NODE_INSTANCE_KEY_BASE, "Tree", Some("Node")),
            node_instance_key(NODE_INSTANCE_KEY_BASE, "Tree", Some("Other"))
        );
        assert_eq!(
            socket_type_to_custom_data_type(SOCK_VECTOR),
            Some(CD_PROP_FLOAT3)
        );
        assert_eq!(
            custom_data_type_to_socket_type(CD_PROP_BYTE_COLOR),
            Some(SOCK_RGBA)
        );
        assert_eq!(
            geo_nodes_base_cpp_type_to_socket_type("float3"),
            Some(SOCK_VECTOR)
        );
        assert_eq!(
            grid_type_to_socket_type(VOLUME_GRID_FLOAT),
            Some(SOCK_FLOAT)
        );
    }
}

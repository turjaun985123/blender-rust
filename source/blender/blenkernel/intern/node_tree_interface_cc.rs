//! Node-tree interface: the ordered tree of interface sockets and
//! panels that defines a node group's inputs and outputs, socket data
//! (default values) per type, insert-position constraints (outputs
//! above inputs, sockets above panels), item copy/move/remove with
//! fresh identifiers, the flattened items cache, pixel-subtype
//! forward-compatibility mapping, and proxy-node selection for
//! converting interface sockets to constant/implicit input nodes.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_tree_interface.cc";
pub const ORIGINAL_LINES: usize = 2190;
pub const STATUS: &str = "written-partial: blend-file read/write of items and socket data, IDProperty properties, RNA animation paths, actual proxy node creation in a tree, and the full registered socket-type registry (common static types modelled) need blend IO/RNA/nodes subsystems";

// Socket datatypes (DNA eNodeSocketDatatype).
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

// Interface socket flags (DNA NodeTreeInterfaceSocketFlag).
pub const NODE_INTERFACE_SOCKET_INPUT: i32 = 1 << 0;
pub const NODE_INTERFACE_SOCKET_OUTPUT: i32 = 1 << 1;
pub const NODE_INTERFACE_SOCKET_HIDE_VALUE: i32 = 1 << 2;
pub const NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER: i32 = 1 << 3;
pub const NODE_INTERFACE_SOCKET_COMPACT: i32 = 1 << 4;
pub const NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY: i32 = 1 << 5;
pub const NODE_INTERFACE_SOCKET_LAYER_SELECTION: i32 = 1 << 6;
pub const NODE_INTERFACE_SOCKET_INSPECT: i32 = 1 << 7;
pub const NODE_INTERFACE_SOCKET_PANEL_TOGGLE: i32 = 1 << 8;
pub const NODE_INTERFACE_SOCKET_MENU_EXPANDED: i32 = 1 << 9;
pub const NODE_INTERFACE_SOCKET_OPTIONAL_LABEL: i32 = 1 << 10;
pub const NODE_INTERFACE_SOCKET_SELECT: i32 = 1 << 11;
pub const NODE_INTERFACE_SOCKET_ALWAYS_EXPANDED: i32 = 1 << 12;

// Interface panel flags (DNA NodeTreeInterfacePanelFlag).
pub const NODE_INTERFACE_PANEL_DEFAULT_CLOSED: i32 = 1 << 0;
pub const NODE_INTERFACE_PANEL_ALLOW_SOCKETS_AFTER_PANELS: i32 = 1 << 2;
pub const NODE_INTERFACE_PANEL_IS_COLLAPSED: i32 = 1 << 3;
pub const NODE_INTERFACE_PANEL_SELECT: i32 = 1 << 4;

// Property subtypes used here (RNA PropertySubType subset).
pub const PROP_NONE: i32 = 0;
pub const PROP_PIXEL: i32 = 1;
pub const PROP_FACTOR: i32 = 2;
pub const PROP_PERCENTAGE: i32 = 3;
pub const PROP_ANGLE: i32 = 4;
pub const PROP_TIME: i32 = 5;
pub const PROP_DISTANCE: i32 = 6;
pub const PROP_UNSIGNED: i32 = 7;
pub const PROP_TRANSLATION: i32 = 8;
pub const PROP_DIRECTION: i32 = 9;
pub const PROP_VELOCITY: i32 = 10;
pub const PROP_ACCELERATION: i32 = 11;
pub const PROP_EULER: i32 = 12;
pub const PROP_FILEPATH: i32 = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StructureType {
    Auto = 0,
    Single = 1,
    Dynamic = 2,
    Field = 3,
    Grid = 4,
    List = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum DefaultInputType {
    Value = 0,
    IndexField = 1,
    IdIndexField = 2,
    NormalField = 3,
    PositionField = 4,
    InstanceTransformField = 5,
    HandleLeftField = 6,
    HandleRightField = 7,
    SceneFrame = 8,
    UniformImageCoordinates = 9,
    SelfObject = 10,
}

#[derive(Clone, Copy, Debug)]
pub struct SocketTypeInfo {
    pub idname: &'static str,
    pub datatype: i16,
    pub subtype: i32,
    pub dimensions: i32,
    pub is_static: bool,
}

const fn st(idname: &'static str, datatype: i16, subtype: i32, dimensions: i32) -> SocketTypeInfo {
    SocketTypeInfo { idname, datatype, subtype, dimensions, is_static: true }
}

/// Common registered static socket types plus a few dynamic ones.
pub const SOCKET_TYPES: &[SocketTypeInfo] = &[
    st("NodeSocketFloat", SOCK_FLOAT, PROP_NONE, 1),
    st("NodeSocketFloatFactor", SOCK_FLOAT, PROP_FACTOR, 1),
    st("NodeSocketFloatPercentage", SOCK_FLOAT, PROP_PERCENTAGE, 1),
    st("NodeSocketFloatAngle", SOCK_FLOAT, PROP_ANGLE, 1),
    st("NodeSocketFloatTime", SOCK_FLOAT, PROP_TIME, 1),
    st("NodeSocketFloatDistance", SOCK_FLOAT, PROP_DISTANCE, 1),
    st("NodeSocketFloatUnsigned", SOCK_FLOAT, PROP_UNSIGNED, 1),
    st("NodeSocketFloatPixel", SOCK_FLOAT, PROP_PIXEL, 1),
    st("NodeSocketInt", SOCK_INT, PROP_NONE, 1),
    st("NodeSocketIntUnsigned", SOCK_INT, PROP_UNSIGNED, 1),
    st("NodeSocketIntPixel", SOCK_INT, PROP_PIXEL, 1),
    st("NodeSocketBool", SOCK_BOOLEAN, PROP_NONE, 1),
    st("NodeSocketVector", SOCK_VECTOR, PROP_NONE, 3),
    st("NodeSocketVector2D", SOCK_VECTOR, PROP_NONE, 2),
    st("NodeSocketVector4D", SOCK_VECTOR, PROP_NONE, 4),
    st("NodeSocketVectorTranslation", SOCK_VECTOR, PROP_TRANSLATION, 3),
    st("NodeSocketVectorDirection", SOCK_VECTOR, PROP_DIRECTION, 3),
    st("NodeSocketVectorVelocity", SOCK_VECTOR, PROP_VELOCITY, 3),
    st("NodeSocketVectorAcceleration", SOCK_VECTOR, PROP_ACCELERATION, 3),
    st("NodeSocketVectorEuler", SOCK_VECTOR, PROP_EULER, 3),
    st("NodeSocketVectorPixel", SOCK_VECTOR, PROP_PIXEL, 3),
    st("NodeSocketVectorPixel2D", SOCK_VECTOR, PROP_PIXEL, 2),
    st("NodeSocketVectorPixel4D", SOCK_VECTOR, PROP_PIXEL, 4),
    st("NodeSocketIntVector2D", SOCK_INT_VECTOR, PROP_NONE, 2),
    st("NodeSocketIntVector3D", SOCK_INT_VECTOR, PROP_NONE, 3),
    st("NodeSocketIntVectorPixel2D", SOCK_INT_VECTOR, PROP_PIXEL, 2),
    st("NodeSocketIntVectorPixel3D", SOCK_INT_VECTOR, PROP_PIXEL, 3),
    st("NodeSocketColor", SOCK_RGBA, PROP_NONE, 4),
    st("NodeSocketRotation", SOCK_ROTATION, PROP_NONE, 3),
    st("NodeSocketString", SOCK_STRING, PROP_NONE, 1),
    st("NodeSocketStringFilePath", SOCK_STRING, PROP_FILEPATH, 1),
    st("NodeSocketObject", SOCK_OBJECT, PROP_NONE, 1),
    st("NodeSocketImage", SOCK_IMAGE, PROP_NONE, 1),
    st("NodeSocketCollection", SOCK_COLLECTION, PROP_NONE, 1),
    st("NodeSocketTexture", SOCK_TEXTURE, PROP_NONE, 1),
    st("NodeSocketMaterial", SOCK_MATERIAL, PROP_NONE, 1),
    st("NodeSocketFont", SOCK_FONT, PROP_NONE, 1),
    st("NodeSocketScene", SOCK_SCENE, PROP_NONE, 1),
    st("NodeSocketText", SOCK_TEXT_ID, PROP_NONE, 1),
    st("NodeSocketMask", SOCK_MASK, PROP_NONE, 1),
    st("NodeSocketSound", SOCK_SOUND, PROP_NONE, 1),
    st("NodeSocketMenu", SOCK_MENU, PROP_NONE, 1),
    st("NodeSocketGeometry", SOCK_GEOMETRY, PROP_NONE, 1),
    st("NodeSocketShader", SOCK_SHADER, PROP_NONE, 1),
    st("NodeSocketMatrix", SOCK_MATRIX, PROP_NONE, 16),
    st("NodeSocketBundle", SOCK_BUNDLE, PROP_NONE, 1),
    st("NodeSocketClosure", SOCK_CLOSURE, PROP_NONE, 1),
    SocketTypeInfo { idname: "NodeSocketDynamic", datatype: SOCK_DYNAMIC, subtype: PROP_NONE, dimensions: 1, is_static: false },
];

pub fn socket_type_find(idname: &str) -> Option<&'static SocketTypeInfo> {
    SOCKET_TYPES.iter().find(|t| t.idname == idname)
}

pub fn static_socket_type(datatype: i16, subtype: i32, dimensions: i32) -> Option<&'static str> {
    SOCKET_TYPES
        .iter()
        .find(|t| {
            t.is_static && t.datatype == datatype && t.subtype == subtype
                && (dimensions <= 0 || t.dimensions == dimensions)
        })
        .map(|t| t.idname)
}

/// Supported when registered, and (for static types) a base type with
/// PROP_NONE exists for its datatype.
pub fn is_supported_socket_type(idname: &str) -> bool {
    let Some(info) = socket_type_find(idname) else {
        return false;
    };
    if !info.is_static {
        return true;
    }
    static_socket_type(info.datatype, PROP_NONE, 0).is_some()
}

pub fn socket_type_supports_fields(datatype: i16) -> bool {
    matches!(
        datatype,
        SOCK_FLOAT
            | SOCK_VECTOR
            | SOCK_RGBA
            | SOCK_BOOLEAN
            | SOCK_INT
            | SOCK_STRING
            | SOCK_ROTATION
            | SOCK_MENU
            | SOCK_MATRIX
            | SOCK_INT_VECTOR
    )
}
pub fn socket_type_supports_grids(datatype: i16) -> bool {
    matches!(datatype, SOCK_FLOAT | SOCK_INT | SOCK_VECTOR | SOCK_BOOLEAN)
}
pub fn socket_type_supports_default_input(datatype: i16, default_input: DefaultInputType) -> bool {
    use DefaultInputType::*;
    match default_input {
        Value => true,
        IndexField | IdIndexField => datatype == SOCK_INT,
        NormalField | PositionField | HandleLeftField | HandleRightField
        | UniformImageCoordinates => datatype == SOCK_VECTOR,
        InstanceTransformField => datatype == SOCK_MATRIX,
        SceneFrame => matches!(datatype, SOCK_FLOAT | SOCK_INT),
        SelfObject => datatype == SOCK_OBJECT,
    }
}

/// Default-value storage for an interface socket, by datatype.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketData {
    Float { value: f32, min: f32, max: f32, subtype: i32 },
    Int { value: i32, min: i32, max: i32, subtype: i32 },
    Bool { value: bool },
    Rotation { euler: [f32; 3] },
    Vector { value: [f32; 4], min: f32, max: f32, subtype: i32, dimensions: i32 },
    IntVector { value: [i32; 3], min: i32, max: i32, subtype: i32, dimensions: i32 },
    Color { value: [f32; 4] },
    Text { value: String, subtype: i32 },
    Id { datatype: i16, id: Option<u64> },
    Menu { value: i32 },
    Closure { has_curve_mapping: bool, has_color_ramp: bool },
    None,
}

impl SocketData {
    pub fn datatype(&self) -> i16 {
        match self {
            SocketData::Float { .. } => SOCK_FLOAT,
            SocketData::Int { .. } => SOCK_INT,
            SocketData::Bool { .. } => SOCK_BOOLEAN,
            SocketData::Rotation { .. } => SOCK_ROTATION,
            SocketData::Vector { .. } => SOCK_VECTOR,
            SocketData::IntVector { .. } => SOCK_INT_VECTOR,
            SocketData::Color { .. } => SOCK_RGBA,
            SocketData::Text { .. } => SOCK_STRING,
            SocketData::Id { datatype, .. } => *datatype,
            SocketData::Menu { .. } => SOCK_MENU,
            SocketData::Closure { .. } => SOCK_CLOSURE,
            SocketData::None => SOCK_DYNAMIC,
        }
    }
    pub fn subtype(&self) -> Option<i32> {
        match self {
            SocketData::Float { subtype, .. }
            | SocketData::Int { subtype, .. }
            | SocketData::Vector { subtype, .. }
            | SocketData::IntVector { subtype, .. }
            | SocketData::Text { subtype, .. } => Some(*subtype),
            _ => None,
        }
    }
    pub fn set_subtype(&mut self, subtype: i32) {
        match self {
            SocketData::Float { subtype: s, .. }
            | SocketData::Int { subtype: s, .. }
            | SocketData::Vector { subtype: s, .. }
            | SocketData::IntVector { subtype: s, .. }
            | SocketData::Text { subtype: s, .. } => *s = subtype,
            _ => {}
        }
    }
    pub fn dimensions(&self) -> i32 {
        match self {
            SocketData::Vector { dimensions, .. } | SocketData::IntVector { dimensions, .. } => {
                *dimensions
            }
            _ => 0,
        }
    }
    /// ID pointer held by this data, for foreach-id walks.
    pub fn id_pointer(&self) -> Option<u64> {
        match self {
            SocketData::Id { id, .. } => *id,
            _ => None,
        }
    }
}

pub fn make_socket_data(idname: &str) -> Option<SocketData> {
    let info = socket_type_find(idname)?;
    Some(match info.datatype {
        SOCK_FLOAT => SocketData::Float {
            value: 0.0,
            min: f32::NEG_INFINITY,
            max: f32::INFINITY,
            subtype: info.subtype,
        },
        SOCK_INT => SocketData::Int {
            value: 0,
            min: i32::MIN,
            max: i32::MAX,
            subtype: info.subtype,
        },
        SOCK_BOOLEAN => SocketData::Bool { value: false },
        SOCK_ROTATION => SocketData::Rotation { euler: [0.0; 3] },
        SOCK_VECTOR => SocketData::Vector {
            value: [0.0; 4],
            min: f32::NEG_INFINITY,
            max: f32::INFINITY,
            subtype: info.subtype,
            dimensions: info.dimensions,
        },
        SOCK_INT_VECTOR => SocketData::IntVector {
            value: [0; 3],
            min: i32::MIN,
            max: i32::MAX,
            subtype: info.subtype,
            dimensions: info.dimensions,
        },
        SOCK_RGBA => SocketData::Color { value: [0.0, 0.0, 0.0, 1.0] },
        SOCK_STRING => SocketData::Text { value: String::new(), subtype: info.subtype },
        SOCK_MENU => SocketData::Menu { value: 0 },
        SOCK_CLOSURE => {
            SocketData::Closure { has_curve_mapping: false, has_color_ramp: false }
        }
        SOCK_OBJECT | SOCK_IMAGE | SOCK_COLLECTION | SOCK_TEXTURE | SOCK_MATERIAL
        | SOCK_FONT | SOCK_SCENE | SOCK_TEXT_ID | SOCK_MASK | SOCK_SOUND => {
            SocketData::Id { datatype: info.datatype, id: None }
        }
        _ => SocketData::None,
    })
}

/// Full socket type idname implied by the stored data (subtype and
/// dimensions included).
pub fn socket_type_from_data(data: &SocketData) -> Option<&'static str> {
    let subtype = data.subtype().unwrap_or(PROP_NONE);
    static_socket_type(data.datatype(), subtype, data.dimensions())
        .or_else(|| static_socket_type(data.datatype(), PROP_NONE, data.dimensions()))
}

pub fn subtype_none_to_pixel(idname: &str) -> Option<&'static str> {
    Some(match idname {
        "NodeSocketFloat" => "NodeSocketFloatPixel",
        "NodeSocketVector" => "NodeSocketVectorPixel",
        "NodeSocketVector2D" => "NodeSocketVectorPixel2D",
        "NodeSocketVector4D" => "NodeSocketVectorPixel4D",
        "NodeSocketInt" => "NodeSocketIntPixel",
        "NodeSocketIntVector2D" => "NodeSocketIntVectorPixel2D",
        "NodeSocketIntVector3D" => "NodeSocketIntVectorPixel3D",
        _ => return None,
    })
}
pub fn subtype_pixel_to_none(idname: &str) -> Option<&'static str> {
    Some(match idname {
        "NodeSocketFloatPixel" => "NodeSocketFloat",
        "NodeSocketVectorPixel" => "NodeSocketVector",
        "NodeSocketVectorPixel2D" => "NodeSocketVector2D",
        "NodeSocketVectorPixel4D" => "NodeSocketVector4D",
        "NodeSocketIntPixel" => "NodeSocketInt",
        "NodeSocketIntVectorPixel2D" => "NodeSocketIntVector2D",
        "NodeSocketIntVectorPixel3D" => "NodeSocketIntVector3D",
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceSocket {
    pub uid: i32,
    pub name: String,
    pub description: String,
    pub socket_type: String,
    pub identifier: String,
    pub flag: i32,
    pub default_input: DefaultInputType,
    pub default_attribute_name: Option<String>,
    pub attribute_domain: i16,
    pub structure_type: StructureType,
    pub is_pixel_socket_forward_compat: bool,
    pub data: Option<SocketData>,
    pub properties: BTreeMap<String, String>,
}

impl InterfaceSocket {
    pub fn datatype(&self) -> i16 {
        socket_type_find(&self.socket_type).map_or(SOCK_DYNAMIC, |t| t.datatype)
    }
    pub fn is_input(&self) -> bool {
        self.flag & NODE_INTERFACE_SOCKET_INPUT != 0
    }
    pub fn is_output(&self) -> bool {
        self.flag & NODE_INTERFACE_SOCKET_OUTPUT != 0
    }
    pub fn socket_color(&self) -> [f32; 4] {
        // Magenta fallback for types without a simple draw colour.
        match self.datatype() {
            SOCK_FLOAT => [0.631, 0.631, 0.631, 1.0],
            SOCK_VECTOR => [0.388, 0.388, 0.780, 1.0],
            SOCK_RGBA => [0.780, 0.780, 0.161, 1.0],
            SOCK_BOOLEAN => [0.780, 0.624, 0.780, 1.0],
            SOCK_INT => [0.133, 0.522, 0.133, 1.0],
            SOCK_GEOMETRY => [0.0, 0.820, 0.639, 1.0],
            _ => [1.0, 0.0, 1.0, 1.0],
        }
    }

    pub fn set_socket_type(&mut self, new_type: &str) -> bool {
        if !is_supported_socket_type(new_type) {
            return false;
        }
        self.socket_type = new_type.to_owned();
        self.data = make_socket_data(new_type);
        let datatype = self.datatype();
        if !socket_type_supports_default_input(datatype, self.default_input) {
            self.default_input = DefaultInputType::Value;
        }
        let supports_fields = socket_type_supports_fields(datatype);
        let supports_grids = socket_type_supports_grids(datatype);
        let reset = match self.structure_type {
            StructureType::Auto | StructureType::Single | StructureType::List => false,
            StructureType::Field => !supports_fields,
            StructureType::Grid => !supports_grids,
            StructureType::Dynamic => !(supports_fields || supports_grids),
        };
        if reset {
            self.structure_type = StructureType::Auto;
        }
        true
    }

    /// Re-derive the type idname from stored data (subtype changes).
    pub fn update_socket_type(&mut self) {
        let Some(data) = &self.data else { return };
        let Some(new_type) = socket_type_from_data(data) else { return };
        if new_type != self.socket_type {
            self.socket_type = new_type.to_owned();
            if !socket_type_supports_default_input(self.datatype(), self.default_input) {
                self.default_input = DefaultInputType::Value;
            }
        }
    }

    /// Pixel subtype written as None for forward compatibility; returns
    /// the type to write and marks the socket, `restore` undoes it.
    pub fn pixel_forward_compat_write_type(&mut self) -> Option<&'static str> {
        let none_type = subtype_pixel_to_none(&self.socket_type)?;
        if let Some(data) = &mut self.data {
            data.set_subtype(PROP_NONE);
        }
        self.is_pixel_socket_forward_compat = true;
        Some(none_type)
    }
    pub fn pixel_forward_compat_restore(&mut self) {
        if let Some(data) = &mut self.data {
            data.set_subtype(PROP_PIXEL);
        }
        self.is_pixel_socket_forward_compat = false;
    }
    /// On read: restore the pixel type when the compat flag was set.
    pub fn pixel_forward_compat_read(&mut self) {
        if !self.is_pixel_socket_forward_compat {
            return;
        }
        if let Some(pixel_type) = subtype_none_to_pixel(&self.socket_type) {
            self.socket_type = pixel_type.to_owned();
            if let Some(data) = &mut self.data {
                data.set_subtype(PROP_PIXEL);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfacePanel {
    pub uid: i32,
    pub name: String,
    pub description: String,
    pub flag: i32,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Socket(Box<InterfaceSocket>),
    Panel(Box<InterfacePanel>),
}

impl Item {
    pub fn uid(&self) -> i32 {
        match self {
            Item::Socket(socket) => socket.uid,
            Item::Panel(panel) => panel.uid,
        }
    }
    pub fn is_panel(&self) -> bool {
        matches!(self, Item::Panel(_))
    }
    pub fn children(&self) -> &[Item] {
        match self {
            Item::Socket(_) => &[],
            Item::Panel(panel) => &panel.items,
        }
    }
    pub fn set_selected(&mut self, select: bool) {
        match self {
            Item::Socket(socket) => {
                if select {
                    socket.flag |= NODE_INTERFACE_SOCKET_SELECT;
                } else {
                    socket.flag &= !NODE_INTERFACE_SOCKET_SELECT;
                }
            }
            Item::Panel(panel) => {
                if select {
                    panel.flag |= NODE_INTERFACE_PANEL_SELECT;
                } else {
                    panel.flag &= !NODE_INTERFACE_PANEL_SELECT;
                }
            }
        }
    }
    /// Deep copy; when `next_uid` is given every item gets a fresh
    /// identifier (sockets as `Socket_<uid>`), otherwise identifiers
    /// are copied as-is.
    pub fn copy_with(&self, next_uid: Option<&mut dyn FnMut() -> i32>) -> Item {
        match self {
            Item::Socket(socket) => {
                let mut copy = (**socket).clone();
                if let Some(generate) = next_uid {
                    copy.uid = generate();
                    copy.identifier = format!("Socket_{}", copy.uid);
                }
                Item::Socket(Box::new(copy))
            }
            Item::Panel(panel) => {
                let mut copy = InterfacePanel {
                    uid: panel.uid,
                    name: panel.name.clone(),
                    description: panel.description.clone(),
                    flag: panel.flag,
                    items: Vec::new(),
                };
                match next_uid {
                    Some(generate) => {
                        copy.uid = generate();
                        for item in &panel.items {
                            copy.items.push(item.copy_with(Some(&mut *generate)));
                        }
                    }
                    None => {
                        for item in &panel.items {
                            copy.items.push(item.copy_with(None));
                        }
                    }
                }
                Item::Panel(Box::new(copy))
            }
        }
    }
    pub fn foreach_id(&self, out: &mut Vec<u64>) {
        match self {
            Item::Socket(socket) => {
                if let Some(id) = socket.data.as_ref().and_then(|d| d.id_pointer()) {
                    out.push(id);
                }
            }
            Item::Panel(panel) => {
                for item in &panel.items {
                    item.foreach_id(out);
                }
            }
        }
    }
}

impl InterfacePanel {
    pub fn contains_uid(&self, uid: i32) -> bool {
        self.items.iter().any(|item| item.uid() == uid)
    }
    pub fn contains_recursive(&self, uid: i32) -> bool {
        let mut found = false;
        self.foreach_item(true, &mut |item| {
            if item.uid() == uid {
                found = true;
                false
            } else {
                true
            }
        });
        found
    }
    /// Depth-first pre-order walk; callback returning false stops.
    pub fn foreach_item(&self, include_self: bool, callback: &mut dyn FnMut(&Item) -> bool) {
        fn walk(items: &[Item], callback: &mut dyn FnMut(&Item) -> bool) -> bool {
            for item in items {
                if !callback(item) {
                    return false;
                }
                if !walk(item.children(), callback) {
                    return false;
                }
            }
            true
        }
        if include_self {
            // The root panel itself is represented by a synthetic walk
            // of its children with the panel checked by uid callers;
            // here include_self only affects nested panels via walk.
        }
        walk(&self.items, callback);
    }
    pub fn item_position(&self, uid: i32) -> Option<usize> {
        self.items.iter().position(|item| item.uid() == uid)
    }
    pub fn item_index(&self, uid: i32) -> Option<usize> {
        let mut index = 0;
        let mut found = None;
        self.foreach_item(false, &mut |item| {
            if item.uid() == uid {
                found = Some(index);
                false
            } else {
                index += 1;
                true
            }
        });
        found
    }
    pub fn item_at_index(&self, wanted: usize) -> Option<&Item> {
        let mut index = 0;
        let mut result = None;
        self.foreach_item(false, &mut |item| {
            if index == wanted {
                result = Some(item.uid());
                false
            } else {
                index += 1;
                true
            }
        });
        result.and_then(|uid| self.find_recursive(uid))
    }
    pub fn find_recursive(&self, uid: i32) -> Option<&Item> {
        for item in &self.items {
            if item.uid() == uid {
                return Some(item);
            }
            if let Item::Panel(panel) = item {
                if let Some(found) = panel.find_recursive(uid) {
                    return Some(found);
                }
            }
        }
        None
    }
    pub fn find_parent_uid(&self, uid: i32) -> Option<i32> {
        if self.contains_uid(uid) {
            return Some(self.uid);
        }
        for item in &self.items {
            if let Item::Panel(panel) = item {
                if let Some(parent) = panel.find_parent_uid(uid) {
                    return Some(parent);
                }
            }
        }
        None
    }

    fn must_be_before(&self, a: &Item, b: &Item) -> bool {
        let sockets_above_panels =
            self.flag & NODE_INTERFACE_PANEL_ALLOW_SOCKETS_AFTER_PANELS == 0;
        if sockets_above_panels {
            if let (Item::Socket(_), Item::Panel(_)) = (a, b) {
                return true;
            }
        }
        if let (Item::Socket(sa), Item::Socket(sb)) = (a, b) {
            if sa.flag & NODE_INTERFACE_SOCKET_PANEL_TOGGLE != 0
                || sb.flag & NODE_INTERFACE_SOCKET_PANEL_TOGGLE != 0
            {
                return false;
            }
            if sa.is_output() && !sb.is_output() {
                return true;
            }
        }
        false
    }

    pub fn find_valid_insert_position(&self, item: &Item, initial_pos: i32) -> usize {
        let mut min_pos = 0usize;
        for (i, existing) in self.items.iter().enumerate() {
            if self.must_be_before(existing, item) {
                min_pos = i + 1;
            }
        }
        let mut max_pos = self.items.len();
        for (i, existing) in self.items.iter().enumerate() {
            if self.must_be_before(item, existing) {
                max_pos = i;
                break;
            }
        }
        (initial_pos.clamp(min_pos as i32, max_pos as i32)) as usize
    }

    pub fn insert_item(&mut self, item: Item, position: i32) {
        let position = self.find_valid_insert_position(&item, position);
        let position = position.min(self.items.len());
        self.items.insert(position, item);
    }
    pub fn add_item(&mut self, item: Item) {
        let end = self.items.len() as i32;
        self.insert_item(item, end);
    }
    pub fn remove_item(&mut self, uid: i32) -> Option<Item> {
        let position = self.item_position(uid)?;
        Some(self.items.remove(position))
    }
    pub fn move_item(&mut self, uid: i32, new_position: i32) -> bool {
        let Some(old_position) = self.item_position(uid) else {
            return false;
        };
        let item = self.items[old_position].clone();
        let new_position = self.find_valid_insert_position(&item, new_position);
        if old_position == new_position {
            return true;
        }
        let item = self.items.remove(old_position);
        let insert_at = if old_position < new_position {
            new_position - 1
        } else {
            new_position
        };
        self.items.insert(insert_at.min(self.items.len()), item);
        true
    }
    pub fn header_toggle_socket(&self) -> Option<&InterfaceSocket> {
        let Some(Item::Socket(socket)) = self.items.first() else {
            return None;
        };
        if !socket.is_input() || socket.flag & NODE_INTERFACE_SOCKET_PANEL_TOGGLE == 0 {
            return None;
        }
        if socket.datatype() != SOCK_BOOLEAN {
            return None;
        }
        Some(socket)
    }
}

#[derive(Clone, Debug)]
pub struct NodeTreeInterface {
    pub root_panel: InterfacePanel,
    pub next_uid: i32,
    pub active_index: i32,
    interface_changed: bool,
    items_cache_dirty: bool,
    cached_item_uids: Vec<i32>,
    cached_input_identifiers: Vec<String>,
    cached_output_identifiers: Vec<String>,
}

impl Default for NodeTreeInterface {
    fn default() -> Self {
        Self {
            root_panel: InterfacePanel {
                uid: 0,
                name: String::new(),
                description: String::new(),
                flag: 0,
                items: Vec::new(),
            },
            next_uid: 1,
            active_index: 0,
            interface_changed: true,
            items_cache_dirty: true,
            cached_item_uids: Vec::new(),
            cached_input_identifiers: Vec::new(),
            cached_output_identifiers: Vec::new(),
        }
    }
}

impl NodeTreeInterface {
    pub fn copy_data(&self) -> Self {
        let mut copy = Self::default();
        copy.root_panel.items =
            self.root_panel.items.iter().map(|item| item.copy_with(None)).collect();
        copy.active_index = self.active_index;
        copy.next_uid = self.next_uid;
        copy.tag_missing_runtime_data();
        copy
    }
    pub fn clear_items(&mut self) {
        self.root_panel.items.clear();
        self.tag_items_changed();
    }

    fn panel_mut(&mut self, parent_uid: Option<i32>) -> Option<&mut InterfacePanel> {
        fn find<'a>(panel: &'a mut InterfacePanel, uid: i32) -> Option<&'a mut InterfacePanel> {
            if panel.uid == uid {
                return Some(panel);
            }
            for item in &mut panel.items {
                if let Item::Panel(child) = item {
                    if let Some(found) = find(child, uid) {
                        return Some(found);
                    }
                }
            }
            None
        }
        match parent_uid {
            None => Some(&mut self.root_panel),
            Some(uid) => find(&mut self.root_panel, uid),
        }
    }

    fn make_socket(
        &mut self,
        name: &str,
        description: &str,
        socket_type: &str,
        flag: i32,
    ) -> Option<InterfaceSocket> {
        if socket_type.is_empty() || !is_supported_socket_type(socket_type) {
            return None;
        }
        let uid = self.next_uid;
        self.next_uid += 1;
        Some(InterfaceSocket {
            uid,
            name: name.to_owned(),
            description: description.to_owned(),
            socket_type: socket_type.to_owned(),
            identifier: format!("Socket_{uid}"),
            flag,
            default_input: DefaultInputType::Value,
            default_attribute_name: None,
            attribute_domain: 0,
            structure_type: StructureType::Auto,
            is_pixel_socket_forward_compat: false,
            data: make_socket_data(socket_type),
            properties: BTreeMap::new(),
        })
    }

    pub fn add_socket(
        &mut self,
        name: &str,
        description: &str,
        socket_type: &str,
        flag: i32,
        parent_uid: Option<i32>,
    ) -> Option<i32> {
        debug_assert!(
            flag & (NODE_INTERFACE_SOCKET_INPUT | NODE_INTERFACE_SOCKET_OUTPUT)
                != (NODE_INTERFACE_SOCKET_INPUT | NODE_INTERFACE_SOCKET_OUTPUT)
        );
        let socket = self.make_socket(name, description, socket_type, flag)?;
        let uid = socket.uid;
        self.panel_mut(parent_uid)?.add_item(Item::Socket(Box::new(socket)));
        self.tag_items_changed();
        Some(uid)
    }

    pub fn insert_socket(
        &mut self,
        name: &str,
        description: &str,
        socket_type: &str,
        flag: i32,
        parent_uid: Option<i32>,
        position: i32,
    ) -> Option<i32> {
        let socket = self.make_socket(name, description, socket_type, flag)?;
        let uid = socket.uid;
        self.panel_mut(parent_uid)?.insert_item(Item::Socket(Box::new(socket)), position);
        self.tag_items_changed();
        Some(uid)
    }

    pub fn add_panel(
        &mut self,
        name: &str,
        description: &str,
        flag: i32,
        parent_uid: Option<i32>,
    ) -> Option<i32> {
        if name.is_empty() {
            return None;
        }
        let uid = self.next_uid;
        self.next_uid += 1;
        let panel = InterfacePanel {
            uid,
            name: name.to_owned(),
            description: description.to_owned(),
            flag,
            items: Vec::new(),
        };
        self.panel_mut(parent_uid)?.add_item(Item::Panel(Box::new(panel)));
        self.tag_items_changed();
        Some(uid)
    }

    pub fn insert_panel(
        &mut self,
        name: &str,
        description: &str,
        flag: i32,
        parent_uid: Option<i32>,
        position: i32,
    ) -> Option<i32> {
        if name.is_empty() {
            return None;
        }
        let uid = self.next_uid;
        self.next_uid += 1;
        let panel = InterfacePanel {
            uid,
            name: name.to_owned(),
            description: description.to_owned(),
            flag,
            items: Vec::new(),
        };
        self.panel_mut(parent_uid)?.insert_item(Item::Panel(Box::new(panel)), position);
        self.tag_items_changed();
        Some(uid)
    }

    pub fn add_item_copy(&mut self, item: &Item, parent_uid: Option<i32>) -> Option<i32> {
        let mut next = self.next_uid;
        let copy = {
            let mut generate = || {
                let uid = next;
                next += 1;
                uid
            };
            item.copy_with(Some(&mut generate))
        };
        self.next_uid = next;
        let uid = copy.uid();
        self.panel_mut(parent_uid)?.add_item(copy);
        self.tag_items_changed();
        Some(uid)
    }

    pub fn remove_item(&mut self, uid: i32, move_content_to_parent: bool) -> bool {
        let Some(parent_uid) = self.root_panel.find_parent_uid(uid) else {
            return false;
        };
        if move_content_to_parent {
            let children: Vec<Item> = match self.root_panel.find_recursive(uid) {
                Some(item) => item.children().to_vec(),
                None => Vec::new(),
            };
            let position = self
                .panel_mut(Some(parent_uid))
                .and_then(|p| p.item_position(uid))
                .unwrap_or(0) as i32;
            for (offset, child) in children.into_iter().enumerate() {
                if let Some(panel) = self.panel_mut(Some(parent_uid)) {
                    panel.insert_item(child, position + offset as i32);
                }
            }
            // Children were cloned out; clear them from the original
            // panel so removal does not duplicate them.
            if let Some(panel) = self.panel_mut(Some(uid)) {
                panel.items.clear();
            }
        }
        let removed = self
            .panel_mut(Some(parent_uid))
            .and_then(|panel| panel.remove_item(uid))
            .is_some();
        if removed {
            self.tag_items_changed();
        }
        removed
    }

    pub fn move_item(&mut self, uid: i32, new_position: i32) -> bool {
        let Some(parent_uid) = self.root_panel.find_parent_uid(uid) else {
            return false;
        };
        let moved = self
            .panel_mut(Some(parent_uid))
            .is_some_and(|panel| panel.move_item(uid, new_position));
        if moved {
            self.tag_items_changed();
        }
        moved
    }

    pub fn move_item_to_parent(
        &mut self,
        uid: i32,
        new_parent_uid: Option<i32>,
        new_position: i32,
    ) -> bool {
        let new_parent_uid = new_parent_uid.unwrap_or(self.root_panel.uid);
        // A panel cannot move into itself or its descendants.
        if let Some(Item::Panel(panel)) = self.root_panel.find_recursive(uid) {
            if panel.contains_recursive(new_parent_uid) || uid == new_parent_uid {
                return false;
            }
        }
        let Some(parent_uid) = self.root_panel.find_parent_uid(uid) else {
            return false;
        };
        if parent_uid == new_parent_uid {
            return self.move_item(uid, new_position);
        }
        let Some(item) = self
            .panel_mut(Some(parent_uid))
            .and_then(|panel| panel.remove_item(uid))
        else {
            return false;
        };
        match self.panel_mut(Some(new_parent_uid)) {
            Some(panel) => {
                panel.insert_item(item, new_position);
                self.tag_items_changed();
                true
            }
            None => false,
        }
    }

    pub fn active_item_uid(&self) -> Option<i32> {
        self.root_panel.item_at_index(self.active_index.max(0) as usize).map(|i| i.uid())
    }
    pub fn active_item_set(&mut self, uid: Option<i32>, deselect_original: bool) {
        if deselect_original {
            if let Some(original) = self.active_item_uid() {
                self.set_selected(original, false);
            }
        }
        self.active_index = 0;
        if let Some(uid) = uid {
            if let Some(index) = self.root_panel.item_index(uid) {
                self.active_index = index as i32;
                self.set_selected(uid, true);
            }
        }
    }
    fn set_selected(&mut self, uid: i32, select: bool) {
        fn walk(items: &mut [Item], uid: i32, select: bool) -> bool {
            for item in items {
                if item.uid() == uid {
                    item.set_selected(select);
                    return true;
                }
                if let Item::Panel(panel) = item {
                    if walk(&mut panel.items, uid, select) {
                        return true;
                    }
                }
            }
            false
        }
        walk(&mut self.root_panel.items, uid, select);
    }

    pub fn foreach_id(&self) -> Vec<u64> {
        let mut out = Vec::new();
        for item in &self.root_panel.items {
            item.foreach_id(&mut out);
        }
        out
    }

    pub fn items_cache_is_available(&self) -> bool {
        !self.items_cache_dirty
    }
    pub fn ensure_items_cache(&mut self) {
        if !self.items_cache_dirty {
            return;
        }
        self.cached_item_uids.clear();
        self.cached_input_identifiers.clear();
        self.cached_output_identifiers.clear();
        let mut uids = Vec::new();
        let mut inputs = Vec::new();
        let mut outputs = Vec::new();
        self.root_panel.foreach_item(false, &mut |item| {
            uids.push(item.uid());
            if let Item::Socket(socket) = item {
                if socket.is_input() {
                    inputs.push(socket.identifier.clone());
                }
                if socket.is_output() {
                    outputs.push(socket.identifier.clone());
                }
            }
            true
        });
        self.cached_item_uids = uids;
        self.cached_input_identifiers = inputs;
        self.cached_output_identifiers = outputs;
        self.items_cache_dirty = false;
    }
    pub fn input_index_by_identifier(&self, identifier: &str) -> Option<usize> {
        debug_assert!(self.items_cache_is_available());
        self.cached_input_identifiers.iter().position(|i| i == identifier)
    }
    pub fn output_index_by_identifier(&self, identifier: &str) -> Option<usize> {
        debug_assert!(self.items_cache_is_available());
        self.cached_output_identifiers.iter().position(|i| i == identifier)
    }
    pub fn cached_item_uids(&self) -> &[i32] {
        &self.cached_item_uids
    }

    pub fn tag_interface_changed(&mut self) {
        self.interface_changed = true;
    }
    pub fn requires_dependent_tree_updates(&self) -> bool {
        self.interface_changed
    }
    pub fn tag_items_changed(&mut self) {
        self.tag_interface_changed();
        self.items_cache_dirty = true;
    }
    pub fn tag_items_changed_generic(&mut self) {
        self.tag_items_changed();
    }
    pub fn tag_item_property_changed(&mut self) {
        self.tag_interface_changed();
    }
    pub fn tag_missing_runtime_data(&mut self) {
        self.tag_items_changed();
    }
    pub fn reset_interface_changed(&mut self) {
        self.interface_changed = false;
    }
}

/// Proxy node chosen to materialise a constant interface value, with
/// the animation property that carries the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProxyNode {
    pub idname: &'static str,
    pub anim_property: &'static str,
    pub hidden_sockets: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Shader,
    Geometry,
    Composit,
    Texture,
    Undefined,
    Custom,
}

pub fn proxy_const_input_node(datatype: i16, tree: TreeKind) -> Option<ProxyNode> {
    let proxy = |idname, anim_property| Some(ProxyNode { idname, anim_property, hidden_sockets: &[] });
    match datatype {
        SOCK_FLOAT => proxy("ShaderNodeValue", "default_value"),
        SOCK_VECTOR => proxy("FunctionNodeInputVector", "vector"),
        SOCK_INT_VECTOR => proxy("FunctionNodeInputIntVector", "vector"),
        SOCK_RGBA => match tree {
            TreeKind::Composit => proxy("CompositorNodeRGB", "default_value"),
            TreeKind::Shader => proxy("ShaderNodeRGB", "default_value"),
            TreeKind::Geometry => proxy("FunctionNodeInputColor", "value"),
            _ => None,
        },
        SOCK_BOOLEAN => proxy("FunctionNodeInputBool", "boolean"),
        SOCK_INT => proxy("FunctionNodeInputInt", "integer"),
        SOCK_STRING => proxy("FunctionNodeInputString", "string"),
        SOCK_OBJECT => proxy("GeometryNodeInputObject", "object"),
        SOCK_IMAGE => proxy("GeometryNodeInputImage", "image"),
        SOCK_COLLECTION => proxy("GeometryNodeInputCollection", "collection"),
        SOCK_MATERIAL => proxy("GeometryNodeInputMaterial", "material"),
        SOCK_ROTATION => proxy("FunctionNodeInputRotation", "rotation_euler"),
        SOCK_MENU => proxy("FunctionNodeInputMenu", "value"),
        SOCK_FONT => proxy("GeometryNodeInputFont", "font"),
        SOCK_SOUND => proxy("GeometryNodeInputSound", "sound"),
        _ => None,
    }
}

pub fn proxy_implicit_input_node(
    datatype: i16,
    default_input: DefaultInputType,
    tree: TreeKind,
) -> Option<ProxyNode> {
    use DefaultInputType::*;
    let scene_frame = || match tree {
        TreeKind::Composit => Some(ProxyNode {
            idname: "CompositorNodeSceneTime",
            anim_property: "",
            hidden_sockets: &["Seconds"],
        }),
        TreeKind::Geometry => Some(ProxyNode {
            idname: "GeometryNodeInputSceneTime",
            anim_property: "",
            hidden_sockets: &["Seconds"],
        }),
        _ => None,
    };
    let plain = |idname| Some(ProxyNode { idname, anim_property: "", hidden_sockets: &[] });
    match (datatype, default_input) {
        (SOCK_OBJECT, SelfObject) => plain("GeometryNodeSelfObject"),
        (SOCK_FLOAT, SceneFrame) | (SOCK_INT, SceneFrame) => scene_frame(),
        (SOCK_VECTOR, NormalField) => Some(ProxyNode {
            idname: "GeometryNodeInputNormal",
            anim_property: "",
            hidden_sockets: &["True Normal"],
        }),
        (SOCK_VECTOR, PositionField) => plain("GeometryNodeInputPosition"),
        (SOCK_VECTOR, HandleLeftField) => Some(ProxyNode {
            idname: "GeometryNodeInputCurveHandlePositions",
            anim_property: "",
            hidden_sockets: &["Relative", "Right"],
        }),
        (SOCK_VECTOR, HandleRightField) => Some(ProxyNode {
            idname: "GeometryNodeInputCurveHandlePositions",
            anim_property: "",
            hidden_sockets: &["Relative", "Left"],
        }),
        (SOCK_INT, IndexField) => plain("GeometryNodeInputIndex"),
        (SOCK_INT, IdIndexField) => plain("GeometryNodeInputID"),
        (SOCK_MATRIX, InstanceTransformField) => plain("GeometryNodeInstanceTransform"),
        _ => None,
    }
}

/// Converter proxy for a datatype, if a static type exists for it.
pub fn proxy_converter_node(datatype: i16) -> Option<ProxyNode> {
    static_socket_type(datatype, PROP_NONE, 0)?;
    Some(ProxyNode {
        idname: "NodeImplicitConversion",
        anim_property: "default_value",
        hidden_sockets: &[],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interface_with_io() -> (NodeTreeInterface, i32, i32) {
        let mut interface = NodeTreeInterface::default();
        let input = interface
            .add_socket("Value", "", "NodeSocketFloat", NODE_INTERFACE_SOCKET_INPUT, None)
            .unwrap();
        let output = interface
            .add_socket("Result", "", "NodeSocketFloat", NODE_INTERFACE_SOCKET_OUTPUT, None)
            .unwrap();
        (interface, input, output)
    }

    #[test]
    fn outputs_sort_above_inputs() {
        let (mut interface, input, output) = interface_with_io();
        interface.ensure_items_cache();
        // Output was inserted after the input but must come first.
        assert_eq!(interface.cached_item_uids(), &[output, input]);
        assert_eq!(interface.input_index_by_identifier("Socket_1"), Some(0));
        assert!(interface.requires_dependent_tree_updates());
        interface.reset_interface_changed();
        assert!(!interface.requires_dependent_tree_updates());
    }

    #[test]
    fn panels_after_sockets_and_header_toggle() {
        let mut interface = NodeTreeInterface::default();
        let panel = interface.add_panel("Group", "", 0, None).unwrap();
        let socket = interface
            .add_socket("Value", "", "NodeSocketFloat", NODE_INTERFACE_SOCKET_INPUT, None)
            .unwrap();
        interface.ensure_items_cache();
        assert_eq!(interface.cached_item_uids(), &[socket, panel]);

        let toggle = interface
            .add_socket(
                "Enabled",
                "",
                "NodeSocketBool",
                NODE_INTERFACE_SOCKET_INPUT | NODE_INTERFACE_SOCKET_PANEL_TOGGLE,
                Some(panel),
            )
            .unwrap();
        let Some(Item::Panel(panel_item)) = interface.root_panel.find_recursive(panel) else {
            panic!()
        };
        assert_eq!(panel_item.header_toggle_socket().map(|s| s.uid), Some(toggle));
    }

    #[test]
    fn copy_gets_fresh_identifiers_and_remove_moves_children() {
        let (mut interface, input, _output) = interface_with_io();
        let item = interface.root_panel.find_recursive(input).unwrap().clone();
        let copied = interface.add_item_copy(&item, None).unwrap();
        assert_ne!(copied, input);
        let panel = interface.add_panel("P", "", 0, None).unwrap();
        assert!(interface.move_item_to_parent(copied, Some(panel), 0));
        assert!(!interface.move_item_to_parent(panel, Some(panel), 0));
        assert!(interface.remove_item(panel, true));
        assert!(interface.root_panel.find_recursive(copied).is_some());
    }

    #[test]
    fn set_socket_type_resets_unsupported_structure() {
        let (mut interface, input, _) = interface_with_io();
        let item = interface.root_panel.find_recursive(input).unwrap().clone();
        let Item::Socket(mut socket) = item else { panic!() };
        socket.structure_type = StructureType::Grid;
        assert!(socket.set_socket_type("NodeSocketString"));
        assert_eq!(socket.structure_type, StructureType::Auto);
        assert!(!socket.set_socket_type("NodeSocketNope"));
        assert!(is_supported_socket_type("NodeSocketFloatFactor"));
        assert!(!is_supported_socket_type("NodeSocketNope"));
    }

    #[test]
    fn pixel_subtype_round_trip() {
        let mut socket = InterfaceSocket {
            uid: 1,
            name: "X".into(),
            description: String::new(),
            socket_type: "NodeSocketFloatPixel".into(),
            identifier: "Socket_1".into(),
            flag: NODE_INTERFACE_SOCKET_INPUT,
            default_input: DefaultInputType::Value,
            default_attribute_name: None,
            attribute_domain: 0,
            structure_type: StructureType::Auto,
            is_pixel_socket_forward_compat: false,
            data: make_socket_data("NodeSocketFloatPixel"),
            properties: BTreeMap::new(),
        };
        assert_eq!(socket.pixel_forward_compat_write_type(), Some("NodeSocketFloat"));
        assert_eq!(socket.data.as_ref().unwrap().subtype(), Some(PROP_NONE));
        socket.pixel_forward_compat_restore();
        assert_eq!(socket.data.as_ref().unwrap().subtype(), Some(PROP_PIXEL));
        socket.socket_type = "NodeSocketFloat".into();
        socket.is_pixel_socket_forward_compat = true;
        socket.pixel_forward_compat_read();
        assert_eq!(socket.socket_type, "NodeSocketFloatPixel");
    }

    #[test]
    fn proxy_selection() {
        assert_eq!(
            proxy_const_input_node(SOCK_RGBA, TreeKind::Geometry).unwrap().idname,
            "FunctionNodeInputColor"
        );
        assert!(proxy_const_input_node(SOCK_GEOMETRY, TreeKind::Geometry).is_none());
        let implicit = proxy_implicit_input_node(
            SOCK_VECTOR,
            DefaultInputType::HandleLeftField,
            TreeKind::Geometry,
        )
        .unwrap();
        assert_eq!(implicit.hidden_sockets, &["Relative", "Right"]);
        assert!(proxy_converter_node(SOCK_FLOAT).is_some());
    }
}

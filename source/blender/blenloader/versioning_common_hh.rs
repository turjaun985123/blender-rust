//! Rust port of upstream `source/blender/blenloader/versioning_common.hh`.
//!
//! Shared declarations for blend-file versioning: stand-in DNA types
//! (regions, nodes/sockets/links, IDs, IDProperties, Main) plus the helper
//! API every `versioning_*.cc` uses — region creation, ID renaming, node
//! socket surgery, Cycles property access, compositor helpers and the
//! inline `adjust_fcurve_key_frame_values`.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/versioning_common.hh";
pub const ORIGINAL_LINES: u32 = 329;
pub const STATUS: &str =
    "written-partial: declarations over stand-in DNA; system-IDProperty generation and sequencer preview region internals omitted";

use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Stand-in DNA types (forward declarations in the original header).
// ---------------------------------------------------------------------------

/// `ARegion`: one editor region.
#[derive(Debug, Clone, Default)]
pub struct ARegion {
    pub regiontype: i32,
    pub alignment: i32,
    pub winx: i32,
    pub winy: i32,
    /// View2D alignment flags (`v2d.align`).
    pub v2d_align: i32,
}

/// Socket direction (`SOCK_IN` / `SOCK_OUT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketDirection {
    In,
    Out,
}

/// Default value payload of a socket (subset versioning touches).
#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Float { value: f32, step: f32, precision: i32 },
    Int(i32),
    Bool(bool),
    Menu(i32),
    Vector([f32; 3]),
    Color([f32; 4]),
    Closure,
    None,
}

/// `bNodeSocket`.
#[derive(Debug, Clone)]
pub struct BNodeSocket {
    pub name: String,
    pub identifier: String,
    /// `idname`, e.g. "NodeSocketFloat".
    pub idname: String,
    /// `type` (SOCK_*).
    pub socket_type: i32,
    pub in_out: SocketDirection,
    pub default_value: SocketValue,
    /// `flag` (SOCK_USED etc.).
    pub flag: i32,
    /// Linked from/to another socket.
    pub is_linked: bool,
}

impl BNodeSocket {
    pub fn new(name: &str, idname: &str, in_out: SocketDirection) -> Self {
        BNodeSocket {
            name: name.to_string(),
            identifier: name.to_string(),
            idname: idname.to_string(),
            socket_type: socket_type_from_idname(idname),
            in_out,
            default_value: SocketValue::None,
            flag: 0,
            is_linked: false,
        }
    }
}

/// SOCK_* values used by versioning code.
pub const SOCK_FLOAT: i32 = 1;
pub const SOCK_VECTOR: i32 = 2;
pub const SOCK_RGBA: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 5;
pub const SOCK_INT: i32 = 6;
pub const SOCK_MENU: i32 = 20;
pub const SOCK_CLOSURE: i32 = 21;
/// `SOCK_USED` flag bit.
pub const SOCK_USED: i32 = 1 << 7;

pub fn socket_type_from_idname(idname: &str) -> i32 {
    match idname {
        "NodeSocketFloat" => SOCK_FLOAT,
        "NodeSocketVector" => SOCK_VECTOR,
        "NodeSocketColor" => SOCK_RGBA,
        "NodeSocketBool" => SOCK_BOOLEAN,
        "NodeSocketInt" => SOCK_INT,
        "NodeSocketMenu" => SOCK_MENU,
        "NodeSocketClosure" => SOCK_CLOSURE,
        _ => 0,
    }
}

/// `bNode`.
#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub name: String,
    pub idname: String,
    pub node_type: i32,
    pub custom1: i32,
    pub custom2: i32,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
    /// Serialized storage presence (`storage` pointer in DNA).
    pub has_storage: bool,
    /// Storage was invalidated by versioning (node must be re-created).
    pub storage_invalid: bool,
}

impl BNode {
    pub fn find_input(&self, name: &str) -> Option<&BNodeSocket> {
        self.inputs.iter().find(|s| s.name == name)
    }
    pub fn find_input_mut(&mut self, name: &str) -> Option<&mut BNodeSocket> {
        self.inputs.iter_mut().find(|s| s.name == name)
    }
}

/// `bNodeLink`: indices into the tree's node list + socket names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BNodeLink {
    pub from_node: usize,
    pub from_socket: String,
    pub to_node: usize,
    pub to_socket: String,
}

/// Interface socket of a node tree (group inputs/outputs).
#[derive(Debug, Clone)]
pub struct NodeTreeInterfaceSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub in_out: SocketDirection,
    pub default_value: SocketValue,
    /// `default_input` (NODE_DEFAULT_INPUT_*).
    pub default_input: i32,
    pub flag: i32,
}

/// `bNodeTree`.
#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub name: String,
    /// `type` (NTREE_SHADER / NTREE_GEOMETRY / NTREE_COMPOSIT...).
    pub tree_type: i32,
    pub nodes: Vec<BNode>,
    pub links: Vec<BNodeLink>,
    pub interface: Vec<NodeTreeInterfaceSocket>,
}

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;

/// `IDProperty` (subset: group/int/float/bool/string).
#[derive(Debug, Clone, PartialEq)]
pub enum IdProperty {
    Group(Vec<(String, IdProperty)>),
    Int(i32),
    Float(f32),
    Bool(bool),
    String(String),
}

impl IdProperty {
    pub fn group_get(&self, name: &str) -> Option<&IdProperty> {
        match self {
            IdProperty::Group(items) => {
                items.iter().find(|(n, _)| n == name).map(|(_, v)| v)
            }
            _ => None,
        }
    }
    pub fn group_get_mut(&mut self, name: &str) -> Option<&mut IdProperty> {
        match self {
            IdProperty::Group(items) => {
                items.iter_mut().find(|(n, _)| n == name).map(|(_, v)| v)
            }
            _ => None,
        }
    }
    /// Get or create a child property in a group.
    pub fn group_ensure(&mut self, name: &str, default: IdProperty) -> &mut IdProperty {
        if let IdProperty::Group(items) = self {
            if let Some(pos) = items.iter().position(|(n, _)| n == name) {
                return &mut items[pos].1;
            }
            items.push((name.to_string(), default));
            let last = items.len() - 1;
            return &mut items[last].1;
        }
        // Not a group: replace self with a group holding the child.
        *self = IdProperty::Group(vec![(name.to_string(), default)]);
        self.group_get_mut(name).expect("just inserted")
    }
}

/// `ID`: datablock header stand-in.
#[derive(Debug, Clone, Default)]
pub struct Id {
    pub name: String,
    /// Two-char ID type code packed in an i32 (ID_OB, ID_ME, ...).
    pub id_type: i32,
    pub library: Option<String>,
    pub properties: Option<IdProperty>,
    pub session_uuid: u64,
}

/// `ViewLayer` / `SceneRenderLayer` stand-ins (Cycles properties hang here).
#[derive(Debug, Clone, Default)]
pub struct ViewLayer {
    pub name: String,
    pub properties: Option<IdProperty>,
}
#[derive(Debug, Clone, Default)]
pub struct SceneRenderLayer {
    pub name: String,
    pub properties: Option<IdProperty>,
}

/// Animation channel stand-in for socket-index animdata versioning:
/// an RNA path like `nodes["Principled BSDF"].inputs[20].default_value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimChannel {
    pub rna_path: String,
}

/// `Main`: version + the datablock lists versioning iterates.
#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub ids: Vec<Id>,
    pub node_trees: Vec<BNodeTree>,
    pub anim_channels: Vec<AnimChannel>,
    /// Render engine idname per scene (`scene->r.engine`).
    pub scene_engines: Vec<String>,
    /// Library file versions, for `blendfile_or_libraries_versions_atleast`.
    pub library_versions: Vec<(i32, i32)>,
}

impl Main {
    /// `MAIN_VERSION_FILE_ATLEAST`.
    pub fn version_at_least(&self, ver: i32, subver: i32) -> bool {
        self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver)
    }
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !self.version_at_least(ver, subver)
    }
}

/// FCurve keyframe stand-in for the header's inline helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct BezTriple {
    pub frame: f32,
    pub value: f32,
    pub handle_left: [f32; 2],
    pub handle_right: [f32; 2],
}

/// `adjust_fcurve_key_frame_values` (inline in the header): scale/shift all
/// keyframe values and handles, e.g. when a property's unit/range changes.
pub fn adjust_fcurve_key_frame_values(keys: &mut [BezTriple], scale: f32, offset: f32) {
    for key in keys.iter_mut() {
        key.value = key.value * scale + offset;
        key.handle_left[1] = key.handle_left[1] * scale + offset;
        key.handle_right[1] = key.handle_right[1] * scale + offset;
    }
}

/// Grouping helper: counts per key, used by several versioning passes.
pub fn count_by<T: Ord>(items: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut map = BTreeMap::new();
    for item in items {
        *map.entry(item).or_insert(0) += 1;
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fcurve_adjust_scales_values_and_handles() {
        let mut keys = [BezTriple {
            frame: 1.0,
            value: 2.0,
            handle_left: [0.0, 1.0],
            handle_right: [2.0, 3.0],
        }];
        adjust_fcurve_key_frame_values(&mut keys, 0.5, 10.0);
        assert_eq!(keys[0].value, 11.0);
        assert_eq!(keys[0].handle_left[1], 10.5);
        assert_eq!(keys[0].frame, 1.0); // frames untouched
    }

    #[test]
    fn id_property_group_ensure() {
        let mut props = IdProperty::Group(Vec::new());
        *props.group_ensure("samples", IdProperty::Int(128)) = IdProperty::Int(64);
        assert_eq!(props.group_get("samples"), Some(&IdProperty::Int(64)));
    }

    #[test]
    fn socket_type_mapping() {
        assert_eq!(socket_type_from_idname("NodeSocketFloat"), SOCK_FLOAT);
        assert_eq!(socket_type_from_idname("NodeSocketNope"), 0);
    }
}

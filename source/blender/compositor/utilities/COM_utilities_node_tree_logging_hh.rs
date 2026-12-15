//! Rust port of upstream Blender file `source/blender/compositor/utilities/COM_utilities_node_tree_logging.hh`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Node-tree evaluation logging interface. Omission: eval-log and
//! allocator types are local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/utilities/COM_utilities_node_tree_logging.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: eval-log/allocator types are local stand-ins; declaration only upstream";

/// Result value kinds, mirroring the head of `ResultType` in
/// COM_result.hh (order verified against that header); only the
/// enumerators verified against that header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultType {
    Float,
    Float2,
    Float3,
    Float4,
    Color,
    Int,
    Int2,
    Int3,
    Int4,
    Bool,
    Float4x4,
    Menu,
    Quaternion,
    // Single-value-only types.
    String,
    Object,
    Image,
    Font,
    Scene,
    Text,
    Mask,
    Bundle,
    Closure,
}

impl ResultType {
    pub fn type_name(&self) -> &str {
        match self {
            Self::Float => "Float",
            Self::Float2 => "Float2",
            Self::Float3 => "Float3",
            Self::Float4 => "Float4",
            Self::Color => "Color",
            Self::Int => "Int",
            Self::Int2 => "Int2",
            Self::Int3 => "Int3",
            Self::Int4 => "Int4",
            Self::Bool => "Bool",
            Self::Float4x4 => "Float4x4",
            Self::Menu => "Menu",
            Self::Quaternion => "Quaternion",
            Self::String => "String",
            Self::Object => "Object",
            Self::Image => "Image",
            Self::Font => "Font",
            Self::Scene => "Scene",
            Self::Text => "Text",
            Self::Mask => "Mask",
            Self::Bundle => "Bundle",
            Self::Closure => "Closure",
        }
    }
}

/// Domain metadata recorded for image-like results; local stand-in
/// for the compositor `Domain` plus its realization options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Domain {
    pub data_size: [i32; 2],
    pub display_size: [i32; 2],
    pub data_offset: [i32; 2],
    pub pixel_size: f32,
    pub transformation: [[f32; 3]; 3],
    pub interpolation: String,
    pub extension_x: String,
    pub extension_y: String,
}

/// Local stand-in for a compositor `Result`.
#[derive(Clone, Debug)]
pub struct Result {
    pub allocated: bool,
    pub is_single_value: bool,
    pub result_type: ResultType,
    pub domain: Domain,
    pub precision: String,
    /// Bundle items as `(key, item result type)` when type is Bundle.
    pub bundle_items: Vec<(String, ResultType)>,
    /// Closure zone sockets as `(name, type name, available)` for
    /// inputs (zone input node's outputs) and outputs (zone output
    /// node's inputs); `None` for a null closure.
    pub closure: Option<ClosureInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct ClosureInfo {
    pub inputs: Vec<(String, String, bool)>,
    pub outputs: Vec<(String, String, bool)>,
    pub owner_tree_id: u64,
    pub output_node_identifier: i32,
    pub compute_context_hash: u64,
}

/// One logged socket value: `(node identifier, socket index, log)`.
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValueLog {
    Image(ImageInfoLog),
    Bundle(Vec<(String, String)>),
    Closure(ClosureValueLog),
    SingleValue(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageInfoLog {
    pub data_size: [i32; 2],
    pub display_size: [i32; 2],
    pub data_offset: [i32; 2],
    pub pixel_size: f32,
    pub transformation: [[f32; 3]; 3],
    pub interpolation: String,
    pub extension_x: String,
    pub extension_y: String,
    pub precision: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClosureValueLog {
    pub inputs: Vec<(String, String)>,
    pub outputs: Vec<(String, String)>,
    /// `(owner tree, output node identifier, compute context hash)`.
    pub source_location: Option<(u64, i32, u64)>,
}

/// Local stand-in for `nodes::eval_log::NodeTreeLogger`: collects
/// input/output socket values keyed by node and socket index.
#[derive(Clone, Debug, Default)]
pub struct NodeTreeLogger {
    pub input_socket_values: Vec<(i32, i32, SocketValueLog)>,
    pub output_socket_values: Vec<(i32, i32, SocketValueLog)>,
}

/// Socket direction, mirroring `SOCK_IN` / `SOCK_OUT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketDirection {
    In,
    Out,
}

/// Local stand-in for `bNodeSocket` fields used by the logger.
#[derive(Clone, Copy, Debug)]
pub struct NodeSocket {
    pub owner_node_identifier: i32,
    pub index: i32,
    pub direction: SocketDirection,
}

/// Local stand-in for the compositor `Context` (only threaded
/// through to bundle item resolution upstream).
#[derive(Clone, Copy, Debug, Default)]
pub struct Context;

/// Interface declared by the header; implemented in the `.cc` port.
pub trait ResultLogger {
    fn log_result(&mut self, context: &Context, socket: &NodeSocket, result: &Result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_names() {
        assert_eq!(ResultType::Closure.type_name(), "Closure");
        assert_eq!(ResultType::Bundle.type_name(), "Bundle");
    }
}

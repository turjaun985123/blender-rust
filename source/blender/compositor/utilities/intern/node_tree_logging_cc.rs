//! Rust port of upstream Blender file `source/blender/compositor/utilities/intern/node_tree_logging.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Logs compositor results into the node-tree evaluation log:
//! image domain info, closure/bundle structure, or single values.
//! Omission: eval-log allocator/`destruct_ptr` and bundle-item
//! resolution are local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/utilities/intern/node_tree_logging.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 119;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: eval-log allocator/destruct_ptr and BundleItem resolution are local stand-ins";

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

fn get_image_info_log(result: &Result) -> ImageInfoLog {
    let domain = &result.domain;
    ImageInfoLog {
        data_size: domain.data_size,
        display_size: domain.display_size,
        data_offset: domain.data_offset,
        pixel_size: domain.pixel_size,
        transformation: domain.transformation,
        interpolation: domain.interpolation.clone(),
        extension_x: domain.extension_x.clone(),
        extension_y: domain.extension_y.clone(),
        precision: result.precision.clone(),
    }
}

fn get_bundle_info_log(result: &Result) -> Vec<(String, String)> {
    result
        .bundle_items
        .iter()
        .map(|(key, ty)| (key.clone(), ty.type_name().to_string()))
        .collect()
}

fn get_closure_info_log(result: &Result) -> ClosureValueLog {
    let Some(closure) = &result.closure else {
        return ClosureValueLog::default();
    };
    let available = |sockets: &[(String, String, bool)]| {
        sockets
            .iter()
            .filter(|(_, _, is_available)| *is_available)
            .map(|(name, type_name, _)| (name.clone(), type_name.clone()))
            .collect()
    };
    ClosureValueLog {
        inputs: available(&closure.inputs),
        outputs: available(&closure.outputs),
        source_location: Some((
            closure.owner_tree_id,
            closure.output_node_identifier,
            closure.compute_context_hash,
        )),
    }
}

/// Log `result` as the value of `socket`: unallocated results are
/// skipped; image-like results log domain info, single-value
/// closure/bundle results log their structure, and other single
/// values log the value itself (here its type name).
pub fn log_result(logger: &mut NodeTreeLogger, socket: &NodeSocket, result: &Result) {
    if !result.allocated {
        return;
    }
    let log = if !result.is_single_value {
        SocketValueLog::Image(get_image_info_log(result))
    } else if result.result_type == ResultType::Closure {
        SocketValueLog::Closure(get_closure_info_log(result))
    } else if result.result_type == ResultType::Bundle {
        SocketValueLog::Bundle(get_bundle_info_log(result))
    } else {
        SocketValueLog::SingleValue(result.result_type.type_name().to_string())
    };
    let values = match socket.direction {
        SocketDirection::In => &mut logger.input_socket_values,
        SocketDirection::Out => &mut logger.output_socket_values,
    };
    values.push((socket.owner_node_identifier, socket.index, log));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(allocated: bool, single: bool, ty: ResultType) -> Result {
        Result {
            allocated,
            is_single_value: single,
            result_type: ty,
            domain: Domain::default(),
            precision: "Full".into(),
            bundle_items: Vec::new(),
            closure: None,
        }
    }

    fn socket(direction: SocketDirection) -> NodeSocket {
        NodeSocket { owner_node_identifier: 5, index: 2, direction }
    }

    #[test]
    fn unallocated_is_skipped() {
        let mut logger = NodeTreeLogger::default();
        log_result(&mut logger, &socket(SocketDirection::Out),
                   &result(false, false, ResultType::Color));
        assert!(logger.output_socket_values.is_empty());
    }

    #[test]
    fn routing_by_kind_and_direction() {
        let mut logger = NodeTreeLogger::default();
        log_result(&mut logger, &socket(SocketDirection::In),
                   &result(true, false, ResultType::Color));
        assert!(matches!(logger.input_socket_values[0].2, SocketValueLog::Image(_)));
        log_result(&mut logger, &socket(SocketDirection::Out),
                   &result(true, true, ResultType::Float));
        assert_eq!(logger.output_socket_values[0].0, 5);
        assert_eq!(logger.output_socket_values[0].2,
                   SocketValueLog::SingleValue("Float".into()));
        // Null closure logs empty inputs/outputs and no location.
        log_result(&mut logger, &socket(SocketDirection::Out),
                   &result(true, true, ResultType::Closure));
        assert_eq!(logger.output_socket_values[1].2,
                   SocketValueLog::Closure(ClosureValueLog::default()));
    }

    #[test]
    fn bundle_items_log_type_names() {
        let mut logger = NodeTreeLogger::default();
        let mut bundle = result(true, true, ResultType::Bundle);
        bundle.bundle_items = vec![("depth".into(), ResultType::Float)];
        log_result(&mut logger, &socket(SocketDirection::Out), &bundle);
        assert_eq!(logger.output_socket_values[0].2,
                   SocketValueLog::Bundle(vec![("depth".into(), "Float".into())]));
    }
}

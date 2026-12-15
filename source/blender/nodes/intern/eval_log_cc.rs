//! Rust port of `source/blender/nodes/intern/eval_log.cc` (upstream
//! 7d892b4e). Evaluation log: per-socket value logs (geometry/field/
//! grid/bundle/closure/list/image/string), node warnings with
//! propagation, execution times, viewer logs, used named attributes,
//! debug messages, gizmo nodes, layer names and image previews, reduced
//! from tree loggers into tree logs. Values are stand-in records; the
//! reduction rules mirror upstream.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/eval_log.cc";
pub const ORIGINAL_LINES: u32 = 1214;
pub const STATUS: &str =
    "written-partial: real geometry/field/image values and editor context lookup omitted (log-record stand-ins)";

/// Strings longer than this are truncated in the log.
pub const STRING_LOG_MAX_LENGTH: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringLog {
    pub value: String,
    pub truncated: bool,
}

impl StringLog {
    pub fn new(string: &str) -> Self {
        if string.len() <= STRING_LOG_MAX_LENGTH {
            return Self { value: string.to_string(), truncated: false };
        }
        // Cut at a UTF-8 boundary at or before the limit.
        let mut end = STRING_LOG_MAX_LENGTH;
        while !string.is_char_boundary(end) {
            end -= 1;
        }
        Self { value: string[..end].to_string(), truncated: true }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInfoLog {
    pub type_name: String,
    /// Field input tooltips, sorted natural case-insensitive.
    pub input_tooltips: Vec<String>,
}

impl FieldInfoLog {
    pub fn new(type_name: &str, mut input_tooltips: Vec<String>) -> Self {
        input_tooltips.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        Self { type_name: type_name.to_string(), input_tooltips }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentType {
    Curve,
    Instance,
    Mesh,
    PointCloud,
    GreasePencil,
    Volume,
    Edit,
}

/// Component order used for attribute gathering upstream.
pub const ATTRIBUTE_COMPONENT_ORDER: [ComponentType; 6] = [
    ComponentType::Curve,
    ComponentType::Instance,
    ComponentType::Mesh,
    ComponentType::PointCloud,
    ComponentType::GreasePencil,
    ComponentType::Volume,
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeometryInfoLog {
    pub name: String,
    /// (name, domain, data type), deduplicated by name, anonymous skipped.
    pub attributes: Vec<(String, String, String)>,
    pub component_types: Vec<ComponentType>,
    pub mesh: Option<(usize, usize, usize)>, // verts, edges, faces
    pub curve: Option<(usize, usize)>,       // points, splines
    pub point_cloud_points: Option<usize>,
    pub instances: Option<usize>,
    pub volume_grids: Vec<(String, String)>,
    pub grease_pencil_layers: Option<Vec<String>>,
    pub edit_gizmo_transforms: Option<usize>,
}

pub fn is_anonymous_attribute(name: &str) -> bool {
    name.starts_with('.')
}

impl GeometryInfoLog {
    pub fn collect_attributes(
        &mut self,
        attributes: &[(String, String, String)],
    ) {
        for attribute in attributes {
            if is_anonymous_attribute(&attribute.0) {
                continue;
            }
            if self.attributes.iter().any(|a| a.0 == attribute.0) {
                continue;
            }
            self.attributes.push(attribute.clone());
        }
    }

    pub fn layer_names(&self) -> Vec<String> {
        self.grease_pencil_layers.clone().unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridInfoLog {
    pub is_empty: bool,
}

impl GridInfoLog {
    /// Without OpenVDB (or unknown grid type) upstream reports empty.
    pub fn new(is_empty: Option<bool>) -> Self {
        Self { is_empty: is_empty.unwrap_or(true) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BundleValueLog {
    /// (key, type label) per bundle item.
    pub items: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureValueLog {
    pub inputs: Vec<(String, String)>,
    pub outputs: Vec<(String, String)>,
    /// (tree session uid, closure output node id, context hash)
    pub source: Option<(u32, i32, u64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListInfoLog {
    pub size: usize,
}

impl ListInfoLog {
    pub fn new(size: Option<usize>) -> Self {
        Self { size: size.unwrap_or(0) }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageInfoLog {
    pub data_size: [i32; 2],
    pub display_size: [i32; 2],
    pub data_offset: [i32; 2],
    pub pixel_size: [f32; 2],
    pub interpolation: String,
    pub extension_x: String,
    pub extension_y: String,
    pub precision: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ValueLog {
    Generic(String),
    String(StringLog),
    Field(FieldInfoLog),
    Geometry(GeometryInfoLog),
    Grid(GridInfoLog),
    Bundle(BundleValueLog),
    Closure(ClosureValueLog),
    List(ListInfoLog),
    Image(ImageInfoLog),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WarningType {
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NodeWarning {
    pub warning_type: WarningType,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningPropagation {
    All,
    ErrorsAndWarnings,
    ErrorsOnly,
    None,
}

pub fn warning_is_propagated(propagation: WarningPropagation, ty: WarningType) -> bool {
    match propagation {
        WarningPropagation::All => true,
        WarningPropagation::ErrorsAndWarnings => ty != WarningType::Info,
        WarningPropagation::ErrorsOnly => ty == WarningType::Error,
        WarningPropagation::None => false,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NamedAttributeUsage {
    pub read: bool,
    pub write: bool,
    pub remove: bool,
}

impl NamedAttributeUsage {
    fn merge(&mut self, other: NamedAttributeUsage) {
        self.read |= other.read;
        self.write |= other.write;
        self.remove |= other.remove;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeLog {
    pub warnings: Vec<NodeWarning>,
    pub execution_time: f64,
    pub input_values: BTreeMap<usize, ValueLog>,
    pub output_values: BTreeMap<usize, ValueLog>,
    pub used_named_attributes: BTreeMap<String, NamedAttributeUsage>,
    pub debug_messages: Vec<String>,
    pub has_image_preview: bool,
}

/// Raw records collected during evaluation (one tree logger).
#[derive(Clone, Debug, Default)]
pub struct TreeLogger {
    pub parent_node_id: Option<i32>,
    pub children_hashes: Vec<u64>,
    pub node_warnings: Vec<(i32, NodeWarning)>,
    pub node_execution_times: Vec<(i32, f64)>,
    pub execution_time: f64,
    pub input_socket_values: Vec<(i32, usize, ValueLog)>,
    pub output_socket_values: Vec<(i32, usize, ValueLog)>,
    pub viewer_node_logs: Vec<(i32, ViewerNodeLog)>,
    pub used_named_attributes: Vec<(i32, String, NamedAttributeUsage)>,
    pub debug_messages: Vec<(i32, String)>,
    pub evaluated_gizmo_nodes: Vec<i32>,
    pub node_image_previews: Vec<i32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewerNodeLog {
    /// (identifier, value) items; geometry item is the main geometry.
    pub items: Vec<(String, ValueLog)>,
}

impl ViewerNodeLog {
    pub fn main_geometry(&self) -> Option<&GeometryInfoLog> {
        self.items.iter().find_map(|(_, value)| match value {
            ValueLog::Geometry(geometry) => Some(geometry),
            _ => None,
        })
    }
}

/// Reduced log for one tree (children reduced separately upstream).
#[derive(Clone, Debug, Default)]
pub struct NodeTreeLog {
    pub loggers: Vec<TreeLogger>,
    pub node_logs: BTreeMap<i32, NodeLog>,
    pub all_warnings: Vec<NodeWarning>,
    pub execution_time: f64,
    pub viewer_node_logs: BTreeMap<i32, ViewerNodeLog>,
    pub existing_attributes: Vec<(String, String, String)>,
    pub used_named_attributes: BTreeMap<String, NamedAttributeUsage>,
    pub evaluated_gizmo_nodes: Vec<i32>,
    pub all_layer_names: Vec<String>,
    reduced_warnings: bool,
    reduced_times: bool,
    reduced_values: bool,
    reduced_viewers: bool,
    reduced_existing: bool,
    reduced_used_named: bool,
    reduced_debug: bool,
    reduced_gizmos: bool,
    reduced_layers: bool,
    reduced_previews: bool,
}

impl NodeTreeLog {
    pub fn new(loggers: Vec<TreeLogger>) -> Self {
        Self { loggers, ..Default::default() }
    }

    pub fn children_hashes(&self) -> Vec<u64> {
        let mut hashes = Vec::new();
        for logger in &self.loggers {
            for hash in &logger.children_hashes {
                if !hashes.contains(hash) {
                    hashes.push(*hash);
                }
            }
        }
        hashes
    }

    pub fn find_node_log(&self, identifier: i32) -> Option<&NodeLog> {
        self.node_logs.get(&identifier)
    }

    pub fn lookup_or_add_node_log(&mut self, identifier: i32) -> &mut NodeLog {
        self.node_logs.entry(identifier).or_default()
    }

    /// `propagation_by_node` gives each node's warning propagation;
    /// child warnings are merged by the caller with the caller node's
    /// propagation (see `merge_child_warnings`).
    pub fn ensure_node_warnings(
        &mut self,
        propagation_by_node: &BTreeMap<i32, WarningPropagation>,
    ) {
        if self.reduced_warnings {
            return;
        }
        self.reduced_warnings = true;
        let logger_warnings: Vec<(i32, NodeWarning)> =
            self.loggers.iter().flat_map(|l| l.node_warnings.clone()).collect();
        for (node_id, warning) in logger_warnings {
            let propagation = propagation_by_node
                .get(&node_id)
                .copied()
                .unwrap_or(WarningPropagation::All);
            let node_log = self.lookup_or_add_node_log(node_id);
            if !node_log.warnings.contains(&warning) {
                node_log.warnings.push(warning.clone());
            }
            if warning_is_propagated(propagation, warning.warning_type)
                && !self.all_warnings.contains(&warning)
            {
                self.all_warnings.push(warning);
            }
        }
    }

    pub fn merge_child_warnings(
        &mut self,
        caller_node_id: Option<i32>,
        propagation: WarningPropagation,
        child_warnings: &[NodeWarning],
    ) {
        if let Some(caller) = caller_node_id {
            let node_log = self.lookup_or_add_node_log(caller);
            for warning in child_warnings {
                if !node_log.warnings.contains(warning) {
                    node_log.warnings.push(warning.clone());
                }
            }
        }
        for warning in child_warnings {
            if warning_is_propagated(propagation, warning.warning_type)
                && !self.all_warnings.contains(warning)
            {
                self.all_warnings.push(warning.clone());
            }
        }
    }

    pub fn ensure_execution_times(&mut self) {
        if self.reduced_times {
            return;
        }
        self.reduced_times = true;
        let timings: Vec<(i32, f64)> =
            self.loggers.iter().flat_map(|l| l.node_execution_times.clone()).collect();
        for (node_id, duration) in timings {
            self.lookup_or_add_node_log(node_id).execution_time += duration;
        }
        self.execution_time = self.loggers.iter().map(|l| l.execution_time).sum();
    }

    pub fn ensure_socket_values(&mut self) {
        if self.reduced_values {
            return;
        }
        self.reduced_values = true;
        let inputs: Vec<(i32, usize, ValueLog)> =
            self.loggers.iter().flat_map(|l| l.input_socket_values.clone()).collect();
        let outputs: Vec<(i32, usize, ValueLog)> =
            self.loggers.iter().flat_map(|l| l.output_socket_values.clone()).collect();
        for (node_id, index, value) in inputs {
            self.lookup_or_add_node_log(node_id).input_values.insert(index, value);
        }
        for (node_id, index, value) in outputs {
            self.lookup_or_add_node_log(node_id).output_values.insert(index, value);
        }
    }

    pub fn find_socket_value_log(
        &mut self,
        node_id: i32,
        index: usize,
        is_input: bool,
    ) -> Option<&ValueLog> {
        self.ensure_socket_values();
        let node_log = self.node_logs.get(&node_id)?;
        if is_input {
            node_log.input_values.get(&index)
        } else {
            node_log.output_values.get(&index)
        }
    }

    pub fn ensure_viewer_node_logs(&mut self) {
        if self.reduced_viewers {
            return;
        }
        self.reduced_viewers = true;
        for logger in &self.loggers {
            for (node_id, viewer) in &logger.viewer_node_logs {
                self.viewer_node_logs.insert(*node_id, viewer.clone());
            }
        }
    }

    pub fn ensure_existing_attributes(&mut self) {
        if self.reduced_existing {
            return;
        }
        self.reduced_existing = true;
        self.ensure_socket_values();
        let mut attributes = Vec::new();
        for node_log in self.node_logs.values() {
            for value in node_log.input_values.values().chain(node_log.output_values.values()) {
                if let ValueLog::Geometry(geometry) = value {
                    for attribute in &geometry.attributes {
                        if !attributes.contains(attribute) {
                            attributes.push(attribute.clone());
                        }
                    }
                }
            }
        }
        self.existing_attributes = attributes;
    }

    pub fn ensure_used_named_attributes(&mut self) {
        if self.reduced_used_named {
            return;
        }
        self.reduced_used_named = true;
        let usages: Vec<(i32, String, NamedAttributeUsage)> =
            self.loggers.iter().flat_map(|l| l.used_named_attributes.clone()).collect();
        for (node_id, name, usage) in usages {
            self.lookup_or_add_node_log(node_id)
                .used_named_attributes
                .entry(name.clone())
                .or_default()
                .merge(usage);
            self.used_named_attributes.entry(name).or_default().merge(usage);
        }
    }

    pub fn ensure_debug_messages(&mut self) {
        if self.reduced_debug {
            return;
        }
        self.reduced_debug = true;
        let messages: Vec<(i32, String)> =
            self.loggers.iter().flat_map(|l| l.debug_messages.clone()).collect();
        for (node_id, message) in messages {
            self.lookup_or_add_node_log(node_id).debug_messages.push(message);
        }
    }

    pub fn ensure_evaluated_gizmo_nodes(&mut self) {
        if self.reduced_gizmos {
            return;
        }
        self.reduced_gizmos = true;
        for logger in &self.loggers {
            for node_id in &logger.evaluated_gizmo_nodes {
                if !self.evaluated_gizmo_nodes.contains(node_id) {
                    self.evaluated_gizmo_nodes.push(*node_id);
                }
            }
        }
    }

    pub fn ensure_layer_names(&mut self) {
        if self.reduced_layers {
            return;
        }
        self.reduced_layers = true;
        self.ensure_socket_values();
        let mut names = Vec::new();
        for node_log in self.node_logs.values() {
            for value in node_log.input_values.values().chain(node_log.output_values.values()) {
                if let ValueLog::Geometry(geometry) = value {
                    for name in geometry.layer_names() {
                        if !names.contains(&name) {
                            names.push(name);
                        }
                    }
                }
            }
        }
        self.all_layer_names = names;
    }

    pub fn ensure_node_image_previews(&mut self) {
        if self.reduced_previews {
            return;
        }
        self.reduced_previews = true;
        let previews: Vec<i32> =
            self.loggers.iter().flat_map(|l| l.node_image_previews.clone()).collect();
        for node_id in previews {
            self.lookup_or_add_node_log(node_id).has_image_preview = true;
        }
    }
}

/// Primitive socket values convert for inspection; others do not.
pub fn try_convert_primitive_socket_value(value: &ValueLog) -> Option<String> {
    match value {
        ValueLog::Generic(text) => Some(text.clone()),
        ValueLog::String(log) => Some(log.value.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_truncation() {
        let short = StringLog::new("hello");
        assert!(!short.truncated);
        let long = StringLog::new(&"a".repeat(150));
        assert!(long.truncated);
        assert_eq!(long.value.len(), STRING_LOG_MAX_LENGTH);
    }

    #[test]
    fn warnings_reduction_and_propagation() {
        let mut logger = TreeLogger::default();
        logger.node_warnings.push((
            1,
            NodeWarning { warning_type: WarningType::Info, message: "note".into() },
        ));
        logger.node_warnings.push((
            1,
            NodeWarning { warning_type: WarningType::Error, message: "bad".into() },
        ));
        let mut log = NodeTreeLog::new(vec![logger]);
        let mut propagation = BTreeMap::new();
        propagation.insert(1, WarningPropagation::ErrorsOnly);
        log.ensure_node_warnings(&propagation);
        assert_eq!(log.all_warnings.len(), 1);
        assert_eq!(log.find_node_log(1).map(|n| n.warnings.len()), Some(2));
        log.ensure_node_warnings(&propagation);
        assert_eq!(log.all_warnings.len(), 1);
    }

    #[test]
    fn geometry_attributes_dedup() {
        let mut geometry = GeometryInfoLog::default();
        geometry.collect_attributes(&[
            ("position".into(), "Point".into(), "Float3".into()),
            ("position".into(), "Point".into(), "Float3".into()),
            (".anonymous".into(), "Point".into(), "Float".into()),
        ]);
        assert_eq!(geometry.attributes.len(), 1);
    }

    #[test]
    fn execution_times_sum() {
        let mut logger = TreeLogger { execution_time: 1.5, ..Default::default() };
        logger.node_execution_times = vec![(1, 0.5), (1, 0.25), (2, 0.75)];
        let mut log = NodeTreeLog::new(vec![logger]);
        log.ensure_execution_times();
        assert_eq!(log.execution_time, 1.5);
        assert_eq!(log.find_node_log(1).map(|n| n.execution_time), Some(0.75));
    }
}

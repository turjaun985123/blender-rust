//! Rust port of `source/blender/nodes/intern/node_geometry_exec.cc`: geometry node execution params checks/logging.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_geometry_exec.cc";
pub const ORIGINAL_LINES: u32 = 264;
pub const STATUS: &str = "written-partial: GeometrySet/eval-log/depsgraph represented by component summaries and warning log";
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeometryComponentType { Mesh, PointCloud, Instance, Volume, Curve, Edit, GreasePencil }
impl GeometryComponentType {
    pub fn display_name(&self) -> &'static str {
        match self { Self::Mesh => "Mesh", Self::PointCloud => "Point Cloud",
            Self::Instance => "Instance", Self::Volume => "Volume",
            Self::Curve => "Curve", Self::Edit => "Edit",
            Self::GreasePencil => "Grease Pencil" }
    }
}
/// Component summary: type plus element count (0 = empty, skipped in warnings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentSummary { pub component_type: GeometryComponentType, pub element_count: usize }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeometrySetSummary {
    pub components: Vec<ComponentSummary>,
    pub has_instances: bool,
    pub has_realized_data: bool,
    pub curve_edit_hints_valid: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeWarningType { Info, Warning, Error }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeWarning { pub node_identifier: i32, pub warning_type: NodeWarningType, pub message: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedNamedAttribute { pub node_identifier: i32, pub name: String, pub usage: String }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeoNodeExecParams {
    pub node_identifier: i32,
    pub warnings: Vec<NodeWarning>,
    pub used_named_attributes: Vec<UsedNamedAttribute>,
    pub inputs: Vec<SocketAccess>,
    pub outputs: Vec<SocketAccess>,
    pub base_path: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketAccess { pub identifier: String, pub available: bool, pub output_was_set: bool }

impl GeoNodeExecParams {
    pub fn error_message_add(&mut self, warning_type: NodeWarningType, message: &str) {
        self.warnings.push(NodeWarning { node_identifier: self.node_identifier,
            warning_type, message: message.to_string() });
    }
    pub fn used_named_attribute(&mut self, name: &str, usage: &str) {
        self.used_named_attributes.push(UsedNamedAttribute {
            node_identifier: self.node_identifier, name: name.into(), usage: usage.into() });
    }
    /// Warn about ignored instances/realized data and unsupported component
    /// types; empty components and Instance/Edit are skipped. An empty
    /// supported-types list means everything is supported.
    pub fn check_input_geometry_set(&mut self, only_realized_data: bool, only_instances: bool,
        supported_types: &[GeometryComponentType], geometry: &GeometrySetSummary) {
        if only_realized_data && geometry.has_instances {
            self.error_message_add(NodeWarningType::Info, "Instances in input geometry are ignored");
        }
        if only_instances && geometry.has_realized_data {
            self.error_message_add(NodeWarningType::Info, "Realized data in input geometry is ignored");
        }
        if supported_types.is_empty() { return; }
        for component in &geometry.components {
            let t = component.component_type;
            if t == GeometryComponentType::Instance || t == GeometryComponentType::Edit { continue; }
            if supported_types.contains(&t) { continue; }
            if component.element_count == 0 { continue; }
            let message = format!("Input geometry has unsupported type: {}", t.display_name());
            self.error_message_add(NodeWarningType::Info, &message);
        }
    }
    /// Debug-only upstream: curve edit hints must be valid.
    pub fn check_output_geometry_set(&self, geometry: &GeometrySetSummary) -> bool {
        geometry.curve_edit_hints_valid.unwrap_or(true)
    }
    pub fn check_input_access(&self, identifier: &str) -> Result<(), String> {
        match self.inputs.iter().find(|s| s.identifier == identifier) {
            None => Err(format!("Did not find an input socket with the identifier '{}'.", identifier)),
            Some(s) if !s.available => Err(format!(
                "The socket corresponding to the identifier '{}' is disabled.", identifier)),
            Some(_) => Ok(()),
        }
    }
    pub fn check_output_access(&self, identifier: &str) -> Result<(), String> {
        match self.outputs.iter().find(|s| s.identifier == identifier) {
            None => Err(format!("Did not find an output socket with the identifier '{}'.", identifier)),
            Some(s) if !s.available => Err(format!(
                "The socket corresponding to the identifier '{}' is disabled.", identifier)),
            Some(s) if s.output_was_set => Err(format!(
                "The identifier '{}' has been set already.", identifier)),
            Some(_) => Ok(()),
        }
    }
    /// Empty path -> None; absolute path -> itself; relative path needs a
    /// non-empty blend-file base path to resolve against.
    pub fn ensure_absolute_path(&self, path: &str) -> Option<String> {
        if path.is_empty() { return None; }
        if !is_relative_blend_path(path) { return Some(path.to_string()); }
        let base = self.base_path.as_deref().filter(|b| !b.is_empty())?;
        let rel = path.strip_prefix("//").unwrap_or(path);
        let dir = match base.rfind('/') { Some(i) => &base[..i + 1], None => "" };
        Some(format!("{}{}", dir, rel))
    }
}
pub fn is_relative_blend_path(path: &str) -> bool { path.starts_with("//") }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeFilterResult { Process, AllowSkip }
/// Anonymous attributes are processed only when named in the required set;
/// a missing set means all anonymous attributes may be skipped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeAttributeFilter { pub names: Option<HashSet<String>> }
impl NodeAttributeFilter {
    pub fn filter(&self, attribute_name: &str) -> AttributeFilterResult {
        if !attribute_name_is_anonymous(attribute_name) { return AttributeFilterResult::Process; }
        match &self.names {
            None => AttributeFilterResult::AllowSkip,
            Some(names) if names.contains(attribute_name) => AttributeFilterResult::Process,
            Some(_) => AttributeFilterResult::AllowSkip,
        }
    }
}
pub fn attribute_name_is_anonymous(name: &str) -> bool { name.starts_with('.') }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn geometry_warnings() {
        let mut p = GeoNodeExecParams { node_identifier: 3, ..Default::default() };
        let geo = GeometrySetSummary { has_instances: true, has_realized_data: true,
            components: vec![
                ComponentSummary{component_type:GeometryComponentType::Mesh, element_count:10},
                ComponentSummary{component_type:GeometryComponentType::Curve, element_count:0},
                ComponentSummary{component_type:GeometryComponentType::Volume, element_count:1},
                ComponentSummary{component_type:GeometryComponentType::Instance, element_count:5}],
            curve_edit_hints_valid: Some(true) };
        p.check_input_geometry_set(true, true, &[GeometryComponentType::Mesh], &geo);
        let msgs: Vec<&str> = p.warnings.iter().map(|w| w.message.as_str()).collect();
        assert_eq!(msgs, vec!["Instances in input geometry are ignored",
                              "Realized data in input geometry is ignored",
                              "Input geometry has unsupported type: Volume"]);
        assert!(p.check_output_geometry_set(&geo));
    }
    #[test] fn access_filter_path() {
        let mut p = GeoNodeExecParams::default();
        p.inputs = vec![SocketAccess{identifier:"Geo".into(),available:true,output_was_set:false}];
        p.outputs = vec![SocketAccess{identifier:"Out".into(),available:true,output_was_set:true}];
        assert!(p.check_input_access("Geo").is_ok());
        assert!(p.check_input_access("Nope").is_err());
        assert!(p.check_output_access("Out").unwrap_err().contains("set already"));
        let f = NodeAttributeFilter { names: Some([".anon".to_string()].into_iter().collect()) };
        assert_eq!(f.filter("position"), AttributeFilterResult::Process);
        assert_eq!(f.filter(".anon"), AttributeFilterResult::Process);
        assert_eq!(f.filter(".other"), AttributeFilterResult::AllowSkip);
        assert_eq!(NodeAttributeFilter::default().filter(".anon"), AttributeFilterResult::AllowSkip);
        assert_eq!(p.ensure_absolute_path(""), None);
        assert_eq!(p.ensure_absolute_path("/abs/x"), Some("/abs/x".into()));
        assert_eq!(p.ensure_absolute_path("//x"), None);
        p.base_path = Some("/home/user/file.blend".into());
        assert_eq!(p.ensure_absolute_path("//tex.png"), Some("/home/user/tex.png".into()));
    }
}

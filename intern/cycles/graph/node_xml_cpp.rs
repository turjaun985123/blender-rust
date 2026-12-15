//! Rust port of `intern/cycles/graph/node_xml.cpp`: reading and writing
//! graph nodes as XML — attribute parsing per socket kind, boolean and
//! float-array helpers, and node reference resolution through the
//! reader map. A small hand-rolled attribute parser stands in for
//! pugixml; the emitted/consumed format matches the original's shape.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node_xml.cpp";
pub const ORIGINAL_LINES: u32 = 438;
pub const STATUS: &str = "written-partial: pugixml DOM and full shader-node socket coverage omitted; attribute parsing, boolean/float-array helpers and node read/write for scalar, float3, string, enum and node-reference sockets modelled";

use std::collections::HashMap;

/// Parse an XML boolean attribute: accepts true/false, 1/0, yes/no.
pub fn xml_read_boolean(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

pub fn xml_write_boolean(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

/// Parse a whitespace/comma separated float list attribute.
pub fn xml_read_float_array(text: &str) -> Vec<f32> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<f32>().ok())
        .collect()
}

pub fn xml_write_float_array(values: &[f32]) -> String {
    values
        .iter()
        .map(|v| format!("{}", v))
        .collect::<Vec<_>>()
        .join(" ")
}

fn escape_attr(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn unescape_attr(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

/// Socket kinds understood by the XML layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmlSocketKind {
    Boolean,
    Int,
    UInt,
    Float,
    Float3,
    String,
    Enum,
    NodeRef,
    FloatArray,
}

/// One socket declaration for XML purposes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XmlSocket {
    pub name: String,
    pub kind: XmlSocketKind,
    pub enum_values: Vec<(String, i32)>,
}

impl XmlSocket {
    pub fn new(name: &str, kind: XmlSocketKind) -> Self {
        Self { name: name.to_string(), kind, enum_values: Vec::new() }
    }
    pub fn with_enum(mut self, values: &[(&str, i32)]) -> Self {
        self.enum_values = values.iter().map(|(n, v)| (n.to_string(), *v)).collect();
        self
    }
}

/// A node as the XML layer sees it: type name plus stringified values
/// already converted per socket kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XmlNode {
    pub name: String,
    pub type_name: String,
    pub values: HashMap<String, XmlValue>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum XmlValue {
    Bool(bool),
    Int(i64),
    Float(f32),
    Float3([f32; 3]),
    Text(String),
    NodeRef(String),
    FloatArray(Vec<f32>),
}

/// Reader state resolving node references by name.
#[derive(Clone, Debug, Default)]
pub struct XmlReader {
    pub node_map: HashMap<String, usize>,
    next_id: usize,
}

impl XmlReader {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.node_map.insert(name.to_string(), id);
        id
    }
    pub fn resolve(&self, name: &str) -> Option<usize> {
        self.node_map.get(name).copied()
    }
}

/// Parse attributes out of one XML element string like
/// `<diffuse_bsdf name="d" color="0.8 0.8 0.8" />`.
/// Returns (tag name, attributes in order).
pub fn parse_element(xml: &str) -> Option<(String, Vec<(String, String)>)> {
    let inner = xml.trim().trim_start_matches('<').trim_end_matches('>').trim_end_matches('/').trim();
    let mut parts = inner.splitn(2, char::is_whitespace);
    let tag = parts.next()?.to_string();
    let rest = parts.next().unwrap_or("");
    let mut attrs = Vec::new();
    let bytes: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        while i < bytes.len() && bytes[i] != '=' && !bytes[i].is_whitespace() {
            i += 1;
        }
        let name: String = bytes[start..i].iter().collect();
        while i < bytes.len() && (bytes[i].is_whitespace() || bytes[i] == '=') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != '"' {
            break;
        }
        i += 1;
        let value_start = i;
        while i < bytes.len() && bytes[i] != '"' {
            i += 1;
        }
        let value: String = bytes[value_start..i].iter().collect();
        i += 1;
        if !name.is_empty() {
            attrs.push((name, unescape_attr(&value)));
        }
    }
    Some((tag, attrs))
}

fn convert_value(socket: &XmlSocket, text: &str) -> Option<XmlValue> {
    match socket.kind {
        XmlSocketKind::Boolean => xml_read_boolean(text).map(XmlValue::Bool),
        XmlSocketKind::Int | XmlSocketKind::UInt => {
            text.trim().parse::<i64>().ok().map(XmlValue::Int)
        }
        XmlSocketKind::Float => text.trim().parse::<f32>().ok().map(XmlValue::Float),
        XmlSocketKind::Float3 => {
            let v = xml_read_float_array(text);
            if v.len() == 3 {
                Some(XmlValue::Float3([v[0], v[1], v[2]]))
            } else if v.len() == 1 {
                Some(XmlValue::Float3([v[0]; 3]))
            } else {
                None
            }
        }
        XmlSocketKind::String => Some(XmlValue::Text(text.to_string())),
        XmlSocketKind::Enum => socket
            .enum_values
            .iter()
            .find(|(name, _)| name == text.trim())
            .map(|(_, value)| XmlValue::Int(*value as i64))
            .or_else(|| text.trim().parse::<i64>().ok().map(XmlValue::Int)),
        XmlSocketKind::NodeRef => Some(XmlValue::NodeRef(text.trim().to_string())),
        XmlSocketKind::FloatArray => Some(XmlValue::FloatArray(xml_read_float_array(text))),
    }
}

/// Read one node element: tag is the node type, `name` attribute names
/// the node, remaining attributes fill sockets by name. Unknown
/// attributes are ignored, as in the original.
pub fn xml_read_node(
    reader: &mut XmlReader,
    xml: &str,
    sockets: &[XmlSocket],
) -> Option<XmlNode> {
    let (tag, attrs) = parse_element(xml)?;
    let mut node = XmlNode { type_name: tag, ..XmlNode::default() };
    for (name, text) in &attrs {
        if name == "name" {
            node.name = text.clone();
            continue;
        }
        if let Some(socket) = sockets.iter().find(|s| &s.name == name) {
            if let Some(value) = convert_value(socket, text) {
                node.values.insert(name.clone(), value);
            }
        }
    }
    if !node.name.is_empty() {
        reader.register(&node.name);
    }
    Some(node)
}

fn format_value(socket: &XmlSocket, value: &XmlValue) -> Option<String> {
    match value {
        XmlValue::Bool(b) => Some(xml_write_boolean(*b).to_string()),
        XmlValue::Int(i) => {
            if socket.kind == XmlSocketKind::Enum {
                if let Some((name, _)) =
                    socket.enum_values.iter().find(|(_, v)| *v as i64 == *i)
                {
                    return Some(name.clone());
                }
            }
            Some(i.to_string())
        }
        XmlValue::Float(f) => Some(format!("{}", f)),
        XmlValue::Float3(v) => Some(xml_write_float_array(v)),
        XmlValue::Text(t) => Some(escape_attr(t)),
        XmlValue::NodeRef(name) => Some(escape_attr(name)),
        XmlValue::FloatArray(v) => Some(xml_write_float_array(v)),
    }
}

/// Write one node element with sockets in declaration order; sockets
/// without a value are omitted.
pub fn xml_write_node(node: &XmlNode, sockets: &[XmlSocket]) -> String {
    let mut out = format!("<{}", node.type_name);
    if !node.name.is_empty() {
        out.push_str(&format!(" name=\"{}\"", escape_attr(&node.name)));
    }
    for socket in sockets {
        if let Some(value) = node.values.get(&socket.name) {
            if let Some(text) = format_value(socket, value) {
                out.push_str(&format!(" {}=\"{}\"", socket.name, text));
            }
        }
    }
    out.push_str(" />");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sockets() -> Vec<XmlSocket> {
        vec![
            XmlSocket::new("color", XmlSocketKind::Float3),
            XmlSocket::new("roughness", XmlSocketKind::Float),
            XmlSocket::new("use_mis", XmlSocketKind::Boolean),
            XmlSocket::new("distribution", XmlSocketKind::Enum)
                .with_enum(&[("GGX", 0), ("BECKMANN", 1)]),
            XmlSocket::new("normal", XmlSocketKind::NodeRef),
        ]
    }
    #[test]
    fn boolean_and_float_helpers() {
        assert_eq!(xml_read_boolean("true"), Some(true));
        assert_eq!(xml_read_boolean("0"), Some(false));
        assert_eq!(xml_read_boolean("maybe"), None);
        assert_eq!(xml_write_boolean(false), "false");
        assert_eq!(xml_read_float_array("1, 2.5  -3"), vec![1.0, 2.5, -3.0]);
    }
    #[test]
    fn round_trip() {
        let xml = r#"<diffuse_bsdf name="d1" color="0.8 0.2 0.2" roughness="0.5" use_mis="true" distribution="BECKMANN" normal="bump1" unknown="x" />"#;
        let mut reader = XmlReader::new();
        let node = xml_read_node(&mut reader, xml, &sockets()).unwrap();
        assert_eq!(node.type_name, "diffuse_bsdf");
        assert_eq!(node.name, "d1");
        assert_eq!(node.values.get("color"), Some(&XmlValue::Float3([0.8, 0.2, 0.2])));
        assert_eq!(node.values.get("distribution"), Some(&XmlValue::Int(1)));
        assert!(reader.resolve("d1").is_some());
        let written = xml_write_node(&node, &sockets());
        assert!(written.contains("distribution=\"BECKMANN\""));
        assert!(written.contains("use_mis=\"true\""));
        let mut reader2 = XmlReader::new();
        let reread = xml_read_node(&mut reader2, &written, &sockets()).unwrap();
        assert_eq!(reread.values, node.values);
    }
}

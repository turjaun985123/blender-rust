//! Rust port of `intern/cycles/graph/node_xml.h`: XML (de)serialisation
//! entry points for graph nodes, plus the reader state that resolves
//! node references by name. Compiled only with pugixml upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/node_xml.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Feature gate from the original header guard.
pub const REQUIRES_PUGIXML: bool = true;
/// Headers the original pulls in under that gate.
pub const INCLUDES: [&str; 3] = ["util/map.h", "util/param.h", "util/xml.h"];

/// Reader state: nodes already created, keyed by their XML name, so a
/// socket referencing another node can be wired up during the read.
#[derive(Clone, Debug, Default)]
pub struct XmlReader {
    pub node_map: HashMap<String, usize>,
}

impl XmlReader {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, node_id: usize) {
        self.node_map.insert(name.to_string(), node_id);
    }
    pub fn resolve(&self, name: &str) -> Option<usize> {
        self.node_map.get(name).copied()
    }
    pub fn len(&self) -> usize {
        self.node_map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.node_map.is_empty()
    }
}

/// Descriptors of the two free functions the header declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XmlFunction {
    pub name: &'static str,
    pub direction: &'static str,
}

pub const FUNCTIONS: [XmlFunction; 2] = [
    XmlFunction { name: "xml_read_node", direction: "xml -> node sockets" },
    XmlFunction { name: "xml_write_node", direction: "node sockets -> xml" },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reader_resolves_names() {
        let mut r = XmlReader::new();
        assert!(r.is_empty());
        r.register("diffuse", 7);
        assert_eq!(r.resolve("diffuse"), Some(7));
        assert_eq!(r.resolve("glossy"), None);
        assert_eq!(FUNCTIONS[0].name, "xml_read_node");
    }
}

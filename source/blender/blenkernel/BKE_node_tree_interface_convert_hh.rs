//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_tree_interface_convert.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Proxy node creation when converting node-tree interface items.
//! Omissions: real bNode creation / DNA socket storage; proxies are
//! described as data records the caller can materialise.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_tree_interface_convert.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyKind { ConstInput, ImplicitInput, Converter }
#[derive(Clone, Debug, PartialEq)]
pub struct ProxyNode {
    pub kind: ProxyKind,
    pub socket_type: String,
    pub identifier: String,
    pub from_type: Option<String>,
    pub to_type: Option<String>,
}
pub fn create_proxy_const_input_node(socket_type: &str, identifier: &str) -> ProxyNode {
    ProxyNode { kind: ProxyKind::ConstInput, socket_type: socket_type.into(), identifier: identifier.into(), from_type: None, to_type: None }
}
pub fn create_proxy_implicit_input_node(socket_type: &str, identifier: &str) -> ProxyNode {
    ProxyNode { kind: ProxyKind::ImplicitInput, socket_type: socket_type.into(), identifier: identifier.into(), from_type: None, to_type: None }
}
pub fn create_proxy_converter_node(from_type: &str, to_type: &str, identifier: &str) -> ProxyNode {
    ProxyNode { kind: ProxyKind::Converter, socket_type: to_type.into(), identifier: identifier.into(),
                from_type: Some(from_type.into()), to_type: Some(to_type.into()) }
}
impl ProxyNode {
    pub fn needs_conversion(&self) -> bool {
        self.kind == ProxyKind::Converter && self.from_type != self.to_type
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn converter() {
    assert!(create_proxy_converter_node("Float", "Int", "x").needs_conversion());
    assert!(!create_proxy_const_input_node("Float", "x").needs_conversion());
} }

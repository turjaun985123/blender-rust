//! Rust port of `source/blender/nodes/intern/node_util.hh`: node utility declarations (storage, labels, socket values).
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_util.hh";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: declarations over stand-in node/socket records; implementations live in node_util_cc";

/// Data for initializing node execution (empty upstream).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BNodeExecContext;
/// Custom per-node execution data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BNodeExecData { pub data: Option<u64> }

/// Stand-in socket with a typed default value and label.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Socket {
    pub name: String,
    pub label: String,
    pub default_value: SocketValue,
}
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValue {
    Int(i32), Bool(bool), Float(f32),
    Color([f32; 4]), Vector([f32; 3]),
    /// Rotation stored as Euler XYZ, as in RNA.
    RotationEuler([f32; 3]),
    None,
}
impl Default for SocketValue { fn default() -> Self { SocketValue::None } }

/// Stand-in node: storage blob plus sockets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    pub name: String,
    pub custom1: i32,
    pub storage: Option<Vec<u8>>,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
    pub id_name: Option<String>,
    pub ui_name: String,
}

/// Free standard storage (`node_free_standard_storage`).
pub fn node_free_standard_storage(node: &mut Node) { node.storage = None; }
/// Copy standard storage (`node_copy_standard_storage`).
pub fn node_copy_standard_storage(dest: &mut Node, src: &Node) { dest.storage = src.storage.clone(); }
/// Curve-mapping storage is freed/copied/initialized by the same shape of hooks.
pub fn node_free_curves(node: &mut Node) { node_free_standard_storage(node); }
pub fn node_copy_curves(dest: &mut Node, src: &Node) { node_copy_standard_storage(dest, src); }
/// Initialize curve mapping for execution; returns no exec data upstream.
pub fn node_initexec_curves(_context: &BNodeExecContext, _node: &Node) -> Option<u64> { None }

pub fn node_sock_label(sock: &mut Socket, name: &str) { sock.label = name.to_string(); }
pub fn node_sock_label_clear(sock: &mut Socket) { sock.label.clear(); }
/// By default every link insertion is allowed.
pub fn node_insert_link_default() -> bool { true }

/// Typed default-value accessors (RNA `default_value` upstream).
pub fn node_socket_get_int(sock: &Socket) -> i32 {
    match sock.default_value { SocketValue::Int(v) => v, _ => 0 } }
pub fn node_socket_set_int(sock: &mut Socket, value: i32) { sock.default_value = SocketValue::Int(value); }
pub fn node_socket_get_bool(sock: &Socket) -> bool {
    match sock.default_value { SocketValue::Bool(v) => v, _ => false } }
pub fn node_socket_set_bool(sock: &mut Socket, value: bool) { sock.default_value = SocketValue::Bool(value); }
pub fn node_socket_get_float(sock: &Socket) -> f32 {
    match sock.default_value { SocketValue::Float(v) => v, _ => 0.0 } }
pub fn node_socket_set_float(sock: &mut Socket, value: f32) { sock.default_value = SocketValue::Float(value); }
pub fn node_socket_get_color(sock: &Socket) -> [f32; 4] {
    match sock.default_value { SocketValue::Color(v) => v, _ => [0.0; 4] } }
pub fn node_socket_set_color(sock: &mut Socket, value: [f32; 4]) { sock.default_value = SocketValue::Color(value); }
pub fn node_socket_get_vector(sock: &Socket) -> [f32; 3] {
    match sock.default_value { SocketValue::Vector(v) => v, _ => [0.0; 3] } }
pub fn node_socket_set_vector(sock: &mut Socket, value: [f32; 3]) { sock.default_value = SocketValue::Vector(value); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn storage_and_values() {
        let mut a = Node { storage: Some(vec![1, 2]), ..Default::default() };
        let mut b = Node::default();
        node_copy_standard_storage(&mut b, &a);
        assert_eq!(b.storage, Some(vec![1, 2]));
        node_free_standard_storage(&mut a); assert!(a.storage.is_none());
        let mut s = Socket::default();
        node_socket_set_float(&mut s, 2.5); assert_eq!(node_socket_get_float(&s), 2.5);
        node_sock_label(&mut s, "X"); node_sock_label_clear(&mut s); assert!(s.label.is_empty());
        assert!(node_insert_link_default());
    }
}

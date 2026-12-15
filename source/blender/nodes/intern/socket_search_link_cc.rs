//! Rust port of `source/blender/nodes/intern/socket_search_link.cc`: link-drag search operations from declarations.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/socket_search_link.cc";
pub const ORIGINAL_LINES: u32 = 210;
pub const STATUS: &str = "written-partial: UI search menu and node creation represented by operation records";
use std::collections::HashSet;
pub const SOCK_IN: i32 = 1 << 0;
pub const SOCK_OUT: i32 = 1 << 1;
pub fn opposite_in_out(in_out: i32) -> i32 { if in_out == SOCK_IN { SOCK_OUT } else { SOCK_IN } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SocketDecl {
    pub name: String, pub identifier: String, pub in_out: i32,
    pub socket_type: i32, pub is_default_link_socket: bool,
}
impl SocketDecl {
    pub fn can_connect(&self, other_type: i32, other_in_out: i32) -> bool {
        self.in_out != other_in_out && (self.socket_type == other_type || other_type < 0)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkSearchItem {
    pub name: String, pub weight: i32,
    pub node_type_idname: String, pub socket_name: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatherLinkSearchOpParams {
    pub node_type_idname: String, pub node_type_ui_name: String,
    pub deprecation_notice: bool,
    pub other_socket_in_out: i32, pub other_socket_type: i32,
    pub items: Vec<LinkSearchItem>,
}
impl GatherLinkSearchOpParams {
    pub fn in_out(&self) -> i32 { opposite_in_out(self.other_socket_in_out) }
    pub fn add_item(&mut self, socket_name: &str, weight: i32) {
        let deprecated = if self.deprecation_notice { " (Deprecated)" } else { "" };
        // Upstream: "<Node UI name><deprecated> <arrow-sep> <socket name>".
        let name = format!("{}{} \u{25b8} {}", self.node_type_ui_name, deprecated, socket_name);
        self.add_item_full_name(name, socket_name, weight);
    }
    pub fn add_item_full_name(&mut self, name: String, socket_name: &str, weight: i32) {
        self.items.push(LinkSearchItem { name, weight,
            node_type_idname: self.node_type_idname.clone(),
            socket_name: socket_name.to_string() });
    }
}

/// Gather search ops for declarations: dedupe by socket name, skip
/// non-connectable, main socket (first connectable or default-link socket)
/// gets weight 0, others -1-i.
pub fn search_link_ops_for_declarations(params: &mut GatherLinkSearchOpParams, declarations: &[SocketDecl]) {
    let mut main_index: Option<usize> = None;
    let mut connectable: Vec<usize> = Vec::new();
    let mut names: HashSet<&str> = HashSet::new();
    for (i, socket) in declarations.iter().enumerate() {
        if !names.insert(socket.name.as_str()) { continue; }
        if !socket.can_connect(params.other_socket_type, params.other_socket_in_out) { continue; }
        if socket.is_default_link_socket || main_index.is_none() { main_index = Some(i); }
        connectable.push(i);
    }
    for (i, &decl_index) in connectable.iter().enumerate() {
        let weight = if Some(decl_index) == main_index { 0 } else { -1 - i as i32 };
        let name = declarations[decl_index].name.clone();
        params.add_item(&name, weight);
    }
}
/// Basic node: use its static declaration sockets for the needed direction.
pub fn search_link_ops_for_basic_node(params: &mut GatherLinkSearchOpParams,
    static_declaration: Option<&[SocketDecl]>) {
    let Some(declaration) = static_declaration else { return };
    let wanted = params.in_out();
    let sockets: Vec<SocketDecl> = declaration.iter()
        .filter(|s| s.in_out == wanted).cloned().collect();
    search_link_ops_for_declarations(params, &sockets);
}
/// Basic node with some socket identifiers skipped.
pub fn search_filtered_link_ops_for_basic_node(params: &mut GatherLinkSearchOpParams,
    static_declaration: Option<&[SocketDecl]>, skip_identifiers: &HashSet<String>) {
    let Some(declaration) = static_declaration else { return };
    let wanted = params.in_out();
    let sockets: Vec<SocketDecl> = declaration.iter()
        .filter(|s| s.in_out == wanted && !skip_identifiers.contains(&s.identifier))
        .cloned().collect();
    search_link_ops_for_declarations(params, &sockets);
}

/// Result of connecting a newly added node (stand-in for LinkSearchOpParams).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectResult {
    pub linked: bool,
    /// Default value moved from old socket when new socket is an output.
    pub moved_default_value: bool,
    pub socket_name: Option<String>,
}
pub fn connect_available_socket(new_node_sockets: &[SocketDecl], socket_in_out: i32,
    socket_name: &str, by_identifier: bool) -> ConnectResult {
    let wanted = opposite_in_out(socket_in_out);
    let found = new_node_sockets.iter().find(|s| s.in_out == wanted &&
        if by_identifier { s.identifier == socket_name } else { s.name == socket_name });
    match found {
        Some(s) => ConnectResult { linked: true,
            moved_default_value: s.in_out == SOCK_OUT,
            socket_name: Some(s.name.clone()) },
        None => ConnectResult { linked: false, moved_default_value: false, socket_name: None },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn decl(name: &str, id: &str, default: bool) -> SocketDecl {
        SocketDecl { name: name.into(), identifier: id.into(), in_out: SOCK_OUT,
                     socket_type: 0, is_default_link_socket: default }
    }
    #[test] fn weights_and_dedupe() {
        let mut p = GatherLinkSearchOpParams {
            node_type_idname: "ShaderNodeMath".into(), node_type_ui_name: "Math".into(),
            deprecation_notice: false, other_socket_in_out: SOCK_IN,
            other_socket_type: 0, items: Vec::new() };
        let decls = vec![decl("Value", "Value", false), decl("Value", "Value_001", false),
                         decl("Result", "Result", true)];
        search_link_ops_for_basic_node(&mut p, Some(&decls));
        assert_eq!(p.items.len(), 2);
        assert_eq!(p.items[0].weight, -1); // not main: -1-0
        assert_eq!(p.items[1].weight, 0);  // default-link socket is main
        assert!(p.items[0].name.starts_with("Math"));
        let r = connect_available_socket(&decls, SOCK_IN, "Result", false);
        assert!(r.linked && r.moved_default_value);
        assert!(!connect_available_socket(&decls, SOCK_IN, "Nope", false).linked);
    }
}

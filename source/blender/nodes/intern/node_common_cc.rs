//! Rust port of `source/blender/nodes/intern/node_common.cc` (upstream 7d892b4e).
//! Common node types: group (label/class/poll/declare), frame, reroute
//! (incl. tree-wide type propagation), implicit conversion, group input/output
//! and comment, over stand-in node/tree/socket models.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_common.cc";
pub const ORIGINAL_LINES: u32 = 1291;
pub const STATUS: &str =
    "written-partial: real bNodeType registration, RNA/UI layout and blend I/O omitted (declaration stand-ins)";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType {
    Float,
    Vector,
    IntVector,
    Color,
    Shader,
    Bool,
    Rotation,
    Matrix,
    Int,
    String,
    Menu,
    Object,
    Image,
    Geometry,
    Collection,
    Texture,
    Material,
    Font,
    Scene,
    Text,
    Mask,
    Sound,
    Bundle,
    Closure,
    Custom,
    Dynamic,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub identifier: String,
    pub name: String,
    pub socket_type: SocketType,
    pub type_idname: String,
}

pub fn find_matching_socket<'a>(sockets: &'a [Socket], identifier: &str) -> Option<&'a Socket> {
    sockets.iter().find(|s| s.identifier == identifier)
}
pub fn node_group_find_input_socket<'a>(inputs: &'a [Socket], id: &str) -> Option<&'a Socket> {
    find_matching_socket(inputs, id)
}
pub fn node_group_find_output_socket<'a>(outputs: &'a [Socket], id: &str) -> Option<&'a Socket> {
    find_matching_socket(outputs, id)
}
pub fn node_group_input_find_socket<'a>(outputs: &'a [Socket], id: &str) -> Option<&'a Socket> {
    find_matching_socket(outputs, id)
}
pub fn node_group_output_find_socket<'a>(inputs: &'a [Socket], id: &str) -> Option<&'a Socket> {
    find_matching_socket(inputs, id)
}

/// Label: group tree name without 2-char ID prefix, else "Missing Data-Block".
pub fn node_group_label(group_name: Option<&str>) -> String {
    match group_name {
        Some(name) => name.chars().skip(2).collect(),
        None => "Missing Data-Block".into(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeColorTag {
    None,
    Attribute,
    Color,
    Converter,
    Distort,
    Filter,
    Geometry,
    Input,
    Matte,
    Output,
    Script,
    Shader,
    Texture,
    Vector,
    Pattern,
    Interface,
    Group,
}

pub fn node_group_ui_class(color_tag: Option<NodeColorTag>) -> &'static str {
    match color_tag {
        None | Some(NodeColorTag::None) | Some(NodeColorTag::Group) => "NODE_CLASS_GROUP",
        Some(NodeColorTag::Attribute) => "NODE_CLASS_ATTRIBUTE",
        Some(NodeColorTag::Color) => "NODE_CLASS_OP_COLOR",
        Some(NodeColorTag::Converter) => "NODE_CLASS_CONVERTER",
        Some(NodeColorTag::Distort) => "NODE_CLASS_DISTORT",
        Some(NodeColorTag::Filter) => "NODE_CLASS_OP_FILTER",
        Some(NodeColorTag::Geometry) => "NODE_CLASS_GEOMETRY",
        Some(NodeColorTag::Input) => "NODE_CLASS_INPUT",
        Some(NodeColorTag::Matte) => "NODE_CLASS_MATTE",
        Some(NodeColorTag::Output) => "NODE_CLASS_OUTPUT",
        Some(NodeColorTag::Script) => "NODE_CLASS_SCRIPT",
        Some(NodeColorTag::Shader) => "NODE_CLASS_SHADER",
        Some(NodeColorTag::Texture) => "NODE_CLASS_TEXTURE",
        Some(NodeColorTag::Vector) => "NODE_CLASS_OP_VECTOR",
        Some(NodeColorTag::Pattern) => "NODE_CLASS_PATTERN",
        Some(NodeColorTag::Interface) => "NODE_CLASS_INTERFACE",
    }
}

pub fn node_group_ui_description(
    has_group: bool,
    asset_description: Option<&str>,
    tree_description: Option<&str>,
) -> String {
    if !has_group {
        return String::new();
    }
    if let Some(d) = asset_description {
        return d.into();
    }
    tree_description.unwrap_or("").into()
}

/// Group poll: unspecified allowed, self-nesting / type mismatch denied with
/// hints, otherwise every contained node's poll_instance must pass.
pub fn node_group_poll(
    nodetree: Option<(u64, i32)>, // (identity, type)
    grouptree: Option<(u64, i32)>,
    contained_polls: &[bool],
) -> (bool, Option<&'static str>) {
    let Some(group) = grouptree else { return (true, None) };
    let Some(tree) = nodetree else { return (true, None) };
    if tree.0 == group.0 {
        return (false, Some("Nesting a node group inside of itself is not allowed"));
    }
    if tree.1 != group.1 {
        return (false, Some("Node group has different type"));
    }
    if contained_polls.iter().any(|p| !p) {
        return (false, None);
    }
    (true, None)
}

pub fn node_group_poll_instance(
    type_poll_ok: bool,
    nodetree: Option<(u64, i32)>,
    grouptree: Option<(u64, i32)>,
    contained_polls: &[bool],
) -> (bool, Option<&'static str>) {
    if !type_poll_ok {
        return (false, None);
    }
    if grouptree.is_none() {
        return (true, None);
    }
    node_group_poll(nodetree, grouptree, contained_polls)
}

/// Interface socket declaration derived from an interface item.
#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceSocketDecl {
    pub name: String,
    pub identifier: String,
    pub is_input: bool,
    pub decl_kind: &'static str,
    pub description: String,
    pub hide_value: bool,
    pub compact: bool,
    pub panel_toggle: bool,
    pub optional_label: bool,
    pub structure_type: Option<&'static str>,
    pub panel_path: Vec<String>,
}

pub fn decl_kind_for(socket_type: Option<SocketType>) -> &'static str {
    match socket_type {
        Some(SocketType::Float) => "Float",
        Some(SocketType::Vector) => "Vector",
        Some(SocketType::IntVector) => "IntVector",
        Some(SocketType::Color) => "Color",
        Some(SocketType::Shader) => "Shader",
        Some(SocketType::Bool) => "Bool",
        Some(SocketType::Rotation) => "Rotation",
        Some(SocketType::Matrix) => "Matrix",
        Some(SocketType::Int) => "Int",
        Some(SocketType::String) => "String",
        Some(SocketType::Menu) => "Menu",
        Some(SocketType::Object) => "Object",
        Some(SocketType::Image) => "Image",
        Some(SocketType::Geometry) => "Geometry",
        Some(SocketType::Collection) => "Collection",
        Some(SocketType::Texture) => "Texture",
        Some(SocketType::Material) => "Material",
        Some(SocketType::Font) => "Font",
        Some(SocketType::Scene) => "Scene",
        Some(SocketType::Text) => "Text",
        Some(SocketType::Mask) => "Mask",
        Some(SocketType::Sound) => "Sound",
        Some(SocketType::Bundle) => "Bundle",
        Some(SocketType::Closure) => "Closure",
        Some(SocketType::Dynamic) => "Dynamic",
        // Unknown/custom socket types become Custom declarations.
        Some(SocketType::Custom) | None => "Custom",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InterfaceItem {
    Socket {
        name: String,
        identifier: String,
        is_input: bool,
        socket_type: Option<SocketType>,
        description: String,
        hide_value: bool,
        compact: bool,
        panel_toggle: bool,
        optional_label: bool,
    },
    Panel {
        name: String,
        identifier: String,
        description: String,
        default_closed: bool,
        items: Vec<InterfaceItem>,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupDeclaration {
    pub skip_updating_sockets: bool,
    pub use_custom_socket_order: bool,
    pub sockets: Vec<InterfaceSocketDecl>,
    pub panels: Vec<(String, String, bool)>, // (name, identifier, default_closed)
    pub default_layout_added: bool,
}

/// `node_group_declare`: missing linked group skips socket updates; otherwise
/// custom socket order, panels recursed, default layout once at root when the
/// node type draws buttons and an input/panel is seen.
pub fn node_group_declare(
    has_node: bool,
    group: Option<&[InterfaceItem]>,
    linked_missing: bool,
    orig_linked_missing: bool,
    draws_buttons: bool,
    structure_types: &HashMap<String, &'static str>,
) -> GroupDeclaration {
    let mut decl = GroupDeclaration::default();
    if !has_node {
        return decl;
    }
    let Some(items) = group else { return decl };
    if linked_missing || orig_linked_missing {
        decl.skip_updating_sockets = true;
        return decl;
    }
    decl.use_custom_socket_order = true;
    fn walk(
        items: &[InterfaceItem],
        is_root: bool,
        draws_buttons: bool,
        structure_types: &HashMap<String, &'static str>,
        panel_path: &mut Vec<String>,
        decl: &mut GroupDeclaration,
    ) {
        let mut layout_added = false;
        let mut maybe_layout = |decl: &mut GroupDeclaration| {
            if draws_buttons && is_root && !layout_added {
                decl.default_layout_added = true;
                layout_added = true;
            }
        };
        for item in items {
            match item {
                InterfaceItem::Socket {
                    name,
                    identifier,
                    is_input,
                    socket_type,
                    description,
                    hide_value,
                    compact,
                    panel_toggle,
                    optional_label,
                } => {
                    if *is_input {
                        maybe_layout(decl);
                    }
                    decl.sockets.push(InterfaceSocketDecl {
                        name: name.clone(),
                        identifier: identifier.clone(),
                        is_input: *is_input,
                        decl_kind: decl_kind_for(*socket_type),
                        description: description.clone(),
                        hide_value: *hide_value,
                        compact: *compact,
                        panel_toggle: *panel_toggle,
                        optional_label: *optional_label,
                        structure_type: structure_types.get(identifier).copied(),
                        panel_path: panel_path.clone(),
                    });
                }
                InterfaceItem::Panel { name, identifier, default_closed, items, .. } => {
                    maybe_layout(decl);
                    decl.panels.push((name.clone(), identifier.clone(), *default_closed));
                    panel_path.push(identifier.clone());
                    walk(items, false, draws_buttons, structure_types, panel_path, decl);
                    panel_path.pop();
                }
            }
        }
        maybe_layout(decl);
    }
    walk(items, true, draws_buttons, structure_types, &mut Vec::new(), &mut decl);
    decl
}

/// Group input/output declarations: interface sockets of matching direction
/// plus the trailing extend socket.
pub fn group_io_declare(items: &[InterfaceItem], want_inputs: bool) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = items
        .iter()
        .filter_map(|item| match item {
            InterfaceItem::Socket { name, identifier, is_input, .. }
                if *is_input == want_inputs =>
            {
                Some((name.clone(), identifier.clone()))
            }
            _ => None,
        })
        .collect();
    out.push((String::new(), "__extend__".into()));
    out
}

/// Insert-link through the extend socket creates a new interface socket;
/// extend-to-extend is refused; ordinary links pass through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertLinkResult {
    PassThrough,
    Refused,
    CreateInterfaceSocket,
}

pub fn group_insert_link(from_identifier: &str, to_identifier: &str, from_is_extend_side: bool) -> InsertLinkResult {
    let extend_id = if from_is_extend_side { from_identifier } else { to_identifier };
    let other_id = if from_is_extend_side { to_identifier } else { from_identifier };
    if !extend_id.starts_with("__extend__") {
        return InsertLinkResult::PassThrough;
    }
    if other_id.starts_with("__extend__") {
        return InsertLinkResult::Refused;
    }
    InsertLinkResult::CreateInterfaceSocket
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeTypeDecl {
    pub idname: &'static str,
    pub ui_name: &'static str,
    pub ui_description: &'static str,
    pub nclass: &'static str,
    pub enum_name_legacy: Option<&'static str>,
    pub default_width: Option<i32>,
    pub min_width: Option<i32>,
    pub max_width_unbounded: bool,
    pub no_muting: bool,
    pub storage_name: Option<&'static str>,
}

pub fn register_node_type_frame() -> NodeTypeDecl {
    NodeTypeDecl {
        idname: "NodeFrame",
        ui_name: "Frame",
        ui_description: "Collect related nodes together in a common area. Useful for organization when the re-usability of a node group is not required",
        nclass: "NODE_CLASS_LAYOUT",
        enum_name_legacy: Some("FRAME"),
        default_width: Some(160),
        min_width: Some(100),
        max_width_unbounded: true,
        no_muting: false,
        storage_name: Some("NodeFrame"),
    }
}

/// Frame storage defaults: shrink flag set, label size 20.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeFrameStorage {
    pub shrink: bool,
    pub label_size: i32,
}
pub fn node_frame_init() -> NodeFrameStorage {
    NodeFrameStorage { shrink: true, label_size: 20 }
}

pub fn register_node_type_reroute() -> NodeTypeDecl {
    NodeTypeDecl {
        idname: "NodeReroute",
        ui_name: "Reroute",
        ui_description: "A single-socket organization tool that supports one input and multiple outputs",
        nclass: "NODE_CLASS_LAYOUT",
        enum_name_legacy: Some("REROUTE"),
        default_width: None,
        min_width: None,
        max_width_unbounded: false,
        no_muting: false,
        storage_name: Some("NodeReroute"),
    }
}

/// Reroute/implicit-conversion storage default socket type.
pub const DEFAULT_TYPE_IDNAME: &str = "NodeSocketColor";

/// Reroute declaration: Custom Input/Output with dynamic structure type.
pub fn node_reroute_declare(type_idname: &str) -> [( &'static str, String, &'static str); 2] {
    [
        ("Input", type_idname.into(), "Dynamic"),
        ("Output", type_idname.into(), "Dynamic"),
    ]
}

pub fn socket_type_poll(
    socket_type_found: bool,
    tree_supports: Option<bool>,
) -> (bool, Option<&'static str>) {
    if !socket_type_found {
        return (false, Some("Socket type not found"));
    }
    if tree_supports == Some(false) {
        return (false, Some("Socket type not supported"));
    }
    (true, None)
}

/// Priority of a reroute target socket: lower node index wins, then lower
/// socket index. Upstream `operator>` is intentionally inverted-named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RerouteTargetPriority {
    pub node_i: i32,
    pub socket_in_node_i: i32,
}

impl Default for RerouteTargetPriority {
    fn default() -> Self {
        Self { node_i: i32::MAX, socket_in_node_i: i32::MAX }
    }
}

impl RerouteTargetPriority {
    /// True when `self` should keep priority over `other` (upstream `>`).
    pub fn wins_over(&self, other: RerouteTargetPriority) -> bool {
        if self.node_i == other.node_i {
            return self.socket_in_node_i < other.socket_in_node_i;
        }
        self.node_i < other.node_i
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RerouteNode {
    pub index: usize,
    pub type_idname: String,
    /// Type of the reroute's own input socket (fallback).
    pub input_type_idname: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub from_node: usize,
    pub to_node: usize,
    pub from_is_reroute: bool,
    pub to_is_reroute: bool,
    pub from_type_idname: String,
    pub to_type_idname: String,
    pub to_node_index: usize,
    pub to_socket_index: usize,
}

/// `ntree_update_reroute_nodes`: group connected reroutes (disjoint set),
/// source type wins over destination type, destination chosen by target
/// priority, fallback is the group root's input type. Returns new type per
/// reroute index (only entries that change are `Some`).
pub fn ntree_update_reroute_nodes(
    reroutes: &[RerouteNode],
    reroute_links: &[(usize, usize)], // reroute positions connected output->input
    links: &[Link],
) -> Vec<Option<String>> {
    let n = reroutes.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for &(a, b) in reroute_links {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra != rb {
            parent[ra] = rb;
        }
    }
    let pos_by_index: HashMap<usize, usize> =
        reroutes.iter().enumerate().map(|(i, r)| (r.index, i)).collect();
    let mut dst_type: HashMap<usize, String> = HashMap::new();
    let mut src_type: HashMap<usize, String> = HashMap::new();
    let mut dst_priority: HashMap<usize, RerouteTargetPriority> = HashMap::new();
    for link in links {
        if link.from_is_reroute == link.to_is_reroute {
            continue;
        }
        if !link.to_is_reroute {
            let Some(&pos) = pos_by_index.get(&link.from_node) else { continue };
            let root = find(&mut parent, pos);
            let priority = RerouteTargetPriority {
                node_i: link.to_node_index as i32,
                socket_in_node_i: link.to_socket_index as i32,
            };
            let current = dst_priority.get(&root).copied().unwrap_or_default();
            if current.wins_over(priority) && dst_type.contains_key(&root) {
                continue;
            }
            // First candidate always taken (upstream priority starts at MAX).
            if dst_type.contains_key(&root) && current.wins_over(priority) {
                continue;
            }
            dst_priority.insert(root, priority);
            dst_type.insert(root, link.to_type_idname.clone());
        } else {
            let Some(&pos) = pos_by_index.get(&link.to_node) else { continue };
            let root = find(&mut parent, pos);
            src_type.insert(root, link.from_type_idname.clone());
        }
    }
    (0..n)
        .map(|i| {
            let root = find(&mut parent, i);
            let ty = src_type
                .get(&root)
                .or_else(|| dst_type.get(&root))
                .cloned()
                .unwrap_or_else(|| reroutes[root].input_type_idname.clone());
            if ty != reroutes[i].type_idname { Some(ty) } else { None }
        })
        .collect()
}

/// Reachability to an active output node (DFS over downstream links).
pub fn node_is_connected_to_output(
    start_downstream: &[usize],
    downstream: &HashMap<usize, Vec<usize>>,
    is_active_output: impl Fn(usize) -> bool,
) -> bool {
    let mut stack: Vec<usize> = start_downstream.to_vec();
    let mut seen = std::collections::HashSet::new();
    while let Some(node) = stack.pop() {
        if !seen.insert(node) {
            continue;
        }
        for &next in downstream.get(&node).map(|v| v.as_slice()).unwrap_or(&[]) {
            if is_active_output(next) {
                return true;
            }
            stack.push(next);
        }
    }
    false
}

pub fn register_node_type_implicit_conversion() -> NodeTypeDecl {
    NodeTypeDecl {
        idname: "NodeImplicitConversion",
        ui_name: "Implicit Conversion",
        ui_description: "Implicitly convert the input value to a fixed socket type",
        nclass: "NODE_CLASS_CONVERTER",
        enum_name_legacy: None,
        default_width: None,
        min_width: None,
        max_width_unbounded: false,
        no_muting: false,
        storage_name: Some("NodeImplicitConversion"),
    }
}

/// Implicit conversion label: "To <socket type name>", fallback UI name.
pub fn node_implicit_conversion_label(socket_type_name: Option<&str>) -> String {
    match socket_type_name {
        Some(name) => format!("To {name}"),
        None => "Implicit Conversion".into(),
    }
}

/// Geometry exec / compositor op both pass the value through unchanged;
/// compositor execution is synchronous.
pub fn node_implicit_conversion_geo_exec<T>(value: T) -> T {
    value
}
pub const IMPLICIT_CONVERSION_ASYNC: bool = false;

pub fn register_node_type_group_input() -> NodeTypeDecl {
    NodeTypeDecl {
        idname: "NodeGroupInput",
        ui_name: "Group Input",
        ui_description: "Expose connected data from inside a node group as inputs to its interface",
        nclass: "NODE_CLASS_INTERFACE",
        enum_name_legacy: Some("GROUP_INPUT"),
        default_width: None,
        min_width: None,
        max_width_unbounded: false,
        no_muting: true,
        storage_name: None,
    }
}

pub fn register_node_type_group_output() -> NodeTypeDecl {
    NodeTypeDecl {
        idname: "NodeGroupOutput",
        ui_name: "Group Output",
        ui_description: "Output data from inside of a node group",
        nclass: "NODE_CLASS_INTERFACE",
        enum_name_legacy: Some("GROUP_OUTPUT"),
        default_width: None,
        min_width: None,
        max_width_unbounded: false,
        no_muting: true,
        storage_name: None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraInfoRow {
    pub text: &'static str,
    pub icon: &'static str,
    pub tooltip: &'static str,
}

/// Group-output extra info: compositor first-output color checks plus
/// unused-output warning when multiple group outputs exist.
pub fn node_group_output_extra_info(
    is_compositor: bool,
    edit_tree_is_node_tree: bool,
    output_types: &[SocketType],
    group_output_count: usize,
    is_active_output: bool,
) -> Vec<ExtraInfoRow> {
    let mut rows = Vec::new();
    if is_compositor && edit_tree_is_node_tree && !output_types.is_empty() {
        if output_types[0] != SocketType::Color {
            rows.push(ExtraInfoRow {
                text: "Wrong Output Type",
                icon: "ICON_STATUS_ERROR",
                tooltip: "Node group's first output must be a color output",
            });
        } else if output_types.len() > 1 {
            rows.push(ExtraInfoRow {
                text: "Ignored Outputs",
                icon: "ICON_STATUS_WARNING",
                tooltip: "Only the first output is considered while the rest are ignored",
            });
        }
    }
    if group_output_count > 1 && !is_active_output {
        rows.push(ExtraInfoRow {
            text: "Unused Output",
            icon: "ICON_STATUS_ERROR",
            tooltip: "There are multiple group output nodes and this one is not active",
        });
    }
    rows
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeCommentStorage {
    pub text: String,
    pub visible_lines: i32,
}

pub fn node_comment_init() -> NodeCommentStorage {
    NodeCommentStorage { text: "## Comment".into(), visible_lines: 5 }
}

pub fn register_node_type_comment() -> NodeTypeDecl {
    NodeTypeDecl {
        idname: "NodeComment",
        ui_name: "Comment",
        ui_description: "Add explanations to the node group",
        nclass: "NODE_CLASS_INTERFACE",
        enum_name_legacy: None,
        default_width: Some(200),
        min_width: None,
        max_width_unbounded: true,
        no_muting: true,
        storage_name: Some("NodeComment"),
    }
}

pub fn all_registered_node_types() -> Vec<NodeTypeDecl> {
    vec![
        register_node_type_frame(),
        register_node_type_reroute(),
        register_node_type_implicit_conversion(),
        register_node_type_group_input(),
        register_node_type_group_output(),
        register_node_type_comment(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_basics() {
        assert_eq!(node_group_label(Some("NTGroup")), "Group");
        assert_eq!(node_group_label(None), "Missing Data-Block");
        assert_eq!(node_group_ui_class(Some(NodeColorTag::Geometry)), "NODE_CLASS_GEOMETRY");
        assert_eq!(node_group_ui_class(None), "NODE_CLASS_GROUP");
        assert!(!node_group_poll(Some((1, 1)), Some((1, 1)), &[]).0);
        assert!(node_group_poll(Some((1, 1)), None, &[]).0);
    }
    #[test]
    fn declare_panels_and_extend() {
        let items = vec![
            InterfaceItem::Socket {
                name: "Value".into(),
                identifier: "Value".into(),
                is_input: true,
                socket_type: Some(SocketType::Float),
                description: String::new(),
                hide_value: false,
                compact: false,
                panel_toggle: false,
                optional_label: false,
            },
            InterfaceItem::Panel {
                name: "P".into(),
                identifier: "P".into(),
                description: String::new(),
                default_closed: true,
                items: vec![],
            },
        ];
        let decl = node_group_declare(true, Some(&items), false, false, true, &HashMap::new());
        assert!(decl.use_custom_socket_order && decl.default_layout_added);
        assert_eq!(decl.sockets[0].decl_kind, "Float");
        assert_eq!(decl.panels.len(), 1);
        assert!(node_group_declare(true, Some(&items), true, false, true, &HashMap::new())
            .skip_updating_sockets);
        assert_eq!(group_io_declare(&items, true).last().unwrap().1, "__extend__");
        assert_eq!(group_insert_link("__extend__", "__extend__", true), InsertLinkResult::Refused);
        assert_eq!(
            group_insert_link("__extend__", "Value", true),
            InsertLinkResult::CreateInterfaceSocket
        );
    }
    #[test]
    fn reroute_propagation_source_wins() {
        let reroutes = vec![
            RerouteNode { index: 0, type_idname: "NodeSocketColor".into(), input_type_idname: "NodeSocketColor".into() },
            RerouteNode { index: 1, type_idname: "NodeSocketColor".into(), input_type_idname: "NodeSocketColor".into() },
        ];
        let links = vec![
            Link {
                from_node: 9, to_node: 0, from_is_reroute: false, to_is_reroute: true,
                from_type_idname: "NodeSocketFloat".into(), to_type_idname: "NodeSocketColor".into(),
                to_node_index: 0, to_socket_index: 0,
            },
            Link {
                from_node: 1, to_node: 8, from_is_reroute: true, to_is_reroute: false,
                from_type_idname: "NodeSocketColor".into(), to_type_idname: "NodeSocketVector".into(),
                to_node_index: 8, to_socket_index: 0,
            },
        ];
        let updates = ntree_update_reroute_nodes(&reroutes, &[(0, 1)], &links);
        assert_eq!(updates, vec![Some("NodeSocketFloat".into()), Some("NodeSocketFloat".into())]);
    }
    #[test]
    fn registrations_and_extra_info() {
        assert_eq!(all_registered_node_types().len(), 6);
        assert_eq!(node_frame_init().label_size, 20);
        assert_eq!(node_comment_init().text, "## Comment");
        assert_eq!(node_implicit_conversion_label(Some("Float")), "To Float");
        let rows = node_group_output_extra_info(true, true, &[SocketType::Float], 2, false);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].text, "Wrong Output Type");
    }
}

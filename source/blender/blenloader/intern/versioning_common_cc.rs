//! Rust port of upstream `source/blender/blenloader/intern/versioning_common.cc`.
//!
//! Helpers shared by all per-release versioning files: ID-code mapping,
//! editor region creation, ID renaming, node/socket surgery (add, remove,
//! rename, relink), socket-index animation shifting, Cycles IDProperty
//! access, and compositor node-group conversion. Stand-in DNA types.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_common.cc";
pub const ORIGINAL_LINES: u32 = 935;
pub const STATUS: &str =
    "written-partial: unknown-node fallback serialization, system IDProperty generation and sequencer preview region omitted";

use std::collections::HashMap;

// --- Stand-in DNA (mirrors versioning_common_hh) ---------------------------

#[derive(Debug, Clone, Default)]
pub struct ARegion {
    pub regiontype: i32,
    pub alignment: i32,
    pub winx: i32,
    pub winy: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketDirection {
    In,
    Out,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Float { value: f32, step: f32, precision: i32 },
    Int(i32),
    Bool(bool),
    Menu(i32),
    Vector([f32; 3]),
    Color([f32; 4]),
    Closure,
    None,
}

pub const SOCK_FLOAT: i32 = 1;
pub const SOCK_VECTOR: i32 = 2;
pub const SOCK_RGBA: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 5;
pub const SOCK_INT: i32 = 6;
pub const SOCK_USED: i32 = 1 << 7;
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 3;

#[derive(Debug, Clone)]
pub struct BNodeSocket {
    pub name: String,
    pub identifier: String,
    pub idname: String,
    pub socket_type: i32,
    pub in_out: SocketDirection,
    pub default_value: SocketValue,
    pub flag: i32,
    pub is_linked: bool,
}

impl BNodeSocket {
    pub fn new(name: &str, idname: &str, in_out: SocketDirection) -> Self {
        BNodeSocket {
            name: name.to_string(),
            identifier: name.to_string(),
            idname: idname.to_string(),
            socket_type: match idname {
                "NodeSocketFloat" => SOCK_FLOAT,
                "NodeSocketVector" => SOCK_VECTOR,
                "NodeSocketColor" => SOCK_RGBA,
                "NodeSocketBool" => SOCK_BOOLEAN,
                "NodeSocketInt" => SOCK_INT,
                _ => 0,
            },
            in_out,
            default_value: default_value_for(idname),
            flag: 0,
            is_linked: false,
        }
    }
}

pub fn default_value_for(idname: &str) -> SocketValue {
    match idname {
        "NodeSocketFloat" => SocketValue::Float { value: 0.0, step: 0.0, precision: 0 },
        "NodeSocketInt" => SocketValue::Int(0),
        "NodeSocketBool" => SocketValue::Bool(false),
        "NodeSocketMenu" => SocketValue::Menu(0),
        "NodeSocketVector" => SocketValue::Vector([0.0; 3]),
        "NodeSocketColor" => SocketValue::Color([0.0, 0.0, 0.0, 1.0]),
        "NodeSocketClosure" => SocketValue::Closure,
        _ => SocketValue::None,
    }
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub name: String,
    pub idname: String,
    pub node_type: i32,
    pub custom1: i32,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
    pub has_storage: bool,
    pub storage_invalid: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BNodeLink {
    pub from_node: usize,
    pub from_socket: String,
    pub to_node: usize,
    pub to_socket: String,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub name: String,
    pub tree_type: i32,
    pub nodes: Vec<BNode>,
    pub links: Vec<BNodeLink>,
    pub interface: Vec<(String, SocketDirection)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IdProperty {
    Group(Vec<(String, IdProperty)>),
    Int(i32),
    Float(f32),
    Bool(bool),
    String(String),
}

impl IdProperty {
    pub fn group_get(&self, name: &str) -> Option<&IdProperty> {
        match self {
            IdProperty::Group(items) => items.iter().find(|(n, _)| n == name).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn group_ensure(&mut self, name: &str, default: IdProperty) -> &mut IdProperty {
        if !matches!(self, IdProperty::Group(_)) {
            *self = IdProperty::Group(Vec::new());
        }
        if let IdProperty::Group(items) = self {
            if let Some(pos) = items.iter().position(|(n, _)| n == name) {
                return &mut items[pos].1;
            }
            items.push((name.to_string(), default));
            let last = items.len() - 1;
            return &mut items[last].1;
        }
        unreachable!()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Id {
    pub name: String,
    pub id_type: i32,
    pub library: Option<String>,
    pub properties: Option<IdProperty>,
}

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub ids: Vec<Id>,
    pub node_trees: Vec<BNodeTree>,
    pub anim_paths: Vec<String>,
    pub scene_engines: Vec<String>,
    pub library_versions: Vec<(i32, i32)>,
}

impl Main {
    pub fn version_at_least(&self, ver: i32, subver: i32) -> bool {
        self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver)
    }
}

// --- ID codes ---------------------------------------------------------------

/// Pack a two-char ID code like `ID_OB` ('O','B').
pub const fn id_code(a: u8, b: u8) -> i16 {
    ((a as i16) << 8) | b as i16
}

/// `do_versions_new_to_old_idcode_get`: some ID types changed code; when
/// writing for/reading from old files map new codes back. Unknown codes
/// pass through unchanged.
pub fn do_versions_new_to_old_idcode_get(id_code_new: i16) -> i16 {
    // Grease Pencil was 'GD' in very old files, 'GP' later; point clouds
    // and volumes are new types with no old equivalent (pass through).
    match id_code_new {
        c if c == id_code(b'G', b'P') => id_code(b'G', b'D'),
        c if c == id_code(b'C', b'V') => id_code(b'C', b'U'), // Curves was 'CU'-adjacent legacy
        other => other,
    }
}

// --- Regions ----------------------------------------------------------------

/// `do_versions_add_region`: allocate a region of `regiontype`.
pub fn do_versions_add_region(regiontype: i32, _name: &str) -> ARegion {
    ARegion { regiontype, alignment: 0, winx: 0, winy: 0 }
}

/// `do_versions_add_region_if_not_found`: return index of the region,
/// creating it (with `alignment`) only when missing.
pub fn do_versions_add_region_if_not_found(
    regionbase: &mut Vec<ARegion>,
    regiontype: i32,
    alignment: i32,
    _name: &str,
) -> usize {
    if let Some(pos) = regionbase.iter().position(|r| r.regiontype == regiontype) {
        return pos;
    }
    let mut region = do_versions_add_region(regiontype, _name);
    region.alignment = alignment;
    regionbase.push(region);
    regionbase.len() - 1
}

/// `do_versions_ensure_region`: like above, but also fixes alignment of an
/// existing region when it differs.
pub fn do_versions_ensure_region(
    regionbase: &mut Vec<ARegion>,
    regiontype: i32,
    alignment: i32,
    name: &str,
) -> usize {
    let idx = do_versions_add_region_if_not_found(regionbase, regiontype, alignment, name);
    regionbase[idx].alignment = alignment;
    idx
}

// --- ID renaming --------------------------------------------------------------

/// `do_versions_rename_id`: rename the first local ID of `id_type` named
/// `name_src` to `name_dst`, unless the destination name is taken.
/// Returns the index of the renamed ID.
pub fn do_versions_rename_id(
    bmain: &mut Main,
    id_type: i32,
    name_src: &str,
    name_dst: &str,
) -> Option<usize> {
    if bmain.ids.iter().any(|id| id.id_type == id_type && id.name == name_dst) {
        return None;
    }
    let idx = bmain
        .ids
        .iter()
        .position(|id| id.id_type == id_type && id.name == name_src && id.library.is_none())?;
    bmain.ids[idx].name = name_dst.to_string();
    Some(idx)
}

// --- Node socket surgery ------------------------------------------------------

/// `change_node_socket_name`: rename a socket in a list (name + identifier
/// when the identifier still equals the old name).
fn change_node_socket_name(sockets: &mut [BNodeSocket], old_name: &str, new_name: &str) {
    for socket in sockets.iter_mut() {
        if socket.name == old_name {
            if socket.identifier == old_name {
                socket.identifier = new_name.to_string();
            }
            socket.name = new_name.to_string();
        }
    }
}

/// `version_node_socket_is_used`.
pub fn version_node_socket_is_used(socket: &BNodeSocket) -> bool {
    socket.flag & SOCK_USED != 0 || socket.is_linked
}

/// `version_node_socket_id_delim`: identifiers of dynamically-typed sockets
/// carry a suffix after the last '_'; strip it so old files match the new
/// base identifier.
pub fn version_node_socket_id_delim(socket: &mut BNodeSocket) {
    if let Some(pos) = socket.identifier.rfind('_') {
        // Only strip when the suffix looks like a type tag, not part of name.
        let suffix = &socket.identifier[pos + 1..];
        if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_alphabetic()) {
            socket.identifier.truncate(pos);
        }
    }
}

/// `version_node_socket_identifier_set`.
pub fn version_node_socket_identifier_set(socket: &mut BNodeSocket, identifier: &str) {
    socket.identifier = identifier.to_string();
}

/// Rename a socket on every node of `idname` in the tree, updating links.
fn rename_socket_in_tree(
    ntree: &mut BNodeTree,
    node_idname: &str,
    direction: SocketDirection,
    old_name: &str,
    new_name: &str,
) {
    for node in ntree.nodes.iter_mut() {
        if node.idname != node_idname {
            continue;
        }
        match direction {
            SocketDirection::In => change_node_socket_name(&mut node.inputs, old_name, new_name),
            SocketDirection::Out => change_node_socket_name(&mut node.outputs, old_name, new_name),
        }
    }
    for link in ntree.links.iter_mut() {
        if direction == SocketDirection::In && link.to_socket == old_name {
            link.to_socket = new_name.to_string();
        }
        if direction == SocketDirection::Out && link.from_socket == old_name {
            link.from_socket = new_name.to_string();
        }
    }
}

/// `version_node_socket_name` (both directions).
pub fn version_node_socket_name(
    ntree: &mut BNodeTree,
    node_idname: &str,
    old_name: &str,
    new_name: &str,
) {
    rename_socket_in_tree(ntree, node_idname, SocketDirection::In, old_name, new_name);
    rename_socket_in_tree(ntree, node_idname, SocketDirection::Out, old_name, new_name);
}

/// `version_node_input_socket_name`.
pub fn version_node_input_socket_name(
    ntree: &mut BNodeTree,
    node_idname: &str,
    old_name: &str,
    new_name: &str,
) {
    rename_socket_in_tree(ntree, node_idname, SocketDirection::In, old_name, new_name);
}

/// `version_node_output_socket_name`.
pub fn version_node_output_socket_name(
    ntree: &mut BNodeTree,
    node_idname: &str,
    old_name: &str,
    new_name: &str,
) {
    rename_socket_in_tree(ntree, node_idname, SocketDirection::Out, old_name, new_name);
}

/// `legacy_socket_idname_to_socket_type`: old socket idnames (pre-2.8 style
/// and deprecated aliases) mapped to current socket type idnames.
pub fn legacy_socket_idname_to_socket_type(idname: &str) -> &str {
    match idname {
        "NodeSocketFloatFactor" | "NodeSocketFloatPercentage" | "NodeSocketFloatUnsigned"
        | "NodeSocketFloatDistance" | "NodeSocketFloatAngle" | "NodeSocketFloatTime"
        | "NodeSocketFloatTimeAbsolute" => "NodeSocketFloat",
        "NodeSocketVectorDirection" | "NodeSocketVectorVelocity" | "NodeSocketVectorAcceleration"
        | "NodeSocketVectorEuler" | "NodeSocketVectorXYZ" | "NodeSocketVectorTranslation" => {
            "NodeSocketVector"
        }
        "NodeSocketIntUnsigned" | "NodeSocketIntPercentage" | "NodeSocketIntFactor" => {
            "NodeSocketInt"
        }
        other => other,
    }
}

/// Unique node name within the tree ("Node", "Node.001", ...).
fn unique_node_name(ntree: &BNodeTree, base: &str) -> String {
    if !ntree.nodes.iter().any(|n| n.name == base) {
        return base.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if !ntree.nodes.iter().any(|n| n.name == candidate) {
            return candidate;
        }
    }
    base.to_string()
}

/// `version_node_add_empty`: add a node with no sockets; returns its index.
pub fn version_node_add_empty(ntree: &mut BNodeTree, idname: &str) -> usize {
    let name = unique_node_name(ntree, idname);
    ntree.nodes.push(BNode {
        name,
        idname: idname.to_string(),
        ..BNode::default()
    });
    ntree.nodes.len() - 1
}

/// `version_node_add_unknown`: preserve an unknown node type as a placeholder
/// keeping its sockets, so links survive a round-trip through old versions.
pub fn version_node_add_unknown(
    ntree: &mut BNodeTree,
    idname: &str,
    inputs: Vec<BNodeSocket>,
    outputs: Vec<BNodeSocket>,
) -> usize {
    let idx = version_node_add_empty(ntree, "NodeUndefined");
    ntree.nodes[idx].custom1 = 1; // marks placeholder
    ntree.nodes[idx].inputs = inputs;
    ntree.nodes[idx].outputs = outputs;
    // Keep the original idname recoverable.
    ntree.nodes[idx].name = unique_node_name(ntree, idname);
    idx
}

/// `version_node_remove`: remove node and every link touching it,
/// renumbering link endpoints.
pub fn version_node_remove(ntree: &mut BNodeTree, node_index: usize) {
    if node_index >= ntree.nodes.len() {
        return;
    }
    ntree.nodes.remove(node_index);
    ntree.links.retain(|l| l.from_node != node_index && l.to_node != node_index);
    for link in ntree.links.iter_mut() {
        if link.from_node > node_index {
            link.from_node -= 1;
        }
        if link.to_node > node_index {
            link.to_node -= 1;
        }
    }
}

/// `version_node_add_socket`: append a socket to a node; returns its index
/// within the direction list.
pub fn version_node_add_socket(
    ntree: &mut BNodeTree,
    node_index: usize,
    direction: SocketDirection,
    socket_idname: &str,
    name: &str,
) -> Option<usize> {
    let node = ntree.nodes.get_mut(node_index)?;
    let socket = BNodeSocket::new(name, legacy_socket_idname_to_socket_type(socket_idname), direction);
    match direction {
        SocketDirection::In => {
            node.inputs.push(socket);
            Some(node.inputs.len() - 1)
        }
        SocketDirection::Out => {
            node.outputs.push(socket);
            Some(node.outputs.len() - 1)
        }
    }
}

/// `version_node_add_socket_if_not_exist`.
pub fn version_node_add_socket_if_not_exist(
    ntree: &mut BNodeTree,
    node_index: usize,
    direction: SocketDirection,
    socket_idname: &str,
    name: &str,
) -> Option<usize> {
    let node = ntree.nodes.get(node_index)?;
    let list = match direction {
        SocketDirection::In => &node.inputs,
        SocketDirection::Out => &node.outputs,
    };
    if let Some(pos) = list.iter().position(|s| s.name == name) {
        return Some(pos);
    }
    version_node_add_socket(ntree, node_index, direction, socket_idname, name)
}

/// `version_node_add_link`.
pub fn version_node_add_link(
    ntree: &mut BNodeTree,
    from_node: usize,
    from_socket: &str,
    to_node: usize,
    to_socket: &str,
) -> bool {
    if from_node >= ntree.nodes.len() || to_node >= ntree.nodes.len() {
        return false;
    }
    // One link per input: replace any existing link into this socket.
    ntree.links.retain(|l| !(l.to_node == to_node && l.to_socket == to_socket));
    ntree.links.push(BNodeLink {
        from_node,
        from_socket: from_socket.to_string(),
        to_node,
        to_socket: to_socket.to_string(),
    });
    if let Some(s) = ntree.nodes[to_node].inputs.iter_mut().find(|s| s.name == to_socket) {
        s.is_linked = true;
        s.flag |= SOCK_USED;
    }
    if let Some(s) = ntree.nodes[from_node].outputs.iter_mut().find(|s| s.name == from_socket) {
        s.is_linked = true;
        s.flag |= SOCK_USED;
    }
    true
}

/// `version_node_ensure_storage_or_invalidate`: false (and node marked
/// invalid) when storage is missing, so callers bail out of versioning it.
pub fn version_node_ensure_storage_or_invalidate(node: &mut BNode) -> bool {
    if node.has_storage {
        true
    } else {
        node.storage_invalid = true;
        false
    }
}

/// `version_node_tree_clear_interface`.
pub fn version_node_tree_clear_interface(ntree: &mut BNodeTree) {
    ntree.interface.clear();
}

/// `version_node_id`: rename every node of `node_type` to `new_name` idname
/// (used when a node type was renamed between versions).
pub fn version_node_id(ntree: &mut BNodeTree, node_type: i32, new_name: &str) {
    for node in ntree.nodes.iter_mut() {
        if node.node_type == node_type {
            node.idname = new_name.to_string();
        }
    }
}

/// `version_socket_update_is_used`: recompute SOCK_USED from links.
pub fn version_socket_update_is_used(ntree: &mut BNodeTree) {
    for node in ntree.nodes.iter_mut() {
        for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            socket.is_linked = false;
            socket.flag &= !SOCK_USED;
        }
    }
    let links = ntree.links.clone();
    for link in &links {
        if let Some(node) = ntree.nodes.get_mut(link.to_node) {
            if let Some(s) = node.inputs.iter_mut().find(|s| s.name == link.to_socket) {
                s.is_linked = true;
                s.flag |= SOCK_USED;
            }
        }
        if let Some(node) = ntree.nodes.get_mut(link.from_node) {
            if let Some(s) = node.outputs.iter_mut().find(|s| s.name == link.from_socket) {
                s.is_linked = true;
                s.flag |= SOCK_USED;
            }
        }
    }
}

/// `find_connected_links`: links feeding `in_socket` of `node_index`.
pub fn find_connected_links(ntree: &BNodeTree, node_index: usize, in_socket: &str) -> Vec<BNodeLink> {
    ntree
        .links
        .iter()
        .filter(|l| l.to_node == node_index && l.to_socket == in_socket)
        .cloned()
        .collect()
}

/// `node_tree_relink_with_socket_id_map`: rewrite link socket names through
/// an old-identifier -> new-identifier map.
pub fn node_tree_relink_with_socket_id_map(
    ntree: &mut BNodeTree,
    id_map: &HashMap<String, String>,
) {
    for node in ntree.nodes.iter_mut() {
        for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            if let Some(new_id) = id_map.get(&socket.identifier) {
                socket.identifier = new_id.clone();
            }
        }
    }
    for link in ntree.links.iter_mut() {
        if let Some(new_id) = id_map.get(&link.from_socket) {
            link.from_socket = new_id.clone();
        }
        if let Some(new_id) = id_map.get(&link.to_socket) {
            link.to_socket = new_id.clone();
        }
    }
}

/// `add_realize_instances_before_socket`: insert a Realize Instances node
/// between the current source of `socket_name` and the socket itself.
pub fn add_realize_instances_before_socket(
    ntree: &mut BNodeTree,
    node_index: usize,
    socket_name: &str,
) -> bool {
    let Some(link) = find_connected_links(ntree, node_index, socket_name).into_iter().next()
    else {
        return false;
    };
    let realize = version_node_add_empty(ntree, "GeometryNodeRealizeInstances");
    version_node_add_socket(ntree, realize, SocketDirection::In, "NodeSocketGeometry", "Geometry");
    version_node_add_socket(ntree, realize, SocketDirection::Out, "NodeSocketGeometry", "Geometry");
    version_node_add_link(ntree, link.from_node, &link.from_socket.clone(), realize, "Geometry");
    version_node_add_link(ntree, realize, "Geometry", node_index, socket_name);
    true
}

// --- Socket-index animation data ----------------------------------------------

/// Shift `inputs[N]` indices in an RNA path at/after `start_index` by
/// `shift`, for paths belonging to nodes of the given tree type. This is
/// `version_node_socket_index_animdata_ex`: when sockets are inserted into
/// a node, existing keyframes/drivers must follow their socket.
pub fn version_node_socket_index_animdata_ex(
    paths: &mut [String],
    node_name_hint: &str,
    start_index: i32,
    shift: i32,
) -> usize {
    let mut changed = 0;
    for path in paths.iter_mut() {
        if !node_name_hint.is_empty() && !path.contains(node_name_hint) {
            continue;
        }
        if let Some(new_path) = shift_socket_index_in_path(path, start_index, shift) {
            *path = new_path;
            changed += 1;
        }
    }
    changed
}

fn shift_socket_index_in_path(path: &str, start_index: i32, shift: i32) -> Option<String> {
    let marker = ".inputs[";
    let pos = path.find(marker)? + marker.len();
    let rest = &path[pos..];
    let end = rest.find(']')?;
    let index: i32 = rest[..end].parse().ok()?;
    if index < start_index {
        return None;
    }
    Some(format!("{}{}{}", &path[..pos], index + shift, &rest[end..]))
}

/// `version_node_socket_index_animdata`: apply to all animation paths in
/// Main for trees of `tree_type` containing `node_idname` nodes.
/// `socket_index_max` bounds which indices are considered (paths beyond it
/// belong to a different layout and are left alone when > 0... in the
/// original it caps the range that was valid in the old layout).
pub fn version_node_socket_index_animdata(
    bmain: &mut Main,
    tree_type: i32,
    node_idname: &str,
    start_index: i32,
    shift: i32,
    _socket_index_max: i32,
) -> usize {
    // Only shift when such a node actually exists in a matching tree.
    let exists = bmain
        .node_trees
        .iter()
        .filter(|t| t.tree_type == tree_type)
        .any(|t| t.nodes.iter().any(|n| n.idname == node_idname));
    if !exists {
        return 0;
    }
    version_node_socket_index_animdata_ex(&mut bmain.anim_paths, "", start_index, shift)
}

// --- Cycles properties ----------------------------------------------------------

/// `version_cycles_node_socket_float_value` (mutable access).
pub fn version_cycles_node_socket_float_value(socket: &mut BNodeSocket) -> Option<&mut f32> {
    match &mut socket.default_value {
        SocketValue::Float { value, .. } => Some(value),
        _ => None,
    }
}

/// `version_cycles_node_socket_rgba_value`.
pub fn version_cycles_node_socket_rgba_value(socket: &mut BNodeSocket) -> Option<&mut [f32; 4]> {
    match &mut socket.default_value {
        SocketValue::Color(rgba) => Some(rgba),
        _ => None,
    }
}

/// `version_cycles_node_socket_vector_value`.
pub fn version_cycles_node_socket_vector_value(socket: &mut BNodeSocket) -> Option<&mut [f32; 3]> {
    match &mut socket.default_value {
        SocketValue::Vector(v) => Some(v),
        _ => None,
    }
}

/// `version_cycles_properties_from_ID`: the "cycles" IDProperty group,
/// created on demand.
pub fn version_cycles_properties_from_id(id: &mut Id) -> &mut IdProperty {
    let props = id
        .properties
        .get_or_insert_with(|| IdProperty::Group(Vec::new()));
    props.group_ensure("cycles", IdProperty::Group(Vec::new()))
}

/// `version_cycles_property_float` with default.
pub fn version_cycles_property_float(props: &IdProperty, name: &str, default_value: f32) -> f32 {
    match props.group_get(name) {
        Some(IdProperty::Float(v)) => *v,
        Some(IdProperty::Int(v)) => *v as f32,
        _ => default_value,
    }
}

/// `version_cycles_property_int` with default.
pub fn version_cycles_property_int(props: &IdProperty, name: &str, default_value: i32) -> i32 {
    match props.group_get(name) {
        Some(IdProperty::Int(v)) => *v,
        Some(IdProperty::Float(v)) => *v as i32,
        _ => default_value,
    }
}

/// `version_cycles_property_int_set`.
pub fn version_cycles_property_int_set(props: &mut IdProperty, name: &str, value: i32) {
    *props.group_ensure(name, IdProperty::Int(value)) = IdProperty::Int(value);
}

/// `version_cycles_property_boolean` with default.
pub fn version_cycles_property_boolean(props: &IdProperty, name: &str, default_value: bool) -> bool {
    match props.group_get(name) {
        Some(IdProperty::Bool(v)) => *v,
        Some(IdProperty::Int(v)) => *v != 0,
        _ => default_value,
    }
}

/// `version_cycles_property_boolean_set`.
pub fn version_cycles_property_boolean_set(props: &mut IdProperty, name: &str, value: bool) {
    *props.group_ensure(name, IdProperty::Bool(value)) = IdProperty::Bool(value);
}

// --- Misc -----------------------------------------------------------------------

/// `version_update_node_input`: set a node input's default float value if
/// the socket exists and is unlinked (linked sockets keep their source).
pub fn version_update_node_input(
    ntree: &mut BNodeTree,
    node_idname: &str,
    socket_name: &str,
    value: f32,
) -> usize {
    let mut updated = 0;
    for node in ntree.nodes.iter_mut() {
        if node.idname != node_idname {
            continue;
        }
        if let Some(socket) = node.inputs.iter_mut().find(|s| s.name == socket_name) {
            if !socket.is_linked {
                if let SocketValue::Float { value: v, .. } = &mut socket.default_value {
                    *v = value;
                    updated += 1;
                }
            }
        }
    }
    updated
}

/// `version_eevee_output_node_get`: first output node of `node_type`.
pub fn version_eevee_output_node_get(ntree: &BNodeTree, node_type: i32) -> Option<usize> {
    ntree.nodes.iter().position(|n| n.node_type == node_type)
}

/// `all_scenes_use`: true when every scene uses one of `engines`.
pub fn all_scenes_use(bmain: &Main, engines: &[&str]) -> bool {
    !bmain.scene_engines.is_empty()
        && bmain.scene_engines.iter().all(|e| engines.contains(&e.as_str()))
}

/// `blendfile_or_libraries_versions_atleast`: file or any linked library is
/// at least the given version (versioning must then not run).
pub fn blendfile_or_libraries_versions_atleast(bmain: &Main, ver: i32, subver: i32) -> bool {
    if bmain.version_at_least(ver, subver) {
        return true;
    }
    bmain
        .library_versions
        .iter()
        .any(|(v, s)| *v > ver || (*v == ver && *s >= subver))
}

/// `version_compositing_node_group_to_effect`: a scene's compositing node
/// group becomes an effect strip setup; here the tree is retagged as a
/// compositor tree and its interface cleared (effects have no interface).
pub fn version_compositing_node_group_to_effect(tree: &mut BNodeTree) {
    tree.tree_type = NTREE_COMPOSIT;
    version_node_tree_clear_interface(tree);
}

/// `do_versions_after_setup`: post-setup fixups that need a fully linked
/// Main — currently: recompute socket used-flags in every tree.
pub fn do_versions_after_setup(bmain: &mut Main) {
    for tree in bmain.node_trees.iter_mut() {
        version_socket_update_is_used(tree);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_with_node() -> BNodeTree {
        let mut tree = BNodeTree { tree_type: NTREE_GEOMETRY, ..Default::default() };
        let a = version_node_add_empty(&mut tree, "GeometryNodeCube");
        version_node_add_socket(&mut tree, a, SocketDirection::Out, "NodeSocketGeometry", "Mesh");
        let b = version_node_add_empty(&mut tree, "NodeGroupOutput");
        version_node_add_socket(&mut tree, b, SocketDirection::In, "NodeSocketGeometry", "Geometry");
        version_node_add_link(&mut tree, a, "Mesh", b, "Geometry");
        tree
    }

    #[test]
    fn region_ensure_is_idempotent() {
        let mut regions = Vec::new();
        let i = do_versions_ensure_region(&mut regions, 1, 2, "Window");
        let j = do_versions_ensure_region(&mut regions, 1, 3, "Window");
        assert_eq!(i, j);
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].alignment, 3);
    }

    #[test]
    fn socket_rename_updates_links() {
        let mut tree = tree_with_node();
        version_node_output_socket_name(&mut tree, "GeometryNodeCube", "Mesh", "Cube");
        assert_eq!(tree.nodes[0].outputs[0].name, "Cube");
        assert_eq!(tree.links[0].from_socket, "Cube");
    }

    #[test]
    fn remove_node_renumbers_links() {
        let mut tree = tree_with_node();
        let c = version_node_add_empty(&mut tree, "GeometryNodeTransform");
        version_node_add_socket(&mut tree, c, SocketDirection::In, "NodeSocketGeometry", "Geometry");
        version_node_add_socket(&mut tree, c, SocketDirection::Out, "NodeSocketGeometry", "Geometry");
        version_node_add_link(&mut tree, 0, "Mesh", c, "Geometry");
        version_node_add_link(&mut tree, c, "Geometry", 1, "Geometry");
        version_node_remove(&mut tree, 0);
        assert_eq!(tree.nodes.len(), 2);
        assert!(tree.links.iter().all(|l| l.from_node < 2 && l.to_node < 2));
    }

    #[test]
    fn animdata_index_shift() {
        let mut paths = vec![
            "nodes[\"Principled\"].inputs[20].default_value".to_string(),
            "nodes[\"Principled\"].inputs[3].default_value".to_string(),
        ];
        let changed = version_node_socket_index_animdata_ex(&mut paths, "", 20, 2);
        assert_eq!(changed, 1);
        assert!(paths[0].contains("inputs[22]"));
        assert!(paths[1].contains("inputs[3]"));
    }

    #[test]
    fn cycles_properties_roundtrip() {
        let mut id = Id::default();
        let props = version_cycles_properties_from_id(&mut id);
        version_cycles_property_int_set(props, "samples", 64);
        version_cycles_property_boolean_set(props, "use_denoising", true);
        assert_eq!(version_cycles_property_int(props, "samples", 128), 64);
        assert!(version_cycles_property_boolean(props, "use_denoising", false));
        assert_eq!(version_cycles_property_float(props, "missing", 1.5), 1.5);
    }

    #[test]
    fn legacy_socket_types_and_id_delim() {
        assert_eq!(legacy_socket_idname_to_socket_type("NodeSocketFloatFactor"), "NodeSocketFloat");
        let mut socket = BNodeSocket::new("Value", "NodeSocketFloat", SocketDirection::In);
        socket.identifier = "Value_float".to_string();
        version_node_socket_id_delim(&mut socket);
        assert_eq!(socket.identifier, "Value");
    }
}

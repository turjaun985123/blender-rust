//! Rust port of `source/blender/nodes/shader/materialx/node_parser.cc`: base MaterialX node parsing over tree records.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/shader/materialx/node_parser.cc";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str = "written-partial: group/group-input dispatch delegated to caller callbacks (group_nodes port); MaterialX document mutation represented by item records and name cache";

/// Item types in upstream order (arithmetic types ordered by cast rank).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ItemType {
    Any = 0, Empty, Multioutput, String, Filename,
    Boolean, Integer, Float, Vector2, Vector3, Color3, Vector4, Color4,
    Bsdf, Edf, DisplacementShader, SurfaceShader, Material, SurfaceOpacity,
}
impl ItemType {
    pub fn type_str(self) -> &'static str {
        match self {
            ItemType::Any => "any", ItemType::Empty => "",
            ItemType::Multioutput => "multioutput", ItemType::String => "string",
            ItemType::Filename => "filename", ItemType::Boolean => "boolean",
            ItemType::Integer => "integer", ItemType::Float => "float",
            ItemType::Vector2 => "vector2", ItemType::Vector3 => "vector3",
            ItemType::Vector4 => "vector4", ItemType::Color3 => "color3",
            ItemType::Color4 => "color4", ItemType::Bsdf => "BSDF",
            ItemType::Edf => "EDF", ItemType::DisplacementShader => "displacementshader",
            ItemType::SurfaceShader => "surfaceshader", ItemType::Material => "material",
            ItemType::SurfaceOpacity => "opacity",
        }
    }
    pub fn is_arithmetic(self) -> bool {
        self >= ItemType::Boolean && self <= ItemType::Color4
    }
}
/// Socket datatypes (DNA_node_types.h).
pub mod socket_type {
    pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1; pub const RGBA: i32 = 2;
    pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4; pub const INT: i32 = 6;
    pub const STRING: i32 = 7; pub const CUSTOM: i32 = -1;
}
#[derive(Clone, Debug, PartialEq)]
pub enum MxValue {
    Bool(bool), Int(i32), Float(f32), Vector3([f32; 3]), Color4([f32; 4]),
    Color3([f32; 3]), String(String),
}
impl MxValue {
    pub fn value_type(&self) -> ItemType {
        match self {
            MxValue::Bool(_) => ItemType::Boolean, MxValue::Int(_) => ItemType::Integer,
            MxValue::Float(_) => ItemType::Float, MxValue::Vector3(_) => ItemType::Vector3,
            MxValue::Color4(_) => ItemType::Color4, MxValue::Color3(_) => ItemType::Color3,
            MxValue::String(_) => ItemType::String,
        }
    }
}
/// Expression-record stand-in for a MaterialX item.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeItem {
    pub item_type: ItemType,
    pub category: Option<String>,
    pub name: Option<String>,
    pub value: Option<MxValue>,
    pub inputs: Vec<(String, NodeItem)>,
    pub is_input: bool,
    pub is_output: bool,
}
impl NodeItem {
    pub fn empty() -> Self {
        Self { item_type: ItemType::Empty, category: None, name: None, value: None,
               inputs: Vec::new(), is_input: false, is_output: false }
    }
    pub fn is_truthy(&self) -> bool {
        self.value.is_some() || self.category.is_some() || self.is_input || self.is_output
    }
    pub fn val(value: MxValue) -> Self {
        let ty = value.value_type();
        Self { value: Some(value), item_type: ty, ..Self::empty() }
    }
    pub fn create_node(&self, category: &str, ty: ItemType,
                       inputs: Vec<(&str, NodeItem)>) -> Self {
        Self { item_type: ty, category: Some(category.to_string()),
               inputs: inputs.into_iter().filter(|(_, i)| i.is_truthy())
                   .map(|(n, i)| (n.to_string(), i)).collect(),
               ..Self::empty() }
    }
    pub fn set_input(&mut self, name: &str, item: NodeItem) {
        if let Some(slot) = self.inputs.iter_mut().find(|(n, _)| n == name) {
            slot.1 = item;
        } else { self.inputs.push((name.to_string(), item)); }
    }
    pub fn convert(&self, to_type: ItemType) -> Self {
        if self.item_type == ItemType::Empty || self.item_type == to_type
            || to_type == ItemType::Any { return self.clone(); }
        match to_type {
            ItemType::Edf if self.item_type.is_arithmetic() =>
                self.create_node("uniform_edf", ItemType::Edf,
                    vec![("color", self.convert(ItemType::Color3))]),
            ItemType::DisplacementShader if self.item_type.is_arithmetic() =>
                self.create_node("displacement", ItemType::DisplacementShader,
                    vec![("displacement", self.convert(ItemType::Vector3))]),
            ItemType::SurfaceOpacity => self.convert(ItemType::Float),
            ItemType::Bsdf | ItemType::SurfaceShader | ItemType::Material
            | ItemType::Edf | ItemType::DisplacementShader => Self::empty(),
            _ if self.item_type.is_arithmetic() && to_type.is_arithmetic() =>
                self.create_node("convert", to_type, vec![("in", self.clone())]),
            _ => Self::empty(),
        }
    }
    pub fn is_convertible(from_socket_type: i32, to_type: ItemType) -> bool {
        use socket_type as s;
        match to_type {
            ItemType::Any => true,
            ItemType::Empty | ItemType::Multioutput => false,
            ItemType::String | ItemType::Filename => from_socket_type == s::STRING,
            ItemType::Boolean => from_socket_type == s::BOOLEAN,
            ItemType::Integer => from_socket_type == s::INT,
            ItemType::Float | ItemType::Vector2 | ItemType::Vector3 | ItemType::Color3
            | ItemType::Vector4 | ItemType::Color4 | ItemType::DisplacementShader =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA),
            ItemType::Edf =>
                matches!(from_socket_type, s::FLOAT | s::VECTOR | s::RGBA | s::SHADER),
            ItemType::Bsdf | ItemType::SurfaceShader | ItemType::Material
            | ItemType::SurfaceOpacity => from_socket_type == s::SHADER,
        }
    }
}

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct SocketRecord {
    pub identifier: String,
    pub socket_type: i32,
    pub default: Option<MxValue>,
    pub available: bool,
    pub link: Option<LinkRecord>,
}
impl SocketRecord {
    pub fn new(identifier: &str, socket_type: i32) -> Self {
        Self { identifier: identifier.to_string(), socket_type, default: None,
               available: true, link: None }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LinkRecord {
    pub from_node: u64,
    pub from_socket: String,
    pub is_used: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind { Regular, Reroute, Group, GroupInput, GroupOutput }
#[derive(Clone, Debug, PartialEq)]
pub struct NodeRecord {
    pub id: u64,
    pub name: String,
    pub legacy_type: i32,
    pub kind: NodeKind,
    pub inputs: Vec<SocketRecord>,
    pub outputs: Vec<SocketRecord>,
    /// Group tree id for group nodes.
    pub group_tree: Option<u64>,
    pub has_materialx_fn: bool,
}
impl NodeRecord {
    pub fn input_by_identifier(&self, identifier: &str) -> Option<&SocketRecord> {
        self.inputs.iter().find(|s| s.identifier == identifier)
    }
    pub fn output_by_identifier(&self, identifier: &str) -> Option<&SocketRecord> {
        self.outputs.iter().find(|s| s.identifier == identifier)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeRecord {
    pub id: u64,
    pub name: String,
    pub nodes: Vec<NodeRecord>,
    pub has_link_cycle: bool,
}
impl TreeRecord {
    pub fn node(&self, id: u64) -> Option<&NodeRecord> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn group_output_node(&self) -> Option<&NodeRecord> {
        self.nodes.iter().find(|n| n.kind == NodeKind::GroupOutput)
    }
    pub fn group_input_nodes(&self) -> Vec<&NodeRecord> {
        self.nodes.iter().filter(|n| n.kind == NodeKind::GroupInput).collect()
    }
}
/// All trees by id, plus per-node MaterialX compute callbacks. A callback
/// receives a parser facade and returns the item for its output socket.
pub struct Registry {
    pub trees: HashMap<u64, TreeRecord>,
    pub warnings: Vec<String>,
}
impl Registry {
    pub fn new() -> Self { Self { trees: HashMap::new(), warnings: Vec::new() } }
}
impl Default for Registry { fn default() -> Self { Self::new() } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExportParams {
    pub output_node_name: String,
    pub new_active_uvmap_name: String,
    pub original_active_uvmap_name: String,
}

pub const TEXCOORD_NODE_NAME: &str = "node_texcoord";
pub const LOG_NAME: &str = "io.materialx";

/// Parser state for one node/output/target-type combination.
pub struct NodeParser<'a> {
    pub registry: &'a mut Registry,
    pub tree_id: u64,
    pub node_id: Option<u64>,
    pub socket_out: Option<String>,
    pub to_type: ItemType,
    pub group_parser_id: Option<u64>,
    pub export_params: ExportParams,
    /// Cache of already-computed node items by generated name.
    pub computed: &'a mut HashMap<String, NodeItem>,
    pub used_names: &'a mut Vec<String>,
}
impl<'a> NodeParser<'a> {
    pub fn node(&self) -> Option<NodeRecord> {
        let tree = self.registry.trees.get(&self.tree_id)?;
        tree.node(self.node_id?).cloned()
    }
    pub fn empty(&self) -> NodeItem { NodeItem::empty() }
    pub fn val(&self, value: MxValue) -> NodeItem { NodeItem::val(value) }
    pub fn create_node(&self, category: &str, ty: ItemType,
                       inputs: Vec<(&str, NodeItem)>) -> NodeItem {
        self.empty().create_node(category, ty, inputs)
    }
    pub fn create_input(&self, name: &str, item: NodeItem) -> NodeItem {
        if item.category.is_none() { return self.empty(); }
        NodeItem { name: Some(name.to_string()), is_input: true,
                   inputs: vec![("connected".to_string(), item.clone())],
                   item_type: item.item_type, ..NodeItem::empty() }
    }
    pub fn create_output(&self, name: &str, item: NodeItem) -> NodeItem {
        if item.category.is_none() && !item.is_input { return self.empty(); }
        NodeItem { name: Some(name.to_string()), is_output: true,
                   inputs: vec![("connected".to_string(), item.clone())],
                   item_type: item.item_type, ..NodeItem::empty() }
    }
    /// Generated name: only BSDF/EDF/opacity targets suffix the type.
    pub fn node_name(&mut self, override_output_name: Option<&str>) -> String {
        let to_type = if matches!(self.to_type,
            ItemType::Bsdf | ItemType::Edf | ItemType::SurfaceOpacity) {
            self.to_type
        } else { ItemType::Empty };
        let socket_name = override_output_name
            .or(self.socket_out.as_deref()).unwrap_or("");
        let node = self.node().expect("parser node");
        let mut name = node.name.clone();
        if !socket_name.is_empty() && node.outputs.len() > 1 {
            name = format!("{name}_{socket_name}");
        }
        if to_type != ItemType::Empty {
            name = format!("{name}_{}", to_type.type_str());
        }
        if name.starts_with("node") { name = format!("b{name}"); }
        // Uniqueness against output name and previously used names.
        let base = name.clone();
        let mut candidate = name;
        let mut number = 0;
        while candidate == self.export_params.output_node_name
            || self.used_names.contains(&candidate) {
            number += 1;
            candidate = format!("{base}_{number:03}");
        }
        self.used_names.push(candidate.clone());
        candidate
    }
    /// Full compute with conversion and result caching by generated name.
    /// `compute` is the node-specific body.
    pub fn compute_full<F: FnOnce(&mut Self) -> NodeItem>(&mut self, compute: F)
        -> NodeItem {
        if let (Some(node), Some(socket_id)) = (self.node(), self.socket_out.clone()) {
            if let Some(socket) = node.output_by_identifier(&socket_id) {
                if !NodeItem::is_convertible(socket.socket_type, self.to_type) {
                    return self.empty();
                }
            }
        }
        let name = self.node_name(None);
        if let Some(existing) = self.computed.get(&name) {
            return existing.clone().convert(self.to_type);
        }
        let mut res = compute(self);
        if res.category.is_some() {
            res.name = Some(name.clone());
            self.computed.insert(name, res.clone());
        }
        res.convert(self.to_type)
    }
    pub fn get_default(&mut self, socket: &SocketRecord, to_type: ItemType) -> NodeItem {
        if !to_type.is_arithmetic() && to_type != ItemType::Any {
            return self.empty();
        }
        let item = match socket.socket_type {
            socket_type::CUSTOM => self.empty(),
            socket_type::BOOLEAN | socket_type::INT | socket_type::FLOAT
            | socket_type::VECTOR | socket_type::RGBA => match &socket.default {
                Some(v) => NodeItem::val(v.clone()),
                None => self.empty(),
            },
            other => {
                self.registry.warnings
                    .push(format!("Unsupported socket type: {other}"));
                self.empty()
            }
        };
        item.convert(to_type)
    }
    pub fn get_input_default(&mut self, identifier: &str, to_type: ItemType) -> NodeItem {
        match self.node().and_then(|n| n.input_by_identifier(identifier).cloned()) {
            Some(socket) => self.get_default(&socket, to_type),
            None => self.empty(),
        }
    }
    pub fn get_output_default(&mut self, identifier: &str, to_type: ItemType) -> NodeItem {
        match self.node().and_then(|n| n.output_by_identifier(identifier).cloned()) {
            Some(socket) => self.get_default(&socket, to_type),
            None => self.empty(),
        }
    }
    /// Follow an input link: reroutes pass through, group and group-input
    /// nodes dispatch to `group_dispatch`, other nodes to `node_dispatch`
    /// (their MaterialX function); unsupported nodes warn and yield empty.
    pub fn get_input_link<D, G>(&mut self, identifier: &str, to_type: ItemType,
                                use_group_default: bool,
                                node_dispatch: &mut D, group_dispatch: &mut G) -> NodeItem
    where D: FnMut(&mut Registry, u64, u64, &str, ItemType) -> Option<NodeItem>,
          G: FnMut(&mut Registry, u64, u64, &str, ItemType, bool) -> NodeItem {
        let _ = use_group_default;
        let socket = match self.node()
            .and_then(|n| n.input_by_identifier(identifier).cloned()) {
            Some(s) => s, None => return self.empty(),
        };
        let mut link = match socket.link {
            Some(l) if l.is_used => l, _ => return self.empty(),
        };
        loop {
            let from = match self.registry.trees.get(&self.tree_id)
                .and_then(|t| t.node(link.from_node).cloned()) {
                Some(n) => n, None => return self.empty(),
            };
            if from.kind == NodeKind::Reroute {
                match from.inputs.first().and_then(|s| s.link.clone()) {
                    Some(next) if next.is_used => { link = next; continue; }
                    _ => return self.empty(),
                }
            }
            if matches!(from.kind, NodeKind::Group | NodeKind::GroupInput) {
                return group_dispatch(self.registry, self.tree_id, from.id,
                                      &link.from_socket, to_type, use_group_default);
            }
            if !from.has_materialx_fn {
                self.registry.warnings.push(format!(
                    "Unsupported node: {} [{}]", from.name, from.legacy_type));
                return self.empty();
            }
            return node_dispatch(self.registry, self.tree_id, from.id,
                                 &link.from_socket, to_type)
                .unwrap_or_else(NodeItem::empty);
        }
    }
    pub fn get_input_value<D, G>(&mut self, identifier: &str, to_type: ItemType,
                                 node_dispatch: &mut D, group_dispatch: &mut G) -> NodeItem
    where D: FnMut(&mut Registry, u64, u64, &str, ItemType) -> Option<NodeItem>,
          G: FnMut(&mut Registry, u64, u64, &str, ItemType, bool) -> NodeItem {
        let linked = self.get_input_link(identifier, to_type, true,
                                         node_dispatch, group_dispatch);
        if linked.is_truthy() { linked }
        else { self.get_input_default(identifier, to_type) }
    }
    /// Shared texture-coordinate node, created once per type. The active UV
    /// map becomes a plain texcoord node when exported as `st`; otherwise a
    /// geompropvalue node reads the named attribute.
    pub fn texcoord_node(&mut self, ty: ItemType, attribute_name: &str) -> NodeItem {
        debug_assert!(matches!(ty, ItemType::Vector2 | ItemType::Vector3));
        let mut name = TEXCOORD_NODE_NAME.to_string();
        if ty == ItemType::Vector3 { name.push_str("_vector3"); }
        if let Some(existing) = self.computed.get(&name) {
            return existing.clone();
        }
        let is_active = attribute_name.is_empty()
            || attribute_name == self.export_params.original_active_uvmap_name;
        let mut res = if self.export_params.new_active_uvmap_name == "st" && is_active {
            self.create_node("texcoord", ty, vec![])
        } else {
            let geomprop = if is_active {
                self.export_params.new_active_uvmap_name.clone()
            } else { attribute_name.to_string() };
            self.create_node("geompropvalue", ty,
                vec![("geomprop", NodeItem::val(MxValue::String(geomprop)))])
        };
        res.name = Some(name.clone());
        self.computed.insert(name, res.clone());
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Registry, HashMap<String, NodeItem>, Vec<String>) {
        let mut registry = Registry::new();
        let mut node = NodeRecord { id: 1, name: "Value".into(), legacy_type: 102,
            kind: NodeKind::Regular, inputs: vec![], outputs: vec![],
            group_tree: None, has_materialx_fn: true };
        let mut out = SocketRecord::new("Value", socket_type::FLOAT);
        out.default = Some(MxValue::Float(0.5));
        node.outputs.push(out);
        registry.trees.insert(1, TreeRecord { id: 1, name: "Tree".into(),
            nodes: vec![node], has_link_cycle: false });
        (registry, HashMap::new(), Vec::new())
    }
    #[test] fn compute_full_caches_and_converts() {
        let (mut registry, mut computed, mut used) = setup();
        let mut parser = NodeParser { registry: &mut registry, tree_id: 1,
            node_id: Some(1), socket_out: Some("Value".into()),
            to_type: ItemType::Float, group_parser_id: None,
            export_params: ExportParams::default(),
            computed: &mut computed, used_names: &mut used };
        let res = parser.compute_full(|p| p.val(MxValue::Float(2.0)));
        assert_eq!(res.value, Some(MxValue::Float(2.0)));
        // Incompatible target yields empty.
        parser.to_type = ItemType::Bsdf;
        let res2 = parser.compute_full(|p| p.val(MxValue::Float(2.0)));
        assert!(!res2.is_truthy());
    }
    #[test] fn texcoord_st() {
        let (mut registry, mut computed, mut used) = setup();
        let mut parser = NodeParser { registry: &mut registry, tree_id: 1,
            node_id: Some(1), socket_out: None, to_type: ItemType::Vector2,
            group_parser_id: None,
            export_params: ExportParams { new_active_uvmap_name: "st".into(),
                ..ExportParams::default() },
            computed: &mut computed, used_names: &mut used };
        let item = parser.texcoord_node(ItemType::Vector2, "");
        assert_eq!(item.category.as_deref(), Some("texcoord"));
        assert_eq!(item.name.as_deref(), Some("node_texcoord"));
    }
}

//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_tree_interface.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Node-tree interface runtime cache and static socket subtype table.
//! Omissions: DNA item structs (items are id records), RNA subtype
//! registration; the subtype table is abbreviated to representative
//! entries per base type rather than every upstream row.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_tree_interface.hh";
pub const ORIGINAL_LINES: u32 = 378;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeTreeInterfaceItemType { Socket, Panel }

#[derive(Clone, Debug)]
pub struct InterfaceItem {
    pub item_type: NodeTreeInterfaceItemType,
    pub identifier: String,
    pub name: String,
    pub in_out: i32, // 0 input, 1 output (sockets only)
    pub socket_type: String,
    pub parent_panel: Option<String>,
}
impl InterfaceItem {
    pub fn is_socket(&self) -> bool { self.item_type == NodeTreeInterfaceItemType::Socket }
    pub fn is_panel(&self) -> bool { self.item_type == NodeTreeInterfaceItemType::Panel }
}

#[derive(Default)]
pub struct BNodeTreeInterfaceRuntime {
    pub interface_changed: AtomicBool,
    pub items: Vec<InterfaceItem>,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    input_index_by_identifier: HashMap<String, usize>,
    output_index_by_identifier: HashMap<String, usize>,
}
impl BNodeTreeInterfaceRuntime {
    pub fn new() -> Self {
        Self { interface_changed: AtomicBool::new(true), ..Default::default() }
    }
    pub fn mark_changed(&self) { self.interface_changed.store(true, Ordering::SeqCst); }
    pub fn take_changed(&self) -> bool { self.interface_changed.swap(false, Ordering::SeqCst) }
    /// Rebuild socket-only input/output caches from the item list.
    pub fn rebuild_cache(&mut self) {
        self.inputs.clear(); self.outputs.clear();
        self.input_index_by_identifier.clear(); self.output_index_by_identifier.clear();
        for (i, item) in self.items.iter().enumerate() {
            if !item.is_socket() { continue; }
            if item.in_out == 0 {
                self.input_index_by_identifier.insert(item.identifier.clone(), self.inputs.len());
                self.inputs.push(i);
            } else {
                self.output_index_by_identifier.insert(item.identifier.clone(), self.outputs.len());
                self.outputs.push(i);
            }
        }
    }
    pub fn input_index_by_identifier(&self, id: &str) -> Option<usize> {
        self.input_index_by_identifier.get(id).copied()
    }
    pub fn output_index_by_identifier(&self, id: &str) -> Option<usize> {
        self.output_index_by_identifier.get(id).copied()
    }
    pub fn add_interface_socket(&mut self, identifier: &str, name: &str, in_out: i32, socket_type: &str) {
        self.items.push(InterfaceItem { item_type: NodeTreeInterfaceItemType::Socket,
            identifier: identifier.into(), name: name.into(), in_out,
            socket_type: socket_type.into(), parent_panel: None });
        self.mark_changed(); self.rebuild_cache();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BNodeSocketStaticTypeInfo {
    pub socket_identifier: &'static str,
    pub interface_identifier: &'static str,
    pub base_type: &'static str,
    pub subtype: &'static str,
}
/// Representative rows of the upstream static subtype table.
pub const NODE_SOCKET_SUBTYPES: &[BNodeSocketStaticTypeInfo] = &[
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloat", interface_identifier: "NodeTreeInterfaceSocketFloat", base_type: "Float", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatFactor", interface_identifier: "NodeTreeInterfaceSocketFloatFactor", base_type: "Float", subtype: "Factor" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatAngle", interface_identifier: "NodeTreeInterfaceSocketFloatAngle", base_type: "Float", subtype: "Angle" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketInt", interface_identifier: "NodeTreeInterfaceSocketInt", base_type: "Int", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketBool", interface_identifier: "NodeTreeInterfaceSocketBool", base_type: "Bool", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVector", interface_identifier: "NodeTreeInterfaceSocketVector", base_type: "Vector", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorEuler", interface_identifier: "NodeTreeInterfaceSocketVectorEuler", base_type: "Vector", subtype: "Euler" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketColor", interface_identifier: "NodeTreeInterfaceSocketColor", base_type: "Color", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketString", interface_identifier: "NodeTreeInterfaceSocketString", base_type: "String", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketGeometry", interface_identifier: "NodeTreeInterfaceSocketGeometry", base_type: "Geometry", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketObject", interface_identifier: "NodeTreeInterfaceSocketObject", base_type: "Object", subtype: "None" },
    BNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketMaterial", interface_identifier: "NodeTreeInterfaceSocketMaterial", base_type: "Material", subtype: "None" },
];
pub fn socket_static_type_info(socket_identifier: &str) -> Option<&'static BNodeSocketStaticTypeInfo> {
    NODE_SOCKET_SUBTYPES.iter().find(|i| i.socket_identifier == socket_identifier)
}
pub fn interface_identifier_for_socket(socket_identifier: &str) -> Option<&'static str> {
    socket_static_type_info(socket_identifier).map(|i| i.interface_identifier)
}

/// Reference to an interface item kept alive across edits.
#[derive(Clone, Debug)]
pub struct BNodeTreeInterfaceItemReference { pub identifier: String, pub item_type: NodeTreeInterfaceItemType }
impl BNodeTreeInterfaceItemReference {
    pub fn resolve<'a>(&self, rt: &'a BNodeTreeInterfaceRuntime) -> Option<&'a InterfaceItem> {
        rt.items.iter().find(|i| i.identifier == self.identifier && i.item_type == self.item_type)
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn cache_indices() {
    let mut rt = BNodeTreeInterfaceRuntime::new();
    rt.add_interface_socket("a", "A", 0, "NodeSocketFloat");
    rt.add_interface_socket("b", "B", 1, "NodeSocketFloat");
    assert_eq!(rt.input_index_by_identifier("a"), Some(0));
    assert_eq!(rt.output_index_by_identifier("b"), Some(0));
    assert!(interface_identifier_for_socket("NodeSocketFloat").is_some());
} }

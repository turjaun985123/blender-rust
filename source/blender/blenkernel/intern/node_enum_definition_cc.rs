//! Rust port of upstream Blender file `source/blender/blenkernel/intern/node_enum_definition.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//!
//! Menu-socket enum definitions: a DNA-side definition holding an owned
//! item array, the runtime (shared) item list, and the conflict flag on
//! a menu socket value. Item lookup is a linear scan by identifier,
//! matching upstream.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/node_enum_definition.cc";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

/// Runtime flag bits on a menu socket value (BKE_node_enum.hh).
pub const NODE_MENU_ITEMS_CONFLICT: u8 = 1 << 0;

/// One entry of a DNA-side enum definition (`NodeEnumItem`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeEnumItem {
    pub name: String,
    pub description: String,
    pub identifier: i32,
    pub icon: i32,
}

impl NodeEnumItem {
    pub fn new(name: &str, description: &str, identifier: i32) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            identifier,
            icon: 0,
        }
    }
}

/// DNA-side enum definition (`NodeEnumDefinition`): upstream stores a raw
/// array plus a count; here the items are an owned vector, so the count
/// can never disagree with the storage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeEnumDefinition {
    items_array: Vec<NodeEnumItem>,
}

impl NodeEnumDefinition {
    pub fn new(items: Vec<NodeEnumItem>) -> Self {
        Self { items_array: items }
    }

    /// Number of items (`items_num` upstream).
    pub fn items_num(&self) -> usize {
        self.items_array.len()
    }

    /// Read-only view of all items.
    pub fn items(&self) -> &[NodeEnumItem] {
        &self.items_array
    }

    /// Mutable view of all items.
    pub fn items_mut(&mut self) -> &mut [NodeEnumItem] {
        &mut self.items_array
    }

    pub fn push(&mut self, item: NodeEnumItem) {
        self.items_array.push(item);
    }

    pub fn is_empty(&self) -> bool {
        self.items_array.is_empty()
    }
}

/// Menu socket default value (`bNodeSocketValueMenu`), reduced to the
/// fields this file touches: the selected identifier and runtime flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSocketValueMenu {
    pub value: i32,
    pub runtime_flag: u8,
}

impl Default for NodeSocketValueMenu {
    fn default() -> Self {
        // Upstream socket-value init: nothing selected, no flags.
        Self { value: -1, runtime_flag: 0 }
    }
}

impl NodeSocketValueMenu {
    /// True when conflicting menu connections left the items unresolved.
    pub fn has_conflict(&self) -> bool {
        self.runtime_flag & NODE_MENU_ITEMS_CONFLICT != 0
    }

    pub fn set_conflict(&mut self, conflict: bool) {
        if conflict {
            self.runtime_flag |= NODE_MENU_ITEMS_CONFLICT;
        } else {
            self.runtime_flag &= !NODE_MENU_ITEMS_CONFLICT;
        }
    }
}

/// Runtime copy of one enum item (`RuntimeNodeEnumItem`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuntimeNodeEnumItem {
    pub name: String,
    pub description: String,
    /// Immutable unique identifier.
    pub identifier: i32,
    pub icon: i32,
}

impl From<&NodeEnumItem> for RuntimeNodeEnumItem {
    fn from(item: &NodeEnumItem) -> Self {
        Self {
            name: item.name.clone(),
            description: item.description.clone(),
            identifier: item.identifier,
            icon: item.icon,
        }
    }
}

/// Shared immutable runtime item list (`RuntimeNodeEnumItems`).
/// Upstream it is implicitly-shared between node and sockets; callers
/// here share it with `Rc`/`Arc` if they need that.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuntimeNodeEnumItems {
    pub items: Vec<RuntimeNodeEnumItem>,
}

impl RuntimeNodeEnumItems {
    pub fn new(items: Vec<RuntimeNodeEnumItem>) -> Self {
        Self { items }
    }

    pub fn from_definition(definition: &NodeEnumDefinition) -> Self {
        Self {
            items: definition.items().iter().map(RuntimeNodeEnumItem::from).collect(),
        }
    }

    /// First item with the given identifier, if any.
    pub fn find_item_by_identifier(&self, identifier: i32) -> Option<&RuntimeNodeEnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }

    pub fn find_index_by_identifier(&self, identifier: i32) -> Option<usize> {
        self.items.iter().position(|item| item.identifier == identifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definition() -> NodeEnumDefinition {
        NodeEnumDefinition::new(vec![
            NodeEnumItem::new("Alpha", "first", 10),
            NodeEnumItem::new("Beta", "second", 20),
        ])
    }

    #[test]
    fn items_views_agree_with_count() {
        let mut def = definition();
        assert_eq!(def.items_num(), 2);
        assert_eq!(def.items()[1].name, "Beta");
        def.items_mut()[0].icon = 7;
        assert_eq!(def.items()[0].icon, 7);
        def.push(NodeEnumItem::new("Gamma", "", 30));
        assert_eq!(def.items_num(), 3);
        assert!(!def.is_empty());
        assert!(NodeEnumDefinition::default().is_empty());
    }

    #[test]
    fn conflict_flag() {
        let mut menu = NodeSocketValueMenu::default();
        assert_eq!(menu.value, -1);
        assert!(!menu.has_conflict());
        menu.set_conflict(true);
        assert!(menu.has_conflict());
        menu.set_conflict(false);
        assert!(!menu.has_conflict());
    }

    #[test]
    fn find_by_identifier() {
        let runtime = RuntimeNodeEnumItems::from_definition(&definition());
        assert_eq!(runtime.find_item_by_identifier(20).unwrap().name, "Beta");
        assert_eq!(runtime.find_index_by_identifier(10), Some(0));
        assert!(runtime.find_item_by_identifier(99).is_none());
        assert!(RuntimeNodeEnumItems::default().find_item_by_identifier(10).is_none());
    }
}

//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_id.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_id.cc";
pub const ORIGINAL_LINES: usize = 189;
pub const STATUS: &str = "written-partial: evaluated-copy allocation/freeing represented by caller-supplied indices, no libblock allocator";

use std::collections::HashMap;

pub type IdIndex = usize;
pub type ComponentIndex = usize;
pub type IdComponentsMask = u64;

/// How an ID node is linked into the scene. Ordered so `max` keeps the
/// strongest linkage when an ID is reached more than once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(i32)]
pub enum LinkedState {
    #[default]
    Indirectly = 0,
    ViaSet = 1,
    Directly = 2,
}
impl LinkedState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Indirectly => "INDIRECTLY",
            Self::ViaSet => "VIA_SET",
            Self::Directly => "DIRECTLY",
        }
    }
    pub fn merge(self, other: Self) -> Self { self.max(other) }
}
pub fn linked_state_as_string(state: LinkedState) -> &'static str { state.as_str() }

/// Component identity within an ID node: type index plus name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ComponentIdKey {
    pub node_type: i32,
    pub name: String,
}
impl ComponentIdKey {
    pub fn new(node_type: i32, name: impl Into<String>) -> Self {
        Self { node_type, name: name.into() }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CustomDataMasks {
    pub vert: u64,
    pub edge: u64,
    pub face: u64,
    pub loop_: u64,
    pub poly: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ComponentRecord {
    pub node_type: i32,
    pub name: String,
    pub possibly_affects_visible_id: bool,
    pub tagged: bool,
    pub finalized: bool,
}

/// Update source bits (duplicated locally).
pub mod update_source {
    pub const TIME: i32 = 1 << 0;
    pub const USER_EDIT: i32 = 1 << 1;
    pub const RELATIONS: i32 = 1 << 2;
    pub const VISIBILITY: i32 = 1 << 3;
}
/// Node type index of the animation component.
pub const NODE_TYPE_ANIMATION: i32 = 5;

#[derive(Debug, Clone)]
pub struct IdNode {
    pub name: String,
    pub id_type: i32,
    pub id_orig: Option<IdIndex>,
    pub id_orig_session_uid: u32,
    pub id_cow: Option<IdIndex>,
    pub components: HashMap<ComponentIdKey, ComponentIndex>,
    pub eval_flags: u32,
    pub previous_eval_flags: u32,
    pub customdata_masks: CustomDataMasks,
    pub previous_customdata_masks: CustomDataMasks,
    pub linked_state: LinkedState,
    pub is_visible_on_build: bool,
    pub is_enabled_on_eval: bool,
    pub is_collection_fully_expanded: bool,
    pub has_base: bool,
    pub is_user_modified: bool,
    pub is_cow_explicitly_tagged: bool,
    pub id_cow_recalc_backup: i32,
    pub visible_components_mask: IdComponentsMask,
    pub previously_visible_components_mask: IdComponentsMask,
}
impl IdNode {
    pub fn init(name: impl Into<String>, id_type: i32, id_orig: IdIndex, session_uid: u32) -> Self {
        Self {
            name: name.into(),
            id_type,
            id_orig: Some(id_orig),
            id_orig_session_uid: session_uid,
            id_cow: None,
            components: HashMap::new(),
            eval_flags: 0,
            previous_eval_flags: 0,
            customdata_masks: CustomDataMasks::default(),
            previous_customdata_masks: CustomDataMasks::default(),
            linked_state: LinkedState::Indirectly,
            is_visible_on_build: true,
            is_enabled_on_eval: true,
            is_collection_fully_expanded: false,
            has_base: false,
            is_user_modified: false,
            is_cow_explicitly_tagged: false,
            id_cow_recalc_backup: 0,
            visible_components_mask: 0,
            previously_visible_components_mask: 0,
        }
    }

    /// Set up the evaluated copy early so bindings can reference it.
    /// `allocate` stands in for the libblock allocator and is only called
    /// when a copy is needed and no hint was supplied. When no copy is
    /// needed the evaluated ID is the original itself.
    pub fn init_copy_on_write<F>(
        &mut self,
        id_cow_hint: Option<IdIndex>,
        copy_is_needed: bool,
        allocate: F,
    ) where F: FnOnce() -> IdIndex {
        self.id_cow = match (id_cow_hint, copy_is_needed) {
            (Some(hint), true) => Some(hint),
            (Some(_), false) => self.id_orig,
            (None, true) => Some(allocate()),
            (None, false) => self.id_orig,
        };
    }
    pub fn has_own_eval_copy(&self) -> bool {
        self.id_cow.is_some() && self.id_cow != self.id_orig
    }
    /// Tear down: returns the evaluated copy index the caller must free,
    /// if this node owned one distinct from the original.
    pub fn destroy(&mut self) -> Option<IdIndex> {
        if self.id_orig.is_none() { return None; }
        let to_free = if self.has_own_eval_copy() { self.id_cow } else { None };
        self.id_cow = None;
        self.components.clear();
        self.id_orig = None;
        to_free
    }
    pub fn identifier(&self) -> String {
        format!(
            "ID_REF : {} (orig: {:?}, eval: {:?}, is_visible_on_build {})",
            self.name, self.id_orig, self.id_cow, self.is_visible_on_build
        )
    }
    pub fn find_component(&self, node_type: i32, name: &str) -> Option<ComponentIndex> {
        self.components.get(&ComponentIdKey::new(node_type, name)).copied()
    }
    /// Find or create a component. Creation goes through `create`, the
    /// factory for that node type.
    pub fn add_component<F>(
        &mut self,
        storage: &mut Vec<ComponentRecord>,
        node_type: i32,
        name: &str,
        create: F,
    ) -> ComponentIndex
    where F: FnOnce() -> ComponentRecord {
        if let Some(existing) = self.find_component(node_type, name) {
            return existing;
        }
        let mut comp = create();
        comp.node_type = node_type;
        if comp.name.is_empty() { comp.name = name.to_string(); }
        let key = ComponentIdKey::new(node_type, comp.name.clone());
        let index = storage.len();
        storage.push(comp);
        self.components.insert(key, index);
        index
    }
    /// Tag all components. Relations-source updates skip the animation
    /// component so unkeyed changes are not lost.
    pub fn tag_update(&self, storage: &mut [ComponentRecord], source: i32) {
        for &index in self.components.values() {
            let comp = &mut storage[index];
            if comp.node_type == NODE_TYPE_ANIMATION && source == update_source::RELATIONS {
                continue;
            }
            comp.tagged = true;
        }
    }
    pub fn finalize_build(&mut self, storage: &mut [ComponentRecord]) {
        for &index in self.components.values() {
            storage[index].finalized = true;
        }
        self.visible_components_mask = self.get_visible_components_mask(storage);
    }
    pub fn get_visible_components_mask(&self, storage: &[ComponentRecord]) -> IdComponentsMask {
        let mut result: IdComponentsMask = 0;
        for &index in self.components.values() {
            let comp = &storage[index];
            if comp.possibly_affects_visible_id {
                assert!(comp.node_type >= 0 && comp.node_type < 64);
                result |= 1u64 << comp.node_type;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_on_write_paths() {
        let mut n = IdNode::init("Cube", 1, 10, 5);
        n.init_copy_on_write(None, false, || 99);
        assert_eq!(n.id_cow, Some(10));
        assert!(!n.has_own_eval_copy());
        n.init_copy_on_write(None, true, || 42);
        assert_eq!(n.id_cow, Some(42));
        assert_eq!(n.destroy(), Some(42));
        assert_eq!(n.destroy(), None);
    }
    #[test]
    fn relations_update_skips_animation() {
        let mut storage = Vec::new();
        let mut n = IdNode::init("Cube", 1, 10, 5);
        n.add_component(&mut storage, NODE_TYPE_ANIMATION, "", ComponentRecord::default);
        n.add_component(&mut storage, 7, "", ComponentRecord::default);
        n.tag_update(&mut storage, update_source::RELATIONS);
        assert!(!storage[0].tagged);
        assert!(storage[1].tagged);
        n.tag_update(&mut storage, update_source::USER_EDIT);
        assert!(storage[0].tagged);
    }
}

//! Rust port of upstream Blender `source/blender/depsgraph/intern/node/deg_node_id.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/node/deg_node_id.hh";
pub const ORIGINAL_LINES: usize = 140;
pub const STATUS: &str = "written";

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

/// Node representing one data-block and its components.
#[derive(Debug, Clone)]
pub struct IdNode {
    pub name: String,
    /// Two-letter ID type code stored separately so copy-on-eval need can
    /// be checked without dereferencing a possibly stale evaluated ID.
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
    pub fn new(name: impl Into<String>, id_type: i32, id_orig: IdIndex, session_uid: u32) -> Self {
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
    pub fn identifier(&self) -> String {
        format!(
            "ID_REF : {} (orig: {:?}, eval: {:?}, is_visible_on_build {})",
            self.name, self.id_orig, self.id_cow, self.is_visible_on_build
        )
    }
    pub fn find_component(&self, node_type: i32, name: &str) -> Option<ComponentIndex> {
        self.components.get(&ComponentIdKey::new(node_type, name)).copied()
    }
    pub fn visible_components_mask(&self, storage: &[ComponentRecord]) -> IdComponentsMask {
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
    fn linked_state_ordering() {
        assert_eq!(LinkedState::Indirectly.merge(LinkedState::Directly), LinkedState::Directly);
        assert_eq!(linked_state_as_string(LinkedState::ViaSet), "VIA_SET");
    }
    #[test]
    fn defaults_and_mask() {
        let mut node = IdNode::new("Cube", 0x4f42, 3, 77);
        assert!(node.is_visible_on_build && node.is_enabled_on_eval);
        let storage = vec![ComponentRecord {
            node_type: 7, name: String::new(),
            possibly_affects_visible_id: true, tagged: false, finalized: false,
        }];
        node.components.insert(ComponentIdKey::new(7, ""), 0);
        assert_eq!(node.find_component(7, ""), Some(0));
        assert_eq!(node.visible_components_mask(&storage), 1 << 7);
    }
}

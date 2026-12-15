//! Blend-file read/write of animation-filter space runtime state (channel UI states, active channel).
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_anim_filter_read_write.hh";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written-partial: runtime state serialisation over stand-ins; BlendWriter/reader and liblink execution recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("class", "ResourceScope"),
    ("struct", "LibraryForeachIDData"),
    ("struct", "SpaceChannelDNAIdentifier"),
    ("struct", "SpaceChannelDNAState"),
    ("class", "ChannelIdentifier"),
    ("struct", "AnimfilterSpaceRuntime"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "write_space_runtime_data", signature: "void write_space_runtime_data(BlendWriter &writer, ResourceScope &scope, const AnimfilterSpaceRuntime &animfilter_runtime, ListBaseT<SpaceChannelDNAState> &channel_ui_states, SpaceChannelDNAIdentifier &active_channel_identifier)", category: "editor" },
    FunctionSpec { name: "read_space_runtime_data", signature: "void read_space_runtime_data(BlendDataReader &reader, ListBaseT<SpaceChannelDNAState> &channel_ui_states, SpaceChannelDNAIdentifier &active_channel_identifier)", category: "editor" },
    FunctionSpec { name: "read_space_runtime_data_after_liblink", signature: "void read_space_runtime_data_after_liblink(BlendLibReader &reader, AnimfilterSpaceRuntime &animfilter_runtime, ListBaseT<SpaceChannelDNAState> &channel_ui_states, SpaceChannelDNAIdentifier &active_channel_identifier)", category: "editor" },
    FunctionSpec { name: "space_data_foreach_id", signature: "void space_data_foreach_id(ListBaseT<SpaceChannelDNAState> &channel_ui_states, SpaceChannelDNAIdentifier &active_channel_identifier, LibraryForeachIDData *data)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelDnaState { pub identifier: String, pub collapsed: bool, pub selected: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnimfilterSpaceRuntime { pub states: Vec<ChannelDnaState>, pub active: Option<String> }
impl AnimfilterSpaceRuntime {
    /// Serialise to the DNA stand-in rows written to a blend file.
    pub fn write_rows(&self) -> Vec<(String, bool, bool)> {
        self.states.iter().map(|s| (s.identifier.clone(), s.collapsed, s.selected)).collect()
    }
    pub fn read_rows(rows: Vec<(String, bool, bool)>, active: Option<String>) -> Self {
        Self { states: rows.into_iter().map(|(identifier, collapsed, selected)|
            ChannelDnaState { identifier, collapsed, selected }).collect(), active }
    }
    /// After liblink, drop states whose owner library no longer resolves.
    pub fn after_liblink(&mut self, resolvable: &[&str]) -> usize {
        let before = self.states.len();
        self.states.retain(|s| resolvable.iter().any(|r| s.identifier.starts_with(r)));
        if let Some(active) = &self.active {
            if !self.states.iter().any(|s| &s.identifier == active) { self.active = None; }
        }
        before - self.states.len()
    }
    /// IDs referenced by the stored states (for foreach-id).
    pub fn referenced_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.states.iter()
            .filter_map(|s| s.identifier.split(':').next()).collect();
        ids.sort_unstable(); ids.dedup(); ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("write_space_runtime_data").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}

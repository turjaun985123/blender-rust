//! Iteration over animation summary channels with visit rules (expanded/selected filtering).
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_anim_filter_iter.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelVisitRule {
    VISIBLE = 1 << 0,
    SELECTED = 1 << 1,
    DATACHANNEL = 1 << 2,
    DATA_EDITABLE = 1 << 3,
    IGNORE_CHILDREN_OF_VISITED = 1 << 4,
}
impl ChannelVisitRule {
    pub const ALL: &[ChannelVisitRule] = &[
        ChannelVisitRule::VISIBLE,
        ChannelVisitRule::SELECTED,
        ChannelVisitRule::DATACHANNEL,
        ChannelVisitRule::DATA_EDITABLE,
        ChannelVisitRule::IGNORE_CHILDREN_OF_VISITED,
    ];
    pub fn name(self) -> &'static str { match self {
        ChannelVisitRule::VISIBLE => "VISIBLE",
        ChannelVisitRule::SELECTED => "SELECTED",
        ChannelVisitRule::DATACHANNEL => "DATACHANNEL",
        ChannelVisitRule::DATA_EDITABLE => "DATA_EDITABLE",
        ChannelVisitRule::IGNORE_CHILDREN_OF_VISITED => "IGNORE_CHILDREN_OF_VISITED",
    } }
    pub fn from_name(name: &str) -> Option<ChannelVisitRule> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("class", "AnimationChannel"),
    ("class", "SummaryChannel"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "foreach_channel", signature: "void foreach_channel(SummaryChannel &root, ForEachChannelCallback callback)", category: "editor" },
    FunctionSpec { name: "foreach_channel", signature: "void foreach_channel(AnimationChannel &root, ChannelVisitRule visit_rule, ForEachChannelCallback callback)", category: "editor" },
    FunctionSpec { name: "foreach_expanded", signature: "int foreach_expanded(AnimationChannel &root, bool visit_root, ForEachChannelIndexCallback callback)", category: "editor" },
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

#[derive(Clone, Debug)]
pub struct IterChannel { pub name: String, pub selected: bool, pub visible: bool,
    pub is_data: bool, pub editable: bool, pub expanded: bool, pub children: Vec<IterChannel> }
impl IterChannel {
    fn passes(&self, rules: &[ChannelVisitRule]) -> bool {
        rules.iter().all(|r| match r {
            ChannelVisitRule::VISIBLE => self.visible,
            ChannelVisitRule::SELECTED => self.selected,
            ChannelVisitRule::DATACHANNEL => self.is_data,
            ChannelVisitRule::DATA_EDITABLE => self.editable,
            ChannelVisitRule::IGNORE_CHILDREN_OF_VISITED => true,
        })
    }
}
/// Depth-first visit of channels passing `rules`; returns (name, row index).
pub fn foreach_channel(root: &IterChannel, rules: &[ChannelVisitRule]) -> Vec<(String, i32)> {
    let mut out = Vec::new();
    fn walk(ch: &IterChannel, rules: &[ChannelVisitRule], out: &mut Vec<(String, i32)>) {
        let visited = ch.passes(rules);
        if visited { out.push((ch.name.clone(), out.len() as i32)); }
        if visited && rules.contains(&ChannelVisitRule::IGNORE_CHILDREN_OF_VISITED) { return; }
        for c in &ch.children { walk(c, rules, out); }
    }
    walk(root, rules, &mut out);
    out
}
/// Visit only channels reachable through expanded parents.
pub fn foreach_expanded(root: &IterChannel) -> Vec<String> {
    let mut out = vec![root.name.clone()];
    if root.expanded {
        for c in &root.children { out.extend(foreach_expanded(c)); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("foreach_channel").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(ChannelVisitRule::ALL.len(), 5);
        for v in ChannelVisitRule::ALL { assert_eq!(ChannelVisitRule::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}

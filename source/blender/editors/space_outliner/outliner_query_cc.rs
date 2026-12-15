//! Rust equivalent of the outliner's two read-only queries.
//!
//! Upstream answers: (1) is the interaction-mode column shown, which needs
//! both a tree display that supports it and the user-facing flag, and
//! (2) does any element in the whole tree (collapsed subtrees included)
//! carry a warning string. Both are pure queries over local stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_query.cc";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// `SO_MODE_COLUMN` from DNA space enums (`eSpaceOutliner_Flag`).
pub const SO_MODE_COLUMN: i16 = 1 << 6;
/// `SO_SYNC_SELECT` from the same flag set, kept for context.
pub const SO_SYNC_SELECT: i16 = 1 << 5;

/// Stand-in for the abstract tree display of one display mode.
/// Only the capability this module queries is modelled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeDisplay {
    pub supports_mode_column: bool,
}

impl TreeDisplay {
    pub fn new(supports_mode_column: bool) -> Self {
        Self { supports_mode_column }
    }
}

/// Stand-in for one tree element: an optional warning plus children.
/// Upstream warnings come from the element's abstract pendant; an empty
/// or absent warning means "no warning".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeElement {
    pub warning: Option<String>,
    pub subtree: Vec<TreeElement>,
}

impl TreeElement {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_warning(warning: impl Into<String>) -> Self {
        Self { warning: Some(warning.into()), subtree: Vec::new() }
    }

    pub fn with_children(children: Vec<TreeElement>) -> Self {
        Self { warning: None, subtree: children }
    }

    /// True when this element itself (not its children) warns.
    pub fn has_own_warning(&self) -> bool {
        self.warning.as_deref().is_some_and(|w| !w.is_empty())
    }
}

/// Stand-in for `SpaceOutliner`: the flag word, the active tree display
/// and the runtime tree.
#[derive(Clone, Debug, Default)]
pub struct SpaceOutliner {
    pub flag: i16,
    pub tree_display: TreeDisplay,
    pub tree: Vec<TreeElement>,
}

impl SpaceOutliner {
    pub fn new(flag: i16, tree_display: TreeDisplay, tree: Vec<TreeElement>) -> Self {
        Self { flag, tree_display, tree }
    }
}

/// The mode column shows only when the display mode supports it *and*
/// the user enabled it in the space flags.
pub fn outliner_shows_mode_column(space_outliner: &SpaceOutliner) -> bool {
    space_outliner.tree_display.supports_mode_column
        && (space_outliner.flag & SO_MODE_COLUMN) != 0
}

/// Depth-first search for any warning, descending into every subtree
/// regardless of open/closed state (collapsed children still count,
/// so the warning column can be reserved before expanding).
pub fn outliner_has_element_warnings(space_outliner: &SpaceOutliner) -> bool {
    fn any_warning(elements: &[TreeElement]) -> bool {
        elements.iter().any(|te| te.has_own_warning() || any_warning(&te.subtree))
    }
    any_warning(&space_outliner.tree)
}

/// Count of warning-carrying elements; useful for callers that want more
/// than the boolean (not upstream, kept tiny and derived from the query).
pub fn outliner_count_element_warnings(space_outliner: &SpaceOutliner) -> usize {
    fn count(elements: &[TreeElement]) -> usize {
        elements
            .iter()
            .map(|te| usize::from(te.has_own_warning()) + count(&te.subtree))
            .sum()
    }
    count(&space_outliner.tree)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(flag: i16, supports: bool, tree: Vec<TreeElement>) -> SpaceOutliner {
        SpaceOutliner::new(flag, TreeDisplay::new(supports), tree)
    }

    #[test]
    fn mode_column_needs_support_and_flag() {
        assert!(outliner_shows_mode_column(&space(SO_MODE_COLUMN, true, vec![])));
        assert!(!outliner_shows_mode_column(&space(0, true, vec![])));
        assert!(!outliner_shows_mode_column(&space(SO_MODE_COLUMN, false, vec![])));
        assert!(!outliner_shows_mode_column(&space(0, false, vec![])));
        // Unrelated flags do not enable the column.
        assert!(!outliner_shows_mode_column(&space(SO_SYNC_SELECT, true, vec![])));
    }

    #[test]
    fn warnings_found_at_any_depth() {
        let tree = vec![
            TreeElement::new(),
            TreeElement::with_children(vec![TreeElement::with_children(vec![
                TreeElement::with_warning("missing library"),
            ])]),
        ];
        let so = space(0, false, tree);
        assert!(outliner_has_element_warnings(&so));
        assert_eq!(outliner_count_element_warnings(&so), 1);
    }

    #[test]
    fn empty_warning_is_no_warning() {
        let so = space(0, false, vec![TreeElement::with_warning("")]);
        assert!(!outliner_has_element_warnings(&so));
        assert_eq!(outliner_count_element_warnings(&so), 0);
    }

    #[test]
    fn empty_tree_has_no_warnings() {
        assert!(!outliner_has_element_warnings(&space(0, true, vec![])));
    }
}

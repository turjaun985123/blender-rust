//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/outliner_utils.cc`.
//!
//! Outliner utilities: traversal, visibility, hit-testing over name/icon columns, scrolling.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_utils.cc";
pub const ORIGINAL_LINES: u32 = 569;
pub const STATUS: &str = "written-partial: view2d/RNA-under-cursor modelled with plain coordinates and name paths";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;

/// Stand-in for a legacy outliner tree element: display name, tree-store
/// type, optional icon name, open/selected state and owned children.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub name: String,
    pub element_type: i16,
    pub icon: Option<&'static str>,
    pub closed: bool,
    pub selected: bool,
    pub index: i64,
    pub children: Vec<TreeNode>,
}
impl TreeNode {
    pub fn new(name: impl Into<String>, element_type: i16) -> Self {
        Self { name: name.into(), element_type, icon: None, closed: false, selected: false, index: 0, children: Vec::new() }
    }
    pub fn with_icon(mut self, icon: &'static str) -> Self { self.icon = Some(icon); self }
    pub fn with_index(mut self, index: i64) -> Self { self.index = index; self }
    pub fn add(&mut self, child: TreeNode) { self.children.push(child); }
    /// Total nodes in this subtree, including self.
    pub fn count_recursive(&self) -> usize {
        1 + self.children.iter().map(|c| c.count_recursive()).sum::<usize>()
    }
    pub fn find_child(&self, name: &str) -> Option<&TreeNode> {
        self.children.iter().find(|c| c.name == name)
    }
    /// Slash-joined path of names from this node down to `target`, if present.
    pub fn path_to(&self, target: &str) -> Option<String> {
        if self.name == target { return Some(self.name.clone()); }
        for c in &self.children {
            if let Some(p) = c.path_to(target) { return Some(format!("{}/{}", self.name, p)); }
        }
        None
    }
}
/// Tree-store flag: element is collapsed.
pub const TSE_CLOSED: i16 = 1 << 0;
/// Tree-store flag: element is selected.
pub const TSE_SELECTED: i16 = 1 << 1;
/// Whether a tree-store type carries a real ID pointer (DNA rule).
pub fn tse_is_real_id(element_type: i16) -> bool {
    !matches!(element_type, 1 | 33 | 16 | 26 | 27 | 28 | 30 | 31 | 32 | 36 | 37 | 47)
}

/// Restriction-column flags (DNA `eSpaceOutliner_ShowRestrictFlag`).
pub const SO_RESTRICT_ENABLE: i8 = 1 << 0;
pub const SO_RESTRICT_SELECT: i8 = 1 << 1;
pub const SO_RESTRICT_HIDE: i8 = 1 << 2;
pub const SO_RESTRICT_VIEWPORT: i8 = 1 << 3;
pub const SO_RESTRICT_RENDER: i8 = 1 << 4;
pub const SO_RESTRICT_HOLDOUT: i8 = 1 << 5;
pub const SO_RESTRICT_INDIRECT_ONLY: i8 = 1 << 6;
/// Number of restriction columns shown for the flag set.
pub fn right_columns_count(show_restrict_flags: i8) -> usize {
    (show_restrict_flags as u8).count_ones() as usize
}
/// Pre-order traversal visiting every node with its depth; returning
/// false from the visitor prunes that subtree.
pub fn outliner_tree_traverse<F: FnMut(&TreeNode, usize) -> bool>(nodes: &[TreeNode], visit: &mut F) {
    fn walk<F: FnMut(&TreeNode, usize) -> bool>(nodes: &[TreeNode], depth: usize, visit: &mut F) {
        for n in nodes {
            if visit(n, depth) { walk(&n.children, depth + 1, visit); }
        }
    }
    walk(nodes, 0, visit);
}
/// A node is visible when no ancestor is closed.
pub fn outliner_is_element_visible(ancestor_closed: &[bool]) -> bool {
    !ancestor_closed.iter().any(|c| *c)
}
/// Row `row` (in row units) inside the view span `[top, bottom)`.
pub fn outliner_is_element_in_view(row: f32, top: f32, bottom: f32) -> bool {
    row >= top && row < bottom
}
/// Hit zones within one row, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowZone { Toggle, Icon, Name, RestrictColumn(usize), Outside }
/// Classify an x coordinate (pixels from row start) given column widths.
pub fn row_zone(x: f32, toggle_w: f32, icon_w: f32, name_w: f32, restrict_w: f32, restrict_count: usize) -> RowZone {
    if x < 0.0 { return RowZone::Outside; }
    if x < toggle_w { return RowZone::Toggle; }
    if x < toggle_w + icon_w { return RowZone::Icon; }
    if x < toggle_w + icon_w + name_w { return RowZone::Name; }
    let rest = x - toggle_w - icon_w - name_w;
    if restrict_w > 0.0 && rest < restrict_w * restrict_count as f32 {
        return RowZone::RestrictColumn((rest / restrict_w) as usize);
    }
    RowZone::Outside
}
pub fn is_co_over_icon(x: f32, toggle_w: f32, icon_w: f32) -> bool {
    x >= toggle_w && x < toggle_w + icon_w
}
pub fn is_co_over_name(x: f32, toggle_w: f32, icon_w: f32, name_w: f32) -> bool {
    x >= toggle_w + icon_w && x < toggle_w + icon_w + name_w
}
pub fn is_co_within_close_toggle(x: f32, toggle_w: f32) -> bool { x >= 0.0 && x < toggle_w }
/// Scroll by whole rows, clamped to the content extent.
pub fn outliner_scroll_view(offset: i32, delta_rows: i32, total_rows: i32, page_rows: i32) -> i32 {
    let max_offset = (total_rows - page_rows).max(0);
    (offset + delta_rows).clamp(0, max_offset)
}
/// Tie-break for equal sort keys: shorter names first, then spelling.
pub fn outliner_treesort_tiebreak(a: &str, b: &str) -> std::cmp::Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}
/// RNA path under the cursor: slash path to the named node, if present.
pub fn rna_path_under_cursor<'a>(nodes: &'a [TreeNode], target: &str) -> Option<String> {
    nodes.iter().find_map(|n| n.path_to(target))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zones() {
        assert_eq!(row_zone(5.0, 16.0, 16.0, 100.0, 16.0, 3), RowZone::Toggle);
        assert_eq!(row_zone(20.0, 16.0, 16.0, 100.0, 16.0, 3), RowZone::Icon);
        assert_eq!(row_zone(50.0, 16.0, 16.0, 100.0, 16.0, 3), RowZone::Name);
        assert_eq!(row_zone(140.0, 16.0, 16.0, 100.0, 16.0, 3), RowZone::RestrictColumn(0));
        assert_eq!(row_zone(500.0, 16.0, 16.0, 100.0, 16.0, 3), RowZone::Outside);
    }
    #[test]
    fn traverse_and_scroll() {
        let mut root = TreeNode::new("A", TSE_SOME_ID);
        root.add(TreeNode::new("B", TSE_SOME_ID));
        let mut seen = Vec::new();
        outliner_tree_traverse(&[root], &mut |n, _d| { seen.push(n.name.clone()); true });
        assert_eq!(seen, vec!["A".to_string(), "B".to_string()]);
        assert_eq!(outliner_scroll_view(0, 100, 50, 10), 40);
        assert_eq!(right_columns_count(SO_RESTRICT_HIDE | SO_RESTRICT_RENDER), 2);
        assert!(outliner_is_element_visible(&[false, false]));
        assert!(!outliner_is_element_visible(&[true]));
    }
}

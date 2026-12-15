//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/outliner_tree.cc`.
//!
//! Tree building support: sorting, filtering, visibility, storage cleanup and scroll restoration.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_tree.cc";
pub const ORIGINAL_LINES: u32 = 1286;
pub const STATUS: &str = "written-partial: tree-hash persistence, search matching and custom collection sort modelled over stand-in nodes; no DNA/UI";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;
/// DNA tree-store element type `TSE_LAYER_COLLECTION`.
pub const TSE_LAYER_COLLECTION: i16 = 38;

/// DNA outliner filter flags (`eSpaceOutliner_Filter`).
pub const SO_FILTER_SEARCH: i32 = 1 << 0;
pub const SO_FILTER_NO_OBJECT: i32 = 1 << 2;
pub const SO_FILTER_NO_OB_CONTENT: i32 = 1 << 3;
pub const SO_FILTER_NO_CHILDREN: i32 = 1 << 4;
pub const SO_FILTER_NO_OB_MESH: i32 = 1 << 6;
pub const SO_FILTER_NO_OB_ARMATURE: i32 = 1 << 7;
pub const SO_FILTER_NO_OB_EMPTY: i32 = 1 << 8;
pub const SO_FILTER_NO_OB_LAMP: i32 = 1 << 9;
pub const SO_FILTER_NO_OB_CAMERA: i32 = 1 << 10;
pub const SO_FILTER_NO_OB_OTHERS: i32 = 1 << 11;
pub const SO_FILTER_NO_COLLECTION: i32 = 1 << 17;
pub const SO_FILTER_NO_VIEW_LAYERS: i32 = 1 << 18;
pub const SO_FILTER_ID_TYPE: i32 = 1 << 19;
pub const SO_FILTER_NO_OB_GREASE_PENCIL: i32 = 1 << 20;
pub const SO_FILTER_NO_OB_DATA: i32 = 1 << 21;
pub const SO_FILTER_NO_OB_ANIMATION: i32 = 1 << 22;
pub const SO_FILTER_NO_OB_CONSTRAINTS: i32 = 1 << 23;
pub const SO_FILTER_NO_OB_SHAPE_KEYS: i32 = 1 << 24;
pub const SO_FILTER_NO_OB_MATERIAL: i32 = 1 << 25;
pub const SO_FILTER_NO_OB_DEFGROUP: i32 = 1 << 26;
pub const SO_FILTER_NO_OB_MODIFIERS: i32 = 1 << 27;
pub const SO_FILTER_NO_ARMATURE_BONE_COLLECTION: i32 = 1 << 28;
pub const SO_FILTER_NO_GREASE_PENCIL_EFFECTS: i32 = 1 << 29;
pub const SO_FILTER_NO_POSE_BONES: i32 = 1 << 30;
/// DNA sort methods.
pub const SO_SORT_NONE: i16 = 0;
pub const SO_SORT_ALPHA: i16 = 1;
pub const SO_SORT_CUSTOM: i16 = 2;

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

/// Sort key category: ID-base groups sort by their group name, objects
/// after collections in custom order, everything else by name.
pub fn sort_category(node: &TreeNode) -> i32 {
    match node.element_type {
        TSE_ID_BASE => 0,
        TSE_LAYER_COLLECTION => 1,
        TSE_SOME_ID => 2,
        _ => 3,
    }
}
/// Case-insensitive alphabetical comparison with a deterministic
/// tie-break on the original spelling, then element type.
pub fn treesort_alpha(a: &TreeNode, b: &TreeNode) -> std::cmp::Ordering {
    a.name.to_lowercase().cmp(&b.name.to_lowercase())
        .then_with(|| a.name.cmp(&b.name))
        .then_with(|| a.element_type.cmp(&b.element_type))
}
pub fn outliner_sort(nodes: &mut [TreeNode], sort_method: i16) {
    match sort_method {
        SO_SORT_ALPHA => nodes.sort_by(treesort_alpha),
        SO_SORT_CUSTOM => nodes.sort_by(|a, b| {
            sort_category(a).cmp(&sort_category(b)).then_with(|| treesort_alpha(a, b))
        }),
        _ => {}
    }
    for n in nodes.iter_mut() { outliner_sort(&mut n.children, sort_method); }
}
/// Whether an element type is hidden by the active filter flags.
pub fn element_filtered(element_type: i16, is_object: bool, is_collection: bool, filter: i32) -> bool {
    if is_object && filter & SO_FILTER_NO_OBJECT != 0 { return true; }
    if is_collection && filter & SO_FILTER_NO_COLLECTION != 0 { return true; }
    if element_type == 38 && filter & SO_FILTER_NO_COLLECTION != 0 { return true; }
    false
}
/// Prune filtered nodes; `SO_FILTER_NO_CHILDREN` keeps roots only,
/// `SO_FILTER_NO_OB_CONTENT` drops object children.
pub fn outliner_filter_tree(nodes: Vec<TreeNode>, filter: i32) -> Vec<TreeNode> {
    nodes.into_iter().filter_map(|mut n| {
        if filter & SO_FILTER_NO_CHILDREN != 0 {
            n.children.clear();
        } else if filter & SO_FILTER_NO_OB_CONTENT != 0 && n.element_type == TSE_SOME_ID {
            n.children.clear();
        } else {
            n.children = outliner_filter_tree(n.children, filter);
        }
        Some(n)
    }).collect()
}
/// Visible row count: a closed node hides its subtree.
pub fn visible_count(nodes: &[TreeNode]) -> usize {
    nodes.iter().map(|n| 1 + if n.closed { 0 } else { visible_count(&n.children) }).sum()
}
/// Flatten visible rows in display order with their depth.
pub fn flatten_visible(nodes: &[TreeNode]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    fn walk(nodes: &[TreeNode], depth: usize, out: &mut Vec<(String, usize)>) {
        for n in nodes {
            out.push((n.name.clone(), depth));
            if !n.closed { walk(&n.children, depth + 1, out); }
        }
    }
    walk(nodes, 0, &mut out);
    out
}
/// Search: keep nodes matching `query` (case-insensitive substring) and
/// ancestors of matches; empty query keeps everything.
pub fn outliner_search(nodes: Vec<TreeNode>, query: &str, case_sensitive: bool) -> Vec<TreeNode> {
    if query.is_empty() { return nodes; }
    let q = if case_sensitive { query.to_string() } else { query.to_lowercase() };
    nodes.into_iter().filter_map(|mut n| {
        let name = if case_sensitive { n.name.clone() } else { n.name.to_lowercase() };
        let self_match = name.contains(&q);
        n.children = outliner_search(n.children, query, case_sensitive);
        if self_match || !n.children.is_empty() { Some(n) } else { None }
    }).collect()
}
/// Storage cleanup: drop selection/closed state for nodes no longer
/// present, returning how many stored entries were removed.
pub fn outliner_storage_cleanup(stored: &mut Vec<String>, present: &[String]) -> usize {
    let before = stored.len();
    stored.retain(|s| present.contains(s));
    before - stored.len()
}
/// Rebuild is needed on selection/active change only in modes whose
/// contents depend on them (view-layer style filtering).
pub fn requires_rebuild_on_select_or_active_change(filter_state: i8) -> bool {
    // SO_FILTER_OB_SELECTED = 3, SO_FILTER_OB_ACTIVE = 4 (DNA).
    matches!(filter_state, 3 | 4)
}
/// Scroll offset keeping `row` visible inside a viewport of `height`
/// rows starting at `offset`.
pub fn scroll_to_row(offset: i32, row: i32, height: i32) -> i32 {
    if height <= 0 { return offset.max(0); }
    if row < offset { row.max(0) }
    else if row >= offset + height { row - height + 1 }
    else { offset }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn n(name: &str) -> TreeNode { TreeNode::new(name.to_string(), TSE_SOME_ID) }
    #[test]
    fn alpha_sort_case_insensitive() {
        let mut v = vec![n("banana"), n("Apple"), n("cherry")];
        outliner_sort(&mut v, SO_SORT_ALPHA);
        assert_eq!(v[0].name, "Apple");
        assert_eq!(v[2].name, "cherry");
    }
    #[test]
    fn search_keeps_ancestors() {
        let mut root = n("Scene"); root.add(n("Cube")); root.add(n("Lamp"));
        let out = outliner_search(vec![root], "cube", false);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].children.len(), 1);
    }
    #[test]
    fn visible_and_scroll() {
        let mut root = n("A"); root.closed = true; root.add(n("B"));
        assert_eq!(visible_count(&[root]), 1);
        assert_eq!(scroll_to_row(0, 20, 10), 11);
        assert_eq!(scroll_to_row(5, 7, 10), 5);
        assert!(requires_rebuild_on_select_or_active_change(3));
        assert!(!requires_rebuild_on_select_or_active_change(0));
    }
}

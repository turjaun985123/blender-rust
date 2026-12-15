// Rust equivalent of upstream `source/blender/editors/transform/transform_convert_node.cc`.
// Write-only; local stand-ins replace DNA node/context types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_node.cc";
pub const ORIGINAL_LINES: u32 = 428;
pub const STATUS: &str =
    "written-partial: edge pan, insert-on-link/frame and detach/attach are stand-in effects";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_PROP_EDIT: u32 = 1 << 4;
    pub const T_PROP_CONNECTED: u32 = 1 << 5;
    pub const T_PROP_EDIT_ALL: u32 = T_PROP_EDIT | T_PROP_CONNECTED;
    pub const T_2D_EDIT: u32 = 1 << 8; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const TD_SKIP: u32 = 1 << 7;
pub const NODE_FRAME_SHRINK: u32 = 1 << 0;
pub const SCE_SNAP_TO_INCREMENT: u32 = 1 << 0;
pub const SCE_SNAP_TO_GRID: u32 = 1 << 1;
pub type Vec2 = [f32; 2];
#[derive(Clone, Debug)]
pub struct Node { pub location: Vec2, pub parent: Option<usize>, pub selected: bool,
    pub is_frame: bool, pub frame_flag: u32, pub width: f32, pub height: f32 }
impl Node { pub fn new(location: Vec2, selected: bool) -> Self { Self { location,
    parent: None, selected, is_frame:false, frame_flag:0, width:140.0, height:100.0 } }
    pub fn frame_shrink(&self) -> bool {
        self.is_frame && self.frame_flag & NODE_FRAME_SHRINK != 0 } }
#[derive(Clone, Debug, Default)]
pub struct NodeTree { pub nodes: Vec<Node> }
impl NodeTree {
    pub fn children_of(&self, parent: usize) -> Vec<usize> {
        self.nodes.iter().enumerate()
            .filter(|(_,n)| n.parent == Some(parent)).map(|(i,_)| i).collect() }
    pub fn ancestors(&self, mut node: usize) -> Vec<usize> {
        let mut out = Vec::new();
        while let Some(p) = self.nodes.get(node).and_then(|n| n.parent) {
            out.push(p); node = p; if out.len() > self.nodes.len() { break; } }
        out }
    /// Absolute location including frame parents.
    pub fn absolute_location(&self, node: usize) -> Vec2 {
        let mut loc = self.nodes[node].location;
        for p in self.ancestors(node) {
            loc[0] += self.nodes[p].location[0];
            loc[1] += self.nodes[p].location[1]; }
        loc }
}
pub fn is_node_parent_select(tree: &NodeTree, node: usize) -> bool {
    tree.ancestors(node).iter().any(|&p| tree.nodes[p].selected) }
pub fn has_selected_parent(tree: &NodeTree, node: usize) -> bool {
    is_node_parent_select(tree, node) }
/// A node is tied to another transformed node when it is a shrinking
/// frame with children (size follows children), or a child of a
/// transformed non-shrinking frame (moves with the frame).
pub fn transform_tied_to_other_node(tree: &NodeTree, node: usize,
                                    transformed: &[usize]) -> bool {
    let n = &tree.nodes[node];
    if n.is_frame && !tree.children_of(node).is_empty() && n.frame_shrink() {
        return true; }
    for p in tree.ancestors(node) {
        let parent = &tree.nodes[p];
        if parent.is_frame && transformed.contains(&p) && !parent.frame_shrink() {
            return true; } }
    false
}
/// Nodes actually transformed: selected or inside a selected frame,
/// minus those tied to another transformed node.
pub fn get_transformed_nodes(tree: &NodeTree) -> Vec<usize> {
    let candidates: Vec<usize> = (0..tree.nodes.len())
        .filter(|&i| tree.nodes[i].selected || is_node_parent_select(tree, i))
        .collect();
    candidates.iter().copied()
        .filter(|&i| !transform_tied_to_other_node(tree, i, &candidates)).collect()
}
#[derive(Clone, Debug, Default)]
pub struct TransCustomDataNode { pub is_new_node: bool,
    pub old_parent_by_detached_node: Vec<(usize, Option<usize>)>,
    pub edge_pan_offset: Vec2 }
#[derive(Clone, Debug)]
pub struct TransData2D { pub node_index: usize, pub loc: [f32;3], pub iloc: [f32;3],
    pub center: [f32;3], pub flag: u32 }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D>,
    pub custom: TransCustomDataNode }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub state: TransState, pub dpi_fac: f32,
    pub snap_active: bool, pub snap_mode: u32, pub snap_spatial: Vec2,
    pub snap_precision: f32, pub precision_modifier: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    state:TransState::Running, dpi_fac:1.0, snap_active:false, snap_mode:0,
    snap_spatial:[0.0;2], snap_precision:1.0, precision_modifier:false } } }
pub fn create_transform_data_for_node(tree: &NodeTree, node: usize, dpi_fac: f32)
    -> TransData2D {
    let abs = tree.absolute_location(node);
    let loc = [abs[0]*dpi_fac, abs[1]*dpi_fac, 0.0];
    TransData2D { node_index: node, loc, iloc: loc, center: loc,
        flag: if tree.nodes[node].selected { TD_SELECTED } else { 0 } }
}
pub fn create_trans_node_data(t: &TransInfo, tree: &NodeTree) -> TransDataContainer {
    let data = get_transformed_nodes(tree).iter()
        .map(|&i| create_transform_data_for_node(tree, i, t.dpi_fac)).collect();
    TransDataContainer { data, custom: TransCustomDataNode::default() }
}
/// Grid snap: align initial position to grid, then offset in grid
/// increments, so several unsnapped nodes stay in sync.
pub fn node_snap_grid_apply(t: &TransInfo, tc: &mut TransDataContainer) {
    if !t.snap_active
        || t.snap_mode & (SCE_SNAP_TO_INCREMENT | SCE_SNAP_TO_GRID) == 0 { return; }
    let mut grid = t.snap_spatial;
    if t.precision_modifier { grid = [grid[0]*t.snap_precision,
                                      grid[1]*t.snap_precision]; }
    if grid[0] == 0.0 || grid[1] == 0.0 { return; }
    for td in &mut tc.data {
        for axis in 0..2 {
            let initial = td.iloc[axis];
            let offset = td.loc[axis] - initial;
            let snapped_initial = (initial/grid[axis]).round() * grid[axis];
            let snapped_offset = (offset/grid[axis]).round() * grid[axis];
            td.loc[axis] = snapped_initial + snapped_offset;
        }
    }
}
pub fn move_child_nodes(tree: &mut NodeTree, node: usize, delta: Vec2) {
    for child in tree.children_of(node) {
        tree.nodes[child].location[0] += delta[0];
        tree.nodes[child].location[1] += delta[1];
        if tree.nodes[child].is_frame { move_child_nodes(tree, child, delta); }
    }
}
/// Flush locations back. Children of transformed frames move with them
/// unless they have their own entry; parent offsets are subtracted so
/// stored locations stay frame-relative.
pub fn flush_trans_nodes(t: &TransInfo, tc: &mut TransDataContainer, tree: &mut NodeTree) {
    node_snap_grid_apply(t, tc);
    let dpi = if t.dpi_fac != 0.0 { t.dpi_fac } else { 1.0 };
    let entries: Vec<(usize, Vec2, Vec2)> = tc.data.iter()
        .map(|td| (td.node_index, [td.loc[0]/dpi, td.loc[1]/dpi],
                   [td.iloc[0]/dpi, td.iloc[1]/dpi])).collect();
    let transformed: Vec<usize> = entries.iter().map(|e| e.0).collect();
    for (node, target_abs, initial_abs) in &entries {
        let delta = [target_abs[0]-initial_abs[0], target_abs[1]-initial_abs[1]];
        // Frame-relative storage: subtract ancestors' current locations.
        let mut parent_offset = [0.0,0.0];
        for p in tree.ancestors(*node) {
            parent_offset[0] += tree.nodes[p].location[0];
            parent_offset[1] += tree.nodes[p].location[1]; }
        tree.nodes[*node].location = [target_abs[0]-parent_offset[0],
                                      target_abs[1]-parent_offset[1]];
        if tree.nodes[*node].is_frame {
            for child in tree.children_of(*node) {
                if !transformed.contains(&child) {
                    tree.nodes[child].location[0] += delta[0];
                    tree.nodes[child].location[1] += delta[1];
                    if tree.nodes[child].is_frame {
                        move_child_nodes(tree, child, delta); }
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AfterTransEffects { pub attach_detached: bool, pub insert_on_link: bool,
    pub clear_flags: bool }
pub fn special_aftertrans_update_node(canceled: bool, is_new_node: bool)
    -> AfterTransEffects {
    AfterTransEffects { attach_detached: !canceled,
        insert_on_link: !canceled, clear_flags: true }
        .with_new_node(is_new_node)
}
impl AfterTransEffects { fn with_new_node(mut self, is_new: bool) -> Self {
    if is_new { self.insert_on_link = self.insert_on_link; } self } }
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_NODE: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransNodeData", recalc_data: "flushTransNodes",
    special_aftertrans_update: Some("special_aftertrans_update__node") };
#[cfg(test)]
mod tests { use super::*;
    fn tree() -> NodeTree { let mut frame = Node::new([100.0,100.0], true);
        frame.is_frame = true;
        let mut child = Node::new([10.0,10.0], false); child.parent = Some(0);
        let lone = Node::new([0.0,0.0], true);
        NodeTree { nodes: vec![frame, child, lone] } }
    #[test] fn child_of_selected_frame_tied_to_frame() {
        let tr = tree();
        assert!(is_node_parent_select(&tr, 1));
        assert_eq!(get_transformed_nodes(&tr), vec![0,2]); }
    #[test] fn shrinking_frame_excluded() {
        let mut tr = tree(); tr.nodes[0].frame_flag = NODE_FRAME_SHRINK;
        // Frame shrinks around children; child now transforms itself.
        assert_eq!(get_transformed_nodes(&tr), vec![1,2]); }
    #[test] fn flush_moves_frame_and_child() {
        let mut tr = tree();
        let t = TransInfo::default();
        let mut tc = create_trans_node_data(&t, &tr);
        for td in &mut tc.data { td.loc[0] += 20.0; }
        flush_trans_nodes(&t, &mut tc, &mut tr);
        assert_eq!(tr.nodes[0].location, [120.0,100.0]);
        assert_eq!(tr.nodes[1].location, [30.0,10.0]);
        assert_eq!(tr.nodes[2].location, [20.0,0.0]); }
    #[test] fn grid_snap_syncs_offsets() {
        let tr = tree();
        let t = TransInfo { snap_active:true, snap_mode:SCE_SNAP_TO_GRID,
            snap_spatial:[10.0,10.0], ..Default::default() };
        let mut tc = create_trans_node_data(&t, &tr);
        tc.data[1].loc = [13.0, 7.0, 0.0];
        node_snap_grid_apply(&t, &mut tc);
        assert_eq!(tc.data[1].loc, [10.0,10.0,0.0]); }
    #[test] fn dpi_scaling() {
        let tr = tree();
        let td = create_transform_data_for_node(&tr, 1, 2.0);
        assert_eq!(td.loc, [220.0,220.0,0.0]); }
}

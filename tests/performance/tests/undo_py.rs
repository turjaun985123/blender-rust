//! Memfile undo performance tests.
//! Rust conversion of upstream Blender `tests/performance/tests/undo.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/undo.py";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: bpy memfile undo execution is a stand-in; IDProperty generation modeled";


#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropNode { pub children: Vec<IdPropNode>, pub value: i64 }
/// Recursive IDProperty tree generation (gen_idprops upstream).
pub fn gen_idprops(num_props_per_level: usize, num_levels: usize, curr_level: usize) -> Vec<IdPropNode> {
    if curr_level >= num_levels { return Vec::new(); }
    (0..num_props_per_level).map(|i| IdPropNode {
        value: i as i64,
        children: gen_idprops(num_props_per_level, num_levels, curr_level + 1),
    }).collect()
}
pub fn count_nodes(nodes: &[IdPropNode]) -> usize {
    nodes.iter().map(|n| 1 + count_nodes(&n.children)).sum()
}
#[derive(Clone, Copy, Debug)]
pub struct BlendUndoMemfileHeavyGeometryTest;
impl BlendUndoMemfileHeavyGeometryTest {
    pub fn name(&self) -> &'static str { "undo_memfile_heavy_mesh_geometry" }
    pub fn category(&self) -> &'static str { "undo" }
    pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> {
        // Write + load memfile steps over heavy geometry (stand-in timing).
        vec![("time".into(), 0.0)]
    }
}
#[derive(Clone, Copy, Debug)]
pub struct BlendUndoMemfileManyPointersTest;
impl BlendUndoMemfileManyPointersTest {
    pub fn name(&self) -> &'static str { "undo_memfile_1M_bheads_and_pointers" }
    pub fn category(&self) -> &'static str { "undo" }
    pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> {
        let tree = gen_idprops(10, 3, 0);
        vec![("time".into(), count_nodes(&tree) as f64 / 1_000_000.0)]
    }
}
pub fn generate() -> (BlendUndoMemfileHeavyGeometryTest, BlendUndoMemfileManyPointersTest) {
    (BlendUndoMemfileHeavyGeometryTest, BlendUndoMemfileManyPointersTest)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn idprops_tree() { assert_eq!(count_nodes(&gen_idprops(2, 3, 0)), 2 + 4 + 8); }
    #[test] fn names() {
        let (a, b) = generate();
        assert_eq!(a.name(), "undo_memfile_heavy_mesh_geometry");
        assert_eq!(b.name(), "undo_memfile_1M_bheads_and_pointers");
        assert_eq!(a.category(), "undo");
    }
}

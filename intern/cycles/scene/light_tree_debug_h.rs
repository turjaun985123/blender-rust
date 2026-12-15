//! Rust mirror of upstream `intern/cycles/scene/light_tree_debug.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/light_tree_debug.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

//! Light tree debug plot declarations (Graphviz DOT output).
/// Node record consumed by the plot writers (stand-in).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugNode {
    pub id: usize,
    pub label: String,
    pub children: Vec<usize>,
    pub is_leaf: bool,
    pub is_distant: bool,
    pub is_instance: bool,
    pub set_membership: u64,
    pub emitters: Vec<String>,
}
/// Plot entry points; behaviour in the `.cpp` mirror.
pub const LIGHT_TREE_PLOT_FUNCTIONS: &[&str] =
    &["light_tree_plot_to_file", "klight_tree_plot_to_file"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn decls() {
        assert_eq!(LIGHT_TREE_PLOT_FUNCTIONS.len(), 2);
        assert!(DebugNode::default().children.is_empty());
    }
}

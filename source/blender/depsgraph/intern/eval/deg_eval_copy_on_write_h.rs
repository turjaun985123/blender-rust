//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_copy_on_write.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_copy_on_write.h";
pub const ORIGINAL_LINES: usize = 82;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type IdIndex = usize;

pub mod id_tag {
    pub const LOCALIZED: i32 = 1 << 22;
    pub const COPIED_ON_EVAL: i32 = 1 << 23;
}
/// ID types NOT covered by copy-on-evaluation.
pub const NO_COW_ID_TYPES: &[&str] = &[
    "ID_LI", "ID_SCR", "ID_VF", "ID_BR", "ID_WM", "ID_PAL", "ID_PC", "ID_WS", "ID_IM",
];
pub fn eval_copy_is_needed_for_type(code: &str) -> bool {
    !NO_COW_ID_TYPES.contains(&code)
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViewLayer {
    pub name: String,
    pub bases: Vec<Base>,
    pub active_base: Option<usize>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Base {
    pub object: IdIndex,
    pub enabled_in_depsgraph: bool,
    pub base_orig: Option<usize>,
}

/// Data-block slice copy-on-eval manipulates.
#[derive(Debug, Clone, PartialEq)]
pub struct IdBlock {
    pub index: IdIndex,
    pub code: &'static str,
    pub name: String,
    pub tag: i32,
    pub orig_id: Option<IdIndex>,
    pub depsgraph: Option<u64>,
    pub recalc: u32,
    /// Outgoing ID links (remapped to evaluated copies on expansion).
    pub links: Vec<Option<IdIndex>>,
    /// Nested owned ID (node tree / shape key), if any.
    pub nested_id: Option<IdIndex>,
    pub has_py_instance: bool,
    pub has_runtime: bool,
    /// Edit-mode pointer present (armature/curve/mball/lattice/mesh).
    pub edit_pointer: bool,
    pub toolsettings_shared: bool,
    pub object_data: Option<IdIndex>,
    pub sculpt_session: bool,
    pub in_editmode: bool,
    pub view_layers: Vec<ViewLayer>,
    pub runtime_backup: Option<u64>,
}
impl IdBlock {
    pub fn new(index: IdIndex, code: &'static str, name: impl Into<String>) -> Self {
        Self {
            index,
            code,
            name: name.into(),
            tag: 0,
            orig_id: None,
            depsgraph: None,
            recalc: 0,
            links: Vec::new(),
            nested_id: None,
            has_py_instance: false,
            has_runtime: true,
            edit_pointer: false,
            toolsettings_shared: false,
            object_data: None,
            sculpt_session: false,
            in_editmode: false,
            view_layers: Vec::new(),
            runtime_backup: None,
        }
    }
    /// Expanded copies have a name; freed/shallow ones are cleared.
    pub fn is_expanded(&self) -> bool { !self.name.is_empty() }
}
pub fn eval_copy_is_expanded(id_cow: &IdBlock) -> bool { id_cow.is_expanded() }
pub fn eval_copy_is_needed(id_orig: &IdBlock) -> bool {
    eval_copy_is_needed_for_type(id_orig.code)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdNodeRef {
    pub id_orig: IdIndex,
    pub id_cow: IdIndex,
    pub is_cow_explicitly_tagged: bool,
}

/// Operations declared by this header, as a trait over graph storage.
pub trait CopyOnWrite {
    fn update_eval_copy_datablock(&mut self, id_node: &IdNodeRef) -> IdIndex;
    fn free_eval_copy_datablock(&mut self, id_cow: IdIndex);
    fn create_eval_copy(&mut self, id_node: &IdNodeRef);
    fn validate_eval_copy_datablock(&self, id_cow: Option<IdIndex>) -> bool;
    fn tag_eval_copy_id(&mut self, id_cow: IdIndex, id_orig: IdIndex);
}

/// Tag an evaluated copy: mark copied-on-eval, clear localized, link
/// back to the original and to the owning graph.
pub fn tag_eval_copy_id(id_cow: &mut IdBlock, id_orig: &IdBlock, graph: u64) {
    assert_ne!(id_cow.index, id_orig.index);
    assert_eq!(id_orig.tag & id_tag::COPIED_ON_EVAL, 0);
    id_cow.tag |= id_tag::COPIED_ON_EVAL;
    id_cow.tag &= !id_tag::LOCALIZED;
    id_cow.orig_id = Some(id_orig.index);
    id_cow.depsgraph = Some(graph);
}

/// Validate that every linked ID is expanded.
pub fn validate_links(ids: &HashMap<IdIndex, IdBlock>, id_cow: Option<IdIndex>) -> bool {
    let Some(id_cow) = id_cow else { return false };
    let Some(block) = ids.get(&id_cow) else { return false };
    block.links.iter().flatten().all(|link| {
        ids.get(link).map(|b| b.is_expanded()).unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn needed_and_expanded() {
        assert!(eval_copy_is_needed_for_type("ID_OB"));
        assert!(!eval_copy_is_needed_for_type("ID_IM"));
        assert!(!eval_copy_is_needed_for_type("ID_WM"));
        let mut cow = IdBlock::new(2, "ID_OB", "Cube");
        assert!(eval_copy_is_expanded(&cow));
        cow.name.clear();
        assert!(!eval_copy_is_expanded(&cow));
    }
    #[test]
    fn tagging_copy() {
        let orig = IdBlock::new(1, "ID_OB", "Cube");
        let mut cow = IdBlock::new(2, "ID_OB", "Cube");
        cow.tag = id_tag::LOCALIZED;
        tag_eval_copy_id(&mut cow, &orig, 7);
        assert_ne!(cow.tag & id_tag::COPIED_ON_EVAL, 0);
        assert_eq!(cow.tag & id_tag::LOCALIZED, 0);
        assert_eq!(cow.orig_id, Some(1));
        assert_eq!(cow.depsgraph, Some(7));
    }
}

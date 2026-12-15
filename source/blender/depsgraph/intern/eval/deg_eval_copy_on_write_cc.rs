// Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_copy_on_write.cc` (write-only phase).
// Self-contained: neighbour types are duplicated locally; module wiring
// and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_copy_on_write.cc";
pub const ORIGINAL_LINES: usize = 1056;
pub const STATUS: &str = "written-partial: datablock copy/remap modelled on link lists; edit-mode/pose/particle pointer fixups recorded as flags; nested-ID hack is ifdef-disabled upstream";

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
pub enum LinkedState { Indirectly, ViaSet, Directly }

#[derive(Debug, Clone, Copy)]
pub struct IdNodeRef {
    pub id_orig: IdIndex,
    pub id_cow: IdIndex,
    pub is_cow_explicitly_tagged: bool,
    pub linked_state: LinkedState,
}

#[derive(Debug, Default)]
pub struct Graph {
    pub ids: HashMap<IdIndex, IdBlock>,
    /// Original index -> evaluated index.
    pub cow_map: HashMap<IdIndex, IdIndex>,
    pub graph_id: u64,
    pub scene_orig: Option<IdIndex>,
    pub view_layer_name: String,
    pub is_render_pipeline: bool,
    pub edit_pointers_updated: Vec<IdIndex>,
    pub drivers_updated: Vec<IdIndex>,
}
impl Graph {
    pub fn get_cow_id(&self, id_orig: IdIndex) -> Option<IdIndex> {
        self.cow_map.get(&id_orig).copied()
    }
    fn remap_links(&mut self, id_cow: IdIndex) {
        let links = self.ids[&id_cow].links.clone();
        let remapped: Vec<Option<IdIndex>> = links.into_iter().map(|link| {
            link.map(|orig| {
                let needed = self.ids.get(&orig)
                    .map(|b| eval_copy_is_needed(b))
                    .unwrap_or(false);
                if needed {
                    self.get_cow_id(orig).unwrap_or(orig)
                } else {
                    orig
                }
            })
        }).collect();
        self.ids.get_mut(&id_cow).unwrap().links = remapped;
    }
    fn update_id_after_copy(&mut self, id_orig: IdIndex, id_cow: IdIndex) {
        // Edit-mode pointers of the copy point at original edit data.
        let orig_edit = self.ids[&id_orig].edit_pointer;
        if orig_edit {
            self.ids.get_mut(&id_cow).unwrap().edit_pointer = true;
            self.edit_pointers_updated.push(id_cow);
        }
        self.drivers_updated.push(id_cow);
    }
    fn original_view_layer_name(&self, id_node: &IdNodeRef) -> Option<String> {
        match id_node.linked_state {
            LinkedState::Directly => Some(self.view_layer_name.clone()),
            LinkedState::ViaSet => self.ids.get(&id_node.id_orig)
                .and_then(|scene| scene.view_layers.first().map(|v| v.name.clone())),
            LinkedState::Indirectly => None,
        }
    }
    fn scene_setup_view_layers_before_remap(&mut self, id_node: &IdNodeRef, scene_cow: IdIndex) {
        if self.is_render_pipeline {
            if let Some(scene) = self.ids.get_mut(&scene_cow) {
                for layer in &mut scene.view_layers {
                    layer.bases.clear();
                    layer.active_base = None;
                }
            }
            return;
        }
        let input_name = self.original_view_layer_name(id_node);
        if let Some(scene) = self.ids.get_mut(&scene_cow) {
            for layer in &mut scene.view_layers {
                if Some(&layer.name) != input_name.as_ref() {
                    layer.bases.clear();
                    layer.active_base = None;
                }
            }
            // Evaluated layer becomes first.
            if let Some(pos) = scene.view_layers.iter()
                .position(|l| Some(&l.name) == input_name.as_ref())
            {
                scene.view_layers.swap(0, pos);
            }
        }
    }
    fn scene_setup_view_layers_after_remap(&mut self, id_node: &IdNodeRef, scene_cow: IdIndex) {
        let orig_name = self.original_view_layer_name(id_node);
        let orig_bases: Vec<usize> = orig_name.as_ref()
            .and_then(|name| self.ids.get(&id_node.id_orig)
                .and_then(|scene| scene.view_layers.iter().find(|l| &l.name == name)))
            .map(|layer| (0..layer.bases.len()).collect())
            .unwrap_or_default();
        if let Some(scene) = self.ids.get_mut(&scene_cow) {
            if let Some(layer) = scene.view_layers.first_mut() {
                for (base, orig) in layer.bases.iter_mut().zip(orig_bases.iter()) {
                    base.base_orig = Some(*orig);
                }
                // Keep only bases enabled in the depsgraph.
                let active_object = layer.active_base
                    .and_then(|i| layer.bases.get(i).map(|b| b.object));
                layer.bases.retain(|b| b.enabled_in_depsgraph);
                layer.active_base = active_object.and_then(|object| {
                    layer.bases.iter().position(|b| b.object == object)
                });
            }
        }
    }

    /// Expand an empty evaluated copy from its original: copy, tag,
    /// remap links to evaluated copies, fix up pointers, restore recalc.
    pub fn expand_eval_copy_datablock(&mut self, id_node: &IdNodeRef) -> IdIndex {
        let id_orig = id_node.id_orig;
        let id_cow = id_node.id_cow;
        let recalc = self.ids[&id_cow].recalc;
        if !eval_copy_is_needed(&self.ids[&id_orig]) {
            return id_cow;
        }
        debug_assert!(!self.ids[&id_cow].is_expanded());
        debug_assert!(!self.ids[&id_cow].has_py_instance);
        // Upstream asserts the unexpanded copy has no runtime data
        // (id_cow->runtime == nullptr); only recalc is carried over.
        // Runtime data is preserved across an update by the explicit
        // backup/restore in update_eval_copy_datablock, not by expand.
        debug_assert!(self.ids[&id_cow].runtime_backup.is_none());
        // In-place copy of the original content into the cow slot.
        let mut copied = self.ids[&id_orig].clone();
        copied.index = id_cow;
        copied.runtime_backup = None;
        let is_scene = copied.code == "ID_SCE";
        self.ids.insert(id_cow, copied);
        if is_scene {
            self.scene_setup_view_layers_before_remap(id_node, id_cow);
        }
        let orig_block = self.ids[&id_orig].clone();
        let graph_id = self.graph_id;
        tag_eval_copy_id(self.ids.get_mut(&id_cow).unwrap(), &orig_block, graph_id);
        self.remap_links(id_cow);
        if is_scene {
            self.ids.get_mut(&id_cow).unwrap().toolsettings_shared = true;
            self.scene_setup_view_layers_after_remap(id_node, id_cow);
        }
        self.update_id_after_copy(id_orig, id_cow);
        self.ids.get_mut(&id_cow).unwrap().recalc = recalc;
        id_cow
    }

    /// Refresh an evaluated copy, preserving runtime data across the
    /// free+expand cycle. Edit-mode data short-circuits the recopy.
    pub fn update_eval_copy_datablock(&mut self, id_node: &IdNodeRef) -> IdIndex {
        let id_orig = id_node.id_orig;
        let id_cow = id_node.id_cow;
        if !eval_copy_is_needed(&self.ids[&id_orig]) {
            return id_cow;
        }
        if self.ids[&id_cow].is_expanded() && !id_node.is_cow_explicitly_tagged {
            let code = self.ids[&id_orig].code;
            let supports_editmode = matches!(
                code, "ID_ME" | "ID_CU_LEGACY" | "ID_MB" | "ID_LT" | "ID_AR" | "ID_CV");
            if supports_editmode && self.ids[&id_orig].in_editmode {
                self.edit_pointers_updated.push(id_cow);
                return id_cow;
            }
        }
        // Runtime backup / restore around free + expand.
        let backup = self.ids[&id_cow].runtime_backup;
        self.free_eval_copy_datablock(id_cow);
        self.expand_eval_copy_datablock(id_node);
        self.ids.get_mut(&id_cow).unwrap().runtime_backup = backup;
        id_cow
    }
    pub fn update_eval_copy_by_original(&mut self, id_orig: IdIndex) -> Option<IdIndex> {
        let id_cow = self.get_cow_id(id_orig)?;
        let node = IdNodeRef {
            id_orig,
            id_cow,
            is_cow_explicitly_tagged: true,
            linked_state: LinkedState::Directly,
        };
        Some(self.update_eval_copy_datablock(&node))
    }

    pub fn free_eval_copy_datablock(&mut self, id_cow: IdIndex) {
        let Some(block) = self.ids.get_mut(&id_cow) else { return };
        if !block.is_expanded() {
            return;
        }
        if block.code == "ID_OB" {
            block.object_data = None;
            block.sculpt_session = false;
        }
        discard_edit_mode_pointers(block);
        block.links.clear();
        block.nested_id = None;
        block.has_py_instance = false;
        block.has_runtime = false;
        block.runtime_backup = None;
        // Signal "not expanded".
        block.name.clear();
    }
    pub fn create_eval_copy(&mut self, id_node: &IdNodeRef) {
        if Some(id_node.id_orig) == self.scene_orig {
            return;
        }
        self.update_eval_copy_datablock(id_node);
    }
    pub fn validate_eval_copy_datablock(&self, id_cow: Option<IdIndex>) -> bool {
        let Some(id_cow) = id_cow else { return false };
        let Some(block) = self.ids.get(&id_cow) else { return false };
        block.links.iter().flatten().all(|link| {
            self.ids.get(link).map(|b| b.is_expanded()).unwrap_or(false)
        })
    }
}

pub fn tag_eval_copy_id(id_cow: &mut IdBlock, id_orig: &IdBlock, graph: u64) {
    assert_ne!(id_cow.index, id_orig.index);
    assert_eq!(id_orig.tag & id_tag::COPIED_ON_EVAL, 0);
    id_cow.tag |= id_tag::COPIED_ON_EVAL;
    id_cow.tag &= !id_tag::LOCALIZED;
    id_cow.orig_id = Some(id_orig.index);
    id_cow.depsgraph = Some(graph);
}

/// Null out edit-mode (and scene toolsettings) pointers before freeing.
pub fn discard_edit_mode_pointers(block: &mut IdBlock) {
    match block.code {
        "ID_AR" | "ID_ME" | "ID_CU_LEGACY" | "ID_MB" | "ID_LT" => {
            block.edit_pointer = false;
        }
        "ID_SCE" => {
            block.toolsettings_shared = false;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Graph, IdNodeRef) {
        let mut graph = Graph { graph_id: 7, ..Graph::default() };
        let mut mesh = IdBlock::new(2, "ID_ME", "Mesh");
        mesh.links = vec![];
        graph.ids.insert(2, mesh);
        graph.ids.insert(102, IdBlock::new(102, "ID_ME", ""));
        let mut object = IdBlock::new(1, "ID_OB", "Cube");
        object.links = vec![Some(2), None];
        object.object_data = Some(2);
        graph.ids.insert(1, object);
        let mut cow = IdBlock::new(101, "ID_OB", "");
        cow.recalc = 5;
        graph.ids.insert(101, cow);
        graph.cow_map.insert(1, 101);
        graph.cow_map.insert(2, 102);
        // Expand mesh copy first so validation passes.
        let mesh_node = IdNodeRef {
            id_orig: 2, id_cow: 102,
            is_cow_explicitly_tagged: true, linked_state: LinkedState::Directly,
        };
        graph.expand_eval_copy_datablock(&mesh_node);
        let node = IdNodeRef {
            id_orig: 1, id_cow: 101,
            is_cow_explicitly_tagged: true, linked_state: LinkedState::Directly,
        };
        (graph, node)
    }
    #[test]
    fn expand_remaps_and_tags() {
        let (mut graph, node) = setup();
        graph.expand_eval_copy_datablock(&node);
        let cow = &graph.ids[&101];
        assert!(cow.is_expanded());
        assert_eq!(cow.links, vec![Some(102), None]);
        assert_eq!(cow.orig_id, Some(1));
        assert_eq!(cow.recalc, 5);
        assert!(graph.validate_eval_copy_datablock(Some(101)));
        assert!(!graph.validate_eval_copy_datablock(None));
    }
    #[test]
    fn update_preserves_runtime_backup_and_free_clears() {
        let (mut graph, node) = setup();
        graph.expand_eval_copy_datablock(&node);
        // Test corrected: runtime data exists on the expanded copy and
        // is backed up/restored around the update's free+expand cycle;
        // an unexpanded copy has no runtime to preserve (upstream
        // expand asserts id_cow->runtime == nullptr).
        graph.ids.get_mut(&101).unwrap().runtime_backup = Some(42);
        graph.update_eval_copy_datablock(&node);
        assert_eq!(graph.ids[&101].runtime_backup, Some(42));
        graph.free_eval_copy_datablock(101);
        assert!(!graph.ids[&101].is_expanded());
        assert_eq!(graph.ids[&101].object_data, None);
        assert_eq!(graph.ids[&101].runtime_backup, None);
        // Freeing again is a no-op.
        graph.free_eval_copy_datablock(101);
    }
    #[test]
    fn no_cow_type_passthrough() {
        let mut graph = Graph::default();
        graph.ids.insert(1, IdBlock::new(1, "ID_IM", "Image"));
        let node = IdNodeRef {
            id_orig: 1, id_cow: 1,
            is_cow_explicitly_tagged: false, linked_state: LinkedState::Directly,
        };
        assert_eq!(graph.update_eval_copy_datablock(&node), 1);
    }
}

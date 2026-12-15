//! Public depsgraph API surface: evaluation modes, graph lifecycle,
//! update tagging, evaluation entry points, editor callbacks and
//! debug-print hooks, over a local state model.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/DEG_depsgraph.hh";
pub const ORIGINAL_LINES: usize = 297;
pub const STATUS: &str = "written-partial: declarations only upstream; lifecycle/tagging/evaluation state machine implemented locally, actual node evaluation and Main-wide graph registry omitted";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EvaluationMode {
    #[default]
    Viewport = 0,
    Render = 1,
}

// Special evaluation flags (verified against the header).
pub const DAG_EVAL_NEED_CURVE_PATH: u32 = 1 << 0;
pub const DAG_EVAL_NEED_SHRINKWRAP_BOUNDARY: u32 = 1 << 1;

// Recalc bits used by this API (DNA_ID.h).
pub const ID_RECALC_TRANSFORM: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const ID_RECALC_ANIMATION: u32 = 1 << 2;
pub const ID_RECALC_SHADING: u32 = 1 << 7;
pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
pub const ID_RECALC_ALL: u32 = 0xffff_ffff;

/// Name of a single recalc flag, or `None` for unknown/combined
/// values (upstream returns NULL so callers can degrade gracefully).
pub fn update_tag_as_string(flag: u32) -> Option<&'static str> {
    Some(match flag {
        ID_RECALC_TRANSFORM => "TRANSFORM",
        ID_RECALC_GEOMETRY => "GEOMETRY",
        ID_RECALC_ANIMATION => "ANIMATION",
        ID_RECALC_SHADING => "SHADING",
        ID_RECALC_SYNC_TO_EVAL => "SYNC_TO_EVAL",
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SyncWriteback {
    #[default]
    No,
    Yes,
}

#[derive(Clone, Debug, Default)]
pub struct IdState {
    pub recalc: u32,
    pub recalc_backup: u32,
    pub eval_flags: u32,
    pub user_modified: bool,
    pub side_effect_requested: bool,
}

pub type EditorUpdateIdCb = Box<dyn FnMut(u64) + Send>;
pub type EditorUpdateSceneCb = Box<dyn FnMut(bool) + Send>;

#[derive(Default)]
pub struct Depsgraph {
    pub main_id: u64,
    pub scene_id: u64,
    pub view_layer_id: u64,
    pub mode: EvaluationMode,
    pub ctime: f32,
    pub is_active: bool,
    pub is_evaluating: bool,
    pub editors_update_enabled: bool,
    pub visibility_optimization: bool,
    pub relations_need_update: bool,
    update_count: u64,
    pub ids: HashMap<u64, IdState>,
    pub id_types_tagged: HashSet<i16>,
    pub debug_log: Vec<String>,
    editor_id_cb: Option<EditorUpdateIdCb>,
    editor_scene_cb: Option<EditorUpdateSceneCb>,
}

impl Depsgraph {
    pub fn new(main_id: u64, scene_id: u64, view_layer_id: u64, mode: EvaluationMode) -> Self {
        Self {
            main_id,
            scene_id,
            view_layer_id,
            mode,
            visibility_optimization: true,
            ..Self::default()
        }
    }
    pub fn replace_owners(&mut self, main_id: u64, scene_id: u64, view_layer_id: u64) {
        self.main_id = main_id;
        self.scene_id = scene_id;
        self.view_layer_id = view_layer_id;
    }
    pub fn update_count(&self) -> u64 {
        self.update_count
    }
    pub fn disable_visibility_optimization(&mut self) {
        self.visibility_optimization = false;
    }
    pub fn make_active(&mut self) {
        self.is_active = true;
    }
    pub fn make_inactive(&mut self) {
        self.is_active = false;
    }
    pub fn enable_editors_update(&mut self) {
        self.editors_update_enabled = true;
    }
    pub fn set_editor_callbacks(
        &mut self,
        id_cb: Option<EditorUpdateIdCb>,
        scene_cb: Option<EditorUpdateSceneCb>,
    ) {
        self.editor_id_cb = id_cb;
        self.editor_scene_cb = scene_cb;
    }

    fn tag_id(&mut self, id: u64, flags: u32, user: bool) {
        let state = self.ids.entry(id).or_default();
        state.recalc |= flags;
        if user {
            state.user_modified = true;
        }
    }
    /// Tag an ID for update in this graph.
    pub fn graph_id_tag_update(&mut self, id: u64, flags: u32) {
        self.tag_id(id, flags, true);
    }
    /// Tag even if evaluated state looks unchanged (side effects
    /// such as baking need the recompute regardless).
    pub fn id_tag_update_for_side_effect_request(&mut self, id: u64, flags: u32) {
        self.tag_id(id, flags, false);
        if let Some(state) = self.ids.get_mut(&id) {
            state.side_effect_requested = true;
        }
    }
    pub fn graph_tag_on_visible_update(&mut self, do_time: bool) {
        self.relations_need_update = true;
        if do_time {
            self.graph_time_tag_update();
        }
    }
    pub fn graph_time_tag_update(&mut self) {
        for state in self.ids.values_mut() {
            state.recalc |= ID_RECALC_ANIMATION;
        }
    }
    pub fn graph_id_type_tag(&mut self, id_type: i16) {
        self.id_types_tagged.insert(id_type);
    }

    /// Notify editors about changed IDs, if enabled.
    pub fn editors_update(&mut self, _time: bool) {
        if !self.editors_update_enabled {
            return;
        }
        let changed: Vec<u64> = self
            .ids
            .iter()
            .filter(|(_, s)| s.recalc != 0)
            .map(|(&id, _)| id)
            .collect();
        if let Some(cb) = self.editor_id_cb.as_mut() {
            for id in &changed {
                cb(*id);
            }
        }
        if let Some(cb) = self.editor_scene_cb.as_mut() {
            cb(!changed.is_empty());
        }
    }

    pub fn ids_clear_recalc(&mut self, backup: bool) {
        for state in self.ids.values_mut() {
            if backup {
                state.recalc_backup = state.recalc;
            }
            state.recalc = 0;
            state.user_modified = false;
            state.side_effect_requested = false;
        }
        self.id_types_tagged.clear();
    }
    pub fn ids_restore_recalc(&mut self) {
        for state in self.ids.values_mut() {
            state.recalc = state.recalc_backup;
            state.recalc_backup = 0;
        }
    }

    fn evaluate(&mut self, _sync_writeback: SyncWriteback) {
        self.is_evaluating = true;
        self.update_count += 1;
        self.relations_need_update = false;
        self.is_evaluating = false;
    }
    pub fn evaluate_on_framechange(&mut self, frame: f32, sync_writeback: SyncWriteback) {
        self.ctime = frame;
        self.graph_time_tag_update();
        self.evaluate(sync_writeback);
    }
    pub fn evaluate_on_refresh(&mut self, sync_writeback: SyncWriteback) {
        self.evaluate(sync_writeback);
    }

    // Debug-print hooks: recorded instead of printed.
    pub fn debug_print_begin(&mut self) {
        self.debug_log.clear();
    }
    pub fn debug_print_eval(&mut self, function: &str, object: &str) {
        self.debug_log.push(format!("{function}: {object}"));
    }
    pub fn debug_print_eval_subdata(
        &mut self,
        function: &str,
        object: &str,
        subdata_comment: &str,
        subdata: &str,
    ) {
        self.debug_log
            .push(format!("{function}: {object} {subdata_comment} {subdata}"));
    }
    pub fn debug_print_eval_subdata_index(
        &mut self,
        function: &str,
        object: &str,
        subdata_comment: &str,
        subdata: &str,
        index: i32,
    ) {
        self.debug_log
            .push(format!("{function}: {object} {subdata_comment} {subdata}[{index}]"));
    }
    pub fn debug_print_eval_parent_typed(
        &mut self,
        function: &str,
        object: &str,
        parent_comment: &str,
        parent: &str,
    ) {
        self.debug_log
            .push(format!("{function}: {object} {parent_comment} {parent}"));
    }
    pub fn debug_print_eval_time(&mut self, function: &str, object: &str, time: f32) {
        self.debug_log.push(format!("{function}: {object} {time:.6}s"));
    }
}

/// Registry of node types: registration is idempotent, freeing
/// clears it (process exit upstream).
#[derive(Clone, Debug, Default)]
pub struct NodeTypeRegistry {
    registered: HashSet<&'static str>,
}
impl NodeTypeRegistry {
    pub fn register_node_types(&mut self, types: &[&'static str]) {
        self.registered.extend(types.iter().copied());
    }
    pub fn free_node_types(&mut self) {
        self.registered.clear();
    }
    pub fn is_registered(&self, name: &str) -> bool {
        self.registered.contains(name)
    }
    pub fn len(&self) -> usize {
        self.registered.len()
    }
    pub fn is_empty(&self) -> bool {
        self.registered.is_empty()
    }
}

/// Tag an ID in every graph that contains it.
pub fn id_tag_update(graphs: &mut [Depsgraph], id: u64, flags: u32) {
    for graph in graphs.iter_mut() {
        if graph.ids.contains_key(&id) {
            graph.graph_id_tag_update(id, flags);
        }
    }
}
pub fn time_tag_update(graphs: &mut [Depsgraph]) {
    for graph in graphs.iter_mut() {
        graph.graph_time_tag_update();
    }
}
pub fn tag_on_visible_update(graphs: &mut [Depsgraph], do_time: bool) {
    for graph in graphs.iter_mut() {
        graph.graph_tag_on_visible_update(do_time);
    }
}
pub fn id_type_tag(graphs: &mut [Depsgraph], id_type: i16) {
    for graph in graphs.iter_mut() {
        graph.graph_id_type_tag(id_type);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn lifecycle_and_evaluation_count() {
        let mut dg = Depsgraph::new(1, 2, 3, EvaluationMode::Render);
        assert_eq!(dg.mode as i32, 1);
        dg.replace_owners(4, 5, 6);
        assert_eq!((dg.main_id, dg.scene_id, dg.view_layer_id), (4, 5, 6));
        dg.evaluate_on_framechange(12.5, SyncWriteback::Yes);
        assert_eq!(dg.ctime, 12.5);
        dg.evaluate_on_refresh(SyncWriteback::No);
        assert_eq!(dg.update_count(), 2);
        assert!(!dg.is_evaluating);
    }

    #[test]
    fn tagging_backup_restore() {
        let mut dg = Depsgraph::new(1, 2, 3, EvaluationMode::Viewport);
        dg.graph_id_tag_update(10, ID_RECALC_GEOMETRY);
        dg.id_tag_update_for_side_effect_request(11, ID_RECALC_GEOMETRY);
        assert!(dg.ids[&10].user_modified);
        assert!(dg.ids[&11].side_effect_requested);
        dg.ids_clear_recalc(true);
        assert_eq!(dg.ids[&10].recalc, 0);
        dg.ids_restore_recalc();
        assert_eq!(dg.ids[&10].recalc, ID_RECALC_GEOMETRY);
    }

    #[test]
    fn editors_only_notified_when_enabled() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let mut dg = Depsgraph::new(1, 2, 3, EvaluationMode::Viewport);
        let sink = Arc::clone(&seen);
        dg.set_editor_callbacks(Some(Box::new(move |id| sink.lock().unwrap().push(id))), None);
        dg.graph_id_tag_update(7, ID_RECALC_TRANSFORM);
        dg.editors_update(false);
        assert!(seen.lock().unwrap().is_empty());
        dg.enable_editors_update();
        dg.editors_update(false);
        assert_eq!(*seen.lock().unwrap(), vec![7]);
    }

    #[test]
    fn tag_string_unknown_is_none() {
        assert_eq!(update_tag_as_string(ID_RECALC_GEOMETRY), Some("GEOMETRY"));
        assert_eq!(update_tag_as_string(1 << 8), None);
        assert_eq!(update_tag_as_string(ID_RECALC_GEOMETRY | ID_RECALC_SHADING), None);
    }

    #[test]
    fn multi_graph_tagging_skips_absent_ids() {
        let mut a = Depsgraph::new(1, 2, 3, EvaluationMode::Viewport);
        let mut b = Depsgraph::new(1, 2, 3, EvaluationMode::Render);
        a.graph_id_tag_update(10, 0);
        let mut graphs = vec![a, b];
        id_tag_update(&mut graphs, 10, ID_RECALC_SHADING);
        assert_ne!(graphs[0].ids[&10].recalc, 0);
        assert!(!graphs[1].ids.contains_key(&10));
        graphs[1].graph_id_tag_update(10, 0);
        time_tag_update(&mut graphs);
        assert_ne!(graphs[1].ids[&10].recalc & ID_RECALC_ANIMATION, 0);
    }
}

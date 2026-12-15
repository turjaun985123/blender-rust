//! Evaluation entry points: refresh and frame-change, with sync
//! writeback callbacks run only for the active graph when requested.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_eval.cc";
pub const ORIGINAL_LINES: usize = 92;
pub const STATUS: &str =
    "written-partial: scene frame/ctime queries and flush/evaluate internals are injected callbacks";

/// Scene recalc bit verified in DNA_ID.h.
pub const ID_RECALC_FRAME_CHANGE: u32 = 1 << 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncWriteback { No, Yes }

pub struct Depsgraph {
    pub need_update_relations: bool,
    pub scene_cow: Option<u64>,
    pub frame: f32,
    pub ctime: f32,
    pub is_active: bool,
    pub sync_writeback: SyncWriteback,
    pub sync_writeback_callbacks: Vec<Box<dyn FnOnce()>>,
    pub time_source_tagged: u64,
}
impl Depsgraph {
    pub fn new(frame: f32, ctime: f32) -> Self {
        Self { need_update_relations: false, scene_cow: None, frame, ctime,
               is_active: false, sync_writeback: SyncWriteback::No,
               sync_writeback_callbacks: Vec::new(), time_source_tagged: 0 }
    }
    pub fn tag_time_source(&mut self) { self.time_source_tagged += 1; }
}

/// Scene-side queries and evaluation internals supplied by neighbours.
pub struct EvalHooks<'a> {
    pub scene_frame_set: &'a mut dyn FnMut(u64, f32),
    pub tag_ids_for_visible_update: &'a mut dyn FnMut(),
    pub flush_updates: &'a mut dyn FnMut(),
    pub evaluate_on_refresh: &'a mut dyn FnMut(&mut Vec<Box<dyn FnOnce()>>),
}

fn deg_flush_updates_and_refresh(graph: &mut Depsgraph,
                                 sync_writeback: SyncWriteback,
                                 hooks: &mut EvalHooks) {
    debug_assert!(!graph.need_update_relations);
    if let Some(scene_cow) = graph.scene_cow {
        (hooks.scene_frame_set)(scene_cow, graph.frame);
    }
    (hooks.tag_ids_for_visible_update)();
    (hooks.flush_updates)();
    debug_assert!(graph.sync_writeback_callbacks.is_empty());
    graph.sync_writeback = sync_writeback;
    (hooks.evaluate_on_refresh)(&mut graph.sync_writeback_callbacks);
    if graph.sync_writeback == SyncWriteback::Yes && graph.is_active {
        for callback in graph.sync_writeback_callbacks.drain(..) {
            callback();
        }
    }
    graph.sync_writeback = SyncWriteback::No;
    graph.sync_writeback_callbacks.clear();
}

/// `scene_frame`/`scene_ctime`/`scene_recalc` are the input scene values.
pub fn deg_evaluate_on_refresh(graph: &mut Depsgraph, scene_frame: f32,
                               scene_ctime: f32, scene_recalc: u32,
                               sync_writeback: SyncWriteback,
                               hooks: &mut EvalHooks) {
    if graph.frame != scene_frame || scene_ctime != graph.ctime {
        graph.tag_time_source();
        graph.frame = scene_frame;
        graph.ctime = scene_ctime;
    } else if scene_recalc & ID_RECALC_FRAME_CHANGE != 0 {
        // Undo can restore matching frame values; the recalc flag is the
        // only signal that time-dependent data must refresh.
        graph.tag_time_source();
    }
    deg_flush_updates_and_refresh(graph, sync_writeback, hooks);
}

pub fn deg_evaluate_on_framechange(graph: &mut Depsgraph, frame: f32,
                                   frame_to_ctime: impl Fn(f32) -> f32,
                                   sync_writeback: SyncWriteback,
                                   hooks: &mut EvalHooks) {
    graph.tag_time_source();
    graph.frame = frame;
    graph.ctime = frame_to_ctime(frame);
    deg_flush_updates_and_refresh(graph, sync_writeback, hooks);
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn hooks(log: Rc<RefCell<Vec<String>>>) -> EvalHooks<'static> {
        // Leak-free test hooks via thread-local-free captures are awkward;
        // use boxed closures stored in the hooks struct directly.
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        let l3 = Rc::clone(&log);
        let l4 = Rc::clone(&log);
        EvalHooks {
            scene_frame_set: Box::leak(Box::new(move |scene, frame| {
                l1.borrow_mut().push(format!("frame_set{scene}:{frame}"));
            })),
            tag_ids_for_visible_update: Box::leak(Box::new(move || {
                l2.borrow_mut().push("tag_visible".into());
            })),
            flush_updates: Box::leak(Box::new(move || {
                l3.borrow_mut().push("flush".into());
            })),
            evaluate_on_refresh: Box::leak(Box::new(
                move |callbacks: &mut Vec<Box<dyn FnOnce()>>| {
                    l4.borrow_mut().push("evaluate".into());
                    let l = Rc::clone(&l4);
                    callbacks.push(Box::new(move || {
                        l.borrow_mut().push("writeback".into());
                    }));
                })),
        }
    }
    #[test]
    fn frame_change_tags_time_and_writeback_runs_when_active() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut graph = Depsgraph::new(1.0, 1.0);
        graph.scene_cow = Some(7);
        graph.is_active = true;
        deg_evaluate_on_refresh(&mut graph, 2.0, 2.0, 0, SyncWriteback::Yes,
                                &mut hooks(Rc::clone(&log)));
        assert_eq!(graph.time_source_tagged, 1);
        assert_eq!(graph.frame, 2.0);
        assert_eq!(*log.borrow(),
                   vec!["frame_set7:2", "tag_visible", "flush", "evaluate",
                        "writeback"]);
        assert_eq!(graph.sync_writeback, SyncWriteback::No);
        assert!(graph.sync_writeback_callbacks.is_empty());
    }
    #[test]
    fn recalc_flag_tags_even_when_frame_matches_and_inactive_skips_writeback() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut graph = Depsgraph::new(1.0, 1.0);
        deg_evaluate_on_refresh(&mut graph, 1.0, 1.0, ID_RECALC_FRAME_CHANGE,
                                SyncWriteback::Yes, &mut hooks(Rc::clone(&log)));
        assert_eq!(graph.time_source_tagged, 1);
        assert!(!log.borrow().contains(&"writeback".to_string()));
    }
    #[test]
    fn framechange_always_tags() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut graph = Depsgraph::new(1.0, 1.0);
        deg_evaluate_on_framechange(&mut graph, 5.0, |f| f * 0.5,
                                    SyncWriteback::No, &mut hooks(log));
        assert_eq!(graph.time_source_tagged, 1);
        assert_eq!(graph.ctime, 2.5);
    }
}

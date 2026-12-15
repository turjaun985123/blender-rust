//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_wm_runtime.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Window-manager and window runtime state. Omissions: GHOST window,
//! GPU context, operator/timer/job execution; queues, notifier
//! deduplication and runtime fields ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_wm_runtime.hh";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial";


use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WmNotifier { pub category: u32, pub data: u32, pub subtype: u32,
    pub reference: usize }
#[derive(Clone, Copy, Debug, Default)]
pub struct WmNotifierHashForQueue;
impl WmNotifierHashForQueue {
    pub fn hash(&self, note: &WmNotifier) -> u64 {
        ((note.category as u64) << 32) | note.data as u64
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct WmNotifierEqForQueue;
impl WmNotifierEqForQueue {
    pub fn equal(&self, a: &WmNotifier, b: &WmNotifier) -> bool {
        a.category == b.category && a.data == b.data && a.subtype == b.subtype
            && a.reference == b.reference
    }
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub reports: Vec<String> }
#[derive(Default)]
pub struct WindowManagerRuntime {
    pub windrawable: Option<usize>, pub winactive: Option<usize>,
    pub is_interface_locked: bool, pub save_modified_images_when_file_is_saved: bool,
    pub break_events_handling: bool, pub reports: ReportList,
    pub notifier_queue: Vec<WmNotifier>, notifier_queue_set: HashSet<WmNotifier>,
    pub notifier_current: Option<WmNotifier>,
    pub operators: Vec<String>, pub cursor_overlays: Vec<usize>,
    pub keyconfigs: Vec<String>, pub timers: Vec<usize>, pub jobs: Vec<usize>,
    pub job_task_pools: HashMap<u8, usize>,
    pub job_task_pools_last_used_times: HashMap<u8, i64>,
    pub drags: Vec<usize>,
    pub defaultconf: Option<String>, pub addonconf: Option<String>,
    pub userconf: Option<String>,
    pub has_undo_stack: bool, pub has_message_bus: bool,
}
impl WindowManagerRuntime {
    pub fn new() -> Self { Self { save_modified_images_when_file_is_saved: true,
        ..Default::default() } }
    /// Queue a notifier, deduplicated like wmNotifierQueueSet.
    pub fn notifier_add(&mut self, note: WmNotifier) -> bool {
        if self.notifier_queue_set.contains(&note) { return false; }
        self.notifier_queue_set.insert(note);
        self.notifier_queue.push(note);
        true
    }
    pub fn notifier_pop(&mut self) -> Option<WmNotifier> {
        if self.notifier_queue.is_empty() { return None; }
        let note = self.notifier_queue.remove(0);
        self.notifier_queue_set.remove(&note);
        self.notifier_current = Some(note);
        Some(note)
    }
    pub fn job_pool_touch(&mut self, job_type: u8, time: i64) {
        self.job_task_pools_last_used_times.insert(job_type, time);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum WmImeOwnerType { Region, Button }
#[derive(Clone, Debug, Default)]
pub struct WindowRuntime {
    pub event_queue: Vec<usize>, pub has_ime_data: bool,
    pub ime_owner: Option<WmImeOwnerType>, pub ime_data_is_composing: bool,
    pub recents_storage_key: String, pub has_ghostwin: bool, pub has_gpuctx: bool,
    pub handlers: Vec<usize>, pub modalhandlers: Vec<usize>,
    pub drawcalls: Vec<usize>, pub gestures: Vec<usize>,
    pub event_last_handled: Option<usize>, pub eventstate: Option<usize>,
    pub eventstate_prev_press_time_ms: u64, pub has_cursor_keymap_status: bool,
}
impl WindowRuntime {
    pub fn new() -> Self { Self::default() }
    pub fn event_push(&mut self, event: usize) { self.event_queue.push(event); }
    pub fn event_pop(&mut self) -> Option<usize> {
        if self.event_queue.is_empty() { None } else { Some(self.event_queue.remove(0)) }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn notifier_dedupe() {
        let mut wm = WindowManagerRuntime::new();
        let note = WmNotifier { category: 1, data: 2, subtype: 0, reference: 0 };
        assert!(wm.notifier_add(note));
        assert!(!wm.notifier_add(note));
        assert_eq!(wm.notifier_pop(), Some(note));
        assert!(wm.notifier_add(note));
    }
}

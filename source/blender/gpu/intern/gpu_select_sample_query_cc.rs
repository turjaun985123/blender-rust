//! Sample-query selection: one occlusion query per candidate id, hits are ids whose samples passed.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_select_sample_query.cc";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written-partial: occlusion/sample query objects and their result readback are recorded as actions with a CPU mirror of pass counting";


pub const SELECT_ID_NONE: u32 = u32::MAX;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { PickAll, PickNearest }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    DebugGroupBegin(&'static str), DebugGroupEnd,
    BeginQuery { slot: u32 }, EndQuery { slot: u32 },
    ReadQueryResult { slot: u32 }, SetScissor(Rect), RestoreScissor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuerySlot { pub id: u32, pub samples_passed: u64, pub finished: bool }
#[derive(Clone, Debug, Default)]
pub struct SelectBuffer { pub hits: Vec<u32> }

#[derive(Debug)]
pub struct QueryState {
    pub rect: Rect, pub mode: SelectMode, pub old_hits: i32,
    pub slots: Vec<QuerySlot>, pub actions: Vec<Action>, active: bool,
}
impl QueryState {
    pub fn begin(rect: Rect, mode: SelectMode, old_hits: i32) -> Self {
        Self { rect, mode, old_hits, slots: Vec::new(),
            actions: vec![Action::DebugGroupBegin("selection query"), Action::SetScissor(rect)],
            active: true }
    }
    /// Open a query for `id`; the caller draws, then reports samples via
    /// `resolve`. Returns false when no session or the id is the sentinel.
    pub fn load_id(&mut self, id: u32) -> bool {
        if !self.active || id == SELECT_ID_NONE { return false; }
        let slot = self.slots.len() as u32;
        self.slots.push(QuerySlot { id, samples_passed: 0, finished: false });
        self.actions.push(Action::BeginQuery { slot });
        self.actions.push(Action::EndQuery { slot });
        true
    }
    pub fn resolve(&mut self, id: u32, samples_passed: u64) {
        if let Some(s) = self.slots.iter_mut().find(|s| s.id == id && !s.finished) {
            s.samples_passed = samples_passed; s.finished = true;
        }
    }
    /// CPU mirror: an id hits when at least one sample passed. Nearest mode
    /// keeps the id with the most passing samples as a closeness proxy when
    /// no depth is available, matching the single-hit contract.
    pub fn hits(&self) -> Vec<u32> {
        let mut passed: Vec<&QuerySlot> = self.slots.iter()
            .filter(|s| s.finished && s.samples_passed > 0).collect();
        match self.mode {
            SelectMode::PickAll => passed.iter().map(|s| s.id).collect(),
            SelectMode::PickNearest => {
                passed.sort_by_key(|s| std::cmp::Reverse(s.samples_passed));
                passed.first().map(|s| vec![s.id]).unwrap_or_default()
            }
        }
    }
    pub fn end(&mut self, buffer: &mut SelectBuffer) -> u32 {
        for (i, _) in self.slots.iter().enumerate() {
            self.actions.push(Action::ReadQueryResult { slot: i as u32 });
        }
        self.actions.push(Action::RestoreScissor);
        self.actions.push(Action::DebugGroupEnd);
        self.active = false;
        let hits = self.hits();
        let count = hits.len() as u32;
        buffer.hits.extend(hits);
        count
    }
    pub fn pending(&self) -> usize { self.slots.iter().filter(|s| !s.finished).count() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_and_nearest() {
        let mut q = QueryState::begin(Rect::default(), SelectMode::PickAll, 0);
        q.load_id(1); q.load_id(2); q.load_id(3);
        q.resolve(1, 10); q.resolve(2, 0); q.resolve(3, 5);
        let mut buf = SelectBuffer::default();
        assert_eq!(q.end(&mut buf), 2);
        assert_eq!(buf.hits, vec![1, 3]);
        let mut q = QueryState::begin(Rect::default(), SelectMode::PickNearest, 0);
        q.load_id(1); q.load_id(3); q.resolve(1, 10); q.resolve(3, 50);
        assert_eq!(q.hits(), vec![3]);
    }
    #[test] fn sentinel_rejected() {
        let mut q = QueryState::begin(Rect::default(), SelectMode::PickAll, 0);
        assert!(!q.load_id(SELECT_ID_NONE));
    }
}


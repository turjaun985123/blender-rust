//! Private declarations shared by the three selection implementations (pick, sample query, next).
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_select_private.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";


pub const SELECT_ID_NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
impl Rect {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn center(&self) -> [i32; 2] {
        [(self.xmin + self.xmax) / 2, (self.ymin + self.ymax) / 2]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { PickAll, PickNearest }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectResult { pub id: u32, pub depth: u32 }
#[derive(Clone, Debug, Default)]
pub struct SelectBuffer { pub storage: Vec<SelectResult> }
impl SelectBuffer {
    pub fn reserve(&mut self, extra: usize) { self.storage.reserve(extra); }
    pub fn push(&mut self, id: u32, depth: u32) {
        if id != SELECT_ID_NONE { self.storage.push(SelectResult { id, depth }); }
    }
    pub fn len(&self) -> usize { self.storage.len() }
    pub fn is_empty(&self) -> bool { self.storage.is_empty() }
}

/// Which implementation a begin/end pair drives, with its parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectSession {
    Pick { rect: Rect, mode: SelectMode },
    Query { rect: Rect, mode: SelectMode, old_hits: i32 },
    Next { rect: Rect, radius: i32, mode: SelectMode },
}
impl SelectSession {
    pub fn mode(&self) -> SelectMode {
        match self { Self::Pick { mode, .. } | Self::Query { mode, .. }
            | Self::Next { mode, .. } => *mode }
    }
    pub fn rect(&self) -> Rect {
        match self { Self::Pick { rect, .. } | Self::Query { rect, .. }
            | Self::Next { rect, .. } => *rect }
    }
    pub fn radius(&self) -> i32 {
        match self { Self::Next { radius, .. } => *radius, _ => 0 }
    }
    /// Center of the pick area relative to the rect corner (next mode).
    pub fn pick_area_center(&self) -> [i32; 2] {
        let r = self.rect();
        let c = r.center();
        [c[0] - r.xmin, c[1] - r.ymin]
    }
}
/// Recorded native calls a backend replays for a session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    PickBegin, PickLoadId(u32), PickEnd, PickCacheBegin, PickCacheEnd, PickCacheLoadId,
    QueryBegin, QueryLoadId(u32), QueryEnd,
    NextBegin, NextEnd, NextSetResult(usize),
}
#[derive(Debug, Default)]
pub struct SelectPrivate {
    pub session: Option<SelectSession>,
    pub pick_cached: bool,
    pub actions: Vec<Action>,
}
impl SelectPrivate {
    pub fn pick_begin(&mut self, rect: Rect, mode: SelectMode) {
        self.session = Some(SelectSession::Pick { rect, mode });
        self.actions.push(Action::PickBegin);
    }
    pub fn pick_load_id(&mut self, id: u32, _end: bool) -> bool {
        if id == SELECT_ID_NONE || self.session.is_none() { return false; }
        self.actions.push(Action::PickLoadId(id)); true
    }
    pub fn pick_end(&mut self) -> u32 { self.session = None; self.actions.push(Action::PickEnd); 0 }
    pub fn pick_cache_begin(&mut self) { self.actions.push(Action::PickCacheBegin); }
    pub fn pick_cache_end(&mut self) { self.pick_cached = true; self.actions.push(Action::PickCacheEnd); }
    pub fn pick_is_cached(&self) -> bool { self.pick_cached }
    pub fn pick_cache_load_id(&mut self) { self.actions.push(Action::PickCacheLoadId); }
    pub fn query_begin(&mut self, rect: Rect, mode: SelectMode, old_hits: i32) {
        self.session = Some(SelectSession::Query { rect, mode, old_hits });
        self.actions.push(Action::QueryBegin);
    }
    pub fn query_load_id(&mut self, id: u32) -> bool {
        if id == SELECT_ID_NONE || self.session.is_none() { return false; }
        self.actions.push(Action::QueryLoadId(id)); true
    }
    pub fn query_end(&mut self) -> u32 { self.session = None; self.actions.push(Action::QueryEnd); 0 }
    pub fn next_begin(&mut self, rect: Rect, radius: i32, mode: SelectMode) {
        self.session = Some(SelectSession::Next { rect, radius, mode });
        self.actions.push(Action::NextBegin);
    }
    pub fn next_end(&mut self) -> u32 { self.session = None; self.actions.push(Action::NextEnd); 0 }
    pub fn next_get_mode(&self) -> Option<SelectMode> { self.session.as_ref().map(|s| s.mode()) }
    pub fn next_get_radius(&self) -> i32 { self.session.as_ref().map_or(0, |s| s.radius()) }
    pub fn next_set_result(&mut self, hits: &[SelectResult], buffer: &mut SelectBuffer) {
        buffer.storage.extend_from_slice(hits);
        self.actions.push(Action::NextSetResult(hits.len()));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn session_queries() {
        let mut p = SelectPrivate::default();
        let rect = Rect { xmin: 10, ymin: 20, xmax: 30, ymax: 60 };
        p.next_begin(rect, 4, SelectMode::PickNearest);
        assert_eq!(p.next_get_radius(), 4);
        assert_eq!(p.session.as_ref().unwrap().pick_area_center(), [10, 20]);
        assert_eq!(p.next_get_mode(), Some(SelectMode::PickNearest));
    }
    #[test] fn none_id_rejected() {
        let mut p = SelectPrivate::default();
        p.pick_begin(Rect::default(), SelectMode::PickAll);
        assert!(!p.pick_load_id(SELECT_ID_NONE, false));
        assert!(p.pick_load_id(3, false));
    }
}


//! Depth-buffer picking selection: compare successive depth snapshots to find which object id newly covers pixels.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_select_pick.cc";
pub const ORIGINAL_LINES: u32 = 737;
pub const STATUS: &str = "written-partial: framebuffer depth readback, debug groups and cache persistence across frames are recorded as actions, not executed";


pub const DEPTH_MAX: u32 = u32::MAX;
pub const SELECT_ID_NONE: u32 = u32::MAX;
pub const ALLOC_DEPTHS: usize = 200;
pub type Depth = u32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
impl Rect {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn area(&self) -> usize { (self.width().max(0) * self.height().max(0)) as usize }
    pub fn contains(&self, other: &Rect) -> bool {
        self.xmin <= other.xmin && self.ymin <= other.ymin
            && self.xmax >= other.xmax && self.ymax >= other.ymax
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubRectStride { pub start: usize, pub span: usize, pub span_len: usize, pub skip: usize }
pub fn rect_subregion_stride_calc(src: &Rect, dst: &Rect) -> Option<SubRectStride> {
    if !src.contains(dst) || dst.width() < 0 || dst.height() < 0 { return None; }
    let x = (dst.xmin - src.xmin) as usize;
    let y = (dst.ymin - src.ymin) as usize;
    Some(SubRectStride {
        start: src.width().max(0) as usize * y + x,
        span: dst.width() as usize,
        span_len: dst.height() as usize,
        skip: (src.width() - dst.width()).max(0) as usize,
    })
}
impl SubRectStride {
    pub fn indices(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.span * self.span_len);
        let mut row = self.start;
        for _ in 0..self.span_len {
            out.extend(row..row + self.span);
            row += self.span + self.skip;
        }
        out
    }
}

/// A pixel counts as newly filled when it changed and is not background.
pub fn depth_is_filled(prev: Depth, curr: Depth) -> bool { prev != curr && curr != DEPTH_MAX }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepthBufCache { pub buf: Vec<Depth> }
impl DepthBufCache {
    pub fn allocate(rect_len: usize) -> Self { Self { buf: vec![DEPTH_MAX; rect_len] } }
    pub fn clear(&mut self) { self.buf.iter_mut().for_each(|d| *d = DEPTH_MAX); }
    pub fn any_depth(&self) -> bool { self.buf.iter().any(|&d| d != DEPTH_MAX) }
    pub fn subrect_any_depth(&self, sub: &SubRectStride) -> bool {
        sub.indices().iter().any(|&i| self.buf.get(i).is_some_and(|&d| d != DEPTH_MAX))
    }
    pub fn any_filled_since(&self, prev: &DepthBufCache) -> bool {
        self.buf.len() != prev.buf.len()
            || self.buf.iter().zip(&prev.buf).any(|(&c, &p)| depth_is_filled(p, c))
    }
    pub fn subrect_any_filled_since(&self, prev: &DepthBufCache, sub: &SubRectStride) -> bool {
        sub.indices().iter().any(|&i| match (prev.buf.get(i), self.buf.get(i)) {
            (Some(&p), Some(&c)) => depth_is_filled(p, c),
            _ => false,
        })
    }
    pub fn best_depth(&self) -> Option<Depth> {
        self.buf.iter().copied().filter(|&d| d != DEPTH_MAX).min()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepthId { pub depth: Depth, pub id: u32 }
pub fn depth_id_cmp(a: &DepthId, b: &DepthId) -> std::cmp::Ordering { a.id.cmp(&b.id) }
pub fn depth_cmp(a: &DepthId, b: &DepthId) -> std::cmp::Ordering {
    a.depth.cmp(&b.depth).then_with(|| a.id.cmp(&b.id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { PickAll, PickNearest }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    DebugGroupBegin(&'static str), DebugGroupEnd,
    ReadDepth { rect: Rect, slot: u32 },
    ClearDepth, SwapDepthBuffers,
}
#[derive(Clone, Debug, Default)]
pub struct SelectBuffer { pub hits: Vec<DepthId> }

#[derive(Debug)]
pub struct PickState {
    pub mode: SelectMode,
    pub rect: Rect,
    pub use_cache: bool,
    pub is_cached: bool,
    pub prev: DepthBufCache,
    pub curr: DepthBufCache,
    pub hits: Vec<DepthId>,
    pub actions: Vec<Action>,
    active: bool,
}
impl PickState {
    pub fn begin(rect: Rect, mode: SelectMode, use_cache: bool, cached: bool) -> Self {
        let n = rect.area();
        Self { mode, rect, use_cache, is_cached: cached,
            prev: DepthBufCache::allocate(n), curr: DepthBufCache::allocate(n),
            hits: Vec::new(), actions: vec![Action::DebugGroupBegin("selection pick")],
            active: true }
    }
    /// Feed one object's depth snapshot; returns whether it produced a hit.
    pub fn load_id(&mut self, id: u32, snapshot: &[Depth], end: bool) -> bool {
        if !self.active || id == SELECT_ID_NONE { return false; }
        if self.is_cached { self.actions.push(Action::SwapDepthBuffers); }
        let n = self.curr.buf.len().min(snapshot.len());
        self.curr.buf[..n].copy_from_slice(&snapshot[..n]);
        let hit = match self.mode {
            SelectMode::PickAll => self.load_all(id),
            SelectMode::PickNearest => self.load_nearest(id),
        };
        std::mem::swap(&mut self.prev, &mut self.curr);
        if end { self.actions.push(Action::ReadDepth { rect: self.rect, slot: 0 }); }
        hit
    }
    fn load_all(&mut self, id: u32) -> bool {
        match self.curr.best_depth() {
            Some(depth) => { self.hits.push(DepthId { depth, id }); true }
            None => false,
        }
    }
    fn load_nearest(&mut self, id: u32) -> bool {
        let best = self.curr.buf.iter().zip(&self.prev.buf)
            .filter(|(&c, &p)| depth_is_filled(p, c)).map(|(&c, _)| c).min();
        match best {
            Some(depth) => {
                // Keep only the closest hit per id, mirroring nearest mode.
                if let Some(h) = self.hits.iter_mut().find(|h| h.id == id) {
                    if depth < h.depth { h.depth = depth; }
                } else { self.hits.push(DepthId { depth, id }); }
                true
            }
            None => false,
        }
    }
    pub fn cache_begin(&mut self) { self.use_cache = true; }
    pub fn cache_end(&mut self) { self.is_cached = self.use_cache; }
    pub fn is_cached(&self) -> bool { self.is_cached }
    /// Finish: sort hits front-to-back, append to the buffer, return count.
    pub fn end(&mut self, buffer: &mut SelectBuffer) -> u32 {
        self.actions.push(Action::DebugGroupEnd);
        self.active = false;
        if self.mode == SelectMode::PickAll {
            self.hits.sort_by(depth_cmp);
        } else {
            self.hits.sort_by(depth_cmp);
            self.hits.truncate(1);
        }
        let count = self.hits.len() as u32;
        buffer.hits.extend(self.hits.drain(..));
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stride_and_filled() {
        let src = Rect { xmin: 0, ymin: 0, xmax: 10, ymax: 10 };
        let dst = Rect { xmin: 2, ymin: 3, xmax: 5, ymax: 5 };
        let s = rect_subregion_stride_calc(&src, &dst).unwrap();
        assert_eq!((s.start, s.span, s.span_len, s.skip), (32, 3, 2, 7));
        assert!(depth_is_filled(DEPTH_MAX, 5));
        assert!(!depth_is_filled(5, DEPTH_MAX));
        assert!(!depth_is_filled(5, 5));
    }
    #[test] fn nearest_keeps_closest() {
        let rect = Rect { xmin: 0, ymin: 0, xmax: 2, ymax: 1 };
        let mut st = PickState::begin(rect, SelectMode::PickNearest, false, false);
        assert!(st.load_id(7, &[10, DEPTH_MAX], false));
        assert!(st.load_id(9, &[4, DEPTH_MAX], false));
        let mut buf = SelectBuffer::default();
        assert_eq!(st.end(&mut buf), 1);
        assert_eq!(buf.hits[0].id, 9);
    }
    #[test] fn all_collects_sorted() {
        let rect = Rect { xmin: 0, ymin: 0, xmax: 1, ymax: 1 };
        let mut st = PickState::begin(rect, SelectMode::PickAll, false, false);
        st.load_id(1, &[30], false); st.load_id(2, &[10], false);
        st.load_id(3, &[DEPTH_MAX], false);
        let mut buf = SelectBuffer::default();
        assert_eq!(st.end(&mut buf), 2);
        assert_eq!(buf.hits[0].id, 2);
    }
}


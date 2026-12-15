//! Selection dispatch: chooses between sample-query, depth-pick and
//! select-next algorithms by mode, manages the selection cache, and
//! provides hit-buffer helpers (nearest hit, removal by id, stride
//! realignment between pick rectangles).
//!
//! Algorithm backends are recorded as actions; hit data is CPU-mirrored.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_select.cc";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: sample-query/depth-pick/select-next backends are recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Invalid, All, PickAll, PickNearest, NearestFirstPass, NearestSecondPass,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAlgo { SampleQuery, DepthPick, SelectNext }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rect {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectResult {
    pub depth_min: u32,
    pub depth_max: u32,
    pub id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Begin { algo: SelectAlgo, mode: SelectMode },
    LoadId { algo: SelectAlgo, id: u32 },
    End { algo: SelectAlgo },
    CacheBegin,
    CacheLoadId,
    CacheEnd,
}

#[derive(Debug, Default)]
pub struct SelectState {
    pub is_active: bool,
    pub mode: SelectMode,
    pub algorithm: Option<SelectAlgo>,
    pub use_cache: bool,
    use_cache_needs_init: bool,
    pub buffer: Vec<SelectResult>,
    pub actions: Vec<Action>,
}
impl Default for SelectMode { fn default() -> Self { Self::Invalid } }

impl SelectState {
    pub fn new() -> Self { Self::default() }
    fn begin_ex(&mut self, rect: Rect, radius: i32, mode: SelectMode,
                old_hits: i32, use_select_next: bool) -> bool {
        if mode == SelectMode::NearestSecondPass && old_hits == -1 {
            return false;
        }
        let _ = (rect, radius);
        self.is_active = true;
        self.mode = mode;
        self.algorithm = Some(if use_select_next {
            SelectAlgo::SelectNext
        } else if matches!(mode, SelectMode::PickAll | SelectMode::PickNearest) {
            SelectAlgo::DepthPick
        } else {
            SelectAlgo::SampleQuery
        });
        if self.use_cache_needs_init {
            self.use_cache_needs_init = false;
            match self.algorithm {
                Some(SelectAlgo::DepthPick) => {
                    self.use_cache = true;
                    self.actions.push(Action::CacheBegin);
                }
                _ => self.use_cache = false,
            }
        }
        self.actions.push(Action::Begin {
            algo: self.algorithm.unwrap(), mode });
        true
    }
    pub fn begin_next(&mut self, rect: Rect, radius: i32, mode: SelectMode,
                      old_hits: i32) -> bool {
        self.begin_ex(rect, radius, mode, old_hits, true)
    }
    pub fn begin(&mut self, rect: Rect, mode: SelectMode, old_hits: i32) -> bool {
        self.begin_ex(rect, 0, mode, old_hits, false)
    }
    pub fn load_id(&mut self, id: u32) -> bool {
        if !self.is_active { return true; }
        match self.algorithm {
            Some(SelectAlgo::SelectNext) | None => false,
            Some(algo) => {
                self.actions.push(Action::LoadId { algo, id });
                true
            }
        }
    }
    pub fn end(&mut self, hits: &[SelectResult]) -> u32 {
        if let Some(algo) = self.algorithm {
            self.actions.push(Action::End { algo });
        }
        self.buffer = hits.to_vec();
        self.is_active = false;
        hits.len() as u32
    }
    pub fn cache_begin(&mut self) {
        if !self.is_active && !self.use_cache_needs_init {
            self.use_cache_needs_init = true;
        }
    }
    pub fn cache_load_id(&mut self) {
        if self.use_cache && self.algorithm == Some(SelectAlgo::DepthPick) {
            self.actions.push(Action::CacheLoadId);
        }
    }
    pub fn cache_end(&mut self) {
        if self.algorithm == Some(SelectAlgo::DepthPick) && self.use_cache {
            self.actions.push(Action::CacheEnd);
        }
        self.use_cache = false;
        self.use_cache_needs_init = false;
    }
    pub fn is_cached(&self) -> bool { self.use_cache }
}

pub fn buffer_depth_id_cmp(a: &SelectResult, b: &SelectResult) -> std::cmp::Ordering {
    a.depth_min.cmp(&b.depth_min).then(a.id.cmp(&b.id))
}
pub fn buffer_near(hits: &[SelectResult]) -> Option<&SelectResult> {
    hits.iter().min_by(|a, b| buffer_depth_id_cmp(a, b))
}
pub fn buffer_remove_by_id(hits: &mut Vec<SelectResult>, select_id: u32) -> u32 {
    let before = hits.len();
    hits.retain(|hit| hit.id != select_id);
    (before - hits.len()) as u32
}
/// Realign a depth/id buffer written with the source rectangle's stride
/// into the destination rectangle, padding rows as needed.
pub fn buffer_stride_realign(src: Rect, dst: Rect, buffer: &mut [u32]) {
    let src_x = src.size_x().max(0) as usize;
    let src_y = src.size_y().max(0) as usize;
    let dst_x = dst.size_x().max(0) as usize;
    let dst_y = dst.size_y().max(0) as usize;
    if src_x == 0 || dst_x == 0 || src_x == dst_x { return; }
    let rows = src_y.min(dst_y);
    let cols = src_x.min(dst_x);
    let mut realigned = vec![0u32; dst_x * dst_y];
    for row in 0..rows {
        for col in 0..cols {
            if let Some(value) = buffer.get(row * src_x + col) {
                realigned[row * dst_x + col] = *value;
            }
        }
    }
    let len = buffer.len().min(realigned.len());
    buffer[..len].copy_from_slice(&realigned[..len]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn algorithm_choice_and_cache() {
        let mut state = SelectState::new();
        state.cache_begin();
        let rect = Rect { xmin: 0, xmax: 10, ymin: 0, ymax: 10 };
        assert!(state.begin(rect, SelectMode::PickNearest, 0));
        assert_eq!(state.algorithm, Some(SelectAlgo::DepthPick));
        assert!(state.is_cached());
        assert!(state.load_id(5));
        let hits = [SelectResult { depth_min: 10, depth_max: 20, id: 5 }];
        assert_eq!(state.end(&hits), 1);
        state.cache_end();
        assert!(!state.is_cached());

        let mut next = SelectState::new();
        assert!(next.begin_next(rect, 3, SelectMode::PickAll, 0));
        assert_eq!(next.algorithm, Some(SelectAlgo::SelectNext));
        assert!(!next.load_id(1));

        let mut second = SelectState::new();
        assert!(!second.begin(rect, SelectMode::NearestSecondPass, -1));
    }
    #[test]
    fn buffer_helpers() {
        let mut hits = vec![
            SelectResult { depth_min: 50, depth_max: 60, id: 1 },
            SelectResult { depth_min: 10, depth_max: 20, id: 2 },
            SelectResult { depth_min: 10, depth_max: 30, id: 3 },
        ];
        assert_eq!(buffer_near(&hits).unwrap().id, 2);
        assert_eq!(buffer_remove_by_id(&mut hits, 2), 1);
        assert_eq!(hits.len(), 2);
        let src = Rect { xmin: 0, xmax: 2, ymin: 0, ymax: 2 };
        let dst = Rect { xmin: 0, xmax: 3, ymin: 0, ymax: 2 };
        let mut buffer = vec![1, 2, 3, 4, 0, 0];
        buffer_stride_realign(src, dst, &mut buffer);
        assert_eq!(buffer, vec![1, 2, 0, 3, 4, 0]);
    }
}

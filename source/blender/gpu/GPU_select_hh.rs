//! Rust port of upstream Blender file `source/blender/gpu/GPU_select.hh`.
//! Upstream commit: 7d892b4e. Selection modes, hit results, nearest-hit and buffer maintenance helpers.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_select.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU picking passes and depth readback omitted; hit processing is CPU";

use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SelectMode {
    #[default]
    Invalid = 0, All = 1, NearestFirstPass = 2, NearestSecondPass = 3,
    PickAll = 4, PickNearest = 5,
}
impl SelectMode {
    pub fn is_nearest(self) -> bool {
        matches!(self, Self::NearestFirstPass | Self::NearestSecondPass
                 | Self::PickNearest)
    }
    pub fn is_pick(self) -> bool {
        matches!(self, Self::PickAll | Self::PickNearest)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectResult {
    pub id: u32,
    pub depth: u32,
}
pub const SELECT_STORAGE_CAPACITY: usize = 2500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
impl RectI {
    pub fn width(self) -> i32 { self.xmax - self.xmin }
    pub fn height(self) -> i32 { self.ymax - self.ymin }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectAction {
    Begin { rect: RectI, mode: SelectMode, old_hits: i32 },
    BeginNext { rect: RectI, radius: i32, mode: SelectMode, old_hits: i32 },
    LoadId(u32),
    Finalize,
    End { hits: u32 },
    CacheBegin,
    CacheLoadId,
    CacheEnd,
}

/// Selection session state over a hit buffer.
#[derive(Clone, Debug, Default)]
pub struct SelectBuffer {
    pub storage: Vec<SelectResult>,
    pub mode: SelectMode,
    pub rect: RectI,
    pub radius: i32,
    pub current_id: u32,
    pub cached: bool,
    pub cache_active: bool,
    pub actions: Vec<SelectAction>,
}
impl SelectBuffer {
    pub fn begin(&mut self, rect: RectI, mode: SelectMode, old_hits: i32) {
        self.rect = rect;
        self.mode = mode;
        self.storage.clear();
        self.actions.push(SelectAction::Begin { rect, mode, old_hits });
    }
    pub fn begin_next(&mut self, rect: RectI, radius: i32, mode: SelectMode,
                      old_hits: i32) {
        self.rect = rect;
        self.radius = radius;
        self.mode = mode;
        self.actions.push(SelectAction::BeginNext { rect, radius, mode, old_hits });
    }
    /// Set the id subsequent drawing reports; false in cache mode where
    /// ids come from the cache instead.
    pub fn load_id(&mut self, id: u32) -> bool {
        if self.cache_active { return false; }
        self.current_id = id;
        self.actions.push(SelectAction::LoadId(id));
        true
    }
    /// Record a hit for the current id (depth readback stand-in).
    pub fn record_hit(&mut self, depth: u32) {
        if self.storage.len() < SELECT_STORAGE_CAPACITY {
            self.storage.push(SelectResult { id: self.current_id, depth });
        }
    }
    pub fn finalize(&mut self) {
        self.actions.push(SelectAction::Finalize);
    }
    /// End the session; returns the hit count.
    pub fn end(&mut self) -> u32 {
        let hits = self.storage.len() as u32;
        self.actions.push(SelectAction::End { hits });
        hits
    }
    pub fn is_cached(&self) -> bool { self.cached }
    pub fn cache_begin(&mut self) {
        self.cache_active = true;
        self.actions.push(SelectAction::CacheBegin);
    }
    pub fn cache_load_id(&mut self) {
        self.actions.push(SelectAction::CacheLoadId);
    }
    pub fn cache_end(&mut self) {
        self.cache_active = false;
        self.cached = true;
        self.actions.push(SelectAction::CacheEnd);
    }
}

/// Nearest hit: smallest depth, ties broken by id for determinism.
pub fn buffer_near(hits: &[SelectResult]) -> Option<SelectResult> {
    hits.iter().copied().min_by(|a, b| depth_id_cmp(a, b))
}
pub fn depth_id_cmp(a: &SelectResult, b: &SelectResult) -> Ordering {
    a.depth.cmp(&b.depth).then_with(|| a.id.cmp(&b.id))
}
/// Remove all hits with `select_id`; returns how many remain.
pub fn buffer_remove_by_id(hits: &mut Vec<SelectResult>, select_id: u32) -> u32 {
    hits.retain(|h| h.id != select_id);
    hits.len() as u32
}
/// Copy a depth/id buffer between rectangles of different stride,
/// realigning rows (zero outside the source).
pub fn buffer_stride_realign(src: RectI, dst: RectI, buf: &mut [u32]) {
    let src_w = src.width().max(0) as usize;
    let dst_w = dst.width().max(0) as usize;
    let rows = (src.height().max(0) as usize).min(dst.height().max(0) as usize);
    let cols = src_w.min(dst_w);
    let original = buf.to_vec();
    for v in buf.iter_mut() { *v = 0; }
    for row in 0..rows {
        for col in 0..cols {
            let s = row * src_w + col;
            let d = row * dst_w + col;
            if let (Some(v), Some(slot)) = (original.get(s), buf.get_mut(d)) {
                *slot = *v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hits() {
        let mut buf = SelectBuffer::default();
        buf.begin(RectI { xmin: 0, ymin: 0, xmax: 10, ymax: 10 },
                  SelectMode::PickNearest, 0);
        assert!(buf.load_id(5));
        buf.record_hit(100);
        assert!(buf.load_id(9));
        buf.record_hit(50);
        buf.finalize();
        assert_eq!(buf.end(), 2);
        assert_eq!(buffer_near(&buf.storage).map(|h| h.id), Some(9));
        assert_eq!(buffer_remove_by_id(&mut buf.storage, 9), 1);
        let mut pixels = vec![1, 2, 3, 4, 0, 0, 0, 0, 0];
        buffer_stride_realign(
            RectI { xmin: 0, ymin: 0, xmax: 2, ymax: 2 },
            RectI { xmin: 0, ymin: 0, xmax: 3, ymax: 2 },
            &mut pixels);
        assert_eq!(pixels, vec![1, 2, 0, 3, 4, 0, 0, 0, 0]);
    }
}

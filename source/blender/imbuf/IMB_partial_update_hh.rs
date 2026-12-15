//! Rust equivalent of upstream `source/blender/imbuf/IMB_partial_update.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_partial_update.hh";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

//! Partial-update tracking: the image is split into 256x256 chunks; changes
//! are organized in globally-numbered changesets so consumers can ask what
//! changed since the changeset they last saw.
use std::sync::atomic::{AtomicI64, Ordering};

pub type ChangesetId = i64;
pub const CHUNK_SIZE: i32 = 256;

static CURRENT_CHANGESET: AtomicI64 = AtomicI64::new(0);
pub fn imb_partial_update_changeset_id_current() -> ChangesetId {
    CURRENT_CHANGESET.load(Ordering::SeqCst)
}
pub fn imb_partial_update_changeset_id_next() -> ChangesetId {
    CURRENT_CHANGESET.fetch_add(1, Ordering::SeqCst) + 1
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
impl RectI {
    pub fn width(&self) -> i32 { (self.xmax - self.xmin).max(0) }
    pub fn height(&self) -> i32 { (self.ymax - self.ymin).max(0) }
    pub fn is_empty(&self) -> bool { self.width() == 0 || self.height() == 0 }
    pub fn intersect(&self, o: &RectI) -> RectI {
        RectI { xmin: self.xmin.max(o.xmin), ymin: self.ymin.max(o.ymin),
                xmax: self.xmax.min(o.xmax), ymax: self.ymax.min(o.ymax) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ChangesKind { #[default] None, Partial, Full, Resized }

/// Changes to a buffer since a given changeset id.
#[derive(Clone, Debug, Default)]
pub struct Changes {
    pub kind: ChangesKind,
    pub buffer_width: i32,
    pub buffer_height: i32,
    pub chunk_x_len: i32,
    pub chunk_y_len: i32,
    pub modified_chunks: Vec<bool>,
}
impl Changes {
    pub fn new(width: i32, height: i32) -> Self {
        let cx = chunk_len(width); let cy = chunk_len(height);
        Self { kind: ChangesKind::None, buffer_width: width, buffer_height: height,
               chunk_x_len: cx, chunk_y_len: cy,
               modified_chunks: vec![false; (cx * cy).max(0) as usize] }
    }
    pub fn set_all_chunks_modified(&mut self) {
        for c in &mut self.modified_chunks { *c = true; }
        if self.kind == ChangesKind::None { self.kind = ChangesKind::Full; }
    }
    pub fn mark_region(&mut self, region: RectI) {
        let bounds = RectI { xmin: 0, ymin: 0, xmax: self.buffer_width, ymax: self.buffer_height };
        let r = region.intersect(&bounds);
        if r.is_empty() { return; }
        let cx0 = r.xmin / CHUNK_SIZE; let cy0 = r.ymin / CHUNK_SIZE;
        let cx1 = (r.xmax - 1) / CHUNK_SIZE; let cy1 = (r.ymax - 1) / CHUNK_SIZE;
        for cy in cy0..=cy1 { for cx in cx0..=cx1 {
            let i = (cy * self.chunk_x_len + cx) as usize;
            if i < self.modified_chunks.len() { self.modified_chunks[i] = true; }
        } }
        if self.kind == ChangesKind::None { self.kind = ChangesKind::Partial; }
    }
    pub fn any_modified(&self) -> bool { self.modified_chunks.iter().any(|c| *c) }
    /// Merged rectangular changed regions: horizontal runs of modified
    /// chunks per chunk-row, clipped to the buffer.
    pub fn modified_regions(&self) -> Vec<RectI> {
        let mut regions = Vec::new();
        for cy in 0..self.chunk_y_len {
            let mut cx = 0;
            while cx < self.chunk_x_len {
                let i = (cy * self.chunk_x_len + cx) as usize;
                if self.modified_chunks.get(i).copied().unwrap_or(false) {
                    let start = cx;
                    while cx < self.chunk_x_len
                        && self.modified_chunks[(cy * self.chunk_x_len + cx) as usize] {
                        cx += 1;
                    }
                    regions.push(RectI {
                        xmin: start * CHUNK_SIZE, ymin: cy * CHUNK_SIZE,
                        xmax: (cx * CHUNK_SIZE).min(self.buffer_width),
                        ymax: ((cy + 1) * CHUNK_SIZE).min(self.buffer_height),
                    });
                } else { cx += 1; }
            }
        }
        regions
    }
}
pub fn chunk_len(size: i32) -> i32 {
    if size <= 0 { 0 } else { (size + CHUNK_SIZE - 1) / CHUNK_SIZE }
}

/// Per-buffer tracker: pending marks plus the changeset they belong to.
#[derive(Clone, Debug)]
pub struct Tracker {
    pub width: i32,
    pub height: i32,
    pending: Changes,
    pub flushed_changeset: ChangesetId,
    pub full_update_changeset: ChangesetId,
    pub dirty: bool,
}
impl Tracker {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height, pending: Changes::new(width, height),
               flushed_changeset: imb_partial_update_changeset_id_current(),
               full_update_changeset: -1, dirty: false }
    }
    pub fn mark_region(&mut self, region: RectI) { self.pending.mark_region(region); }
    pub fn mark_full(&mut self) {
        self.pending.kind = ChangesKind::Full;
        self.pending.set_all_chunks_modified();
        self.full_update_changeset = imb_partial_update_changeset_id_next();
    }
    pub fn mark_dirty(&mut self) { self.dirty = true; }
    pub fn resize(&mut self, width: i32, height: i32) {
        self.width = width; self.height = height;
        self.pending = Changes::new(width, height);
        self.pending.kind = ChangesKind::Resized;
        self.pending.set_all_chunks_modified();
        self.pending.kind = ChangesKind::Resized;
    }
    /// Seal pending marks under a fresh changeset id.
    pub fn flush(&mut self) -> ChangesetId {
        self.flushed_changeset = imb_partial_update_changeset_id_next();
        self.flushed_changeset
    }
    /// Collect changes since `last_changeset_id` (consumes pending marks).
    pub fn collect(&mut self, last_changeset_id: ChangesetId) -> Changes {
        if last_changeset_id >= self.flushed_changeset
            && self.pending.kind == ChangesKind::None {
            return Changes::new(self.width, self.height);
        }
        let mut out = std::mem::replace(&mut self.pending, Changes::new(self.width, self.height));
        if last_changeset_id < self.full_update_changeset
            && out.kind == ChangesKind::Partial {
            out.kind = ChangesKind::Full;
            out.set_all_chunks_modified();
            out.kind = ChangesKind::Full;
        }
        out
    }
    pub fn free(&mut self) {
        self.pending = Changes::new(self.width, self.height);
        self.dirty = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn chunks_and_regions() {
        let mut t = Tracker::new(600, 300);
        t.mark_region(RectI { xmin: 10, ymin: 10, xmax: 300, ymax: 20 });
        let id = t.flush();
        let changes = t.collect(id - 1);
        assert_eq!(changes.kind, ChangesKind::Partial);
        assert_eq!(changes.chunk_x_len, 3);
        let regions = changes.modified_regions();
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].xmax, 512);
        // Nothing new since.
        assert_eq!(t.collect(id).kind, ChangesKind::None);
    }
}

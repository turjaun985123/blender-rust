//! Rust equivalent of upstream `source/blender/imbuf/tests/IMB_partial_update_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_partial_update_test.cc";
pub const ORIGINAL_LINES: u32 = 298;
pub const STATUS: &str = "written";

use std::collections::HashSet;
pub const CHUNK_SIZE: i32 = 256;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rect {
    pub fn new(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> Self {
        Self { xmin, xmax, ymin, ymax } }
    pub fn is_empty(&self) -> bool { self.xmax <= self.xmin || self.ymax <= self.ymin }
    pub fn contains_rect(&self, other: &Rect) -> bool {
        self.xmin <= other.xmin && self.xmax >= other.xmax
            && self.ymin <= other.ymin && self.ymax >= other.ymax
    }
    pub fn intersect(&self, other: &Rect) -> Rect {
        Rect::new(self.xmin.max(other.xmin), self.xmax.min(other.xmax),
                  self.ymin.max(other.ymin), self.ymax.min(other.ymax))
    }
    pub fn union(&self, other: &Rect) -> Rect {
        if self.is_empty() { return *other; }
        if other.is_empty() { return *self; }
        Rect::new(self.xmin.min(other.xmin), self.xmax.max(other.xmax),
                  self.ymin.min(other.ymin), self.ymax.max(other.ymax))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangesKind { None, Partial, Full, Resized }
#[derive(Clone, Debug, PartialEq)]
pub struct Changes { pub kind: ChangesKind, pub regions: Vec<Rect> }
static NEXT_CHANGESET: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);
#[derive(Clone, Debug)]
pub struct ImageBuffer {
    pub width: i32, pub height: i32,
    full_pending: bool,
    resized_pending: bool,
    dirty_chunks: HashSet<(i32, i32)>,
    last_collected: u64,
    created_order: u64,
}
impl ImageBuffer {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height, full_pending: true, resized_pending: false,
               dirty_chunks: HashSet::new(), last_collected: 0,
               created_order: NEXT_CHANGESET.fetch_add(
                   1, std::sync::atomic::Ordering::Relaxed) }
    }
    pub fn flush(&mut self) {
        self.full_pending = false;
        self.resized_pending = false;
        self.dirty_chunks.clear();
    }
    pub fn mark_full(&mut self) { self.full_pending = true; }
    pub fn mark_region(&mut self, region: Rect) {
        let bounds = Rect::new(0, self.width, 0, self.height);
        let clipped = region.intersect(&bounds);
        if clipped.is_empty() { return; }
        let cx0 = clipped.xmin / CHUNK_SIZE;
        let cx1 = (clipped.xmax - 1) / CHUNK_SIZE;
        let cy0 = clipped.ymin / CHUNK_SIZE;
        let cy1 = (clipped.ymax - 1) / CHUNK_SIZE;
        for cy in cy0..=cy1 { for cx in cx0..=cx1 {
            self.dirty_chunks.insert((cx, cy)); } }
    }
    pub fn resize(&mut self, width: i32, height: i32) {
        self.width = width;
        self.height = height;
        self.resized_pending = true;
        self.dirty_chunks.clear();
    }
    pub fn collect(&mut self, _changeset_id: u64) -> Changes {
        if self.resized_pending {
            self.resized_pending = false;
            self.full_pending = false;
            return Changes { kind: ChangesKind::Resized, regions: vec![] };
        }
        if self.full_pending {
            self.full_pending = false;
            self.dirty_chunks.clear();
            return Changes { kind: ChangesKind::Full,
                regions: vec![Rect::new(0, self.width, 0, self.height)] };
        }
        if self.dirty_chunks.is_empty() {
            return Changes { kind: ChangesKind::None, regions: vec![] };
        }
        // Merge dirty chunks into connected regions (by chunk adjacency).
        let mut chunks: Vec<(i32, i32)> = self.dirty_chunks.drain().collect();
        chunks.sort();
        let mut regions: Vec<Rect> = Vec::new();
        let mut used = vec![false; chunks.len()];
        for i in 0..chunks.len() {
            if used[i] { continue; }
            let mut region = chunk_rect(chunks[i], self.width, self.height);
            used[i] = true;
            let mut grew = true;
            while grew {
                grew = false;
                for j in 0..chunks.len() {
                    if used[j] { continue; }
                    let r = chunk_rect(chunks[j], self.width, self.height);
                    if rects_touch(&region, &r) {
                        region = region.union(&r);
                        used[j] = true;
                        grew = true;
                    }
                }
            }
            regions.push(region);
        }
        Changes { kind: ChangesKind::Partial, regions }
    }
}
fn chunk_rect(chunk: (i32, i32), width: i32, height: i32) -> Rect {
    Rect::new(chunk.0 * CHUNK_SIZE, ((chunk.0 + 1) * CHUNK_SIZE).min(width),
              chunk.1 * CHUNK_SIZE, ((chunk.1 + 1) * CHUNK_SIZE).min(height))
}
fn rects_touch(a: &Rect, b: &Rect) -> bool {
    a.xmin <= b.xmax && b.xmin <= a.xmax && a.ymin <= b.ymax && b.ymin <= a.ymax
}
pub fn changeset_id_current() -> u64 {
    NEXT_CHANGESET.load(std::sync::atomic::Ordering::Relaxed) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn initial_full_update() {
        let mut img = ImageBuffer::new(1024, 1024);
        img.flush();
        let id = changeset_id_current();
        img.mark_full();
        assert_eq!(img.collect(id).kind, ChangesKind::Full);
        assert_eq!(img.collect(id).kind, ChangesKind::None);
    }
    #[test] fn mark_single_and_unconnected() {
        let mut img = ImageBuffer::new(1024, 1024);
        assert_eq!(img.collect(0).kind, ChangesKind::Full);
        assert_eq!(img.collect(0).kind, ChangesKind::None);
        let region = Rect::new(10, 40, 20, 50);
        img.mark_region(region);
        let changes = img.collect(0);
        assert_eq!(changes.kind, ChangesKind::Partial);
        assert_eq!(changes.regions.len(), 1);
        assert!(changes.regions[0].contains_rect(&region));
        img.mark_region(Rect::new(10, 40, 20, 50));
        img.mark_region(Rect::new(600, 700, 610, 710));
        let changes = img.collect(0);
        assert_eq!(changes.regions.len(), 2);
    }
    #[test] fn outside_and_inside() {
        let mut img = ImageBuffer::new(1024, 1024);
        img.collect(0);
        img.mark_region(Rect::new(-100, -10, 0, 10));
        img.mark_region(Rect::new(2000, 2100, 0, 10));
        assert_eq!(img.collect(0).kind, ChangesKind::None);
        img.mark_region(Rect::new(0, 1, 0, 1));
        assert_eq!(img.collect(0).kind, ChangesKind::Partial);
        img.mark_region(Rect::new(1023, 1024, 1023, 1024));
        assert_eq!(img.collect(0).kind, ChangesKind::Partial);
    }
    #[test] fn resize_reports_resized() {
        let mut img = ImageBuffer::new(1024, 1024);
        img.collect(0);
        img.resize(512, 512);
        assert_eq!(img.collect(0).kind, ChangesKind::Resized);
        assert_eq!(img.collect(0).kind, ChangesKind::None);
    }
    #[test] fn multiple_chunks_one_region() {
        let mut img = ImageBuffer::new(1024, 1024);
        img.collect(0);
        let region = Rect::new(300, 700, 300, 700);
        img.mark_region(region);
        let changes = img.collect(0);
        assert_eq!(changes.kind, ChangesKind::Partial);
        assert_eq!(changes.regions.len(), 1);
        assert!(changes.regions[0].contains_rect(&region));
    }
}

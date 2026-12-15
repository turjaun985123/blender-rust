//! Conversion of `source/blender/render/intern/tile_highlight.h`:
//! `TilesHighlight`, the thread-safe set of tiles currently rendering,
//! with a lazily rebuilt flat cache for the drawing code.

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/tile_highlight.h";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

impl Rcti {
    pub fn from_xywh(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { xmin: x, xmax: x + w, ymin: y, ymax: y + h }
    }
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn is_empty(&self) -> bool { self.width() <= 0 || self.height() <= 0 }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x < self.xmax && y >= self.ymin && y < self.ymax
    }
}

/// One highlighted tile; equality is purely by rectangle, as upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile { pub rect: Rcti }

impl Tile {
    pub fn from_result_tilerect(tilerect: Rcti) -> Self { Self { rect: tilerect } }
    pub fn from_xywh(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { rect: Rcti::from_xywh(x, y, w, h) }
    }
    pub fn hash_value(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.rect.hash(&mut h);
        h.finish()
    }
}

impl Hash for Tile {
    fn hash<H: Hasher>(&self, state: &mut H) { self.rect.hash(state); }
}

struct Inner { set: HashSet<Tile>, cached: Vec<Rcti>, dirty: bool }

pub struct TilesHighlight { inner: Mutex<Inner> }

impl Default for TilesHighlight { fn default() -> Self { Self::new() } }

impl TilesHighlight {
    pub fn new() -> Self {
        Self { inner: Mutex::new(Inner { set: HashSet::new(), cached: Vec::new(), dirty: false }) }
    }
    pub fn highlight_tile(&self, tile: Tile) {
        let mut i = self.inner.lock().unwrap();
        if i.set.insert(tile) { i.dirty = true; }
    }
    pub fn unhighlight_tile(&self, tile: Tile) {
        let mut i = self.inner.lock().unwrap();
        if i.set.remove(&tile) { i.dirty = true; }
    }
    pub fn highlight_xywh(&self, x: i32, y: i32, w: i32, h: i32) {
        self.highlight_tile(Tile::from_xywh(x, y, w, h));
    }
    pub fn unhighlight_xywh(&self, x: i32, y: i32, w: i32, h: i32) {
        self.unhighlight_tile(Tile::from_xywh(x, y, w, h));
    }
    pub fn clear(&self) {
        let mut i = self.inner.lock().unwrap();
        if !i.set.is_empty() { i.set.clear(); i.dirty = true; }
    }
    pub fn len(&self) -> usize { self.inner.lock().unwrap().set.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn get_all_highlighted_tiles(&self) -> Vec<Rcti> {
        let mut i = self.inner.lock().unwrap();
        if i.dirty {
            i.cached = i.set.iter().map(|t| t.rect).collect();
            i.cached.sort_by_key(|r| (r.ymin, r.xmin, r.ymax, r.xmax));
            i.dirty = false;
        }
        i.cached.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let th = TilesHighlight::new();
        th.highlight_xywh(0, 0, 64, 64);
        th.highlight_xywh(64, 0, 64, 64);
        th.highlight_xywh(0, 0, 64, 64);
        assert_eq!(th.len(), 2);
        th.unhighlight_xywh(0, 0, 64, 64);
        assert_eq!(th.get_all_highlighted_tiles(), vec![Rcti::from_xywh(64, 0, 64, 64)]);
        th.clear();
        assert!(th.is_empty() && th.get_all_highlighted_tiles().is_empty());
    }
    #[test]
    fn hash_and_rect() {
        assert_ne!(Tile::from_xywh(0, 0, 32, 32).hash_value(),
                   Tile::from_xywh(32, 0, 32, 32).hash_value());
        assert!(Rcti::from_xywh(0, 0, 32, 32).contains(31, 31));
        assert!(!Rcti::from_xywh(0, 0, 32, 32).contains(32, 0));
    }
}

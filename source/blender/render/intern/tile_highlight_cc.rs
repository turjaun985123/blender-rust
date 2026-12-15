//! Conversion of `source/blender/render/intern/tile_highlight.cc`:
//! engines mark a tile when work starts and unmark it on merge so the
//! image editor can outline in-progress tiles. Thread-safe throughout;
//! the flat drawing list is cached and rebuilt only after a mutation.

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/tile_highlight.cc";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

impl Rcti {
    pub fn from_xywh(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { xmin: x, xmax: x + w, ymin: y, ymax: y + h }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RenderResult { pub tilerect: Rcti, pub rectx: i32, pub recty: i32 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile { pub rect: Rcti }

impl Tile {
    pub fn from_result(result: &RenderResult) -> Self { Self { rect: result.tilerect } }
    pub fn from_xywh(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { rect: Rcti::from_xywh(x, y, w, h) }
    }
    pub fn hash_value(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.rect.xmin.hash(&mut h);
        self.rect.ymin.hash(&mut h);
        self.rect.xmax.hash(&mut h);
        self.rect.ymax.hash(&mut h);
        h.finish()
    }
}

impl Hash for Tile {
    fn hash<H: Hasher>(&self, state: &mut H) { state.write_u64(self.hash_value()); }
}

struct Inner { highlighted: HashSet<Tile>, cached: Vec<Rcti>, did_change: bool }

pub struct TilesHighlight { inner: Mutex<Inner> }

impl Default for TilesHighlight { fn default() -> Self { Self::new() } }

impl TilesHighlight {
    pub fn new() -> Self {
        Self { inner: Mutex::new(Inner {
            highlighted: HashSet::new(), cached: Vec::new(), did_change: false }) }
    }
    pub fn highlight_tile_for_result(&self, result: &RenderResult) {
        self.highlight_tile(Tile::from_result(result));
    }
    pub fn unhighlight_tile_for_result(&self, result: &RenderResult) {
        self.unhighlight_tile(Tile::from_result(result));
    }
    pub fn highlight_xywh(&self, x: i32, y: i32, w: i32, h: i32) {
        self.highlight_tile(Tile::from_xywh(x, y, w, h));
    }
    pub fn unhighlight_xywh(&self, x: i32, y: i32, w: i32, h: i32) {
        self.unhighlight_tile(Tile::from_xywh(x, y, w, h));
    }
    fn highlight_tile(&self, tile: Tile) {
        let mut i = self.inner.lock().unwrap();
        if i.highlighted.insert(tile) { i.did_change = true; }
    }
    fn unhighlight_tile(&self, tile: Tile) {
        let mut i = self.inner.lock().unwrap();
        if i.highlighted.remove(&tile) { i.did_change = true; }
    }
    pub fn clear(&self) {
        let mut i = self.inner.lock().unwrap();
        if !i.highlighted.is_empty() { i.highlighted.clear(); i.did_change = true; }
    }
    pub fn get_all_highlighted_tiles(&self) -> Vec<Rcti> {
        let mut i = self.inner.lock().unwrap();
        if i.did_change {
            i.cached.clear();
            i.cached.extend(i.highlighted.iter().map(|t| t.rect));
            i.cached.sort_by_key(|r| (r.ymin, r.xmin));
            i.did_change = false;
        }
        i.cached.clone()
    }
    pub fn is_highlighted(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.inner.lock().unwrap().highlighted.contains(&Tile::from_xywh(x, y, w, h))
    }
}

/// Tile rectangles covering an image, edge tiles clipped to bounds.
pub fn tile_grid(rectx: i32, recty: i32, tile_x: i32, tile_y: i32) -> Vec<Rcti> {
    let mut out = Vec::new();
    if rectx <= 0 || recty <= 0 || tile_x <= 0 || tile_y <= 0 { return out; }
    let mut y = 0;
    while y < recty {
        let mut x = 0;
        while x < rectx {
            out.push(Rcti { xmin: x, xmax: (x + tile_x).min(rectx),
                            ymin: y, ymax: (y + tile_y).min(recty) });
            x += tile_x;
        }
        y += tile_y;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn result_based() {
        let th = TilesHighlight::new();
        let rr = RenderResult { tilerect: Rcti::from_xywh(128, 64, 64, 64), rectx: 256, recty: 256 };
        th.highlight_tile_for_result(&rr);
        assert!(th.is_highlighted(128, 64, 64, 64));
        th.unhighlight_tile_for_result(&rr);
        assert!(th.get_all_highlighted_tiles().is_empty());
    }
    #[test]
    fn grid_clips_edges() {
        let tiles = tile_grid(100, 70, 64, 64);
        assert_eq!(tiles.len(), 4);
        assert_eq!(tiles[3], Rcti { xmin: 64, xmax: 100, ymin: 64, ymax: 70 });
        assert!(tile_grid(0, 10, 64, 64).is_empty());
    }
    #[test]
    fn cache_refreshes() {
        let th = TilesHighlight::new();
        th.highlight_xywh(0, 64, 64, 64);
        th.highlight_xywh(0, 0, 64, 64);
        assert_eq!(th.get_all_highlighted_tiles()[0].ymin, 0);
        th.clear();
        assert!(th.get_all_highlighted_tiles().is_empty());
    }
}

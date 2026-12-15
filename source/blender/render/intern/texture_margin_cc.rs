//! Conversion of `source/blender/render/intern/texture_margin.cc`:
//! texture margin generation. After baking, texels outside UV islands are
//! filled by dilating island colours outward so mip filtering does not
//! bleed background into the surface. Upstream runs a Dijkstra expansion
//! from island edge pixels; the same multi-source Dijkstra (8-connected,
//! Euclidean step costs) is implemented here, including the
//! adjacent-faces variant that seeds from a mask of neighbouring islands.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/texture_margin.cc";
pub const ORIGINAL_LINES: u32 = 609;
pub const STATUS: &str =
    "written-partial: adjacent-face seeding takes a mask stand-in for mesh faces";

#[derive(Clone, Debug)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub pixels: Vec<f32>,
    /// Per-texel "inside a UV island" mask.
    pub mask: Vec<bool>,
}

impl ImBuf {
    pub fn new(width: i32, height: i32, channels: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width, height, channels,
               pixels: vec![0.0; n * channels.max(1) as usize],
               mask: vec![false; n] }
    }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn set_pixel(&mut self, x: i32, y: i32, rgba: [f32; 4]) {
        let i = self.index(x, y) * self.channels as usize;
        for c in 0..(self.channels as usize).min(4) {
            self.pixels[i + c] = rgba[c];
        }
        let m = self.index(x, y);
        self.mask[m] = true;
    }
    pub fn pixel(&self, x: i32, y: i32) -> [f32; 4] {
        let i = self.index(x, y) * self.channels as usize;
        let mut out = [0.0; 4];
        for c in 0..(self.channels as usize).min(4) {
            out[c] = self.pixels[i + c];
        }
        out
    }
}

/// Priority-queue entry ordered by distance (min-heap via reversed Ord).
#[derive(Clone, Copy, PartialEq)]
struct DijkstraActivePixel {
    distance: f32,
    x: i32,
    y: i32,
    source_x: i32,
    source_y: i32,
}

impl Eq for DijkstraActivePixel {}
impl Ord for DijkstraActivePixel {
    fn cmp(&self, other: &Self) -> Ordering {
        other.distance.partial_cmp(&self.distance).unwrap_or(Ordering::Equal)
    }
}
impl PartialOrd for DijkstraActivePixel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

/// The margin map: for each texel, the island texel it inherits from and
/// the Dijkstra distance to it.
pub struct TextureMarginMap {
    pub width: i32,
    pub height: i32,
    pub source: Vec<Option<(i32, i32)>>,
    pub distance: Vec<f32>,
}

impl TextureMarginMap {
    /// Multi-source Dijkstra seeded from every masked (island) texel,
    /// expanding up to `margin` pixels beyond the islands.
    pub fn generate(ibuf: &ImBuf, margin: i32) -> Self {
        Self::generate_seeded(ibuf, &ibuf.mask, margin)
    }

    pub fn generate_seeded(ibuf: &ImBuf, seeds: &[bool], margin: i32) -> Self {
        let (w, h) = (ibuf.width, ibuf.height);
        let n = (w.max(0) * h.max(0)) as usize;
        let mut map = Self {
            width: w, height: h,
            source: vec![None; n],
            distance: vec![f32::INFINITY; n],
        };
        if w <= 0 || h <= 0 || margin < 0 { return map; }
        let mut heap = BinaryHeap::new();
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if seeds.get(i).copied().unwrap_or(false) {
                    map.distance[i] = 0.0;
                    map.source[i] = Some((x, y));
                    heap.push(DijkstraActivePixel {
                        distance: 0.0, x, y, source_x: x, source_y: y });
                }
            }
        }
        let limit = margin as f32;
        while let Some(active) = heap.pop() {
            let i = (active.y * w + active.x) as usize;
            if active.distance > map.distance[i] + f32::EPSILON { continue; }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 { continue; }
                    let (nx, ny) = (active.x + dx, active.y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
                    let step = if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1.0 };
                    let nd = active.distance + step;
                    if nd > limit + 0.5 { continue; }
                    let ni = (ny * w + nx) as usize;
                    if nd < map.distance[ni] - f32::EPSILON {
                        map.distance[ni] = nd;
                        map.source[ni] = Some((active.source_x, active.source_y));
                        heap.push(DijkstraActivePixel {
                            distance: nd, x: nx, y: ny,
                            source_x: active.source_x, source_y: active.source_y });
                    }
                }
            }
        }
        map
    }

    pub fn covered_count(&self) -> usize {
        self.source.iter().filter(|s| s.is_some()).count()
    }
}

/// `generate_margin`: fill unmasked texels within `margin` of an island
/// with the colour of their nearest island texel. Returns texels filled.
pub fn generate_margin(ibuf: &mut ImBuf, margin: i32) -> usize {
    let map = TextureMarginMap::generate(ibuf, margin);
    apply_margin_map(ibuf, &map)
}

fn apply_margin_map(ibuf: &mut ImBuf, map: &TextureMarginMap) -> usize {
    let original = ibuf.pixels.clone();
    let channels = ibuf.channels as usize;
    let mut filled = 0;
    for y in 0..ibuf.height {
        for x in 0..ibuf.width {
            let i = (y * ibuf.width + x) as usize;
            if ibuf.mask[i] { continue; }
            if let Some((sx, sy)) = map.source[i] {
                let src = (sy * ibuf.width + sx) as usize * channels;
                let dst = i * channels;
                ibuf.pixels[dst..dst + channels]
                    .copy_from_slice(&original[src..src + channels]);
                filled += 1;
            }
        }
    }
    filled
}

/// `RE_generate_texturemargin_adjacentfaces`: margin seeded only from
/// texels belonging to faces adjacent to other islands (the seed mask),
/// so dilation does not cross into unrelated UV space. Island texels
/// themselves are never overwritten.
pub fn re_generate_texturemargin_adjacentfaces(
    ibuf: &mut ImBuf, adjacent_seed_mask: &[bool], margin: i32,
) -> usize {
    // Seeds must be island texels; intersect with the island mask.
    let seeds: Vec<bool> = ibuf.mask.iter().enumerate()
        .map(|(i, m)| *m && adjacent_seed_mask.get(i).copied().unwrap_or(false))
        .collect();
    let map = TextureMarginMap::generate_seeded(ibuf, &seeds, margin);
    apply_margin_map(ibuf, &map)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island_image() -> ImBuf {
        let mut img = ImBuf::new(9, 9, 4);
        // 3x3 red island in the centre.
        for y in 3..6 {
            for x in 3..6 {
                img.set_pixel(x, y, [1.0, 0.0, 0.0, 1.0]);
            }
        }
        img
    }

    #[test]
    fn margin_dilates_island_colour() {
        let mut img = island_image();
        let filled = generate_margin(&mut img, 2);
        assert!(filled > 0);
        assert_eq!(img.pixel(2, 4)[0], 1.0); // 1 px left of island
        assert_eq!(img.pixel(1, 4)[0], 1.0); // 2 px left
        assert_eq!(img.pixel(0, 4)[0], 0.0); // beyond margin
        assert_eq!(img.pixel(4, 4)[0], 1.0); // island untouched
    }

    #[test]
    fn nearest_source_wins_between_islands() {
        let mut img = ImBuf::new(11, 3, 4);
        img.set_pixel(0, 1, [1.0, 0.0, 0.0, 1.0]);
        img.set_pixel(10, 1, [0.0, 0.0, 1.0, 1.0]);
        generate_margin(&mut img, 16);
        assert_eq!(img.pixel(4, 1)[0], 1.0); // closer to red
        assert_eq!(img.pixel(6, 1)[2], 1.0); // closer to blue
    }

    #[test]
    fn adjacent_seed_restriction() {
        let mut img = island_image();
        // Seed only the left column of the island.
        let mut seeds = vec![false; 81];
        for y in 3..6 { seeds[(y * 9 + 3) as usize] = true; }
        re_generate_texturemargin_adjacentfaces(&mut img, &seeds, 2);
        assert_eq!(img.pixel(1, 4)[0], 1.0); // left side filled
        assert_eq!(img.pixel(7, 4)[0], 0.0); // right side beyond seeded reach
    }

    #[test]
    fn empty_mask_fills_nothing() {
        let mut img = ImBuf::new(4, 4, 4);
        assert_eq!(generate_margin(&mut img, 4), 0);
    }
}

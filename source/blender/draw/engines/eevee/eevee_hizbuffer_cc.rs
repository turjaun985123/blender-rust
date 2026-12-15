//! Rust mirror of `source/blender/draw/engines/eevee/eevee_hizbuffer.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_hizbuffer.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 133;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU compute update/debug draw omitted; CPU mip-chain reduction mirrored";

/// One mip level of CPU depth data (row-major).
#[derive(Debug, Clone, PartialEq)]
pub struct DepthLevel { pub extent: [usize; 2], pub data: Vec<f32> }
impl DepthLevel {
    pub fn new(extent: [usize; 2], fill: f32) -> Self {
        Self { extent, data: vec![fill; extent[0] * extent[1]] }
    }
    pub fn at(&self, x: usize, y: usize) -> f32 {
        let x = x.min(self.extent[0].saturating_sub(1));
        let y = y.min(self.extent[1].saturating_sub(1));
        self.data[y * self.extent[0] + x]
    }
}

/// Reduce one level by 2x2 max (conservative depth for occlusion:
/// the farthest sample wins, so HiZ never culls visible geometry).
pub fn downsample_max(src: &DepthLevel) -> DepthLevel {
    let extent = [(src.extent[0] / 2).max(1), (src.extent[1] / 2).max(1)];
    let mut out = DepthLevel::new(extent, 0.0);
    for y in 0..extent[1] {
        for x in 0..extent[0] {
            let mut m = f32::NEG_INFINITY;
            for dy in 0..2 { for dx in 0..2 {
                m = m.max(src.at(x * 2 + dx, y * 2 + dy));
            } }
            out.data[y * extent[0] + x] = m;
        }
    }
    out
}

/// Full chain from a padded base level down to 1x1, as dispatched by
/// the update pass (one dispatch per level, or per layer variant).
pub fn build_mip_chain(base: DepthLevel) -> Vec<DepthLevel> {
    let mut chain = vec![base];
    while chain.last().map(|l| l.extent) != Some([1, 1]) {
        let next = downsample_max(chain.last().unwrap());
        chain.push(next);
        if chain.len() > 32 { break; }
    }
    chain
}

/// Conservative visibility test: an occludee whose nearest depth is
/// behind the HiZ max depth over its screen footprint is occluded.
pub fn is_occluded(chain: &[DepthLevel], footprint_px: [usize; 4], nearest_depth: f32) -> bool {
    if chain.is_empty() { return false; }
    let w = footprint_px[2].saturating_sub(footprint_px[0]).max(1);
    let h = footprint_px[3].saturating_sub(footprint_px[1]).max(1);
    // Pick the level where the footprint covers roughly one texel.
    let level = (usize::BITS - w.max(h).leading_zeros()).saturating_sub(1) as usize;
    let lvl = &chain[level.min(chain.len() - 1)];
    let scale = 1usize << level.min(chain.len() - 1);
    let x = footprint_px[0] / scale;
    let y = footprint_px[1] / scale;
    nearest_depth > lvl.at(x, y)
}

/// Debug-draw descriptor: which mip/layer the debug pass visualizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DebugDraw { pub mip_level: u32, pub layer: u32 }
pub fn debug_draw(mip_level: u32, layer: u32, max_mip: u32) -> DebugDraw {
    DebugDraw { mip_level: mip_level.min(max_mip), layer }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain_and_occlusion() {
        let mut base = DepthLevel::new([4, 4], 0.5);
        base.data[0] = 0.9;
        let chain = build_mip_chain(base);
        assert_eq!(chain.len(), 3);
        assert_eq!(chain[2].data[0], 0.9); // max propagates
        assert!(is_occluded(&chain, [0, 0, 4, 4], 0.95));
        assert!(!is_occluded(&chain, [0, 0, 4, 4], 0.8));
    }
}

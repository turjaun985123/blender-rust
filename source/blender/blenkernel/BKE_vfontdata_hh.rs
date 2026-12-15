//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_vfontdata.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Vector-font glyph data (outlines as nurbs, metrics). Omissions:
//! FreeType parsing; metrics defaults and copy/lookup ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_vfontdata.hh";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug)]
pub struct VFontDataMetrics { pub scale: f32, pub em_ratio: f32, pub ascend_ratio: f32 }
impl VFontDataMetrics {
    pub fn defaults() -> Self { Self { scale: 1.0, em_ratio: 1.0, ascend_ratio: 0.8 } }
}
impl Default for VFontDataMetrics { fn default() -> Self { Self::defaults() } }
#[derive(Clone, Debug, Default)]
pub struct VChar {
    pub nurbs: Vec<Vec<[f32; 3]>>, pub width: f32,
    pub bounds: [f32; 4], // xmin, xmax, ymin, ymax
}
impl VChar {
    pub fn copy(&self) -> Self { self.clone() }
    pub fn is_empty(&self) -> bool { self.nurbs.is_empty() }
}
#[derive(Clone, Debug, Default)]
pub struct VFontData {
    pub characters: HashMap<u32, VChar>, pub name: String,
    pub metrics: VFontDataMetrics,
}
impl VFontData {
    pub fn copy(&self) -> Self { self.clone() }
    pub fn char_get(&self, character: u32) -> Option<&VChar> {
        self.characters.get(&character)
    }
    pub fn char_ensure(&mut self, character: u32) -> &mut VChar {
        self.characters.entry(character).or_default()
    }
    /// Advance width scaled by font size, falling back to em width.
    pub fn advance(&self, character: u32, font_size: f32) -> f32 {
        let w = self.char_get(character).map(|c| c.width).unwrap_or(self.metrics.em_ratio);
        w * font_size * self.metrics.scale
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn metrics_and_chars() {
        let mut d = VFontData { name: "Bfont".into(), ..Default::default() };
        d.char_ensure('A' as u32).width = 0.7;
        assert!((d.advance('A' as u32, 10.0) - 7.0).abs() < 1e-6);
        assert_eq!(d.copy().name, "Bfont");
    }
}

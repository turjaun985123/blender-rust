//! Output-driver declarations: tile exchange with Blender's render result.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/output_driver.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: Blender RenderEngine/RenderResult are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }
impl Int2 { pub fn new(x: i32, y: i32) -> Self { Self { x, y } } }

#[derive(Clone, Debug, PartialEq)]
pub struct RenderPass {
    pub name: String,
    pub channels: i32,
    pub rectx: i32,
    pub recty: i32,
    pub float_data: Option<Vec<f32>>,
}

impl RenderPass {
    pub fn pixel_count(&self) -> usize {
        (self.channels.max(0) as usize)
            .saturating_mul(self.rectx.max(0) as usize)
            .saturating_mul(self.recty.max(0) as usize)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tile {
    pub offset: Int2,
    pub size: Int2,
    pub full_size: Int2,
    pub layer: String,
    pub view: String,
    pub passes: Vec<(String, i32, Vec<f32>)>,
}

impl Tile {
    pub fn set_pass_pixels(&mut self, name: &str, channels: i32, pixels: &[f32]) {
        if let Some(p) = self.passes.iter_mut().find(|p| p.0 == name) {
            p.1 = channels; p.2 = pixels.to_vec();
        } else {
            self.passes.push((name.to_string(), channels, pixels.to_vec()));
        }
    }
    pub fn get_pass_pixels(&self, name: &str, _channels: i32, out: &mut [f32]) -> bool {
        let Some(p) = self.passes.iter().find(|p| p.0 == name) else { return false };
        let n = out.len().min(p.2.len());
        out[..n].copy_from_slice(&p.2[..n]);
        true
    }
}

/// Stand-in engine: preview flag, result layers, tile highlight.
#[derive(Clone, Debug, Default)]
pub struct RenderEngine {
    pub is_preview: bool,
    pub layers: Vec<Vec<RenderPass>>,
    pub highlight: Option<(i32, i32, i32, i32)>,
    pub result_open: bool,
    pub last_end_changed: bool,
    /// When true, begin_result fails (zero-size intersection upstream).
    pub begin_result_fails: bool,
}

pub trait OutputDriver {
    fn write_render_tile(&mut self, tile: &Tile);
    fn update_render_tile(&mut self, tile: &Tile) -> bool;
    fn read_render_tile(&mut self, tile: &mut Tile) -> bool;
}

#[derive(Debug)]
pub struct BlenderOutputDriver { pub engine: RenderEngine }
impl BlenderOutputDriver {
    pub fn new(engine: RenderEngine) -> Self { Self { engine } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pass_roundtrip() {
        let mut t = Tile::default();
        t.set_pass_pixels("Combined", 4, &[1.0,2.0,3.0,4.0]);
        let mut out = [0.0f32; 4];
        assert!(t.get_pass_pixels("Combined", 4, &mut out));
        assert_eq!(out, [1.0,2.0,3.0,4.0]);
        assert!(!t.get_pass_pixels("Depth", 1, &mut out));
    }
}

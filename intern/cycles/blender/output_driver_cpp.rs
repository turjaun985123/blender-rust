//! Tile exchange with Blender's render result: reading existing passes
//! (for resumable renders), highlighting the tile being rendered, and
//! writing finished pass pixels back.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/output_driver.cpp";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written-partial: RE_engine result API is a stand-in engine";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

#[derive(Clone, Debug, PartialEq)]
pub struct RenderPass {
    pub name: String,
    pub channels: i32,
    pub rectx: i32,
    pub recty: i32,
    pub float_data: Option<Vec<f32>>,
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
    pub fn get_pass_pixels(&self, name: &str, out: &mut [f32]) -> bool {
        let Some(p) = self.passes.iter().find(|p| p.0 == name) else { return false };
        let n = out.len().min(p.2.len());
        out[..n].copy_from_slice(&p.2[..n]);
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderEngine {
    pub is_preview: bool,
    pub layers: Vec<Vec<RenderPass>>,
    pub highlight: Option<(i32, i32, i32, i32)>,
    pub begin_result_fails: bool,
    pub last_end_changed: bool,
}

impl RenderEngine {
    /// Begin-result fails on a zero-size intersection upstream.
    fn begin_result(&self, tile: &Tile) -> bool {
        !self.begin_result_fails && tile.size.x > 0 && tile.size.y > 0
    }
}

pub struct BlenderOutputDriver {
    pub engine: RenderEngine,
}

impl BlenderOutputDriver {
    pub fn new(engine: RenderEngine) -> Self { Self { engine } }

    pub fn read_render_tile(&mut self, tile: &mut Tile) -> bool {
        if !self.engine.begin_result(tile) {
            return false;
        }
        // Layer missing when disabled in the UI.
        let Some(passes) = self.engine.layers.first().cloned() else {
            return false;
        };
        for pass in &passes {
            match &pass.float_data {
                Some(rect) => tile.set_pass_pixels(&pass.name, pass.channels, rect),
                None => {
                    let zeros = vec![0.0f32;
                        (pass.channels.max(0) as usize)
                            .saturating_mul(pass.rectx.max(0) as usize)
                            .saturating_mul(pass.recty.max(0) as usize)];
                    tile.set_pass_pixels(&pass.name, pass.channels, &zeros);
                }
            }
        }
        self.engine.last_end_changed = false;
        true
    }

    pub fn update_render_tile(&mut self, tile: &Tile) -> bool {
        // Preview renders write immediately so the result updates quickly;
        // otherwise the display driver handles it and we only highlight.
        if self.engine.is_preview {
            self.write_render_tile(tile);
            return true;
        }
        if tile.size != tile.full_size {
            self.engine.highlight =
                Some((tile.offset.x, tile.offset.y, tile.size.x, tile.size.y));
        } else {
            self.engine.highlight = None;
        }
        false
    }

    pub fn write_render_tile(&mut self, tile: &Tile) {
        self.engine.highlight = None;
        if !self.engine.begin_result(tile) {
            return;
        }
        if self.engine.layers.is_empty() {
            return;
        }
        // Upstream staging buffer is always 4 channels per pixel.
        let mut pixels = vec![0.0f32;
            (tile.size.x.max(0) as usize).saturating_mul(tile.size.y.max(0) as usize) * 4];
        for pass in &mut self.engine.layers[0] {
            if !tile.get_pass_pixels(&pass.name, &mut pixels) {
                pixels.iter_mut().for_each(|p| *p = 0.0);
            }
            if let Some(rect) = &mut pass.float_data {
                let n = rect.len().min(pixels.len());
                rect[..n].copy_from_slice(&pixels[..n]);
            }
        }
        self.engine.last_end_changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn driver(preview: bool) -> BlenderOutputDriver {
        BlenderOutputDriver::new(RenderEngine {
            is_preview: preview,
            layers: vec![vec![
                RenderPass { name: "Combined".into(), channels: 4, rectx: 2, recty: 1,
                    float_data: Some(vec![0.0; 8]) },
                RenderPass { name: "Depth".into(), channels: 1, rectx: 2, recty: 1,
                    float_data: None },
            ]],
            ..Default::default()
        })
    }
    fn tile() -> Tile {
        Tile { offset: Int2 { x: 0, y: 0 }, size: Int2 { x: 2, y: 1 },
            full_size: Int2 { x: 4, y: 4 }, ..Default::default() }
    }
    #[test]
    fn read_write_highlight() {
        let mut d = driver(false);
        let mut t = tile();
        assert!(d.read_render_tile(&mut t));
        assert_eq!(t.passes.len(), 2);
        assert_eq!(t.passes[1].2, vec![0.0, 0.0]); // missing buffer -> zeros
        assert!(!d.update_render_tile(&t));
        assert_eq!(d.engine.highlight, Some((0, 0, 2, 1)));
        t.set_pass_pixels("Combined", 4, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        d.write_render_tile(&t);
        assert_eq!(d.engine.highlight, None);
        assert_eq!(d.engine.layers[0][0].float_data.as_ref().unwrap()[7], 8.0);
        assert!(d.engine.last_end_changed);
    }
    #[test]
    fn preview_writes_and_empty_layer_fails() {
        let mut d = driver(true);
        assert!(d.update_render_tile(&tile()));
        let mut empty = BlenderOutputDriver::new(RenderEngine::default());
        assert!(!empty.read_render_tile(&mut tile()));
    }
}

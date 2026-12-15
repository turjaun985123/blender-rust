//! OpenImageIO output driver declaration for the standalone app.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/oiio_output_driver.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

/// One render tile as handed to an output driver.
#[derive(Clone, Debug, Default)]
pub struct Tile {
    pub size: Int2,
    pub full_size: Int2,
    /// Pass name -> RGBA float pixels, bottom-up, `size.x * size.y * 4`.
    pub passes: Vec<(String, Vec<f32>)>,
}

impl Tile {
    pub fn get_pass_pixels(&self, pass: &str, channels: usize) -> Option<Vec<f32>> {
        let (_, pixels) = self.passes.iter().find(|(name, _)| name == pass)?;
        if channels == 4 { return Some(pixels.clone()); }
        let mut out = Vec::new();
        for px in pixels.chunks_exact(4) {
            out.extend_from_slice(&px[..channels.min(4)]);
        }
        Some(out)
    }
}

pub trait OutputDriver {
    fn write_render_tile(&mut self, tile: &Tile);
}

pub type LogFunction = Box<dyn FnMut(&str)>;

/// Writes the finished render to `filepath` via OpenImageIO (stand-in
/// in the `.cpp` mirror); only the named pass is written.
pub struct OiioOutputDriver {
    pub filepath: String,
    pub pass: String,
    pub log: LogFunction,
}

impl OiioOutputDriver {
    pub fn new(filepath: impl Into<String>, pass: impl Into<String>,
               log: LogFunction) -> Self {
        Self { filepath: filepath.into(), pass: pass.into(), log }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_pass_extraction() {
        let tile = Tile { size: Int2 { x: 1, y: 1 }, full_size: Int2 { x: 1, y: 1 },
            passes: vec![("combined".into(), vec![1.0, 0.5, 0.25, 1.0])] };
        assert_eq!(tile.get_pass_pixels("combined", 3).unwrap(), vec![1.0, 0.5, 0.25]);
        assert!(tile.get_pass_pixels("depth", 4).is_none());
    }
}

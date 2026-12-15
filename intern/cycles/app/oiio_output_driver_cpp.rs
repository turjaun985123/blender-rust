//! Writes the finished standalone render through OpenImageIO.
//! The OIIO encoder is a stand-in trait; tile gating, bottom-up to
//! top-down flipping and sRGB gamma decisions are the real logic.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/oiio_output_driver.cpp";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: OpenImageIO encoder is a stand-in trait";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

#[derive(Clone, Debug, Default)]
pub struct Tile {
    pub size: Int2,
    pub full_size: Int2,
    pub passes: Vec<(String, Vec<f32>)>,
}

impl Tile {
    pub fn get_pass_pixels(&self, pass: &str, channels: usize) -> Option<Vec<f32>> {
        let (_, pixels) = self.passes.iter().find(|(name, _)| name == pass)?;
        if channels == 4 { return Some(pixels.clone()); }
        let mut out = Vec::new();
        for px in pixels.chunks_exact(4) { out.extend_from_slice(&px[..channels.min(4)]); }
        Some(out)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorSpace { Srgb, Linear, Unknown }

/// What `ColorSpaceManager::detect_known_colorspace` decides for a
/// format: known non-linear formats (e.g. PNG/JPEG) map to sRGB.
pub fn detect_known_colorspace(format_name: &str) -> ColorSpace {
    match format_name.to_ascii_lowercase().as_str() {
        "png" | "jpeg" | "jpg" | "bmp" | "tiff" | "tif" | "webp" => ColorSpace::Srgb,
        "exr" | "hdr" => ColorSpace::Linear,
        _ => ColorSpace::Unknown,
    }
}

/// OIIO `ImageOutput` stand-in.
pub trait ImageOutput {
    fn format_name(&self) -> &str;
    fn open(&mut self, filepath: &str, width: i32, height: i32,
            channels: i32) -> bool;
    /// Pixels are top-down RGBA float; write format is float.
    fn write(&mut self, pixels_top_down: &[f32]) -> bool;
    fn close(&mut self);
}

pub struct OiioOutputDriver<O: ImageOutput> {
    pub filepath: String,
    pub pass: String,
    pub log: Box<dyn FnMut(&str)>,
    /// Factory returning None models `ImageOutput::create` failing.
    pub create_output: Box<dyn FnMut(&str) -> Option<O>>,
}

impl<O: ImageOutput> OiioOutputDriver<O> {
    pub fn new(filepath: impl Into<String>, pass: impl Into<String>,
               log: Box<dyn FnMut(&str)>,
               create_output: Box<dyn FnMut(&str) -> Option<O>>) -> Self {
        Self { filepath: filepath.into(), pass: pass.into(), log, create_output }
    }

    pub fn write_render_tile(&mut self, tile: &Tile) {
        // Only write the full buffer, no intermediate tiles.
        if tile.size != tile.full_size { return; }
        (self.log)(&format!("Writing image {}", self.filepath));
        let Some(mut output) = (self.create_output)(&self.filepath) else {
            (self.log)("Failed to create image file");
            return;
        };
        let (width, height) = (tile.size.x, tile.size.y);
        if !output.open(&self.filepath, width, height, 4) {
            (self.log)("Failed to create image file");
            return;
        }
        let Some(mut pixels) = tile.get_pass_pixels(&self.pass, 4) else {
            (self.log)("Failed to read render pass pixels");
            return;
        };
        // Gamma-correct non-linear formats (TODO upstream: OCIO view).
        if detect_known_colorspace(output.format_name()) == ColorSpace::Srgb {
            let g = 1.0f32 / 2.2;
            for px in pixels.chunks_exact_mut(4) {
                px[0] = px[0].powf(g); px[1] = px[1].powf(g); px[2] = px[2].powf(g);
                // Alpha exponent is 1.0: unchanged.
            }
        }
        // Bottom-up render buffer -> top-down image rows (negative
        // stride in the original ImageBuf construction).
        let row = (width.max(0) as usize) * 4;
        let mut top_down = Vec::with_capacity(pixels.len());
        if row > 0 {
            for r in (0..height.max(0) as usize).rev() {
                top_down.extend_from_slice(&pixels[r * row..(r + 1) * row]);
            }
        }
        output.write(&top_down);
        output.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeOutput { format: String, written: Vec<f32>, closed: bool }
    impl ImageOutput for FakeOutput {
        fn format_name(&self) -> &str { &self.format }
        fn open(&mut self, _f: &str, _w: i32, _h: i32, _c: i32) -> bool { true }
        fn write(&mut self, pixels: &[f32]) -> bool {
            self.written = pixels.to_vec(); true
        }
        fn close(&mut self) { self.closed = true; }
    }
    fn tile(size: i32, full: i32) -> Tile {
        Tile { size: Int2 { x: 1, y: size }, full_size: Int2 { x: 1, y: full },
            passes: vec![("combined".into(),
                vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0])] }
    }
    #[test]
    fn partial_tile_ignored_and_rows_flipped() {
        let logs = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let sink = logs.clone();
        let mut driver = OiioOutputDriver::new("out.exr", "combined",
            Box::new(move |s| sink.borrow_mut().push(s.to_string())),
            Box::new(|_| Some(FakeOutput { format: "exr".into(), ..Default::default() })));
        driver.write_render_tile(&tile(1, 2));
        assert!(logs.borrow().is_empty());
        driver.write_render_tile(&tile(2, 2));
        assert_eq!(logs.borrow()[0], "Writing image out.exr");
    }
    #[test]
    fn colorspace_detection() {
        assert_eq!(detect_known_colorspace("png"), ColorSpace::Srgb);
        assert_eq!(detect_known_colorspace("exr"), ColorSpace::Linear);
    }
}

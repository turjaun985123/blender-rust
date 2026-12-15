//! Rust equivalent of upstream `intern/cycles/session/output_driver.h`.
//! Host-implemented interface for render-buffer tiles.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/output_driver.h";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }
impl Int2 { pub fn new(x: i32, y: i32) -> Self { Self { x, y } } }
pub struct OutputTile<'a> {
    pub offset: Int2, pub size: Int2, pub full_size: Int2,
    pub layer: String, pub view: String,
    pub get_pass_pixels: &'a dyn Fn(&str, usize, &mut [f32]) -> bool,
    pub set_pass_pixels: &'a dyn Fn(&str, usize, &[f32]) -> bool,
}
impl OutputTile<'_> {
    pub fn num_pixels(&self) -> usize { (self.size.x.max(0) * self.size.y.max(0)) as usize }
    pub fn get_pass(&self, name: &str, channels: usize) -> Option<Vec<f32>> {
        let mut buf = vec![0.0; self.num_pixels() * channels];
        if (self.get_pass_pixels)(name, channels, &mut buf) { Some(buf) } else { None }
    }
}
pub trait OutputDriver {
    fn write_render_tile(&mut self, tile: &OutputTile<'_>);
    fn update_render_tile(&mut self, _tile: &OutputTile<'_>) -> bool { false }
    fn read_render_tile(&mut self, _tile: &OutputTile<'_>) -> bool { false }
}
#[derive(Default)]
pub struct MemoryOutputDriver { pub written: Vec<(Int2, Int2, String, String)> }
impl OutputDriver for MemoryOutputDriver {
    fn write_render_tile(&mut self, tile: &OutputTile<'_>) {
        self.written.push((tile.offset, tile.size, tile.layer.clone(), tile.view.clone()));
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tile_and_driver() {
        let get = |_: &str, _: usize, buf: &mut [f32]| { buf.fill(1.0); true };
        let set = |_: &str, _: usize, _: &[f32]| true;
        let tile = OutputTile { offset: Int2::new(0,0), size: Int2::new(2,2),
            full_size: Int2::new(4,4), layer: "ViewLayer".into(), view: String::new(),
            get_pass_pixels: &get, set_pass_pixels: &set };
        assert_eq!(tile.get_pass("Combined", 4).unwrap().len(), 16);
        let mut d = MemoryOutputDriver::default();
        d.write_render_tile(&tile); assert_eq!(d.written.len(), 1);
        assert!(!d.update_render_tile(&tile));
    }
}

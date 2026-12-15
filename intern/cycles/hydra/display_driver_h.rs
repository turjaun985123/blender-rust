//! Rust port of `intern/cycles/hydra/display_driver.h`: declaration of the
//! Hydra display driver that presents Cycles half-float tiles through an
//! Hgi texture backed by a GL pixel buffer.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/display_driver.h";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written-partial: Hgi/GL handles and the Cycles DisplayDriver base are stand-ins";

/// Pixel format the driver presents (Cycles display path is half4 only).
pub const DISPLAY_FORMAT: &str = "Float16Vec4";
pub const BYTES_PER_PIXEL: usize = 8; // half4

/// State the header declares, grouped as in the original class.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HdCyclesDisplayDriver {
    pub has_session: bool,
    pub has_hgi: bool,
    pub texture_width: u32,
    pub texture_height: u32,
    pub has_texture: bool,
    pub gl_pbo_id: u32,
    pub pbo_size: (i32, i32),
    pub need_update: bool,
    pub need_zero: bool,
    pub need_recreate_interop: bool,
    pub has_render_sync: bool,
    pub has_upload_sync: bool,
    pub gl_context_created: bool, // Windows-only in the original
}
impl HdCyclesDisplayDriver {
    pub fn new(has_session: bool, has_hgi: bool) -> Self {
        Self { has_session, has_hgi, ..Self::default() }
    }
    /// Bytes the PBO must hold for the current size.
    pub fn pbo_bytes(&self) -> usize {
        (self.pbo_size.0.max(0) as usize) * (self.pbo_size.1.max(0) as usize) * BYTES_PER_PIXEL
    }
    pub fn texture_matches(&self, width: u32, height: u32) -> bool {
        self.has_texture && self.texture_width == width && self.texture_height == height
    }
    pub fn zero(&mut self) { self.need_zero = true; }
    /// Interface surface from the header, as names for descriptor use.
    pub fn interface() -> &'static [&'static str] {
        &["next_tile_begin", "update_begin", "update_end", "flush", "map_texture_buffer",
          "unmap_texture_buffer", "graphics_interop_get_device",
          "graphics_interop_update_buffer", "graphics_interop_activate",
          "graphics_interop_deactivate", "zero", "draw"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pbo_sizing_and_zero_flag() {
        let mut d = HdCyclesDisplayDriver::new(true, true);
        d.pbo_size = (4, 2);
        assert_eq!(d.pbo_bytes(), 64);
        d.zero();
        assert!(d.need_zero);
        assert_eq!(HdCyclesDisplayDriver::interface().len(), 12);
    }
}

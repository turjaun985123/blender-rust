//! Rust port of `intern/cycles/hydra/display_driver.cpp`: presenting Cycles
//! half-float display tiles through a GL pixel-buffer into an Hgi texture.
//! GL/Hgi calls become recorded state transitions over stand-in handles.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/display_driver.cpp";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written-partial: OpenGL/WGL context, Hgi texture and fence sync objects are stand-ins";

pub const BYTES_PER_PIXEL: usize = 8; // half4
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayParams { pub full_size: Int2, pub size: Int2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteropDevice { OpenGl }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawOutcome { Drawn, NoBuffer, SizeMismatch, ResourceUnused, TextureUnavailable, NoUpdate }

#[derive(Clone, Debug, Default)]
pub struct HdCyclesDisplayDriver {
    pub has_session: bool,
    pub has_hgi: bool,
    pub windows: bool, // WGL context path only exists on Windows
    pub texture: Option<(u32, u32)>,
    pub gl_pbo_id: u32,
    pub pbo_size: Int2,
    pub need_update: bool,
    pub need_zero: bool,
    pub interop_buffer_bytes: usize,
    pub render_sync: bool,
    pub upload_sync: bool,
    pub gl_context: bool,
    pub context_current: bool,
    pub mutex_locked: bool,
    pub mapped: Vec<u16>, // half4 texels as raw half bits
    pub resource_set: bool,
    pub log: Vec<&'static str>,
}
impl HdCyclesDisplayDriver {
    pub fn new(has_session: bool, has_hgi: bool, windows: bool) -> Self {
        Self { has_session, has_hgi, windows, ..Self::default() }
    }
    pub fn dispose(&mut self) {
        if self.texture.take().is_some() { self.log.push("destroy_texture"); }
        if self.gl_pbo_id != 0 { self.gl_pbo_id = 0; self.log.push("delete_pbo"); }
        self.gl_context_dispose();
    }
    pub fn gl_context_create(&mut self) {
        if self.windows && !self.gl_context {
            // Hidden window + shared WGL context in the original.
            self.gl_context = true;
            self.log.push("wgl_create_shared_context");
        }
        if self.gl_pbo_id == 0 {
            self.gl_pbo_id = 1;
            self.interop_buffer_bytes = 0; // interop buffer cleared with new PBO
            self.log.push("gen_pbo");
        }
    }
    /// Enabling only succeeds on the Windows/WGL path; elsewhere the driver
    /// quietly refuses, which disables the whole display path.
    pub fn gl_context_enable(&mut self) -> bool {
        if !self.windows || !self.gl_context { return false; }
        self.mutex_locked = true;
        self.context_current = true;
        true
    }
    pub fn gl_context_disable(&mut self) {
        if self.windows {
            self.context_current = false;
            self.mutex_locked = false;
        }
    }
    pub fn gl_context_dispose(&mut self) {
        if self.windows && self.gl_context {
            self.gl_context = false;
            self.log.push("wgl_delete_context");
        }
    }
    pub fn next_tile_begin(&mut self) {}

    pub fn update_begin(&mut self, params: DisplayParams) -> bool {
        if !self.gl_context_enable() { return false; }
        if self.render_sync { self.log.push("wait_render_sync"); }
        if self.pbo_size != params.full_size {
            self.pbo_size = params.full_size;
            self.mapped = vec![0; self.pbo_texels() * 4];
            self.interop_buffer_bytes = 0;
            self.log.push("resize_pbo");
        }
        self.need_update = true;
        true
    }
    pub fn update_end(&mut self) {
        self.upload_sync = true; // fence after upload
        self.log.push("fence_upload");
        self.gl_context_disable();
    }
    pub fn flush(&mut self) {
        self.gl_context_enable();
        if self.upload_sync { self.log.push("wait_upload_sync"); }
        if self.render_sync { self.log.push("wait_render_sync"); }
        self.gl_context_disable();
    }
    fn pbo_texels(&self) -> usize {
        (self.pbo_size.x.max(0) as usize) * (self.pbo_size.y.max(0) as usize)
    }
    /// Map the PBO for writing; a pending zero request memsets it first.
    pub fn map_texture_buffer(&mut self) -> &mut [u16] {
        if self.need_zero {
            for v in &mut self.mapped { *v = 0; }
            self.need_zero = false;
        }
        &mut self.mapped
    }
    pub fn unmap_texture_buffer(&mut self) { self.log.push("unmap_pbo"); }
    pub fn graphics_interop_get_device(&self) -> InteropDevice { InteropDevice::OpenGl }
    pub fn graphics_interop_update_buffer(&mut self) {
        if self.interop_buffer_bytes == 0 {
            self.interop_buffer_bytes = self.pbo_texels() * BYTES_PER_PIXEL;
        }
        if self.need_zero {
            for v in &mut self.mapped { *v = 0; }
            self.need_zero = false;
        }
    }
    pub fn graphics_interop_activate(&mut self) { self.gl_context_enable(); }
    pub fn graphics_interop_deactivate(&mut self) { self.gl_context_disable(); }
    pub fn zero(&mut self) { self.need_zero = true; }

    /// Copy the PBO into the display AOV texture, recreating it on resize.
    pub fn draw(&mut self, params: DisplayParams, buffer: Option<(u32, u32)>,
                resource_used: bool, format_is_half4: bool) -> DrawOutcome {
        let Some((bw, bh)) = buffer else { return DrawOutcome::NoBuffer };
        if bw != params.size.x.max(0) as u32 || bh != params.size.y.max(0) as u32 {
            return DrawOutcome::SizeMismatch;
        }
        if !resource_used { return DrawOutcome::ResourceUnused; }
        self.gl_context_create();
        debug_assert!(format_is_half4);
        if self.texture != Some((bw, bh)) {
            self.texture = Some((bw, bh));
            self.resource_set = true; // render buffer now holds the texture
            self.log.push("create_texture");
        }
        if !self.need_update || self.pbo_size != params.size {
            return DrawOutcome::NoUpdate;
        }
        if self.upload_sync { self.log.push("wait_upload_sync"); }
        self.log.push("tex_sub_image_from_pbo");
        self.render_sync = true;
        self.need_update = false;
        DrawOutcome::Drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn non_windows_driver_refuses_updates() {
        let mut d = HdCyclesDisplayDriver::new(true, true, false);
        let p = DisplayParams { full_size: Int2 { x: 4, y: 4 }, size: Int2 { x: 4, y: 4 } };
        assert!(!d.update_begin(p));
    }
    #[test]
    fn windows_flow_draws_once_per_update() {
        let mut d = HdCyclesDisplayDriver::new(true, true, true);
        d.gl_context_create();
        let p = DisplayParams { full_size: Int2 { x: 2, y: 2 }, size: Int2 { x: 2, y: 2 } };
        assert!(d.update_begin(p));
        d.zero();
        assert!(d.map_texture_buffer().iter().all(|&v| v == 0));
        d.update_end();
        assert_eq!(d.draw(p, Some((2, 2)), true, true), DrawOutcome::Drawn);
        assert_eq!(d.draw(p, Some((2, 2)), true, true), DrawOutcome::NoUpdate);
        assert_eq!(d.draw(p, None, true, true), DrawOutcome::NoBuffer);
    }
}

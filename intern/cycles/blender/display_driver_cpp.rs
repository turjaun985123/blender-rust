//! Viewport display driver: tile textures/PBOs, fence synchronization
//! between render and draw, graphics-interop sharing, and the final
//! zoomed blit of finished tiles. GPU objects are stand-in handles with
//! the same lifetime rules (recreate on size change, destroy on teardown).

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/display_driver.cpp";
pub const ORIGINAL_LINES: u32 = 921;
pub const STATUS: &str = "written-partial: Blender GPU texture/PBO/shader/context/fence APIs are stand-in handles; no real GL/Vulkan/Metal calls";

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DisplayParams {
    pub offset: Int2,
    pub size: Int2,
    pub full_size: Int2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend { OpenGl, Vulkan, Metal, Other }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsInteropType { None, OpenGl, Vulkan, Metal }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphicsInteropDevice {
    pub device_type: GraphicsInteropType,
    pub uuid: Vec<u8>,
}
impl Default for GraphicsInteropType {
    fn default() -> Self { Self::None }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphicsInteropBuffer {
    pub device_type: GraphicsInteropType,
    pub handle: u64,
    pub size: usize,
}
impl GraphicsInteropBuffer {
    pub fn is_empty(&self) -> bool { self.handle == 0 }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn assign(&mut self, t: GraphicsInteropType, handle: u64, size: usize) {
        self.device_type = t; self.handle = handle; self.size = size;
    }
}

/// Display-space shader stand-in with cached attribute locations.
#[derive(Clone, Debug)]
pub struct BlenderDisplayShader {
    pub bound: bool,
    pub program: Option<u64>,
    pub position_attribute_location: i32,
    pub tex_coord_attribute_location: i32,
}
impl BlenderDisplayShader {
    pub fn create() -> Self {
        Self { bound: false, program: Some(1),
            position_attribute_location: 0, tex_coord_attribute_location: 1 }
    }
    pub fn bind(&mut self, _width: i32, _height: i32) -> Option<u64> {
        self.bound = true;
        self.program
    }
    pub fn unbind(&mut self) { self.bound = false; }
    pub fn get_position_attrib_location(&self) -> i32 { self.position_attribute_location }
    pub fn get_tex_coord_attrib_location(&self) -> i32 { self.tex_coord_attribute_location }
}

static NEXT_HANDLE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
fn next_handle() -> u64 { NEXT_HANDLE.fetch_add(1, Ordering::SeqCst) }

#[derive(Clone, Debug, Default)]
pub struct DisplayGpuTexture {
    pub handle: Option<u64>,
    pub width: i32,
    pub height: i32,
    pub linear_filter: bool,
}
impl DisplayGpuTexture {
    pub fn gpu_resources_ensure(&mut self, width: i32, height: i32) -> bool {
        if self.handle.is_some() && (self.width != width || self.height != height) {
            self.gpu_resources_destroy();
        }
        if self.handle.is_none() {
            if width <= 0 || height <= 0 {
                return false;
            }
            self.handle = Some(next_handle());
            self.width = width;
            self.height = height;
            self.linear_filter = false; // nearest until draw decides
        }
        true
    }
    pub fn gpu_resources_destroy(&mut self) {
        self.handle = None;
        self.width = 0;
        self.height = 0;
    }
    pub fn reset(&mut self) { self.gpu_resources_destroy(); }
}

#[derive(Clone, Debug, Default)]
pub struct DisplayGpuPixelBuffer {
    pub handle: Option<u64>,
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u16>, // half4 staging
}
impl DisplayGpuPixelBuffer {
    fn required_size(width: i32, height: i32) -> usize {
        (width.max(0) as usize).saturating_mul(height.max(0) as usize) * 4
    }
    pub fn gpu_resources_ensure(&mut self, width: i32, height: i32,
                                recreated: &mut bool) -> bool {
        let required = Self::required_size(width, height);
        if self.handle.is_some() && self.pixels.len() < required {
            self.gpu_resources_destroy();
        }
        if self.handle.is_none() {
            if required == 0 {
                return false;
            }
            self.handle = Some(next_handle());
            self.pixels = vec![0; required];
            *recreated = true;
        }
        self.width = width;
        self.height = height;
        true
    }
    pub fn gpu_resources_destroy(&mut self) {
        self.handle = None;
        self.width = 0;
        self.height = 0;
        self.pixels.clear();
    }
    pub fn reset(&mut self) { self.gpu_resources_destroy(); }
}

#[derive(Clone, Debug, Default)]
pub struct DrawTile {
    pub texture: DisplayGpuTexture,
    pub params: DisplayParams,
}
impl DrawTile {
    pub fn gpu_resources_destroy(&mut self) { self.texture.gpu_resources_destroy(); }
    pub fn ready_to_draw(&self) -> bool { self.texture.handle.is_some() }
}

#[derive(Clone, Debug, Default)]
pub struct DrawTileAndPbo {
    pub tile: DrawTile,
    pub buffer_object: DisplayGpuPixelBuffer,
    pub need_update_texture_pixels: bool,
}
impl DrawTileAndPbo {
    pub fn gpu_resources_destroy(&mut self) {
        self.tile.gpu_resources_destroy();
        self.buffer_object.gpu_resources_destroy();
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tiles {
    pub current_tile: DrawTileAndPbo,
    pub finished_tiles: Vec<DrawTile>,
}
impl Tiles {
    pub fn gl_resources_destroy_and_clear(&mut self) {
        self.current_tile.gpu_resources_destroy();
        for tile in &mut self.finished_tiles {
            tile.gpu_resources_destroy();
        }
        self.finished_tiles.clear();
    }
}

/// What a draw call would issue, recorded for inspection.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawRecord {
    pub params: DisplayParams,
    pub linear_filter: bool,
}

pub struct BlenderDisplayDriver {
    pub background: bool,
    pub backend: GpuBackend,
    pub device_uuid: Vec<u8>,
    pub need_zero: AtomicBool,
    pub display_shader: BlenderDisplayShader,
    pub tiles: Tiles,
    pub zoom: [f32; 2],
    pub update_pending: Mutex<bool>,
    pub has_update_cond: Condvar,
    pub graphics_interop_buffer: GraphicsInteropBuffer,
    pub gpu_context_created: bool,
    pub gpu_context_enabled: bool,
    pub gpu_context_locked: bool,
    pub gpu_resources_created: bool,
    pub upload_fence_signalled: bool,
    pub render_fence_signalled: bool,
    pub texture_pixels_uploaded: usize,
    pub drawn: Vec<DrawRecord>,
    pub flushed: bool,
}

impl BlenderDisplayDriver {
    pub fn new(background: bool, backend: GpuBackend, device_uuid: Vec<u8>) -> Self {
        let mut driver = Self {
            background, backend, device_uuid,
            need_zero: AtomicBool::new(true),
            display_shader: BlenderDisplayShader::create(),
            tiles: Tiles::default(), zoom: [1.0, 1.0],
            update_pending: Mutex::new(true), has_update_cond: Condvar::new(),
            graphics_interop_buffer: GraphicsInteropBuffer::default(),
            gpu_context_created: false, gpu_context_enabled: false,
            gpu_context_locked: false, gpu_resources_created: false,
            upload_fence_signalled: false, render_fence_signalled: false,
            texture_pixels_uploaded: 0, drawn: Vec::new(), flushed: false,
        };
        driver.gpu_context_create();
        driver
    }

    pub fn reset(&self) {
        *self.update_pending.lock().unwrap() = true;
    }

    /// Move the just-finished current tile into the finished list.
    pub fn next_tile_begin(&mut self) {
        if !self.tiles.current_tile.tile.ready_to_draw() {
            return;
        }
        debug_assert!(!self.need_zero.load(Ordering::SeqCst));
        debug_assert!(!self.tiles.current_tile.need_update_texture_pixels);
        let finished = std::mem::take(&mut self.tiles.current_tile.tile);
        self.tiles.finished_tiles.push(finished);
    }

    pub fn update_begin(&mut self, params: &DisplayParams,
                        texture_width: i32, texture_height: i32) -> bool {
        if !self.gpu_context_enable() {
            return false;
        }
        // Wait for previous upload/render fences before reusing buffers.
        self.upload_fence_signalled = false;
        self.render_fence_signalled = false;
        if self.need_zero.load(Ordering::SeqCst) {
            self.tiles.gl_resources_destroy_and_clear();
            self.need_zero.store(false, Ordering::SeqCst);
        }
        // PBO is kept at full-frame size so interop need not be recreated
        // when only the resolution divider changes.
        let buffer_width = params.full_size.x.max(texture_width);
        let buffer_height = params.full_size.y.max(texture_height);
        let mut interop_recreated = false;
        let ok = self.tiles.current_tile.buffer_object
                .gpu_resources_ensure(buffer_width, buffer_height, &mut interop_recreated)
            && self.tiles.current_tile.tile.texture
                .gpu_resources_ensure(texture_width, texture_height);
        if !ok {
            self.graphics_interop_buffer.clear();
            self.tiles.current_tile.gpu_resources_destroy();
            self.gpu_context_disable();
            return false;
        }
        if interop_recreated {
            self.graphics_interop_buffer.clear();
        }
        self.tiles.current_tile.tile.params = *params;
        true
    }

    fn update_tile_texture_pixels(&mut self) {
        if self.tiles.current_tile.buffer_object.handle.is_some()
            && self.tiles.current_tile.tile.texture.handle.is_some()
        {
            self.texture_pixels_uploaded += 1;
        }
    }

    pub fn update_end(&mut self) {
        // On macOS there is no interop and a single viewport tile, so the
        // texture upload is deferred to draw time; elsewhere upload now.
        if self.backend == GpuBackend::Metal {
            self.tiles.current_tile.need_update_texture_pixels = true;
        } else {
            self.update_tile_texture_pixels();
        }
        self.upload_fence_signalled = true;
        self.gpu_context_disable();
        *self.update_pending.lock().unwrap() = false;
        self.has_update_cond.notify_all();
    }

    pub fn map_texture_buffer(&mut self) -> Option<&mut [u16]> {
        // Interop may switch on/off between updates; drop the shared
        // buffer before mapping so it is re-created against the PBO.
        self.graphics_interop_buffer.clear();
        if self.tiles.current_tile.buffer_object.handle.is_none() {
            return None;
        }
        Some(&mut self.tiles.current_tile.buffer_object.pixels)
    }

    pub fn unmap_texture_buffer(&mut self) {
        // Stand-in: unmapping is a no-op once the slice borrow ends.
    }

    pub fn graphics_interop_get_device(&self) -> GraphicsInteropDevice {
        let device_type = match self.backend {
            GpuBackend::OpenGl => GraphicsInteropType::OpenGl,
            GpuBackend::Vulkan => GraphicsInteropType::Vulkan,
            GpuBackend::Metal => GraphicsInteropType::Metal,
            GpuBackend::Other => GraphicsInteropType::None,
        };
        GraphicsInteropDevice { device_type, uuid: self.device_uuid.clone() }
    }

    pub fn graphics_interop_update_buffer(&mut self) {
        if !self.graphics_interop_buffer.is_empty() {
            return;
        }
        let Some(handle) = self.tiles.current_tile.buffer_object.handle else {
            return;
        };
        let size = self.tiles.current_tile.buffer_object.pixels.len() * 2;
        let device_type = self.graphics_interop_get_device().device_type;
        self.graphics_interop_buffer.assign(device_type, handle, size);
    }

    pub fn graphics_interop_activate(&mut self) { self.gpu_context_enable(); }
    pub fn graphics_interop_deactivate(&mut self) { self.gpu_context_disable(); }

    pub fn zero(&self) { self.need_zero.store(true, Ordering::SeqCst); }
    pub fn set_zoom(&mut self, zoom_x: f32, zoom_y: f32) {
        self.zoom = [zoom_x, zoom_y];
    }

    fn draw_tile(&mut self, tile: &DrawTile) {
        if !tile.ready_to_draw() {
            return;
        }
        let zoomed_width = tile.params.size.x as f32 * self.zoom[0];
        let zoomed_height = tile.params.size.y as f32 * self.zoom[1];
        // Linear filtering when scaling, nearest at exact 1:1.
        let linear = tile.texture.width != tile.params.size.x
            || tile.texture.height != tile.params.size.y
            || zoomed_width - tile.params.size.x as f32 > -0.5
            || zoomed_height - tile.params.size.y as f32 > -0.5;
        self.drawn.push(DrawRecord { params: tile.params, linear_filter: linear });
    }

    pub fn flush(&mut self) {
        if !self.gpu_context_enable() {
            return;
        }
        self.upload_fence_signalled = false;
        self.render_fence_signalled = false;
        self.flushed = true;
        self.gpu_context_disable();
    }

    pub fn draw(&mut self, _params: &DisplayParams) {
        // After a reset, briefly wait for the first update to land.
        {
            let pending = self.update_pending.lock().unwrap();
            if *pending {
                let _ = self.has_update_cond
                    .wait_timeout(pending, Duration::from_millis(33)).unwrap();
            }
        }
        self.gpu_context_lock();
        if self.need_zero.load(Ordering::SeqCst) {
            self.gpu_context_unlock();
            return; // equivalent of drawing an all-zero texture
        }
        self.upload_fence_signalled = false;
        let width = self.tiles.current_tile.tile.params.full_size.x;
        let height = self.tiles.current_tile.tile.params.full_size.y;
        self.display_shader.bind(width, height);
        if self.tiles.current_tile.need_update_texture_pixels {
            self.update_tile_texture_pixels();
            self.tiles.current_tile.need_update_texture_pixels = false;
        }
        let current = self.tiles.current_tile.tile.clone();
        self.draw_tile(&current);
        let finished = self.tiles.finished_tiles.clone();
        for tile in &finished {
            self.draw_tile(tile);
        }
        self.display_shader.unbind();
        self.render_fence_signalled = true;
        self.gpu_context_unlock();
    }

    pub fn gpu_context_create(&mut self) {
        self.gpu_context_created = true;
        self.gpu_resources_created = self.gpu_resources_create();
    }
    pub fn gpu_context_enable(&mut self) -> bool {
        if !self.gpu_context_created {
            return false;
        }
        self.gpu_context_enabled = true;
        true
    }
    pub fn gpu_context_disable(&mut self) { self.gpu_context_enabled = false; }
    pub fn gpu_context_destroy(&mut self) {
        self.gpu_resources_destroy();
        self.gpu_context_created = false;
        self.gpu_context_enabled = false;
    }
    pub fn gpu_context_lock(&mut self) { self.gpu_context_locked = true; }
    pub fn gpu_context_unlock(&mut self) { self.gpu_context_locked = false; }
    pub fn gpu_resources_create(&mut self) -> bool { true }
    pub fn gpu_resources_destroy(&mut self) {
        self.tiles.gl_resources_destroy_and_clear();
        self.gpu_resources_created = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> DisplayParams {
        DisplayParams { offset: Int2 { x: 0, y: 0 },
            size: Int2 { x: 64, y: 64 }, full_size: Int2 { x: 64, y: 64 } }
    }
    #[test]
    fn update_draw_cycle() {
        let mut d = BlenderDisplayDriver::new(false, GpuBackend::OpenGl, vec![1, 2, 3]);
        assert_eq!(d.graphics_interop_get_device().device_type, GraphicsInteropType::OpenGl);
        assert!(d.update_begin(&params(), 64, 64));
        assert!(d.map_texture_buffer().is_some());
        d.graphics_interop_update_buffer();
        assert!(!d.graphics_interop_buffer.is_empty());
        d.update_end();
        assert_eq!(d.texture_pixels_uploaded, 1);
        d.draw(&params());
        assert_eq!(d.drawn.len(), 1);
        d.next_tile_begin();
        assert_eq!(d.tiles.finished_tiles.len(), 1);
        d.zero();
        d.draw(&params());
        assert_eq!(d.drawn.len(), 1); // zeroed: nothing drawn
        d.flush();
        assert!(d.flushed);
    }
    #[test]
    fn metal_defers_upload() {
        let mut d = BlenderDisplayDriver::new(false, GpuBackend::Metal, vec![]);
        assert!(d.update_begin(&params(), 64, 64));
        d.update_end();
        assert_eq!(d.texture_pixels_uploaded, 0);
        d.draw(&params());
        assert_eq!(d.texture_pixels_uploaded, 1);
    }
}

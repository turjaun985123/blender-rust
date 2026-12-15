//! Display-driver declarations: viewport tile textures, display shader,
//! GPU context/fence handling and graphics-interop buffer sharing.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/display_driver.h";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: Blender GPU context/shader/fence are stand-ins";

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};

pub const POSITION_ATTRIBUTE_NAME: &str = "pos";
pub const TEX_COORD_ATTRIBUTE_NAME: &str = "texCoord";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayParams {
    pub offset: Int2,
    pub size: Int2,
    pub full_size: Int2,
}

impl Default for DisplayParams {
    fn default() -> Self {
        Self { offset: Int2::default(), size: Int2::default(), full_size: Int2::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsInteropType { None, OpenGl, Vulkan, Metal }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphicsInteropDevice {
    pub device_type: Option<GraphicsInteropType>,
    pub uuid: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphicsInteropBuffer {
    pub device_type: Option<GraphicsInteropType>,
    pub handle: u64,
    pub size: usize,
}

impl GraphicsInteropBuffer {
    pub fn is_empty(&self) -> bool { self.handle == 0 }
    pub fn clear(&mut self) {
        self.device_type = None;
        self.handle = 0;
        self.size = 0;
    }
    pub fn assign(&mut self, device_type: GraphicsInteropType, handle: u64, size: usize) {
        self.device_type = Some(device_type);
        self.handle = handle;
        self.size = size;
    }
}

/// Stand-in GPU shader program with cached attribute locations.
#[derive(Clone, Debug)]
pub struct DisplayShader {
    pub bound: bool,
    pub position_attribute_location: i32,
    pub tex_coord_attribute_location: i32,
    pub program: Option<u64>,
}

impl Default for DisplayShader {
    fn default() -> Self {
        Self { bound: false, position_attribute_location: -1,
            tex_coord_attribute_location: -1, program: None }
    }
}

impl DisplayShader {
    /// Create the shader suitable for the engine/scene: upstream always
    /// builds the display-space (color-managed) variant.
    pub fn create() -> Self {
        Self { program: Some(1), position_attribute_location: 0,
            tex_coord_attribute_location: 1, bound: false }
    }
    pub fn bind(&mut self, _width: i32, _height: i32) -> Option<u64> {
        self.bound = true;
        self.program
    }
    pub fn unbind(&mut self) { self.bound = false; }
    pub fn get_position_attrib_location(&self) -> i32 {
        self.position_attribute_location
    }
    pub fn get_tex_coord_attrib_location(&self) -> i32 {
        self.tex_coord_attribute_location
    }
}

#[derive(Debug)]
pub struct BlenderDisplayDriver {
    pub background: bool,
    pub need_zero: AtomicBool,
    pub display_shader: DisplayShader,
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
}

impl BlenderDisplayDriver {
    pub fn new(background: bool) -> Self {
        Self { background, need_zero: AtomicBool::new(true),
            display_shader: DisplayShader::create(), zoom: [1.0, 1.0],
            update_pending: Mutex::new(true), has_update_cond: Condvar::new(),
            graphics_interop_buffer: GraphicsInteropBuffer::default(),
            gpu_context_created: false, gpu_context_enabled: false,
            gpu_context_locked: false, gpu_resources_created: false,
            upload_fence_signalled: false, render_fence_signalled: false }
    }
    pub fn set_zoom(&mut self, zoom_x: f32, zoom_y: f32) {
        self.zoom = [zoom_x, zoom_y];
    }
    pub fn zero(&self) { self.need_zero.store(true, Ordering::SeqCst); }
    pub fn needs_zero(&self) -> bool { self.need_zero.load(Ordering::SeqCst) }
}

pub trait DisplayDriver {
    fn graphics_interop_activate(&mut self);
    fn graphics_interop_deactivate(&mut self);
    fn zero(&mut self);
    fn reset(&mut self);
    fn next_tile_begin(&mut self);
    fn update_begin(&mut self, params: &DisplayParams, texture_width: i32,
                    texture_height: i32) -> bool;
    fn update_end(&mut self);
    fn unmap_texture_buffer(&mut self);
    fn graphics_interop_update_buffer(&mut self);
    fn draw(&mut self, params: &DisplayParams);
    fn flush(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_and_zoom() {
        let mut driver = BlenderDisplayDriver::new(false);
        assert!(driver.needs_zero());
        driver.set_zoom(2.0, 0.5);
        assert_eq!(driver.zoom, [2.0, 0.5]);
        assert_eq!(driver.display_shader.bind(64, 64), Some(1));
        assert_eq!(driver.display_shader.get_position_attrib_location(), 0);
        driver.display_shader.unbind();
        assert!(!driver.display_shader.bound);
    }
}

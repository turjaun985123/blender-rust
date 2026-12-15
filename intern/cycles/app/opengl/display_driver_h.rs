//! OpenGL display driver state for the standalone GUI.
//! Context enable/disable callbacks let the render thread use the
//! GL context independently of the main thread.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/opengl/display_driver.h";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

/// `DisplayDriver::Params` subset used by this driver.
#[derive(Clone, Copy, Debug, Default)]
pub struct DisplayParams {
    pub size: Int2,
    pub full_size: Int2,
    pub full_offset: Int2,
}

#[derive(Clone, Debug, Default)]
pub struct TextureState {
    /// Creation attempted (success or failure): avoids retrying every
    /// frame on GPU/context misconfiguration.
    pub creation_attempted: bool,
    pub is_created: bool,
    pub gl_id: u32,
    pub gl_pbo_id: u32,
    /// New data written to the PBO; texture may need resize + upload.
    pub need_update: bool,
    /// Texture content to be filled with zeroes.
    pub need_zero: bool,
    pub width: i32,
    pub height: i32,
    pub buffer_width: i32,
    pub buffer_height: i32,
}

impl TextureState {
    pub fn new() -> Self { Self { need_zero: true, ..Default::default() } }
    pub fn pbo_size_bytes(&self) -> usize {
        // sizeof(half4) = 8 bytes per pixel.
        (self.buffer_width.max(0) as usize)
            * (self.buffer_height.max(0) as usize) * 8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsInteropDeviceType { None, OpenGl, Cuda, Hip, Metal, OneApi }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphicsInteropDevice {
    pub device_type: GraphicsInteropDeviceType,
}

/// Graphics-interop buffer wrapping the PBO.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphicsInteropBuffer {
    pub device_type: Option<GraphicsInteropDeviceType>,
    pub gl_pbo_id: u32,
    pub size_bytes: usize,
    pub zeroed: bool,
}

impl GraphicsInteropBuffer {
    pub fn is_empty(&self) -> bool { self.device_type.is_none() }
    pub fn assign(&mut self, device_type: GraphicsInteropDeviceType,
                  gl_pbo_id: u32, size_bytes: usize) {
        self.device_type = Some(device_type);
        self.gl_pbo_id = gl_pbo_id;
        self.size_bytes = size_bytes;
        self.zeroed = false;
    }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn zero(&mut self) { self.zeroed = true; }
}

pub struct OpenGlDisplayDriver {
    pub texture: TextureState,
    pub gl_draw_resource_creation_attempted: bool,
    pub gl_draw_resources_created: bool,
    pub vertex_buffer: u32,
    pub gl_render_sync: usize,
    pub gl_upload_sync: usize,
    pub zoom: Float2,
    pub graphics_interop_buffer: GraphicsInteropBuffer,
    pub gl_context_enable: Box<dyn FnMut() -> bool>,
    pub gl_context_disable: Box<dyn FnMut()>,
}

impl OpenGlDisplayDriver {
    pub fn new(gl_context_enable: Box<dyn FnMut() -> bool>,
               gl_context_disable: Box<dyn FnMut()>) -> Self {
        Self {
            texture: TextureState::new(),
            gl_draw_resource_creation_attempted: false,
            gl_draw_resources_created: false,
            vertex_buffer: 0,
            gl_render_sync: 0,
            gl_upload_sync: 0,
            zoom: Float2 { x: 1.0, y: 1.0 },
            graphics_interop_buffer: GraphicsInteropBuffer::default(),
            gl_context_enable, gl_context_disable,
        }
    }
    pub fn set_zoom(&mut self, zoom_x: f32, zoom_y: f32) {
        self.zoom = Float2 { x: zoom_x, y: zoom_y };
    }
    pub fn zero(&mut self) { self.texture.need_zero = true; }
    pub fn graphics_interop_get_device(&self) -> GraphicsInteropDevice {
        GraphicsInteropDevice { device_type: GraphicsInteropDeviceType::OpenGl }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let mut driver = OpenGlDisplayDriver::new(
            Box::new(|| true), Box::new(|| {}));
        assert!(driver.texture.need_zero);
        assert_eq!(driver.zoom, Float2 { x: 1.0, y: 1.0 });
        driver.set_zoom(2.0, 0.5);
        assert_eq!(driver.zoom.x, 2.0);
        assert_eq!(driver.graphics_interop_get_device().device_type,
            GraphicsInteropDeviceType::OpenGl);
    }
}

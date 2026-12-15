//! OpenGL display driver: PBO texture upload + fullscreen quad draw.
//! Epoxy/OpenGL calls go through a stand-in trait recording the same
//! sequence; resource-lifecycle decisions match the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/opengl/display_driver.cpp";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written-partial: epoxy/OpenGL calls and half-float PBO mapping are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }

#[derive(Clone, Copy, Debug, Default)]
pub struct DisplayParams {
    pub size: Int2,
    pub full_size: Int2,
    pub full_offset: Int2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFilter { Nearest, Linear }

/// OpenGL entry points used by this driver (values are GL enum names).
pub trait Gl {
    fn wait_sync(&mut self, sync: usize);
    fn fence_sync(&mut self) -> usize;
    fn flush(&mut self);
    fn active_texture0(&mut self);
    fn bind_texture_2d(&mut self, id: u32);
    fn tex_image_2d_rgba16f(&mut self, width: i32, height: i32);
    fn tex_parameter_min_filter(&mut self, filter: TextureFilter);
    fn tex_parameter_mag_filter(&mut self, filter: TextureFilter);
    fn tex_sub_image_2d_from_pbo(&mut self, width: i32, height: i32);
    fn gen_textures(&mut self) -> u32;
    fn delete_textures(&mut self, id: u32);
    fn gen_buffers(&mut self) -> u32;
    fn delete_buffers(&mut self, id: u32);
    fn bind_pixel_unpack_buffer(&mut self, id: u32);
    fn bind_array_buffer(&mut self, id: u32);
    fn buffer_data(&mut self, size_bytes: usize, dynamic: bool);
    /// Map the bound buffer write-only; None models a failed map.
    fn map_buffer(&mut self, size_bytes: usize) -> Option<Vec<u8>>;
    fn unmap_buffer(&mut self, data: Vec<u8>);
    fn enable_blend(&mut self);
    fn disable_blend(&mut self);
    fn blend_func_one_one_minus_src_alpha(&mut self);
    fn gen_vertex_arrays(&mut self) -> u32;
    fn bind_vertex_array(&mut self, id: u32);
    fn delete_vertex_arrays(&mut self, id: u32);
    fn enable_vertex_attrib_array(&mut self, location: i32);
    fn vertex_attrib_pointer(&mut self, location: i32, components: i32,
                             stride_bytes: i32, offset_bytes: usize);
    fn draw_arrays_triangle_fan(&mut self, first: i32, count: i32);
}

/// Display shader stand-in (see `shader_cpp`).
pub trait DisplayShader {
    fn bind(&mut self, gl: &mut dyn Gl, width: i32, height: i32);
    fn unbind(&mut self);
    fn tex_coord_attrib_location(&mut self, gl: &mut dyn Gl) -> i32;
    fn position_attrib_location(&mut self, gl: &mut dyn Gl) -> i32;
}

#[derive(Clone, Debug, Default)]
pub struct TextureState {
    pub creation_attempted: bool,
    pub is_created: bool,
    pub gl_id: u32,
    pub gl_pbo_id: u32,
    pub need_update: bool,
    pub need_zero: bool,
    pub width: i32,
    pub height: i32,
    pub buffer_width: i32,
    pub buffer_height: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InteropBuffer {
    pub assigned: bool,
    pub gl_pbo_id: u32,
    pub size_bytes: usize,
    pub zeroed: bool,
}

pub struct OpenGlDisplayDriver<S: DisplayShader> {
    pub texture: TextureState,
    pub display_shader: S,
    pub gl_draw_resource_creation_attempted: bool,
    pub gl_draw_resources_created: bool,
    pub vertex_buffer: u32,
    pub gl_render_sync: usize,
    pub gl_upload_sync: usize,
    pub zoom: (f32, f32),
    pub graphics_interop_buffer: InteropBuffer,
    pub gl_context_enable: Box<dyn FnMut() -> bool>,
    pub gl_context_disable: Box<dyn FnMut()>,
    pub errors: Vec<String>,
}

impl<S: DisplayShader> OpenGlDisplayDriver<S> {
    pub fn new(display_shader: S,
               gl_context_enable: Box<dyn FnMut() -> bool>,
               gl_context_disable: Box<dyn FnMut()>) -> Self {
        Self {
            texture: TextureState { need_zero: true, ..Default::default() },
            display_shader,
            gl_draw_resource_creation_attempted: false,
            gl_draw_resources_created: false,
            vertex_buffer: 0, gl_render_sync: 0, gl_upload_sync: 0,
            zoom: (1.0, 1.0),
            graphics_interop_buffer: InteropBuffer::default(),
            gl_context_enable, gl_context_disable, errors: Vec::new(),
        }
    }

    pub fn next_tile_begin(&mut self) {
        // Assuming no tiles used in interactive display.
    }

    pub fn set_zoom(&mut self, zoom_x: f32, zoom_y: f32) {
        self.zoom = (zoom_x, zoom_y);
    }
    pub fn zero(&mut self) { self.texture.need_zero = true; }

    /// Context enable/disable uses a mutex in the window layer, which
    /// is also held during draw; that mutual exclusion is why no
    /// locking happens here (it would invert lock order).
    pub fn update_begin(&mut self, gl: &mut dyn Gl, params: &DisplayParams,
                        texture_width: i32, texture_height: i32) -> bool {
        if !(self.gl_context_enable)() { return false; }
        if self.gl_render_sync != 0 { gl.wait_sync(self.gl_render_sync); }
        if !self.gl_texture_resources_ensure(gl) {
            (self.gl_context_disable)();
            return false;
        }
        if self.texture.width != texture_width
            || self.texture.height != texture_height {
            gl.active_texture0();
            gl.bind_texture_2d(self.texture.gl_id);
            gl.tex_image_2d_rgba16f(texture_width, texture_height);
            self.texture.width = texture_width;
            self.texture.height = texture_height;
            gl.bind_texture_2d(0);
            self.texture.need_zero = true;
            self.graphics_interop_buffer = InteropBuffer::default();
        }
        // PBO sized for full resolution so interop objects (tied to
        // buffer size) need not be recreated at resolution dividers.
        let (buffer_width, buffer_height) =
            (params.full_size.x, params.full_size.y);
        if self.texture.buffer_width != buffer_width
            || self.texture.buffer_height != buffer_height {
            let size_bytes = 8usize
                * buffer_width.max(0) as usize
                * buffer_height.max(0) as usize;
            gl.bind_pixel_unpack_buffer(self.texture.gl_pbo_id);
            gl.buffer_data(size_bytes, true);
            gl.bind_pixel_unpack_buffer(0);
            self.texture.buffer_width = buffer_width;
            self.texture.buffer_height = buffer_height;
        }
        self.texture.need_update = true;
        true
    }

    pub fn update_end(&mut self, gl: &mut dyn Gl) {
        self.gl_upload_sync = gl.fence_sync();
        gl.flush();
        (self.gl_context_disable)();
    }

    /// Map the PBO for writing half4 pixels; zeroes it first when the
    /// texture was resized / explicitly cleared.
    pub fn map_texture_buffer(&mut self, gl: &mut dyn Gl) -> Option<Vec<u8>> {
        gl.bind_pixel_unpack_buffer(self.texture.gl_pbo_id);
        let size = 8usize * self.texture.buffer_width.max(0) as usize
            * self.texture.buffer_height.max(0) as usize;
        let mut mapped = gl.map_buffer(size);
        if mapped.is_none() {
            self.errors.push(
                "Error mapping OpenGLDisplayDriver pixel buffer object.".into());
        }
        if self.texture.need_zero {
            if let Some(data) = mapped.as_mut() {
                let zero_len = (8usize
                    * self.texture.width.max(0) as usize
                    * self.texture.height.max(0) as usize).min(data.len());
                data[..zero_len].fill(0);
            }
            self.texture.need_zero = false;
        }
        mapped
    }

    pub fn unmap_texture_buffer(&mut self, gl: &mut dyn Gl, data: Vec<u8>) {
        gl.unmap_buffer(data);
        gl.bind_pixel_unpack_buffer(0);
    }

    pub fn graphics_interop_get_device(&self) -> &'static str { "OPENGL" }

    pub fn graphics_interop_update_buffer(&mut self) {
        if !self.graphics_interop_buffer.assigned {
            self.graphics_interop_buffer = InteropBuffer {
                assigned: true,
                gl_pbo_id: self.texture.gl_pbo_id,
                size_bytes: 8usize
                    * self.texture.buffer_width.max(0) as usize
                    * self.texture.buffer_height.max(0) as usize,
                zeroed: false,
            };
        }
        if self.texture.need_zero {
            self.graphics_interop_buffer.zeroed = true;
            self.texture.need_zero = false;
        }
    }

    pub fn graphics_interop_activate(&mut self) { (self.gl_context_enable)(); }
    pub fn graphics_interop_deactivate(&mut self) {
        (self.gl_context_disable)();
    }

    pub fn draw(&mut self, gl: &mut dyn Gl, params: &DisplayParams) {
        if self.texture.need_zero {
            // Equivalent of drawing an all-zero texture.
            return;
        }
        if !self.gl_draw_resources_ensure(gl) { return; }
        if self.gl_upload_sync != 0 { gl.wait_sync(self.gl_upload_sync); }
        gl.enable_blend();
        gl.blend_func_one_one_minus_src_alpha();
        self.display_shader.bind(gl, params.full_size.x, params.full_size.y);
        gl.active_texture0();
        gl.bind_texture_2d(self.texture.gl_id);
        // Resolution divider != 1 forces nearest interpolation.
        let filter = if self.texture.width != params.size.x
            || self.texture.height != params.size.y {
            TextureFilter::Nearest
        } else { TextureFilter::Linear };
        gl.tex_parameter_min_filter(filter);
        gl.bind_array_buffer(self.vertex_buffer);
        self.texture_update_if_needed(gl);
        self.vertex_buffer_update(gl, params);
        let vao = gl.gen_vertex_arrays();
        gl.bind_vertex_array(vao);
        let texcoord = self.display_shader.tex_coord_attrib_location(gl);
        let position = self.display_shader.position_attrib_location(gl);
        gl.enable_vertex_attrib_array(texcoord);
        gl.enable_vertex_attrib_array(position);
        // Interleaved (texcoord, position) float pairs, stride 16.
        gl.vertex_attrib_pointer(texcoord, 2, 16, 0);
        gl.vertex_attrib_pointer(position, 2, 16, 8);
        gl.draw_arrays_triangle_fan(0, 4);
        gl.bind_array_buffer(0);
        gl.bind_texture_2d(0);
        gl.delete_vertex_arrays(vao);
        self.display_shader.unbind();
        gl.disable_blend();
        self.gl_render_sync = gl.fence_sync();
        gl.flush();
    }

    pub fn gl_draw_resources_ensure(&mut self, gl: &mut dyn Gl) -> bool {
        if self.texture.gl_id == 0 {
            // Nothing to draw yet; not unrecoverable, retry later.
            return false;
        }
        if self.gl_draw_resource_creation_attempted {
            return self.gl_draw_resources_created;
        }
        self.gl_draw_resource_creation_attempted = true;
        if self.vertex_buffer == 0 {
            self.vertex_buffer = gl.gen_buffers();
            if self.vertex_buffer == 0 {
                self.errors.push("Error creating vertex buffer.".into());
                return false;
            }
        }
        self.gl_draw_resources_created = true;
        true
    }

    pub fn gl_resources_destroy(&mut self, gl: &mut dyn Gl) {
        (self.gl_context_enable)();
        if self.vertex_buffer != 0 {
            gl.delete_buffers(self.vertex_buffer);
            // Upstream does not reset vertex_buffer_ here.
        }
        if self.texture.gl_pbo_id != 0 {
            gl.delete_buffers(self.texture.gl_pbo_id);
            self.texture.gl_pbo_id = 0;
        }
        if self.texture.gl_id != 0 {
            gl.delete_textures(self.texture.gl_id);
            self.texture.gl_id = 0;
        }
        (self.gl_context_disable)();
    }

    pub fn gl_texture_resources_ensure(&mut self, gl: &mut dyn Gl) -> bool {
        if self.texture.creation_attempted {
            return self.texture.is_created;
        }
        self.texture.creation_attempted = true;
        self.texture.gl_id = gl.gen_textures();
        if self.texture.gl_id == 0 {
            self.errors.push("Error creating texture.".into());
            return false;
        }
        gl.active_texture0();
        gl.bind_texture_2d(self.texture.gl_id);
        gl.tex_parameter_min_filter(TextureFilter::Nearest);
        gl.tex_parameter_mag_filter(TextureFilter::Nearest);
        gl.bind_texture_2d(0);
        self.texture.gl_pbo_id = gl.gen_buffers();
        if self.texture.gl_pbo_id == 0 {
            self.errors.push(
                "Error creating texture pixel buffer object.".into());
            return false;
        }
        self.texture.is_created = true;
        self.graphics_interop_buffer = InteropBuffer::default();
        true
    }

    pub fn texture_update_if_needed(&mut self, gl: &mut dyn Gl) {
        if !self.texture.need_update { return; }
        gl.bind_pixel_unpack_buffer(self.texture.gl_pbo_id);
        gl.tex_sub_image_2d_from_pbo(self.texture.width, self.texture.height);
        gl.bind_pixel_unpack_buffer(0);
        self.texture.need_update = false;
    }

    /// Triangle-fan vertices: (u, v, x, y) per corner.
    pub fn vertex_data(params: &DisplayParams) -> [f32; 16] {
        let ox = params.full_offset.x as f32;
        let oy = params.full_offset.y as f32;
        let ex = params.size.x as f32 + ox;
        let ey = params.size.y as f32 + oy;
        [0.0, 0.0, ox, oy,
         1.0, 0.0, ex, oy,
         1.0, 1.0, ex, ey,
         0.0, 1.0, ox, ey]
    }

    pub fn vertex_buffer_update(&mut self, gl: &mut dyn Gl,
                                params: &DisplayParams) {
        // Invalidate old contents to avoid stalling on queued draws.
        gl.buffer_data(16 * 4, false);
        let Some(mut mapped) = gl.map_buffer(16 * 4) else { return };
        let data = Self::vertex_data(params);
        for (i, value) in data.iter().enumerate() {
            mapped[i * 4..i * 4 + 4].copy_from_slice(&value.to_ne_bytes());
        }
        gl.unmap_buffer(mapped);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeGl { next_id: u32, calls: Vec<String>, fail_gen: bool }
    impl FakeGl {
        fn id(&mut self) -> u32 {
            if self.fail_gen { 0 } else { self.next_id += 1; self.next_id }
        }
    }
    impl Gl for FakeGl {
        fn wait_sync(&mut self, _s: usize) { self.calls.push("wait".into()); }
        fn fence_sync(&mut self) -> usize { 9 }
        fn flush(&mut self) { self.calls.push("flush".into()); }
        fn active_texture0(&mut self) {}
        fn bind_texture_2d(&mut self, id: u32) {
            self.calls.push(format!("tex:{id}"));
        }
        fn tex_image_2d_rgba16f(&mut self, w: i32, h: i32) {
            self.calls.push(format!("teximage:{w}x{h}"));
        }
        fn tex_parameter_min_filter(&mut self, f: TextureFilter) {
            self.calls.push(format!("minfilter:{f:?}"));
        }
        fn tex_parameter_mag_filter(&mut self, _f: TextureFilter) {}
        fn tex_sub_image_2d_from_pbo(&mut self, _w: i32, _h: i32) {
            self.calls.push("upload".into());
        }
        fn gen_textures(&mut self) -> u32 { self.id() }
        fn delete_textures(&mut self, _id: u32) {}
        fn gen_buffers(&mut self) -> u32 { self.id() }
        fn delete_buffers(&mut self, _id: u32) {}
        fn bind_pixel_unpack_buffer(&mut self, _id: u32) {}
        fn bind_array_buffer(&mut self, _id: u32) {}
        fn buffer_data(&mut self, _size: usize, _dynamic: bool) {}
        fn map_buffer(&mut self, size: usize) -> Option<Vec<u8>> {
            Some(vec![0xFF; size])
        }
        fn unmap_buffer(&mut self, _data: Vec<u8>) {}
        fn enable_blend(&mut self) {}
        fn disable_blend(&mut self) {}
        fn blend_func_one_one_minus_src_alpha(&mut self) {}
        fn gen_vertex_arrays(&mut self) -> u32 { 5 }
        fn bind_vertex_array(&mut self, _id: u32) {}
        fn delete_vertex_arrays(&mut self, _id: u32) {}
        fn enable_vertex_attrib_array(&mut self, _l: i32) {}
        fn vertex_attrib_pointer(&mut self, _l: i32, _c: i32,
                                 _s: i32, _o: usize) {}
        fn draw_arrays_triangle_fan(&mut self, _f: i32, count: i32) {
            self.calls.push(format!("draw:{count}"));
        }
    }
    struct FakeShader;
    impl DisplayShader for FakeShader {
        fn bind(&mut self, _gl: &mut dyn Gl, _w: i32, _h: i32) {}
        fn unbind(&mut self) {}
        fn tex_coord_attrib_location(&mut self, _gl: &mut dyn Gl) -> i32 { 0 }
        fn position_attrib_location(&mut self, _gl: &mut dyn Gl) -> i32 { 1 }
    }
    fn driver() -> OpenGlDisplayDriver<FakeShader> {
        OpenGlDisplayDriver::new(FakeShader, Box::new(|| true), Box::new(|| {}))
    }
    #[test]
    fn update_draw_cycle() {
        let mut gl = FakeGl::default();
        let mut driver = driver();
        let params = DisplayParams { size: Int2 { x: 4, y: 2 },
            full_size: Int2 { x: 4, y: 2 }, full_offset: Int2::default() };
        assert!(driver.update_begin(&mut gl, &params, 4, 2));
        assert!(driver.texture.need_update);
        let mapped = driver.map_texture_buffer(&mut gl).unwrap();
        assert!(mapped[..64].iter().all(|b| *b == 0)); // zeroed
        driver.unmap_texture_buffer(&mut gl, mapped);
        driver.update_end(&mut gl);
        driver.draw(&mut gl, &params);
        assert!(gl.calls.contains(&"upload".to_string()));
        assert!(gl.calls.contains(&"draw:4".to_string()));
        assert!(gl.calls.contains(&"minfilter:Linear".to_string()));
    }
    #[test]
    fn texture_creation_failure_not_retried() {
        let mut gl = FakeGl { fail_gen: true, ..Default::default() };
        let mut driver = driver();
        assert!(!driver.gl_texture_resources_ensure(&mut gl));
        assert!(!driver.gl_texture_resources_ensure(&mut gl));
        assert_eq!(driver.errors.len(), 1);
    }
    #[test]
    fn vertex_data_layout() {
        let params = DisplayParams { size: Int2 { x: 10, y: 20 },
            full_size: Int2 { x: 10, y: 20 },
            full_offset: Int2 { x: 1, y: 2 } };
        let data = OpenGlDisplayDriver::<FakeShader>::vertex_data(&params);
        assert_eq!(&data[8..12], &[1.0, 1.0, 11.0, 22.0]);
    }
}

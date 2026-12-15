//! Rust equivalent of upstream `intern/cycles/session/display_driver.h`.
//! Graphics-interop handle bookkeeping and the display-driver interface.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/display_driver.h";
pub const ORIGINAL_LINES: u32 = 195;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GraphicsInteropType { #[default] None, OpenGl, Vulkan, Metal }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphicsInteropDevice { pub kind: GraphicsInteropType, pub uuid: Vec<u8> }
/// Handle to a native graphics pixel buffer. Ownership flags mirror
/// upstream; closing a Vulkan handle is left to the host (named omission
/// in the _cpp STATUS where applicable).
#[derive(Debug, Default)]
pub struct GraphicsInteropBuffer {
    kind: GraphicsInteropType, handle: i64, own_handle: bool,
    size: usize, need_zero: bool,
}
impl GraphicsInteropBuffer {
    pub fn new() -> Self { Self::default() }
    pub fn assign(&mut self, kind: GraphicsInteropType, handle: i64, size: usize) {
        self.clear(); self.kind = kind; self.handle = handle;
        self.own_handle = true; self.size = size;
    }
    pub fn is_empty(&self) -> bool { self.handle == 0 }
    pub fn zero(&mut self) { self.need_zero = true; }
    pub fn clear(&mut self) {
        self.kind = GraphicsInteropType::None; self.handle = 0;
        self.size = 0; self.need_zero = false; self.own_handle = false;
    }
    pub fn get_type(&self) -> GraphicsInteropType { self.kind }
    pub fn get_size(&self) -> usize { self.size }
    pub fn has_new_handle(&self) -> bool { self.own_handle }
    pub fn take_handle(&mut self) -> i64 {
        assert!(self.own_handle); self.own_handle = false; self.handle
    }
    pub fn take_zero(&mut self) -> bool {
        let z = self.need_zero; self.need_zero = false; z
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }
impl Int2 { pub fn new(x: i32, y: i32) -> Self { Self { x, y } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayParams { pub size: Int2, pub full_size: Int2, pub full_offset: Int2 }
impl DisplayParams {
    pub fn modified(&self, o: &DisplayParams) -> bool {
        !(self.full_offset == o.full_offset && self.full_size == o.full_size && self.size == o.size)
    }
}
/// Half-float RGBA pixel (bit patterns), as mapped from the driver.
pub type Half4 = [u16; 4];
pub trait DisplayDriver {
    fn reset(&mut self) {}
    fn next_tile_begin(&mut self);
    fn update_begin(&mut self, params: &DisplayParams, width: i32, height: i32) -> bool;
    fn update_end(&mut self);
    fn flush(&mut self) {}
    fn map_texture_buffer(&mut self) -> Option<&mut [Half4]>;
    fn unmap_texture_buffer(&mut self);
    fn graphics_interop_get_device(&self) -> GraphicsInteropDevice { GraphicsInteropDevice::default() }
    fn graphics_interop_update_buffer(&mut self) {}
    fn graphics_interop_activate(&mut self) {}
    fn graphics_interop_deactivate(&mut self) {}
    fn zero(&mut self);
    fn draw(&mut self, params: &DisplayParams);
}
/// In-memory driver: allocates on size change, tracks draw calls.
#[derive(Default)]
pub struct MemoryDisplayDriver {
    pub pixels: Vec<Half4>, pub params: DisplayParams,
    pub draws: usize, pub interop: GraphicsInteropBuffer,
}
impl DisplayDriver for MemoryDisplayDriver {
    fn next_tile_begin(&mut self) {}
    fn update_begin(&mut self, params: &DisplayParams, _w: i32, _h: i32) -> bool {
        if params.modified(&self.params) {
            self.params = *params;
            self.pixels = vec![[0; 4]; (params.size.x.max(0) * params.size.y.max(0)) as usize];
        }
        true
    }
    fn update_end(&mut self) {}
    fn map_texture_buffer(&mut self) -> Option<&mut [Half4]> { Some(&mut self.pixels) }
    fn unmap_texture_buffer(&mut self) {}
    fn zero(&mut self) { self.pixels.fill([0; 4]); }
    fn draw(&mut self, _p: &DisplayParams) { self.draws += 1; }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn interop_lifecycle() {
        let mut b = GraphicsInteropBuffer::new(); assert!(b.is_empty());
        b.assign(GraphicsInteropType::Vulkan, 42, 1024);
        assert!(b.has_new_handle() && b.get_size() == 1024);
        b.zero(); assert!(b.take_zero()); assert!(!b.take_zero());
        assert_eq!(b.take_handle(), 42); assert!(!b.has_new_handle());
        b.clear(); assert!(b.is_empty());
    }
    #[test] fn memory_driver() {
        let mut d = MemoryDisplayDriver::default();
        let p = DisplayParams { size: Int2::new(2, 2), ..Default::default() };
        assert!(d.update_begin(&p, 2, 2));
        d.map_texture_buffer().unwrap()[0] = [1, 2, 3, 4];
        d.zero(); assert_eq!(d.pixels[0], [0; 4]);
        d.draw(&p); assert_eq!(d.draws, 1);
    }
}

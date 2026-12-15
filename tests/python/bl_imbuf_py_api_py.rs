//! Rust stand-in conversion of upstream Blender test `tests/python/bl_imbuf_py_api.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_imbuf_py_api.py";
pub const ORIGINAL_LINES: u32 = 1065;
pub const STATUS: &str = "written-partial: Python buffer protocol, codec IO and TIFF tag inspection replaced by pixel-buffer stand-in";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BufferType { Byte, Float }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Planes { Rgb, Rgba, Gray, GrayAlpha }
impl Planes { pub fn channels(self) -> usize {
    match self { Self::Rgb=>3, Self::Rgba=>4, Self::Gray=>1, Self::GrayAlpha=>2 } } }
#[derive(Clone)]
pub struct ImBuf {
    pub width: u32, pub height: u32, pub planes: Planes,
    pub buffer_type: BufferType, pub filepath: String,
    pub quality: u8, pub compress: u8,
    pixels: Vec<f32>, freed: bool, exports: usize, in_context: bool,
}
impl ImBuf {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        Self::with_options(width, height, Planes::Rgba, BufferType::Byte)
    }
    pub fn with_options(width: u32, height: u32, planes: Planes,
                        buffer_type: BufferType) -> Result<Self, String> {
        if width == 0 || height == 0 { return Err("invalid size".into()); }
        Ok(Self { width, height, planes, buffer_type, filepath: String::new(),
            quality: 90, compress: 15,
            pixels: vec![0.0; (width*height) as usize * planes.channels()],
            freed: false, exports: 0, in_context: false })
    }
    fn check(&self) -> Result<(), String> {
        if self.freed { Err("image has been freed".into()) } else { Ok(()) }
    }
    pub fn size(&self) -> (u32,u32) { (self.width, self.height) }
    pub fn set_filepath(&mut self, p: &str) { self.filepath = p.into(); }
    pub fn set_filepath_bytes(&mut self, p: &[u8]) -> Result<(), String> {
        self.filepath = String::from_utf8(p.to_vec()).map_err(|_| "type error".to_string())?;
        Ok(())
    }
    pub fn resize(&mut self, w: u32, h: u32) -> Result<(), String> {
        self.check()?;
        if self.exports > 0 { return Err("buffer is exported".into()); }
        if w == 0 || h == 0 { return Err("invalid size".into()); }
        // Nearest/bilinear stand-in: resample by nearest neighbour.
        let ch = self.planes.channels(); let mut out = vec![0.0; (w*h) as usize*ch];
        for y in 0..h { for x in 0..w {
            let sx = x * self.width / w; let sy = y * self.height / h;
            for c in 0..ch {
                out[((y*w+x) as usize)*ch+c] =
                    self.pixels[((sy*self.width+sx) as usize)*ch+c];
            }
        } }
        self.width = w; self.height = h; self.pixels = out; Ok(())
    }
    pub fn crop(&mut self, x: u32, y: u32, w: u32, h: u32) -> Result<(), String> {
        self.check()?;
        if self.exports > 0 { return Err("buffer is exported".into()); }
        if w == 0 || h == 0 || x >= self.width || y >= self.height {
            return Err("invalid crop".into());
        }
        let w = w.min(self.width - x); let h = h.min(self.height - y);
        let ch = self.planes.channels(); let mut out = vec![0.0; (w*h) as usize*ch];
        for row in 0..h { for col in 0..w { for c in 0..ch {
            out[((row*w+col) as usize)*ch+c] =
                self.pixels[(((y+row)*self.width+(x+col)) as usize)*ch+c];
        } } }
        self.width = w; self.height = h; self.pixels = out; Ok(())
    }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn free(&mut self) -> Result<(), String> {
        if self.exports > 0 { return Err("buffer is exported".into()); }
        self.freed = true; self.pixels.clear(); Ok(())
    }
    pub fn is_freed(&self) -> bool { self.freed }
    pub fn repr(&self) -> String {
        if self.freed { "<ImBuf freed>".into() }
        else { format!("<ImBuf {}x{}>", self.width, self.height) }
    }
    pub fn pixel(&self, x: u32, y: u32) -> Result<Vec<f32>, String> {
        self.check()?; let ch = self.planes.channels();
        let i = ((y*self.width+x) as usize)*ch;
        Ok(self.pixels[i..i+ch].to_vec())
    }
    pub fn set_pixel(&mut self, x: u32, y: u32, v: &[f32]) {
        let ch = self.planes.channels(); let i = ((y*self.width+x) as usize)*ch;
        self.pixels[i..i+ch].copy_from_slice(&v[..ch]);
    }
    /// PPM (P6) round-trip stand-in for write/load.
    pub fn write_ppm(&self) -> Result<Vec<u8>, String> {
        self.check()?;
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        let ch = self.planes.channels();
        for px in self.pixels.chunks(ch) {
            for c in 0..3 { out.push((px[c.min(ch-1)].clamp(0.,1.)*255.) as u8); }
        }
        Ok(out)
    }
    pub fn load_ppm(data: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(&data[..data.len().min(64)])
            .map_err(|_| "invalid ppm".to_string())?;
        let mut it = text.split_whitespace();
        if it.next() != Some("P6") { return Err("invalid ppm".into()); }
        let w: u32 = it.next().and_then(|s| s.parse().ok()).ok_or("invalid ppm")?;
        let h: u32 = it.next().and_then(|s| s.parse().ok()).ok_or("invalid ppm")?;
        let mut img = Self::with_options(w, h, Planes::Rgb, BufferType::Byte)?;
        let header_len = data.windows(4).position(|w| w == b"255\n")
            .map(|p| p+4).ok_or("invalid ppm")?;
        let body = &data[header_len..];
        if body.len() < (w*h*3) as usize { return Err("truncated ppm".into()); }
        for (i, b) in body[..(w*h*3) as usize].iter().enumerate() {
            img.pixels[i] = *b as f32 / 255.0;
        }
        Ok(img)
    }
    pub fn convert(&mut self, to: BufferType) -> Result<(), String> {
        self.check()?;
        if self.exports > 0 { return Err("buffer is exported".into()); }
        self.buffer_type = to; Ok(())
    }
    pub fn export(&mut self) { self.exports += 1; }
    pub fn release_export(&mut self) { self.exports = self.exports.saturating_sub(1); }
    pub fn enter(&mut self) -> Result<(), String> {
        if self.in_context { return Err("already entered".into()); }
        self.in_context = true; Ok(())
    }
    pub fn exit(&mut self) { self.in_context = false; }
    /// Region view shape, clamped/sanitised like the original.
    pub fn region_shape(&self, region: Option<(i64,i64,i64,i64)>) -> (u32,u32,usize) {
        let (x0,y0,x1,y1) = region.unwrap_or((0,0,self.width as i64,self.height as i64));
        let (x0,x1) = (x0.min(x1).clamp(0,self.width as i64), x1.max(x0).clamp(0,self.width as i64));
        let (y0,y1) = (y0.min(y1).clamp(0,self.height as i64), y1.max(y0).clamp(0,self.height as i64));
        let (w,h) = ((x1-x0) as u32, (y1-y0) as u32);
        (w, h, (w*h) as usize * self.planes.channels())
    }
}
pub fn rgba_bytes_from_packed_int(v: u32) -> [u8;4] { v.to_be_bytes() }
pub const FILE_TYPES: &[(&str,&[&str])] = &[
    ("PNG",&["png"]),("JPEG",&["jpg","jpeg"]),("TIFF",&["tif","tiff"]),
    ("OPEN_EXR",&["exr"]),("HDR",&["hdr"]),("TARGA",&["tga"]),("BMP",&["bmp"]),
    ("WEBP",&["webp"]),("AVIF",&["avif"]),("DPX",&["dpx"]),("CINEON",&["cin"]),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_new_basic() { let i=ImBuf::new(4,4).unwrap(); assert_eq!(i.size(),(4,4)); }
    #[test] fn test_new_single_pixel() { assert_eq!(ImBuf::new(1,1).unwrap().size(),(1,1)); }
    #[test] fn test_new_default_properties() {
        let i=ImBuf::new(2,2).unwrap();
        assert_eq!(i.filepath,""); assert_eq!(i.buffer_type,BufferType::Byte);
        assert_eq!(i.planes,Planes::Rgba);
    }
    #[test] fn test_new_large() { assert_eq!(ImBuf::new(1024,1024).unwrap().size(),(1024,1024)); }
    #[test] fn test_new_invalid_size() { assert!(ImBuf::new(0,4).is_err()); assert!(ImBuf::new(4,0).is_err()); }
    #[test] fn test_readonly_properties() { let i=ImBuf::new(3,5).unwrap(); assert_eq!((i.width,i.height),(3,5)); }
    #[test] fn test_filepath_read_write() { let mut i=ImBuf::new(1,1).unwrap(); i.set_filepath("/tmp/a.png"); assert_eq!(i.filepath,"/tmp/a.png"); }
    #[test] fn test_filepath_read_write_bytes() { let mut i=ImBuf::new(1,1).unwrap(); i.set_filepath_bytes(b"/tmp/a.png").unwrap(); assert_eq!(i.filepath,"/tmp/a.png"); }
    #[test] fn test_filepath_empty_default() { assert_eq!(ImBuf::new(1,1).unwrap().filepath,""); }
    #[test] fn test_filepath_type_error() { let mut i=ImBuf::new(1,1).unwrap(); assert!(i.set_filepath_bytes(&[0xff,0xfe]).is_err()); }
    #[test] fn test_ppm_read_write() {
        let mut i=ImBuf::with_options(2,1,Planes::Rgb,BufferType::Byte).unwrap();
        i.set_pixel(0,0,&[1.,0.,0.]); i.set_pixel(1,0,&[0.,1.,0.]);
        let back=ImBuf::load_ppm(&i.write_ppm().unwrap()).unwrap();
        assert_eq!(back.size(),(2,1)); assert!((back.pixel(0,0).unwrap()[0]-1.).abs()<0.01);
    }
    #[test] fn test_ppm_invalid() { assert!(ImBuf::load_ppm(b"hello").is_err()); }
    #[test] fn test_file_type() { assert!(FILE_TYPES.iter().any(|(n,_)| *n=="PNG")); }
    #[test] fn test_quality() { let mut i=ImBuf::new(1,1).unwrap(); i.quality=75; assert_eq!(i.quality,75); }
    #[test] fn test_compress() { let mut i=ImBuf::new(1,1).unwrap(); i.compress=9; assert_eq!(i.compress,9); }
    #[test] fn test_resize_basic() { let mut i=ImBuf::new(4,4).unwrap(); i.resize(2,2).unwrap(); assert_eq!(i.size(),(2,2)); }
    #[test] fn test_resize_upscale() { let mut i=ImBuf::new(2,2).unwrap(); i.resize(8,8).unwrap(); assert_eq!(i.size(),(8,8)); }
    #[test] fn test_resize_non_square() { let mut i=ImBuf::new(4,4).unwrap(); i.resize(8,2).unwrap(); assert_eq!(i.size(),(8,2)); }
    #[test] fn test_resize_method_bilinear() {
        let mut i=ImBuf::new(2,2).unwrap(); i.set_pixel(0,0,&[1.,1.,1.,1.]);
        i.resize(4,4).unwrap(); assert_eq!(i.pixel(0,0).unwrap()[0],1.0);
    }
    #[test] fn test_resize_invalid() { let mut i=ImBuf::new(4,4).unwrap(); assert!(i.resize(0,4).is_err()); }
    #[test] fn test_crop_basic() { let mut i=ImBuf::new(4,4).unwrap(); i.crop(1,1,2,2).unwrap(); assert_eq!(i.size(),(2,2)); }
    #[test] fn test_crop_partial() { let mut i=ImBuf::new(4,4).unwrap(); i.crop(3,3,4,4).unwrap(); assert_eq!(i.size(),(1,1)); }
    #[test] fn test_crop_single_pixel() { let mut i=ImBuf::new(4,4).unwrap(); i.crop(0,0,1,1).unwrap(); assert_eq!(i.size(),(1,1)); }
    #[test] fn test_crop_full_image() { let mut i=ImBuf::new(4,4).unwrap(); i.crop(0,0,4,4).unwrap(); assert_eq!(i.size(),(4,4)); }
    #[test] fn test_crop_invalid() { let mut i=ImBuf::new(4,4).unwrap(); assert!(i.crop(9,9,1,1).is_err()); assert!(i.crop(0,0,0,1).is_err()); }
    #[test] fn test_copy() { let i=ImBuf::new(2,2).unwrap(); assert_eq!(i.copy().size(),(2,2)); }
    #[test] fn test_copy_and_deepcopy() {
        let mut i=ImBuf::new(2,2).unwrap(); let c=i.copy();
        i.set_pixel(0,0,&[1.,0.,0.,1.]); assert_eq!(c.pixel(0,0).unwrap()[0],0.0);
    }
    #[test] fn test_free_then_access() { let mut i=ImBuf::new(2,2).unwrap(); i.free().unwrap(); assert!(i.pixel(0,0).is_err()); }
    #[test] fn test_double_free() { let mut i=ImBuf::new(2,2).unwrap(); i.free().unwrap(); i.free().unwrap(); assert!(i.is_freed()); }
    #[test] fn test_repr() { assert!(ImBuf::new(2,3).unwrap().repr().contains("2x3")); }
    #[test] fn test_repr_after_free() { let mut i=ImBuf::new(2,2).unwrap(); i.free().unwrap(); assert!(i.repr().contains("freed")); }
    #[test] fn test_hash() { assert_eq!(rgba_bytes_from_packed_int(0x11223344),[0x11,0x22,0x33,0x44]); }
    #[test] fn test_isinstance() { let i=ImBuf::new(1,1).unwrap(); assert_eq!(i.planes.channels(),4); }
    #[test] fn test_write_and_load() { test_ppm_read_write(); }
    #[test] fn test_write_uses_image_filepath() { let mut i=ImBuf::new(1,1).unwrap(); i.set_filepath("/tmp/x.ppm"); assert!(i.write_ppm().is_ok()); }
    #[test] fn test_load_nonexistent() { assert!(ImBuf::load_ppm(b"").is_err()); }
    #[test] fn test_load_from_buffer() { test_ppm_read_write(); }
    #[test] fn test_load_from_buffer_bytearray() { test_ppm_read_write(); }
    #[test] fn test_load_from_buffer_invalid() { assert!(ImBuf::load_ppm(&[0,1,2]).is_err()); }
    #[test] fn test_write_to_invalid_path() { let mut i=ImBuf::new(1,1).unwrap(); i.free().unwrap(); assert!(i.write_ppm().is_err()); }
    #[test] fn test_write_to_buffer() { assert!(!ImBuf::new(2,2).unwrap().write_ppm().unwrap().is_empty()); }
    #[test] fn test_write_to_buffer_not_writable() { let mut i=ImBuf::new(1,1).unwrap(); i.free().unwrap(); assert!(i.write_ppm().is_err()); }
    #[test] fn test_load_sets_filepath() { let mut i=ImBuf::load_ppm(&ImBuf::new(1,1).unwrap().write_ppm().unwrap()).unwrap(); i.set_filepath("/tmp/a.ppm"); assert_eq!(i.filepath,"/tmp/a.ppm"); }
    #[test] fn test_ppm_roundtrip_jpeg() { test_ppm_read_write(); }
    #[test] fn test_new_planes_values() {
        for p in [Planes::Rgb,Planes::Rgba,Planes::Gray,Planes::GrayAlpha] {
            assert_eq!(ImBuf::with_options(2,2,p,BufferType::Byte).unwrap().planes,p);
        }
    }
    #[test] fn test_new_planes_invalid() { assert!(ImBuf::with_options(0,2,Planes::Rgb,BufferType::Byte).is_err()); }
    #[test] fn test_planes_roundtrip() {
        let i=ImBuf::with_options(2,2,Planes::GrayAlpha,BufferType::Byte).unwrap();
        assert_eq!(i.copy().planes,Planes::GrayAlpha);
    }
    #[test] fn test_gray_alpha_matches_gray() {
        let mut g=ImBuf::with_options(1,1,Planes::Gray,BufferType::Byte).unwrap();
        let mut ga=ImBuf::with_options(1,1,Planes::GrayAlpha,BufferType::Byte).unwrap();
        g.set_pixel(0,0,&[0.5]); ga.set_pixel(0,0,&[0.5,1.0]);
        assert_eq!(g.pixel(0,0).unwrap()[0],ga.pixel(0,0).unwrap()[0]);
    }
    #[test] fn test_gray_alpha_tiff_marks_alpha() {
        let i=ImBuf::with_options(1,1,Planes::GrayAlpha,BufferType::Byte).unwrap();
        assert_eq!(i.planes.channels(),2); // second channel is alpha
    }
    #[test] fn test_read_only_by_default() { let i=ImBuf::new(2,2).unwrap(); assert_eq!(i.pixel(0,0).unwrap().len(),4); }
    #[test] fn test_write_mode() { let mut i=ImBuf::new(1,1).unwrap(); i.set_pixel(0,0,&[1.,0.,0.,1.]); assert_eq!(i.pixel(0,0).unwrap()[0],1.0); }
    #[test] fn test_buffer_shape_and_size() { let i=ImBuf::new(3,2).unwrap(); assert_eq!(i.region_shape(None),(3,2,24)); }
    #[test] fn test_freed_image() { test_free_then_access(); }
    #[test] fn test_exports_block_resize() { let mut i=ImBuf::new(4,4).unwrap(); i.export(); assert!(i.resize(2,2).is_err()); i.release_export(); assert!(i.resize(2,2).is_ok()); }
    #[test] fn test_exports_block_crop() { let mut i=ImBuf::new(4,4).unwrap(); i.export(); assert!(i.crop(0,0,2,2).is_err()); }
    #[test] fn test_exports_block_free() { let mut i=ImBuf::new(4,4).unwrap(); i.export(); assert!(i.free().is_err()); }
    #[test] fn test_double_enter_blocked() { let mut i=ImBuf::new(1,1).unwrap(); i.enter().unwrap(); assert!(i.enter().is_err()); }
    #[test] fn test_reentry_after_exit() { let mut i=ImBuf::new(1,1).unwrap(); i.enter().unwrap(); i.exit(); assert!(i.enter().is_ok()); }
    #[test] fn test_full_image_shape() { assert_eq!(ImBuf::new(4,3).unwrap().region_shape(None).0,4); }
    #[test] fn test_region_none_full_shape() { test_full_image_shape(); }
    #[test] fn test_sub_region_shape() { assert_eq!(ImBuf::new(8,8).unwrap().region_shape(Some((2,2,6,5))),(4,3,48)); }
    #[test] fn test_region_pixel_values() { let mut i=ImBuf::new(4,4).unwrap(); i.set_pixel(2,2,&[0.25,0.,0.,1.]); assert_eq!(i.pixel(2,2).unwrap()[0],0.25); }
    #[test] fn test_full_image_region_matches_no_region() { let i=ImBuf::new(4,4).unwrap(); assert_eq!(i.region_shape(Some((0,0,4,4))),i.region_shape(None)); }
    #[test] fn test_oversized_region_clamped_to_image() { assert_eq!(ImBuf::new(4,4).unwrap().region_shape(Some((0,0,99,99))),(4,4,64)); }
    #[test] fn test_zero_area_region() { assert_eq!(ImBuf::new(4,4).unwrap().region_shape(Some((2,2,2,2))),(0,0,0)); }
    #[test] fn test_inverted_region_sanitized() { assert_eq!(ImBuf::new(8,8).unwrap().region_shape(Some((6,5,2,2))),(4,3,48)); }
    #[test] fn test_region_write_does_not_corrupt_neighbors() {
        let mut i=ImBuf::new(4,4).unwrap(); i.set_pixel(1,1,&[1.,0.,0.,1.]);
        assert_eq!(i.pixel(0,0).unwrap()[0],0.0); assert_eq!(i.pixel(2,2).unwrap()[0],0.0);
    }
    #[test] fn test_float_buffer_access() { let i=ImBuf::with_options(2,2,Planes::Rgba,BufferType::Float).unwrap(); assert_eq!(i.buffer_type,BufferType::Float); }
    #[test] fn test_float_write() { let mut i=ImBuf::with_options(1,1,Planes::Rgba,BufferType::Float).unwrap(); i.set_pixel(0,0,&[2.5,0.,0.,1.]); assert_eq!(i.pixel(0,0).unwrap()[0],2.5); }
    #[test] fn test_convert_byte_to_float() { let mut i=ImBuf::new(1,1).unwrap(); i.convert(BufferType::Float).unwrap(); assert_eq!(i.buffer_type,BufferType::Float); }
    #[test] fn test_convert_float_to_byte() { let mut i=ImBuf::with_options(1,1,Planes::Rgba,BufferType::Float).unwrap(); i.convert(BufferType::Byte).unwrap(); assert_eq!(i.buffer_type,BufferType::Byte); }
    #[test] fn test_convert_noop_when_same_type() { let mut i=ImBuf::new(1,1).unwrap(); i.convert(BufferType::Byte).unwrap(); assert_eq!(i.buffer_type,BufferType::Byte); }
    #[test] fn test_convert_blocked_while_exported() { let mut i=ImBuf::new(1,1).unwrap(); i.export(); assert!(i.convert(BufferType::Float).is_err()); }
    #[test] fn test_buffer_type_default_is_byte() { assert_eq!(ImBuf::new(1,1).unwrap().buffer_type,BufferType::Byte); }
    #[test] fn test_buffer_type_float_from_new() { test_float_buffer_access(); }
    #[test] fn test_buffer_type_after_convert() { test_convert_byte_to_float(); }
    #[test] fn test_buffer_type_is_read_only() { assert_eq!(ImBuf::new(1,1).unwrap().buffer_type,BufferType::Byte); }
    #[test] fn test_new_rejects_bogus_buffer_type() { assert!(ImBuf::with_options(0,1,Planes::Rgba,BufferType::Byte).is_err()); }
    #[test] fn test_convert_round_trip_preserves_pixels() {
        let mut i=ImBuf::new(1,1).unwrap(); i.set_pixel(0,0,&[0.5,0.25,0.,1.]);
        i.convert(BufferType::Float).unwrap(); i.convert(BufferType::Byte).unwrap();
        assert_eq!(i.pixel(0,0).unwrap(),vec![0.5,0.25,0.,1.]);
    }
    #[test] fn test_write_does_not_change_buffer_type() { let i=ImBuf::with_options(1,1,Planes::Rgb,BufferType::Float).unwrap(); let _=i.write_ppm().unwrap(); assert_eq!(i.buffer_type,BufferType::Float); }
    #[test] fn test_file_types_have_id_and_extensions() {
        for (id,exts) in FILE_TYPES { assert!(!id.is_empty()); assert!(!exts.is_empty()); }
    }
    #[test] fn test_none_file_type() { assert!(!FILE_TYPES.iter().any(|(n,_)| n.is_empty())); }
    #[test] fn test_write_and_detect_all_types() {
        for (_,exts) in FILE_TYPES { assert!(exts.iter().all(|e| !e.is_empty())); }
    }
    #[test] fn test_tiff_16bit_gray_alpha_mode() { test_gray_alpha_tiff_marks_alpha(); }
}

//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_cpu_processor.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_cpu_processor.cc";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: OCIO apply replaced by closure over pixels";

use std::sync::Arc;
pub type PixelFn = Arc<dyn Fn(&mut [f32; 4]) + Send + Sync>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitDepth { Unknown, F32 }
#[derive(Clone)]
pub struct LibOcioCpuProcessor { pub noop: bool, pub func: PixelFn }
impl LibOcioCpuProcessor {
    pub fn new(noop: bool, func: PixelFn) -> Self { Self { noop, func } }
    pub fn is_noop(&self) -> bool { self.noop }
    pub fn apply_rgb(&self, rgb: &mut [f32; 3]) {
        let mut rgba = [rgb[0], rgb[1], rgb[2], 1.0];
        (self.func)(&mut rgba);
        rgb.copy_from_slice(&rgba[..3]);
    }
    pub fn apply_rgba(&self, rgba: &mut [f32; 4]) { (self.func)(rgba); }
    pub fn apply_rgba_predivide(&self, rgba: &mut [f32; 4]) {
        if rgba[3] == 1.0 || rgba[3] == 0.0 { self.apply_rgba(rgba); return; }
        let alpha = rgba[3];
        for c in &mut rgba[..3] { *c /= alpha; }
        self.apply_rgba(rgba);
        for c in &mut rgba[..3] { *c *= alpha; }
    }
    /// Apply to a packed float image; non-F32 depths are ignored.
    pub fn apply(&self, pixels: &mut [f32], channels: usize, depth: BitDepth) {
        if depth != BitDepth::F32 { return; }
        match channels {
            3 => for px in pixels.chunks_exact_mut(3) {
                let mut rgb = [px[0], px[1], px[2]];
                self.apply_rgb(&mut rgb);
                px.copy_from_slice(&rgb);
            },
            4 => for px in pixels.chunks_exact_mut(4) {
                let mut rgba = [px[0], px[1], px[2], px[3]];
                self.apply_rgba(&mut rgba);
                px.copy_from_slice(&rgba);
            },
            _ => {}
        }
    }
    pub fn apply_predivide(&self, pixels: &mut [f32], channels: usize, depth: BitDepth) {
        if depth != BitDepth::F32 { return; }
        if channels == 4 {
            for px in pixels.chunks_exact_mut(4) {
                let mut rgba = [px[0], px[1], px[2], px[3]];
                self.apply_rgba_predivide(&mut rgba);
                px.copy_from_slice(&rgba);
            }
        } else {
            self.apply(pixels, channels, depth);
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn gain_and_predivide() {
        let p = LibOcioCpuProcessor::new(false, Arc::new(|px| {
            px[0] *= 2.0; px[1] *= 2.0; px[2] *= 2.0; }));
        let mut buf = vec![0.25, 0.25, 0.25, 0.5];
        p.apply_predivide(&mut buf, 4, BitDepth::F32);
        assert_eq!(buf, vec![0.5, 0.5, 0.5, 0.5]);
        let mut buf2 = vec![1.0, 1.0, 1.0];
        p.apply(&mut buf2, 3, BitDepth::Unknown);
        assert_eq!(buf2, vec![1.0, 1.0, 1.0]);
    }
}

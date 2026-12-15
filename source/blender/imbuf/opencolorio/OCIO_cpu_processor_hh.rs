//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_cpu_processor.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_cpu_processor.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Packed float image view used by CPU processors (strides in elements).
#[derive(Clone, Copy, Debug)]
pub struct PackedImageRef<'a> {
    pub data: &'a [f32], pub width: usize, pub height: usize, pub channels: usize,
}
/// Abstract CPU processor interface.
pub trait CpuProcessor {
    fn is_noop(&self) -> bool;
    fn apply_rgb(&self, rgb: &mut [f32; 3]);
    fn apply_rgba(&self, rgba: &mut [f32; 4]);
    fn apply_rgba_predivide(&self, rgba: &mut [f32; 4]) {
        if rgba[3] == 1.0 || rgba[3] == 0.0 { self.apply_rgba(rgba); return; }
        let a = rgba[3];
        for c in &mut rgba[..3] { *c /= a; }
        self.apply_rgba(rgba);
        for c in &mut rgba[..3] { *c *= a; }
    }
    fn apply_image(&self, pixels: &mut [f32], channels: usize) {
        if channels == 3 {
            for px in pixels.chunks_exact_mut(3) {
                let mut rgb = [px[0], px[1], px[2]];
                self.apply_rgb(&mut rgb);
                px.copy_from_slice(&rgb);
            }
        } else if channels == 4 {
            for px in pixels.chunks_exact_mut(4) {
                let mut rgba = [px[0], px[1], px[2], px[3]];
                self.apply_rgba(&mut rgba);
                px.copy_from_slice(&rgba);
            }
        }
    }
    fn apply_image_predivide(&self, pixels: &mut [f32], channels: usize) {
        if channels != 4 { self.apply_image(pixels, channels); return; }
        for px in pixels.chunks_exact_mut(4) {
            let mut rgba = [px[0], px[1], px[2], px[3]];
            self.apply_rgba_predivide(&mut rgba);
            px.copy_from_slice(&rgba);
        }
    }
}
/// Identity processor.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopProcessor;
impl CpuProcessor for NoopProcessor {
    fn is_noop(&self) -> bool { true }
    fn apply_rgb(&self, _rgb: &mut [f32; 3]) {}
    fn apply_rgba(&self, _rgba: &mut [f32; 4]) {}
}
/// Per-channel gain processor (simple non-noop example).
#[derive(Clone, Copy, Debug)]
pub struct GainProcessor(pub [f32; 3]);
impl CpuProcessor for GainProcessor {
    fn is_noop(&self) -> bool { self.0 == [1.0, 1.0, 1.0] }
    fn apply_rgb(&self, rgb: &mut [f32; 3]) {
        for i in 0..3 { rgb[i] *= self.0[i]; } }
    fn apply_rgba(&self, rgba: &mut [f32; 4]) {
        for i in 0..3 { rgba[i] *= self.0[i]; } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn predivide_round_trip() {
        let p = GainProcessor([2.0, 2.0, 2.0]);
        let mut px = [0.25, 0.25, 0.25, 0.5];
        p.apply_rgba_predivide(&mut px);
        assert_eq!(px, [0.5, 0.5, 0.5, 0.5]);
        assert!(NoopProcessor.is_noop());
    }
}

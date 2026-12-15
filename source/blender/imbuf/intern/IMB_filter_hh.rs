//! Rust equivalent of upstream `source/blender/imbuf/intern/IMB_filter.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/IMB_filter.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

//! Alpha premultiply / unpremultiply over raw rects (declarations upstream;
//! the arithmetic itself is implemented here).

/// Color mode values (DNA ImColorMode): bits per pixel.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum ImColorMode { Bw = 8, BwA = 16, Rgb = 24, #[default] Rgba = 32 }
impl ImColorMode {
    pub fn channels(self) -> usize {
        match self { Self::Bw=>1, Self::BwA=>2, Self::Rgb=>3, Self::Rgba=>4 }
    }
    pub fn can_contain_alpha(self) -> bool { matches!(self, Self::Rgba | Self::BwA) }
}

/// Premultiply RGB by alpha in a 4-channel byte rect. Modes without alpha
/// (BW, RGB) are left untouched.
pub fn imb_premultiply_rect(rect: &mut [u8], color_mode: ImColorMode, w: usize, h: usize) {
    let ch = color_mode.channels();
    if !color_mode.can_contain_alpha() { return; }
    for px in rect.chunks_exact_mut(ch).take(w * h) {
        let a = px[ch - 1] as u32;
        if a == 255 { continue; }
        for c in &mut px[..ch - 1] { *c = ((*c as u32 * a + 127) / 255) as u8; }
    }
}
pub fn imb_unpremultiply_rect(rect: &mut [u8], color_mode: ImColorMode, w: usize, h: usize) {
    let ch = color_mode.channels();
    if !color_mode.can_contain_alpha() { return; }
    for px in rect.chunks_exact_mut(ch).take(w * h) {
        let a = px[ch - 1] as u32;
        if a == 0 || a == 255 { continue; }
        for c in &mut px[..ch - 1] {
            *c = (((*c as u32 * 255) + a / 2) / a).min(255) as u8;
        }
    }
}
/// Float variant; alpha is the last of `channels` (needs >= 2 channels).
pub fn imb_premultiply_rect_float(rect: &mut [f32], channels: usize, w: usize, h: usize) {
    if channels < 2 { return; }
    for px in rect.chunks_exact_mut(channels).take(w * h) {
        let a = px[channels - 1];
        for c in &mut px[..channels - 1] { *c *= a; }
    }
}
pub fn imb_unpremultiply_rect_float(rect: &mut [f32], channels: usize, w: usize, h: usize) {
    if channels < 2 { return; }
    for px in rect.chunks_exact_mut(channels).take(w * h) {
        let a = px[channels - 1];
        if a == 0.0 { continue; }
        for c in &mut px[..channels - 1] { *c /= a; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip() {
        let mut px = vec![200u8, 100, 50, 128];
        imb_premultiply_rect(&mut px, ImColorMode::Rgba, 1, 1);
        assert_eq!(px[0], 100);
        imb_unpremultiply_rect(&mut px, ImColorMode::Rgba, 1, 1);
        assert!((px[0] as i32 - 200).abs() <= 1);
        let mut f = vec![0.5f32, 0.25, 0.125, 0.5];
        imb_premultiply_rect_float(&mut f, 4, 1, 1);
        assert_eq!(f[0], 0.25);
        imb_unpremultiply_rect_float(&mut f, 4, 1, 1);
        assert_eq!(f[0], 0.5);
    }
}

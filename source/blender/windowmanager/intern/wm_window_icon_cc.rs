// Wayland window-icon generation plan (stand-in port).
// The embedded SVG rasterisation itself is modelled: buffer clearing and
// the fit/centre geometry are real; the actual SVG paint is a named
// omission supplied by the caller's rasterizer closure.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window_icon.cc";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: embedded SVG bytes and SVG rasterizer modelled as caller closure";

/// Geometry for fitting an image into a square icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconFit { pub scale: f32, pub offset: [f32; 2], pub buffer_size: usize }
pub fn icon_fit(image_size: [f32; 2], icon_size: i32) -> Option<IconFit> {
    if icon_size <= 0 || image_size[0] == 0.0 || image_size[1] == 0.0 { return None; }
    let scale = icon_size as f32 / image_size[0].max(image_size[1]);
    let offset = [
        (icon_size as f32 - image_size[0] * scale) * 0.5,
        (icon_size as f32 - image_size[1] * scale) * 0.5,
    ];
    Some(IconFit { scale, offset, buffer_size: (icon_size as usize) * (icon_size as usize) * 4 })
}
/// Clear the buffer, then let `rasterize` paint using the computed fit.
/// Returns false (leaving a cleared buffer) when the image is degenerate,
/// matching the original early-outs for a missing/zero-size SVG.
pub fn wm_ghost_icon_generate<F: FnMut(&mut [u8], [i32; 2], f32, [f32; 2])>(
    pixels: &mut [u8], icon_size: i32, image_size: Option<[f32; 2]>, mut rasterize: F,
) -> bool {
    if icon_size <= 0 { return false; }
    let buffer_size = (icon_size as usize) * (icon_size as usize) * 4;
    let buf_len = buffer_size.min(pixels.len());
    let buf = &mut pixels[..buf_len];
    buf.fill(0);
    let Some(fit) = image_size.and_then(|s| icon_fit(s, icon_size)) else { return false };
    rasterize(buf, [icon_size, icon_size], fit.scale, fit.offset);
    true
}
/// The exported generator record (callback modelled as a tag here).
pub const WM_GHOST_ICON_GENERATOR_USER_DATA: Option<u64> = None;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fit_centres_short_axis() {
        let f = icon_fit([100.0, 50.0], 64).unwrap();
        assert_eq!(f.scale, 0.64); assert_eq!(f.offset, [0.0, 16.0]); assert_eq!(f.buffer_size, 16384);
        assert!(icon_fit([0.0, 5.0], 64).is_none());
    }
    #[test] fn degenerate_clears_only() {
        let mut b = [9u8; 16];
        assert!(!wm_ghost_icon_generate(&mut b, 2, None, |_, _, _, _| panic!()));
        assert_eq!(b, [0; 16]);
    }
}

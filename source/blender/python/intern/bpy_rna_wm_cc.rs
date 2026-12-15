//! Rust port of `source/blender/python/intern/bpy_rna_wm.cc`.
//!
//! Window-manager C-API additions: the `clipboard` getset (kept out of
//! RNA because its length can change between check and copy), draw-cursor
//! handler classmethods, and `Window.screenshot(region, use_alpha)`
//! returning an RGBA memoryview-shaped buffer, bottom row first.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_wm.cc";
pub const ORIGINAL_LINES: u32 = 294;
pub const STATUS: &str = "written-partial";
// Omitted: OS clipboard, GPU window pixel readback and CPython
// memoryview objects (C-API runtime); crop/alpha logic ported exactly.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clipboard { text: String }
impl Clipboard {
    /// Getter: empty string when no clipboard text exists upstream.
    pub fn get(&self) -> &str { &self.text }
    /// Setter coerces to bytes upstream; non-string input is an error.
    pub fn set(&mut self, value: Option<&str>) -> Result<(), &'static str> {
        match value { Some(t) => { self.text = t.to_string(); Ok(()) }
                      None => Err("clipboard expected a string") }
    }
}

pub const DRAW_CURSOR_METHODS: [(&str, &str); 2] = [
    ("draw_cursor_add", "METH_VARARGS|METH_CLASS"),   // (callback, args, space_type, region_type)
    ("draw_cursor_remove", "METH_VARARGS|METH_CLASS"), // (handler)
];
pub const CLIPBOARD_GETSET: &str = "clipboard";
pub const SCREENSHOT_METHOD: (&str, &str) = ("screenshot", "METH_VARARGS|METH_KEYWORDS");
pub const SCREENSHOT_KEYWORDS: [&str; 2] = ["region", "use_alpha"];

/// Captured pixels: shape (height, width, 4), format 'B', read-only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screenshot { pub width: usize, pub height: usize, pub rgba: Vec<u8> }
impl Screenshot {
    pub fn shape(&self) -> [usize; 3] { [self.height, self.width, 4] }
    pub fn strides(&self) -> [usize; 3] { [self.width * 4, 4, 1] }
}

/// Screenshot core: optional end-exclusive region clamped to the window
/// (inverted/out-of-range collapses to zero size), alpha forced opaque
/// unless `use_alpha`. Errors mirror the original RuntimeErrors.
pub fn window_screenshot(
    pixels: Option<(usize, usize, Vec<u8>)>, // (width, height, rgba)
    region: Option<((i32, i32), (i32, i32))>,
    use_alpha: bool,
    background_mode: bool,
) -> Result<Screenshot, &'static str> {
    if background_mode {
        return Err("Window.screenshot() is not available in background mode");
    }
    let (w, h, buf) = pixels.ok_or("Failed to read window pixels")?;
    let (mut out_w, mut out_h, mut out) = (w, h, buf);
    if let Some(((xmin, ymin), (xmax, ymax))) = region {
        let x0 = xmin.max(0);
        let y0 = ymin.max(0);
        let x1 = xmax.min(w as i32).max(x0);
        let y1 = ymax.min(h as i32).max(y0);
        let (cw, ch) = ((x1 - x0) as usize, (y1 - y0) as usize);
        if cw > 0 && ch > 0 {
            let mut cropped = Vec::with_capacity(cw * ch * 4);
            for y in 0..ch {
                let start = ((y0 as usize + y) * w + x0 as usize) * 4;
                cropped.extend_from_slice(&out[start..start + cw * 4]);
            }
            out = cropped; out_w = cw; out_h = ch;
        } else {
            out = Vec::new(); out_w = 0; out_h = 0; // shape (0, 0, 4) upstream
        }
    }
    if !use_alpha {
        for a in out.iter_mut().skip(3).step_by(4) { *a = 0xff; }
    }
    Ok(Screenshot { width: out_w, height: out_h, rgba: out })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screenshot_crop_alpha_and_errors() {
        let px = (2usize, 2usize, (0..16u8).collect::<Vec<_>>());
        let s = window_screenshot(Some(px.clone()), Some(((1, 0), (9, 1))), false, false).unwrap();
        assert_eq!(s.shape(), [1, 1, 4]);
        assert_eq!(s.rgba[3], 0xff); // alpha forced opaque
        let empty = window_screenshot(Some(px), Some(((5, 5), (2, 2))), true, false).unwrap();
        assert_eq!(empty.shape(), [0, 0, 4]);
        assert!(window_screenshot(None, None, false, true).is_err());
        assert_eq!(window_screenshot(None, None, false, false).unwrap_err(),
                   "Failed to read window pixels");
        let mut c = Clipboard::default();
        assert_eq!(c.get(), ""); c.set(Some("hi")).unwrap(); assert_eq!(c.get(), "hi");
        assert!(c.set(None).is_err());
    }
}

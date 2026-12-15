//! Screenshot operators (whole window and single editor area).
pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/screendump.cc";
pub const ORIGINAL_LINES: u32 = 286;
pub const STATUS: &str = "written-partial: GPU window pixel readback, file-selector UI and ImBuf writing omitted";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 16;

#[derive(Clone, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
    pub invoke: &'static str, pub exec: &'static str,
    pub poll: &'static str, pub check: &'static str, pub cancel: &'static str,
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Save Screenshot", idname: "SCREEN_OT_screenshot",
        description: "Capture a picture of the whole Blender window", flag: 0,
        invoke: "screenshot_invoke", exec: "screenshot_exec", poll: "screenshot_poll",
        check: "screenshot_check", cancel: "screenshot_cancel" },
    OperatorDef { name: "Save Screenshot (Editor)", idname: "SCREEN_OT_screenshot_area",
        description: "Capture a picture of an editor", flag: OPTYPE_DEPENDS_ON_CURSOR,
        invoke: "screenshot_invoke", exec: "screenshot_exec", poll: "screenshot_poll",
        check: "screenshot_check", cancel: "screenshot_cancel" },
];

/// Image format subset carried in ScreenshotData.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageFormat { pub imtype: String, pub depth: u8, pub quality: u8 }
impl Default for ImageFormat {
    fn default() -> Self { Self { imtype: "PNG".into(), depth: 8, quality: 90 } }
}
impl ImageFormat {
    pub fn extension(&self) -> &'static str {
        match self.imtype.as_str() {
            "JPEG" => ".jpg", "PNG" => ".png", "OPEN_EXR" => ".exr",
            "TIFF" => ".tif", "BMP" => ".bmp", _ => ".png",
        }
    }
}

/// ScreenshotData: pixel buffer ownership transfers to the image on exec.
#[derive(Clone, Debug)]
pub struct ScreenshotData {
    pub pixels: Option<Vec<u8>>, // RGBA8, row-major
    pub width: u32, pub height: u32,
    pub im_format: ImageFormat,
}
pub fn screenshot_data_create(width: u32, height: u32) -> ScreenshotData {
    ScreenshotData { pixels: None, width, height, im_format: ImageFormat::default() }
}
impl ScreenshotData {
    pub fn expected_bytes(&self) -> usize { (self.width as usize) * (self.height as usize) * 4 }
    pub fn set_pixels(&mut self, px: Vec<u8>) -> bool {
        if px.len() != self.expected_bytes() { return false; }
        self.pixels = Some(px); true
    }
    /// Crop to an editor rect (screenshot_area): rect in window pixels,
    /// clamped to bounds; None if empty/outside.
    pub fn crop(&self, x: i32, y: i32, w: i32, h: i32) -> Option<ScreenshotData> {
        let px = self.pixels.as_ref()?;
        let x0 = x.max(0); let y0 = y.max(0);
        let x1 = (x + w).min(self.width as i32); let y1 = (y + h).min(self.height as i32);
        if x1 <= x0 || y1 <= y0 { return None; }
        let (cw, ch) = ((x1 - x0) as u32, (y1 - y0) as u32);
        let mut out = Vec::with_capacity((cw * ch * 4) as usize);
        for row in y0..y1 {
            let start = ((row as u32 * self.width + x0 as u32) * 4) as usize;
            out.extend_from_slice(&px[start..start + (cw * 4) as usize]);
        }
        Some(ScreenshotData { pixels: Some(out), width: cw, height: ch,
                              im_format: self.im_format.clone() })
    }
}
pub fn screenshot_data_free(data: &mut ScreenshotData) { data.pixels = None; }

#[derive(Clone, Debug, Default)]
pub struct ScreenshotProps {
    pub filepath: String,
    pub full: bool,          // whole window vs area under cursor
    pub check_existing: bool,
}

/// screenshot_poll: a window must be active.
pub fn screenshot_poll(window_active: bool) -> bool { window_active }

/// Ensure filepath carries the extension matching the image type
/// (filesel ensure-ext behaviour); returns true if changed.
pub fn ensure_extension(filepath: &mut String, fmt: &ImageFormat) -> bool {
    let ext = fmt.extension();
    if filepath.to_lowercase().ends_with(ext) { return false; }
    // Replace a known image extension, otherwise append.
    for known in [".png", ".jpg", ".jpeg", ".exr", ".tif", ".tiff", ".bmp"] {
        if filepath.to_lowercase().ends_with(known) {
            let cut = filepath.len() - known.len();
            filepath.truncate(cut); break;
        }
    }
    filepath.push_str(ext); true
}

/// Default filename: blendfile stem + ".png", or "screenshot.png" unsaved.
pub fn default_filepath(blendfile_path: &str) -> String {
    if blendfile_path.is_empty() { return "screenshot.png".into(); }
    let base = blendfile_path.rsplit(['/', '\\']).next().unwrap_or(blendfile_path);
    let stem = base.strip_suffix(".blend").unwrap_or(base);
    if stem.is_empty() { "screenshot.png".into() } else { format!("{stem}.png") }
}

/// screenshot_invoke decision: direct exec when filepath preset and not
/// needing the selector; modal file-select otherwise; cancelled without area
/// for the area variant when cursor is over no area.
pub fn screenshot_invoke(props: &ScreenshotProps, area_under_cursor: bool, filepath_is_set: bool) -> OperatorStatus {
    if !props.full && !area_under_cursor { return OperatorStatus::Cancelled; }
    if filepath_is_set && !props.filepath.is_empty() { OperatorStatus::Finished }
    else { OperatorStatus::RunningModal }
}

/// screenshot_exec validation before write.
pub fn screenshot_exec_validate(data: &ScreenshotData, props: &ScreenshotProps) -> Result<String, String> {
    if data.pixels.is_none() { return Err("no pixels captured".into()); }
    if data.width == 0 || data.height == 0 { return Err("empty image".into()); }
    if props.filepath.is_empty() { return Err("no filepath".into()); }
    let mut path = props.filepath.clone();
    ensure_extension(&mut path, &data.im_format);
    Ok(path)
}

/// screenshot_check: re-ensure extension after property edits.
pub fn screenshot_check(props: &mut ScreenshotProps, fmt: &ImageFormat) -> bool {
    ensure_extension(&mut props.filepath, fmt)
}
pub fn screenshot_cancel(data: &mut ScreenshotData) { screenshot_data_free(data); }

/// Whether the draw callback shows the "check existing" style prop row:
/// only while the file selector is open (draw_check_prop upstream).
pub fn screenshot_draw_check_prop(filesel_open: bool) -> bool { filesel_open }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn operator_table() {
        assert_eq!(OPERATORS.len(), 2);
        assert_eq!(OPERATORS[1].flag, OPTYPE_DEPENDS_ON_CURSOR);
    }
    #[test] fn crop_clamps() {
        let mut d = screenshot_data_create(4, 4);
        assert!(d.set_pixels(vec![7u8; 64]));
        let c = d.crop(2, 2, 10, 10).unwrap();
        assert_eq!((c.width, c.height), (2, 2));
        assert!(d.crop(10, 10, 2, 2).is_none());
        assert!(!d.set_pixels(vec![0u8; 3]));
    }
    #[test] fn extension_rules() {
        let fmt = ImageFormat::default(); let mut p = "shot.jpg".to_string();
        assert!(ensure_extension(&mut p, &fmt)); assert_eq!(p, "shot.png");
        assert!(!ensure_extension(&mut p, &fmt));
        let mut q = "shot".to_string(); ensure_extension(&mut q, &fmt); assert_eq!(q, "shot.png");
    }
    #[test] fn default_names() {
        assert_eq!(default_filepath(""), "screenshot.png");
        assert_eq!(default_filepath("/tmp/scene.blend"), "scene.png");
    }
    #[test] fn invoke_paths() {
        let full = ScreenshotProps { filepath: "a.png".into(), full: true, check_existing: true };
        assert_eq!(screenshot_invoke(&full, false, true), OperatorStatus::Finished);
        let area = ScreenshotProps { full: false, ..full.clone() };
        assert_eq!(screenshot_invoke(&area, false, true), OperatorStatus::Cancelled);
        assert_eq!(screenshot_invoke(&full, true, false), OperatorStatus::RunningModal);
    }
}

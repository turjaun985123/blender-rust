//! Stereo-3D display modes and the set-stereo operator (stand-in port).
//! Quad drawing, RNA properties and window recreation are modelled plans.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_stereo.cc";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial: GPU quad drawing, RNA property access and window recreation modelled as plans";
pub const GLA_PIXEL_OFS: f32 = 0.375;
pub const STEREO_LEFT_ID: i32 = 0;
pub const STEREO_RIGHT_ID: i32 = 1;
pub const SCREEN_NORMAL: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StereoDisplayMode {
    Anaglyph = 0, Interlace = 1, Pageflip = 2, SideBySide = 3, TopBottom = 4,
}
pub const S3D_INTERLACE_SWAP: i16 = 1 << 0;
pub const S3D_SIDEBYSIDE_CROSSEYED: i16 = 1 << 1;
pub const S3D_SQUEEZED_FRAME: i16 = 1 << 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StereoAnaglyphType { RedCyan = 0, GreenMagenta = 1, YellowBlue = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StereoInterlaceType { Row = 0, Column = 1, Checkerboard = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stereo3dFormat {
    pub flag: i16, pub display_mode: StereoDisplayMode,
    pub anaglyph_type: StereoAnaglyphType, pub interlace_type: StereoInterlaceType,
}
impl Default for Stereo3dFormat {
    fn default() -> Self {
        Self { flag: 0, display_mode: StereoDisplayMode::Anaglyph,
            anaglyph_type: StereoAnaglyphType::RedCyan,
            interlace_type: StereoInterlaceType::Row }
    }
}
/// One textured quad vertex: (texcoord, position).
pub type StereoVertex = ([f32; 2], [f32; 2]);
fn quad(win_size: [i32; 2], origin: [f32; 2], size: [f32; 2]) -> [StereoVertex; 4] {
    let hx = GLA_PIXEL_OFS / win_size[0] as f32;
    let hy = GLA_PIXEL_OFS / win_size[1] as f32;
    [([hx, hy], origin),
     ([1.0 + hx, hy], [origin[0] + size[0], origin[1]]),
     ([1.0 + hx, 1.0 + hy], [origin[0] + size[0], origin[1] + size[1]]),
     ([hx, 1.0 + hy], [origin[0], origin[1] + size[1]])]
}
pub fn wm_stereo3d_draw_sidebyside(format: &Stereo3dFormat, win_size: [i32; 2], view: i32)
    -> [StereoVertex; 4]
{
    let cross_eyed = format.flag & S3D_SIDEBYSIDE_CROSSEYED != 0;
    let mut soffx = win_size[0] / 2;
    if view == STEREO_LEFT_ID { if !cross_eyed { soffx = 0; } }
    else if cross_eyed { soffx = 0; }
    quad(win_size, [soffx as f32, 0.0], [win_size[0] as f32 * 0.5, win_size[1] as f32])
}
pub fn wm_stereo3d_draw_topbottom(win_size: [i32; 2], view: i32) -> [StereoVertex; 4] {
    let soffy = if view == STEREO_LEFT_ID { win_size[1] as f32 * 0.5 } else { 0.0 };
    quad(win_size, [0.0, soffy], [win_size[0] as f32, win_size[1] as f32 * 0.5])
}
pub fn wm_stereo3d_is_fullscreen_required(mode: StereoDisplayMode) -> bool {
    matches!(mode, StereoDisplayMode::SideBySide | StereoDisplayMode::TopBottom)
}
/// Fullscreen-required modes stay enabled only while fullscreen; other
/// modes need stereo content unless the check is skipped.
pub fn wm_stereo3d_enabled(
    format: &Stereo3dFormat, is_fullscreen: bool, skip_stereo3d_check: bool,
    screen_stereo_required: bool,
) -> bool {
    if wm_stereo3d_is_fullscreen_required(format.display_mode) { return is_fullscreen; }
    if !skip_stereo3d_check && !screen_stereo_required { return false; }
    true
}
pub fn wm_stereo3d_mouse_offset_apply(
    format: &Stereo3dFormat, enabled: bool, win_size: [i32; 2], mouse_xy: &mut [i32; 2],
) {
    if !enabled { return; }
    match format.display_mode {
        StereoDisplayMode::SideBySide => {
            let half = win_size[0] / 2;
            if mouse_xy[0] > half { mouse_xy[0] -= half; }
            mouse_xy[0] *= 2;
        }
        StereoDisplayMode::TopBottom => {
            let half = win_size[1] / 2;
            if mouse_xy[1] > half { mouse_xy[1] -= half; }
            mouse_xy[1] *= 2;
        }
        _ => {}
    }
}
/// Operator custom data: the format being edited.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stereo3dData { pub stereo3d_format: Stereo3dFormat }
#[derive(Clone, Copy, Debug, Default)]
pub struct StereoProperties {
    pub display_mode: Option<StereoDisplayMode>,
    pub anaglyph_type: Option<StereoAnaglyphType>,
    pub interlace_type: Option<StereoInterlaceType>,
    pub use_interlace_swap: Option<bool>,
    pub use_sidebyside_crosseyed: Option<bool>,
}
/// Apply only the properties that were set; report whether any were.
pub fn wm_stereo3d_set_properties(data: &mut Stereo3dData, props: &StereoProperties) -> bool {
    let s3d = &mut data.stereo3d_format;
    let mut is_set = false;
    if let Some(v) = props.display_mode { s3d.display_mode = v; is_set = true; }
    if let Some(v) = props.anaglyph_type { s3d.anaglyph_type = v; is_set = true; }
    if let Some(v) = props.interlace_type { s3d.interlace_type = v; is_set = true; }
    if let Some(v) = props.use_interlace_swap {
        if v { s3d.flag |= S3D_INTERLACE_SWAP; } else { s3d.flag &= !S3D_INTERLACE_SWAP; }
        is_set = true;
    }
    if let Some(v) = props.use_sidebyside_crosseyed {
        if v { s3d.flag |= S3D_SIDEBYSIDE_CROSSEYED; } else { s3d.flag &= !S3D_SIDEBYSIDE_CROSSEYED; }
        is_set = true;
    }
    is_set
}
pub fn wm_stereo3d_set_init(window_format: &Stereo3dFormat) -> Stereo3dData {
    Stereo3dData { stereo3d_format: *window_format }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
#[derive(Clone, Debug, PartialEq)]
pub struct StereoSetOutcome {
    pub status: OperatorStatus,
    pub reports: Vec<(&'static str, &'static str)>,
    /// A replacement window was created and the source should close.
    pub close_source_window: bool,
    pub notify_window: bool,
}
pub struct StereoSetInputs {
    pub background: bool, pub is_fullscreen: bool, pub screen_state: i32,
    /// Result of trying to copy the window (None = creation failed).
    pub window_copy_created: bool, pub quadbuffer_supported: bool,
}
/// Execute: pageflip transitions need a fresh window; failures restore the
/// previous display mode on the source window.
pub fn wm_stereo3d_set_exec(
    window_format: &mut Stereo3dFormat, data: &Stereo3dData, inp: &StereoSetInputs,
) -> StereoSetOutcome {
    let mut out = StereoSetOutcome { status: OperatorStatus::Cancelled,
        reports: vec![], close_source_window: false, notify_window: false };
    if inp.background { return out; }
    let prev_mode = window_format.display_mode;
    *window_format = data.stereo3d_format;
    let mut ok = true;
    let mut have_dst = false;
    if prev_mode == StereoDisplayMode::Pageflip && prev_mode != window_format.display_mode {
        if inp.window_copy_created { have_dst = true; } else {
            out.reports.push(("ERROR",
                "Failed to create a window without quad-buffer support, you may experience flickering"));
            ok = false;
        }
    } else if window_format.display_mode == StereoDisplayMode::Pageflip {
        if inp.screen_state != SCREEN_NORMAL {
            out.reports.push(("ERROR", "Failed to switch to Time Sequential mode when in fullscreen"));
            ok = false;
        } else if inp.window_copy_created {
            if inp.quadbuffer_supported {
                out.reports.push(("INFO", "Quad-buffer window successfully created"));
                have_dst = true;
            } else {
                out.reports.push(("ERROR", "Quad-buffer not supported by the system"));
                ok = false;
            }
        } else {
            out.reports.push(("ERROR",
                "Failed to create a window compatible with the time sequential display method"));
            ok = false;
        }
    }
    if wm_stereo3d_is_fullscreen_required(data.stereo3d_format.display_mode) && !inp.is_fullscreen {
        out.reports.push(("INFO", "Stereo 3D Mode requires the window to be fullscreen"));
    }
    if ok {
        out.status = OperatorStatus::Finished;
        out.close_source_window = have_dst;
        out.notify_window = true;
    } else {
        window_format.display_mode = prev_mode;
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StereoInvoke { Exec, DialogPopup { width: i32 } }
pub fn wm_stereo3d_set_invoke(any_property_set: bool) -> StereoInvoke {
    if any_property_set { StereoInvoke::Exec } else { StereoInvoke::DialogPopup { width: 300 } }
}
/// Property rows shown for the current mode, in dialog order.
pub fn wm_stereo3d_set_draw(data: &Stereo3dData) -> Vec<&'static str> {
    let mut rows = vec!["display_mode"];
    match data.stereo3d_format.display_mode {
        StereoDisplayMode::Anaglyph => rows.push("anaglyph_type"),
        StereoDisplayMode::Interlace => { rows.push("interlace_type"); rows.push("use_interlace_swap"); }
        StereoDisplayMode::SideBySide => rows.push("use_sidebyside_crosseyed"),
        _ => {}
    }
    rows
}
pub fn wm_stereo3d_set_check() -> bool { true }
pub fn wm_stereo3d_set_cancel(data: Option<Stereo3dData>) -> Option<Stereo3dData> {
    drop(data); None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sidebyside_offsets() {
        let mut f = Stereo3dFormat::default();
        f.display_mode = StereoDisplayMode::SideBySide;
        assert_eq!(wm_stereo3d_draw_sidebyside(&f, [800, 600], STEREO_LEFT_ID)[0].1, [0.0, 0.0]);
        assert_eq!(wm_stereo3d_draw_sidebyside(&f, [800, 600], STEREO_RIGHT_ID)[0].1, [400.0, 0.0]);
        f.flag |= S3D_SIDEBYSIDE_CROSSEYED;
        assert_eq!(wm_stereo3d_draw_sidebyside(&f, [800, 600], STEREO_LEFT_ID)[0].1, [400.0, 0.0]);
        assert_eq!(wm_stereo3d_draw_topbottom([800, 600], STEREO_LEFT_ID)[0].1, [0.0, 300.0]);
    }
    #[test] fn enabled_and_mouse() {
        let mut f = Stereo3dFormat::default();
        f.display_mode = StereoDisplayMode::SideBySide;
        assert!(!wm_stereo3d_enabled(&f, false, false, true));
        assert!(wm_stereo3d_enabled(&f, true, false, false));
        let mut xy = [600, 10];
        wm_stereo3d_mouse_offset_apply(&f, true, [800, 600], &mut xy);
        assert_eq!(xy, [400, 10]);
    }
    #[test] fn pageflip_failure_restores_mode() {
        let mut win = Stereo3dFormat::default();
        let mut data = wm_stereo3d_set_init(&win);
        assert!(wm_stereo3d_set_properties(&mut data, &StereoProperties {
            display_mode: Some(StereoDisplayMode::Pageflip), ..Default::default() }));
        let out = wm_stereo3d_set_exec(&mut win, &data, &StereoSetInputs {
            background: false, is_fullscreen: false, screen_state: SCREEN_NORMAL,
            window_copy_created: true, quadbuffer_supported: false });
        assert_eq!(out.status, OperatorStatus::Cancelled);
        assert_eq!(win.display_mode, StereoDisplayMode::Anaglyph);
        assert_eq!(wm_stereo3d_set_draw(&data), vec!["display_mode"]);
    }
}

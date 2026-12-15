//! Splash / about popup construction plans (stand-in port).
//! Image decoding/scaling and UI block building are modelled; sizing,
//! source selection, corner rounding and layout arithmetic are real.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_splash_screen.cc";
pub const ORIGINAL_LINES: u32 = 643;
pub const STATUS: &str = "written-partial: image decode/scale, SVG logo composite, UI block/menu drawing and Rosetta sysctl modelled as inputs/plans";
pub const EVT_FILESELECT: i32 = 0x5020;

#[derive(Clone, Debug, PartialEq)]
pub struct ImBufRec { pub x: i32, pub y: i32, pub channels: i32, pub byte_data: Vec<u8> }
impl ImBufRec {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, byte_data: vec![255; (x.max(0) * y.max(0) * 4) as usize] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SplashLabel {
    pub text: String, pub x: i32, pub y: i32, pub height: i32,
    pub color: [u8; 4], pub align_right: bool, pub emboss_none: bool,
}
pub fn wm_block_splash_add_label(label: &str, x: i32, y: i32, ui_unit_y: i32)
    -> Option<SplashLabel>
{
    if label.is_empty() { return None; }
    Some(SplashLabel { text: label.to_string(), x, y, height: ui_unit_y,
        color: [255, 255, 255, 255], align_right: true, emboss_none: true })
}
/// Fade the top corners to transparent with a one-pixel AA transition.
/// Rows are bottom-to-top, so the top rows are the tail of the buffer.
pub fn wm_block_splash_image_roundcorners_add(ibuf: &mut ImBufRec, roundness: f32, ui_scale: f32) {
    let size = (roundness * ui_scale * 20.0) as i32;
    if size <= 0 || size >= ibuf.x || size >= ibuf.y || ibuf.byte_data.is_empty() { return; }
    let (w, h) = (ibuf.x, ibuf.y);
    for yy in 0..size {
        for xx in 0..size {
            let pixel = 1.0 / size as f32;
            let (u, v) = (pixel * xx as f32, pixel * yy as f32);
            let distance = (u * u + v * v).sqrt();
            // Left corner is X-flipped; right corner mirrors at the far edge.
            let row = h - size + yy;
            let left_x = size - xx - 1;
            let right_x = w - size + xx;
            let alpha = if distance > 1.0 { Some(0u8) } else {
                let fac = (1.0 - distance) * size as f32;
                if fac > 1.0 { None } else { Some((fac.clamp(0.0, 1.0) * 255.0) as u8) }
            };
            if let Some(a) = alpha {
                for px in [left_x, right_x] {
                    let off = ((row * w + px) * 4 + 3) as usize;
                    if off < ibuf.byte_data.len() { ibuf.byte_data[off] = a; }
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogoComposite { pub logo_width: f32, pub x: i32, pub y: i32 }
/// Logo placement over a project splash (fractions of image width).
pub fn wm_project_splash_logo_add(ibuf: &ImBufRec, logo_height: i32) -> LogoComposite {
    LogoComposite {
        logo_width: ibuf.x as f32 * 0.127,
        x: (ibuf.x as f32 * 0.025) as i32,
        y: ibuf.y - (ibuf.x as f32 * 0.02) as i32 - logo_height,
    }
}
pub fn wm_project_splash_image_filepath(
    project_splash_path: Option<&str>, resolved: Option<&str>,
) -> String {
    match project_splash_path {
        None | Some("") => String::new(),
        Some(_) => resolved.unwrap_or("").to_string(),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectImagePlan {
    pub crop_offset: [i32; 2], pub crop_size: [i32; 2],
    pub scaled_size: [i32; 2], pub add_logo: bool,
}
/// Crop to 2:1 around the centre, then scale to the target width.
pub fn wm_project_splash_image_load_plan(
    filepath: &str, width: i32, loaded_size: Option<[i32; 2]>, add_logo: bool,
) -> Option<ProjectImagePlan> {
    if filepath.is_empty() || width <= 0 { return None; }
    let size = loaded_size?;
    if size[0] <= 0 || size[1] <= 0 { return None; }
    let crop_size = [size[0].min(size[1] * 2), (size[1].min(size[0] / 2)).max(1)];
    Some(ProjectImagePlan {
        crop_offset: [(size[0] - crop_size[0]) / 2, (size[1] - crop_size[1]) / 2],
        crop_size,
        scaled_size: [width, (width / 2).max(1)],
        add_logo,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashSource { Project, AppTemplate, CustomEnv, Embedded }
/// Source priority: project image, app-template splash.png, custom env
/// path, embedded image. Returns source plus scaled height.
pub fn wm_block_splash_image(
    width: i32, project: Option<[i32; 2]>, template: Option<[i32; 2]>,
    custom: Option<[i32; 2]>, embedded: [i32; 2], headless: bool,
) -> Option<(SplashSource, i32, i32)> {
    if headless { return None; }
    let (source, size) = if let Some(s) = project { (SplashSource::Project, s) }
        else if let Some(s) = template { (SplashSource::AppTemplate, s) }
        else if let Some(s) = custom { (SplashSource::CustomEnv, s) }
        else { (SplashSource::Embedded, embedded) };
    if size[0] <= 0 { return None; }
    Some((source, width, (width * size[1]) / size[0]))
}
/// Banner overlay fit inside the splash box, preserving aspect.
pub fn wm_block_splash_banner_image(
    banner_size: Option<[i32; 2]>, max_width: i32, max_height: i32, headless: bool,
) -> Option<(i32, i32)> {
    if headless { return None; }
    let [mut width, mut height] = banner_size?;
    if width > 0 && height > 0 && (width > max_width || height > max_height) {
        let splash_ratio = max_width as f32 / max_height as f32;
        let banner_ratio = width as f32 / height as f32;
        if banner_ratio > splash_ratio {
            width = max_width; height = (max_width as f32 / banner_ratio) as i32;
        } else if banner_ratio < splash_ratio {
            height = max_height; width = (max_height as f32 * banner_ratio) as i32;
        } else { width = max_width; height = max_height; }
    }
    Some((width, height))
}
pub fn wm_block_splash_close(has_window: bool) -> bool { has_window }
pub fn wm_block_splash_close_on_fileselect(
    has_window: bool, queued_event_types: &[i32],
) -> bool {
    has_window && queued_event_types.contains(&EVT_FILESELECT)
}
/// Rosetta probe result mapping: translated flag, native, or unknown.
pub fn is_using_macos_rosetta(sysctl_result: Option<i32>, errno_is_enoent: bool) -> i32 {
    match sysctl_result {
        Some(v) => v,
        None if errno_is_enoent => 0,
        None => -1,
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SplashBlockPlan {
    pub block_name: &'static str,
    pub flags: Vec<&'static str>,
    pub splash_width: i32, pub splash_height: i32,
    pub image_y: f32, pub version_label: Option<SplashLabel>,
    pub banner: Option<(i32, i32)>,
    pub project_menu: Option<(String, i32, i32, i32)>, // label, x, y-ish, width
    pub layout_margin_x: i32, pub layout_width: i32, pub layout_height: f32,
    pub menu_idname: &'static str, pub quick_setup: bool,
    pub emulation_warning: Option<&'static str>,
    pub close_on_fileselect: bool, pub bounds_centered_offset: i32,
}
pub struct SplashInputs<'a> {
    pub widget_points: f32, pub ui_scale: f32, pub window_native_x: i32,
    pub image_height: i32, pub version: &'a str, pub ui_unit: [i32; 2],
    pub banner: Option<(i32, i32)>,
    pub project_name: Option<&'a str>, pub has_recent_projects: bool,
    pub preferences_exist: bool,
    pub rosetta: bool, pub windows_arm_emulation: bool, pub is_apple: bool,
}
pub fn wm_block_splash_create(inp: &SplashInputs) -> SplashBlockPlan {
    let mut splash_width = (inp.widget_points * 45.0 * inp.ui_scale) as i32;
    let max_w = (inp.window_native_x as f32 * 0.7) as i32;
    if splash_width > max_w { splash_width = max_w; }
    let splash_height = inp.image_height;
    let version_label = wm_block_splash_add_label(inp.version,
        splash_width - (8.0 * inp.ui_scale) as i32,
        splash_height - (13.0 * inp.ui_scale) as i32, inp.ui_unit[1]);
    let project_menu = if inp.project_name.is_some() || inp.has_recent_projects {
        let margin = inp.ui_unit[0] / 2;
        let width = inp.ui_unit[0] * 8;
        Some((inp.project_name.unwrap_or("Project").to_string(),
              splash_width - width - margin, margin, width))
    } else { None };
    let layout_margin_x = (inp.ui_scale * 26.0) as i32;
    let (menu_idname, quick_setup) = if inp.preferences_exist {
        ("WM_MT_splash", false)
    } else { ("WM_MT_splash_quick_setup", true) };
    let emulation_warning = if inp.rosetta || inp.windows_arm_emulation {
        Some(if inp.is_apple {
            "https://docs.blender.org/manual/en/latest/getting_started/installing/macos.html"
        } else {
            "https://docs.blender.org/manual/en/latest/getting_started/installing/windows.html"
        })
    } else { None };
    SplashBlockPlan {
        block_name: "splash",
        flags: vec!["BLOCK_LOOP", "BLOCK_KEEP_OPEN", "BLOCK_NO_WIN_CLIP"],
        splash_width, splash_height,
        image_y: 0.5 * inp.ui_unit[1] as f32,
        version_label, banner: inp.banner, project_menu,
        layout_margin_x, layout_width: splash_width - layout_margin_x * 2,
        layout_height: inp.ui_scale * 110.0,
        menu_idname, quick_setup, emulation_warning,
        close_on_fileselect: true, bounds_centered_offset: 0,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorTypeRec {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str,
}
pub fn wm_splash_invoke() -> &'static str { "OPERATOR_FINISHED" }
pub fn wm_ot_splash() -> OperatorTypeRec {
    OperatorTypeRec { name: "Splash Screen", idname: "WM_OT_splash",
        description: "Open the splash screen with release info", poll: "WM_operator_winactive" }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AboutBlockPlan {
    pub dialog_width: i32, pub logo_size: f32, pub menu_idname: &'static str,
    pub bounds_centered_offset: i32, pub flags: Vec<&'static str>,
}
pub fn wm_block_about_create(widget_points: f32, ui_scale: f32) -> AboutBlockPlan {
    let dialog_width = (widget_points * 42.0 * ui_scale) as i32;
    AboutBlockPlan { dialog_width, logo_size: 0.2 * dialog_width as f32,
        menu_idname: "WM_MT_splash_about",
        bounds_centered_offset: (22.0 * ui_scale) as i32,
        flags: vec!["BLOCK_KEEP_OPEN", "BLOCK_LOOP", "BLOCK_NO_WIN_CLIP"] }
}
pub fn wm_splash_about_invoke() -> &'static str { "OPERATOR_FINISHED" }
pub fn wm_ot_splash_about() -> OperatorTypeRec {
    OperatorTypeRec { name: "About Blender", idname: "WM_OT_splash_about",
        description: "Open a window with information about Blender", poll: "WM_operator_winactive" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_corners_fade() {
        let mut img = ImBufRec::new(100, 60);
        wm_block_splash_image_roundcorners_add(&mut img, 1.0, 1.0);
        let top_left_alpha = img.byte_data[((59 * 100) * 4 + 3) as usize];
        assert_eq!(top_left_alpha, 0);
        let centre_alpha = img.byte_data[((30 * 100 + 50) * 4 + 3) as usize];
        assert_eq!(centre_alpha, 255);
    }
    #[test] fn project_crop_and_banner() {
        let p = wm_project_splash_image_load_plan("a.png", 800, Some([1000, 1000]), true).unwrap();
        assert_eq!(p.crop_size, [1000, 500]); assert_eq!(p.scaled_size, [800, 400]);
        assert!(wm_project_splash_image_load_plan("", 800, Some([10, 10]), false).is_none());
        assert_eq!(wm_block_splash_banner_image(Some([1600, 200]), 800, 400, false), Some((800, 100)));
        assert_eq!(wm_block_splash_image(800, None, None, None, [1600, 800], false),
            Some((SplashSource::Embedded, 800, 400)));
    }
    #[test] fn splash_plan_width_clamped() {
        let plan = wm_block_splash_create(&SplashInputs {
            widget_points: 20.0, ui_scale: 1.0, window_native_x: 1000, image_height: 350,
            version: "5.0", ui_unit: [20, 20], banner: None, project_name: None,
            has_recent_projects: false, preferences_exist: false,
            rosetta: false, windows_arm_emulation: false, is_apple: false });
        assert_eq!(plan.splash_width, 700);
        assert_eq!(plan.menu_idname, "WM_MT_splash_quick_setup");
        assert!(plan.quick_setup && plan.project_menu.is_none());
        assert_eq!(wm_ot_splash().idname, "WM_OT_splash");
        assert_eq!(is_using_macos_rosetta(None, true), 0);
    }
}

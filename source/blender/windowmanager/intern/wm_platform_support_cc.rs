//! GPU platform-support gate (stand-in port).
//! File IO, GPU queries and the message box are modelled as inputs and a
//! returned plan; approval-file contents and dialog text logic are real.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_platform_support.cc";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial: GPU query, approval-file IO and GHOST message box modelled as inputs/plan";
pub const WM_PLATFORM_SUPPORT_TEXT_SIZE: usize = 1024;
pub const BLENDER_PLATFORM_SUPPORT_FILE: &str = "platform_support.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GpuSupportLevel { Supported = 0, Limited = 1, Unsupported = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuDevice { Intel, Nvidia, Ati, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostOs { Windows, Apple, Unix }
pub const GHOST_DIALOG_WARNING: u32 = 1 << 0;
pub const GHOST_DIALOG_ERROR: u32 = 1 << 1;

/// Check approval lines for `key`. Returns (approved, line_to_append).
/// Factory startup or a missing config dir never approve and never write;
/// appending only happens when not approved and `update` is set.
pub fn wm_platform_support_check_approval(
    key: &str, update: bool, factory_startup: bool,
    config_dir: Option<&str>, existing_lines: &[&str],
) -> (bool, Option<String>) {
    if factory_startup || config_dir.is_none() { return (false, None); }
    if existing_lines.iter().any(|l| *l == key) { return (true, None); }
    (false, update.then(|| format!("{key}\n")))
}
pub fn approval_filepath(config_dir: &str) -> String {
    format!("{}/{}", config_dir.trim_end_matches('/'), BLENDER_PLATFORM_SUPPORT_FILE)
}
/// Troubleshooting link for the OS/device combination.
pub fn wm_platform_support_create_link(os: HostOs, device: GpuDevice) -> String {
    let os_part = match os { HostOs::Windows => "windows/", HostOs::Apple => "apple/", HostOs::Unix => "linux/" };
    let page = match device {
        GpuDevice::Intel => "intel.html", GpuDevice::Nvidia => "nvidia.html",
        GpuDevice::Ati => "amd.html", GpuDevice::Other => "unknown.html",
    };
    let link = format!("https://docs.blender.org/manual/en/dev/troubleshooting/gpu/{os_part}{page}");
    debug_assert!(link.len() < WM_PLATFORM_SUPPORT_TEXT_SIZE);
    link
}
#[derive(Clone, Debug, PartialEq)]
pub struct SupportCheckPlan {
    pub may_continue: bool,
    pub show_message: bool,
    pub show_continue: bool,
    pub title: String,
    pub message: String,
    pub link: String,
    pub dialog_options: u32,
    /// Primary/secondary button labels when a dialog is shown.
    pub buttons: Option<(&'static str, &'static str)>,
    pub log_lines: Vec<String>,
}
pub struct SupportInputs<'a> {
    pub level: GpuSupportLevel,
    pub platform_key: &'a str,
    pub gpu_name: &'a str,
    pub backend_name: &'a str,
    pub backend_detected: bool,
    pub factory_startup: bool,
    pub background: bool,
    pub debug: bool,
    pub config_dir: Option<&'a str>,
    pub approval_lines: &'a [&'a str],
    pub os: HostOs,
    pub device: GpuDevice,
}
/// Full check: previously-approved limited platforms pass silently;
/// background mode never blocks and never shows a dialog.
pub fn wm_platform_support_perform_checks(inp: &SupportInputs) -> (SupportCheckPlan, Option<String>) {
    let mut log = vec![
        format!("Using GPU \"{}\"", inp.gpu_name),
        format!("Using Backend \"{}\"", inp.backend_name),
    ];
    // Approval is not updated in background mode.
    let (approved, append) = wm_platform_support_check_approval(
        inp.platform_key, !inp.background, inp.factory_startup, inp.config_dir, inp.approval_lines);
    if inp.level != GpuSupportLevel::Unsupported && !inp.factory_startup && approved {
        return (SupportCheckPlan { may_continue: true, show_message: false, show_continue: false,
            title: String::new(), message: String::new(), link: String::new(),
            dialog_options: 0, buttons: None, log_lines: log }, append);
    }
    let show_message = matches!(inp.level, GpuSupportLevel::Limited | GpuSupportLevel::Unsupported);
    let show_continue = inp.backend_detected && inp.level != GpuSupportLevel::Unsupported;
    let link = if inp.backend_detected { wm_platform_support_create_link(inp.os, inp.device) } else { String::new() };
    let (mut title, mut message, mut dialog_options, mut may_continue) =
        (String::new(), String::new(), 0u32, true);
    match inp.level {
        GpuSupportLevel::Supported => {}
        GpuSupportLevel::Limited => {
            title = "Blender - Limited Platform Support".into();
            message = format!("Your graphics card or driver version has limited support. It may work, but with issues.\n \nNewer graphics drivers might be available with better Blender compatibility.\n \nGraphics card:\n{}", inp.gpu_name);
            dialog_options = GHOST_DIALOG_WARNING;
        }
        GpuSupportLevel::Unsupported => {
            title = "Blender - Platform Unsupported".into();
            if inp.os == HostOs::Apple && inp.device == GpuDevice::Nvidia {
                message = "Your graphics card is not supported".into();
            } else if inp.os == HostOs::Apple {
                message = "Your graphics card or macOS version is not supported\n \nUpgrading to the latest macOS version may improve Blender support".into();
            } else {
                message = format!("Your graphics card or driver version is not supported.\n \nNewer graphics drivers might be available with better Blender compatibility.\n \nGraphics card:\n{}", inp.gpu_name);
            }
            message.push_str("\n \n");
            if !show_continue {
                message.push_str("Blender will now close.");
                dialog_options = GHOST_DIALOG_ERROR;
                may_continue = false;
            }
        }
    }
    if show_message { log.push(format!("{title}\n\n{message}\n{link}\n")); }
    let buttons = if !inp.background && show_message {
        Some(("Find Latest Drivers", if show_continue { "Continue Anyway" } else { "Exit" }))
    } else { None };
    if inp.background { may_continue = true; }
    (SupportCheckPlan { may_continue, show_message, show_continue, title, message, link,
        dialog_options, buttons, log_lines: log }, append)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn base<'a>(level: GpuSupportLevel) -> SupportInputs<'a> {
        SupportInputs { level, platform_key: "k1", gpu_name: "GPU X", backend_name: "OpenGL",
            backend_detected: true, factory_startup: false, background: false, debug: false,
            config_dir: Some("/cfg"), approval_lines: &[], os: HostOs::Unix, device: GpuDevice::Intel }
    }
    #[test] fn approved_limited_passes() {
        let mut i = base(GpuSupportLevel::Limited); i.approval_lines = &["k1"];
        let (p, append) = wm_platform_support_perform_checks(&i);
        assert!(p.may_continue && !p.show_message && append.is_none());
    }
    #[test] fn unsupported_without_backend_exits() {
        let mut i = base(GpuSupportLevel::Unsupported); i.backend_detected = false;
        let (p, _) = wm_platform_support_perform_checks(&i);
        assert!(!p.may_continue); assert_eq!(p.buttons.unwrap().1, "Exit"); assert!(p.link.is_empty());
    }
    #[test] fn background_never_blocks() {
        let mut i = base(GpuSupportLevel::Unsupported); i.background = true; i.backend_detected = false;
        let (p, append) = wm_platform_support_perform_checks(&i);
        assert!(p.may_continue && p.buttons.is_none() && append.is_none());
    }
    #[test] fn link_shape() {
        assert!(wm_platform_support_create_link(HostOs::Windows, GpuDevice::Nvidia).ends_with("windows/nvidia.html"));
        assert_eq!(approval_filepath("/cfg/"), "/cfg/platform_support.txt");
    }
}

//! Interface template: `interface_template_status.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_status.cc";
pub const ORIGINAL_LINES: u32 = 626;
pub const STATUS: &str = "written-partial: theme colours, font measuring and region drawing omitted; report banner, input-status priority and status-info logic implemented over stand-ins";

//! Status-bar templates: reports banner, input status, status info.
pub const REPORT_BANNER_MAX_WIDTH: f32 = 800.0; // times UI scale factor
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReportType { Debug, Info, Operator, Warning, Error }
impl ReportType {
    pub fn icon(self) -> &'static str { match self {
        Self::Debug => "INFO", Self::Info => "INFO", Self::Operator => "INFO",
        Self::Warning => "ERROR", Self::Error => "CANCEL" } }
    pub fn displayable(self) -> bool { self >= Self::Info }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub report_type: ReportType, pub message: String }
/// Last displayable report (BKE_reports_last_displayable).
pub fn last_displayable(reports: &[Report]) -> Option<&Report> {
    reports.iter().rev().find(|r| r.report_type.displayable()) }
#[derive(Clone, Debug, PartialEq)]
pub struct ReportBanner { pub icon: &'static str, pub message: String,
    pub width: f32, pub flash_brighten: u8 }
/// Banner hidden when the report timer expired or width factor is zero;
/// width capped, icon flashes early in the fade-out.
pub fn reports_banner(reports: &[Report], timer_active: bool, width_fac: f32,
                      text_width: f32, fade_progress: f32, ui_scale: f32) -> Option<ReportBanner> {
    if !timer_active || width_fac == 0.0 { return None; }
    let report = last_displayable(reports)?;
    let flash = if fade_progress < 0.25 { ((0.25 - fade_progress) * 4.0 * 64.0) as u8 } else { 0 };
    Some(ReportBanner { icon: report.report_type.icon(), message: report.message.clone(),
        width: text_width.min(REPORT_BANNER_MAX_WIDTH * ui_scale) * width_fac,
        flash_brighten: flash }) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputStatusItem { pub icon: &'static str, pub label: String }
fn item(icon: &'static str, label: &str) -> InputStatusItem {
    InputStatusItem { icon, label: label.into() } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AzoneKind { Region, FullScreen, ActionZone }
/// Action-zone hints depend on zone kind and modifiers.
pub fn input_status_azone(kind: AzoneKind) -> Vec<InputStatusItem> {
    match kind {
        AzoneKind::Region => vec![item("MOUSE_LMB_DRAG", "Split/Dock"),
            item("EVENT_SHIFT", ""), item("MOUSE_LMB_DRAG", "Duplicate into Window"),
            item("EVENT_CTRL", ""), item("MOUSE_LMB_DRAG", "Swap Areas")],
        AzoneKind::FullScreen => vec![item("MOUSE_LMB_DRAG", "Resize Quadrants")],
        AzoneKind::ActionZone => vec![item("MOUSE_LMB_DRAG", "")],
    } }
pub fn input_status_border(on_border: bool) -> Vec<InputStatusItem> {
    if on_border { vec![item("MOUSE_LMB_DRAG", "Resize"), item("MOUSE_RMB", "Options")] }
    else { Vec::new() } }
pub fn input_status_header(over_header: bool) -> Vec<InputStatusItem> {
    if over_header { vec![item("MOUSE_MMB_DRAG", "Pan"), item("MOUSE_RMB", "Options")] }
    else { Vec::new() } }
/// 3D-view warnings for the active object.
pub fn input_status_3dview(scale: [f32; 3]) -> Vec<InputStatusItem> {
    let mut v = Vec::new();
    if scale.iter().any(|s| *s < 0.0) {
        v.push(item("STATUS_WARNING_FILLED", "Active object has negative scale")); }
    let (min, max) = scale.iter().fold((f32::MAX, f32::MIN), |(a, b), s| (a.min(s.abs()), b.max(s.abs())));
    if max - min > 1e-4 {
        v.push(item("STATUS_WARNING_FILLED", "Active object has non-uniform scale")); }
    v }
/// Workspace status text has priority over context hints.
pub fn template_input_status(workspace_status: &[InputStatusItem],
                             context_hints: Vec<InputStatusItem>) -> Vec<InputStatusItem> {
    if !workspace_status.is_empty() { workspace_status.to_vec() } else { context_hints } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusInfo { pub scene_name: String, pub object_name: Option<String>,
    pub memory_mb: u64, pub version: String }
pub fn status_info_text(info: &StatusInfo) -> String {
    let mut s = format!("{} | {} MB | Blender {}", info.scene_name, info.memory_mb, info.version);
    if let Some(ob) = &info.object_name { s = format!("{ob} | {s}"); } s }
pub fn status_tooltip(info: &StatusInfo) -> String {
    format!("Scene: {}\nMemory: {} MB\nVersion: {}", info.scene_name, info.memory_mb, info.version) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn banner_rules() {
        let reports = vec![Report { report_type: ReportType::Debug, message: "d".into() },
                           Report { report_type: ReportType::Warning, message: "w".into() }];
        assert!(reports_banner(&reports, false, 1.0, 100.0, 0.0, 1.0).is_none());
        let b = reports_banner(&reports, true, 1.0, 5000.0, 0.0, 1.0).unwrap();
        assert_eq!(b.message, "w"); assert_eq!(b.width, 800.0); assert!(b.flash_brighten > 0);
    }
    #[test] fn input_status_priority_and_scale_warnings() {
        let ws = vec![item("NONE", "Modal")];
        assert_eq!(template_input_status(&ws, input_status_border(true))[0].label, "Modal");
        assert_eq!(input_status_3dview([-1.0, 2.0, 1.0]).len(), 2);
        assert!(input_status_3dview([1.0, 1.0, 1.0]).is_empty());
    }
}

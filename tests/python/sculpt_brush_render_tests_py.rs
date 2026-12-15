//! Sculpt brush render tests: diagonal stroke setup inside Blender, Workbench driver.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_brush_render_tests.py";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written-partial: bpy stroke/setup modelled as stroke points + mode sequence; driver args preserved";
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Area { pub area_type: String, pub spaces: Vec<String>,
    pub regions: Vec<String>, pub width: f64, pub height: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContextOverride { pub area: Option<usize>, pub region: Option<String> }
/// First VIEW_3D area/space with a WINDOW region wins.
pub fn set_view3d_context_override(areas: &[Area]) -> ContextOverride {
    let mut out = ContextOverride::default();
    for (i, area) in areas.iter().enumerate() {
        if area.area_type != "VIEW_3D" { continue; }
        if !area.spaces.iter().any(|s| s == "VIEW_3D") { continue; }
        for region in &area.regions {
            if region != "WINDOW" { continue; }
            out.area = Some(i);
            out.region = Some(region.clone());
        }
    }
    out
}
#[derive(Clone, Debug, PartialEq)]
pub struct StrokeStep { pub name: &'static str, pub mouse: (f64, f64),
    pub mouse_event: (f64, f64), pub location: (f64, f64, f64),
    pub is_start: bool, pub pressure: f64, pub time: f64, pub size: f64,
    pub x_tilt: i32, pub y_tilt: i32 }
/// Full-plane diagonal stroke, top-right to origin, 250 steps.
pub fn generate_stroke(width: f64, height: f64) -> Vec<StrokeStep> {
    let num_steps = 250;
    let start = (width, height);
    let end = (0.0, 0.0);
    let delta = ((end.0 - start.0) / (num_steps - 1) as f64,
                 (end.1 - start.1) / (num_steps - 1) as f64);
    (0..num_steps).map(|i| {
        let mouse = (start.0 + delta.0 * i as f64, start.1 + delta.1 * i as f64);
        StrokeStep { name: "stroke", mouse, mouse_event: mouse,
            location: (0.0, 0.0, 0.0), is_start: true, pressure: 1.0,
            time: 1.0, size: 1.0, x_tilt: 0, y_tilt: 0 }
    }).collect()
}
/// setup(): undo push, flip OBJECT->SCULPT (tool runtime init), stroke,
/// back to OBJECT to flush multires MDISP data before rendering.
pub fn setup_sequence() -> Vec<&'static str> {
    vec!["ed.undo_push", "object.mode_set(OBJECT)", "object.mode_set(SCULPT)",
         "sculpt.brush_stroke(override_location=True)", "object.mode_set(OBJECT)"]
}
pub fn get_arguments(filepath: &Path, output_filepath: &Path,
                     script: &Path) -> Vec<String> {
    vec!["--background".into(), "--factory-startup".into(),
        "--enable-autoexec".into(), "--debug-memory".into(),
        "--debug-exit-on-error".into(), "--console-crash-handler".into(),
        filepath.to_string_lossy().into_owned(),
        "-E".into(), "BLENDER_WORKBENCH".into(),
        "-P".into(), script.to_string_lossy().into_owned(),
        "-o".into(), output_filepath.to_string_lossy().into_owned(),
        "-f".into(), "1".into(), "-F".into(), "PNG".into()]
}
pub fn argparse_spec() -> Vec<(&'static str, bool)> {
    vec![("--blender", true), ("--testdir", true), ("--outdir", true),
         ("--oiiotool", true), ("--batch", false)]
}
#[derive(Clone, Debug, PartialEq)]
pub struct ReportConfig { pub title: &'static str, pub pixelated: bool,
    pub fail_threshold: f64, pub fail_percent: f64,
    pub reference_dir: &'static str }
pub fn report_config() -> ReportConfig {
    ReportConfig { title: "Sculpt", pixelated: true,
        fail_threshold: 2.0 / 255.0, fail_percent: 1.5,
        reference_dir: "reference" }
}
pub fn exit_code(ok: bool) -> i32 { if ok { 0 } else { 1 } }
pub fn default_outdir() -> PathBuf { PathBuf::from("sculpt_renders") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stroke_is_diagonal_250_steps() {
        let stroke = generate_stroke(800.0, 600.0);
        assert_eq!(stroke.len(), 250);
        assert_eq!(stroke[0].mouse, (800.0, 600.0));
        assert!(stroke[249].mouse.0.abs() < 1e-9);
        assert!(stroke.iter().all(|s| s.pressure == 1.0 && s.is_start));
    }
    #[test] fn context_override_picks_view3d_window() {
        let areas = vec![
            Area { area_type: "PROPERTIES".into(), spaces: vec!["PROPERTIES".into()],
                   regions: vec!["WINDOW".into()], width: 0.0, height: 0.0 },
            Area { area_type: "VIEW_3D".into(), spaces: vec!["VIEW_3D".into()],
                   regions: vec!["HEADER".into(), "WINDOW".into()],
                   width: 800.0, height: 600.0 },
        ];
        let ctx = set_view3d_context_override(&areas);
        assert_eq!(ctx.area, Some(1));
        assert_eq!(ctx.region.as_deref(), Some("WINDOW"));
    }
    #[test] fn driver_arguments_and_config() {
        let args = get_arguments(Path::new("brush.blend"), Path::new("/out/tmp"),
                                 Path::new("sculpt_brush_render_tests.py"));
        assert!(args.contains(&"BLENDER_WORKBENCH".to_string()));
        assert_eq!(report_config().fail_percent, 1.5);
        assert_eq!(setup_sequence().len(), 5);
    }
}

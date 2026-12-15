//! UI screenshot tests: redraw, screenshot to output path, quit; 1024x768 driver.
pub const ORIGINAL_PATH: &str = "tests/python/ui_screenshot_tests.py";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written-partial: in-Blender screenshot modelled as operator sequence; driver args preserved";
use std::path::Path;
/// Inside Blender: force redraw, take screenshot, quit.
pub fn screenshot_sequence(output_path: &str) -> Vec<String> {
    vec!["wm.redraw_timer(type='DRAW_WIN_SWAP', iterations=1)".into(),
         format!("screen.screenshot(filepath={output_path:?})"),
         "wm.quit_blender()".into()]
}
pub fn get_arguments(filepath: &Path, output_filepath: &Path,
                     script: &Path) -> Vec<String> {
    vec!["--no-window-focus".into(), "--window-geometry".into(),
        "0".into(), "0".into(), "1024".into(), "768".into(),
        "-noaudio".into(), "--factory-startup".into(),
        "--enable-autoexec".into(), "--debug-memory".into(),
        "--console-crash-handler".into(), "--debug-exit-on-error".into(),
        filepath.to_string_lossy().into_owned(),
        "-P".into(), script.to_string_lossy().into_owned(),
        "--".into(), format!("{}0001.png", output_filepath.display())]
}
pub fn argparse_spec() -> Vec<(&'static str, bool)> {
    vec![("--blender", true), ("--testdir", true), ("--outdir", true),
         ("--oiiotool", true), ("--batch", false)]
}
pub const REPORT_TITLE: &str = "Screenshot";
pub fn exit_code(ok: bool) -> i32 { if ok { 0 } else { 1 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn screenshot_and_driver() {
        let seq = screenshot_sequence("/out/tmp_ui0001.png");
        assert!(seq[1].contains("tmp_ui0001.png"));
        let args = get_arguments(Path::new("ui.blend"), Path::new("/out/tmp_ui"),
                                 Path::new("ui_screenshot_tests.py"));
        assert!(args.contains(&"1024".to_string()));
        assert_eq!(args.last().unwrap(), "/out/tmp_ui0001.png");
        assert_eq!(REPORT_TITLE, "Screenshot");
    }
}

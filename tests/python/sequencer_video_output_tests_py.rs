//! Sequencer video output: render movie, re-import first frame for comparison.
pub const ORIGINAL_PATH: &str = "tests/python/sequencer_video_output_tests.py";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written-partial: video render + re-import postprocess modelled as command construction";
use std::path::{Path, PathBuf};
/// Suffix deduced from the .blend filename (no access to file content).
pub fn get_movie_file_suffix(filepath: &Path) -> String {
    let stem = filepath.file_stem().unwrap_or_default().to_string_lossy();
    stem.rsplit('_').next().unwrap_or("").to_string()
}
pub fn get_arguments(filepath: &Path, output_filepath: &Path) -> Vec<String> {
    let suffix = get_movie_file_suffix(filepath);
    vec!["--background".into(), "--factory-startup".into(),
        "--enable-autoexec".into(), "--debug-memory".into(),
        "--console-crash-handler".into(), "--debug-exit-on-error".into(),
        filepath.to_string_lossy().into_owned(),
        "-o".into(), format!("{}.{suffix}", output_filepath.display()),
        "-a".into()]
}
pub fn argparse_spec() -> Vec<(&'static str, bool)> {
    vec![("--blender", true), ("--testdir", true), ("--outdir", true),
         ("--oiiotool", true), ("--batch", false)]
}
#[derive(Clone, Debug)]
pub struct TestResult { pub filepath: PathBuf, pub tmp_out_img_base: PathBuf,
    pub tmp_out_img: PathBuf }
pub struct VideoOutputReport { pub title: &'static str, pub pixelated: bool,
    pub fail_threshold: f64, pub fail_percent: f64,
    pub reference_dir: &'static str }
impl VideoOutputReport {
    pub fn new() -> Self {
        Self { title: "Sequencer CPU", pixelated: true,
               fail_threshold: 10.0 / 255.0, fail_percent: 1.0,
               reference_dir: "reference" }
    }
    /// Re-import the rendered movie as a strip (Non-Color, color_multiply
    /// 1.0001) at 1920x1080 @25% and render frame 1 to PNG. The ####
    /// mask tricks the render pipeline into expanding back to 0001.
    pub fn postprocess_command(&self, blender: &Path,
                               test: &TestResult) -> Vec<String> {
        let suffix = get_movie_file_suffix(&test.filepath);
        let video_file = format!("{}.{suffix}",
            test.tmp_out_img_base.display()).replace('\\', "/");
        let out_filename = test.tmp_out_img.file_name().unwrap_or_default()
            .to_string_lossy().replace("0001", "####");
        let out_filepath = test.tmp_out_img.with_file_name(out_filename);
        let python_expr = format!(
            "import bpy\nscene = bpy.context.scene\n\
             scene.render.resolution_x = 1920\n\
             scene.render.resolution_y = 1080\n\
             scene.render.resolution_percentage = 25\n\
             ed = scene.sequence_editor_create()\n\
             strip = ed.strips.new_movie(name='input', filepath='{video_file}', \
             channel=1, frame_start=1)\n\
             strip.colorspace_settings.name = 'Non-Color'\n\
             strip.color_multiply = 1.0001\n");
        vec![blender.to_string_lossy().into_owned(),
            "--background".into(), "--factory-startup".into(),
            "--enable-autoexec".into(), "--python-expr".into(), python_expr,
            "-o".into(), out_filepath.to_string_lossy().into_owned(),
            "-F".into(), "PNG".into(), "-f".into(), "1".into()]
    }
}
pub fn exit_code(ok: bool) -> i32 { if ok { 0 } else { 1 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn suffix_from_filename() {
        assert_eq!(get_movie_file_suffix(Path::new("export_h264.mp4.blend")),
                   "mp4");
        assert_eq!(get_movie_file_suffix(Path::new("simple_mov.blend")), "mov");
        let args = get_arguments(Path::new("simple_mov.blend"),
                                 Path::new("/out/tmp_simple"));
        assert!(args.contains(&"/out/tmp_simple.mov".to_string()));
        assert!(args.contains(&"-a".to_string()));
    }
    #[test] fn postprocess_reimports_movie() {
        let report = VideoOutputReport::new();
        let test = TestResult { filepath: PathBuf::from("simple_mov.blend"),
            tmp_out_img_base: PathBuf::from("/out/tmp_simple"),
            tmp_out_img: PathBuf::from("/out/tmp_simple0001.png") };
        let cmd = report.postprocess_command(Path::new("blender"), &test);
        let expr = cmd.iter().find(|a| a.contains("new_movie")).unwrap();
        assert!(expr.contains("tmp_simple.mov"));
        assert!(expr.contains("'Non-Color'"));
        assert!(expr.contains("1.0001"));
        assert!(cmd.iter().any(|a| a.contains("####")));
        assert_eq!(report.fail_percent, 1.0);
    }
}

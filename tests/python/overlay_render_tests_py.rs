//! Overlay render test driver: per-blend script, GPU backend, vendor thresholds.
pub const ORIGINAL_PATH: &str = "tests/python/overlay_render_tests.py";
pub const ORIGINAL_LINES: u32 = 114;
pub const STATUS: &str = "written-partial: render_report subprocess run modelled as argument/threshold construction";
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct OverlayReport { pub title: String, pub output_dir: PathBuf,
    pub oiiotool: PathBuf, pub gpu_backend: Option<String>,
    pub compare_engine: Option<(&'static str, &'static str)>,
    pub pixelated: bool, pub reference_dir: String,
    pub fail_threshold: f64, pub fail_percent: f64 }
impl OverlayReport {
    pub fn new(output_dir: PathBuf, oiiotool: PathBuf,
               variation: Option<String>) -> Self {
        Self { title: "Overlay".into(), output_dir, oiiotool,
            gpu_backend: variation, compare_engine: None, pixelated: false,
            reference_dir: String::new(), fail_threshold: 0.0, fail_percent: 0.0 }
    }
    pub fn get_render_arguments(&self, filepath: &Path,
                                base_output_filepath: &Path) -> Vec<String> {
        get_arguments(filepath, base_output_filepath, self.gpu_backend.as_deref())
    }
}
pub fn get_arguments(filepath: &Path, output_filepath: &Path,
                     gpu_backend: Option<&str>) -> Vec<String> {
    let mut arguments: Vec<String> = [
        "--no-window-focus", "--window-geometry", "0", "0", "128", "128",
        "-noaudio", "--factory-startup", "--no-native-pixels",
        "--enable-autoexec", "--debug-memory", "--console-crash-handler",
        "--debug-exit-on-error",
    ].iter().map(|s| s.to_string()).collect();
    if let Some(backend) = gpu_backend {
        arguments.extend(["--gpu-backend".into(), backend.into(),
                          "--debug-gpu-backend-no-fallback".into()]);
    }
    // Windows separators get messed up inside the python expression.
    let output_posix = output_filepath.to_string_lossy().replace('\\', "/");
    let script_filepath = Path::new("overlay")
        .join(format!("{}.py", filepath.file_stem().unwrap_or_default()
            .to_string_lossy()));
    arguments.push(filepath.to_string_lossy().into_owned());
    arguments.push("--python-expr".into());
    arguments.push(format!(
        "import bpy; bpy.context.scene.render.filepath = \"{output_posix}\""));
    arguments.push("-P".into());
    arguments.push(script_filepath.to_string_lossy().into_owned());
    arguments
}
pub struct Args { pub blender: PathBuf, pub testdir: PathBuf,
    pub outdir: PathBuf, pub oiiotool: PathBuf, pub batch: bool,
    pub gpu_backend: Option<String> }
pub fn argparse_spec() -> Vec<(&'static str, bool)> {
    vec![("--blender", true), ("--testdir", true), ("--outdir", true),
         ("--oiiotool", true), ("--batch", false), ("--gpu-backend", false)]
}
/// Vendor/backend dependent comparison tolerances.
pub fn configure(report: &mut OverlayReport, gpu_vendor: &str) {
    if report.gpu_backend.as_deref() == Some("vulkan") {
        report.compare_engine = Some(("overlay", "opengl"));
    } else {
        report.compare_engine = Some(("workbench", "opengl"));
    }
    report.pixelated = true;
    report.reference_dir = "overlay_renders".into();
    if gpu_vendor == "INTEL" {
        // Larger Point Primitive coordinate differences on Intel.
        report.fail_threshold = 0.05;
    } else if gpu_vendor == "AMD"
        && report.gpu_backend.as_deref() == Some("opengl") {
        report.fail_threshold = 0.22;
        report.fail_percent = 2.0;
    } else {
        report.fail_threshold = 0.02;
    }
}
pub fn exit_code(ok: bool) -> i32 { if ok { 0 } else { 1 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arguments_include_backend_and_script() {
        let args = get_arguments(Path::new("overlay/modes.blend"),
                                 Path::new("/out/tmp_modes"), Some("vulkan"));
        assert!(args.contains(&"--gpu-backend".to_string()));
        assert!(args.iter().any(|a| a.ends_with("modes.py")));
        assert!(args.iter().any(|a| a.contains("render.filepath")));
        let plain = get_arguments(Path::new("overlay/modes.blend"),
                                  Path::new("/out/tmp"), None);
        assert!(!plain.contains(&"--gpu-backend".to_string()));
        assert!(plain.contains(&"128".to_string()));
    }
    #[test] fn vendor_thresholds() {
        let mut intel = OverlayReport::new(PathBuf::from("o"),
            PathBuf::from("oiio"), Some("opengl".into()));
        configure(&mut intel, "INTEL");
        assert_eq!(intel.fail_threshold, 0.05);
        assert_eq!(intel.compare_engine, Some(("workbench", "opengl")));
        let mut amd = OverlayReport::new(PathBuf::from("o"),
            PathBuf::from("oiio"), Some("opengl".into()));
        configure(&mut amd, "AMD");
        assert_eq!((amd.fail_threshold, amd.fail_percent), (0.22, 2.0));
        let mut vulkan = OverlayReport::new(PathBuf::from("o"),
            PathBuf::from("oiio"), Some("vulkan".into()));
        configure(&mut vulkan, "NVIDIA");
        assert_eq!(vulkan.fail_threshold, 0.02);
        assert_eq!(vulkan.compare_engine, Some(("overlay", "opengl")));
        assert!(vulkan.pixelated);
        assert_eq!(exit_code(true), 0);
        assert_eq!(exit_code(false), 1);
    }
}

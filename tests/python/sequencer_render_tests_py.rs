//! Sequencer render tests: compositor device selection, HDR files blocklisted.
pub const ORIGINAL_PATH: &str = "tests/python/sequencer_render_tests.py";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: render_report run modelled as argument/blocklist construction";
use std::path::Path;
pub const BLOCKLIST: &[&str] = &[
    "hdr_simple_export_hlg_12bit.blend",
    "hdr_simple_export_pq_12bit.blend",
    "sdr_simple_export_p3_aces_10bit.blend",
    "hdr_simple_still_test_file.blend",
];
pub fn get_compositor_device_setter_script(execution_device: &str) -> String {
    format!("import bpy; bpy.data.scenes[0].render.compositor_device = '{execution_device}'")
}
pub fn get_arguments(filepath: &Path, output_filepath: &Path,
                     backend: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "--background", "--factory-startup", "--enable-autoexec",
        "--debug-memory", "--console-crash-handler", "--debug-exit-on-error",
    ].iter().map(|s| s.to_string()).collect();
    let execution_device = if backend != "CPU" {
        args.extend(["--gpu-backend".into(), backend.into(),
                     "--debug-gpu-backend-no-fallback".into()]);
        "GPU"
    } else { "CPU" };
    args.push(filepath.to_string_lossy().into_owned());
    args.push("--python-expr".into());
    args.push(get_compositor_device_setter_script(execution_device));
    args.push("-o".into());
    args.push(output_filepath.to_string_lossy().into_owned());
    args.extend(["-F".into(), "PNG".into(), "-f".into(), "1".into()]);
    args
}
pub fn argparse_spec() -> Vec<(&'static str, bool)> {
    vec![("--blender", true), ("--testdir", true), ("--outdir", true),
         ("--oiiotool", true), ("--batch", false), ("--gpu-backend", false)]
}
#[derive(Clone, Debug, PartialEq)]
pub struct ReportConfig { pub title: String, pub pixelated: bool,
    pub fail_threshold: f64, pub fail_percent: f64,
    pub reference_dir: &'static str, pub blocklist: &'static [&'static str] }
pub fn report_config(gpu_backend: Option<&str>) -> ReportConfig {
    let backend = gpu_backend.unwrap_or("CPU");
    ReportConfig { title: format!("Sequencer {}", backend.to_uppercase()),
        pixelated: true,
        // Default error tolerances are quite large, lower them.
        fail_threshold: 2.0 / 255.0, fail_percent: 0.01,
        reference_dir: "reference", blocklist: BLOCKLIST }
}
pub fn arguments_callback(filepath: &Path, output_filepath: &Path,
                          backend: &str) -> Vec<String> {
    get_arguments(filepath, output_filepath, backend)
}
pub fn exit_code(ok: bool) -> i32 { if ok { 0 } else { 1 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cpu_and_gpu_arguments() {
        let cpu = get_arguments(Path::new("a.blend"), Path::new("/out/tmp"), "CPU");
        assert!(cpu.iter().any(|a| a.contains("compositor_device = 'CPU'")));
        assert!(!cpu.contains(&"--gpu-backend".to_string()));
        let gpu = get_arguments(Path::new("a.blend"), Path::new("/out/tmp"), "vulkan");
        assert!(gpu.iter().any(|a| a.contains("compositor_device = 'GPU'")));
        assert!(gpu.contains(&"vulkan".to_string()));
    }
    #[test] fn config_and_blocklist() {
        assert_eq!(BLOCKLIST.len(), 4);
        let config = report_config(None);
        assert_eq!(config.title, "Sequencer CPU");
        assert_eq!(config.fail_percent, 0.01);
        assert_eq!(report_config(Some("metal")).title, "Sequencer METAL");
    }
}

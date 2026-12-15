//! Workbench render-test driver: argument construction, blocklists and
//! platform/vendor threshold decisions over stand-in report types.

pub const ORIGINAL_PATH: &str = "tests/python/workbench_render_tests.py";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial: bpy scene setup and render_report execution replaced by stand-in report/driver types; arguments, blocklists and threshold logic preserved";

pub const BLOCKLIST_VULKAN: &[&str] = &["image_log.blend"];
pub const BLOCKLIST_AMD_VK: &[&str] = &[".*"];
pub const BLOCKLIST_NON_RT: &[&str] = &["shadows_rt.blend"];
pub const BASE_BLOCKLIST: &[&str] = &[
    "raycast_hit.blend", "raycast_normal.blend", "raycast_position.blend", "raycast_bump.blend",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneSettings {
    pub engine: String,
    pub shading_light: String,
    pub shading_color_type: String,
    pub hair_type: String,
    pub skip_setup: bool,
    pub disable_rt: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Preferences { pub use_rt_shadows: bool }

pub fn setup(scenes: &mut [SceneSettings], prefs: &mut Preferences) {
    let disable_rt = scenes.first().map(|s| s.disable_rt).unwrap_or(false);
    prefs.use_rt_shadows = !disable_rt;
    for scene in scenes.iter_mut() {
        if scene.skip_setup { continue; }
        scene.engine = "BLENDER_WORKBENCH".into();
        scene.shading_light = "STUDIO".into();
        scene.shading_color_type = "TEXTURE".into();
        scene.hair_type = "STRIP".into();
    }
}

pub fn get_arguments(filepath: &str, output_filepath: &str, gpu_backend: Option<&str>, script_path: &str) -> Vec<String> {
    let mut arguments: Vec<String> = [
        "--background", "--factory-startup", "--enable-autoexec", "--debug-memory",
        "--console-crash-handler", "--debug-exit-on-error",
    ].iter().map(|s| s.to_string()).collect();
    if let Some(backend) = gpu_backend {
        arguments.push("--gpu-backend".into());
        arguments.push(backend.to_string());
        arguments.push("--debug-gpu-backend-no-fallback".into());
    }
    arguments.extend([
        filepath.to_string(), "-E".into(), "BLENDER_WORKBENCH".into(),
        "-P".into(), script_path.to_string(), "-o".into(), output_filepath.to_string(),
        "-F".into(), "PNG".into(), "-f".into(), "1".into(),
    ]);
    arguments
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Args {
    pub blender: String,
    pub testdir: String,
    pub outdir: String,
    pub oiiotool: String,
    pub batch: bool,
    pub gpu_backend: Option<String>,
}
pub const ARGUMENT_SPEC: &[(&str, bool)] = &[
    ("--blender", true), ("--testdir", true), ("--outdir", true),
    ("--oiiotool", true), ("--batch", false), ("--gpu-backend", false),
];
pub fn create_argparse(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let flag = argv[i].as_str();
        let mut take_value = |args: &Args| -> Result<String, String> {
            let _ = args;
            i += 1;
            argv.get(i).cloned().ok_or_else(|| format!("missing value for {}", flag))
        };
        match flag {
            "--blender" => args.blender = take_value(&args)?,
            "--testdir" => args.testdir = take_value(&args)?,
            "--outdir" => args.outdir = take_value(&args)?,
            "--oiiotool" => args.oiiotool = take_value(&args)?,
            "--gpu-backend" => args.gpu_backend = Some(take_value(&args)?),
            "--batch" => args.batch = true,
            other => return Err(format!("unknown argument {}", other)),
        }
        i += 1;
    }
    for (flag, required) in ARGUMENT_SPEC {
        if *required {
            let value = match *flag {
                "--blender" => &args.blender, "--testdir" => &args.testdir,
                "--outdir" => &args.outdir, _ => &args.oiiotool,
            };
            if value.is_empty() { return Err(format!("{} is required", flag)); }
        }
    }
    Ok(args)
}

#[derive(Clone, Debug, PartialEq)]
pub struct GpuInfo { pub device_type: String, pub ray_query_support: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct WorkbenchReport {
    pub title: String,
    pub output_dir: String,
    pub oiiotool: String,
    pub gpu_backend: Option<String>,
    pub blocklist: Vec<String>,
    pub engine: String,
    pub pixelated: bool,
    pub reference_dir: String,
    pub fail_threshold: Option<f64>,
    pub fail_percent: Option<f64>,
}
impl WorkbenchReport {
    pub fn new(title: &str, output_dir: &str, oiiotool: &str, variation: Option<&str>, blocklist: Vec<String>) -> Self {
        Self { title: title.into(), output_dir: output_dir.into(), oiiotool: oiiotool.into(),
            gpu_backend: variation.map(|v| v.to_string()), blocklist, engine: String::new(),
            pixelated: false, reference_dir: String::new(), fail_threshold: None, fail_percent: None }
    }
    pub fn get_render_arguments(&self, filepath: &str, base_output_filepath: &str, script_path: &str) -> Vec<String> {
        get_arguments(filepath, base_output_filepath, self.gpu_backend.as_deref(), script_path)
    }
    pub fn set_compare_engine(&mut self, engine: &str, _fallback: &str) { self.engine = engine.to_string(); }
    pub fn set_pixelated(&mut self, value: bool) { self.pixelated = value; }
    pub fn set_reference_dir(&mut self, dir: &str) { self.reference_dir = dir.to_string(); }
    pub fn set_fail_threshold(&mut self, value: f64) { self.fail_threshold = Some(value); }
    pub fn set_fail_percent(&mut self, value: f64) { self.fail_percent = Some(value); }
    pub fn is_blocked(&self, filename: &str) -> bool {
        self.blocklist.iter().any(|pattern| pattern == ".*" || pattern == filename)
    }
}

pub fn build_report(args: &Args, gpu_info: &GpuInfo, vendor_blocklist_disabled: bool, platform: &str) -> WorkbenchReport {
    let mut blocklist: Vec<String> = BASE_BLOCKLIST.iter().map(|s| s.to_string()).collect();
    if args.gpu_backend.as_deref() == Some("vulkan") {
        blocklist.extend(BLOCKLIST_VULKAN.iter().map(|s| s.to_string()));
    }
    if !vendor_blocklist_disabled && gpu_info.device_type == "AMD" && args.gpu_backend.as_deref() == Some("vulkan") {
        blocklist.extend(BLOCKLIST_AMD_VK.iter().map(|s| s.to_string()));
    }
    if !gpu_info.ray_query_support {
        blocklist.extend(BLOCKLIST_NON_RT.iter().map(|s| s.to_string()));
    }
    let mut report = WorkbenchReport::new("Workbench", &args.outdir, &args.oiiotool, args.gpu_backend.as_deref(), blocklist);
    if args.gpu_backend.as_deref() == Some("vulkan") {
        report.set_compare_engine("workbench", "opengl");
    } else {
        report.set_compare_engine("eevee", "opengl");
    }
    report.set_pixelated(true);
    report.set_reference_dir("workbench_renders");
    let test_dir_name = args.testdir.rsplit('/').next().unwrap_or("");
    if test_dir_name.starts_with("hair") && platform == "Darwin" {
        report.set_fail_threshold(0.050);
    }
    if test_dir_name.starts_with("openvdb") {
        report.set_fail_threshold(0.04);
    }
    if test_dir_name.starts_with("hair") && gpu_info.device_type == "AMD" && args.gpu_backend.as_deref() == Some("opengl") {
        report.set_fail_threshold(0.11);
        report.set_fail_percent(3.0);
    }
    report
}

pub fn main_with<F>(argv: &[String], gpu_info: &GpuInfo, platform: &str, run: F) -> i32
where F: FnOnce(&WorkbenchReport, &Args) -> bool {
    let args = match create_argparse(argv) { Ok(a) => a, Err(_) => return 2 };
    let disabled = std::env::var_os("BLENDER_TEST_IGNORE_VENDOR_BLOCKLIST").is_some();
    let report = build_report(&args, gpu_info, disabled, platform);
    if run(&report, &args) { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args() -> Args {
        Args { blender: "blender".into(), testdir: "/tests/hair".into(), outdir: "/out".into(),
            oiiotool: "oiiotool".into(), batch: false, gpu_backend: Some("vulkan".into()) }
    }
    #[test]
    fn render_arguments_include_backend() {
        let argv = get_arguments("a.blend", "a", Some("vulkan"), "script.py");
        assert!(argv.windows(2).any(|w| w == ["--gpu-backend", "vulkan"]));
        assert_eq!(argv.last().map(|s| s.as_str()), Some("1"));
    }
    #[test]
    fn amd_vulkan_blocklist_and_thresholds() {
        let info = GpuInfo { device_type: "AMD".into(), ray_query_support: false };
        let report = build_report(&args(), &info, false, "Linux");
        assert!(report.is_blocked("anything.blend"));
        assert!(report.blocklist.iter().any(|b| b == "shadows_rt.blend"));
        assert_eq!(report.engine, "workbench");
    }
    #[test]
    fn setup_skips_marked_scenes() {
        let mut scenes = vec![SceneSettings::default(), SceneSettings { skip_setup: true, ..Default::default() }];
        let mut prefs = Preferences::default();
        setup(&mut scenes, &mut prefs);
        assert_eq!(scenes[0].engine, "BLENDER_WORKBENCH");
        assert!(scenes[1].engine.is_empty());
        assert!(prefs.use_rt_shadows);
    }
}

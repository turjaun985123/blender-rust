//! Cycles standalone renderer: CLI parsing, session lifecycle and
//! interactive GUI callbacks. Session/Device/USD/OpenGL window are
//! stand-ins; option validation and camera interaction are real.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/cycles_standalone.cpp";
pub const ORIGINAL_LINES: u32 = 583;
pub const STATUS: &str = "written-partial: Session/Device/USD readers and OpenGL window are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { None, Cpu, Cuda, Optix, Hip, Metal, OneApi, Multi }

impl DeviceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "NONE", Self::Cpu => "CPU", Self::Cuda => "CUDA",
            Self::Optix => "OPTIX", Self::Hip => "HIP",
            Self::Metal => "METAL", Self::OneApi => "ONEAPI",
            Self::Multi => "MULTI",
        }
    }
    pub fn from_string(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "CPU" => Self::Cpu, "CUDA" => Self::Cuda,
            "OPTIX" => Self::Optix, "HIP" => Self::Hip,
            "METAL" => Self::Metal, "ONEAPI" => Self::OneApi,
            "MULTI" => Self::Multi, _ => Self::None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub device_type: DeviceType,
    pub description: String,
    pub display_device: bool,
    pub meets_driver_requirement: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadingSystem { Svm, Osl }

#[derive(Clone, Debug)]
pub struct SessionParams {
    pub background: bool,
    pub samples: i32,
    pub threads: i32,
    pub use_auto_tile: bool,
    pub tile_size: i32,
    pub use_profiling: bool,
    pub device: Option<DeviceInfo>,
}
impl Default for SessionParams {
    fn default() -> Self {
        Self { background: false, samples: 0, threads: 0,
            use_auto_tile: false, tile_size: 0, use_profiling: false,
            device: None }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SceneParams { pub shading_system: ShadingSystem }
impl Default for SceneParams {
    fn default() -> Self { Self { shading_system: ShadingSystem::Svm } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32,
    pub full_width: i32, pub full_height: i32,
}

// ---- Camera transform -----------------------------------------------------

pub type Transform = [[f32; 4]; 4];
pub fn transform_identity() -> Transform {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn transform_multiply(a: &Transform, b: &Transform) -> Transform {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn transform_translate(t: [f32; 3]) -> Transform {
    let mut m = transform_identity();
    m[0][3] = t[0]; m[1][3] = t[1]; m[2][3] = t[2];
    m
}
pub fn transform_rotate(angle_rad: f32, axis: [f32; 3]) -> Transform {
    let len = (axis[0] * axis[0] + axis[1] * axis[1]
        + axis[2] * axis[2]).sqrt();
    if len == 0.0 { return transform_identity(); }
    let (x, y, z) = (axis[0] / len, axis[1] / len, axis[2] / len);
    let (s, c) = angle_rad.sin_cos();
    let t = 1.0 - c;
    [[t * x * x + c, t * x * y - s * z, t * x * z + s * y, 0.0],
     [t * x * y + s * z, t * y * y + c, t * y * z - s * x, 0.0],
     [t * x * z - s * y, t * y * z + s * x, t * z * z + c, 0.0],
     [0.0, 0.0, 0.0, 1.0]]
}
pub fn deg2radf(deg: f32) -> f32 { deg * (std::f32::consts::PI / 180.0) }

#[derive(Clone, Debug)]
pub struct Camera {
    pub full_width: i32,
    pub full_height: i32,
    pub matrix: Transform,
    pub need_flags_update: bool,
    pub need_device_update: bool,
    pub viewplane_computed: bool,
}
impl Default for Camera {
    fn default() -> Self {
        Self { full_width: 0, full_height: 0,
            matrix: transform_identity(), need_flags_update: false,
            need_device_update: false, viewplane_computed: false }
    }
}
impl Camera {
    pub fn compute_auto_viewplane(&mut self) {
        self.viewplane_computed = true;
    }
    fn tag_update(&mut self) {
        self.need_flags_update = true;
        self.need_device_update = true;
    }
}

// ---- Session stand-in -----------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub fraction: f64,
    pub status: String,
    pub substatus: String,
    pub total_time: f64,
    pub sample_time: f64,
    pub cancelled: Option<String>,
}

pub trait Session {
    fn camera(&mut self) -> &mut Camera;
    fn integrator_max_bounce(&mut self) -> &mut i32;
    fn progress(&mut self) -> &mut Progress;
    fn set_display_driver(&mut self);
    fn set_output_driver(&mut self, filepath: &str, pass: &str);
    fn set_progress_callback(&mut self, kind: ProgressCallbackKind);
    fn create_pass(&mut self, name: &str, pass_type: &str);
    fn reset(&mut self, params: &SessionParams, buffer: BufferParams);
    fn start(&mut self);
    fn wait(&mut self);
    fn draw(&mut self);
    fn set_pause(&mut self, pause: bool);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressCallbackKind { PrintStatus, WindowRedraw }

pub trait SceneLoader {
    fn load_xml(&mut self, filepath: &str, camera: &mut Camera);
    fn load_usd(&mut self, filepath: &str, camera: &mut Camera);
}

#[derive(Clone, Debug)]
pub struct Options {
    pub filepath: String,
    pub width: i32,
    pub height: i32,
    pub scene_params: SceneParams,
    pub session_params: SessionParams,
    pub quiet: bool,
    pub show_help: bool,
    pub interactive: bool,
    pub pause: bool,
    pub output_filepath: String,
    pub output_pass: String,
}
impl Default for Options {
    fn default() -> Self {
        Self { filepath: String::new(), width: 1024, height: 512,
            scene_params: SceneParams::default(),
            session_params: SessionParams::default(), quiet: false,
            show_help: false, interactive: false, pause: false,
            output_filepath: String::new(), output_pass: String::new() }
    }
}

impl Options {
    pub fn buffer_params(&self) -> BufferParams {
        BufferParams { width: self.width, height: self.height,
            full_width: self.width, full_height: self.height }
    }
}

// ---- Status printing --------------------------------------------------------

pub struct SessionPrinter { pub max_len: usize }
impl Default for SessionPrinter {
    fn default() -> Self { Self { max_len: 0 } }
}
impl SessionPrinter {
    /// Carriage-return overwrite, padded to the longest previous line.
    pub fn session_print(&mut self, text: &str) -> String {
        self.max_len = self.max_len.max(text.len());
        format!("\r{text}{}", " ".repeat(self.max_len - text.len()))
    }
    pub fn session_print_status(&mut self, progress: &Progress) -> String {
        let mut status = progress.status.clone();
        if !progress.substatus.is_empty() {
            status += &format!(": {}", progress.substatus);
        }
        let line = format!("Progress {:05.2}   {status}",
            progress.fraction * 100.0);
        self.session_print(&line)
    }
}

// ---- Scene / session init ---------------------------------------------------

pub fn scene_init(options: &mut Options, session: &mut dyn Session,
                  loader: &mut dyn SceneLoader, with_usd: bool) {
    // USD for anything not ending in .xml (case-insensitive), when built.
    let is_xml = options.filepath.to_ascii_lowercase().ends_with(".xml");
    if with_usd && !is_xml {
        loader.load_usd(&options.filepath.clone(), session.camera());
    } else {
        loader.load_xml(&options.filepath.clone(), session.camera());
    }
    if options.width != 0 && options.height != 0 {
        session.camera().full_width = options.width;
        session.camera().full_height = options.height;
    } else {
        options.width = session.camera().full_width;
        options.height = session.camera().full_height;
    }
    session.camera().compute_auto_viewplane();
}

pub fn session_init(options: &mut Options, session: &mut dyn Session,
                    loader: &mut dyn SceneLoader,
                    with_gui: bool, with_usd: bool) {
    options.output_pass = "combined".into();
    if with_gui && !options.session_params.background {
        session.set_display_driver();
    }
    if !options.output_filepath.is_empty() {
        session.set_output_driver(&options.output_filepath.clone(),
            &options.output_pass.clone());
    }
    if options.session_params.background && !options.quiet {
        session.set_progress_callback(ProgressCallbackKind::PrintStatus);
    } else if with_gui {
        session.set_progress_callback(ProgressCallbackKind::WindowRedraw);
    }
    scene_init(options, session, loader, with_usd);
    session.create_pass(&options.output_pass.clone(), "PASS_COMBINED");
    let buffer = options.buffer_params();
    session.reset(&options.session_params.clone(), buffer);
    session.start();
}

pub fn session_exit(options: &Options, printer: &mut SessionPrinter)
    -> Option<String> {
    if options.session_params.background && !options.quiet {
        Some(format!("{}\n", printer.session_print("Finished Rendering.")))
    } else { None }
}

// ---- GUI callbacks ------------------------------------------------------------

pub struct DisplayInfoState { pub latency: f64, pub last: f64 }
impl Default for DisplayInfoState {
    fn default() -> Self { Self { latency: 0.0, last: 0.0 } }
}

pub fn display_info(state: &mut DisplayInfoState, options: &Options,
                    progress: &Progress, elapsed: f64) -> String {
    state.latency = elapsed - state.last;
    state.last = elapsed;
    let mut status = progress.status.clone();
    if !progress.substatus.is_empty() {
        status += &format!(": {}", progress.substatus);
    }
    format!("{status}        Time: {:.2}        Latency: {:.4}        \
             Progress: {:05.2}        Average: {:.4}        Interactive: {}",
        progress.total_time, state.latency, progress.fraction * 100.0,
        progress.sample_time,
        if options.interactive { "On" } else { "Off" })
}

pub fn motion(options: &Options, session: &mut dyn Session,
              x: i32, y: i32, button: i32) {
    if !options.interactive { return; }
    let mut matrix = session.camera().matrix;
    if button == 0 {
        // Translate.
        let translate = [x as f32 * 0.01, -(y as f32 * 0.01), 0.0];
        matrix = transform_multiply(&matrix, &transform_translate(translate));
    } else if button == 2 {
        // Rotate around Y then X.
        matrix = transform_multiply(&matrix,
            &transform_rotate(deg2radf(x as f32 * 0.1), [0.0, 1.0, 0.0]));
        matrix = transform_multiply(&matrix,
            &transform_rotate(deg2radf(y as f32 * 0.1), [1.0, 0.0, 0.0]));
    } else {
        // Upstream still resets for other buttons.
    }
    session.camera().matrix = matrix;
    session.camera().tag_update();
    let buffer = options.buffer_params();
    session.reset(&options.session_params.clone(), buffer);
}

pub fn resize(options: &mut Options, session: Option<&mut dyn Session>,
              width: i32, height: i32) {
    options.width = width;
    options.height = height;
    if let Some(session) = session {
        session.camera().full_width = width;
        session.camera().full_height = height;
        session.camera().compute_auto_viewplane();
        session.camera().tag_update();
        let buffer = options.buffer_params();
        session.reset(&options.session_params.clone(), buffer);
    }
}

pub fn keyboard(options: &mut Options, session: &mut dyn Session, key: u8) {
    match key {
        b'h' => options.show_help = !options.show_help,
        b'r' => {
            let buffer = options.buffer_params();
            session.reset(&options.session_params.clone(), buffer);
        }
        27 => session.progress().cancelled = Some("Canceled".into()),
        b'p' => {
            options.pause = !options.pause;
            session.set_pause(options.pause);
        }
        b'i' => options.interactive = !options.interactive,
        b'w' | b'a' | b's' | b'd' if options.interactive => {
            let translate = match key {
                b'w' => [0.0, 0.0, 0.1],
                b's' => [0.0, 0.0, -0.1],
                b'a' => [-0.1, 0.0, 0.0],
                _ => [0.1, 0.0, 0.0],
            };
            let matrix = transform_multiply(&session.camera().matrix,
                &transform_translate(translate));
            session.camera().matrix = matrix;
            session.camera().tag_update();
            let buffer = options.buffer_params();
            session.reset(&options.session_params.clone(), buffer);
        }
        b'0'..=b'3' if options.interactive => {
            *session.integrator_max_bounce() = i32::from(key - b'0');
            let buffer = options.buffer_params();
            session.reset(&options.session_params.clone(), buffer);
        }
        _ => {}
    }
}

// ---- CLI parsing ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgDecl {
    pub name: &'static str,
    pub metavar: Option<&'static str>,
    pub help: &'static str,
    pub osl_only: bool,
}
pub const USAGE: &str = "cycles [options] file.xml";
pub const ARGUMENTS: &[ArgDecl] = &[
    ArgDecl { name: "--device", metavar: Some("DEVICE"),
        help: "Devices to use: ", osl_only: false },
    ArgDecl { name: "--shadingsys", metavar: Some("SHADINGSYSTEM"),
        help: "Shading system to use: svm, osl", osl_only: true },
    ArgDecl { name: "--background", metavar: None,
        help: "Render in background, without user interface", osl_only: false },
    ArgDecl { name: "--quiet", metavar: None,
        help: "In background mode, don't print progress messages", osl_only: false },
    ArgDecl { name: "--samples", metavar: Some("SAMPLES"),
        help: "Number of samples to render", osl_only: false },
    ArgDecl { name: "--output", metavar: Some("OUTPUT"),
        help: "File path to write output image", osl_only: false },
    ArgDecl { name: "--threads", metavar: Some("THREADS"),
        help: "CPU Rendering Threads", osl_only: false },
    ArgDecl { name: "--width", metavar: Some("WIDTH"),
        help: "Image width in pixelx", osl_only: false },
    ArgDecl { name: "--height", metavar: Some("HEIGHT"),
        help: "Image height in pixel", osl_only: false },
    ArgDecl { name: "--tile-size", metavar: Some("TILE_SIZE"),
        help: "Tile size in pixels", osl_only: false },
    ArgDecl { name: "--list-devices", metavar: None,
        help: "List information about all available devices", osl_only: false },
    ArgDecl { name: "--profile", metavar: None,
        help: "Enable profile logging", osl_only: false },
    ArgDecl { name: "--log-level", metavar: Some("LEVEL"),
        help: "Log verbosity: fatal, error, warning, info, stats, debug",
        osl_only: false },
    ArgDecl { name: "--help", metavar: None,
        help: "Print help message", osl_only: false },
    ArgDecl { name: "--version", metavar: None,
        help: "Print version number", osl_only: false },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseOutcome {
    Run(Box<Options>),
    /// Print and exit with this code (help/version/list/error).
    Exit { code: i32, stdout: String, stderr: String },
}

pub struct ParseEnvironment {
    pub available_types: Vec<DeviceType>,
    pub available_devices: Vec<DeviceInfo>,
    pub with_osl: bool,
    pub with_gui: bool,
    pub version_string: String,
}

fn atoi(text: &str) -> i32 {
    // C atoi: leading whitespace/sign/digits, 0 when none.
    let text = text.trim_start();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let number: String = digits.chars().take_while(|c| c.is_ascii_digit()).collect();
    sign * number.parse::<i32>().unwrap_or(0)
}

pub fn device_names(types: &[DeviceType]) -> String {
    types.iter().map(|t| t.as_str()).collect::<Vec<_>>().join(", ")
}

pub fn options_parse(argv: &[String], env: &ParseEnvironment) -> ParseOutcome {
    let mut options = Options::default();
    let mut device_name = "CPU".to_string();
    let mut shading_name = "svm".to_string();
    let mut list = false;
    let mut help = false;
    let mut profile = false;
    let mut version = false;
    let mut log_level = String::new();

    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        let mut value = |i: &mut usize| -> Option<String> {
            *i += 1;
            argv.get(*i).cloned()
        };
        match arg {
            "--device" => if let Some(v) = value(&mut i) { device_name = v; },
            "--shadingsys" if env.with_osl => {
                if let Some(v) = value(&mut i) { shading_name = v; }
            }
            "--background" => options.session_params.background = true,
            "--quiet" => options.quiet = true,
            "--samples" => if let Some(v) = value(&mut i) {
                options.session_params.samples = atoi(&v);
            },
            "--output" => if let Some(v) = value(&mut i) {
                options.output_filepath = v;
            },
            "--threads" => if let Some(v) = value(&mut i) {
                options.session_params.threads = atoi(&v);
            },
            "--width" => if let Some(v) = value(&mut i) {
                options.width = atoi(&v);
            },
            "--height" => if let Some(v) = value(&mut i) {
                options.height = atoi(&v);
            },
            "--tile-size" => if let Some(v) = value(&mut i) {
                options.session_params.tile_size = atoi(&v);
            },
            "--list-devices" => list = true,
            "--profile" => profile = true,
            "--log-level" => if let Some(v) = value(&mut i) { log_level = v; },
            "--help" => help = true,
            "--version" => version = true,
            _ if arg.starts_with('-') => {
                return ParseOutcome::Exit { code: 1, stdout: String::new(),
                    stderr: format!("Unknown argument: {arg}\n") };
            }
            _ => options.filepath = arg.to_string(),
        }
        i += 1;
    }
    let _ = log_level; // log_level_set() in the original

    if list {
        let mut out = String::from("Devices:\n");
        for info in &env.available_devices {
            out.push_str(&format!("    {:<10}{}{}{}\n",
                info.device_type.as_str(), info.description,
                if info.display_device { " (display)" } else { "" },
                if info.meets_driver_requirement { "" }
                else { " (driver outdated)" }));
        }
        return ParseOutcome::Exit { code: 0, stdout: out, stderr: String::new() };
    }
    if version {
        return ParseOutcome::Exit { code: 0,
            stdout: format!("{}\n", env.version_string), stderr: String::new() };
    }
    if help || options.filepath.is_empty() {
        return ParseOutcome::Exit { code: 0,
            stdout: format!("Usage: {USAGE}\nDevices to use: {}\n",
                device_names(&env.available_types)),
            stderr: String::new() };
    }

    options.session_params.use_profiling = profile;
    if shading_name == "osl" {
        options.scene_params.shading_system = ShadingSystem::Osl;
    } else if shading_name == "svm" {
        options.scene_params.shading_system = ShadingSystem::Svm;
    }
    if !env.with_gui {
        options.session_params.background = true;
    }
    if options.session_params.tile_size > 0 {
        options.session_params.use_auto_tile = true;
    }

    let device_type = DeviceType::from_string(&device_name);
    let mut device_available = false;
    let mut device_driver_outdated = false;
    for info in env.available_devices.iter()
        .filter(|d| d.device_type == device_type) {
        if info.meets_driver_requirement {
            options.session_params.device = Some(info.clone());
            device_available = true;
            break;
        }
        device_driver_outdated = true;
    }

    let error = |message: String| ParseOutcome::Exit {
        code: 1, stdout: String::new(), stderr: message };
    if options.session_params.device.is_none() || !device_available {
        if device_driver_outdated {
            return error(format!("Device driver outdated: {device_name}\n"));
        }
        return error(format!("Unknown device: {device_name}\n"));
    }
    if env.with_osl && shading_name != "osl" && shading_name != "svm" {
        return error(format!("Unknown shading system: {shading_name}\n"));
    }
    if env.with_osl
        && options.scene_params.shading_system == ShadingSystem::Osl
        && device_type != DeviceType::Cpu {
        return error("OSL shading system only works with CPU device\n".into());
    }
    if options.session_params.samples < 0 {
        return error(format!("Invalid number of samples: {}\n",
            options.session_params.samples));
    }
    if options.filepath.is_empty() {
        return error("No file path specified\n".into());
    }
    ParseOutcome::Run(Box::new(options))
}

/// Window title for GUI mode: `Cycles: <filename>`.
pub fn window_title(filepath: &str) -> String {
    let filename = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    format!("Cycles: {filename}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainMode { Background, Window }

pub fn main_mode(options: &Options, with_gui: bool) -> MainMode {
    if !with_gui || options.session_params.background {
        MainMode::Background
    } else { MainMode::Window }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn env() -> ParseEnvironment {
        ParseEnvironment {
            available_types: vec![DeviceType::Cpu, DeviceType::Cuda],
            available_devices: vec![
                DeviceInfo { device_type: DeviceType::Cpu,
                    description: "CPU".into(), display_device: false,
                    meets_driver_requirement: true },
                DeviceInfo { device_type: DeviceType::Cuda,
                    description: "GPU".into(), display_device: true,
                    meets_driver_requirement: false },
            ],
            with_osl: true, with_gui: true,
            version_string: "Cycles 4.x".into(),
        }
    }
    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn parse_defaults_and_flags() {
        let ParseOutcome::Run(options) = options_parse(
            &argv(&["--background", "--samples", "64", "--tile-size", "256",
                    "--output", "out.png", "scene.xml"]), &env())
            else { panic!("expected run") };
        assert_eq!((options.width, options.height), (1024, 512));
        assert_eq!(options.session_params.samples, 64);
        assert!(options.session_params.use_auto_tile);
        assert_eq!(options.output_filepath, "out.png");
    }
    #[test]
    fn parse_errors() {
        let ParseOutcome::Exit { stderr, .. } = options_parse(
            &argv(&["--device", "CUDA", "scene.xml"]), &env())
            else { panic!("expected exit") };
        assert!(stderr.contains("driver outdated"));
        let ParseOutcome::Exit { stderr, .. } = options_parse(
            &argv(&["--device", "BOGUS", "scene.xml"]), &env())
            else { panic!("expected exit") };
        assert!(stderr.contains("Unknown device"));
        let ParseOutcome::Exit { stdout, code, .. } = options_parse(
            &argv(&["--list-devices"]), &env())
            else { panic!("expected exit") };
        assert_eq!(code, 0);
        assert!(stdout.contains("(driver outdated)"));
    }
    #[test]
    fn printer_padding_and_title() {
        let mut printer = SessionPrinter::default();
        assert_eq!(printer.session_print("longer line"), "\rlonger line");
        assert_eq!(printer.session_print("short"), "\rshort      ");
        assert_eq!(window_title("/a/b/scene.xml"), "Cycles: scene.xml");
    }
}

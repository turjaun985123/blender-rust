//! `maketx` CLI command: generate Cycles texture-cache (.tx) files.
//! `_cycles.maketx` and bpy are stand-in traits; argument handling and
//! validation order match the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/maketx.py";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: bpy and _cycles.maketx are stand-ins";

pub const ALPHA_TYPE_CHOICES: &[&str] = &[
    "straight", "premultiplied", "channel_packed", "none", "auto",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaketxArgs {
    pub filepath: Option<String>,
    pub colorspace: String,
    pub alpha_type: String,
    pub cache_dir: String,
}

impl Default for MaketxArgs {
    fn default() -> Self {
        Self { filepath: None, colorspace: "auto".into(),
            alpha_type: "auto".into(), cache_dir: String::new() }
    }
}

pub fn prog_name(argv0: &str) -> String {
    let base = argv0.rsplit(['/', '\\']).next().unwrap_or(argv0);
    format!("{base} --command maketx")
}

pub const DESCRIPTION: &str = "Generate Cycles texture cache (.tx) files.\n\nWhen a file path is given, generate a tx file for that image.\nWhen no file path is given, a blend file must be loaded and tx\nfiles are generated for all images used by shader node trees.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgumentDecl {
    pub name: &'static str,
    pub dest: &'static str,
    pub required: bool,
    pub default: Option<&'static str>,
    pub choices: &'static [&'static str],
    pub help: &'static str,
}
pub const ARGUMENTS: &[ArgumentDecl] = &[
    ArgumentDecl { name: "filepath", dest: "filepath", required: false,
        default: None, choices: &[],
        help: "Source image file path. If omitted, generate for all images in the blend file." },
    ArgumentDecl { name: "--colorspace", dest: "colorspace", required: false,
        default: Some("auto"), choices: &[],
        help: "Color space name. Auto-detected if omitted. Only used with a file path." },
    ArgumentDecl { name: "--alpha-type", dest: "alpha_type", required: false,
        default: Some("auto"), choices: ALPHA_TYPE_CHOICES,
        help: "Alpha type. Auto-detected if omitted. Only used with a file path." },
    ArgumentDecl { name: "--cache-dir", dest: "cache_dir", required: false,
        default: Some(""), choices: &[],
        help: "Output directory for tx files, relative to source image or absolute." },
];

/// argparse stand-in: unknown flags / bad choices are parse errors.
pub fn parse_args(argv: &[String]) -> Result<MaketxArgs, String> {
    let mut args = MaketxArgs::default();
    let mut i = 0;
    while i < argv.len() {
        let arg = &argv[i];
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline { return Ok(v.clone()); }
            *i += 1;
            argv.get(*i).cloned()
                .ok_or_else(|| format!("argument {flag}: expected one argument"))
        };
        match flag {
            "--colorspace" => args.colorspace = value(&mut i)?,
            "--alpha-type" => {
                let v = value(&mut i)?;
                if !ALPHA_TYPE_CHOICES.contains(&v.as_str()) {
                    return Err(format!(
                        "argument --alpha-type: invalid choice: '{v}'"));
                }
                args.alpha_type = v;
            }
            "--cache-dir" => args.cache_dir = value(&mut i)?,
            _ if flag.starts_with('-') => {
                return Err(format!("unrecognized arguments: {flag}"));
            }
            _ => {
                if args.filepath.is_some() {
                    return Err(format!("unrecognized arguments: {arg}"));
                }
                args.filepath = Some(arg.clone());
            }
        }
        i += 1;
    }
    Ok(args)
}

pub trait MaketxBackend {
    /// `_cycles.maketx(...)`; Err models RuntimeError.
    fn maketx(&mut self, filepath: &str, colorspace: &str,
              alpha_type: &str, cache_dir: &str) -> Result<String, String>;
    fn blend_filepath(&self) -> &str;
    fn set_texture_cache_directory(&mut self, dir: &str);
    fn generate_texture_cache(&mut self);
}

pub fn maketx_file(args: &MaketxArgs, backend: &mut dyn MaketxBackend,
                   stdout: &mut dyn FnMut(&str),
                   stderr: &mut dyn FnMut(&str)) -> i32 {
    let filepath = args.filepath.as_deref().unwrap_or_default();
    let absolute = std::path::absolute(filepath)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| filepath.to_string());
    match backend.maketx(&absolute, &args.colorspace, &args.alpha_type,
                         &args.cache_dir) {
        Ok(out_filepath) => { stdout(&out_filepath); 0 }
        Err(ex) => { stderr(&format!("Error: {ex}\n")); 1 }
    }
}

/// Err(message) models `parser.error` (usage + exit 2 upstream).
pub fn maketx_blend(args: &MaketxArgs, backend: &mut dyn MaketxBackend)
    -> Result<i32, String> {
    if backend.blend_filepath().is_empty() {
        return Err("No image file path given and no blend file loaded.".into());
    }
    if args.colorspace != "auto" {
        return Err("--colorspace is only used with an image file path argument.".into());
    }
    if args.alpha_type != "auto" {
        return Err("--alpha-type is only used with an image file path argument.".into());
    }
    if !args.cache_dir.is_empty() {
        backend.set_texture_cache_directory(&args.cache_dir);
    }
    backend.generate_texture_cache();
    Ok(0)
}

pub fn maketx_command(argv: &[String], backend: &mut dyn MaketxBackend,
                      stdout: &mut dyn FnMut(&str),
                      stderr: &mut dyn FnMut(&str)) -> Result<i32, String> {
    let args = parse_args(argv)?;
    if args.filepath.is_some() {
        Ok(maketx_file(&args, backend, stdout, stderr))
    } else {
        maketx_blend(&args, backend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Backend { blend: String, cache_dir: String, generated: bool }
    impl MaketxBackend for Backend {
        fn maketx(&mut self, filepath: &str, _c: &str, _a: &str, _d: &str)
            -> Result<String, String> { Ok(format!("{filepath}.tx")) }
        fn blend_filepath(&self) -> &str { &self.blend }
        fn set_texture_cache_directory(&mut self, dir: &str) {
            self.cache_dir = dir.into();
        }
        fn generate_texture_cache(&mut self) { self.generated = true; }
    }
    #[test]
    fn parse_and_dispatch() {
        let argv: Vec<String> = ["img.png", "--alpha-type", "straight"]
            .iter().map(|s| s.to_string()).collect();
        let args = parse_args(&argv).unwrap();
        assert_eq!(args.filepath.as_deref(), Some("img.png"));
        assert_eq!(args.alpha_type, "straight");
        assert!(parse_args(&["--alpha-type".into(), "bogus".into()]).is_err());
        let mut backend = Backend::default();
        let mut out = String::new();
        let code = maketx_command(&argv, &mut backend,
            &mut |s| out.push_str(s), &mut |_| {}).unwrap();
        assert_eq!(code, 0);
        assert!(out.ends_with("img.png.tx"));
    }
    #[test]
    fn blend_validation() {
        let mut backend = Backend::default();
        assert!(maketx_blend(&MaketxArgs::default(), &mut backend).is_err());
        backend.blend = "scene.blend".into();
        let args = MaketxArgs { cache_dir: "/cache".into(), ..Default::default() };
        assert_eq!(maketx_blend(&args, &mut backend).unwrap(), 0);
        assert!(backend.generated);
        assert_eq!(backend.cache_dir, "/cache");
    }
}

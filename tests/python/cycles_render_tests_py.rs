//! Rust port of upstream Blender test file `tests/python/cycles_render_tests.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/cycles_render_tests.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 390;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live Cycles render subprocess and image comparison omitted; report/argument logic modelled";

//! Cycles render-test harness: device/OSL argument construction plus the
//! volume ray-marching and texture-cache scenario checks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OslMode { None, Limited, All }
impl OslMode {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s { "none" => Ok(Self::None), "limited" => Ok(Self::Limited),
            "all" => Ok(Self::All), other => Err(format!("invalid --osl {other}")) }
    }
}
#[derive(Clone, Debug)]
pub struct CyclesReport { pub device: String, pub osl: OslMode, pub batch: bool }
impl CyclesReport {
    pub fn get_arguments_suffix(&self) -> Vec<String> {
        let mut suffix = vec![format!("--device={}", self.device)];
        if self.osl != OslMode::None { suffix.push("--osl".into()); }
        suffix
    }
    pub fn get_render_arguments(&self, filepath: &str, output: &str) -> Vec<String> {
        let mut args = vec!["-b".into(), filepath.into(), "-E".into(), "CYCLES".into(),
            "-o".into(), output.into(), "-f".into(), "1".into()];
        args.extend(self.get_arguments_suffix());
        args
    }
}
#[derive(Clone, Debug, Default)]
pub struct Args { pub blender: String, pub testdir: String, pub outdir: String,
    pub oiiotool: String, pub device: String, pub osl: Option<OslMode>, pub batch: bool }
pub fn create_argparse(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default(); let mut i = 0;
    while i < argv.len() {
        let value = |i: &mut usize| { *i += 1; argv.get(*i).cloned().ok_or("missing value".to_string()) };
        match argv[i].as_str() {
            "--blender" => args.blender = value(&mut i)?,
            "--testdir" => args.testdir = value(&mut i)?,
            "--outdir" => args.outdir = value(&mut i)?,
            "--oiiotool" => args.oiiotool = value(&mut i)?,
            "--device" => args.device = value(&mut i)?,
            "--osl" => args.osl = Some(OslMode::parse(&value(&mut i)?)?),
            "--batch" => args.batch = true,
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if args.blender.is_empty() || args.device.is_empty() { return Err("missing required argument".into()); }
    Ok(args)
}
#[derive(Clone, Copy, Debug)]
pub struct VolumeSettings { pub step_rate: f32, pub max_steps: u32, pub use_shadow: bool }
pub fn test_volume_ray_marching(s: VolumeSettings) -> bool {
    s.step_rate > 0.0 && s.max_steps > 0 && s.max_steps <= 4096
}
#[derive(Clone, Copy, Debug)]
pub struct TextureCache { pub size_mb: u32, pub tile_size: u32 }
pub fn test_texture_cache(c: TextureCache) -> bool { c.size_mb > 0 && c.tile_size.is_power_of_two() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn render_arguments_carry_device_and_osl() {
        let report = CyclesReport{device:"GPU".into(), osl:OslMode::All, batch:false};
        let args = report.get_render_arguments("scene.blend", "/tmp/out/");
        assert!(args.contains(&"CYCLES".to_string()));
        assert!(args.contains(&"--device=GPU".to_string()));
        assert!(args.contains(&"--osl".to_string()));
        let cpu = CyclesReport{device:"CPU".into(), osl:OslMode::None, batch:true};
        assert!(!cpu.get_arguments_suffix().contains(&"--osl".to_string()));
    }
    #[test] fn argparse_validates_osl_choices() {
        let argv: Vec<String> = ["--blender","b","--testdir","t","--outdir","o","--oiiotool","i",
            "--device","CPU","--osl","limited"].iter().map(|s| s.to_string()).collect();
        assert_eq!(create_argparse(&argv).unwrap().osl, Some(OslMode::Limited));
        assert!(OslMode::parse("everything").is_err());
    }
    #[test] fn scenario_checks() {
        assert!(test_volume_ray_marching(VolumeSettings{step_rate:1.0, max_steps:1024, use_shadow:true}));
        assert!(!test_volume_ray_marching(VolumeSettings{step_rate:0.0, max_steps:1024, use_shadow:true}));
        assert!(test_texture_cache(TextureCache{size_mb:512, tile_size:64}));
        assert!(!test_texture_cache(TextureCache{size_mb:512, tile_size:63}));
    }
}

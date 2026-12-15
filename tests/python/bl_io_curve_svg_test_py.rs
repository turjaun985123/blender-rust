//! Rust stand-in conversion of upstream Blender test `tests/python/bl_io_curve_svg_test.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_io_curve_svg_test.py";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

use std::path::{Path, PathBuf};
/// Blender command line used to render one SVG-import test file.
pub fn get_arguments(filepath: &Path, output_filepath: &Path) -> Vec<String> {
    let basedir = filepath.parent().and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new(""));
    vec![
        "--background".into(), "--factory-startup".into(),
        "--enable-autoexec".into(), "--debug-memory".into(),
        "--debug-exit-on-error".into(), "--console-crash-handler".into(),
        filepath.to_string_lossy().into_owned(),
        "-E".into(), "CYCLES".into(),
        "-o".into(), output_filepath.to_string_lossy().into_owned(),
        "-F".into(), "PNG".into(),
        "--python".into(),
        basedir.join("util").join("import_svg.py").to_string_lossy().into_owned(),
        "-f".into(), "1".into(),
    ]
}
#[derive(Default, Debug, PartialEq)]
pub struct Args {
    pub blender: PathBuf, pub testdir: PathBuf,
    pub outdir: PathBuf, pub oiiotool: PathBuf, pub batch: bool,
}
pub fn create_argparse(argv: &[&str]) -> Result<Args, String> {
    let mut args = Args::default(); let mut i = 0;
    while i < argv.len() {
        let take = |i: &mut usize| -> Result<PathBuf, String> {
            *i += 1; argv.get(*i).map(PathBuf::from)
                .ok_or_else(|| "missing value".to_string())
        };
        match argv[i] {
            "--blender" => args.blender = take(&mut i)?,
            "--testdir" => args.testdir = take(&mut i)?,
            "--outdir" => args.outdir = take(&mut i)?,
            "--oiiotool" => args.oiiotool = take(&mut i)?,
            "--batch" => args.batch = true,
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if args.blender.as_os_str().is_empty() || args.testdir.as_os_str().is_empty()
        || args.outdir.as_os_str().is_empty() || args.oiiotool.as_os_str().is_empty() {
        return Err("required arguments missing".into());
    }
    Ok(args)
}
/// Report configuration: pixelated comparison, stricter for complex/.
pub fn fail_percent(testdir: &Path) -> Option<f64> {
    if testdir.file_name().map(|n| n == "complex").unwrap_or(false) {
        Some(0.01)
    } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn get_arguments_builds_render_command() {
        let args = get_arguments(Path::new("/tests/files/curve.svg.blend"),
                                 Path::new("/out/render"));
        assert_eq!(args[0], "--background");
        assert!(args.contains(&"CYCLES".to_string()));
        assert!(args.contains(&"PNG".to_string()));
        assert!(args.iter().any(|a| a.ends_with("util/import_svg.py")
                                 || a.ends_with("util\\import_svg.py")));
        assert_eq!(args.last().unwrap(), "1");
    }
    #[test] fn create_argparse_requires_all_paths() {
        assert!(create_argparse(&["--blender","b"]).is_err());
        let a = create_argparse(&["--blender","b","--testdir","t",
            "--outdir","o","--oiiotool","i","--batch"]).unwrap();
        assert!(a.batch); assert_eq!(a.testdir, PathBuf::from("t"));
    }
    #[test] fn complex_dir_gets_strict_fail_percent() {
        assert_eq!(fail_percent(Path::new("/x/complex")), Some(0.01));
        assert_eq!(fail_percent(Path::new("/x/simple")), None);
    }
}

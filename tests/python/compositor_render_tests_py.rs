//! Rust port of upstream Blender test file `tests/python/compositor_render_tests.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/compositor_render_tests.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live Blender subprocess and oiiotool comparison omitted; argument construction modelled";

//! Compositor render-test harness: builds the Blender command line,
//! including the execution-device setter script.
pub fn get_compositor_device_setter_script(execution_device: &str) -> String {
    format!("import bpy; bpy.context.scene.compositing_device = '{execution_device}'")
}
pub fn get_arguments(filepath: &str, output_filepath: &str, backend: &str) -> Vec<String> {
    let mut args = vec!["-b".into(), filepath.into(), "--python-expr".into(),
        get_compositor_device_setter_script(backend),
        "-o".into(), output_filepath.into(), "-f".into(), "1".into()];
    if backend == "GPU" { args.push("--gpu-backend".into()); }
    args
}
#[derive(Clone, Debug, Default)]
pub struct Args { pub blender: String, pub testdir: String, pub outdir: String,
    pub oiiotool: String, pub batch: bool, pub gpu_backend: Option<String> }
pub fn create_argparse(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--blender" => { i += 1; args.blender = argv.get(i).cloned().ok_or("--blender value")?; }
            "--testdir" => { i += 1; args.testdir = argv.get(i).cloned().ok_or("--testdir value")?; }
            "--outdir" => { i += 1; args.outdir = argv.get(i).cloned().ok_or("--outdir value")?; }
            "--oiiotool" => { i += 1; args.oiiotool = argv.get(i).cloned().ok_or("--oiiotool value")?; }
            "--batch" => args.batch = true,
            "--gpu-backend" => { i += 1; args.gpu_backend = argv.get(i).cloned(); }
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if args.blender.is_empty() || args.testdir.is_empty() || args.outdir.is_empty() || args.oiiotool.is_empty() {
        return Err("missing required argument".into());
    }
    Ok(args)
}
pub fn arguments_callback(filepath: &str, output_filepath: &str) -> Vec<String> {
    get_arguments(filepath, output_filepath, "CPU")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn device_setter_script_names_device() {
        assert!(get_compositor_device_setter_script("GPU").contains("'GPU'"));
    }
    #[test] fn arguments_include_file_and_output() {
        let args = get_arguments("comp.blend", "/tmp/out/", "CPU");
        assert!(args.contains(&"comp.blend".to_string()));
        assert!(!args.contains(&"--gpu-backend".to_string()));
        assert!(get_arguments("comp.blend", "/tmp/out/", "GPU").contains(&"--gpu-backend".to_string()));
    }
    #[test] fn argparse_requires_paths() {
        let argv: Vec<String> = ["--blender","b","--testdir","t","--outdir","o","--oiiotool","i","--batch"]
            .iter().map(|s| s.to_string()).collect();
        let args = create_argparse(&argv).unwrap();
        assert!(args.batch && args.blender == "b");
        assert!(create_argparse(&[]).is_err());
    }
}

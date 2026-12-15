//! Rust conversion of upstream Blender tool `release/pypi/upload-release.py`.
//!
//! Checks and uploads the `bpy` module wheels to PyPI: downloads one
//! zip per platform from the build-bot, unzips them, verifies the
//! wheel count, then runs `twine check` (and `twine upload` unless
//! `--check`). Downloads, unzipping, the temporary directory and the
//! twine subprocesses are recorded as [`Action`] values.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/pypi/upload-release.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 80;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: build-bot downloads, zip extraction, temp directory and twine subprocesses recorded as actions, not executed";

/// Platforms wheels are expected for, in upstream order.
pub const PLATFORMS: [&str; 4] = [
    "darwin.x86_64",
    "darwin.arm64",
    "linux.x86_64",
    "windows.amd64",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// `--version` (required): `{major}.{minor}.{patch}`, e.g. `3.6.0`.
    pub version: String,
    /// `--git-hash` (required): git hash matching the version.
    pub git_hash: String,
    /// `--check`: only check wheels for errors, don't upload.
    pub check: bool,
}

/// Effects the original performs, recorded for a caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Print(String),
    /// `urllib.request.urlretrieve(url, filepath)`.
    Download { url: String, filepath: String },
    /// `zipfile.ZipFile(filepath).extractall(path=tmp_dir)`.
    ExtractZip { filepath: String, dest_dir: String },
    /// `subprocess.run(cmd, check=True)`.
    RunCommand { cmd: Vec<String> },
    PrintStderr(String),
}

/// Build-bot URL for one platform's bpy zip. `short_version` is the
/// major and minor digits concatenated (e.g. `3.6.0` -> `36`).
pub fn download_url(version: &str, git_hash: &str, platform: &str) -> String {
    let tokens: Vec<&str> = version.split('.').collect();
    let short_version = format!("{}{}", tokens.first().unwrap_or(&""), tokens.get(1).unwrap_or(&""));
    format!(
        "https://builder.blender.org/download/daily/bpy-{version}-stable+v{short_version}.{git_hash}-{platform}-release.zip"
    )
}

/// Outcome of a run: exit code (`None` mirrors the original falling
/// off the end / `sys.exit(None)`), plus recorded effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub exit_code: Option<i32>,
    pub actions: Vec<Action>,
}

/// Plan a run. `tmp_dir` stands in for the temporary directory and
/// `wheels` for the `*.whl` glob inside it after extraction.
pub fn main(args: &Args, tmp_dir: &str, wheels: &[String]) -> Outcome {
    let mut actions = vec![Action::Print("Download:".into())];
    for platform in PLATFORMS {
        let url = download_url(&args.version, &args.git_hash, platform);
        let filepath = format!("{tmp_dir}/{platform}.zip");
        actions.push(Action::Print(url.clone()));
        actions.push(Action::Download { url, filepath: filepath.clone() });
        actions.push(Action::ExtractZip { filepath, dest_dir: tmp_dir.to_string() });
    }
    actions.push(Action::Print(String::new()));
    actions.push(Action::Print("Wheels:".into()));
    actions.push(Action::Print(wheels.join("\n")));
    if PLATFORMS.len() != wheels.len() {
        actions.push(Action::PrintStderr("Unexpected number of whl files.".into()));
        return Outcome { exit_code: Some(1), actions };
    }
    actions.push(Action::Print(String::new()));
    actions.push(Action::Print("Twine:".into()));
    let mut check_cmd = vec!["twine".to_string(), "check".to_string()];
    check_cmd.extend(wheels.iter().cloned());
    actions.push(Action::RunCommand { cmd: check_cmd });
    if !args.check {
        let mut upload_cmd = vec![
            "twine".to_string(),
            "upload".to_string(),
            "--repository".to_string(),
            "bpy".to_string(),
            "--verbose".to_string(),
        ];
        upload_cmd.extend(wheels.iter().cloned());
        actions.push(Action::RunCommand { cmd: upload_cmd });
    }
    Outcome { exit_code: None, actions }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(check: bool) -> Args {
        Args { version: "3.6.0".into(), git_hash: "abc123".into(), check }
    }

    #[test]
    fn url_shape() {
        assert_eq!(
            download_url("3.6.0", "abc123", "linux.x86_64"),
            "https://builder.blender.org/download/daily/bpy-3.6.0-stable+v36.abc123-linux.x86_64-release.zip"
        );
    }

    #[test]
    fn wheel_count_mismatch_exits_1() {
        let out = main(&args(false), "/tmp/x", &["a.whl".into()]);
        assert_eq!(out.exit_code, Some(1));
        assert!(matches!(out.actions.last(), Some(Action::PrintStderr(s))
            if s == "Unexpected number of whl files."));
    }

    #[test]
    fn check_only_skips_upload() {
        let wheels: Vec<String> = (0..4).map(|i| format!("w{i}.whl")).collect();
        let out = main(&args(true), "/tmp/x", &wheels);
        let cmds: Vec<&Vec<String>> = out.actions.iter().filter_map(|a| match a {
            Action::RunCommand { cmd } => Some(cmd),
            _ => None,
        }).collect();
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0][1], "check");

        let out = main(&args(false), "/tmp/x", &wheels);
        let uploads = out.actions.iter().filter(|a| matches!(a,
            Action::RunCommand { cmd } if cmd.get(1).map(String::as_str) == Some("upload"))).count();
        assert_eq!(uploads, 1);
    }
}

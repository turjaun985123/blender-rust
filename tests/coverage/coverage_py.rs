//! Rust transcription of upstream `tests/coverage/coverage.py`: CLI front
//! end with `report` / `reset` / `help` commands over a Blender build
//! directory. The gcov parsing and HTML generation live in the
//! `coverage_report` package (modelled by the [`CoverageReport`] trait);
//! this file keeps argument handling, directory layout and `.gcda`
//! deletion.

pub const ORIGINAL_PATH: &str = "tests/coverage/coverage.py";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";

use std::path::{Path, PathBuf};

pub const USAGE: &str = "\
coverage.py <command> [<args>]

Commands:
    report                              Analyse coverage data and generate html report.
      [--build-directory]                 Blender build directory. This will be scanned for .gcda files.
      [--no-browser]                      Don't open the browser in the end.
    reset [--build-directory]           Delete .gcda files.
    help                                Show this help.
";

/// The `coverage_report` package surface plus browser opening.
pub trait CoverageReport {
    /// `coverage_report.parse(build_dir, analysis_dir)`.
    fn parse(&mut self, build_dir: &Path, analysis_dir: &Path) -> Result<(), String>;
    /// `coverage_report.report_as_html(analysis, report, reference_dir=...)`.
    fn report_as_html(
        &mut self,
        analysis_dir: &Path,
        report_dir: &Path,
        reference_dir: Option<&Path>,
    ) -> Result<(), String>;
    /// `webbrowser.open(url)`.
    fn open_browser(&mut self, url: &str);
}

/// Parsed subcommand arguments shared by `report` and `reset`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandArgs {
    pub build_directory: String,
    pub no_browser: bool,
}

impl Default for CommandArgs {
    fn default() -> Self {
        CommandArgs {
            build_directory: ".".to_string(),
            no_browser: false,
        }
    }
}

/// Minimal argparse equivalent for `--build-directory X` / `--no-browser`.
pub fn parse_command_args(argv: &[String]) -> Result<CommandArgs, String> {
    let mut args = CommandArgs::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--build-directory" => {
                i += 1;
                args.build_directory = argv
                    .get(i)
                    .ok_or("--build-directory requires a value")?
                    .clone();
            }
            "--no-browser" => args.no_browser = true,
            other if other.starts_with("--build-directory=") => {
                args.build_directory =
                    other["--build-directory=".len()..].to_string();
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(args)
}

/// A directory is a Blender build directory iff it contains CMakeCache.txt.
pub fn is_blender_build_directory(build_dir: &Path) -> bool {
    build_dir.join("CMakeCache.txt").exists()
}

fn checked_build_dir(args: &CommandArgs) -> Result<PathBuf, String> {
    let build_dir = std::path::absolute(&args.build_directory)
        .map_err(|e| e.to_string())?;
    if !is_blender_build_directory(&build_dir) {
        return Err("Directory does not seem to be a Blender build directory.".into());
    }
    Ok(build_dir)
}

/// `run_report(argv)`.
pub fn run_report<R: CoverageReport>(report: &mut R, argv: &[String]) -> Result<(), String> {
    let args = parse_command_args(argv)?;
    let build_dir = checked_build_dir(&args)?;
    let coverage_dir = build_dir.join("coverage");
    let analysis_dir = coverage_dir.join("analysis");
    let reference_dir = coverage_dir.join("reference");
    let report_dir = coverage_dir.join("report");
    report.parse(&build_dir, &analysis_dir)?;
    report.report_as_html(&analysis_dir, &report_dir, Some(&reference_dir))?;
    if !args.no_browser {
        report.open_browser(&format!("file://{}", report_dir.join("index.html").display()));
    }
    Ok(())
}

/// Recursively collect files with the given extension under `dir`
/// (`Path.glob("**/*.gcda")`).
pub fn glob_recursive(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// `run_reset(argv)`: delete every `.gcda` file, reporting progress with
/// the updateable line. Returns how many files were removed.
pub fn run_reset(argv: &[String]) -> Result<usize, String> {
    let args = parse_command_args(argv)?;
    let build_dir = checked_build_dir(&args)?;
    println!("Remove .gcda files...");
    let gcda_files = glob_recursive(&build_dir, "gcda");
    for (i, path) in gcda_files.iter().enumerate() {
        print!("\r[{}/{}] Remove: {}", i + 1, gcda_files.len(), path.display());
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    println!();
    Ok(gcda_files.len())
}

/// `main()`: dispatch on the first argument (default `help`); unknown
/// commands exit with status 1, modelled as `Err`.
pub fn main<R: CoverageReport>(report: &mut R, argv: &[String]) -> Result<(), String> {
    let command = argv.first().map(|s| s.as_str()).unwrap_or("help");
    let rest: &[String] = if argv.is_empty() { &[] } else { &argv[1..] };
    match command {
        "report" => run_report(report, rest),
        "reset" => run_reset(rest).map(|_| ()),
        "help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("Unknown command: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeReport {
        calls: Vec<String>,
    }
    impl CoverageReport for FakeReport {
        fn parse(&mut self, build_dir: &Path, analysis_dir: &Path) -> Result<(), String> {
            self.calls.push(format!(
                "parse {} {}",
                build_dir.display(),
                analysis_dir.display()
            ));
            Ok(())
        }
        fn report_as_html(
            &mut self,
            analysis_dir: &Path,
            report_dir: &Path,
            reference_dir: Option<&Path>,
        ) -> Result<(), String> {
            self.calls.push(format!(
                "html {} {} {:?}",
                analysis_dir.display(),
                report_dir.display(),
                reference_dir.map(|p| p.display().to_string())
            ));
            Ok(())
        }
        fn open_browser(&mut self, url: &str) {
            self.calls.push(format!("browser {url}"));
        }
    }

    fn temp_build_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tst9-coverage-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("CMakeCache.txt"), "").unwrap();
        dir
    }

    #[test]
    fn unknown_command_and_help() {
        let mut report = FakeReport::default();
        assert_eq!(
            main(&mut report, &["bogus".into()]).unwrap_err(),
            "Unknown command: bogus"
        );
        assert!(main(&mut report, &[]).is_ok());
        assert!(main(&mut report, &["help".into()]).is_ok());
    }

    #[test]
    fn report_opens_browser_unless_disabled() {
        let dir = temp_build_dir("report");
        let mut report = FakeReport::default();
        run_report(
            &mut report,
            &["--build-directory".into(), dir.display().to_string()],
        )
        .unwrap();
        assert_eq!(report.calls.len(), 3);
        assert!(report.calls[2].starts_with("browser file://"));
        assert!(report.calls[2].ends_with("coverage/report/index.html"));

        let mut report = FakeReport::default();
        run_report(
            &mut report,
            &[
                "--build-directory".into(),
                dir.display().to_string(),
                "--no-browser".into(),
            ],
        )
        .unwrap();
        assert_eq!(report.calls.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_build_directory_rejected() {
        let dir = std::env::temp_dir().join("tst9-coverage-notbuild");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut report = FakeReport::default();
        let err = run_report(
            &mut report,
            &["--build-directory".into(), dir.display().to_string()],
        )
        .unwrap_err();
        assert!(err.contains("does not seem to be a Blender build directory"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reset_removes_only_gcda_recursively() {
        let dir = temp_build_dir("reset");
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        std::fs::write(dir.join("a/x.gcda"), "").unwrap();
        std::fs::write(dir.join("a/b/y.gcda"), "").unwrap();
        std::fs::write(dir.join("a/keep.txt"), "").unwrap();
        let removed =
            run_reset(&["--build-directory".into(), dir.display().to_string()]).unwrap();
        assert_eq!(removed, 2);
        assert!(dir.join("a/keep.txt").exists());
        assert!(!dir.join("a/x.gcda").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn arg_parsing() {
        let args = parse_command_args(&["--build-directory=/b".into()]).unwrap();
        assert_eq!(args.build_directory, "/b");
        assert!(!args.no_browser);
        assert!(parse_command_args(&["--bogus".into()]).is_err());
    }
}

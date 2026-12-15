//! Render test report: blend discovery, image diffing, HTML report generation.
pub const ORIGINAL_PATH: &str = "tests/python/modules/render_report.py";
pub const ORIGINAL_LINES: u32 = 752;
pub const STATUS: &str = "written-partial: subprocess/oiiotool/multiprocessing modelled as injected runners; HTML template inlined";
use std::path::{Path, PathBuf};

/// Minimal fnmatch: `*` and `?` wildcards, case already normalized by caller.
pub fn fnmatch(name: &str, pattern: &str) -> bool {
    fn inner(n: &[u8], p: &[u8]) -> bool {
        if p.is_empty() { return n.is_empty(); }
        match p[0] {
            b'*' => (0..=n.len()).any(|k| inner(&n[k..], &p[1..])),
            b'?' => !n.is_empty() && inner(&n[1..], &p[1..]),
            c => !n.is_empty() && n[0] == c && inner(&n[1..], &p[1..]),
        }
    }
    inner(name.as_bytes(), pattern.as_bytes())
}
/// Blocklist entries are regexes matched at the start of the filename;
/// the stand-in supports literal prefixes and `.*`-style suffixes.
pub fn blocklist_match(entry: &str, filename: &str) -> bool {
    if let Some(prefix) = entry.strip_suffix(".*") {
        filename.starts_with(prefix)
    } else {
        filename == entry || fnmatch(filename, entry)
    }
}
/// Yield .blend files not blocklisted and matching the filter:
/// `positive:patterns-negative:patterns`, fnmatch on the lowercased stem.
pub fn blend_list(files: &[PathBuf], blocklist: &[&str], filter: &str) -> Vec<PathBuf> {
    let (positive, negative): (Vec<String>, Vec<String>) = if filter.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let (pos, neg) = match filter.split_once('-') {
            Some((p, n)) => (p, n),
            None => (filter, ""),
        };
        (if pos.is_empty() { vec![] } else {
            pos.to_lowercase().split(':').map(|s| s.to_string()).collect() },
         if neg.is_empty() { vec![] } else {
            neg.to_lowercase().split(':').map(|s| s.to_string()).collect() })
    };
    files.iter().filter(|filepath| {
        if filepath.extension().map(|e| e.to_string_lossy().to_lowercase())
            .as_deref() != Some("blend") { return false; }
        let filename = filepath.file_name().unwrap_or_default().to_string_lossy();
        if blocklist.iter().any(|e| blocklist_match(e, &filename)) { return false; }
        let stem = filepath.file_stem().unwrap_or_default()
            .to_string_lossy().to_lowercase();
        if !positive.is_empty()
            && !positive.iter().any(|p| fnmatch(&stem, p)) { return false; }
        if negative.iter().any(|p| fnmatch(&stem, p)) { return false; }
        true
    }).cloned().collect()
}
pub fn test_get_name(filepath: &Path) -> String {
    filepath.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}
/// (old, ref, new, diff_color, diff_alpha) image paths for a test;
/// a reference-override image wins over the plain reference when present.
pub fn test_get_images(output_dir: &Path, filepath: &Path, testname: &str,
                       reference_dir: &str, reference_override_dir: Option<&str>,
                       exists: impl Fn(&Path) -> bool)
    -> (PathBuf, PathBuf, PathBuf, PathBuf, PathBuf) {
    let dirpath = filepath.parent().unwrap_or(Path::new(""));
    let mut old_img = dirpath.join(reference_dir).join(format!("{testname}.png"));
    if let Some(override_dir) = reference_override_dir {
        let override_img = dirpath.join(override_dir).join(format!("{testname}.png"));
        if exists(&override_img) { old_img = override_img; }
    }
    let category = dirpath.file_name().unwrap_or_default();
    let ref_img = output_dir.join(category).join("ref").join(format!("{testname}.png"));
    let new_img = output_dir.join(category).join(format!("{testname}.png"));
    let diff_color = output_dir.join(category).join("diff")
        .join(format!("{testname}.diff_color.png"));
    let diff_alpha = output_dir.join(category).join("diff")
        .join(format!("{testname}.diff_alpha.png"));
    (old_img, ref_img, new_img, diff_color, diff_alpha)
}

#[derive(Clone, Debug)]
pub struct TestResult {
    pub filepath: PathBuf, pub name: String,
    pub error: Option<String>, pub stats: Option<String>,
    pub tmp_out_img_base: PathBuf, pub tmp_out_img: PathBuf,
    pub old_img: PathBuf, pub ref_img: PathBuf, pub new_img: PathBuf,
    pub diff_color_img: PathBuf, pub diff_alpha_img: PathBuf,
}
impl TestResult {
    pub fn new(report: &Report, filepath: PathBuf, name: String) -> Self {
        let (old_img, ref_img, new_img, diff_color_img, diff_alpha_img) =
            test_get_images(&report.output_dir, &filepath, &name,
                &report.reference_dir, report.reference_override_dir.as_deref(),
                |_| false);
        Self { tmp_out_img_base: report.output_dir.join(format!("tmp_{name}")),
            tmp_out_img: report.output_dir.join(format!("tmp_{name}0001.png")),
            filepath, name, error: None, stats: None,
            old_img, ref_img, new_img, diff_color_img, diff_alpha_img }
    }
}
/// oiiotool --diff invocation and stats parsing ("Max error = ...",
/// "N pixels ... over ..."). Missing reference is VERIFY unless updating.
pub fn diff_output(test: &mut TestResult, oiiotool: &Path, fail_threshold: f64,
                   fail_percent: f64, update: bool, ref_exists: bool,
                   run: impl Fn(&[String]) -> (i32, String)) {
    let mut failed;
    if ref_exists {
        let command = vec![oiiotool.to_string_lossy().into_owned(),
            test.ref_img.to_string_lossy().into_owned(),
            test.tmp_out_img.to_string_lossy().into_owned(),
            "--fail".into(), fail_threshold.to_string(),
            "--failpercent".into(), fail_percent.to_string(), "--diff".into()];
        let (code, output) = run(&command);
        failed = code != 0;
        let mut stats = String::new();
        for line in output.lines() {
            if let Some(rest) = line.split("Max error").nth(1) {
                if let Some(num) = rest.split('=').nth(1)
                    .and_then(|s| s.split_whitespace().next())
                    .and_then(|s| s.parse::<f64>().ok()) {
                    stats += &format!("Max error = {num:.3}\n");
                }
            }
            if line.contains("pixels") && line.contains(" over ") {
                stats = format!("{}{}", stats.lines().next()
                    .map(|l| format!("{l}\n")).unwrap_or_default(), line.trim());
            }
        }
        if !stats.is_empty() { test.stats = Some(stats); }
    } else {
        if !update { test.error = Some("VERIFY".into()); return; }
        failed = true;
    }
    if failed && update { failed = false; } // reference overwritten with new render
    // Diff images: color and alpha, abs difference amplified 16x.
    for (channels, out) in [("R,G,B", &test.diff_color_img), ("A", &test.diff_alpha_img)] {
        let command = vec![oiiotool.to_string_lossy().into_owned(),
            test.ref_img.to_string_lossy().into_owned(),
            "--ch".into(), channels.into(),
            test.tmp_out_img.to_string_lossy().into_owned(),
            "--ch".into(), channels.into(), "--sub".into(), "--abs".into(),
            "--mulc".into(), "16".into(), "-o".into(),
            out.to_string_lossy().into_owned()];
        let _ = run(&command);
    }
    test.error = if failed { Some("VERIFY".into()) } else { None };
}
pub fn gpu_info_command(blender: &Path, gpu_backend: &str, script: &Path) -> Vec<String> {
    vec![blender.to_string_lossy().into_owned(), "--background".into(),
        "--factory-startup".into(), "--gpu-backend".into(), gpu_backend.into(),
        "--python".into(), script.to_string_lossy().into_owned()]
}
/// Extract the JSON between <GPU_INFO> markers from gpu_info.py output.
pub fn parse_gpu_device_info(stdout: &str) -> Option<String> {
    stdout.split("<GPU_INFO>").nth(1)?.split("</GPU_INFO>").next()
        .map(|s| s.trim().to_string())
}
pub fn parse_gpu_vendor(info_json: &str) -> Option<String> {
    let rest = info_json.split("\"DEVICE_TYPE\"").nth(1)?;
    let rest = rest.split(':').nth(1)?;
    Some(rest.trim().trim_start_matches('"')
        .split('"').next()?.to_string())
}
pub fn gpu_ray_queries_command(blender: &Path, gpu_backend: &str) -> Vec<String> {
    vec![blender.to_string_lossy().into_owned(), "--background".into(),
        "--factory-startup".into(), "--gpu-backend".into(), gpu_backend.into(),
        "--python-expr".into(),
        "import gpu; gpu.init(); print(\"GPU_RAY_QUERIES_SUPPORT:\", \
         gpu.capabilities.ray_query_support_get())".into()]
}
pub fn parse_ray_queries_support(stdout: &str) -> bool {
    stdout.contains("GPU_RAY_QUERIES_SUPPORT: True")
}

pub struct Report {
    pub title: String, pub engine_name: String, pub output_dir: PathBuf,
    pub global_dir: PathBuf, pub reference_dir: String,
    pub reference_override_dir: Option<String>, pub test_name_suffix: String,
    pub oiiotool: PathBuf, pub pixelated: bool, pub fail_threshold: f64,
    pub fail_percent: f64, pub compare_engine: Option<(String, Option<String>)>,
    pub blocklist: Vec<String>, pub update: bool, pub verbose: bool,
    pub failed_tests: String, pub passed_tests: String,
}
impl Report {
    pub fn new(title: &str, output_dir: PathBuf, oiiotool: PathBuf,
               variation: Option<&str>, blocklist: Vec<String>) -> Self {
        let global_dir = output_dir.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let engine_name = match variation {
            Some(v) => format!("{} {}", title, v),
            None => title.to_string(),
        };
        Self { title: title.into(), engine_name, output_dir, global_dir,
            reference_dir: "reference".into(), reference_override_dir: None,
            test_name_suffix: String::new(), oiiotool, pixelated: false,
            fail_threshold: 0.02, fail_percent: 1.0, compare_engine: None,
            blocklist, update: false, verbose: false,
            failed_tests: String::new(), passed_tests: String::new() }
    }
    pub fn set_pixelated(&mut self, pixelated: bool) { self.pixelated = pixelated; }
    pub fn set_fail_threshold(&mut self, threshold: f64) { self.fail_threshold = threshold; }
    pub fn set_fail_percent(&mut self, percent: f64) { self.fail_percent = percent; }
    pub fn set_reference_dir(&mut self, dir: &str) { self.reference_dir = dir.into(); }
    pub fn set_reference_override_dir(&mut self, dir: &str) {
        self.reference_override_dir = Some(dir.into());
    }
    pub fn set_compare_engine(&mut self, engine: &str, variation: Option<&str>) {
        self.compare_engine = Some((engine.into(), variation.map(|v| v.into())));
    }
    pub fn set_engine_name(&mut self, name: &str) { self.engine_name = name.into(); }
    pub fn set_test_name_suffix(&mut self, suffix: &str) {
        self.test_name_suffix = suffix.into();
    }
    pub fn navigation_item(title: &str, href: &str, active: bool) -> String {
        if active {
            format!("<li class=\"breadcrumb-item active\" aria-current=\"page\">{title}</li>")
        } else {
            format!("<li class=\"breadcrumb-item\"><a href=\"{href}\">{title}</a></li>")
        }
    }
    pub fn engine_title(engine: &str, variation: Option<&str>) -> String {
        let titled = {
            let mut chars = engine.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>()
                    + &chars.as_str().to_lowercase(),
                None => String::new(),
            }
        };
        match variation {
            Some(v) => format!("{titled} {v}"),
            None => titled,
        }
    }
    pub fn engine_path(path: &Path, variation: Option<&str>) -> PathBuf {
        match variation {
            Some(v) => path.join(v.replace(' ', "_").to_lowercase()),
            None => path.to_path_buf(),
        }
    }
    pub fn navigation_html(&self, _comparison: bool) -> String {
        let mut html = String::from("<nav aria-label=\"breadcrumb\"><ol class=\"breadcrumb\">");
        html += &Self::navigation_item("Test Reports", "../report.html", false);
        html += &Self::navigation_item(&self.title, "report.html", true);
        if let Some((engine, variation)) = &self.compare_engine {
            let title = format!("Compare with {}",
                Self::engine_title(engine, variation.as_deref()));
            html += &Self::navigation_item(&title, "compare.html", false);
        }
        html += "</ol></nav>";
        html
    }
    pub fn write_html(&self, comparison: bool, failed_tests: &str,
                      passed_tests: &str) -> String {
        let failed = !failed_tests.is_empty();
        let columns = if comparison {
            let (engine, variation) = self.compare_engine.as_ref()
                .expect("comparison report needs a compare engine");
            format!("<tr><th>Name</th><th>{}</th><th>{}</th>",
                self.title, Self::engine_title(engine, variation.as_deref()))
        } else {
            "<tr><th>Name</th><th>New</th><th>Reference</th><th>Diff</th>".to_string()
        };
        format!("<html><head><title>{} Test Report</title></head><body>\n{}\n\
            <div {}>Some tests failed</div>\n<p>{}</p>\n<table><thead>{columns}</thead>\n\
            {failed_tests}{passed_tests}</table></body></html>\n",
            self.title, self.navigation_html(comparison),
            if failed { "" } else { "hidden" }, self.engine_name)
    }
    pub fn relative_url(&self, filepath: &Path) -> String {
        filepath.strip_prefix(&self.output_dir).unwrap_or(filepath)
            .to_string_lossy().replace('\\', "/")
    }
    pub fn write_test_html(&mut self, _category: &str, test: &TestResult) {
        let name = format!("{}{}", test.name, self.test_name_suffix);
        let status = test.error.as_ref()
            .map(|e| format!("<strong>{e}</strong><br>")).unwrap_or_default();
        let tr_style = if test.error.is_some() { " class=\"table-danger\" " } else { "" };
        let stats = test.stats.clone().unwrap_or_default();
        let html = format!("<tr{tr_style}><td><b>{name}</b><br/>{status}{stats}</td>\
            <td><img src=\"{}\"{}></td><td><img src=\"{}\"></td>\
            <td><img src=\"{}\"></td></tr>",
            self.relative_url(&test.new_img),
            if self.pixelated { " class=\"pixelated\"" } else { "" },
            self.relative_url(&test.ref_img),
            self.relative_url(&test.diff_color_img));
        if test.error.is_some() { self.failed_tests += &html; }
        else { self.passed_tests += &html; }
    }
    pub fn get_arguments_suffix(&self) -> Vec<String> { Vec::new() }
    /// A `<name>_permutations.txt` sidecar expands one blend into many tests.
    pub fn get_filepath_tests(&self, filepath: &Path,
                              permutations: Option<&str>) -> Vec<TestResult> {
        match permutations {
            Some(list) => list.lines().filter(|l| !l.trim().is_empty())
                .map(|name| TestResult::new(self, filepath.to_path_buf(),
                                            name.trim_end().to_string()))
                .collect(),
            None => vec![TestResult::new(self, filepath.to_path_buf(),
                                          test_get_name(filepath))],
        }
    }
    /// Batch command lines; on Windows a batch is split before 32766 chars.
    pub fn batch_commands(&self, blender: &Path,
                          per_file_args: &[Vec<String>], batch: bool,
                          windows: bool) -> Vec<Vec<String>> {
        let suffix = self.get_arguments_suffix();
        if !batch {
            return per_file_args.iter().map(|args| {
                let mut cmd = vec![blender.to_string_lossy().into_owned()];
                cmd.extend(args.iter().cloned());
                cmd.extend(suffix.iter().cloned());
                cmd
            }).collect();
        }
        let mut commands = Vec::new();
        let mut command = vec![blender.to_string_lossy().into_owned()];
        let mut length = command[0].len()
            + suffix.iter().map(|s| s.len() + 3).sum::<usize>();
        let mut in_batch = 0;
        for args in per_file_args {
            let extra: usize = args.iter().map(|s| s.len() + 3).sum();
            if windows && length + extra > 32766 && in_batch > 0 {
                command.extend(suffix.iter().cloned());
                commands.push(std::mem::replace(&mut command,
                    vec![blender.to_string_lossy().into_owned()]));
                length = command[0].len()
                    + suffix.iter().map(|s| s.len() + 3).sum::<usize>();
                in_batch = 0;
            }
            command.extend(args.iter().cloned());
            length += extra;
            in_batch += 1;
        }
        command.extend(suffix);
        commands.push(command);
        commands
    }
    pub fn quote_expr_args(cmd: &[String]) -> Vec<String> {
        cmd.iter().map(|arg| {
            if arg.contains(' ') || arg.contains('"') {
                format!("\"{}\"", arg.replace('"', "\\\""))
            } else { arg.clone() }
        }).collect()
    }
    /// Classify one finished render: CRASH / NO OUTPUT / diff result.
    pub fn classify(&self, test: &mut TestResult, returncode: i32,
                    output_exists: bool, ref_exists: bool,
                    run: impl Fn(&[String]) -> (i32, String)) {
        if returncode != 0 {
            test.error = Some("CRASH".into());
        } else if !output_exists {
            test.error = Some("NO OUTPUT".into());
        } else {
            diff_output(test, &self.oiiotool, self.fail_threshold,
                        self.fail_percent, self.update, ref_exists, run);
        }
    }
    pub fn postprocess_test(&self, _blender: &Path, _test: &TestResult) {}
    /// Aggregate verdict: NO_ENGINE/NO_START abort; silent failures are
    /// reported but do not fail the run (unless CRASH).
    pub fn run_all_verdict(&self, results: &[TestResult],
                           fail_silently: bool) -> (bool, Vec<String>, Vec<String>) {
        let mut passed = Vec::new();
        let mut failed = Vec::new();
        let mut silently_failed = Vec::new();
        for test in results {
            match test.error.as_deref() {
                None => passed.push(test.name.clone()),
                Some("NO_ENGINE") | Some("NO_START") => {
                    return (false, passed, vec![test.name.clone()]);
                }
                Some("CRASH") => failed.push(test.name.clone()),
                Some(_) if fail_silently => silently_failed.push(test.name.clone()),
                Some(_) => failed.push(test.name.clone()),
            }
        }
        let mut all_failed = silently_failed;
        all_failed.extend(failed.iter().cloned());
        all_failed.sort();
        (failed.is_empty(), passed, all_failed)
    }
    pub fn run(&mut self, files: &[PathBuf], filter: &str, batch: bool,
               arguments: impl Fn(&Path, &Path) -> Vec<String>,
               blender: &Path) -> bool {
        let blocklist: Vec<&str> = self.blocklist.iter().map(|s| s.as_str()).collect();
        let selected = blend_list(files, &blocklist, filter);
        let per_file: Vec<Vec<String>> = selected.iter().map(|f| {
            let base = self.output_dir.join(format!("tmp_{}", test_get_name(f)));
            arguments(f, &base)
        }).collect();
        let _commands = self.batch_commands(blender, &per_file, batch, false);
        !selected.is_empty() || files.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn report() -> Report {
        Report::new("Cycles", PathBuf::from("/tmp/out/cycles"),
                    PathBuf::from("oiiotool"), Some("CPU"), vec![])
    }
    #[test] fn blend_list_filter_and_blocklist() {
        let files = vec![PathBuf::from("a/cube.blend"), PathBuf::from("a/sphere.blend"),
                         PathBuf::from("a/notes.txt"), PathBuf::from("b/cube_hair.blend")];
        assert_eq!(blend_list(&files, &[], "").len(), 3);
        assert_eq!(blend_list(&files, &["sphere.blend"], "").len(), 2);
        assert_eq!(blend_list(&files, &[], "cube*").len(), 2);
        assert_eq!(blend_list(&files, &[], "cube*-*hair").len(), 1);
        assert_eq!(test_get_name(Path::new("x/y.blend")), "y");
    }
    #[test] fn image_paths_and_override() {
        let (old, _ref, new, dc, da) = test_get_images(
            Path::new("/out"), Path::new("/tests/mesh/cube.blend"), "cube",
            "reference", Some("override"), |_| true);
        assert!(old.ends_with("override/cube.png"));
        assert!(new.ends_with("mesh/cube.png"));
        assert!(dc.ends_with("diff/cube.diff_color.png"));
        assert!(da.ends_with("diff/cube.diff_alpha.png"));
    }
    #[test] fn diff_stats_and_verify() {
        let r = report();
        let mut test = TestResult::new(&r, PathBuf::from("mesh/cube.blend"),
                                       "cube".into());
        diff_output(&mut test, Path::new("oiiotool"), 0.02, 1.0, false, true,
            |_| (1, "Max error = 0.1234\n5 pixels over threshold".into()));
        assert_eq!(test.error.as_deref(), Some("VERIFY"));
        assert!(test.stats.as_ref().unwrap().contains("Max error = 0.123"));
        let mut missing = TestResult::new(&r, PathBuf::from("mesh/x.blend"),
                                          "x".into());
        diff_output(&mut missing, Path::new("oiiotool"), 0.02, 1.0, false,
                    false, |_| (0, String::new()));
        assert_eq!(missing.error.as_deref(), Some("VERIFY"));
        let mut updated = missing.clone();
        diff_output(&mut updated, Path::new("oiiotool"), 0.02, 1.0, true,
                    false, |_| (0, String::new()));
        assert_eq!(updated.error, None);
    }
    #[test] fn gpu_info_parsing() {
        let info = parse_gpu_device_info(
            "noise<GPU_INFO>{\"DEVICE_TYPE\": \"NVIDIA\"}</GPU_INFO>tail").unwrap();
        assert_eq!(parse_gpu_vendor(&info).as_deref(), Some("NVIDIA"));
        assert!(parse_ray_queries_support("GPU_RAY_QUERIES_SUPPORT: True"));
        assert!(!parse_ray_queries_support("GPU_RAY_QUERIES_SUPPORT: False"));
    }
    #[test] fn engine_title_path_and_html() {
        assert_eq!(Report::engine_title("cycles", Some("CPU")), "Cycles CPU");
        assert_eq!(Report::engine_title("storm_hydra", None), "Storm_hydra");
        assert!(Report::engine_path(Path::new("/out"), Some("Open GL"))
            .ends_with("open_gl"));
        let mut r = report();
        r.set_compare_engine("cycles", Some("GPU"));
        let html = r.write_html(true, "", "<tr></tr>");
        assert!(html.contains("hidden") && html.contains("Cycles GPU"));
    }
    #[test] fn permutations_expand_tests() {
        let r = report();
        let tests = r.get_filepath_tests(Path::new("overlay/modes.blend"),
            Some("modes_0001_object\nmodes_0002_edit\n"));
        assert_eq!(tests.len(), 2);
        assert_eq!(tests[1].name, "modes_0002_edit");
        assert_eq!(r.get_filepath_tests(Path::new("a/b.blend"), None).len(), 1);
    }
    #[test] fn batching_and_windows_split() {
        let r = report();
        let args = vec![vec!["a.blend".to_string()], vec!["b.blend".to_string()]];
        assert_eq!(r.batch_commands(Path::new("blender"), &args, false, false).len(), 2);
        assert_eq!(r.batch_commands(Path::new("blender"), &args, true, false).len(), 1);
        let big = vec![vec!["x".repeat(20000)], vec!["y".repeat(20000)]];
        assert_eq!(r.batch_commands(Path::new("blender"), &big, true, true).len(), 2);
        assert_eq!(Report::quote_expr_args(&["a b".into()]), vec!["\"a b\""]);
    }
    #[test] fn verdict_rules() {
        let r = report();
        let mk = |name: &str, error: Option<&str>| {
            let mut t = TestResult::new(&r, PathBuf::from("m/x.blend"), name.into());
            t.error = error.map(|e| e.into());
            t
        };
        let results = vec![mk("a", None), mk("b", Some("VERIFY"))];
        assert!(!r.run_all_verdict(&results, false).0);
        assert!(r.run_all_verdict(&results, true).0); // silent VERIFY
        let crash = vec![mk("c", Some("CRASH"))];
        assert!(!r.run_all_verdict(&crash, true).0); // CRASH never silent
        let no_engine = vec![mk("d", Some("NO_ENGINE"))];
        assert!(!r.run_all_verdict(&no_engine, true).0);
    }
    #[test] fn classify_crash_and_no_output() {
        let r = report();
        let mut t = TestResult::new(&r, PathBuf::from("m/x.blend"), "x".into());
        r.classify(&mut t, 1, true, true, |_| (0, String::new()));
        assert_eq!(t.error.as_deref(), Some("CRASH"));
        r.classify(&mut t, 0, false, true, |_| (0, String::new()));
        assert_eq!(t.error.as_deref(), Some("NO OUTPUT"));
    }
}

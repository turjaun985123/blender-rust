//! Cycles benchmark helper: render .blend files with Blender in
//! background mode and report pipeline/Cycles render times parsed
//! from its output. Converted from upstream Blender
//! `tools/utils/cycles_timeit.py` (GPL-2.0-or-later).
//! The Blender subprocess is recorded as an action and its output
//! lines supplied by the caller; nothing is executed here.

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "tools/utils/cycles_timeit.py";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str =
    "written-partial: Blender render subprocess recorded as action with caller-supplied output lines, not executed";

pub mod colors {
    pub const HEADER: &str = "\u{1b}[95m";
    pub const OKBLUE: &str = "\u{1b}[94m";
    pub const OKGREEN: &str = "\u{1b}[92m";
    pub const WARNING: &str = "\u{1b}[93m";
    pub const FAIL: &str = "\u{1b}[91m";
    pub const ENDC: &str = "\u{1b}[0m";
    pub const BOLD: &str = "\u{1b}[1m";
    pub const UNDERLINE: &str = "\u{1b}[4m";
}

pub fn log_verbose(verbose: bool, message: &str) -> Option<String> {
    if verbose {
        Some(message.to_string())
    } else {
        None
    }
}

pub fn log_header(message: &str) -> String {
    format!("{}{}{message}{}\n", colors::HEADER, colors::BOLD, colors::ENDC)
}

pub fn log_warning(message: &str) -> String {
    format!("{}{}{message}{}\n", colors::WARNING, colors::BOLD, colors::ENDC)
}

pub fn log_ok(message: &str) -> String {
    format!("{}{}{message}{}\n", colors::OKGREEN, colors::BOLD, colors::ENDC)
}

/// Progress bar line (suppressed in verbose mode).
pub fn progress(
    verbose: bool,
    count: usize,
    total: usize,
    prefix: &str,
    suffix: &str,
    term_columns: usize,
) -> Option<String> {
    if verbose {
        return None;
    }
    let prefix = if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix}    ")
    };
    let suffix = if suffix.is_empty() {
        String::new()
    } else {
        format!("    {suffix}")
    };
    let bar_len = term_columns as i64 - prefix.len() as i64 - suffix.len() as i64 - 10;
    let filled_len = (bar_len as f64 * count as f64 / total as f64).round() as i64;
    let percents = (1000.0 * count as f64 / total as f64).round() / 10.0;
    let bar = format!(
        "{}{}",
        "=".repeat(filled_len.max(0) as usize),
        "-".repeat((bar_len - filled_len).max(0) as usize)
    );
    Some(format!("{prefix}[{bar}] {percents}%{suffix}\r"))
}

pub fn progress_clear(verbose: bool, term_columns: usize) -> Option<String> {
    if verbose {
        None
    } else {
        Some(format!("{}\r", " ".repeat(term_columns)))
    }
}

/// Seconds -> `MM:SS.ss` or `HH:MM:SS.ss`.
pub fn human_readable_time_difference(seconds: f64) -> String {
    let hours = (seconds as i64) / 60 / 60;
    let seconds = seconds - (hours * 60 * 60) as f64;
    let minutes = (seconds as i64) / 60;
    let seconds = seconds - (minutes * 60) as f64;
    if hours == 0 {
        format!("{minutes:02}:{seconds:05.2}")
    } else {
        format!("{hours:02}:{minutes:02}:{seconds:05.2}")
    }
}

/// `HH:MM:SS.ss` (or shorter) -> seconds.
pub fn human_readable_time_to_seconds(time: &str) -> f64 {
    let tokens: Vec<&str> = time.split('.').collect();
    let mut result = 0.0;
    if tokens.len() == 2 {
        result = format!("0.{}", tokens[1]).parse().unwrap_or(0.0);
    }
    let mut mult = 1.0;
    for token in tokens[0].split(':').rev() {
        result += token.parse::<f64>().unwrap_or(0.0) * mult;
        mult *= 60.0;
    }
    result
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub binary: String,
    pub files: Vec<String>,
    pub verbose: bool,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            binary: "blender".to_string(),
            files: Vec::new(),
            verbose: false,
        }
    }
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "-b" | "--binary" => {
                i += 1;
                args.binary = argv.get(i).cloned().ok_or("--binary needs a value")?;
            }
            "-f" | "--files" => {
                // nargs='+': consume following non-flag values.
                while i + 1 < argv.len() && !argv[i + 1].starts_with('-') {
                    i += 1;
                    args.files.push(argv[i].clone());
                }
                if args.files.is_empty() {
                    return Err("--files needs at least one value".to_string());
                }
            }
            "-v" | "--verbose" => args.verbose = true,
            other if other.starts_with("--binary=") => {
                args.binary = other["--binary=".len()..].to_string();
            }
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(args)
}

/// The Blender render command for one file (recorded action).
pub fn benchmark_action(blender: &str, blendfile: &str) -> Vec<String> {
    vec![
        blender.into(),
        "--background".into(),
        "--factory-startup".into(),
        blendfile.into(),
        "--engine".into(),
        "CYCLES".into(),
        "--debug-cycles".into(),
        "--render-output".into(),
        "/tmp/".into(),
        "--render-format".into(),
        "PNG".into(),
        "-f".into(),
        "1".into(),
    ]
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BenchmarkStats {
    pub pipeline_total: Option<f64>,
    pub cycles_total: Option<f64>,
    pub cycles_no_sync: Option<f64>,
}

/// Events parsed from one Blender output line.
#[derive(Debug, Clone, PartialEq)]
pub enum LineEvent {
    PathTracingTile { current: usize, total: usize },
    TotalRenderTime(f64),
    RenderTimeNoSync(f64),
    PipelineTime(f64),
}

fn trailing_number_after(line: &str, marker: &str) -> Option<f64> {
    let pos = line.find(marker)? + marker.len();
    let rest = &line[pos..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

pub fn parse_output_line(line: &str) -> Vec<LineEvent> {
    let mut events = Vec::new();
    if let Some(pos) = line.find("Path Tracing Tile ") {
        let rest = &line[pos + "Path Tracing Tile ".len()..];
        if let Some((current, total)) = rest.split_once('/') {
            if let (Ok(current), Ok(total)) =
                (current.trim().parse(), total.trim().parse())
            {
                events.push(LineEvent::PathTracingTile { current, total });
            }
        }
    }
    if let Some(value) = trailing_number_after(line, "Total render time: ") {
        events.push(LineEvent::TotalRenderTime(value));
    }
    if let Some(value) =
        trailing_number_after(line, "Render time (without synchronization): ")
    {
        events.push(LineEvent::RenderTimeNoSync(value));
    }
    if let Some(pos) = line.find("Time: ") {
        let rest = &line[pos + "Time: ".len()..];
        if let Some((pipeline, _saving)) = rest.split_once(" (Saving: ") {
            events.push(LineEvent::PipelineTime(human_readable_time_to_seconds(
                pipeline.trim(),
            )));
        }
    }
    events
}

/// Fold output lines into stats; also returns tile progress events in
/// order for the progress bar.
pub fn benchmark_from_lines(lines: &[String]) -> (BenchmarkStats, Vec<(usize, usize)>) {
    let mut stats = BenchmarkStats::default();
    let mut tiles = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        for event in parse_output_line(line) {
            match event {
                LineEvent::PathTracingTile { current, total } => tiles.push((current, total)),
                LineEvent::TotalRenderTime(v) => stats.cycles_total = Some(v),
                LineEvent::RenderTimeNoSync(v) => stats.cycles_no_sync = Some(v),
                LineEvent::PipelineTime(v) => stats.pipeline_total = Some(v),
            }
        }
    }
    (stats, tiles)
}

fn format_stat(label: &str, value: Option<f64>) -> String {
    match value {
        Some(v) => format!("{label}: {} ({v} sec)\n", human_readable_time_difference(v)),
        None => format!("{label}: N/A (N/A sec)\n"),
    }
}

/// Summary printed after a successful render.
pub fn benchmark_summary(stats: &BenchmarkStats) -> String {
    let mut out = String::new();
    out.push_str(&format_stat("Total pipeline render time", stats.pipeline_total));
    out.push_str(&format_stat("Total Cycles render time", stats.cycles_total));
    out.push_str(&format_stat(
        "Pure Cycles render time (without sync)",
        stats.cycles_no_sync,
    ));
    out.push_str(&log_ok("Successfully rendered"));
    out
}

/// Benchmark all files from caller-supplied (returncode, lines) per
/// file; stops early on keyboard interrupt flag.
pub fn benchmark_all<F>(
    files: &[String],
    run: F,
) -> BTreeMap<String, BenchmarkStats>
where
    F: Fn(&str) -> Option<(i32, Vec<String>)>,
{
    let mut stats = BTreeMap::new();
    for blendfile in files {
        match run(blendfile) {
            None => break, // KeyboardInterrupt
            Some((returncode, lines)) => {
                if returncode != 0 {
                    continue;
                }
                let (file_stats, _tiles) = benchmark_from_lines(&lines);
                stats.insert(blendfile.clone(), file_stats);
            }
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_conversions() {
        assert_eq!(human_readable_time_difference(65.5), "01:05.50");
        assert_eq!(human_readable_time_difference(3661.25), "01:01:01.25");
        assert!((human_readable_time_to_seconds("01:01:01.25") - 3661.25).abs() < 1e-9);
        assert!((human_readable_time_to_seconds("05.50") - 5.5).abs() < 1e-9);
    }

    #[test]
    fn parse_lines() {
        let lines: Vec<String> = [
            "Fra:1 Path Tracing Tile 3/4",
            "Total render time: 12.34",
            "Render time (without synchronization): 10.5",
            "Time: 00:13.00 (Saving: 00:00.10)",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let (stats, tiles) = benchmark_from_lines(&lines);
        assert_eq!(tiles, vec![(3, 4)]);
        assert_eq!(stats.cycles_total, Some(12.34));
        assert_eq!(stats.cycles_no_sync, Some(10.5));
        assert_eq!(stats.pipeline_total, Some(13.0));
        assert!(benchmark_summary(&stats).contains("Successfully rendered"));
    }

    #[test]
    fn args_parse() {
        let args = parse_args(&[
            "-b".into(),
            "/opt/blender".into(),
            "-v".into(),
            "-f".into(),
            "a.blend".into(),
            "b.blend".into(),
        ])
        .unwrap();
        assert_eq!(args.files.len(), 2);
        assert!(args.verbose);
    }
}

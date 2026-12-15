//! Extract line & function information from addresses in back-traces
//! using addr2line. Converted from upstream Blender
//! `tools/utils/addr2line_backtrace.py` (GPL-2.0-or-later).
//! The addr2line subprocess and file/stdin reading are recorded as
//! actions / caller-supplied lookups, not executed here.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "tools/utils/addr2line_backtrace.py";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str =
    "written-partial: addr2line subprocess and backtrace file/stdin reading recorded as actions/caller lookups, multiprocessing pool not reproduced";

/// Find `[0x...]` addresses: (address, byte range of whole match).
pub fn find_addresses(text: &str) -> Vec<(String, usize, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'0' && bytes[i + 2] == b'x' {
            let start = i + 3;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if end > start && end < bytes.len() && bytes[end] == b']' {
                out.push((text[i + 1..end].to_string(), i, end + 1));
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

pub fn value_as_percentage(value_partial: usize, value_final: usize) -> String {
    let percent = if value_final == 0 {
        0.0
    } else {
        value_partial as f64 / value_final as f64
    };
    format!("{:6.2}%", percent * 100.0)
}

pub fn progress_output(value_partial: usize, value_final: usize, info: &str, is_atty: bool) -> String {
    if is_atty {
        format!("\r\u{1b}[K[{}]: {info}", value_as_percentage(value_partial, value_final))
    } else {
        format!("[{}]: {info}\n", value_as_percentage(value_partial, value_final))
    }
}

/// Walk up from `filepath_reference` looking for a `.git` entry.
/// `exists` is the filesystem probe (recorded effect).
pub fn find_gitroot<F>(filepath_reference: &str, exists: F) -> Option<String>
where
    F: Fn(&Path) -> bool,
{
    let mut path = PathBuf::from(filepath_reference);
    loop {
        if exists(&path.join(".git")) {
            return Some(path.to_string_lossy().into_owned());
        }
        if !path.pop() {
            return None;
        }
    }
}

/// addr2line command for a chunk of addresses (recorded action).
pub fn addr2line_action(exe: &str, addr_list: &[String]) -> Vec<String> {
    let mut cmd = vec!["addr2line".to_string()];
    cmd.extend(addr_list.iter().cloned());
    cmd.push("--functions".into());
    cmd.push("--demangle".into());
    cmd.push(format!("--exe={exe}"));
    cmd
}

/// Interpret addr2line output: pairs of (function, line) become
/// `line: function`, with `base_path` prefixes rewritten to `./...`.
/// `elapsed` appends the timing suffix when `--time` is used.
pub fn addr2line_parse_output(
    output: &str,
    addr_list: &[String],
    base_path: &str,
    elapsed: Option<f64>,
) -> Vec<(String, String)> {
    let mut lines: Vec<&str> = output.trim_end().split('\n').collect();
    let mut result = Vec::new();
    while lines.len() >= 2 {
        let pair: Vec<&str> = lines.drain(..2).collect();
        let rewritten: Vec<String> = pair
            .iter()
            .map(|line| {
                if !base_path.is_empty() && line.starts_with(base_path) {
                    format!(".{}{}", std::path::MAIN_SEPARATOR, &line[base_path.len()..])
                } else {
                    line.to_string()
                }
            })
            .collect();
        let mut text = format!("{}: {}", rewritten[1], rewritten[0]);
        if let Some(secs) = elapsed {
            text = format!("{text} ({secs:.2})");
        }
        let addr = addr_list.get(result.len()).cloned().unwrap_or_default();
        result.push((addr, text));
    }
    result
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub exe: String,
    pub base: String,
    pub time_command: bool,
    pub jobs: i64,
    pub skip_last: usize,
    pub backtraces: Vec<String>,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            exe: String::new(),
            base: String::new(),
            time_command: false,
            jobs: 4,
            skip_last: 0,
            backtraces: Vec::new(),
        }
    }
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--exe" => args.exe = value(&mut i)?,
            "--base" => args.base = value(&mut i)?,
            "--time" => args.time_command = true,
            "--jobs" => args.jobs = value(&mut i)?.parse().map_err(|_| "jobs must be int")?,
            "--skip-last" => {
                args.skip_last = value(&mut i)?.parse().map_err(|_| "skip-last must be int")?
            }
            other if other.starts_with('-') => {
                return Err(format!("unrecognized argument: {other}"))
            }
            other => args.backtraces.push(other.to_string()),
        }
        i += 1;
    }
    if args.exe.is_empty() {
        return Err("--exe is required".to_string());
    }
    Ok(args)
}

pub fn backtraces_extract_from_text(backtrace_data: &str) -> BTreeSet<String> {
    find_addresses(backtrace_data)
        .into_iter()
        .map(|(addr, _, _)| addr)
        .collect()
}

/// Extract addresses, skipping the last `skip_last` distinct ones
/// (duplicates extend the skip, mirroring the original loop).
pub fn backtraces_extract_from_text_skip_last(
    backtrace_data: &str,
    skip_last: usize,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let addr_list: Vec<String> = find_addresses(backtrace_data)
        .into_iter()
        .map(|(addr, _, _)| addr)
        .collect();
    let mut addr_set: BTreeSet<String> = addr_list.iter().cloned().collect();
    let mut addr_set_skip: BTreeSet<String> = BTreeSet::new();
    let mut skip_last = skip_last;
    for (i, addr) in addr_list.iter().rev().enumerate() {
        if i == skip_last {
            break;
        }
        if addr_set_skip.contains(addr) {
            skip_last += 1;
            continue;
        }
        addr_set_skip.insert(addr.clone());
        addr_set.remove(addr);
    }
    (addr_set, addr_set_skip)
}

/// Chunk addresses round-robin across jobs (avoiding consecutive
/// addresses in one chunk), or one per job when jobs >= addresses.
pub fn chunk_addresses(addr_set: &BTreeSet<String>, jobs: usize) -> Vec<Vec<String>> {
    let jobs = jobs.max(1);
    if jobs >= addr_set.len() {
        return addr_set.iter().map(|a| vec![a.clone()]).collect();
    }
    let mut chunks: Vec<Vec<String>> = vec![Vec::new(); jobs];
    for (i, addr) in addr_set.iter().enumerate() {
        chunks[i % jobs].push(addr.clone());
    }
    chunks
}

/// Replace each `[addr]` in the text with `result (addr)`, or
/// `<SKIP> (addr)` for skipped addresses.
pub fn substitute_addresses(
    backtrace_data: &str,
    addr_map: &HashMap<String, String>,
    addr_set_skip: &HashSet<String>,
) -> String {
    let mut out = String::new();
    let mut last = 0;
    for (addr, start, end) in find_addresses(backtrace_data) {
        out.push_str(&backtrace_data[last..start]);
        if addr_set_skip.contains(&addr) {
            out.push_str(&format!("<SKIP> ({addr})"));
        } else if let Some(result) = addr_map.get(&addr) {
            out.push_str(&format!("{result} ({addr})"));
        } else {
            out.push_str(&backtrace_data[start..end]);
        }
        last = end;
    }
    out.push_str(&backtrace_data[last..]);
    out
}

/// Full per-file transform given a caller addr2line lookup:
/// chunk -> parsed (addr, text) pairs.
pub fn addr2line_for_filedata<F>(
    backtrace_data: &str,
    skip_last: usize,
    jobs: usize,
    lookup: F,
) -> String
where
    F: Fn(&[String]) -> Vec<(String, String)>,
{
    let (addr_set, addr_set_skip) = if skip_last == 0 {
        (backtraces_extract_from_text(backtrace_data), BTreeSet::new())
    } else {
        backtraces_extract_from_text_skip_last(backtrace_data, skip_last)
    };
    let mut addr_map: HashMap<String, String> = HashMap::new();
    for chunk in chunk_addresses(&addr_set, jobs) {
        for (addr, result) in lookup(&chunk) {
            addr_map.insert(addr, result);
        }
    }
    let skip_set: HashSet<String> = addr_set_skip.into_iter().collect();
    let mut updated = substitute_addresses(backtrace_data, &addr_map, &skip_set);
    updated.push('\n');
    updated
}

/// Normalize the base path: git root fallback, trailing separator.
pub fn normalize_base_path(base: &str, gitroot: Option<String>) -> String {
    let mut base_path = if base.is_empty() {
        gitroot.unwrap_or_default()
    } else {
        base.to_string()
    };
    if !base_path.is_empty() {
        while base_path.ends_with(std::path::MAIN_SEPARATOR) {
            base_path.pop();
        }
        base_path.push(std::path::MAIN_SEPARATOR);
    }
    base_path
}

pub fn effective_jobs(requested: i64, cpu_count: usize) -> usize {
    if requested <= 0 {
        cpu_count
    } else {
        requested as usize
    }
}

/// Progress info line for one finished address.
pub fn progress_info(done: usize, total: usize, skipped: usize) -> String {
    let skip_text = if skipped > 0 {
        format!(" (skipped {skipped})")
    } else {
        String::new()
    };
    format!("{done} of {total}{skip_text}")
}

pub type AddrMap = BTreeMap<String, String>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_and_skip_last() {
        let text = "a [0x10] b [0x20] c [0x10] d [0x30]";
        assert_eq!(backtraces_extract_from_text(text).len(), 3);
        let (kept, skipped) = backtraces_extract_from_text_skip_last(text, 1);
        assert!(skipped.contains("0x30"));
        assert_eq!(kept.len(), 2);
    }

    #[test]
    fn parse_output_swaps_pair() {
        let pairs = addr2line_parse_output(
            "main\n/src/blender/source/main.c:10\n",
            &["0x10".to_string()],
            "/src/blender/",
            None,
        );
        assert_eq!(pairs[0].1, "./source/main.c:10: main");
    }

    #[test]
    fn substitute_and_chunk() {
        let out = addr2line_for_filedata("x [0x10] y [0x20]", 1, 4, |chunk| {
            chunk.iter().map(|a| (a.clone(), "f.c:1: fn".to_string())).collect()
        });
        assert_eq!(out, "x f.c:1: fn (0x10) y <SKIP> (0x20)\n");
    }
}

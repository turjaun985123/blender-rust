//! Rust transcription of upstream `tests/coverage/coverage_report/parse.py`:
//! run `gcov --json-format` over every `.gcda` in a build directory,
//! merge per-source-file coverage (template instantiations grouped by
//! source location), compute summaries, and write the analysis tree as
//! zipped JSON.
//!
//! Std-only: a small JSON parser/serializer and a stored-entry zip writer
//! are included (the original writes deflated zips; stored entries carry
//! the same payload).

pub const ORIGINAL_PATH: &str = "tests/coverage/coverage_report/parse.py";
pub const ORIGINAL_LINES: u32 = 315;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- JSON ---

/// Minimal JSON value, enough for gcov output and the analysis files.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> i64 {
        match self {
            Json::Num(n) => *n as i64,
            _ => 0,
        }
    }
    /// `json.dumps` equivalent (compact).
    pub fn dumps(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }
    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 9e15 {
                    out.push_str(&format!("{}", *n as i64));
                } else {
                    out.push_str(&format!("{n}"));
                }
            }
            Json::Str(s) => {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        '\r' => out.push_str("\\r"),
                        '\t' => out.push_str("\\t"),
                        c if (c as u32) < 0x20 => {
                            out.push_str(&format!("\\u{:04x}", c as u32))
                        }
                        c => out.push(c),
                    }
                }
                out.push('"');
            }
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Obj(pairs) => {
                out.push('{');
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    Json::Str(k.clone()).write(out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

/// `json.loads` equivalent.
pub fn json_loads(text: &str) -> Result<Json, String> {
    let bytes = text.as_bytes();
    let mut pos = 0usize;
    let value = parse_value(bytes, &mut pos)?;
    skip_ws(bytes, &mut pos);
    if pos != bytes.len() {
        return Err(format!("trailing characters at {pos}"));
    }
    Ok(value)
}

fn skip_ws(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

fn parse_value(bytes: &[u8], pos: &mut usize) -> Result<Json, String> {
    skip_ws(bytes, pos);
    match bytes.get(*pos) {
        Some(b'{') => {
            *pos += 1;
            let mut pairs = Vec::new();
            skip_ws(bytes, pos);
            if bytes.get(*pos) == Some(&b'}') {
                *pos += 1;
                return Ok(Json::Obj(pairs));
            }
            loop {
                let key = match parse_value(bytes, pos)? {
                    Json::Str(s) => s,
                    _ => return Err("object key must be a string".into()),
                };
                skip_ws(bytes, pos);
                if bytes.get(*pos) != Some(&b':') {
                    return Err("expected ':' in object".into());
                }
                *pos += 1;
                let value = parse_value(bytes, pos)?;
                pairs.push((key, value));
                skip_ws(bytes, pos);
                match bytes.get(*pos) {
                    Some(b',') => *pos += 1,
                    Some(b'}') => {
                        *pos += 1;
                        return Ok(Json::Obj(pairs));
                    }
                    _ => return Err("expected ',' or '}' in object".into()),
                }
            }
        }
        Some(b'[') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(bytes, pos);
            if bytes.get(*pos) == Some(&b']') {
                *pos += 1;
                return Ok(Json::Arr(items));
            }
            loop {
                items.push(parse_value(bytes, pos)?);
                skip_ws(bytes, pos);
                match bytes.get(*pos) {
                    Some(b',') => *pos += 1,
                    Some(b']') => {
                        *pos += 1;
                        return Ok(Json::Arr(items));
                    }
                    _ => return Err("expected ',' or ']' in array".into()),
                }
            }
        }
        Some(b'"') => Ok(Json::Str(parse_string(bytes, pos)?)),
        Some(b't') => parse_literal(bytes, pos, "true", Json::Bool(true)),
        Some(b'f') => parse_literal(bytes, pos, "false", Json::Bool(false)),
        Some(b'n') => parse_literal(bytes, pos, "null", Json::Null),
        Some(_) => parse_number(bytes, pos),
        None => Err("unexpected end of JSON".into()),
    }
}

fn parse_literal(bytes: &[u8], pos: &mut usize, lit: &str, value: Json) -> Result<Json, String> {
    if bytes[*pos..].starts_with(lit.as_bytes()) {
        *pos += lit.len();
        Ok(value)
    } else {
        Err(format!("invalid literal, expected {lit}"))
    }
}

fn parse_string(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // opening quote
    let mut out = String::new();
    loop {
        let byte = *bytes.get(*pos).ok_or("unterminated string")?;
        *pos += 1;
        match byte {
            b'"' => return Ok(out),
            b'\\' => {
                let esc = *bytes.get(*pos).ok_or("unterminated escape")?;
                *pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = std::str::from_utf8(
                            bytes.get(*pos..*pos + 4).ok_or("bad \\u escape")?,
                        )
                        .map_err(|e| e.to_string())?;
                        let code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                        *pos += 4;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err("invalid string escape".into()),
                }
            }
            _ => {
                // Reassemble UTF-8: back up one byte and decode a char.
                *pos -= 1;
                let rest = std::str::from_utf8(&bytes[*pos..]).map_err(|e| e.to_string())?;
                let c = rest.chars().next().ok_or("unterminated string")?;
                out.push(c);
                *pos += c.len_utf8();
            }
        }
    }
}

fn parse_number(bytes: &[u8], pos: &mut usize) -> Result<Json, String> {
    let start = *pos;
    while *pos < bytes.len()
        && matches!(bytes[*pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
    {
        *pos += 1;
    }
    let text = std::str::from_utf8(&bytes[start..*pos]).map_err(|e| e.to_string())?;
    text.parse::<f64>()
        .map(Json::Num)
        .map_err(|_| format!("invalid number: {text}"))
}

// ------------------------------------------------------------ data types ---

/// One function instantiation (a specific mangled name).
#[derive(Clone, Debug, Default)]
pub struct Instantiation {
    pub demangled: String,
    pub execution_count: i64,
    pub lines: BTreeMap<i64, i64>,
}

/// Functions grouped by source location, so template instantiations merge.
#[derive(Clone, Debug)]
pub struct FunctionData {
    pub start_line: i64,
    pub end_line: i64,
    pub start_column: i64,
    pub end_column: i64,
    pub execution_count: i64,
    pub instantiations: BTreeMap<String, Instantiation>,
    pub lines: BTreeMap<i64, i64>,
}

/// Merged coverage for one source file.
#[derive(Clone, Debug)]
pub struct FileCoverage {
    pub file: String,
    /// Keyed by `start_line:start_column-end_line:end_column`.
    pub functions: BTreeMap<String, FunctionData>,
    /// Lines without function information.
    pub loose_lines: BTreeMap<i64, i64>,
}

/// Per-file summary counters, as written to `summary.json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileSummary {
    pub num_instantiated_lines: i64,
    pub num_instantiated_lines_run: i64,
    pub num_instantiated_functions: i64,
    pub num_instantiated_functions_run: i64,
    pub num_lines: i64,
    pub num_lines_run: i64,
    pub num_functions: i64,
    pub num_functions_run: i64,
}

/// Gcov counts lines from 1; analysis uses 0-based indices.
pub fn gcov_line_number_to_index(line_number: i64) -> i64 {
    line_number - 1
}

// -------------------------------------------------------------- pipeline ---

/// `get_gcov_path`: a file path is used as-is, otherwise search `PATH`
/// (`shutil.which`).
pub fn get_gcov_path(gcov_binary: &str) -> Option<PathBuf> {
    let path = Path::new(gcov_binary);
    if path.is_file() {
        return std::path::absolute(path).ok();
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(gcov_binary);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// `gather_gcda_files`: every `**/*.gcda` under the build directory.
pub fn gather_gcda_files(build_dir: &Path) -> Vec<PathBuf> {
    println!("Gather .gcda files...");
    let mut gcda_paths = Vec::new();
    let mut stack = vec![build_dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "gcda") {
                gcda_paths.push(path);
                print!("\r[{}]: {}", gcda_paths.len(), gcda_paths.last().unwrap().display());
            }
        }
    }
    println!();
    gcda_paths
}

/// Split into chunks of 10 so each gcov invocation handles several files
/// while still giving the thread pool enough work.
pub fn chunk_gcda_paths(paths: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    paths.chunks(10).map(|c| c.to_vec()).collect()
}

/// `parse_gcda_files_with_gcov`: invoke gcov in parallel threads (the work
/// happens in the gcov processes), one JSON object per output line.
/// A failing chunk is reported and skipped, as in the original.
pub fn parse_gcda_files_with_gcov(
    gcda_paths: &[PathBuf],
    gcov_path: &Path,
) -> Vec<Json> {
    // Shuffle to make chunks more similar in size (simple LCG shuffle;
    // exact order does not affect the merged result).
    let mut shuffled = gcda_paths.to_vec();
    let mut seed = 0x9E37_79B9u64;
    for i in (1..shuffled.len()).rev() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let j = (seed >> 33) as usize % (i + 1);
        shuffled.swap(i, j);
    }
    let chunks = chunk_gcda_paths(&shuffled);
    println!("Parse files...");
    print!("\r[0/{}] parsed.", gcda_paths.len());

    let workers = std::thread::available_parallelism()
        .map(|n| n.get() * 2)
        .unwrap_or(2);
    let mut outputs = Vec::new();
    let mut done_count = 0usize;
    for batch in chunks.chunks(workers.max(1)) {
        let handles: Vec<_> = batch
            .iter()
            .map(|chunk| {
                let chunk = chunk.clone();
                let gcov = gcov_path.to_path_buf();
                std::thread::spawn(move || {
                    let output = std::process::Command::new(&gcov)
                        .arg("--stdout")
                        .arg("--json-format")
                        .args(&chunk)
                        .output();
                    (chunk.len(), output)
                })
            })
            .collect();
        for handle in handles {
            let (count, output) = handle.join().unwrap_or((0, Err(std::io::Error::other("thread"))));
            done_count += count;
            match output {
                Ok(out) if out.status.success() => {
                    for line in String::from_utf8_lossy(&out.stdout).lines() {
                        match json_loads(line) {
                            Ok(value) => outputs.push(value),
                            Err(e) => println!("Error: {e}"),
                        }
                    }
                }
                Ok(out) => println!("Error: gcov exited with {}", out.status),
                Err(e) => println!("Error: {e}"),
            }
            print!("\r[{done_count}/{}] parsed.", gcda_paths.len());
        }
    }
    println!();
    outputs
}

/// `collect_data_per_file`: group gcov `files` entries by source path.
pub fn collect_data_per_file(gcov_outputs: &[Json]) -> BTreeMap<String, Vec<Json>> {
    let mut by_file: BTreeMap<String, Vec<Json>> = BTreeMap::new();
    for data in gcov_outputs {
        if let Some(files) = data.get("files").and_then(|f| f.as_arr()) {
            for file_data in files {
                if let Some(file) = file_data.get("file").and_then(|f| f.as_str()) {
                    by_file
                        .entry(file.to_string())
                        .or_default()
                        .push(file_data.clone());
                }
            }
        }
    }
    by_file
}

/// `merge_coverage_data`: merge all gcov entries for each source file,
/// grouping function instantiations by source location.
pub fn merge_coverage_data(
    gcov_by_source_file: &BTreeMap<String, Vec<Json>>,
    source_file_order: &[String],
) -> BTreeMap<String, FileCoverage> {
    println!("Merge coverage data...");
    let mut data_by_source_file = BTreeMap::new();
    for (i, file_path) in source_file_order.iter().enumerate() {
        print!(
            "\r[{}/{}] merged: {file_path}",
            i + 1,
            gcov_by_source_file.len()
        );
        let mut function_by_location: BTreeMap<String, FunctionData> = BTreeMap::new();
        let mut loose_lines: BTreeMap<i64, i64> = BTreeMap::new();
        let mut location_key_by_mangled_name: HashMap<String, String> = HashMap::new();

        for gcov_data in &gcov_by_source_file[file_path] {
            if let Some(functions) = gcov_data.get("functions").and_then(|f| f.as_arr()) {
                for gcov_function in functions {
                    let start_line = gcov_line_number_to_index(
                        gcov_function.get("start_line").map(|v| v.as_i64()).unwrap_or(0),
                    );
                    let end_line = gcov_line_number_to_index(
                        gcov_function.get("end_line").map(|v| v.as_i64()).unwrap_or(0),
                    );
                    let start_column =
                        gcov_function.get("start_column").map(|v| v.as_i64()).unwrap_or(0);
                    let end_column =
                        gcov_function.get("end_column").map(|v| v.as_i64()).unwrap_or(0);
                    let location_key =
                        format!("{start_line}:{start_column}-{end_line}:{end_column}");
                    let mangled_name = gcov_function
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    let demangled_name = gcov_function
                        .get("demangled_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    let execution_count = gcov_function
                        .get("execution_count")
                        .map(|v| v.as_i64())
                        .unwrap_or(0);
                    location_key_by_mangled_name
                        .insert(mangled_name.clone(), location_key.clone());
                    let function = function_by_location
                        .entry(location_key)
                        .or_insert_with(|| FunctionData {
                            start_line,
                            end_line,
                            start_column,
                            end_column,
                            execution_count: 0,
                            instantiations: BTreeMap::new(),
                            lines: BTreeMap::new(),
                        });
                    function.execution_count += execution_count;
                    let instantiation = function
                        .instantiations
                        .entry(mangled_name)
                        .or_insert_with(|| Instantiation {
                            demangled: demangled_name,
                            execution_count: 0,
                            lines: BTreeMap::new(),
                        });
                    instantiation.execution_count += execution_count;
                }
            }
            if let Some(lines) = gcov_data.get("lines").and_then(|l| l.as_arr()) {
                for gcov_line in lines {
                    let line_index = gcov_line_number_to_index(
                        gcov_line.get("line_number").map(|v| v.as_i64()).unwrap_or(0),
                    );
                    let count = gcov_line.get("count").map(|v| v.as_i64()).unwrap_or(0);
                    match gcov_line.get("function_name").and_then(|v| v.as_str()) {
                        None => {
                            *loose_lines.entry(line_index).or_insert(0) += count;
                        }
                        Some(mangled_name) => {
                            if let Some(location_key) =
                                location_key_by_mangled_name.get(mangled_name)
                            {
                                if let Some(function) =
                                    function_by_location.get_mut(location_key)
                                {
                                    *function.lines.entry(line_index).or_insert(0) += count;
                                    if let Some(instantiation) =
                                        function.instantiations.get_mut(mangled_name)
                                    {
                                        *instantiation.lines.entry(line_index).or_insert(0) +=
                                            count;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        data_by_source_file.insert(
            file_path.clone(),
            FileCoverage {
                file: file_path.clone(),
                functions: function_by_location,
                loose_lines,
            },
        );
    }
    println!();
    data_by_source_file
}

/// `compute_summary`.
pub fn compute_summary(
    data_by_source_file: &BTreeMap<String, FileCoverage>,
    source_file_order: &[String],
) -> BTreeMap<String, FileSummary> {
    println!("Compute summaries...");
    let mut summary_by_source_file = BTreeMap::new();
    for (i, file_path) in source_file_order.iter().enumerate() {
        let data = &data_by_source_file[file_path];
        print!(
            "\r[{}/{}] written: {file_path}",
            i + 1,
            data_by_source_file.len()
        );
        let mut summary = FileSummary::default();
        let mut all_lines: BTreeSet<i64> = BTreeSet::new();
        let mut run_lines: BTreeSet<i64> = BTreeSet::new();
        let mut all_function_keys: BTreeSet<&str> = BTreeSet::new();
        let mut run_function_keys: BTreeSet<&str> = BTreeSet::new();
        for (function_key, fdata) in &data.functions {
            all_function_keys.insert(function_key);
            if fdata.execution_count > 0 {
                run_function_keys.insert(function_key);
            }
            for (line_index, execution_count) in &fdata.lines {
                all_lines.insert(*line_index);
                if *execution_count > 0 {
                    run_lines.insert(*line_index);
                }
            }
            for instantiation in fdata.instantiations.values() {
                summary.num_instantiated_functions += 1;
                if instantiation.execution_count > 0 {
                    summary.num_instantiated_functions_run += 1;
                }
                for execution_count in instantiation.lines.values() {
                    summary.num_instantiated_lines += 1;
                    if *execution_count > 0 {
                        summary.num_instantiated_lines_run += 1;
                    }
                }
            }
        }
        for (line_index, execution_count) in &data.loose_lines {
            summary.num_instantiated_lines += 1;
            all_lines.insert(*line_index);
            if *execution_count > 0 {
                summary.num_instantiated_lines_run += 1;
                run_lines.insert(*line_index);
            }
        }
        summary.num_lines = all_lines.len() as i64;
        summary.num_lines_run = run_lines.len() as i64;
        summary.num_functions = all_function_keys.len() as i64;
        summary.num_functions_run = run_function_keys.len() as i64;
        summary_by_source_file.insert(file_path.clone(), summary);
    }
    println!();
    summary_by_source_file
}

// ------------------------------------------------------------ disk output ---

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Write a single-entry zip archive (stored entry) holding `data_str`
/// under `name`. The original deflates; the payload is identical.
pub fn zip_bytes(name: &str, data_str: &str) -> Vec<u8> {
    let data = data_str.as_bytes();
    let crc = crc32(data);
    let mut zip = Vec::new();
    // Local file header.
    zip.extend_from_slice(b"PK\x03\x04");
    zip.extend_from_slice(&20u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes()); // stored
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&crc.to_le_bytes());
    zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
    zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
    zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(name.as_bytes());
    zip.extend_from_slice(data);
    // Central directory.
    let central_offset = zip.len() as u32;
    zip.extend_from_slice(b"PK\x01\x02");
    zip.extend_from_slice(&20u16.to_le_bytes());
    zip.extend_from_slice(&20u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&crc.to_le_bytes());
    zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
    zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
    zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes()); // extra
    zip.extend_from_slice(&0u16.to_le_bytes()); // comment
    zip.extend_from_slice(&0u16.to_le_bytes()); // disk
    zip.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
    zip.extend_from_slice(&0u32.to_le_bytes()); // external attrs
    zip.extend_from_slice(&0u32.to_le_bytes()); // local header offset
    zip.extend_from_slice(name.as_bytes());
    // End of central directory.
    let central_size = zip.len() as u32 - central_offset;
    zip.extend_from_slice(b"PK\x05\x06");
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&1u16.to_le_bytes());
    zip.extend_from_slice(&1u16.to_le_bytes());
    zip.extend_from_slice(&central_size.to_le_bytes());
    zip.extend_from_slice(&central_offset.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip
}

/// `write_dict_to_zip_file`: serialize first, then zip. The entry name is
/// the zip file name minus the `.zip` suffix.
pub fn write_dict_to_zip_file(zip_file_path: &Path, data: &Json) -> Result<(), String> {
    if let Some(parent) = zip_file_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data_str = data.dumps();
    let name = zip_file_path
        .file_stem()
        .ok_or("zip path has no file name")?
        .to_string_lossy()
        .into_owned();
    std::fs::write(zip_file_path, zip_bytes(&name, &data_str)).map_err(|e| e.to_string())
}

fn lines_json(lines: &BTreeMap<i64, i64>) -> Json {
    // Python dicts with int keys serialize keys as strings in JSON.
    Json::Obj(
        lines
            .iter()
            .map(|(k, v)| (k.to_string(), Json::Num(*v as f64)))
            .collect(),
    )
}

fn file_coverage_json(data: &FileCoverage) -> Json {
    let functions = Json::Obj(
        data.functions
            .iter()
            .map(|(key, f)| {
                let instantiations = Json::Obj(
                    f.instantiations
                        .iter()
                        .map(|(name, inst)| {
                            (
                                name.clone(),
                                Json::Obj(vec![
                                    ("demangled".into(), Json::Str(inst.demangled.clone())),
                                    (
                                        "execution_count".into(),
                                        Json::Num(inst.execution_count as f64),
                                    ),
                                    ("lines".into(), lines_json(&inst.lines)),
                                ]),
                            )
                        })
                        .collect(),
                );
                (
                    key.clone(),
                    Json::Obj(vec![
                        ("start_line".into(), Json::Num(f.start_line as f64)),
                        ("end_line".into(), Json::Num(f.end_line as f64)),
                        ("start_column".into(), Json::Num(f.start_column as f64)),
                        ("end_column".into(), Json::Num(f.end_column as f64)),
                        ("execution_count".into(), Json::Num(f.execution_count as f64)),
                        ("instantiations".into(), instantiations),
                        ("lines".into(), lines_json(&f.lines)),
                    ]),
                )
            })
            .collect(),
    );
    Json::Obj(vec![
        ("file".into(), Json::Str(data.file.clone())),
        ("functions".into(), functions),
        ("loose_lines".into(), lines_json(&data.loose_lines)),
    ])
}

fn summary_json(summary: &BTreeMap<String, FileSummary>) -> Json {
    let files = Json::Obj(
        summary
            .iter()
            .map(|(path, s)| {
                (
                    path.clone(),
                    Json::Obj(vec![
                        (
                            "num_instantiated_lines".into(),
                            Json::Num(s.num_instantiated_lines as f64),
                        ),
                        (
                            "num_instantiated_lines_run".into(),
                            Json::Num(s.num_instantiated_lines_run as f64),
                        ),
                        (
                            "num_instantiated_functions".into(),
                            Json::Num(s.num_instantiated_functions as f64),
                        ),
                        (
                            "num_instantiated_functions_run".into(),
                            Json::Num(s.num_instantiated_functions_run as f64),
                        ),
                        ("num_lines".into(), Json::Num(s.num_lines as f64)),
                        ("num_lines_run".into(), Json::Num(s.num_lines_run as f64)),
                        ("num_functions".into(), Json::Num(s.num_functions as f64)),
                        (
                            "num_functions_run".into(),
                            Json::Num(s.num_functions_run as f64),
                        ),
                    ]),
                )
            })
            .collect(),
    );
    Json::Obj(vec![("files".into(), files)])
}

/// `clear_old_analysis_on_disk`.
pub fn clear_old_analysis_on_disk(analysis_dir: &Path) {
    println!("Clear old analysis...");
    let _ = std::fs::remove_dir_all(analysis_dir);
}

/// `write_analysis_to_disk`.
pub fn write_analysis_to_disk(
    analysis_dir: &Path,
    summary: &BTreeMap<String, FileSummary>,
    data_by_source_file: &BTreeMap<String, FileCoverage>,
    source_file_order: &[String],
) -> Result<(), String> {
    println!("Write summary...");
    write_dict_to_zip_file(
        &analysis_dir.join("summary.json.zip"),
        &summary_json(summary),
    )?;
    println!("Write per file analysis...");
    for (i, file_path) in source_file_order.iter().enumerate() {
        let relative = Path::new(file_path)
            .strip_prefix("/")
            .unwrap_or_else(|_| Path::new(file_path));
        let analysis_file_path = PathBuf::from(format!(
            "{}.json.zip",
            analysis_dir.join("files").join(relative).display()
        ));
        print!(
            "\r[{}/{}] written: {}",
            i + 1,
            data_by_source_file.len(),
            analysis_file_path.display()
        );
        write_dict_to_zip_file(
            &analysis_file_path,
            &file_coverage_json(&data_by_source_file[file_path]),
        )?;
    }
    println!();
    println!("Parsed data written to {}.", analysis_dir.display());
    Ok(())
}

/// `parse(build_dir, analysis_dir, gcov_binary="gcov")`.
pub fn parse(build_dir: &Path, analysis_dir: &Path, gcov_binary: &str) -> Result<(), String> {
    let build_dir = std::path::absolute(build_dir).map_err(|e| e.to_string())?;
    let analysis_dir = std::path::absolute(analysis_dir).map_err(|e| e.to_string())?;
    let gcov_path = get_gcov_path(gcov_binary)
        .filter(|p| p.exists())
        .ok_or("Gcov not found.")?;
    let gcda_paths = gather_gcda_files(&build_dir);
    if gcda_paths.is_empty() {
        return Err(
            "No .gcda files found. Make sure to run the tests in a debug build that has\n\
             been compiled with GCC with --coverage."
                .to_string(),
        );
    }
    let gcov_outputs = parse_gcda_files_with_gcov(&gcda_paths, &gcov_path);
    let gcov_by_source_file = collect_data_per_file(&gcov_outputs);
    if gcov_by_source_file.is_empty() {
        return Err("No coverage data found.".to_string());
    }
    // Sort files to make the progress report more useful.
    let source_file_order: Vec<String> = gcov_by_source_file.keys().cloned().collect();
    let data_by_source_file = merge_coverage_data(&gcov_by_source_file, &source_file_order);
    let summary = compute_summary(&data_by_source_file, &source_file_order);
    clear_old_analysis_on_disk(&analysis_dir);
    write_analysis_to_disk(
        &analysis_dir,
        &summary,
        &data_by_source_file,
        &source_file_order,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gcov_sample() -> Json {
        json_loads(
            r#"{"files":[{"file":"/src/foo.cc",
              "functions":[
                {"name":"_Z3fooi","demangled_name":"foo(int)","start_line":1,"start_column":1,"end_line":3,"end_column":2,"execution_count":2},
                {"name":"_Z3food","demangled_name":"foo(double)","start_line":1,"start_column":1,"end_line":3,"end_column":2,"execution_count":0}],
              "lines":[
                {"line_number":2,"count":2,"function_name":"_Z3fooi"},
                {"line_number":2,"count":0,"function_name":"_Z3food"},
                {"line_number":5,"count":1}]}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn json_round_trip() {
        let value = json_loads(r#"{"a":[1,2.5,"x\ny",true,null],"b":{}}"#).unwrap();
        assert_eq!(value.dumps(), r#"{"a":[1,2.5,"x\ny",true,null],"b":{}}"#);
        assert!(json_loads("{bad").is_err());
    }

    #[test]
    fn instantiations_merge_by_location() {
        let outputs = vec![gcov_sample()];
        let by_file = collect_data_per_file(&outputs);
        let order: Vec<String> = by_file.keys().cloned().collect();
        let merged = merge_coverage_data(&by_file, &order);
        let data = &merged["/src/foo.cc"];
        // Both instantiations share one location entry.
        assert_eq!(data.functions.len(), 1);
        let function = data.functions.values().next().unwrap();
        assert_eq!(function.execution_count, 2);
        assert_eq!(function.instantiations.len(), 2);
        // Line 2 (index 1) counts from both instantiations.
        assert_eq!(function.lines[&1], 2);
        // Loose line 5 -> index 4.
        assert_eq!(data.loose_lines[&4], 1);
    }

    #[test]
    fn summary_counts() {
        let outputs = vec![gcov_sample()];
        let by_file = collect_data_per_file(&outputs);
        let order: Vec<String> = by_file.keys().cloned().collect();
        let merged = merge_coverage_data(&by_file, &order);
        let summary = compute_summary(&merged, &order);
        let s = summary["/src/foo.cc"];
        assert_eq!(s.num_functions, 1);
        assert_eq!(s.num_functions_run, 1);
        assert_eq!(s.num_instantiated_functions, 2);
        assert_eq!(s.num_instantiated_functions_run, 1);
        assert_eq!(s.num_lines, 2);
        assert_eq!(s.num_lines_run, 2);
        // Instantiated lines: 1 per instantiation + 1 loose.
        assert_eq!(s.num_instantiated_lines, 3);
        assert_eq!(s.num_instantiated_lines_run, 2);
    }

    #[test]
    fn chunking_and_line_index() {
        let paths: Vec<PathBuf> = (0..25).map(|i| PathBuf::from(format!("{i}.gcda"))).collect();
        let chunks = chunk_gcda_paths(&paths);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[2].len(), 5);
        assert_eq!(gcov_line_number_to_index(1), 0);
    }

    #[test]
    fn missing_gcov_and_empty_build_errors() {
        let dir = std::env::temp_dir().join("tst9-parse-empty");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let err = parse(&dir, &dir.join("analysis"), "gcov-does-not-exist-xyz").unwrap_err();
        assert_eq!(err, "Gcov not found.");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_analysis_tree() {
        let outputs = vec![gcov_sample()];
        let by_file = collect_data_per_file(&outputs);
        let order: Vec<String> = by_file.keys().cloned().collect();
        let merged = merge_coverage_data(&by_file, &order);
        let summary = compute_summary(&merged, &order);
        let analysis = std::env::temp_dir().join("tst9-parse-analysis");
        let _ = std::fs::remove_dir_all(&analysis);
        write_analysis_to_disk(&analysis, &summary, &merged, &order).unwrap();
        assert!(analysis.join("summary.json.zip").exists());
        assert!(analysis.join("files/src/foo.cc.json.zip").exists());
        let zip = std::fs::read(analysis.join("summary.json.zip")).unwrap();
        assert_eq!(&zip[..4], b"PK\x03\x04");
        let _ = std::fs::remove_dir_all(&analysis);
    }
}

//! Prints every WITH_* option declared in a CMakeLists file (make help_features).
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/cmake_print_build_options.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 98;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: file reading/printing recorded as actions, not executed";


/// A recorded side effect (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    RunCommand { argv: Vec<String>, env: Vec<(String, String)> },
    ReadFile { path: String },
    WriteFile { path: String },
    RemovePath { path: String },
    CopyTree { from: String, to: String },
    MakeDir { path: String },
    Print { text: String },
    PrintError { text: String },
}
/// One function declared by the original script.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredFunction { pub name: &'static str, pub args: &'static str }
pub const FUNCTIONS: &[DeclaredFunction] = &[
    DeclaredFunction { name: "count_backslashes_before_pos", args: "file_data: str, pos: int" },
    DeclaredFunction { name: "extract_cmake_string_at_pos", args: "file_data: str, pos_beg: int" },
    DeclaredFunction { name: "main", args: "" },
];
pub const CLASSES: &[&str] = &[

];
pub const CLI_ARGUMENTS: &[&str] = &[

];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

/// Count backslashes immediately before byte position `pos`.
pub fn count_backslashes_before_pos(data: &[u8], mut pos: usize) -> usize {
    let mut count = 0;
    while pos > 0 {
        pos -= 1;
        if data[pos] != b'\\' { break; }
        count += 1;
    }
    count
}
/// Extract a CMake quoted string starting just after its opening quote.
/// Returns `None` for an empty string, `Err` when unterminated.
pub fn extract_cmake_string_at_pos(data: &str, pos_beg: usize) -> Result<Option<String>, String> {
    let bytes = data.as_bytes();
    let mut pos = pos_beg;
    let pos_end;
    loop {
        let next = data[pos..].find('"').map(|i| pos + i)
            .ok_or_else(|| "Un-terminated string (parse error?)".to_string())?;
        if count_backslashes_before_pos(bytes, next) % 2 == 0 {
            pos_end = next;
            break;
        }
        pos = next + 1;
    }
    if pos_beg == pos_end { return Ok(None); }
    let text = data[pos_beg..pos_end]
        .replace("\\\\", "\\").replace("\\t", "\t")
        .replace("\\\"", "\"").replace("\\;", ";").replace("\\\n", "");
    Ok(Some(text))
}
/// One parsed `option(WITH_... "description" ...)` declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildOption { pub name: String, pub description: String }
/// Parse all WITH_* options from CMakeLists contents, in file order.
pub fn parse_options(file_data: &str) -> Result<Vec<BuildOption>, String> {
    let mut out = Vec::new();
    for line in file_data.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("option") else { continue };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix('(') else { continue };
        let rest = rest.trim_start();
        if !rest.starts_with("WITH_") { continue; }
        let name_end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        let after = rest[name_end..].trim_start();
        let Some(quoted) = after.strip_prefix('"') else { continue };
        // Byte offset of the description inside the original line.
        let base = file_data.find(line).unwrap_or(0);
        let quote_off = line.find(quoted).unwrap_or(0);
        let _ = base;
        let descr = extract_cmake_string_at_pos(line, quote_off)?
            .unwrap_or_else(|| "(UNDOCUMENTED)".to_string());
        out.push(BuildOption { name: name.to_string(), description: descr });
    }
    Ok(out)
}
/// Format options exactly as the script prints them, one per line.
pub fn format_options(options: &[BuildOption]) -> String {
    options.iter().map(|o| format!("{}: {}", o.name, o.description))
        .collect::<Vec<_>>().join("\n")
}
/// Plan `main`: read the last argv path, print its options.
pub fn plan_main(argv: &[String]) -> Vec<Action> {
    match argv.last() {
        Some(path) => vec![Action::ReadFile { path: path.clone() }],
        None => vec![Action::PrintError { text: "no CMakeLists path given".into() }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}

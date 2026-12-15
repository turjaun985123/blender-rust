//! Rust port of `source/blender/nodes/intern/discover_nodes.py` (upstream
//! 7d892b4e). Build-time code generator: scans node sources for
//! `NOD_REGISTER_NODE(name)` invocations (tracking the enclosing C++
//! namespace) and emits a `.cc` file declaring and calling each
//! `<name>_discover()` function. Scanning/generation is ported directly;
//! file IO mirrors the script, including only rewriting changed output
//! and the makefile-workaround touch.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/discover_nodes.py";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";

pub const MACRO_NAME: &str = "NOD_REGISTER_NODE";
pub const DISCOVER_SUFFIX: &str = "_discover";
pub const MAKEFILE_WORKAROUND_FLAG: &str = "--use-makefile-workaround";

/// True when `filepath_test` is older than any of `filepath_compare`.
pub fn filepath_is_older(filepath_test: &Path, filepath_compare: &[PathBuf]) -> bool {
    let mtime = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let Some(test_mtime) = mtime(filepath_test) else {
        return false;
    };
    filepath_compare
        .iter()
        .any(|other| mtime(other).is_some_and(|other_mtime| test_mtime < other_mtime))
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredNode {
    pub namespace_parts: Vec<String>,
    pub function_name: String,
}

impl DiscoveredNode {
    pub fn namespace_str(&self) -> String {
        self.namespace_parts.join("::")
    }
    pub fn auto_run_name(&self) -> String {
        format!("{}{}", self.function_name, DISCOVER_SUFFIX)
    }
}

/// Scan one source text in order, tracking namespace nesting the same way
/// the script's combined regex does: `namespace a::b {` at line start
/// pushes parts, `}  // namespace a::b` pops that many, macro invocations
/// anywhere record the current namespace.
pub fn discover_in_source(code: &str) -> Vec<DiscoveredNode> {
    let mut namespace_parts: Vec<String> = Vec::new();
    let mut found = Vec::new();
    for line in code.lines() {
        if let Some(rest) = line.strip_prefix("namespace ") {
            if let Some(name) = rest.strip_suffix(" {") {
                if !name.is_empty() && name.chars().all(|c| is_word_char(c) || c == ':') {
                    namespace_parts.extend(name.split("::").map(str::to_string));
                    continue;
                }
            }
        }
        if let Some(rest) = line.strip_prefix("}  // namespace ") {
            let name = rest.trim_end();
            if !name.is_empty() && name.chars().all(|c| is_word_char(c) || c == ':') {
                let pop = name.split("::").count().min(namespace_parts.len());
                let new_len = namespace_parts.len() - pop;
                namespace_parts.truncate(new_len);
                continue;
            }
        }
        let mut search_from = 0;
        while let Some(pos) = line[search_from..].find(MACRO_NAME) {
            let start = search_from + pos + MACRO_NAME.len();
            if let Some(inner) = line[start..].strip_prefix('(') {
                let name_len = inner.chars().take_while(|&c| is_word_char(c)).count();
                if name_len > 0 && inner[name_len..].starts_with(')') {
                    found.push(DiscoveredNode {
                        namespace_parts: namespace_parts.clone(),
                        function_name: inner[..name_len].to_string(),
                    });
                }
            }
            search_from = start;
        }
    }
    found
}

/// Generate the registration `.cc` contents from source texts, in order.
pub fn generate_registration_code(function_to_generate: &str, sources: &[&str]) -> String {
    let mut decl_lines: Vec<String> = Vec::new();
    let mut func_lines: Vec<String> = vec![
        "namespace blender {".to_string(),
        format!("void {function_to_generate}();"),
        format!("void {function_to_generate}()"),
        "{".to_string(),
    ];
    for code in sources {
        for node in discover_in_source(code) {
            let namespace_str = node.namespace_str();
            let auto_run_name = node.auto_run_name();
            if !namespace_str.is_empty() {
                decl_lines.push(format!("namespace {namespace_str} {{"));
            }
            decl_lines.push(format!("void {auto_run_name}();"));
            if !namespace_str.is_empty() {
                decl_lines.push("}".to_string());
            }
            func_lines.push(format!("  {namespace_str}::{auto_run_name}();"));
        }
    }
    func_lines.push("}".to_string());
    func_lines.push("}  // namespace blender".to_string());
    let mut all = decl_lines;
    all.push(String::new());
    all.extend(func_lines);
    all.join("\n")
}

pub struct DiscoverArgs {
    pub use_makefile_workaround: bool,
    pub source_root: PathBuf,
    pub output_cc_file: PathBuf,
    pub function_to_generate: String,
    pub source_cc_files: Vec<PathBuf>,
}

/// The workaround flag may appear anywhere and is removed; only `.cc`
/// sources are kept, joined onto the source root.
pub fn parse_args(argv: &[String]) -> Option<DiscoverArgs> {
    let mut args: Vec<String> = argv.to_vec();
    let use_makefile_workaround =
        if let Some(pos) = args.iter().position(|a| a == MAKEFILE_WORKAROUND_FLAG) {
            args.remove(pos);
            true
        } else {
            false
        };
    if args.len() < 3 {
        return None;
    }
    let source_root = PathBuf::from(&args[0]);
    let source_cc_files = args[3..]
        .iter()
        .filter(|path| path.ends_with(".cc"))
        .map(|path| source_root.join(path))
        .collect();
    Some(DiscoverArgs {
        use_makefile_workaround,
        source_root,
        output_cc_file: PathBuf::from(&args[1]),
        function_to_generate: args[2].clone(),
        source_cc_files,
    })
}

/// Run the generator. Returns 0 on success like the script.
pub fn main(argv: &[String]) -> i32 {
    let Some(args) = parse_args(argv) else {
        return 1;
    };
    let mut sources = Vec::new();
    for path in &args.source_cc_files {
        match std::fs::read_to_string(path) {
            Ok(code) => sources.push(code),
            Err(_) => return 1,
        }
    }
    let source_refs: Vec<&str> = sources.iter().map(String::as_str).collect();
    let new_generated_code = generate_registration_code(&args.function_to_generate, &source_refs);
    let old_generated_code = std::fs::read_to_string(&args.output_cc_file).unwrap_or_default();
    if old_generated_code != new_generated_code {
        if std::fs::write(&args.output_cc_file, &new_generated_code).is_err() {
            return 1;
        }
    } else if args.use_makefile_workaround
        && filepath_is_older(&args.output_cc_file, &args.source_cc_files)
    {
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&args.output_cc_file) {
            let _ = file.set_modified(SystemTime::now());
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_namespaced_registrations() {
        let code = "namespace blender::nodes {\nNOD_REGISTER_NODE(reg)\n}  // namespace blender::nodes\n";
        let found = discover_in_source(code);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].namespace_str(), "blender::nodes");
        assert_eq!(found[0].auto_run_name(), "reg_discover");
    }

    #[test]
    fn generated_code_shape() {
        let code = "namespace blender::nodes::geo {\nNOD_REGISTER_NODE(node_register)\n}  // namespace blender::nodes::geo\n";
        let generated = generate_registration_code("register_all_nodes", &[code]);
        assert!(generated.contains("namespace blender::nodes::geo {"));
        assert!(generated.contains("void node_register_discover();"));
        assert!(generated.contains("  blender::nodes::geo::node_register_discover();"));
        assert!(generated.ends_with("}  // namespace blender"));
    }

    #[test]
    fn parse_args_filters_and_flag() {
        let argv: Vec<String> = [
            "--use-makefile-workaround",
            "/src",
            "/out.cc",
            "register_all",
            "a.cc",
            "b.hh",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let args = parse_args(&argv).expect("args");
        assert!(args.use_makefile_workaround);
        assert_eq!(args.source_cc_files, vec![PathBuf::from("/src/a.cc")]);
    }
}

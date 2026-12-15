//! Shader source dependency graph: include resolution, builtin/shared-variable lookup and printf format extraction.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_dependency.cc";
pub const ORIGINAL_LINES: u32 = 800;
pub const STATUS: &str = "written-partial: baked source tables and the material function library contents are registry descriptors";


use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltinBits(pub u64);
impl BuiltinBits {
    pub const MODEL: u64 = 1 << 0;
    pub const VIEW: u64 = 1 << 1;
    pub const PROJECTION: u64 = 1 << 2;
    pub const NORMAL: u64 = 1 << 3;
    pub const CLIP: u64 = 1 << 4;
    pub const POINT_SIZE: u64 = 1 << 5;
    pub const PRINT: u64 = 1 << 6;
    pub fn union(self, other: BuiltinBits) -> BuiltinBits { BuiltinBits(self.0 | other.0) }
    pub fn contains(&self, bit: u64) -> bool { self.0 & bit != 0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetadataBuiltin { ModelMatrix, ViewMatrix, ProjectionMatrix, NormalMatrix, ClipPlanes, PointSize, Print }
pub fn convert_builtin_bit(builtin: MetadataBuiltin) -> BuiltinBits {
    BuiltinBits(match builtin {
        MetadataBuiltin::ModelMatrix => BuiltinBits::MODEL,
        MetadataBuiltin::ViewMatrix => BuiltinBits::VIEW,
        MetadataBuiltin::ProjectionMatrix => BuiltinBits::PROJECTION,
        MetadataBuiltin::NormalMatrix => BuiltinBits::NORMAL,
        MetadataBuiltin::ClipPlanes => BuiltinBits::CLIP,
        MetadataBuiltin::PointSize => BuiltinBits::POINT_SIZE,
        MetadataBuiltin::Print => BuiltinBits::PRINT,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgumentType { None, Str, Uint, Int, Float }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintfBlock { pub arg_type: ArgumentType, pub fmt: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintfFormat { pub blocks: Vec<PrintfBlock>, pub format_str: String }
/// Split a printf format into literal/argument blocks, resolving escapes.
pub fn parse_printf_format(format: &str) -> PrintfFormat {
    let unescaped = format.replace("\\n", "\n").replace("\\t", "\t")
        .replace("\\v", "\u{b}").replace("\\'", "'").replace("\\\"", "\"")
        .replace("\\\\", "\\");
    let mut blocks = Vec::new();
    let mut literal = String::new();
    let chars: Vec<char> = unescaped.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' && i + 1 < chars.len() {
            if chars[i + 1] == '%' { literal.push('%'); i += 2; continue; }
            // Consume flags/width/precision up to the conversion letter.
            let mut j = i + 1;
            while j < chars.len() && "-+ #0123456789.*".contains(chars[j]) { j += 1; }
            if j < chars.len() {
                if !literal.is_empty() {
                    blocks.push(PrintfBlock { arg_type: ArgumentType::None, fmt: std::mem::take(&mut literal) });
                }
                let arg_type = match chars[j] {
                    's' => ArgumentType::Str,
                    'u' | 'x' | 'X' | 'o' => ArgumentType::Uint,
                    'd' | 'i' => ArgumentType::Int,
                    'f' | 'e' | 'g' | 'a' => ArgumentType::Float,
                    _ => ArgumentType::None,
                };
                blocks.push(PrintfBlock { arg_type, fmt: chars[i..=j].iter().collect() });
                i = j + 1;
                continue;
            }
        }
        literal.push(chars[i]); i += 1;
    }
    if !literal.is_empty() {
        blocks.push(PrintfBlock { arg_type: ArgumentType::None, fmt: literal });
    }
    PrintfFormat { blocks, format_str: unescaped }
}
pub fn printf_format_hash(format: &str) -> u32 {
    // FNV-1a, stable across runs for format-table keys.
    let mut hash: u32 = 0x811c9dc5;
    for b in format.bytes() { hash ^= b as u32; hash = hash.wrapping_mul(0x01000193); }
    hash
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedVariable { pub ty: String, pub name: String }
#[derive(Clone, Debug, Default)]
pub struct SourceEntry {
    pub name: String, pub source: String,
    pub dependencies: Vec<String>,
    pub builtins: BuiltinBits,
    pub shared_variables: Vec<SharedVariable>,
    pub printf_formats: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action { Init, Exit, ReportMissingDependency(String) }
#[derive(Debug, Default)]
pub struct DependencyGraph {
    sources: HashMap<String, SourceEntry>,
    printf_formats: HashMap<u32, PrintfFormat>,
    material_functions: HashMap<String, String>, // function -> library
    pub force_print_injection: bool,
    pub actions: Vec<Action>,
}
impl DependencyGraph {
    pub fn init(&mut self) { self.actions.push(Action::Init); }
    pub fn exit(&mut self) {
        self.sources.clear(); self.printf_formats.clear();
        self.actions.push(Action::Exit);
    }
    pub fn add_source(&mut self, entry: SourceEntry) {
        for fmt in &entry.printf_formats {
            self.printf_formats.insert(printf_format_hash(fmt), parse_printf_format(fmt));
        }
        self.sources.insert(entry.name.clone(), entry);
    }
    pub fn get_source(&self, name: &str) -> Option<&str> {
        self.sources.get(name).map(|e| e.source.as_str())
    }
    pub fn filename_from_source(&self, source: &str) -> Option<&str> {
        self.sources.values().find(|e| e.source == source).map(|e| e.name.as_str())
    }
    pub fn get_builtins(&self, name: &str) -> BuiltinBits {
        self.sources.get(name).map_or(BuiltinBits(0), |e| e.builtins)
    }
    pub fn get_shared_variables(&self, name: &str) -> &[SharedVariable] {
        self.sources.get(name).map_or(&[], |e| &e.shared_variables)
    }
    pub fn has_printf(&self) -> bool { !self.printf_formats.is_empty() }
    pub fn get_printf_format(&self, hash: u32) -> Option<&PrintfFormat> {
        self.printf_formats.get(&hash)
    }
    /// Depth-first include resolution: dependencies first, each source once.
    /// Missing dependencies are reported as actions and skipped.
    pub fn resolved_source(&mut self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut stack = vec![name.to_string()];
        let mut missing = Vec::new();
        while let Some(current) = stack.pop() {
            if !seen.insert(current.clone()) { continue; }
            match self.sources.get(&current) {
                Some(entry) => {
                    out.push(current.clone());
                    for dep in entry.dependencies.iter().rev() { stack.push(dep.clone()); }
                }
                None => missing.push(current),
            }
        }
        for m in missing { self.actions.push(Action::ReportMissingDependency(m)); }
        out.reverse();
        out
    }
    pub fn register_material_function(&mut self, function: &str, library: &str) {
        self.material_functions.insert(function.to_string(), library.to_string());
    }
    pub fn material_library_get_function(&self, name: &str) -> Option<&str> {
        self.material_functions.get(name).map(|s| s.as_str())
    }
    pub fn material_library_use_function(&self, used: &mut HashSet<String>, name: &str) {
        if let Some(lib) = self.material_functions.get(name) {
            used.insert(lib.clone());
        }
    }
    /// Line-numbered excerpt around a byte offset, for error reporting.
    pub fn excerpt_with_line_number(source: &str, offset: usize) -> String {
        let upto = &source[..offset.min(source.len())];
        let line = upto.matches('\n').count() + 1;
        let text = source.lines().nth(line - 1).unwrap_or("");
        format!("{line:5} | {text}")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn printf_blocks() {
        let f = parse_printf_format("value %d and %.2f %% done\\n");
        let types: Vec<ArgumentType> = f.blocks.iter().map(|b| b.arg_type).collect();
        assert!(types.contains(&ArgumentType::Int));
        assert!(types.contains(&ArgumentType::Float));
        assert!(f.format_str.ends_with('\n'));
    }
    #[test] fn resolution_order_and_missing() {
        let mut g = DependencyGraph::default();
        g.add_source(SourceEntry { name: "main".into(), source: "m".into(),
            dependencies: vec!["common".into(), "gone".into()], ..Default::default() });
        g.add_source(SourceEntry { name: "common".into(), source: "c".into(),
            dependencies: vec!["base".into()], ..Default::default() });
        g.add_source(SourceEntry { name: "base".into(), source: "b".into(), ..Default::default() });
        assert_eq!(g.resolved_source("main"), vec!["base", "common", "main"]);
        assert!(g.actions.iter().any(|a| matches!(a, Action::ReportMissingDependency(_))));
    }
    #[test] fn material_library() {
        let mut g = DependencyGraph::default();
        g.register_material_function("node_noise", "noise_lib");
        let mut used = HashSet::new();
        g.material_library_use_function(&mut used, "node_noise");
        assert!(used.contains("noise_lib"));
    }
}


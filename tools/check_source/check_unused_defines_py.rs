//! Find preprocessor defines that are never used anywhere else in the source tree.
//!
//! Converted from upstream Blender `tools/check_source/check_unused_defines.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_unused_defines.py";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";


use std::collections::{BTreeMap, BTreeSet};

pub const SOURCE_DIRS: &[&str] = &["source"];
pub const SOURCE_EXT: &[&str] = &[
    ".c", ".h", ".cpp", ".hpp", ".cc", ".hh", ".cxx", ".hxx", ".inl", ".m", ".mm", ".glsl",
];

pub fn is_text(filename: &str) -> bool {
    SOURCE_EXT.iter().any(|ext| filename.ends_with(ext))
}

/// Remove `//` and `/* */` comments while preserving quoted strings.
pub fn remove_comments(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' | b'\'' => {
                let quote = bytes[i];
                let start = i;
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == quote || bytes[i] == b'\n' {
                        break;
                    }
                    i += 1;
                }
                let end = (i + 1).min(bytes.len());
                out.push_str(&source[start..end]);
                i = end;
            }
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'*' => {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(bytes.len());
            }
            _ => {
                let ch_len = source[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                out.push_str(&source[i..i + ch_len]);
                i += ch_len;
            }
        }
    }
    out
}

/// Identifier tokens `[A-Za-z_][A-Za-z_0-9]*` in order.
pub fn words_in(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() || c == '_' || (!current.is_empty() && c.is_ascii_digit()) {
            current.push(c);
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// `#define NAME` names at line starts (allowing leading whitespace).
pub fn defines_in(text: &str) -> Vec<String> {
    let mut defines = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix("#define") {
            if rest.starts_with(|c: char| c.is_whitespace()) {
                if let Some(name) = words_in(rest.trim_start()).into_iter().next() {
                    defines.push(name);
                }
            }
        }
    }
    defines
}

#[derive(Debug, Default)]
pub struct TermIndex {
    pub words: BTreeSet<String>,
    /// Words seen at least twice (a define used once is its definition).
    pub words_multi: BTreeSet<String>,
    pub defines: BTreeMap<String, String>,
}

impl TermIndex {
    /// Fold one file in (upstream `extract_terms` over comment-free text).
    pub fn extract_terms(&mut self, filename: &str, data_src: &str) {
        let no_comments = remove_comments(data_src);
        for word in words_in(&no_comments) {
            if !self.words.insert(word.clone()) {
                self.words_multi.insert(word);
            }
        }
        for define in defines_in(&no_comments) {
            self.defines.insert(define, filename.to_string());
        }
    }

    /// `(filename, define)` pairs for defines never used elsewhere,
    /// sorted as upstream prints them.
    pub fn unused(&self) -> Vec<(String, String)> {
        let mut pairs: Vec<(String, String)> = self
            .defines
            .iter()
            .filter(|(define, _)| !self.words_multi.contains(*define))
            .map(|(define, file)| (file.clone(), define.clone()))
            .collect();
        pairs.sort();
        pairs
    }

    pub fn summary(&self) -> String {
        format!(
            "Found {} defines, searching {} terms...",
            self.defines.len(),
            self.words_multi.len()
        )
    }

    pub fn report_lines(&self) -> Vec<String> {
        self.unused().into_iter().map(|(file, define)| format!("{define} -> {file}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unused_detection() {
        let mut index = TermIndex::default();
        index.extract_terms("a.h", "#define USED 1\n#define UNUSED 2\n/* UNUSED in comment */\n");
        index.extract_terms("b.c", "int x = USED; const char *s = \"// not comment\";\n");
        assert_eq!(index.unused(), vec![("a.h".to_string(), "UNUSED".to_string())]);
        assert!(is_text("x.glsl") && !is_text("x.py"));
        assert_eq!(remove_comments("a /* c */ b // d\ne"), "a  b \ne");
    }
}

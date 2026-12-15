//! Check SPDX license/copyright headers: presence, placement, blank-line separation and known identifiers, with usage statistics.
//!
//! Converted from upstream Blender `tools/check_source/check_licenses.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_licenses.py";
pub const ORIGINAL_LINES: u32 = 604;
pub const STATUS: &str = "written";


use std::collections::BTreeMap;

pub const YEAR_MIN: i64 = 1950;
pub const USE_MULTIPROCESS: bool = false;
pub const EXPECT_SPDX_IN_FIRST_CHARS: usize = 1024;
pub const SPDX_IDENTIFIER_FILE_REL: &str = "doc/license/SPDX-license-identifiers.txt";
pub const SPDX_IDENTIFIER_UNKNOWN: &str = "*Unknown License*";

/// Parse the acceptable-identifier list: first token of lines that
/// link to spdx.org.
pub fn acceptable_licenses(identifier_file_text: &str) -> Vec<String> {
    let mut lines: Vec<&str> = identifier_file_text.lines().collect();
    lines.sort();
    lines
        .iter()
        .filter(|l| l.contains("https://spdx.org/licenses/"))
        .filter_map(|l| l.split_whitespace().next().map(|s| s.to_string()))
        .collect()
}

pub fn filename_is_c_compat(filename: &str) -> bool {
    [
        ".c", ".h", ".cc", ".cxx", ".cpp", ".hh", ".hxx", ".hpp", ".inl", ".m", ".mm",
        ".glsl", ".cl", ".cu", ".metal", ".msl", ".osl", ".tables",
    ]
    .iter()
    .any(|ext| filename.ends_with(ext))
}

pub fn filename_is_cmake(filename: &str) -> bool {
    filename.ends_with("CMakeLists.txt") || filename.ends_with(".cmake")
}

pub fn filename_is_script_compat(filename: &str) -> bool {
    filename.ends_with(".py") || filename.ends_with(".sh") || filename.ends_with("GNUmakefile")
}

// ---------------------------------------------------------------------
// Cursor motion over text (byte indices; headers are ASCII in practice).

/// Next line start where `fn` fails for the line at `index`.
pub fn txt_next_line_while_fn(text: &str, mut index: usize, f: impl Fn(&str) -> bool) -> usize {
    while index < text.len() {
        let index_prev = index;
        index = text[index..].find('\n').map(|e| index + e).unwrap_or(text.len());
        if !f(&text[index_prev..index]) {
            return index_prev;
        }
        index += 1;
    }
    index
}

/// Extend `pos` to just before the next EOL (or past it when stepping).
pub fn txt_next_eol(text: &str, pos: usize, limit: usize, step_over: bool) -> usize {
    if pos + 1 >= text.len() {
        return pos;
    }
    if text.as_bytes()[pos] == b'\n' {
        return pos + usize::from(step_over);
    }
    match text[pos..limit.min(text.len())].find('\n') {
        None => limit,
        Some(rel) => pos + rel + usize::from(step_over),
    }
}

pub fn txt_prev_bol(text: &str, pos: usize, limit: usize) -> usize {
    if pos == 0 {
        return pos;
    }
    if text.as_bytes()[pos - 1] == b'\n' {
        return pos;
    }
    match text[limit..pos].rfind('\n') {
        None => limit,
        Some(rel) => limit + rel + 1,
    }
}

/// Replace plausible years (and year ranges) with `#`s so headers that
/// differ only by year group together. `year_max` is today+1 upstream.
pub fn txt_anonymous_years(text: &str, year_max: i64) -> String {
    fn replace_numbers(text: &str, year_max: i64, ranges: bool) -> String {
        let bytes = text.as_bytes();
        let mut out = String::new();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_digit() {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let first: i64 = text[start..i].parse().unwrap_or(-1);
                if ranges && i < bytes.len() && bytes[i] == b'-' {
                    let mut j = i + 1;
                    while j < bytes.len() && bytes[j].is_ascii_digit() {
                        j += 1;
                    }
                    if j > i + 1 {
                        let second: i64 = text[i + 1..j].parse().unwrap_or(-1);
                        if (YEAR_MIN..=year_max).contains(&first)
                            && (YEAR_MIN..=year_max).contains(&second)
                        {
                            out.push_str(&"#".repeat(i - start));
                            out.push_str(&text[i..j]);
                            i = j;
                            continue;
                        }
                    }
                    out.push_str(&text[start..i]);
                    continue;
                }
                if !ranges && (YEAR_MIN..=year_max).contains(&first) {
                    out.push_str(&"#".repeat(i - start));
                } else {
                    out.push_str(&text[start..i]);
                }
            } else {
                // Copy one UTF-8 char.
                let ch_len = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                out.push_str(&text[i..i + ch_len]);
                i += ch_len;
            }
        }
        out
    }
    replace_numbers(&replace_numbers(text, year_max, true), year_max, false)
}

/// Find an indented block starting at `find`, spanning continuation
/// lines indented to align under the found text. `(-1, -1)` if absent.
pub fn txt_find_next_indented_block(text: &str, find: &str, pos: usize, limit: usize) -> (i64, i64) {
    let limit = limit.min(text.len());
    let Some(rel) = text[pos..limit].find(find) else {
        return (-1, -1);
    };
    let pos_found = pos + rel;
    let mut pos_next = txt_next_eol(text, pos_found, limit.saturating_sub(1), false) + 1;
    if pos_next != limit {
        let pos_found_indent = pos_found - txt_prev_bol(text, pos_found, 0);
        loop {
            let pos_next_test = pos_next + pos_found_indent;
            let pos_next_step = pos_next_test + find.len();
            if pos_next_step <= text.len()
                && text[pos_next_test..pos_next_step].trim().is_empty()
                && pos_next_step - pos_next_test == find.len()
            {
                pos_next = txt_next_eol(text, pos_next_step, limit.saturating_sub(1), false) + 1;
            } else {
                break;
            }
        }
    }
    (pos_found as i64, pos_next as i64)
}

// ---------------------------------------------------------------------
// License checker.

#[derive(Debug, Default)]
pub struct Checker {
    pub acceptable: Vec<String>,
    pub stats: BTreeMap<String, usize>,
    pub report_unique_header_mapping: bool,
    pub mapping: BTreeMap<String, Vec<String>>,
    pub year_max: i64,
}

impl Checker {
    pub fn new(acceptable: Vec<String>, year_max: i64) -> Self {
        let mut stats = BTreeMap::new();
        stats.insert(SPDX_IDENTIFIER_UNKNOWN.to_string(), 0);
        Self { acceptable, stats, report_unique_header_mapping: false, mapping: BTreeMap::new(), year_max }
    }

    fn count_unknown(&mut self) {
        *self.stats.entry(SPDX_IDENTIFIER_UNKNOWN.to_string()).or_insert(0) += 1;
    }

    /// Check one file's contents; returns the diagnostic lines upstream
    /// prints. Intentionally strict: exact spacing, no trailing space.
    pub fn check_contents(&mut self, filepath: &str, text: &str) -> Vec<String> {
        let mut messages = Vec::new();
        let header_len = EXPECT_SPDX_IN_FIRST_CHARS.min(text.len());
        // Keep the slice on a char boundary.
        let mut header_end = header_len;
        while header_end > 0 && !text.is_char_boundary(header_end) {
            header_end -= 1;
        }
        let text_header = &text[..header_end];
        let license_id = " SPDX-License-Identifier: ";
        let Some(license_id_beg) = text_header.find(license_id) else {
            if text.trim_end().is_empty() {
                return messages; // Allow completely empty files.
            }
            messages.push(format!("Missing {license_id}{filepath}"));
            self.count_unknown();
            return messages;
        };

        // Copyright blocks, possibly multi-line indented, before the license.
        let copyright_id = " SPDX-FileCopyrightText: ";
        let mut copyright_id_step = 0usize;
        let mut copyright_id_beg: i64 = -1;
        let mut copyright_id_end: i64 = -1;
        loop {
            let (beg, end) = txt_find_next_indented_block(
                text_header, copyright_id, copyright_id_step, license_id_beg,
            );
            if beg == -1 {
                break;
            }
            if copyright_id_end == -1 {
                copyright_id_beg = beg;
            } else {
                let lines = text_header[copyright_id_end as usize..beg as usize].matches('\n').count();
                if lines != 0 {
                    messages.push(format!(
                        "Expected no blank lines, found {lines} between \"{copyright_id}\": {filepath}"
                    ));
                }
            }
            copyright_id_end = end;
            copyright_id_step = end as usize;
        }
        if copyright_id_beg == -1 {
            messages.push(format!("Missing {copyright_id}{filepath}"));
            self.count_unknown();
            return messages;
        }
        let copyright_id_beg = copyright_id_beg as usize;
        let copyright_id_end = copyright_id_end as usize;

        let mut blank_lines = text[..copyright_id_beg].matches('\n').count();
        if filename_is_script_compat(filepath) && blank_lines > 0 && text.starts_with("#!/") {
            blank_lines -= 1;
        }
        if blank_lines > 0 {
            messages.push(format!("SPDX \"{copyright_id}\" not on first line: {filepath}"));
        }

        let leading_char = text_header[txt_prev_bol(text_header, license_id_beg, 0)..license_id_beg].trim();
        let text_blank_line = &text_header[copyright_id_end..license_id_beg];
        if text_blank_line.matches('\n').count() != 1
            || !text_blank_line.replace(leading_char, "").trim().is_empty()
        {
            messages.push(format!(
                "Expected blank line between \"{copyright_id}\" & \"{license_id}\": {filepath}"
            ));
        }

        let license_id_end = license_id_beg + license_id.len();
        let line_end = txt_next_eol(text, license_id_end, text.len(), false);
        let license_text = text[license_id_end..line_end].trim_end_matches(['*', '/']);
        for id in license_text.split_whitespace() {
            if id == "AND" || id == "OR" {
                continue;
            }
            if !self.acceptable.iter().any(|a| a == id) {
                messages.push(format!(
                    "Unexpected: {filepath}:{} contains license {license_text:?} not in {SPDX_IDENTIFIER_FILE_REL}",
                    text[..license_id_beg].matches('\n').count() + 1
                ));
            }
            *self.stats.entry(id.to_string()).or_insert(0) += 1;
        }

        if self.report_unique_header_mapping {
            match self.comment_block(filepath, text, license_id_beg, license_id_end) {
                Ok(block) => {
                    self.mapping
                        .entry(txt_anonymous_years(&block, self.year_max))
                        .or_default()
                        .push(filepath.to_string());
                }
                Err(msg) => messages.push(msg),
            }
        }
        messages
    }

    fn comment_block(
        &self,
        filepath: &str,
        text: &str,
        license_id_beg: usize,
        license_id_end: usize,
    ) -> Result<String, String> {
        if filename_is_c_compat(filepath) {
            let comment_beg = text[..license_id_beg]
                .rfind("/*")
                .ok_or_else(|| format!("Comment Block: {filepath} failed to find comment start"))?;
            let comment_end = text[license_id_end..]
                .find("*/")
                .map(|e| license_id_end + e)
                .ok_or_else(|| format!("Comment Block: {filepath} failed to find comment end"))?;
            let block = &text[comment_beg + 2..comment_end];
            Ok(block
                .split('\n')
                .map(|line| line.strip_prefix(" *").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n"))
        } else if filename_is_script_compat(filepath) || filename_is_cmake(filepath) {
            let mut comment_beg = txt_prev_bol(text, license_id_beg, 0);
            let mut comment_end = txt_next_eol(text, license_id_beg, text.len(), false);
            comment_beg = txt_next_line_while_fn(text, comment_beg, |line| {
                line.starts_with('#') && !line.starts_with("#!/")
            });
            comment_end = txt_next_line_while_fn(text, comment_end, |line| line.starts_with('#'));
            let block = text[comment_beg..comment_end].trim_end();
            Ok(block
                .split('\n')
                .map(|line| line.strip_prefix("# ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n"))
        } else {
            Err(format!("Unknown file type: {filepath}"))
        }
    }

    pub fn report_statistics(&self) -> String {
        let files_total: usize = self.stats.values().sum();
        let files_unknown = self.stats.get(SPDX_IDENTIFIER_UNKNOWN).copied().unwrap_or(0);
        let files_percent = if files_total == 0 {
            100.0
        } else {
            (1.0 - files_unknown as f64 / files_total as f64) * 100.0
        };
        let mut percent_str = format!("{files_percent:.2}");
        // Never show 100.00% if it's not complete.
        if percent_str == "100.00" && files_percent != 100.0 {
            percent_str = format!("{files_percent:.8}");
            while percent_str.ends_with('0') {
                percent_str.pop();
            }
        }
        let title = format!("License Statistics in {files_total} Files, {percent_str}% Complete");
        let mut out = format!("\n{}\n{title}\n{}\n\n", "#".repeat(title.len()), "#".repeat(title.len()));
        let max_length = self.stats.keys().map(|k| k.len()).max().unwrap_or(0);
        out.push_str(&format!("  License:{}Files:\n\n", " ".repeat(max_length.saturating_sub(7))));
        let items: Vec<(&String, String)> =
            self.stats.iter().map(|(k, v)| (k, v.to_string())).collect();
        let v_max = items.iter().map(|(_, v)| v.len()).max().unwrap_or(0);
        for (k, v) in items {
            if v == "0" {
                continue;
            }
            out.push_str(&format!(
                "- {k}{} {}{v}\n",
                " ".repeat(max_length - k.len()),
                " ".repeat(v_max - v.len())
            ));
        }
        out.push('\n');
        out
    }

    pub fn unique_header_listing(&self) -> String {
        let mut out = String::from("#####################\nUnique Header Listing\n#####################\n\n");
        for (header, files) in &self.mapping {
            let mut files = files.clone();
            files.sort();
            out.push_str(&format!("{}\n{header}\n{}\n", "=".repeat(79), "-".repeat(79)));
            for f in &files {
                out.push_str(&format!("- {f}\n"));
            }
            out.push('\n');
        }
        out
    }
}

// ---------------------------------------------------------------------
// Source listing & passes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    CCompat,
    Cmake,
    ScriptCompat,
}

impl FileKind {
    pub fn test(self, filename: &str) -> bool {
        match self {
            Self::CCompat => filename_is_c_compat(filename),
            Self::Cmake => filename_is_cmake(filename),
            Self::ScriptCompat => filename_is_script_compat(filename),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    pub kind: FileKind,
    pub include: &'static [&'static str],
    pub exclude: &'static [&'static str],
}

/// The three passes of `main`, with their exclusion tables.
pub const PASSES: &[Pass] = &[
    Pass {
        kind: FileKind::CCompat,
        include: &["."],
        exclude: &[
            "./extern",
            "./scripts/templates_osl",
            "./tools",
            "./lib",
            "./intern/itasc/kdl",
            "./intern/libmv",
            "./build_files/build_environment/patches/config_gmpxx.h",
            "./intern/opensubdiv/internal/evaluator/shaders/infos/osd_eval_infos.hh",
            "./intern/opensubdiv/internal/evaluator/shaders/osd_eval_patches_comp.glsl",
            "./intern/opensubdiv/internal/evaluator/shaders/osd_eval_stencils_comp.glsl",
        ],
    },
    Pass {
        kind: FileKind::Cmake,
        include: &["."],
        exclude: &["./extern/audaspace", "./extern/quadriflow/3rd/lemon-1.3.1", "./lib"],
    },
    Pass {
        kind: FileKind::ScriptCompat,
        include: &["."],
        exclude: &[
            "./extern",
            "./lib",
            "./doc/python_api/examples",
            "./scripts/presets",
            "./scripts/templates_py",
        ],
    },
];

/// Filter a walked file list for one pass: hidden entries pruned,
/// excluded dirs/files removed, kind test applied. Excluded paths that
/// never matched are reported (upstream raises).
pub fn source_files<'a>(
    walked: impl Iterator<Item = &'a str>,
    pass: &Pass,
    exclude_is_dir: impl Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    let dirs_exclude: Vec<&str> = pass.exclude.iter().copied().filter(|p| exclude_is_dir(p)).collect();
    let mut files_exclude: Vec<&str> =
        pass.exclude.iter().copied().filter(|p| !exclude_is_dir(p)).collect();
    let mut out = Vec::new();
    for filepath in walked {
        if filepath.split('/').any(|part| part.starts_with('.') && part.len() > 1) {
            continue;
        }
        if dirs_exclude.iter().any(|d| {
            let d = d.trim_end_matches('/');
            filepath == d || filepath.starts_with(&format!("{d}/"))
        }) {
            continue;
        }
        if let Some(pos) = files_exclude.iter().position(|f| *f == filepath) {
            files_exclude.remove(pos);
            continue;
        }
        let filename = filepath.rsplit('/').next().unwrap_or(filepath);
        if pass.kind.test(filename) {
            out.push(filepath.to_string());
        }
    }
    if !files_exclude.is_empty() {
        let mut missing: Vec<&str> = files_exclude.clone();
        missing.sort();
        return Err(format!("Excluded paths not found: {missing:?}"));
    }
    Ok(out)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub show_headers: bool,
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut it = argv.iter();
    while let Some(arg) = it.next() {
        if arg == "--show-headers" {
            // Upstream declares `type=bool`; accept an optional value.
            args.show_headers = true;
        } else if let Some(v) = arg.strip_prefix("--show-headers=") {
            args.show_headers = matches!(v, "True" | "true" | "1");
        } else {
            return Err(format!("unrecognized argument: {arg}"));
        }
    }
    let _ = it;
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn checker() -> Checker {
        Checker::new(vec!["GPL-2.0-or-later".into(), "MIT".into()], 2027)
    }
    #[test]
    fn good_and_bad_headers() {
        let mut c = checker();
        let good = "# SPDX-FileCopyrightText: 2023 Blender Authors\n#\n# SPDX-License-Identifier: GPL-2.0-or-later\n\nx = 1\n";
        assert!(c.check_contents("a.py", good).is_empty());
        assert_eq!(c.stats["GPL-2.0-or-later"], 1);
        let bad = "x = 1\n";
        assert_eq!(c.check_contents("b.py", bad).len(), 1);
        assert!(c.check_contents("empty.py", "").is_empty());
        let unknown = "# SPDX-FileCopyrightText: 2023 X\n#\n# SPDX-License-Identifier: Nope-1.0\n";
        assert!(c.check_contents("c.py", unknown)[0].contains("Unexpected"));
        assert!(c.report_statistics().contains("License Statistics"));
    }
    #[test]
    fn cursor_and_years() {
        assert_eq!(txt_anonymous_years("2020-2023 and 1999", 2027), "####-2023 and ####");
        let text = "# SPDX-FileCopyrightText: 2020 A\n#                         2021 B\n#\n";
        let (beg, end) = txt_find_next_indented_block(text, " SPDX-FileCopyrightText: ", 0, text.len());
        assert!(beg > 0 && end > beg);
        assert!(filename_is_c_compat("x.tables") && filename_is_cmake("CMakeLists.txt"));
    }
}

//! Spell-check comments (or strings) in C/C++/Python/CMake sources, plus duplicate-word detection, with an on-disk report cache.
//!
//! Converted from upstream Blender `tools/check_source/check_spelling.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_spelling.py";
pub const ORIGINAL_LINES: u32 = 944;
pub const STATUS: &str = "written-partial: enchant dictionary, pygments/tokenize lexing and pickle cache format are caller-supplied; extraction, word filtering, reporting and cache decisions are implemented";


use std::collections::{BTreeMap, BTreeSet};

/// `(word, line, column)` — line/column zero-based until reported.
pub type Report = (String, usize, usize);
/// Cache: filepath -> (length, hash, reports).
pub type CacheData = BTreeMap<String, (usize, Vec<u8>, Vec<Report>)>;
/// Lowercase word -> joined suggestions.
pub type SuggestMap = BTreeMap<String, String>;

pub const ONLY_ONCE: bool = true;
pub const USE_COLOR: bool = true;
/// Ignore `/*identifier*/` comments (unused-arg / struct-member markers).
pub const USE_SKIP_SINGLE_IDENTIFIER_COMMENTS: bool = true;
pub const VERBOSE_CACHE: bool = false;
pub const COLOR_WORD: &str = "\u{1b}[92m";
pub const COLOR_ENDC: &str = "\u{1b}[0m";

pub const SOURCE_EXT: &[&str] = &[
    "c", "cc", "inl", "cpp", "cxx", "hpp", "hxx", "h", "hh", "m", "mm", "metal", "msl",
    "glsl", "osl", "py", "txt", "cmake",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TokenType {
    Comment,
    /// Strings and docstrings share a value upstream.
    String,
    Docstring,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LangType {
    C,
    Cmake,
    Python,
}

pub fn lang_for_path(filepath: &str) -> LangType {
    if filepath.ends_with(".py") {
        LangType::Python
    } else if filepath.ends_with(".cmake") || filepath.ends_with(".txt") {
        LangType::Cmake
    } else {
        LangType::C
    }
}

// ---------------------------------------------------------------------
// Dictionary (enchant supplied by the caller).

/// Ignore tables from the config module, passed in by the caller.
#[derive(Debug, Default, Clone)]
pub struct DictionaryConfig {
    pub custom: BTreeSet<String>,
    pub ignore: BTreeSet<String>,
    pub ignore_hyphenated_prefix: BTreeSet<String>,
    pub ignore_hyphenated_suffix: BTreeSet<String>,
}

/// Check one word. `dict_check` is the caller's en_US dictionary
/// (with custom words added to its session); hyphenated words pass
/// when every part passes, after dropping allowed prefix/suffix parts
/// and parts that are code words or ignored.
pub fn dictionary_check(
    word: &str,
    code_words: &BTreeSet<String>,
    config: &DictionaryConfig,
    dict_check: impl Fn(&str) -> bool,
) -> bool {
    if config.ignore.contains(&word.to_lowercase()) {
        return true;
    }
    if dict_check(word) {
        return true;
    }
    if !word.contains('-') {
        return false;
    }
    let mut parts: Vec<&str> = word.trim_matches('-').split('-').collect();
    if parts.len() > 1 && config.ignore_hyphenated_prefix.contains(&parts[0].to_lowercase()) {
        parts.remove(0);
    }
    if parts.len() > 1
        && config.ignore_hyphenated_suffix.contains(&parts[parts.len() - 1].to_lowercase())
    {
        parts.pop();
    }
    parts.iter().all(|part| {
        part.is_empty()
            || code_words.contains(*part)
            || config.ignore.contains(&part.to_lowercase())
            || dict_check(part)
    })
}

// ---------------------------------------------------------------------
// Ignore-pattern stripping. Upstream compiles regexes per
// (language, token type); here the patterns are data and the common
// shapes are blanked by hand, preserving offsets/newlines.

pub const IGNORE_URL_EMAIL_TAGS: &[&str] = &[
    r"\b(https?|ftp)://\S+",
    r"<\w+@[\w\.\-]+>",
    r"\b(TODO|FIXME|XXX|NOTE|WARNING|WORKAROUND)\(@?[\w\s\+\-/]+\)",
];
pub const IGNORE_EXPRESSIONS: &[&str] = &[
    r"\S*\w+_\S+",
    r"\S*\w+\->\S+",
    r"\w+\.\w+\S*",
];
pub const IGNORE_SINGLE_BACKTICK: &[&str] = &[r"[\s\(\[\{]`[^\n`]+`"];
pub const IGNORE_DOUBLE_BACKTICK: &[&str] = &[r"[\s\(\[\{]``[^\n`]+``"];
pub const IGNORE_C_DOXYGEN: &[&str] = &[
    r"<pre>.+</pre>",
    r"\s+\\code\b.+\s\\endcode\b",
    r"#\S+",
    r"\\(section|subsection|subsubsection|defgroup|ingroup|addtogroup|param|tparam|page|a|see)\s+\S+",
    r"\\(retval|todo|name)\b",
    r"\\param\[[a-z,]+\]\S*",
];

/// Which ignore groups apply for a (language, token type) pair.
pub fn ignore_groups(lang: LangType, token: TokenType) -> Vec<&'static [&'static str]> {
    let mut groups = vec![IGNORE_URL_EMAIL_TAGS];
    if lang == LangType::C && token == TokenType::Comment {
        groups.push(IGNORE_C_DOXYGEN);
    }
    groups.push(IGNORE_EXPRESSIONS);
    if lang == LangType::Python && token == TokenType::Docstring {
        groups.push(IGNORE_DOUBLE_BACKTICK);
    } else {
        groups.push(IGNORE_SINGLE_BACKTICK);
    }
    groups
}

fn blank_range(chars: &mut [char], start: usize, end: usize) {
    for c in &mut chars[start..end] {
        if *c != '\n' {
            *c = ' ';
        }
    }
}

/// Blank URLs, emails, backtick-quoted code, underscore/arrow/dot
/// expressions and TODO(name) tags, keeping every offset stable so
/// line/column reporting stays exact.
pub fn blank_ignored(text: &str, lang: LangType, token: TokenType) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    let s: String = chars.iter().collect();
    // URLs.
    for scheme in ["http://", "https://", "ftp://"] {
        let mut from = 0;
        while let Some(rel) = s[from..].find(scheme) {
            let start = s[..from + rel].chars().count();
            let mut end = start;
            while end < chars.len() && !chars[end].is_whitespace() {
                end += 1;
            }
            blank_range(&mut chars, start, end);
            from = from + rel + scheme.len();
        }
    }
    // Backtick spans (double for docstrings).
    let tick = if lang == LangType::Python && token == TokenType::Docstring { "``" } else { "`" };
    let tick_len = tick.len();
    let mut i = 0;
    while i + tick_len < chars.len() {
        let here: String = chars[i..i + tick_len].iter().collect();
        if here == tick && i > 0 && (chars[i - 1].is_whitespace() || "([{".contains(chars[i - 1])) {
            let mut j = i + tick_len;
            while j + tick_len <= chars.len() {
                let there: String = chars[j..j + tick_len].iter().collect();
                if there == tick || chars[j] == '\n' {
                    break;
                }
                j += 1;
            }
            if j + tick_len <= chars.len() && chars[j..j + tick_len].iter().collect::<String>() == tick {
                blank_range(&mut chars, i, j + tick_len);
                i = j + tick_len;
                continue;
            }
        }
        i += 1;
    }
    // Whitespace-delimited expressions containing `_`, `->` or `a.b`,
    // plus TODO(name)-style tags and <email> spans.
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        let is_tag = ["TODO(", "FIXME(", "XXX(", "NOTE(", "WARNING(", "WORKAROUND("]
            .iter()
            .any(|t| word.contains(t));
        let is_email = word.starts_with('<') && word.contains('@') && word.contains('>');
        let has_underscore_expr = word.contains('_')
            && word.chars().any(|c| c.is_alphanumeric());
        let has_arrow = word.contains("->");
        let has_dot_expr = {
            let parts: Vec<&str> = word.split('.').collect();
            parts.len() > 1
                && parts.iter().take(2).all(|p| {
                    p.chars().any(|c| c.is_alphabetic())
                        && p.chars().all(|c| c.is_alphanumeric() || c == '_')
                })
        };
        if is_tag || is_email || has_underscore_expr || has_arrow || has_dot_expr {
            blank_range(&mut chars, start, i);
        }
    }
    chars.into_iter().collect()
}

/// Words to spell-check: capital or lowercase words allowing internal
/// `-`/`'`, all-uppercase words dropped. Returns `(word, byte offset)`.
pub fn words_from_text(
    text: &str,
    lang: LangType,
    token: TokenType,
    check_type: CheckType,
) -> Vec<(String, usize)> {
    let blanked = blank_ignored(text, lang, token);
    let bytes = blanked.as_bytes();
    let mut raw: Vec<(String, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphabetic() || bytes[i] == b'-' || bytes[i] == b'\'')
            {
                i += 1;
            }
            // Trim trailing -/' so the word ends in a letter.
            let mut end = i;
            while end > start && !bytes[end - 1].is_ascii_alphabetic() {
                end -= 1;
            }
            let word = &blanked[start..end];
            // Upstream regex requires at least two letters for the
            // lowercase form, or an all-caps run.
            let letters = word.chars().filter(|c| c.is_ascii_alphabetic()).count();
            if letters >= 2 {
                raw.push((word.to_string(), start));
            }
        } else {
            i += 1;
        }
    }
    match check_type {
        CheckType::Spelling => raw
            .into_iter()
            .filter(|(w, _)| !w.chars().any(|c| c.is_ascii_lowercase()) == false || w != &w.to_uppercase())
            .filter(|(w, _)| !(w.chars().all(|c| !c.is_ascii_lowercase()) && w.chars().any(|c| c.is_ascii_uppercase())))
            .collect(),
        CheckType::Duplicates => {
            let mut out = Vec::new();
            let mut prev = String::new();
            let mut prev_start = 0usize;
            for (word, start) in raw {
                let lower = word.to_lowercase();
                if lower == prev {
                    let between = &blanked[prev_start + prev.len()..start];
                    if between == " " {
                        out.push((lower.clone(), start));
                    }
                }
                prev = lower;
                prev_start = start;
            }
            out
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckType {
    Spelling,
    Duplicates,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractType {
    Comments,
    Strings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub file: String,
    pub text: String,
    pub line: usize,
    pub lang: LangType,
    pub token: TokenType,
}

impl Comment {
    pub fn parse(&self, check_type: CheckType) -> Vec<(String, usize)> {
        words_from_text(&self.text, self.lang, self.token, check_type)
    }
    pub fn line_and_column_from_offset(&self, pos: usize) -> (usize, usize) {
        let line = self.line + self.text[..pos].matches('\n').count();
        let col = match self.text[..pos].rfind('\n') {
            None => pos,
            Some(nl) => pos - (nl + 1),
        };
        (line, col)
    }
}

/// Identifier-ish words in code text (upstream `re_vars`).
pub fn code_words_from(text: &str) -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    let mut current = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            current.push(c);
        } else if !current.is_empty() {
            words.insert(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.insert(current);
    }
    words
}

/// Extract C block comments from source text, plus code words from the
/// non-comment ranges (with `'s`/`'th` variants). Single-identifier
/// comments are skipped when configured.
pub fn extract_c_comments(filepath: &str, text: &str) -> (Vec<Comment>, BTreeSet<String>) {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while let Some(rel) = text[i..].find("/*") {
        let mut start = i + rel;
        let Some(end_rel) = text[start..].find("*/") else { break };
        let end = start + end_rel + 2;
        let inner = text[start + 2..end - 2].trim();
        let single_identifier = USE_SKIP_SINGLE_IDENTIFIER_COMMENTS
            && !inner.is_empty()
            && inner.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
            && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        // Seek back over indentation for alignment.
        while start > 0 && matches!(text.as_bytes()[start - 1], b'\t' | b' ') {
            start -= 1;
        }
        if !single_identifier {
            ranges.push((start, end));
        }
        i = end;
    }

    let mut code_words = BTreeSet::new();
    let mut prev_end = 0;
    for (start, end) in ranges.iter().chain(std::iter::once(&(text.len(), text.len()))) {
        for w in code_words_from(&text[prev_end..*start]) {
            code_words.insert(format!("{w}'s"));
            code_words.insert(format!("{w}'th"));
            code_words.insert(w);
        }
        prev_end = *end;
    }

    let mut comments = Vec::new();
    let mut slineno = 0usize;
    let mut i_prev = 0usize;
    for (start, end) in &ranges {
        let line_start = text[..*start].rfind('\n').map(|n| n + 1).unwrap_or(0);
        let block = format!("{}{}", " ".repeat(start - line_start), &text[*start..*end]);
        slineno += text[i_prev..*start].matches('\n').count();
        comments.push(Comment {
            file: filepath.to_string(),
            text: block,
            line: slineno,
            lang: LangType::C,
            token: TokenType::Comment,
        });
        i_prev = *start;
    }
    (comments, code_words)
}

/// Extract Python comments/docstrings from a token stream supplied by
/// the caller: `(kind, text, line)` where kind is "STRING", "COMMENT"
/// or other; a string at indent position is a docstring, `#~` comments
/// are ignored.
pub fn extract_py_comments(
    filepath: &str,
    tokens: &[(String, String, usize)],
) -> (Vec<Comment>, BTreeSet<String>) {
    let mut comments = Vec::new();
    let mut code_words = BTreeSet::new();
    let mut prev_kind = "INDENT";
    for (kind, text, line) in tokens {
        match kind.as_str() {
            "STRING" => {
                if prev_kind == "INDENT" {
                    comments.push(Comment {
                        file: filepath.to_string(),
                        text: text.clone(),
                        line: line.saturating_sub(1),
                        lang: LangType::Python,
                        token: TokenType::Docstring,
                    });
                }
            }
            "COMMENT" => {
                if !text.starts_with("#~") {
                    comments.push(Comment {
                        file: filepath.to_string(),
                        text: text.clone(),
                        line: line.saturating_sub(1),
                        lang: LangType::Python,
                        token: TokenType::Comment,
                    });
                }
            }
            _ => code_words.extend(code_words_from(text)),
        }
        prev_kind = kind;
    }
    (comments, code_words)
}

/// Extract strings (or CMake comments) from a lexer token stream:
/// `(is_string, is_comment, text)` in order.
pub fn extract_lexed(
    filepath: &str,
    tokens: &[(bool, bool, String)],
    extract: ExtractType,
) -> (Vec<Comment>, BTreeSet<String>) {
    let lang = lang_for_path(filepath);
    let mut comments = Vec::new();
    let mut code_words = BTreeSet::new();
    let mut slineno = 0usize;
    for (is_string, is_comment, text) in tokens {
        let take = match extract {
            ExtractType::Strings => *is_string,
            // CMake strings are mostly paths/code: comments only.
            ExtractType::Comments => *is_comment && lang == LangType::Cmake,
        };
        if take {
            comments.push(Comment {
                file: filepath.to_string(),
                text: text.clone(),
                line: slineno,
                lang,
                token: if *is_string { TokenType::String } else { TokenType::Comment },
            });
        } else {
            code_words.extend(code_words_from(text));
        }
        slineno += text.matches('\n').count();
    }
    (comments, code_words)
}

// ---------------------------------------------------------------------
// Checking & reporting.

#[derive(Debug, Default)]
pub struct Reporter {
    pub words_visited: BTreeSet<String>,
    pub files_visited: BTreeSet<String>,
    pub suggest_map: SuggestMap,
}

impl Reporter {
    /// Format one report; `None` when ONLY_ONCE suppresses a repeat.
    /// `suggest` is the caller's dictionary suggestion lookup.
    pub fn format_report(
        &mut self,
        filepath: &str,
        check_type: CheckType,
        report: &Report,
        suggest: impl Fn(&str) -> Vec<String>,
    ) -> Option<String> {
        let (word, line, col) = report;
        match check_type {
            CheckType::Spelling => {
                let lower = word.to_lowercase();
                if ONLY_ONCE && !self.words_visited.insert(lower.clone()) {
                    return None;
                }
                let suggestions = self
                    .suggest_map
                    .entry(lower)
                    .or_insert_with(|| suggest(word).join(" "))
                    .clone();
                Some(format!(
                    "{filepath}:{}:{}: {COLOR_WORD}{word}{COLOR_ENDC}, suggest ({suggestions})",
                    line + 1,
                    col + 1
                ))
            }
            CheckType::Duplicates => Some(format!(
                "{filepath}:{}:{}: {COLOR_WORD}{word}{COLOR_ENDC}, duplicate",
                line + 1,
                col + 1
            )),
        }
    }
}

/// Check extracted comments; yields reports in order.
pub fn spell_check_comments(
    comments: &[Comment],
    code_words: &BTreeSet<String>,
    check_type: CheckType,
    config: &DictionaryConfig,
    dict_check: impl Fn(&str) -> bool,
) -> Vec<Report> {
    let mut reports = Vec::new();
    for comment in comments {
        for (word, pos) in comment.parse(check_type) {
            match check_type {
                CheckType::Spelling => {
                    if config.ignore.contains(&word.to_lowercase()) {
                        continue;
                    }
                    if !dictionary_check(&word, code_words, config, &dict_check)
                        && !code_words.contains(&word)
                    {
                        let (line, col) = comment.line_and_column_from_offset(pos);
                        reports.push((word, line, col));
                    }
                }
                CheckType::Duplicates => {
                    let (line, col) = comment.line_and_column_from_offset(pos);
                    reports.push((word, line, col));
                }
            }
        }
    }
    reports
}

/// Recursive-walk decision for one path: ignored dirs pruned, hidden
/// entries skipped, extension must be known when the match regex hits.
/// `matches` is the caller's compiled `--match` test on the
/// root-relative path.
pub fn source_decision(
    rel_path: &str,
    is_dir: bool,
    files_ignore: &BTreeSet<String>,
    directories_ignore: &BTreeSet<String>,
    matches: impl Fn(&str) -> bool,
) -> Result<bool, String> {
    let name = rel_path.rsplit('/').next().unwrap_or(rel_path);
    if name.starts_with('.') {
        return Ok(false);
    }
    if is_dir {
        return Ok(!directories_ignore.contains(rel_path));
    }
    if files_ignore.contains(rel_path) {
        return Ok(false);
    }
    if matches(rel_path) {
        let ext = rel_path.rsplit('.').next().unwrap_or("");
        if !SOURCE_EXT.contains(&ext) {
            return Err(format!("Unknown extension \".{ext}\" aborting!"));
        }
        return Ok(true);
    }
    Ok(false)
}

// ---------------------------------------------------------------------
// Cache decisions (serialisation is the caller's).

/// Whether cached reports may be reused for a file.
pub fn cache_hit(cached: Option<&(usize, Vec<u8>, Vec<Report>)>, len: usize, hash: &[u8]) -> bool {
    match cached {
        Some((cached_len, cached_hash, _)) => *cached_len == len && cached_hash == hash,
        None => false,
    }
}

/// Prune stale cache entries and suggestions after a full run.
pub fn prune_cache(cache: &mut CacheData, suggest: &mut SuggestMap, reporter: &Reporter) {
    cache.retain(|filepath, _| reporter.files_visited.contains(filepath));
    suggest.retain(|word, _| reporter.words_visited.contains(word));
}

// ---------------------------------------------------------------------
// Arguments.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub match_patterns: Vec<String>,
    pub extract: ExtractType,
    pub check_type: CheckType,
    pub cache_file: Option<String>,
    pub paths: Vec<String>,
}

pub fn default_match_pattern() -> String {
    format!(r".*\.({})$", SOURCE_EXT.join("|"))
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args {
        match_patterns: vec![default_match_pattern()],
        extract: ExtractType::Comments,
        check_type: CheckType::Spelling,
        cache_file: None,
        paths: Vec::new(),
    };
    let mut i = 0;
    while i < argv.len() {
        let arg = &argv[i];
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("argument {flag}: expected one argument"))
        };
        match flag.as_str() {
            "--match" => {
                let mut patterns = vec![value(&mut i)?];
                while i + 1 < argv.len() && !argv[i + 1].starts_with("--") && args.paths.is_empty() {
                    // nargs='+' is greedy upstream; extra patterns only
                    // when they cannot be paths is unknowable here, so
                    // take exactly the values before the next flag and
                    // let the caller validate existence.
                    i += 1;
                    patterns.push(argv[i].clone());
                    break;
                }
                args.match_patterns = patterns;
            }
            "--extract" => {
                args.extract = match value(&mut i)?.as_str() {
                    "COMMENTS" => ExtractType::Comments,
                    "STRINGS" => ExtractType::Strings,
                    other => return Err(format!("invalid choice: {other:?}")),
                };
            }
            "--check" => {
                args.check_type = match value(&mut i)?.as_str() {
                    "SPELLING" => CheckType::Spelling,
                    "DUPLICATES" => CheckType::Duplicates,
                    other => return Err(format!("invalid choice: {other:?}")),
                };
            }
            "--cache-file" => args.cache_file = Some(value(&mut i)?),
            _ if flag.starts_with("--") => return Err(format!("unrecognized argument: {flag}")),
            _ => args.paths.push(arg.clone()),
        }
        i += 1;
    }
    if args.paths.is_empty() {
        return Err("the following arguments are required: paths".into());
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> DictionaryConfig {
        DictionaryConfig {
            ignore: ["utils".to_string()].into_iter().collect(),
            ignore_hyphenated_prefix: ["un".to_string()].into_iter().collect(),
            ..Default::default()
        }
    }
    #[test]
    fn dictionary_and_words() {
        let dict = |w: &str| matches!(w.to_lowercase().as_str(), "hello" | "world" | "known");
        assert!(dictionary_check("utils", &BTreeSet::new(), &config(), dict));
        assert!(dictionary_check("un-known", &BTreeSet::new(), &config(), dict));
        assert!(!dictionary_check("zzqx", &BTreeSet::new(), &config(), dict));
        let words = words_from_text(
            "Hello `code_word` world https://example.com/x HELLO",
            LangType::C, TokenType::Comment, CheckType::Spelling,
        );
        let texts: Vec<&str> = words.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(texts, vec!["Hello", "world"]);
        let dup = words_from_text("the the end", LangType::Python, TokenType::Comment, CheckType::Duplicates);
        assert_eq!(dup.len(), 1);
    }
    #[test]
    fn extraction_and_reports() {
        let src = "int value; /* teh comment */\n/*identifier*/\n";
        let (comments, code_words) = extract_c_comments("a.c", src);
        assert_eq!(comments.len(), 1);
        assert!(code_words.contains("value"));
        let dict = |w: &str| w == "comment";
        let reports = spell_check_comments(&comments, &code_words, CheckType::Spelling, &config(), dict);
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].0, "teh");
        let mut reporter = Reporter::default();
        let line = reporter.format_report("a.c", CheckType::Spelling, &reports[0], |_| vec!["the".into()]);
        assert!(line.unwrap().contains("suggest (the)"));
        assert!(reporter.format_report("a.c", CheckType::Spelling, &reports[0], |_| vec![]).is_none());
    }
    #[test]
    fn args_and_cache() {
        let args = parse_args(&["--extract=STRINGS".into(), "--check".into(), "DUPLICATES".into(), "src".into()]).unwrap();
        assert_eq!(args.extract, ExtractType::Strings);
        assert_eq!(args.check_type, CheckType::Duplicates);
        assert!(cache_hit(Some(&(3, vec![1, 2], vec![])), 3, &[1, 2]));
        assert!(!cache_hit(None, 3, &[1, 2]));
    }
}

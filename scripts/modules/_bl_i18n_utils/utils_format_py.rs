//! Parse 'printf' and 'format' formatting tokens in a string. Used by
//! translation sanity checks and RTL pre-processing. Faithful port of
//! FormatToken; indices are char (code point) indices as in Python.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/utils_format.py";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written";
pub const PRINTF_FORMAT_FLAGS: &str = "-+#0";
pub const PRINTF_FORMAT_WIDTHPREC: &str = ".0123456789";
pub const PRINTF_FORMAT_DATASIZE: &str = "hljztL";
pub const PRINTF_FORMAT_CODES: &str = "diuoxXfFeEgGaAcsp";
pub const FMT_FORMAT_WIDTHPREC: &str = ".0123456789";
pub const FMT_FORMAT_CODES: &str = "aAbBcdeEfFgGnopsxX?%";
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatKey { Ellipsis, Index(i64), Name(String) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatToken {
    pub token: String,
    pub key: FormatKey,
    pub start_index: i64,
}
impl Default for FormatToken {
    fn default() -> Self { Self { token: String::new(), key: FormatKey::Ellipsis, start_index: -1 } }
}
impl std::fmt::Display for FormatToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let key = match &self.key {
            FormatKey::Ellipsis => "...".to_string(),
            FormatKey::Index(i) => i.to_string(),
            FormatKey::Name(n) => n.clone(),
        };
        write!(f, "FormatToken(token={}, key={}, start_index={})", self.token, key, self.start_index)
    }
}
fn chars_of(s: &str) -> Vec<char> { s.chars().collect() }
impl FormatToken {
    pub fn has_potential_formatting(string: &str, start: usize) -> bool {
        Self::next_potential_formatting_index(string, start) != -1
    }
    pub fn next_potential_formatting_index(string: &str, start: usize) -> i64 {
        for (i, c) in string.chars().enumerate().skip(start) {
            if c == '%' || c == '{' || c == '}' { return i as i64; }
        }
        -1
    }
    pub fn parse_string_lookup_first_token(
        string: &str, start_idx: usize, token_idx: i64, only_at_start_idx: bool,
    ) -> Option<FormatToken> {
        let s = chars_of(string);
        let ln = s.len();
        let mut idx = start_idx;
        while idx < ln {
            let next_format_candidate =
                Self::next_potential_formatting_index(string, idx);
            if next_format_candidate == -1 { return None; }
            if only_at_start_idx && next_format_candidate != start_idx as i64 { return None; }
            let idx_fmt = next_format_candidate as usize;
            let mut stride = 0usize;
            let mut tk_len = 0usize;
            let mut is_valid_format = false;
            let mut key = FormatKey::Ellipsis;
            if idx_fmt < ln.saturating_sub(1)
                && (s[idx_fmt] == '{' || s[idx_fmt] == '}')
                && s[idx_fmt + 1] == s[idx_fmt] {
                // `{{`/`}}` escaping.
                stride = idx_fmt - idx + 2;
            } else if idx_fmt < ln.saturating_sub(1) && s[idx_fmt] == '{' {
                tk_len = 1;
                let mut has_explicit_key = false;
                while idx_fmt + tk_len < ln
                    && s[idx_fmt + tk_len].is_ascii()
                    && (s[idx_fmt + tk_len].is_alphanumeric() || s[idx_fmt + tk_len] == '_') {
                    has_explicit_key = true;
                    tk_len += 1;
                }
                if idx_fmt + tk_len < ln && s[idx_fmt + tk_len] == ':' {
                    if has_explicit_key {
                        let k: String = s[idx_fmt + 1..idx_fmt + tk_len].iter().collect();
                        key = if !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()) {
                            FormatKey::Index(k.parse().unwrap_or(0))
                        } else { FormatKey::Name(k) };
                    }
                    tk_len += 1;
                }
                while idx_fmt + tk_len < ln
                    && FMT_FORMAT_WIDTHPREC.contains(s[idx_fmt + tk_len]) {
                    tk_len += 1;
                }
                while idx_fmt + tk_len < ln
                    && FMT_FORMAT_CODES.contains(s[idx_fmt + tk_len]) {
                    tk_len += 1;
                }
                if idx_fmt + tk_len < ln && s[idx_fmt + tk_len] == '}' {
                    if key == FormatKey::Ellipsis {
                        if has_explicit_key {
                            let k: String = s[idx_fmt + 1..idx_fmt + tk_len].iter().collect();
                            key = if !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()) {
                                FormatKey::Index(k.parse().unwrap_or(0))
                            } else { FormatKey::Name(k) };
                        } else {
                            key = FormatKey::Index(token_idx);
                        }
                    }
                    tk_len += 1;
                    is_valid_format = true;
                    stride = idx_fmt - idx;
                }
                if !is_valid_format {
                    key = FormatKey::Ellipsis;
                    tk_len = 0;
                    stride = idx_fmt - idx + 1;
                }
            } else if idx_fmt < ln.saturating_sub(1)
                && s[idx_fmt] == '%' && s[idx_fmt + 1] == '%' {
                stride = idx_fmt - idx + 2;
            } else if idx_fmt < ln.saturating_sub(1) && s[idx_fmt] == '%' {
                tk_len = 1;
                if idx_fmt < ln.saturating_sub(2)
                    && s[idx_fmt + 1] == 'x'
                    && PRINTF_FORMAT_WIDTHPREC.contains(s[idx_fmt + 2]) {
                    // `%x12|` menu-style token.
                    tk_len = 2;
                    while idx_fmt + tk_len < ln
                        && PRINTF_FORMAT_WIDTHPREC.contains(s[idx_fmt + tk_len]) {
                        tk_len += 1;
                    }
                    if idx_fmt + tk_len < ln && s[idx_fmt + tk_len] == '|' {
                        tk_len += 1;
                        key = FormatKey::Index(token_idx);
                        is_valid_format = true;
                        stride = idx_fmt - idx;
                    }
                } else {
                    while idx_fmt + tk_len < ln
                        && PRINTF_FORMAT_FLAGS.contains(s[idx_fmt + tk_len]) {
                        tk_len += 1;
                    }
                    while idx_fmt + tk_len < ln
                        && PRINTF_FORMAT_WIDTHPREC.contains(s[idx_fmt + tk_len]) {
                        tk_len += 1;
                    }
                    while idx_fmt + tk_len < ln
                        && PRINTF_FORMAT_DATASIZE.contains(s[idx_fmt + tk_len]) {
                        tk_len += 1;
                    }
                    if idx_fmt + tk_len < ln
                        && PRINTF_FORMAT_CODES.contains(s[idx_fmt + tk_len]) {
                        tk_len += 1;
                        key = FormatKey::Index(token_idx);
                        is_valid_format = true;
                        stride = idx_fmt - idx;
                    }
                }
                if !is_valid_format {
                    key = FormatKey::Ellipsis;
                    tk_len = 0;
                    stride = idx_fmt - idx + 1;
                }
            } else {
                stride = idx_fmt - idx + 1;
            }
            if only_at_start_idx && !(is_valid_format && stride == 0) {
                return None;
            }
            debug_assert!(is_valid_format || tk_len == 0);
            if stride > 0 { idx += stride; }
            if is_valid_format {
                let token: String = s[idx..idx + tk_len].iter().collect();
                return Some(FormatToken { token, key, start_index: idx as i64 });
            }
        }
        None
    }
    pub fn parse_string(string: &str) -> Vec<FormatToken> {
        let mut out = Vec::new();
        if !Self::has_potential_formatting(string, 0) { return out; }
        let ln = string.chars().count();
        let mut idx = 0usize;
        let mut token_idx: i64 = 0;
        while idx < ln {
            let Some(token) = Self::parse_string_lookup_first_token(string, idx, token_idx, false)
            else { return out };
            idx = token.start_index as usize + token.token.chars().count();
            token_idx += 1;
            out.push(token);
            if !Self::has_potential_formatting(string, idx) { return out; }
        }
        out
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn tokens() {
        let toks = FormatToken::parse_string("Hi %s, {name} {:.4f} %% {{x}} %-40s %x12|");
        let texts: Vec<&str> = toks.iter().map(|t| t.token.as_str()).collect();
        assert_eq!(texts, vec!["%s", "{name}", "{:.4f}", "%-40s", "%x12|"]);
        assert_eq!(toks[1].key, FormatKey::Name("name".into()));
        assert!(FormatToken::parse_string("75% of").is_empty());
        assert_eq!(FormatToken::parse_string("{2}")[0].key, FormatKey::Index(2));
    } }

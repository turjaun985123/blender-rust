//! Rust port of upstream Blender file `source/blender/blenlib/intern/fnmatch.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/fnmatch.cc";
pub const ORIGINAL_LINES: u32 = 237;
pub const STATUS: &str = "written";

//! glibc `fnmatch` (compiled only on Windows upstream; empty on
//! POSIX). Pattern matching with `?`, `*`, `[...]` classes/ranges,
//! backslash quoting and the `FNM_*` flags. Byte-oriented like the
//! original (ASCII case folding).

pub const FNM_PATHNAME: i32 = 1 << 0;
pub const FNM_NOESCAPE: i32 = 1 << 1;
pub const FNM_PERIOD: i32 = 1 << 2;
pub const FNM_FILE_NAME: i32 = FNM_PATHNAME;
pub const FNM_LEADING_DIR: i32 = 1 << 3;
pub const FNM_CASEFOLD: i32 = 1 << 4;
pub const FNM_NOMATCH: i32 = 1;

fn fold(c: u8, flags: i32) -> u8 {
    if flags & FNM_CASEFOLD != 0 && c.is_ascii_uppercase() {
        c.to_ascii_lowercase()
    } else {
        c
    }
}

/// `fnmatch(pattern, string, flags)`: 0 on match, `FNM_NOMATCH` else.
pub fn fnmatch(pattern: &str, string: &str, flags: i32) -> i32 {
    if matches(pattern.as_bytes(), string.as_bytes(), flags, string.as_bytes()) {
        0
    } else {
        FNM_NOMATCH
    }
}

fn period_blocked(n: &[u8], whole: &[u8], flags: i32) -> bool {
    // Leading '.' matched only explicitly.
    if flags & FNM_PERIOD == 0 || n.first() != Some(&b'.') {
        return false;
    }
    let offset = whole.len() - n.len();
    offset == 0 || (flags & FNM_FILE_NAME != 0 && whole[offset - 1] == b'/')
}

fn matches(p: &[u8], n: &[u8], flags: i32, whole: &[u8]) -> bool {
    let mut p = p;
    let mut n = n;
    while let Some(&c_raw) = p.first() {
        p = &p[1..];
        let c = fold(c_raw, flags);
        match c {
            b'?' => {
                if n.is_empty() {
                    return false;
                }
                if flags & FNM_FILE_NAME != 0 && n[0] == b'/' {
                    return false;
                }
                if period_blocked(n, whole, flags) {
                    return false;
                }
            }
            b'\\' => {
                let mut c = c;
                if flags & FNM_NOESCAPE == 0 {
                    match p.first() {
                        None => return false, // trailing backslash loses
                        Some(&next) => {
                            p = &p[1..];
                            c = fold(next, flags);
                        }
                    }
                }
                if n.first().map(|&b| fold(b, flags)) != Some(c) {
                    return false;
                }
            }
            b'*' => {
                if period_blocked(n, whole, flags) {
                    return false;
                }
                // Collapse runs of '*'/'?'; each '?' consumes one char.
                let mut rest = p;
                loop {
                    match rest.first() {
                        Some(b'?') | Some(b'*') => {
                            if flags & FNM_FILE_NAME != 0 && n.first() == Some(&b'/') {
                                return false;
                            }
                            if rest[0] == b'?' {
                                if n.is_empty() {
                                    return false;
                                }
                                n = &n[1..];
                            }
                            rest = &rest[1..];
                        }
                        _ => break,
                    }
                }
                if rest.is_empty() {
                    return true;
                }
                // Try every split point; '*' may not cross '/' under
                // FNM_FILE_NAME (enforced by the recursive attempts
                // failing on the literal, plus stopping at '/').
                let mut trial = n;
                loop {
                    if matches(rest, trial, flags & !FNM_PERIOD, whole) {
                        return true;
                    }
                    if trial.is_empty() {
                        return false;
                    }
                    if flags & FNM_FILE_NAME != 0 && trial[0] == b'/' {
                        return false;
                    }
                    trial = &trial[1..];
                }
            }
            b'[' => {
                if n.is_empty() || period_blocked(n, whole, flags) {
                    return false;
                }
                let (matched, consumed) = match_class(p, n[0], flags);
                match consumed {
                    None => return false,
                    Some(len) => {
                        if !matched {
                            return false;
                        }
                        p = &p[len..];
                    }
                }
            }
            _ => {
                if n.first().map(|&b| fold(b, flags)) != Some(c) {
                    return false;
                }
            }
        }
        if !n.is_empty() {
            n = &n[1..];
        }
    }
    if n.is_empty() {
        return true;
    }
    // FNM_LEADING_DIR: "foo*" matches "foobar/frobozz".
    flags & FNM_LEADING_DIR != 0 && n[0] == b'/'
}

/// Match `[...]` body starting after `[`; returns (matched, bytes
/// consumed including the closing `]`), `None` for a bad pattern.
fn match_class(p: &[u8], ch: u8, flags: i32) -> (bool, Option<usize>) {
    let mut i = 0usize;
    let is_not = matches!(p.first(), Some(b'!') | Some(b'^'));
    if is_not {
        i += 1;
    }
    let mut matched = false;
    let mut first = true;
    loop {
        // One class element (possibly a range).
        if i >= p.len() {
            return (false, None); // unterminated '[' loses
        }
        let mut cstart = p[i];
        i += 1;
        if flags & FNM_NOESCAPE == 0 && cstart == b'\\' {
            if i >= p.len() {
                return (false, None);
            }
            cstart = p[i];
            i += 1;
        }
        if cstart == 0 {
            return (false, None);
        }
        // `]` as first element is a literal.
        if cstart == b']' && !first {
            break;
        }
        first = false;
        let mut cend = fold(cstart, flags);
        cstart = cend;
        if i < p.len() && p[i] == b'-' && p.get(i + 1).is_some_and(|&b| b != b']') {
            i += 1; // '-'
            cend = p[i];
            i += 1;
            if flags & FNM_NOESCAPE == 0 && cend == b'\\' {
                if i >= p.len() {
                    return (false, None);
                }
                cend = p[i];
                i += 1;
            }
            if cend == 0 {
                return (false, None);
            }
            cend = fold(cend, flags);
        }
        if flags & FNM_FILE_NAME != 0 && cstart == b'/' {
            return (false, None); // [/] can never match
        }
        let fc = fold(ch, flags);
        if fc >= cstart && fc <= cend {
            matched = true;
        }
        if i < p.len() && p[i] == b']' {
            i += 1;
            return (matched != is_not, Some(i));
        }
    }
    (matched != is_not, Some(i))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patterns() {
        assert_eq!(fnmatch("*.blend", "scene.blend", 0), 0);
        assert_eq!(fnmatch("*.blend", "scene.txt", 0), FNM_NOMATCH);
        assert_eq!(fnmatch("a?c", "abc", 0), 0);
        assert_eq!(fnmatch("[a-c]x", "bx", 0), 0);
        assert_eq!(fnmatch("[!a-c]x", "bx", 0), FNM_NOMATCH);
        assert_eq!(fnmatch("a/b", "a/b", FNM_PATHNAME), 0);
        assert_eq!(fnmatch("a*b", "a/b", FNM_PATHNAME), FNM_NOMATCH);
        assert_eq!(fnmatch("*", ".hidden", FNM_PERIOD), FNM_NOMATCH);
        assert_eq!(fnmatch("ABC", "abc", FNM_CASEFOLD), 0);
        assert_eq!(fnmatch("foo*", "foobar/baz", FNM_LEADING_DIR), 0);
        assert_eq!(fnmatch(r"a\*b", "a*b", 0), 0);
        assert_eq!(fnmatch(r"a\*b", "a*b", FNM_NOESCAPE), FNM_NOMATCH);
    }
}

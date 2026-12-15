//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_string_search_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (string-search helpers, ported from
//! `intern/string_search.cc`) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_string_search_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 67;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Right arrow, keep in sync with `UI_MENU_ARROW_SEP` in `UI_interface.hh`.
pub const UI_MENU_ARROW_SEP: &str = "\u{25b8}";

pub fn damerau_levenshtein_distance(a: &str, b: &str) -> i32 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let size_a = a.len();
    let size_b = b.len();
    let row_length = size_b + 1;
    let mut v0 = vec![0i32; row_length];
    let mut v1: Vec<i32> = (0..row_length as i32).collect();
    let mut v2 = vec![0i32; row_length];

    for i in 0..size_a {
        v2[0] = i as i32 + 1;
        for j in 0..size_b {
            let mut new_cost = (v1[j + 1] + 1)
                .min(v2[j] + 1)
                .min(v1[j] + i32::from(a[i] != b[j]));
            if i > 0 && j > 0 && a[i] == b[j - 1] && a[i - 1] == b[j] {
                new_cost = new_cost.min(v0[j - 1] + 1);
            }
            v2[j + 1] = new_cost;
        }
        std::mem::swap(&mut v0, &mut v1);
        std::mem::swap(&mut v1, &mut v2);
    }
    v1[size_b]
}

pub fn get_fuzzy_match_errors(query: &str, full: &str) -> i32 {
    if full.contains(query) {
        return 0;
    }
    let query_chars: Vec<char> = query.chars().collect();
    let full_chars: Vec<char> = full.chars().collect();
    let query_size = query_chars.len() as i32;
    let full_size = full_chars.len() as i32;
    if query_size == 1 {
        return -1;
    }
    assert!(query.len() >= 2);
    let max_errors = if query_size <= 1 { 0 } else { query_size / 8 + 1 };
    if query_size - full_size > max_errors {
        return -1;
    }
    let query_first = query_chars[0];
    let query_second = query_chars[1];

    let window_size = (query_size + max_errors).min(full_size);
    let extra_chars = (window_size - query_size).max(0);
    let max_acceptable_distance = max_errors + extra_chars;

    let mut window_begin = 0usize;
    let mut window_end = window_size as usize;
    loop {
        let window: String = full_chars[window_begin..window_end].iter().collect();
        let mut distance = 0;
        if full_chars[window_begin] == query_first || full_chars[window_begin] == query_second {
            distance = damerau_levenshtein_distance(query, &window);
            if distance <= max_acceptable_distance {
                return distance;
            }
        }
        if window_end == full_chars.len() {
            return -1;
        }
        let window_offset = (distance / 2).max(1) as usize;
        for _ in 0..window_offset {
            if window_end < full_chars.len() {
                window_begin += 1;
                window_end += 1;
            }
        }
    }
}

/// Returns `(words, word_group_ids)`; upstream fills caller vectors using a
/// linear allocator for the normalized copy.
pub fn extract_normalized_words(s: &str) -> (Vec<String>, Vec<i32>) {
    let mut words = Vec::new();
    let mut word_group_ids = Vec::new();
    let mut group_id = 0i32;
    let mut current = String::new();
    for ch in s.chars() {
        let is_separator = matches!(ch, ' ' | '-' | '_' | '/' | '\u{25b8}');
        if is_separator {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
                word_group_ids.push(group_id);
            }
        } else {
            current.push(ch.to_ascii_lowercase());
        }
        if ch == '\u{25b8}' {
            group_id += 1;
        }
    }
    if !current.is_empty() {
        words.push(current);
        word_group_ids.push(group_id);
    }
    (words, word_group_ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damerau_levenshtein_distance_test() {
        assert_eq!(damerau_levenshtein_distance("test", "test"), 0);
        assert_eq!(damerau_levenshtein_distance("hello", "ell"), 2);
        assert_eq!(damerau_levenshtein_distance("hello", "hel"), 2);
        assert_eq!(damerau_levenshtein_distance("ell", "hello"), 2);
        assert_eq!(damerau_levenshtein_distance("hell", "hello"), 1);
        assert_eq!(damerau_levenshtein_distance("hello", "hallo"), 1);
        assert_eq!(damerau_levenshtein_distance("test", ""), 4);
        assert_eq!(damerau_levenshtein_distance("", "hello"), 5);
        assert_eq!(damerau_levenshtein_distance("Test", "test"), 1);
        assert_eq!(damerau_levenshtein_distance("ab", "ba"), 1);
        assert_eq!(damerau_levenshtein_distance("what", "waht"), 1);
        assert_eq!(damerau_levenshtein_distance("what", "ahwt"), 2);
    }

    #[test]
    fn get_fuzzy_match_errors_test() {
        assert_eq!(get_fuzzy_match_errors("a", "b"), -1);
        assert_eq!(get_fuzzy_match_errors("", "abc"), 0);
        assert_eq!(get_fuzzy_match_errors("hello", "hallo"), 1);
        assert_eq!(get_fuzzy_match_errors("hap", "hello"), -1);
        assert_eq!(
            get_fuzzy_match_errors("armature", &format!("{UI_MENU_ARROW_SEP}restore")),
            -1
        );
        assert_eq!(
            get_fuzzy_match_errors("bluir", "blur"),
            get_fuzzy_match_errors("blur", "bluir")
        );
    }

    #[test]
    fn extract_normalized_words_test() {
        let input = format!(
            "hello world{UI_MENU_ARROW_SEP}test   another test{UI_MENU_ARROW_SEP} 3"
        );
        let (words, word_group_ids) = extract_normalized_words(&input);
        assert_eq!(words.len(), 6);
        assert_eq!(words[0], "hello");
        assert_eq!(word_group_ids[0], 0);
        assert_eq!(words[1], "world");
        assert_eq!(word_group_ids[1], 0);
        assert_eq!(words[2], "test");
        assert_eq!(word_group_ids[2], 1);
        assert_eq!(words[3], "another");
        assert_eq!(word_group_ids[3], 1);
        assert_eq!(words[4], "test");
        assert_eq!(word_group_ids[4], 1);
        assert_eq!(words[5], "3");
        assert_eq!(word_group_ids[5], 2);
    }
}

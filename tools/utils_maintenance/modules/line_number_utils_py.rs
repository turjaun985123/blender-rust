//! Rust conversion of upstream Blender tool `tools/utils_maintenance/modules/line_number_utils.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/modules/line_number_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// (offset-of-newline -> 1-based line index, line -> newline offset list
/// starting with 0). Byte offsets, matching the original on ASCII text.
pub fn finditer_newline_cache_compute(text: &str) -> (HashMap<usize, usize>, Vec<usize>) {
    let mut offset_to_line = HashMap::new();
    let mut line_to_offset = vec![0usize];
    for (i, (ofs, _)) in text.match_indices('\n').enumerate() {
        offset_to_line.insert(ofs, i + 1);
        line_to_offset.push(ofs);
    }
    (offset_to_line, line_to_offset)
}

/// One match of a literal needle with its line number and line bounds.
/// The original took a regex; callers needing patterns precompute spans
/// and use [`line_bounds_for_span`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineMatch { pub start: usize, pub end: usize, pub line_number: usize, pub bounds: (usize, usize) }

pub fn line_bounds_for_span(text: &str, start: usize, end: usize,
                            offset_to_line_cache: &HashMap<usize, usize>) -> (usize, (usize, usize)) {
    let (beg, line_number) = match text[..start].rfind('\n') {
        None => (0, 0),
        Some(b) => (b, *offset_to_line_cache.get(&b).unwrap_or(&0)),
    };
    let end_bound = text[end..].find('\n').map(|i| end + i).unwrap_or(text.len());
    (line_number, (beg, end_bound))
}

pub fn finditer_with_line_numbers_and_bounds(
    needle: &str, text: &str, offset_to_line_cache: Option<&HashMap<usize, usize>>,
) -> Vec<LineMatch> {
    let owned;
    let cache = match offset_to_line_cache {
        Some(c) => c,
        None => { owned = finditer_newline_cache_compute(text).0; &owned }
    };
    text.match_indices(needle).map(|(start, m)| {
        let end = start + m.len();
        let (line_number, bounds) = line_bounds_for_span(text, start, end, cache);
        LineMatch { start, end, line_number, bounds }
    }).collect()
}

pub fn line_to_offset_range(line: usize, offset_limit: usize, line_to_offset_cache: &[usize]) -> (usize, usize) {
    let beg = line_to_offset_cache[line];
    let end = if line + 1 < line_to_offset_cache.len() { line_to_offset_cache[line + 1] } else { offset_limit };
    (beg, end)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cache_and_bounds() {
        let text = "ab\ncd\nef";
        let (o2l, l2o) = finditer_newline_cache_compute(text);
        assert_eq!(l2o, vec![0, 2, 5]);
        let m = finditer_with_line_numbers_and_bounds("cd", text, Some(&o2l));
        assert_eq!(m[0].line_number, 1);
        assert_eq!(m[0].bounds, (2, 5));
        assert_eq!(line_to_offset_range(2, text.len(), &l2o), (5, 8));
    }
}

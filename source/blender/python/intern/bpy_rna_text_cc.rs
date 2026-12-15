//! Rust port of `source/blender/python/intern/bpy_rna_text.cc`.
//!
//! `Text.region_as_string(range=...)` and `region_from_string(buf,
//! range=...)`: read/replace a selection region of a text datablock. The
//! region is `((curl, curc), (sell, selc))` or `None` for the current
//! selection, parsed by the original `((ii)(ii))` converter.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_text.cc";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial";
// Omitted: CPython argument parsing objects and the live Text datablock
// (C-API runtime / DNA); region logic ported over a line buffer.

/// Selection region: cursor line/col and select line/col (0-based lines
/// as stored in the text datablock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRegion { pub curl: i32, pub curc: i32, pub sell: i32, pub selc: i32 }

/// Parse the optional `range` argument: `None` stays `None`.
pub fn py_parse_optional_region(
    arg: Option<((i32, i32), (i32, i32))>) -> Option<TextRegion> {
    arg.map(|((curl, curc), (sell, selc))| TextRegion { curl, curc, sell, selc })
}

/// Stand-in text datablock: lines without trailing newlines + selection.
#[derive(Clone, Debug, PartialEq)]
pub struct TextBlock {
    pub lines: Vec<String>,
    pub selection: TextRegion,
}

impl TextBlock {
    fn normalized(&self, r: TextRegion) -> (usize, usize, usize, usize) {
        let last = self.lines.len().saturating_sub(1);
        let clamp_line = |l: i32| (l.max(0) as usize).min(last);
        let (mut l1, mut c1, mut l2, mut c2) =
            (clamp_line(r.curl), r.curc.max(0) as usize,
             clamp_line(r.sell), r.selc.max(0) as usize);
        if (l2, c2) < (l1, c1) { std::mem::swap(&mut l1, &mut l2); std::mem::swap(&mut c1, &mut c2); }
        c1 = c1.min(self.lines.get(l1).map_or(0, |s| s.chars().count()));
        c2 = c2.min(self.lines.get(l2).map_or(0, |s| s.chars().count()));
        (l1, c1, l2, c2)
    }

    /// `region_as_string`: text inside the region (default: selection).
    pub fn region_as_string(&self, range: Option<TextRegion>) -> String {
        if self.lines.is_empty() { return String::new(); }
        let (l1, c1, l2, c2) = self.normalized(range.unwrap_or(self.selection));
        let slice = |s: &str, a: usize, b: usize| -> String {
            s.chars().skip(a).take(b.saturating_sub(a)).collect()
        };
        if l1 == l2 {
            return slice(&self.lines[l1], c1, c2);
        }
        let mut out = slice(&self.lines[l1], c1, usize::MAX);
        for line in &self.lines[l1 + 1..l2] { out.push('\n'); out.push_str(line); }
        out.push('\n');
        out.push_str(&slice(&self.lines[l2], 0, c2));
        out
    }

    /// `region_from_string`: replace the region with `buf` (may contain
    /// newlines); selection collapses to the end of the inserted text.
    pub fn region_from_string(&mut self, buf: &str, range: Option<TextRegion>) {
        if self.lines.is_empty() { self.lines.push(String::new()); }
        let (l1, c1, l2, c2) = self.normalized(range.unwrap_or(self.selection));
        let head: String = self.lines[l1].chars().take(c1).collect();
        let tail: String = self.lines[l2].chars().skip(c2).collect();
        let mut new_lines: Vec<String> = buf.split('\n').map(str::to_string).collect();
        let inserted_last_len = new_lines.last().map_or(0, |s| s.chars().count());
        new_lines[0] = format!("{head}{}", new_lines[0]);
        let last_idx = new_lines.len() - 1;
        new_lines[last_idx].push_str(&tail);
        let end_line = l1 + last_idx;
        let end_col = if last_idx == 0 { c1 + inserted_last_len } else { inserted_last_len };
        self.lines.splice(l1..=l2, new_lines);
        self.selection = TextRegion { curl: end_line as i32, curc: end_col as i32,
                                      sell: end_line as i32, selc: end_col as i32 };
    }
}

pub const REGION_METHODS: [(&str, &str); 2] = [
    ("region_as_string", "METH_VARARGS|METH_KEYWORDS"),
    ("region_from_string", "METH_VARARGS|METH_KEYWORDS"),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn block() -> TextBlock {
        TextBlock { lines: vec!["hello".into(), "world".into()],
                    selection: TextRegion { curl: 0, curc: 1, sell: 1, selc: 3 } }
    }
    #[test]
    fn region_round_trip() {
        let mut b = block();
        assert_eq!(b.region_as_string(None), "ello\nwor");
        b.region_from_string("X\nY", None);
        assert_eq!(b.lines, vec!["hX".to_string(), "Yld".to_string()]);
        assert_eq!(py_parse_optional_region(None), None);
        assert_eq!(py_parse_optional_region(Some(((0, 0), (0, 2)))).unwrap().selc, 2);
    }
}

//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_right_align_trailing_char.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_right_align_trailing_char.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const TABSIZE: usize = 4;

/// Right-align the trailing token of each multi-token line by widening
/// the gap before it, then re-tabify leading indentation.
pub fn transform(txt: &str) -> String {
    let mut data: Vec<String> = txt.split('\n')
        .map(|l| l.replace('\t', &" ".repeat(TABSIZE)).trim_end().to_string()).collect();
    let maxlen = data.iter().map(|l| l.len()).max().unwrap_or(0);
    for line in data.iter_mut() {
        if line.split_whitespace().count() <= 1 { continue; }
        if let Some(pos) = line.rfind(' ') {
            let (head, tail) = (line[..pos].to_string(), line[pos + 1..].to_string());
            let mut j = 1usize;
            while head.len() + j + tail.len() < maxlen { j += 1; }
            // Original loop stops once length >= maxlen, starting at j=1.
            *line = format!("{}{}{}", head, " ".repeat(j), tail);
        }
    }
    for line in data.iter_mut() {
        let stripped = line.trim_start().to_string();
        let mut d = line.len() - stripped.len();
        let mut indent = String::new();
        while d >= TABSIZE { d -= TABSIZE; indent.push('\t'); }
        indent.extend(std::iter::repeat_n(' ', d));
        *line = format!("{indent}{stripped}");
    }
    data.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn aligns() {
        let out = transform("int a;\nlonger_name b;");
        let lens: Vec<usize> = out.lines().map(|l| l.len()).collect();
        assert!(lens[0] >= lens[1] - 1);
    }
    #[test] fn single_token_untouched() { assert_eq!(transform("foo\nbar"), "foo\nbar"); }
}

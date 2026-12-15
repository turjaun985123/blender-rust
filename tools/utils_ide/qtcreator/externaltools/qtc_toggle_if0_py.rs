//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_toggle_if0.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_toggle_if0.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Toggle an `#if 0` / `#endif` wrapper around the selection.
/// If the first non-blank line starts with `#if 0`, the first such line
/// and the last `#endif` line are removed; otherwise trailing blank
/// lines are dropped and the wrapper is added.
pub fn transform(txt: &str) -> String {
    let mut data: Vec<String> = txt.split('\n').map(str::to_string).collect();
    let is_comment = data.iter().map(|l| l.trim()).find(|l| !l.is_empty())
        .map(|l| l.starts_with("#if 0")).unwrap_or(false);
    if is_comment {
        let pop_a = data.iter().position(|l| l.trim().starts_with("#if 0"));
        let pop_b = data.iter().rposition(|l| l.trim().starts_with("#endif"));
        if let (Some(a), Some(b)) = (pop_a, pop_b) {
            if b > a { data.remove(b); data.remove(a); }
        }
    } else {
        while data.last().map(|l| l.trim().is_empty()).unwrap_or(false) { data.pop(); }
        let mut wrapped = vec!["#if 0".to_string()];
        wrapped.extend(data);
        wrapped.push("#endif\n".to_string());
        data = wrapped;
    }
    data.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wraps_and_unwraps() {
        let w = transform("int x;\n\n");
        assert_eq!(w, "#if 0\nint x;\n#endif\n");
        assert_eq!(transform(&w), "int x;");
    }
}

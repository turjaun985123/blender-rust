//! Rust conversion of upstream Blender tool `tools/utils_ide/qtcreator/externaltools/qtc_cpp_to_c_comments.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/qtcreator/externaltools/qtc_cpp_to_c_comments.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Convert `//` comments to C block comments. Consecutive `//` lines
/// sharing a column become one multi-line block; remaining single
/// comments become `/* ... */` on the same line.
fn block_data(data: &mut [String], i_start: usize) -> usize {
    let mut i_begin: Option<usize> = None;
    let mut i_index = 0usize;
    for i in i_start..data.len() {
        if let Some(pos) = data[i].find("//") { i_begin = Some(i); i_index = pos; break; }
    }
    let mut i_end = i_start;
    if let Some(begin) = i_begin {
        i_end = begin;
        for i in begin + 1..data.len() {
            let l = &data[i];
            if l.contains("//") && l.trim_start().starts_with("//") && l.find("//") == Some(i_index) {
                i_end = i;
            } else { break; }
        }
        if begin != i_end {
            data[begin] = data[begin].replacen("//", "/*", 1);
            for i in begin + 1..=i_end { data[i] = data[i].replacen("//", " *", 1); }
            data[i_end] = format!("{} */", data[i_end].trim_end());
        }
    }
    i_end.max(i_start + 1)
}

pub fn transform(txt: &str) -> String {
    let mut data: Vec<String> = txt.split('\n').map(str::to_string).collect();
    let mut i = 0;
    while i < data.len() { i = block_data(&mut data, i); }
    for line in data.iter_mut() {
        if let Some(pos) = line.find("//") {
            let (text, comment) = line.split_at(pos);
            *line = format!("{}/* {} */", text, comment[2..].trim());
        }
    }
    data.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn block_and_single() {
        assert_eq!(transform("// hello\n// world"), "/* hello\n * world */");
        assert_eq!(transform("int x; // set x"), "int x; /* set x */");
    }
}

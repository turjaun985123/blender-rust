//! Rust conversion of upstream Blender tool `tools/utils_maintenance/c_sort_blocks.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/c_sort_blocks.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const SOURCE_DIRS: &[&str] = &["source", "intern/ghost"];
pub const SOURCE_EXT: &[&str] = &[
    ".c", ".h", ".cpp", ".hpp", ".cc", ".hh", ".cxx", ".hxx", ".inl", ".m", ".mm",
];

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Category of a sortable forward-declaration line, or None.
/// 1: `struct Foo;` 2: `struct Foo Bar;`
/// 3: `typedef struct Foo Bar;` 4: `enum Foo;`
/// (datatoc matching was disabled upstream.)
pub fn can_sort(line: &str) -> Option<u8> {
    let trimmed = line.trim_end();
    let body = trimmed.strip_suffix(';')?;
    let words: Vec<&str> = body.split_whitespace().collect();
    match words.as_slice() {
        ["struct", name] if is_ident(name) => Some(1),
        ["struct", a, b] if is_ident(a) && is_ident(b) => Some(2),
        ["typedef", "struct", a, b] if is_ident(a) && is_ident(b) => Some(3),
        ["enum", name] if is_ident(name) => Some(4),
        _ => None,
    }
}

/// Sort each maximal run of same-category declaration lines.
pub fn sort_struct_lists(data_src: &str) -> Option<String> {
    let mut lines: Vec<&str> = data_src.split_inclusive('\n').collect();
    let mut i = 0;
    while i < lines.len() {
        if let Some(kind) = can_sort(lines[i]) {
            let mut j = i;
            while j + 1 < lines.len() && can_sort(lines[j + 1]) == Some(kind) { j += 1; }
            if i != j { lines[i..=j].sort(); }
            i = j;
        }
        i += 1;
    }
    let dst = lines.concat();
    if dst != data_src { Some(dst) } else { None }
}

pub fn is_text(path: &str) -> bool { SOURCE_EXT.iter().any(|e| path.ends_with(e)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorts_blocks() {
        let src = "struct Zed;\nstruct Alpha;\nint x;\n";
        assert_eq!(sort_struct_lists(src).unwrap(), "struct Alpha;\nstruct Zed;\nint x;\n");
        assert_eq!(can_sort("typedef struct Foo Bar;\n"), Some(3));
        assert_eq!(can_sort("struct Foo { int a; };\n"), None);
    }
}

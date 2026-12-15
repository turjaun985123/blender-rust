//! `print_struct_c99` GDB command logic: turn GDB's pretty-printed
//! struct value into a C99 designated-initializer literal.
//! Converted from upstream Blender `tools/utils/gdb_struct_repr_c99.py`
//! (GPL-2.0-or-later). GDB itself is not driven here: the `ptype`/`p`
//! command strings and session setup are recorded as actions, and the
//! text transformation is implemented directly.

pub const ORIGINAL_PATH: &str = "tools/utils/gdb_struct_repr_c99.py";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str =
    "written-partial: GDB command registration and gdb.execute calls recorded as actions, not executed";

pub const COMMAND_NAME: &str = "print_struct_c99";

/// Count leading spaces (original `get_count_heading`).
pub fn get_count_heading(string: &str) -> usize {
    for (i, s) in string.chars().enumerate() {
        if s != ' ' {
            return i;
        }
    }
    // Original returned the last index for an all-space/empty string
    // (loop variable leak); mirror that for non-empty input.
    string.chars().count().saturating_sub(1)
}

/// Extract the type name from `ptype <arg>` output: first line, text
/// after the first `=`, minus its final character, stripped.
pub fn extract_typename(string: &str) -> Option<String> {
    let first_line = string.split('\n').next()?;
    let after_eq = first_line.split('=').nth(1)?;
    let trimmed = &after_eq[..after_eq.len().saturating_sub(1)];
    Some(trimmed.trim().to_string())
}

/// Transform `p <arg>` output lines (skipping the first) into
/// designated-initializer lines.
pub fn struct_lines_to_c99(print_output: &str) -> Vec<String> {
    let mut out = Vec::new();
    for rr in print_output.split('\n').skip(1) {
        if !rr.contains('=') {
            out.push(rr.to_string());
            continue;
        }
        let hs = get_count_heading(rr);
        let stripped = rr.trim();
        let (lhs, rhs) = stripped.split_once('=').unwrap();
        out.push(format!("{}.{lhs}= {}", " ".repeat(hs), rhs.trim()));
    }
    out
}

/// Full `invoke` rendering given the two GDB outputs.
pub fn invoke_render(arg: &str, ptype_output: &str, print_output: &str) -> Option<String> {
    let tname = extract_typename(ptype_output)?;
    let mut out = format!("{tname} {arg} = {{\n");
    for line in struct_lines_to_c99(print_output) {
        out.push_str(&line);
        out.push('\n');
    }
    Some(out)
}

/// GDB commands the original issued, in order (recorded actions).
pub fn gdb_actions(arg: &str) -> Vec<String> {
    vec![
        format!("ptype {arg}"),
        format!("p {arg}"),
    ]
}

/// Session setup commands from `main`, plus command registration.
pub fn main_actions(gdb_python_dir: &str) -> Vec<String> {
    vec![
        format!("print: Running GDB from: {gdb_python_dir}\n"),
        "set print pretty".to_string(),
        "set pagination off".to_string(),
        "set print repeats 0".to_string(),
        "set print elements unlimited".to_string(),
        format!("register gdb.Command {COMMAND_NAME} (COMMAND_USER)"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typename_and_lines() {
        assert_eq!(
            extract_typename("type = struct Scene *\n").as_deref(),
            Some("struct Scene")
        );
        let rendered = invoke_render(
            "scene->toolsettings",
            "type = struct ToolSettings *",
            "$1 = {\n  flag = 3,\n  name = \"x\"\n}",
        )
        .unwrap();
        assert!(rendered.starts_with("struct ToolSettings scene->toolsettings = {"));
        assert!(rendered.contains("  .flag = 3,"));
        assert!(rendered.contains("}"));
    }

    #[test]
    fn heading_counts_spaces() {
        assert_eq!(get_count_heading("    x"), 4);
        assert_eq!(get_count_heading("x"), 0);
    }
}

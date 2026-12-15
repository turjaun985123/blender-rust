//! Open a file in the user's external text editor (TEXT_OT_jump_to_file_at_point).
//! bpy preferences are inputs; the subprocess is a callback stand-in.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_text_utils/external_editor.py";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: bpy preferences + subprocess spawn (callback)";
pub const ALL: &[&str] = &["open_external_editor"];
pub const ERR_NO_ARGS: &str = "Provide text editor argument format in File Paths/Applications Preferences, see input field tool-tip for more information";
pub const ERR_NO_FILEPATH: &str = "Text Editor Args Format must contain $filepath";
/// Minimal `string.Template.substitute`: $name and ${name}, $$ is a literal $.
pub fn template_substitute(template: &str, vars: &[(&str, String)]) -> Result<String, String> {
    let mut out = String::new();
    let chars: Vec<char> = template.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '$' { out.push(chars[i]); i += 1; continue; }
        if i + 1 < chars.len() && chars[i + 1] == '$' { out.push('$'); i += 2; continue; }
        let (name, next) = if i + 1 < chars.len() && chars[i + 1] == '{' {
            let mut j = i + 2;
            while j < chars.len() && chars[j] != '}' { j += 1; }
            if j >= chars.len() { return Err("unterminated ${".into()); }
            (chars[i + 2..j].iter().collect::<String>(), j + 1)
        } else {
            let mut j = i + 1;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') { j += 1; }
            if j == i + 1 { return Err("invalid $ placeholder".into()); }
            (chars[i + 1..j].iter().collect::<String>(), j)
        };
        match vars.iter().find(|(k, _)| *k == name) {
            Some((_, v)) => out.push_str(v),
            None => return Err(format!("unknown template variable {name}")),
        }
        i = next;
    }
    Ok(out)
}
/// POSIX-ish shlex.split (quotes and backslash escapes).
pub fn shlex_split(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = s.chars().peekable();
    let mut has_token = false;
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {
                if has_token { out.push(std::mem::take(&mut cur)); has_token = false; }
            }
            '\'' => {
                has_token = true;
                loop { match chars.next() { Some('\'') => break, Some(ch) => cur.push(ch),
                    None => return Err("no closing quotation".into()) } }
            }
            '"' => {
                has_token = true;
                loop { match chars.next() {
                    Some('"') => break,
                    Some('\\') => match chars.next() {
                        Some(ch @ ('"' | '\\' | '$' | '`')) => cur.push(ch),
                        Some(ch) => { cur.push('\\'); cur.push(ch); }
                        None => return Err("no closing quotation".into()),
                    },
                    Some(ch) => cur.push(ch),
                    None => return Err("no closing quotation".into()),
                } }
            }
            '\\' => { has_token = true; match chars.next() {
                Some(ch) => cur.push(ch), None => return Err("trailing backslash".into()) } }
            c => { has_token = true; cur.push(c); }
        }
    }
    if has_token { out.push(cur); }
    Ok(out)
}
/// Returns "" on success, an error string otherwise (as the original).
pub fn open_external_editor<F: FnMut(&[String]) -> Result<(), String>>(
    text_editor: &str, text_editor_args: &str,
    filepath: &str, line: i64, column: i64, mut run: F,
) -> String {
    assert!(!text_editor.is_empty(), "caller checks text_editor is set");
    if text_editor_args.is_empty() { return ERR_NO_ARGS.to_string(); }
    if !text_editor_args.contains("$filepath") { return ERR_NO_FILEPATH.to_string(); }
    let vars: Vec<(&str, String)> = vec![
        ("filepath", filepath.to_string()),
        ("line", (line + 1).to_string()),
        ("column", (column + 1).to_string()),
        ("line0", line.to_string()),
        ("column0", column.to_string()),
    ];
    let split = match shlex_split(text_editor_args) {
        Ok(v) => v,
        Err(ex) => return format!("Exception parsing template: {ex:?}"),
    };
    let mut args = vec![text_editor.to_string()];
    for arg in &split {
        match template_substitute(arg, &vars) {
            Ok(v) => args.push(v),
            Err(ex) => return format!("Exception parsing template: {ex:?}"),
        }
    }
    match run(&args) {
        Ok(()) => String::new(),
        Err(ex) => format!("Exception running external editor: {ex:?}"),
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn builds_args() {
        let mut seen: Vec<String> = Vec::new();
        let err = open_external_editor("code", "-g $filepath:$line:$column", "/tmp/a.py", 4, 2,
            |args| { seen = args.to_vec(); Ok(()) });
        assert_eq!(err, "");
        assert_eq!(seen, vec!["code", "-g", "/tmp/a.py:5:3"]);
        assert_eq!(open_external_editor("code", "", "/tmp/a.py", 0, 0, |_| Ok(())), ERR_NO_ARGS);
        assert_eq!(open_external_editor("code", "$line", "/tmp/a.py", 0, 0, |_| Ok(())), ERR_NO_FILEPATH);
    } }

//! High-level Blender integration test: populate a dummy repository with
//! the CLI, serve it over HTTP, then inside Blender add the repo, sync,
//! install and uninstall a package. Command construction, JSON_0 stream
//! parsing and the step sequence are logic/data here.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/test_blender.py";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written-partial: bpy preferences/operators execution inside Blender and subprocess/HTTP-server execution are caller responsibilities";

pub const PKG_REPO_LIST_FILENAME: &str = "index.json";
pub const HTTP_PORT: u16 = 8002;
pub const PACKAGE_NAMES: &[&str] = &["blue", "red", "green", "purple", "orange"];
pub const TEMP_DIR_NAMES: &[&str] = &[
    "blender_app_ext_source", "blender_app_ext_remote", "blender_app_ext_local",
];
/// In-memory temp preference: `/ramcache/tmp` when it exists.
pub fn temp_prefix(ramcache_exists: bool, system_temp: &Path) -> PathBuf {
    if ramcache_exists { PathBuf::from("/ramcache/tmp") } else { system_temp.to_path_buf() }
}
pub fn temp_dirs(prefix: &Path) -> Vec<PathBuf> {
    TEMP_DIR_NAMES.iter().map(|n| prefix.join(n)).collect()
}
/// CLI command: the host Python running `../cli/blender_ext.py`.
pub fn cmd(python: &str, base_dir: &Path) -> Vec<String> {
    vec![python.to_string(),
         base_dir.join("..").join("cli").join("blender_ext.py").to_string_lossy().into_owned()]
}
pub fn env_flag(value: Option<&str>) -> bool {
    // USE_HTTP / VERBOSE: anything but "0" (or unset) enables.
    matches!(value, Some(v) if v != "0")
}

/// Minimal JSON value for the `[type, data]` message pairs.
#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }
pub fn parse_json(text: &str) -> Result<Json, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    let value = parse_value(&chars, &mut pos)?;
    skip_ws(&chars, &mut pos);
    if pos != chars.len() { return Err("trailing data".into()); }
    Ok(value)
}
fn skip_ws(c: &[char], pos: &mut usize) {
    while *pos < c.len() && c[*pos].is_whitespace() { *pos += 1; }
}
fn parse_value(c: &[char], pos: &mut usize) -> Result<Json, String> {
    skip_ws(c, pos);
    match c.get(*pos) {
        Some('"') => Ok(Json::Str(parse_string(c, pos)?)),
        Some('[') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(c, pos);
            if c.get(*pos) == Some(&']') { *pos += 1; return Ok(Json::Arr(items)); }
            loop {
                items.push(parse_value(c, pos)?);
                skip_ws(c, pos);
                match c.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => { *pos += 1; break; }
                    _ => return Err("expected , or ]".into()),
                }
            }
            Ok(Json::Arr(items))
        }
        Some('{') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(c, pos);
            if c.get(*pos) == Some(&'}') { *pos += 1; return Ok(Json::Obj(items)); }
            loop {
                skip_ws(c, pos);
                let key = parse_string(c, pos)?;
                skip_ws(c, pos);
                if c.get(*pos) != Some(&':') { return Err("expected :".into()); }
                *pos += 1;
                let value = parse_value(c, pos)?;
                items.push((key, value));
                skip_ws(c, pos);
                match c.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => { *pos += 1; break; }
                    _ => return Err("expected , or }".into()),
                }
            }
            Ok(Json::Obj(items))
        }
        Some(_) => {
            let start = *pos;
            while *pos < c.len() && !matches!(c[*pos], ',' | ']' | '}' | ' ' | '\n' | '\t' | '\r') {
                *pos += 1;
            }
            let word: String = c[start..*pos].iter().collect();
            match word.as_str() {
                "true" => Ok(Json::Bool(true)),
                "false" => Ok(Json::Bool(false)),
                "null" => Ok(Json::Null),
                _ => word.parse::<f64>().map(Json::Num).map_err(|_| format!("bad literal {word}")),
            }
        }
        None => Err("unexpected end".into()),
    }
}
fn parse_string(c: &[char], pos: &mut usize) -> Result<String, String> {
    if c.get(*pos) != Some(&'"') { return Err("expected string".into()); }
    *pos += 1;
    let mut out = String::new();
    while let Some(&ch) = c.get(*pos) {
        *pos += 1;
        match ch {
            '"' => return Ok(out),
            '\\' => {
                let esc = *c.get(*pos).ok_or("bad escape")?;
                *pos += 1;
                match esc {
                    'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                    'b' => out.push('\u{8}'), 'f' => out.push('\u{c}'),
                    '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                    'u' => {
                        let hex: String = c[*pos..*pos + 4].iter().collect();
                        *pos += 4;
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err("bad escape".into()),
                }
            }
            _ => out.push(ch),
        }
    }
    Err("unterminated string".into())
}

/// `command_output_from_json_0`: split stdout on NUL bytes, parse each
/// chunk as a `[type, data]` pair with a string type.
pub fn parse_json_0_stream(stdout: &[u8]) -> Result<Vec<(String, Json)>, String> {
    let mut result = Vec::new();
    for chunk in stdout.split(|b| *b == 0) {
        if chunk.is_empty() { continue; }
        let text = std::str::from_utf8(chunk).map_err(|e| e.to_string())?;
        match parse_json(text)? {
            Json::Arr(items) if items.len() == 2 => {
                match &items[0] {
                    Json::Str(ty) => result.push((ty.clone(), items[1].clone())),
                    _ => return Err("message type is not a string".into()),
                }
            }
            _ => return Err("message is not a [type, data] pair".into()),
        }
    }
    Ok(result)
}
pub fn json_0_args(args: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    out.push("--output-type=JSON_0".to_string());
    out
}
/// Dummy-repo population command for `main`.
pub fn dummy_repo_args(temp_dir_remote: &str) -> Vec<String> {
    json_0_args(&["dummy-repo", "--repo-dir", temp_dir_remote,
                  "--package-names", &PACKAGE_NAMES.join(",")])
}

/// `ensure_script_directory` decision over existing script directories:
/// reuse an exact match, else fill the first empty slot, else append.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScriptDirAction { AlreadyPresent, FillEmpty(usize), Append }
pub fn ensure_script_directory(existing: &[&str], to_add: &str) -> ScriptDirAction {
    let mut empty = None;
    for (i, dir) in existing.iter().enumerate() {
        if *dir == to_add { return ScriptDirAction::AlreadyPresent; }
        if dir.is_empty() && empty.is_none() { empty = Some(i); }
    }
    match empty {
        Some(i) => ScriptDirAction::FillEmpty(i),
        None => ScriptDirAction::Append,
    }
}

/// One in-Blender step of `blender_test_run`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlenderStep { pub action: &'static str, pub detail: String }
pub fn blender_test_steps(temp_dir_local: &str, addon_dir: &str) -> Vec<BlenderStep> {
    let remote_url = format!("http://localhost:{HTTP_PORT}/{PKG_REPO_LIST_FILENAME}");
    vec![
        BlenderStep { action: "ensure_script_directory", detail: addon_dir.to_string() },
        BlenderStep { action: "remove_all_repos", detail: String::new() },
        BlenderStep { action: "repos.new",
            detail: format!("name=My Test module=my_repo custom_directory={temp_dir_local} remote_url={remote_url}") },
        BlenderStep { action: "extensions.repo_sync", detail: format!("repo_directory={temp_dir_local}") },
        BlenderStep { action: "extensions.package_install",
            detail: format!("repo_directory={temp_dir_local} pkg_id=blue") },
        BlenderStep { action: "extensions.package_uninstall",
            detail: format!("repo_directory={temp_dir_local} pkg_id=blue") },
        BlenderStep { action: "repos.remove", detail: "my_repo".to_string() },
    ]
}
/// HTTP server parameters used by `main` (wait for the port to free up).
pub const SERVER_WAIT_TRIES: u32 = 10;
pub const SERVER_WAIT_DELAY: f64 = 0.05;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_0_stream_parsing() {
        let stream = b"[\"STATUS\", \"hello\"]\0[\"DONE\", \"\"]\0";
        let msgs = parse_json_0_stream(stream).unwrap();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0], ("STATUS".to_string(), Json::Str("hello".into())));
        assert!(parse_json_0_stream(b"[1, 2]\0").is_err());
    }
    #[test]
    fn script_directory_decisions() {
        assert_eq!(ensure_script_directory(&["/a", "/b"], "/b"), ScriptDirAction::AlreadyPresent);
        assert_eq!(ensure_script_directory(&["/a", ""], "/b"), ScriptDirAction::FillEmpty(1));
        assert_eq!(ensure_script_directory(&["/a"], "/b"), ScriptDirAction::Append);
    }
    #[test]
    fn dummy_repo_command() {
        let args = dummy_repo_args("/tmp/remote");
        assert_eq!(args[0], "dummy-repo");
        assert!(args.contains(&"blue,red,green,purple,orange".to_string()));
    }
}

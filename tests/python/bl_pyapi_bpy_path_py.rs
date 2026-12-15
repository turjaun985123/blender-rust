//! Rust port of upstream Blender test `tests/python/bl_pyapi_bpy_path.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_bpy_path.py";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: live bpy.path/preferences omitted; path rules modelled over byte strings";
pub fn ensure_ext(path: &[u8], ext: &[u8], case_sensitive: bool) -> Vec<u8> {
    let has = path.len() >= ext.len() && {
        let tail = &path[path.len() - ext.len()..];
        if case_sensitive { tail == ext } else { tail.eq_ignore_ascii_case(ext) }
    };
    if has { path.to_vec() } else { let mut v = path.to_vec(); v.extend_from_slice(ext); v }
}
pub fn ensure_ext_str(path: &str, ext: &str) -> String {
    String::from_utf8(ensure_ext(path.as_bytes(), ext.as_bytes(), false)).unwrap()
}
/// `//`-prefixed paths resolve against `start`; extra slashes are stripped so
/// the result never becomes absolute by accident. Others pass through.
pub fn abspath(path: &[u8], start: &[u8]) -> Vec<u8> {
    if !path.starts_with(b"//") { return path.to_vec(); }
    let mut i = 2;
    while i < path.len() && (path[i] == b'/' || path[i] == b'\\') { i += 1; }
    let rest = &path[i..];
    if start.is_empty() { return rest.to_vec(); }
    let mut out = start.to_vec();
    if !out.ends_with(b"/") && !out.ends_with(b"\\") { out.push(b'/'); }
    out.extend_from_slice(rest);
    out
}
/// Double every brace; byte-based so non-UTF8 round-trips.
pub fn template_escape(path: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(path.len());
    for &b in path { out.push(b); if b == b'{' || b == b'}' { out.push(b); } }
    out
}
#[derive(Clone, Debug, Default)]
pub struct AutoexecPath { pub path: String, pub use_glob: bool }
#[derive(Clone, Debug, Default)]
pub struct Preferences { pub autoexec_paths: Vec<AutoexecPath>, pub use_scripts_auto_execute: bool }
fn glob_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 { return pattern == text; }
    let mut pos = 0usize;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() { continue; }
        match text[pos..].find(part) {
            Some(off) => { if i == 0 && off != 0 { return false; } pos += off + part.len(); }
            None => return false,
        }
    }
    parts.last().map_or(true, |last| last.is_empty() || text.ends_with(last))
}
pub fn is_autoexec(prefs: &Preferences, path: &str, strip_filename: bool, skip_overrides: bool) -> bool {
    let dir: &str = if strip_filename {
        match path.rfind('/') { Some(i) => &path[..=i], None => path }
    } else { path };
    for entry in &prefs.autoexec_paths {
        let excluded = if entry.use_glob { glob_match(&entry.path, dir) } else {
            let base = entry.path.trim_end_matches('/');
            dir == base || dir.starts_with(&format!("{base}/"))
        };
        if excluded { return false; }
    }
    skip_overrides || prefs.use_scripts_auto_execute
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_ensure_ext() {
        assert_eq!(ensure_ext_str("demo", ".blend"), "demo.blend");
        assert_eq!(ensure_ext(b"demo", b".blend", false), b"demo.blend".to_vec());
        assert_eq!(ensure_ext_str("demo.blend", ".blend"), "demo.blend");
        assert_eq!(ensure_ext_str("demo.BLEND", ".blend"), "demo.BLEND");
        assert_eq!(ensure_ext_str("demo.blend", ".BLEND"), "demo.blend");
        assert_eq!(ensure_ext_str("demo", "blend"), "demoblend");
        assert_eq!(ensure_ext_str("demo", ""), "demo");
        assert_eq!(ensure_ext_str("demo", ".json.gz"), "demo.json.gz");
        assert_eq!(ensure_ext_str("demo.json.gz", ".json.gz"), "demo.json.gz");
        assert_eq!(ensure_ext_str("demo.json", ".json.gz"), "demo.json.json.gz");
        assert_eq!(ensure_ext_str("", ""), "");
        assert_eq!(ensure_ext_str("", ".blend"), ".blend");
        let cs = |p: &str, e: &str| String::from_utf8(ensure_ext(p.as_bytes(), e.as_bytes(), true)).unwrap();
        assert_eq!(cs("demo", ".blend"), "demo.blend");
        assert_eq!(cs("demo.BLEND", ".blend"), "demo.BLEND.blend");
        assert_eq!(cs("demo", "Blend"), "demoBlend");
        assert_eq!(cs("demoBlend", "blend"), "demoBlendblend");
        assert_eq!(cs("demo", ""), "demo");
    }
    #[test] fn test_abspath() {
        let check = |path: &str, start: &[u8], expect: &str| {
            assert_eq!(abspath(path.as_bytes(), start), expect.as_bytes().to_vec());
        };
        check("//a.png", b"/foo/bar", "/foo/bar/a.png");
        check("a.png", b"/foo/bar", "a.png");
        check("//a.png", b"", "a.png");
        check("///a.png", b"/foo/bar", "/foo/bar/a.png");
        check("////a.png", b"/foo/bar", "/foo/bar/a.png");
        check("///a.png", b"", "a.png");
        check("////a.png", b"", "a.png");
        check("///", b"", "");
    }
    #[test] fn test_template_escape() {
        let esc = |s: &str| String::from_utf8(template_escape(s.as_bytes())).unwrap();
        assert_eq!(esc(""), ""); assert_eq!(esc("/a/b.blend"), "/a/b.blend");
        assert_eq!(esc("/a/{b}/c"), "/a/{{b}}/c");
        assert_eq!(esc("{{}}"), "{{{{}}}}"); assert_eq!(esc("{b}"), "{{b}}");
        assert_eq!(template_escape(b"/a/\xff{b}"), b"/a/\xff{{b}}".to_vec());
        assert_eq!(template_escape(b"/a/\xff/b"), b"/a/\xff/b".to_vec());
    }
    #[test] fn test_is_autoexec() {
        let mut prefs = Preferences::default();
        prefs.autoexec_paths.push(AutoexecPath { path: "/untrusted/".into(), use_glob: false });
        assert!(!is_autoexec(&prefs, "/untrusted/", false, true));
        assert!(is_autoexec(&prefs, "/trusted/", false, true));
        assert!(!is_autoexec(&prefs, "/untrusted/demo.blend", true, true));
        assert!(is_autoexec(&prefs, "/trusted/demo.blend", true, true));
        prefs.autoexec_paths[0] = AutoexecPath { path: "*/download*".into(), use_glob: true };
        assert!(!is_autoexec(&prefs, "/home/user/downloads/", false, true));
        assert!(is_autoexec(&prefs, "/home/user/projects/", false, true));
        prefs.autoexec_paths[0] = AutoexecPath { path: "/untrusted/".into(), use_glob: false };
        prefs.use_scripts_auto_execute = true;
        assert!(is_autoexec(&prefs, "/trusted/", false, false));
        assert!(!is_autoexec(&prefs, "/untrusted/", false, false));
        prefs.use_scripts_auto_execute = false;
        assert!(!is_autoexec(&prefs, "/trusted/", false, false));
        assert!(!is_autoexec(&prefs, "/untrusted/", false, false));
        assert!(is_autoexec(&prefs, "/trusted/", false, true));
        assert!(!is_autoexec(&prefs, "/untrusted/", false, true));
    }
}

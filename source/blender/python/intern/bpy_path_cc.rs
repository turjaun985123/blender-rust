//! Conversion of upstream Blender file `source/blender/python/intern/bpy_path.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_path.cc";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE autoexec trust-source and path-template engines, imb extension tables";

/// Whether the incoming path was `str` or `bytes`; results match its type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind { Str, Bytes }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathValue { pub kind: PathKind, pub bytes: Vec<u8> }
impl PathValue {
    pub fn from_str(s: &str) -> Self { Self { kind: PathKind::Str, bytes: s.as_bytes().to_vec() } }
    pub fn from_bytes(b: &[u8]) -> Self { Self { kind: PathKind::Bytes, bytes: b.to_vec() } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IsAutoexecOptions {
    pub skip_overrides: bool, pub canonicalize: bool, pub strip_filename: bool,
}
pub const IS_AUTOEXEC_KEYWORDS: &[&str] = &["path", "skip_overrides", "canonicalize", "strip_filename"];
pub const IS_AUTOEXEC_DOC: &str = ".. function:: is_autoexec(path, *, skip_overrides=False, canonicalize=False, strip_filename=False)\n\n   Return false when a directory is excluded from running scripts automatically.\n";
pub const TEMPLATE_ESCAPE_DOC: &str = ".. function:: template_escape(path)\n\n   Escape ``{`` and ``}`` in a path, so they are not treated as path templates.\n";

/// `bpy_path_is_autoexec`: empty path is a ValueError; otherwise the
/// BKE trust-source decision (injected here as `decide`).
pub fn is_autoexec(path: &PathValue, options: IsAutoexecOptions,
                   decide: impl FnOnce(&[u8], IsAutoexecOptions) -> bool) -> Result<bool, String> {
    if path.bytes.is_empty() {
        return Err("is_autoexec: path must not be empty".into());
    }
    Ok(decide(&path.bytes, options))
}

/// `BKE_path_template_escape` core: double every brace.
pub fn escape_braces(path: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(path.len());
    for &b in path {
        if b == b'{' || b == b'}' { out.push(b); }
        out.push(b);
    }
    out
}

/// `bpy_path_template_escape`: unchanged size means nothing to escape and
/// the original object is returned as-is; otherwise a new value of the
/// same kind (str stays str, bytes stays bytes).
pub fn template_escape(path: &PathValue) -> PathValue {
    let escaped = escape_braces(&path.bytes);
    if escaped.len() == path.bytes.len() { return path.clone(); }
    PathValue { kind: path.kind, bytes: escaped }
}

pub const MODULE_NAME: &str = "_bpy_path";
pub const MODULE_SIZE: i32 = 0;
pub const METHODS: &[&str] = &["is_autoexec", "template_escape"];
/// Module attributes populated from the imb extension tables at init.
pub const EXTENSION_ATTRS: &[&str] = &["extensions_image", "extensions_movie", "extensions_audio"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathModule {
    pub name: &'static str, pub size: i32,
    pub extensions_image: Vec<String>, pub extensions_movie: Vec<String>,
    pub extensions_audio: Vec<String>,
}
/// `BPyInit__bpy_path`: create module, attach frozen extension sets.
pub fn init_bpy_path(image: &[&str], movie: &[&str], audio: &[&str]) -> PathModule {
    let owned = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
    PathModule { name: MODULE_NAME, size: MODULE_SIZE,
                 extensions_image: owned(image), extensions_movie: owned(movie),
                 extensions_audio: owned(audio) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn autoexec_empty_rejected() {
        assert!(is_autoexec(&PathValue::from_str(""), Default::default(), |_, _| true).is_err());
        assert!(is_autoexec(&PathValue::from_str("/tmp/"), Default::default(), |_, _| true).unwrap());
    }
    #[test] fn escape_preserves_kind_and_identity_when_clean() {
        let clean = PathValue::from_bytes(b"/tmp/plain");
        assert_eq!(template_escape(&clean), clean);
        let dirty = template_escape(&PathValue::from_str("/tmp/{frame}"));
        assert_eq!(dirty.kind, PathKind::Str);
        assert_eq!(dirty.bytes, b"/tmp/{{frame}}");
    }
    #[test] fn module_shape() {
        let m = init_bpy_path(&[".png"], &[".mp4"], &[".wav"]);
        assert_eq!(m.name, "_bpy_path"); assert_eq!(m.extensions_image, vec![".png"]);
    }
}

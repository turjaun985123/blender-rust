//! Conversion of upstream Blender file `source/blender/python/intern/bpy_library_write.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_library_write.cc";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BLO partial-write engine and path remapping";

pub const METHOD_NAME: &str = "write";
pub const WRITE_KEYWORDS: &[&str] = &[
    "filepath", "datablocks", "path_remap", "fake_user", "compress" ];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PathRemap { #[default] None, Relative, RelativeAll, Absolute }
impl PathRemap {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "NONE" => Some(Self::None),
            "RELATIVE" => Some(Self::Relative),
            "RELATIVE_ALL" => Some(Self::RelativeAll),
            "ABSOLUTE" => Some(Self::Absolute),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "NONE", Self::Relative => "RELATIVE",
            Self::RelativeAll => "RELATIVE_ALL", Self::Absolute => "ABSOLUTE",
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WriteOptions {
    pub path_remap: PathRemap,
    pub fake_user: bool,
    pub compress: bool,
}
/// Datablocks may be a set of IDs or a dict mapping ID -> extra data;
/// non-ID entries are a TypeError.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Datablocks {
    Set(Vec<String>),
    Dict(Vec<(String, bool)>), // (id name, is_id_type)
}
pub fn collect_datablocks(blocks: &Datablocks) -> Result<Vec<String>, String> {
    match blocks {
        Datablocks::Set(ids) => Ok(ids.clone()),
        Datablocks::Dict(entries) => {
            let mut out = Vec::new();
            for (name, is_id) in entries {
                if !is_id {
                    return Err(format!("Expected an ID type, not {}", name));
                }
                out.push(name.clone());
            }
            Ok(out)
        }
    }
}
/// Absolute-path resolution: blend-relative first, then cwd-relative.
pub fn resolve_filepath(was_blend_relative: bool, abs_from_blend: &str,
                        abs_from_cwd: &str) -> String {
    if was_blend_relative { abs_from_blend.to_string() } else { abs_from_cwd.to_string() }
}
/// Write outcome: failure without reports is a generic IOError.
pub fn write_result(success: bool, has_reports: bool) -> Result<(), String> {
    if success { Ok(()) }
    else if has_reports { Err(String::new()) }
    else { Err("Unknown error writing library data".to_string()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn write() {
        assert_eq!(PathRemap::from_str("RELATIVE_ALL"), Some(PathRemap::RelativeAll));
        assert_eq!(PathRemap::default(), PathRemap::None);
        assert!(collect_datablocks(&Datablocks::Dict(vec![("x".into(), false)])).is_err());
        assert!(write_result(false, false).is_err());
        assert!(write_result(true, false).is_ok());
    }
}

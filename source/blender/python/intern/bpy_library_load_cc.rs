//! Conversion of upstream Blender file `source/blender/python/intern/bpy_library_load.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_library_load.cc";
pub const ORIGINAL_LINES: u32 = 972;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); blendfile link/append engine, BLO handle and ID-type tables";

use std::collections::HashMap;
pub const TYPE_NAME: &str = "bpy_lib";
pub const LIBRARY_INFO_NAME: &str = "bpy_lib_library";
pub const LIBRARY_INFO_FIELDS: &[&str] = &["filepath", "is_archive"];
pub const METHODS: &[&str] = &["__enter__", "__exit__", "__dir__"];
pub const LOAD_KEYWORDS: &[&str] = &[
    "filepath", "link", "pack", "relative", "set_fake", "recursive",
    "allow_local_references", "reuse_local_id", "assets_only", "clear_asset_data",
    "create_liboverrides", "reuse_liboverrides", "create_liboverrides_runtime",
];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadOptions {
    pub link: bool, pub pack: bool, pub relative: bool, pub set_fake: bool,
    pub recursive: bool, pub allow_local_references: bool, pub reuse_local_id: bool,
    pub assets_only: bool, pub clear_asset_data: bool, pub create_liboverrides: bool,
    pub reuse_liboverrides: bool, pub create_liboverrides_runtime: bool,
}
/// Option compatibility validation, upstream messages and order.
pub fn validate_options(o: &LoadOptions) -> Result<(), String> {
    if o.link {
        if o.set_fake { return Err("`link` must be False if `set_fake` is True".into()); }
        if o.recursive { return Err("`link` must be False if `recursive` is True".into()); }
        if o.allow_local_references {
            return Err("`link` must be False if `allow_local_references` is True".into());
        }
        if o.reuse_local_id {
            return Err("`link` must be False if `reuse_local_id` is True".into());
        }
        if o.clear_asset_data {
            return Err("`link` must be False if `clear_asset_data` is True".into());
        }
    } else {
        if o.create_liboverrides {
            return Err("`link` is False but `create_liboverrides` is True".into());
        }
        if o.pack { return Err("`pack` must be False if `link` is False".into()); }
    }
    if o.create_liboverrides {
        if o.pack {
            return Err("`create_liboverrides` must be False if `pack` is True".into());
        }
    } else {
        if o.reuse_liboverrides {
            return Err("`create_liboverrides` is False but `reuse_liboverrides` is True".into());
        }
        if o.create_liboverrides_runtime {
            return Err("`create_liboverrides` is False but \
                        `create_liboverrides_runtime` is True".into());
        }
    }
    Ok(())
}
/// Bool/flag pairs OR-ed into the library flag word.
pub fn bool_flag_pair_as_flag(pairs: &[(bool, u32)]) -> u32 {
    pairs.iter().filter(|(v, _)| *v).fold(0, |acc, (_, f)| acc | f)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryInfo { pub filepath: String, pub is_archive: bool }
#[derive(Clone, Debug, Default)]
pub struct LibraryLoad {
    pub relpath: String,
    pub abspath: String,
    pub options: LoadOptions,
    pub entered: bool,
    pub is_source_dummy: bool,
    /// Per-ID-type name lists (input) / requested names (output).
    pub dict: HashMap<String, Vec<String>>,
    pub version: (i32, i32),
}
impl LibraryLoad {
    pub fn load(relpath: &str, abspath: &str, current_blend: &str,
                options: LoadOptions) -> Result<Self, String> {
        if abspath == current_blend {
            return Err("Cannot load from the current blend file.".to_string());
        }
        validate_options(&options)?;
        Ok(Self { relpath: relpath.to_string(), abspath: abspath.to_string(),
                  options, ..Default::default() })
    }
    /// `__enter__`: re-entering (or entering the source dummy) is an error;
    /// a failed open is an IOError naming the absolute path.
    pub fn enter(&mut self, opened: bool) -> Result<(), String> {
        if self.entered || self.is_source_dummy {
            return Err("This context manager cannot be entered".to_string());
        }
        if !opened {
            return Err(format!("load: {} failed to open blend file", self.abspath));
        }
        self.entered = true;
        Ok(())
    }
    /// `__exit__` mode selection: pack, append, or liboverride.
    pub fn exit_mode(&self) -> Result<&'static str, String> {
        if !self.entered {
            return Err("Context manager not entered".to_string());
        }
        Ok(if self.options.pack { "pack" }
           else if !self.options.link { "append" }
           else { "override" })
    }
    pub fn dir(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.dict.keys().cloned().collect();
        keys.sort();
        keys
    }
}
pub fn warn_missing_idname(path: &str, type_plural: &str, idname: &str) -> String {
    format!("load: '{}' does not contain {}[\"{}\"]", path, type_plural, idname)
}
pub fn warn_wrong_type(path: &str, type_name: &str) -> String {
    format!("load: '{}' expected a string type, not a {}", path, type_name)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn validation_and_lifecycle() {
        let bad = LoadOptions { link: true, set_fake: true, ..Default::default() };
        assert!(validate_options(&bad).is_err());
        let mut lib = LibraryLoad::load("a.blend", "/a.blend", "/cur.blend",
                                        LoadOptions::default()).unwrap();
        assert!(LibraryLoad::load("x", "/cur.blend", "/cur.blend",
                                  LoadOptions::default()).is_err());
        assert!(lib.exit_mode().is_err());
        lib.enter(true).unwrap();
        assert_eq!(lib.exit_mode().unwrap(), "append");
        assert!(lib.enter(true).is_err());
        assert_eq!(bool_flag_pair_as_flag(&[(true, 1), (false, 2), (true, 4)]), 5);
    }
}

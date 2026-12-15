//! Conversion of upstream Blender file `source/blender/python/intern/bpy_rna_anim.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_anim.cc";
pub const ORIGINAL_LINES: u32 = 764;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); ANIM keyframing/driver engine, RNA path resolution against live ID data";

use std::collections::BTreeSet;
pub const INSERTKEY_OPTIONS: &[&str] = &[
    "INSERTKEY_NEEDED", "INSERTKEY_VISUAL", "INSERTKEY_REPLACE",
    "INSERTKEY_AVAILABLE", "INSERTKEY_CYCLE_AWARE",
];
pub const KEYTYPES: &[&str] = &[
    "KEYFRAME", "BREAKDOWN", "MOVING_HOLD", "EXTREME", "JITTER", "GENERATED",
];
pub const KEYFRAME_KWARGS: &[&str] = &["data_path", "index", "frame", "group", "options", "keytype"];
pub const KEYFRAME_INSERT_DOC: &str = ".. method:: keyframe_insert(data_path, *, index=-1, frame=None, group=\"\", options=set(), keytype='KEYFRAME')\n\n   Insert a keyframe on the property given, adding fcurves and animation data when necessary.\n";
pub const KEYFRAME_DELETE_DOC: &str = ".. method:: keyframe_delete(data_path, *, index=-1, frame=None, group=\"\", options=set(), keytype='KEYFRAME')\n\n   Delete a keyframe from the property given.\n";
pub const DRIVER_ADD_DOC: &str = ".. method:: driver_add(path, index=-1)\n\n   Add a driver to the property given.\n";
pub const DRIVER_REMOVE_DOC: &str = ".. method:: driver_remove(path, index=-1)\n\n   Remove a driver from the property given.\n";

/// Stand-in RNA pointer/property facts the argument parser consults.
#[derive(Clone, Debug, Default)]
pub struct AnimTarget {
    pub has_data: bool, pub is_id_base: bool,
    pub owner_id: String, pub resolved_owner_id: String,
    pub property_found: bool, pub path_has_index: bool,
    pub animatable: bool, pub array_len: i32, // 0 = not an array
    pub path_from_id: Option<String>, pub struct_path_prefix: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedAnimArgs { pub path_full: String, pub index: i32 }

/// `pyrna_struct_anim_args_parse_ex` decision logic. With
/// `no_validate`, an unresolved property reports `Unresolved` so the
/// caller can fall back to an unvalidated path (driver_add behaviour).
#[derive(Clone, Debug, PartialEq)]
pub enum AnimParse { Ok(ParsedAnimArgs), Unresolved, Error(String) }

pub fn anim_args_parse_ex(t: &AnimTarget, prefix: &str, path: &str, mut index: i32,
                          no_validate: bool) -> AnimParse {
    if !t.has_data {
        return AnimParse::Error(format!("{prefix:.200} this struct has no data, cannot be animated"));
    }
    if t.is_id_base && t.property_found {
        if t.path_has_index {
            return AnimParse::Error(format!(
                "{prefix:.200} path includes index, must be a separate argument"));
        }
        if t.owner_id != t.resolved_owner_id {
            return AnimParse::Error(format!("{prefix:.200} path spans ID blocks"));
        }
    }
    if !t.property_found {
        if no_validate { return AnimParse::Unresolved; }
        return AnimParse::Error(format!("{prefix:.200} property \"{path}\" not found"));
    }
    if !no_validate {
        if !t.animatable {
            return AnimParse::Error(format!("{prefix:.200} property \"{path}\" not animatable"));
        }
        if t.array_len == 0 {
            if index == -1 { index = 0; }
            else {
                return AnimParse::Error(format!(
                    "{prefix:.200} index {index} was given while property \"{path}\" is not an array"));
            }
        } else if index < -1 || index >= t.array_len {
            return AnimParse::Error(format!(
                "{prefix:.200} index out of range \"{path}\", given {index}, array length is {}",
                t.array_len));
        }
    }
    let path_full = if t.is_id_base { path.to_owned() }
        else { match &t.path_from_id {
            Some(p) => p.clone(),
            None => return AnimParse::Error(format!(
                "{prefix:.200} could not make path to \"{path}\"")),
        } };
    AnimParse::Ok(ParsedAnimArgs { path_full, index })
}

/// `pyrna_struct_anim_args_parse_no_resolve`: join prefix and path,
/// bracket paths attach without a dot.
pub fn anim_args_parse_no_resolve(t: &AnimTarget, prefix: &str, path: &str,
                                  struct_id: &str) -> Result<String, String> {
    if t.is_id_base { return Ok(path.to_owned()); }
    let Some(base) = &t.struct_path_prefix else {
        return Err(format!("{prefix:.200} could not make path for type {struct_id}"));
    };
    if path.starts_with('[') { Ok(format!("{base}{path}")) }
    else { Ok(format!("{base}.{path}")) }
}

/// Fallback used where unresolved paths are tolerated.
pub fn anim_args_parse_fallback(t: &AnimTarget, prefix: &str, path: &str, index: i32,
                                struct_id: &str) -> Result<ParsedAnimArgs, String> {
    match anim_args_parse_ex(t, prefix, path, index, true) {
        AnimParse::Ok(p) => Ok(p),
        AnimParse::Error(e) => Err(e),
        AnimParse::Unresolved => Ok(ParsedAnimArgs {
            path_full: anim_args_parse_no_resolve(t, prefix, path, struct_id)?, index }),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyframeArgs {
    pub path_full: String, pub index: i32, pub frame: f32,
    pub group: String, pub options: BTreeSet<String>, pub keytype: String,
}

/// `pyrna_struct_keyframe_parse`: validate option/keytype enums, resolve
/// the path, default frame to the scene's current frame. The internal
/// INSERTKEY_NO_USERPREF flag is always added upstream.
pub fn keyframe_parse(t: &AnimTarget, prefix: &str, path: &str, index: i32,
                      frame: Option<f32>, current_frame: f32, group: &str,
                      options: &BTreeSet<String>, keytype: Option<&str>)
    -> Result<KeyframeArgs, String> {
    for opt in options {
        if !INSERTKEY_OPTIONS.contains(&opt.as_str()) {
            return Err(format!("{prefix} invalid option '{opt}'"));
        }
    }
    let mut options = options.clone();
    options.insert("INSERTKEY_NO_USERPREF".into());
    let keytype = keytype.unwrap_or("KEYFRAME");
    if !KEYTYPES.contains(&keytype) {
        return Err(format!("{prefix} invalid keytype '{keytype}'"));
    }
    match anim_args_parse_ex(t, prefix, path, index, false) {
        AnimParse::Ok(p) => Ok(KeyframeArgs {
            path_full: p.path_full, index: p.index,
            frame: frame.unwrap_or(current_frame), group: group.to_owned(),
            options, keytype: keytype.to_owned() }),
        AnimParse::Error(e) => Err(e),
        AnimParse::Unresolved => Err(format!("{prefix} property \"{path}\" not found")),
    }
}

/// Insert/delete/driver entry points: parse, then hand to the engine
/// callback; its boolean is the Python return value.
pub fn keyframe_insert(t: &AnimTarget, args: &KeyframeArgs,
                       engine: impl FnOnce(&KeyframeArgs) -> bool) -> bool {
    let _ = t; engine(args)
}
pub fn keyframe_delete(t: &AnimTarget, args: &KeyframeArgs,
                       engine: impl FnOnce(&KeyframeArgs) -> bool) -> bool {
    let _ = t; engine(args)
}
pub fn driver_add(t: &AnimTarget, path: &str, index: i32, struct_id: &str,
                  engine: impl FnOnce(&ParsedAnimArgs) -> Result<String, String>)
    -> Result<String, String> {
    let parsed = anim_args_parse_fallback(t, "driver_add():", path, index, struct_id)?;
    engine(&parsed)
}
pub fn driver_remove(t: &AnimTarget, path: &str, index: i32, struct_id: &str,
                     engine: impl FnOnce(&ParsedAnimArgs) -> bool) -> Result<bool, String> {
    let parsed = anim_args_parse_fallback(t, "driver_remove():", path, index, struct_id)?;
    Ok(engine(&parsed))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target() -> AnimTarget {
        AnimTarget { has_data: true, is_id_base: true, owner_id: "Ob".into(),
                     resolved_owner_id: "Ob".into(), property_found: true,
                     animatable: true, array_len: 3, ..Default::default() }
    }
    #[test] fn index_rules() {
        assert_eq!(anim_args_parse_ex(&target(), "x():", "location", -1, false),
                   AnimParse::Ok(ParsedAnimArgs { path_full: "location".into(), index: -1 }));
        assert!(matches!(anim_args_parse_ex(&target(), "x():", "location", 3, false),
                         AnimParse::Error(_)));
        let mut scalar = target(); scalar.array_len = 0;
        assert!(matches!(anim_args_parse_ex(&scalar, "x():", "hide", 0, false),
                         AnimParse::Error(_)));
        assert!(matches!(anim_args_parse_ex(&scalar, "x():", "hide", -1, false),
                         AnimParse::Ok(ParsedAnimArgs { index: 0, .. })));
    }
    #[test] fn keyframe_defaults_and_enums() {
        let args = keyframe_parse(&target(), "keyframe_insert():", "location", -1,
                                  None, 12.0, "", &BTreeSet::new(), None).unwrap();
        assert_eq!(args.frame, 12.0); assert_eq!(args.keytype, "KEYFRAME");
        assert!(args.options.contains("INSERTKEY_NO_USERPREF"));
        assert!(keyframe_parse(&target(), "k():", "location", -1, None, 1.0, "",
                               &BTreeSet::from(["NOPE".into()]), None).is_err());
    }
    #[test] fn unresolved_fallback_joins_path() {
        let mut t = target(); t.is_id_base = false; t.property_found = false;
        t.struct_path_prefix = Some("pose.bones[\"Root\"]".into());
        let p = anim_args_parse_fallback(&t, "driver_add():", "[\"custom\"]", -1, "PoseBone").unwrap();
        assert_eq!(p.path_full, "pose.bones[\"Root\"][\"custom\"]");
    }
}

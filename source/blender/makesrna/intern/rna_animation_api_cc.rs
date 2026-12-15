//! Animation API functions: KeyingSet.refresh, AnimData NLA tweak time
//! conversion and fix_paths_rename_all, with their RNA definitions.
//! Context validation and NLA remapping are modelled over stand-ins;
//! path renaming implements the infix substitution over F-Curve paths.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_animation_api.cc";
pub const ORIGINAL_LINES: usize = 131;
pub const STATUS: &str = "written-partial: real validate_keyingset context walk and BKE_nla_tweakedit_remap strip evaluation need animrig/NLA runtime";

/// DNA_scene_types.h frame bounds; DNA_ID.h name limit.
pub const MAXFRAME: i32 = 1_048_574;
pub const MINAFRAME: i32 = -1_048_574;
pub const MAX_IDPROP_NAME: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct ParamDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub maxlength: Option<usize>,
    pub required: bool,
    pub function_return: bool,
}
const fn param(identifier: &'static str, kind: &'static str, label: &'static str,
               description: &'static str) -> ParamDef {
    ParamDef { identifier, kind, label, description, range: None, step: None,
               maxlength: None, required: false, function_return: false }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub description: &'static str,
    pub use_context: bool,
    pub use_reports: bool,
    pub use_main: bool,
    pub use_self_id: bool,
    pub params: Vec<ParamDef>,
}

pub fn rna_api_keyingset() -> Vec<FunctionDef> {
    vec![FunctionDef {
        identifier: "refresh",
        description: "Refresh Keying Set to ensure that it is valid for the current context (call before each use of one)",
        use_context: true, use_reports: true, use_main: false, use_self_id: false,
        params: vec![],
    }]
}

pub fn rna_api_animdata() -> Vec<FunctionDef> {
    let mut frame = param("frame", "float", "", "Input time");
    frame.range = Some((MINAFRAME as f64, MAXFRAME as f64));
    frame.step = Some(1.0);
    frame.required = true;
    let invert = param("invert", "bool", "Invert", "Convert scene time to action time");
    let mut result = param("result", "float", "", "Converted time");
    result.range = Some((MINAFRAME as f64, MAXFRAME as f64));
    result.step = Some(1.0);
    result.function_return = true;
    let name_param = |id: &'static str, label: &'static str, desc: &'static str| {
        let mut p = param(id, "string", label, desc);
        p.maxlength = Some(MAX_IDPROP_NAME);
        p
    };
    vec![
        FunctionDef {
            identifier: "nla_tweak_strip_time_to_scene",
            description: "Convert a time value from the local time of the tweaked strip to scene time, exactly as done by built-in key editing tools. Returns the input time unchanged if not tweaking.",
            use_context: false, use_reports: false, use_main: false, use_self_id: false,
            params: vec![frame, invert, result],
        },
        FunctionDef {
            identifier: "fix_paths_rename_all",
            description: "Rename the property paths in the animation system, since properties are animated via string paths, it's needed to keep them valid after properties has been renamed",
            use_context: false, use_reports: false, use_main: true, use_self_id: true,
            params: vec![
                name_param("prefix", "Prefix", "Name prefix"),
                name_param("old_name", "Old Name", "Old name"),
                name_param("new_name", "New Name", "New name"),
            ],
        },
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifyKeyReturn { Success, InvalidContext, MissingTypeInfo, Other }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportList { pub errors: Vec<String> }

#[derive(Clone, Debug, PartialEq)]
pub struct KeyingSet {
    pub name: String,
    pub has_type_info: bool,
    pub is_builtin: bool,
    pub path_count: usize,
}

/// Refresh: validate against context; report the two named failures.
pub fn rna_keyingset_context_refresh(ks: &KeyingSet, context_valid: bool, reports: &mut ReportList) {
    let error = if !context_valid {
        ModifyKeyReturn::InvalidContext
    } else if ks.is_builtin && !ks.has_type_info {
        ModifyKeyReturn::MissingTypeInfo
    } else {
        ModifyKeyReturn::Success
    };
    match error {
        ModifyKeyReturn::Success | ModifyKeyReturn::Other => {}
        ModifyKeyReturn::InvalidContext => reports.errors.push("Invalid context for keying set".into()),
        ModifyKeyReturn::MissingTypeInfo => reports.errors.push(
            "Incomplete built-in keying set, appears to be missing type info".into()),
    }
}

/// NLA tweak strip time mapping: strip-local <-> scene time via the strip's
/// scene start, action start and scale; identity when not tweaking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimData {
    pub tweak_strip: Option<TweakStrip>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TweakStrip {
    pub scene_start: f32,
    pub action_start: f32,
    pub scale: f32,
    pub repeat: f32,
}

pub fn rna_animdata_nla_tweak_strip_time_to_scene(adt: &AnimData, frame: f32, invert: bool) -> f32 {
    let Some(strip) = adt.tweak_strip else { return frame };
    if strip.scale == 0.0 { return frame; }
    if invert {
        // Scene -> action (unmap).
        strip.action_start + (frame - strip.scene_start) / strip.scale
    } else {
        strip.scene_start + (frame - strip.action_start) * strip.scale
    }
}

/// RNA_path_name_to_infix equivalent: quote a name for embedding in a path.
pub fn path_name_to_infix(name: &str) -> String {
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    format!("[\"{escaped}\"]")
}

/// Rename `prefix + infix(old)` to `prefix + infix(new)` in every path.
pub fn rna_id_animdata_fix_paths_rename_all(
    paths: &mut [String], prefix: &str, old_name: &str, new_name: &str,
) -> usize {
    let old = format!("{prefix}{}", path_name_to_infix(old_name));
    let new = format!("{prefix}{}", path_name_to_infix(new_name));
    let mut changed = 0;
    for path in paths.iter_mut() {
        if path.contains(&old) {
            *path = path.replace(&old, &new);
            changed += 1;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn api_shape() {
        assert_eq!(rna_api_keyingset()[0].identifier, "refresh");
        let api = rna_api_animdata();
        assert_eq!(api.len(), 2);
        assert_eq!(api[0].params[0].range, Some((MINAFRAME as f64, MAXFRAME as f64)));
        assert!(api[0].params[2].function_return);
        assert_eq!(api[1].params[1].maxlength, Some(MAX_IDPROP_NAME));
        assert!(api[1].use_main && api[1].use_self_id);
    }
    #[test]
    fn refresh_reports() {
        let mut rep = ReportList::default();
        let ks = KeyingSet { name: "Loc".into(), has_type_info: false, is_builtin: true, path_count: 0 };
        rna_keyingset_context_refresh(&ks, false, &mut rep);
        rna_keyingset_context_refresh(&ks, true, &mut rep);
        assert_eq!(rep.errors.len(), 2);
        let ok = KeyingSet { has_type_info: true, ..ks };
        rna_keyingset_context_refresh(&ok, true, &mut rep);
        assert_eq!(rep.errors.len(), 2);
    }
    #[test]
    fn tweak_time_roundtrip_and_identity() {
        let adt = AnimData { tweak_strip: None };
        assert_eq!(rna_animdata_nla_tweak_strip_time_to_scene(&adt, 42.0, false), 42.0);
        let adt = AnimData { tweak_strip: Some(TweakStrip {
            scene_start: 100.0, action_start: 10.0, scale: 2.0, repeat: 1.0 }) };
        let scene = rna_animdata_nla_tweak_strip_time_to_scene(&adt, 20.0, false);
        assert_eq!(scene, 120.0);
        assert_eq!(rna_animdata_nla_tweak_strip_time_to_scene(&adt, scene, true), 20.0);
    }
    #[test]
    fn rename_paths() {
        let mut paths = vec![
            "pose.bones[\"Hand.L\"].location".to_string(),
            "pose.bones[\"Foot.L\"].location".to_string(),
        ];
        let n = rna_id_animdata_fix_paths_rename_all(&mut paths, "pose.bones", "Hand.L", "Hand.R");
        assert_eq!(n, 1);
        assert_eq!(paths[0], "pose.bones[\"Hand.R\"].location");
        assert_eq!(path_name_to_infix("a\"b"), "[\"a\\\"b\"]");
    }
}

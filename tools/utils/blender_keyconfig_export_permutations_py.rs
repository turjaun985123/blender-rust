//! Export permutations of key-maps with different preference settings
//! modified, to check a change for one configuration does not impact
//! others. Converted from upstream Blender
//! `tools/utils/blender_keyconfig_export_permutations.py`
//! (GPL-2.0-or-later). The `bpy` operators are recorded as actions,
//! not executed here.

pub const ORIGINAL_PATH: &str = "tools/utils/blender_keyconfig_export_permutations.py";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str =
    "written-partial: bpy preset activation/keyconfig export and RNA introspection recorded as actions/caller values, not executed";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub preset: String,
    pub output_dir: String,
    pub keymap_prefs: String,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            preset: "Blender".to_string(),
            output_dir: ".".to_string(),
            keymap_prefs: "select_mouse:rmb_action".to_string(),
        }
    }
}

/// Arguments after `--` when run inside Blender, else all arguments.
pub fn args_after_separator(argv: &[String]) -> Vec<String> {
    match argv.iter().position(|a| a == "--") {
        Some(index) => argv[index + 1..].to_vec(),
        None => Vec::new(),
    }
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--preset" => args.preset = value(&mut i)?,
            "--output-dir" => args.output_dir = value(&mut i)?,
            "--keymap-prefs" => args.keymap_prefs = value(&mut i)?,
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(args)
}

/// A preference value: enum identifier or boolean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefValue {
    Enum(String),
    Bool(bool),
}

impl PrefValue {
    pub fn as_filename_part(&self) -> String {
        match self {
            PrefValue::Enum(s) => s.clone(),
            PrefValue::Bool(b) => if *b { "True" } else { "False" }.to_string(),
        }
    }
}

fn permutations_impl(
    config: &[(String, Vec<PrefValue>)],
    permutation: &mut Vec<Option<(String, PrefValue)>>,
    index: usize,
    out: &mut Vec<Vec<(String, PrefValue)>>,
) {
    let (attr, values) = &config[index];
    for value in values {
        permutation[index] = Some((attr.clone(), value.clone()));
        if index + 1 == config.len() {
            out.push(permutation.iter().map(|p| p.clone().unwrap()).collect());
        } else {
            permutations_impl(config, permutation, index + 1, out);
        }
    }
    permutation[index] = None;
}

/// All combinations of attribute values, in original order. Empty
/// config yields no permutations.
pub fn permutations_from_attrs(
    config: &[(String, Vec<PrefValue>)],
) -> Vec<Vec<(String, PrefValue)>> {
    if config.is_empty() {
        return Vec::new();
    }
    let mut permutation: Vec<Option<(String, PrefValue)>> = vec![None; config.len()];
    let mut out = Vec::new();
    permutations_impl(config, &mut permutation, 0, &mut out);
    debug_assert!(permutation.iter().all(|p| p.is_none()));
    out
}

/// Percent-encode with no safe characters beyond unreserved
/// (urllib.parse.quote with safe=""; note quote always keeps `_.-~`).
pub fn quote_all(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Filename for one permutation, e.g.
/// `Blender_select_mouse-LEFT.rmb_action-TWEAK`.
pub fn permutation_as_filename(preset: &str, values: &[(String, PrefValue)]) -> String {
    if values.is_empty() {
        return quote_all(preset);
    }
    let joined = values
        .iter()
        .map(|(key, value)| format!("{key}-{}", value.as_filename_part()))
        .collect::<Vec<_>>()
        .join(".");
    quote_all(&format!("{preset}_{joined}"))
}

/// Property kinds the original handled via RNA introspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropDef {
    Enum(Vec<String>),
    Boolean,
    Other(String),
}

/// Build the permutation config from `attr:attr` preferences and a
/// caller-supplied property lookup. Errors mirror the original:
/// missing attribute, unhandled property type.
pub fn config_from_prefs<F>(keymap_prefs: &str, lookup: F) -> Result<Vec<(String, Vec<PrefValue>)>, String>
where
    F: Fn(&str) -> Option<PropDef>,
{
    let mut config = Vec::new();
    if keymap_prefs.is_empty() {
        return Ok(config);
    }
    for attr in keymap_prefs.split(':') {
        let prop = lookup(attr)
            .ok_or_else(|| format!("KeyMap preferences does not have attribute: {attr}"))?;
        let values = match prop {
            PropDef::Enum(items) => items.into_iter().map(PrefValue::Enum).collect(),
            PropDef::Boolean => vec![PrefValue::Bool(true), PrefValue::Bool(false)],
            PropDef::Other(kind) => return Err(format!("Unhandled attribute type {kind}")),
        };
        config.push((attr.to_string(), values));
    }
    Ok(config)
}

/// Recorded bpy/filesystem actions for one permutation export.
pub fn export_actions(
    output_dir: &str,
    preset: &str,
    preset_filepath: &str,
    permutation: &[(String, PrefValue)],
) -> Vec<String> {
    let mut actions = vec![format!(
        "bpy.ops.preferences.keyconfig_activate(filepath={preset_filepath:?})"
    )];
    for (attr, value) in permutation {
        actions.push(format!(
            "setattr(km_prefs, {attr:?}, {:?})",
            value.as_filename_part()
        ));
    }
    actions.push(format!(
        "bpy.ops.preferences.keyconfig_activate(filepath={preset_filepath:?})"
    ));
    let filepath = format!(
        "{output_dir}/{}.py",
        permutation_as_filename(preset, permutation)
    );
    actions.push(format!("print: Writing: {filepath}"));
    actions.push(format!(
        "bpy.ops.preferences.keyconfig_export(filepath={filepath:?}, all=True)"
    ));
    actions
}

/// Setup actions: create output dir, find + activate the preset.
pub fn setup_actions(output_dir: &str, preset: &str) -> Vec<String> {
    vec![
        format!("os.makedirs({output_dir:?}, exist_ok=True)"),
        format!("bpy.utils.preset_find({preset:?}, preset_path=\"keyconfig\")"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permutations_order() {
        let config = vec![
            (
                "select_mouse".to_string(),
                vec![PrefValue::Enum("LEFT".into()), PrefValue::Enum("RIGHT".into())],
            ),
            (
                "rmb_action".to_string(),
                vec![
                    PrefValue::Enum("TWEAK".into()),
                    PrefValue::Enum("FALLBACK_TOOL".into()),
                ],
            ),
        ];
        let perms = permutations_from_attrs(&config);
        assert_eq!(perms.len(), 4);
        assert_eq!(
            permutation_as_filename("Blender", &perms[0]),
            "Blender_select_mouse-LEFT.rmb_action-TWEAK"
        );
        assert_eq!(permutation_as_filename("Blender", &[]), "Blender");
        assert!(permutations_from_attrs(&[]).is_empty());
    }

    #[test]
    fn config_errors() {
        assert!(config_from_prefs("nope", |_| None).is_err());
        let config = config_from_prefs("flag", |_| Some(PropDef::Boolean)).unwrap();
        assert_eq!(config[0].1.len(), 2);
    }
}

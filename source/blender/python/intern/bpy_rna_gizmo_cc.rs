//! Rust port of `source/blender/python/intern/bpy_rna_gizmo.cc`.
//!
//! Gizmo target-property Python callbacks: `target_set_handler(target,
//! get, set, range=None)` binds callables into get/set/range slots;
//! `target_get_value`, `target_set_value` and `target_get_range` drive a
//! target property directly. Only float properties (scalar or array) are
//! supported; anything else is the original "Not yet supported type".
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 718;
pub const STATUS: &str = "written-partial";
// Omitted: CPython callable invocation under the GIL and wmGizmo storage
// (C-API runtime / window manager); slot validation and value conversion
// ported, callbacks as boxed closures.

/// Callback slot indices, verified against the original enum.
pub const BPY_GIZMO_FN_SLOT_GET: usize = 0;
pub const BPY_GIZMO_FN_SLOT_SET: usize = 1;
pub const BPY_GIZMO_FN_SLOT_RANGE_GET: usize = 2;
pub const BPY_GIZMO_FN_SLOT_LEN: usize = BPY_GIZMO_FN_SLOT_RANGE_GET + 1;
/// Keyword order of target_set_handler; slots start at index 2.
pub const TARGET_SET_HANDLER_KEYWORDS: [&str; 5] = ["self", "target", "get", "set", "range"];
pub const GIZMO_METHODS: [(&str, &str); 4] = [
    ("target_set_handler", "METH_VARARGS|METH_KEYWORDS"),
    ("target_get_value", "METH_VARARGS|METH_KEYWORDS"),
    ("target_set_value", "METH_VARARGS|METH_KEYWORDS"),
    ("target_get_range", "METH_VARARGS|METH_KEYWORDS"),
];

/// A gizmo target property definition (float only upstream).
#[derive(Clone, Debug, PartialEq)]
pub struct GizmoTargetType {
    pub idname: String,
    pub is_float: bool,
    pub array_length: usize, // 1 = scalar
}

/// Parse/validate a target name against a gizmo's target types; the
/// "ensure valid" variant also requires the property to be initialized.
pub fn parse_target<'a>(types: &'a [GizmoTargetType], target: Option<&str>,
                        initialized: &[&str], ensure_valid: bool,
                        gizmo_idname: &str) -> Result<&'a GizmoTargetType, String> {
    let Some(target) = target else {
        return Err("expected a string (got NoneType)".to_string());
    };
    let Some(found) = types.iter().find(|t| t.idname == target) else {
        return Err(format!("Gizmo target property '{gizmo_idname}.{target}' not found!"));
    };
    if ensure_valid && !initialized.contains(&target) {
        return Err(format!(
            "Gizmo target property '{gizmo_idname}.{target}' has not been initialized, \
             call target_set_prop() first!"));
    }
    Ok(found)
}

pub type GetFn = Box<dyn Fn() -> Result<Vec<f64>, String>>;
pub type SetFn = Box<dyn Fn(&[f64]) -> Result<(), String>>;
pub type RangeFn = Box<dyn Fn() -> Result<(f64, f64), String>>;

/// Handler user-data: the three callback slots.
pub struct GizmoHandler {
    pub slots: [Option<usize>; BPY_GIZMO_FN_SLOT_LEN], // callable ids, for validation
    pub get: Option<GetFn>,
    pub set: Option<SetFn>,
    pub range: Option<RangeFn>,
}

/// Validate handler arguments exactly as upstream: get/set are required
/// and must be callable; range may be None but must be callable if given.
/// `args[i]` is Some(callable_id) / Some(non-callable marker via Err) /
/// None for missing-or-None.
pub fn validate_handler_args(args: [Option<Result<u64, &'static str>>; BPY_GIZMO_FN_SLOT_LEN])
    -> Result<[Option<u64>; BPY_GIZMO_FN_SLOT_LEN], String> {
    let slots_required = 2;
    let slots_start = 2;
    let mut out = [None; BPY_GIZMO_FN_SLOT_LEN];
    for (i, arg) in args.into_iter().enumerate() {
        match arg {
            None => {
                if i < slots_required {
                    return Err(format!("Argument '{}' not given",
                                       TARGET_SET_HANDLER_KEYWORDS[slots_start + i]));
                }
            }
            Some(Err(_)) => {
                return Err(format!("Argument '{}' not callable",
                                   TARGET_SET_HANDLER_KEYWORDS[slots_start + i]));
            }
            Some(Ok(id)) => out[i] = Some(id),
        }
    }
    Ok(out)
}

impl GizmoHandler {
    /// Get callback: scalar float or float array of `array_length`.
    pub fn call_get(&self, target: &GizmoTargetType) -> Result<Vec<f64>, String> {
        if !target.is_float {
            return Err("Gizmo get callback: internal error, unsupported type".to_string());
        }
        let values = self.get.as_ref().ok_or("no get callback")()?;
        if values.len() != target.array_length {
            return Err(format!("Gizmo get callback: expected {} values, got {}",
                               target.array_length, values.len()));
        }
        Ok(values)
    }
    /// Set callback receives the value tuple.
    pub fn call_set(&self, target: &GizmoTargetType, values: &[f64]) -> Result<(), String> {
        if !target.is_float { return Err("Not yet supported type".to_string()); }
        self.set.as_ref().ok_or("no set callback")?(values)
    }
    /// Range callback must return a tuple of size 2.
    pub fn call_range(&self) -> Result<Option<(f64, f64)>, String> {
        match &self.range {
            None => Ok(None),
            Some(f) => f().map(Some),
        }
    }
}

/// Parse a range result: tuple of exactly 2 numbers.
pub fn parse_range_result(values: Option<&[f64]>, type_name: &str) -> Result<(f64, f64), String> {
    let Some(values) = values else {
        return Err(format!("Expected a tuple, not {type_name}"));
    };
    if values.len() != 2 {
        return Err(format!("Expected a tuple of size 2, not {}", values.len()));
    }
    Ok((values[0], values[1]))
}

/// Direct value access used by target_get/set_value and target_get_range
/// over a stand-in property store.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoTargetStore {
    pub values: std::collections::BTreeMap<String, Vec<f64>>,
    pub ranges: std::collections::BTreeMap<String, (f64, f64)>,
}
impl GizmoTargetStore {
    pub fn target_get_value(&self, target: &GizmoTargetType) -> Result<Vec<f64>, String> {
        if !target.is_float { return Err("Not yet supported type".to_string()); }
        self.values.get(&target.idname).cloned()
            .ok_or_else(|| format!("Gizmo target property '{}' not initialized", target.idname))
    }
    pub fn target_set_value(&mut self, target: &GizmoTargetType, value: &[f64])
        -> Result<(), String> {
        if !target.is_float { return Err("Not yet supported type".to_string()); }
        if value.len() != target.array_length {
            return Err(format!("Gizmo target property array: expected {} values, got {}",
                               target.array_length, value.len()));
        }
        self.values.insert(target.idname.clone(), value.to_vec());
        Ok(())
    }
    pub fn target_get_range(&self, target: &GizmoTargetType) -> (f64, f64) {
        self.ranges.get(&target.idname).copied().unwrap_or((0.0, 1.0))
    }
}

/// `BPY_rna_gizmo_module`: register the four methods on the gizmo module.
pub fn bpy_rna_gizmo_module(methods: Option<&mut Vec<&'static str>>) -> bool {
    let Some(m) = methods else { return false };
    for (name, _) in GIZMO_METHODS { if !m.contains(&name) { m.push(name); } }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slots_validation_and_values() {
        assert_eq!(BPY_GIZMO_FN_SLOT_LEN, 3);
        assert!(validate_handler_args([None, Some(Ok(1)), None]).is_err());
        assert_eq!(validate_handler_args([Some(Ok(1)), Some(Err("int")), None]).unwrap_err(),
                   "Argument 'set' not callable");
        assert_eq!(validate_handler_args([Some(Ok(1)), Some(Ok(2)), None]).unwrap(),
                   [Some(1), Some(2), None]);
        let target = GizmoTargetType { idname: "offset".into(), is_float: true, array_length: 2 };
        let mut store = GizmoTargetStore::default();
        store.target_set_value(&target, &[1.0, 2.0]).unwrap();
        assert_eq!(store.target_get_value(&target).unwrap(), vec![1.0, 2.0]);
        assert!(store.target_set_value(&target, &[1.0]).is_err());
        assert_eq!(parse_range_result(Some(&[0.0, 1.0]), "tuple").unwrap(), (0.0, 1.0));
        assert!(parse_range_result(Some(&[0.0]), "tuple").is_err());
        let types = vec![target];
        assert!(parse_target(&types, Some("nope"), &[], false, "GIZMO").is_err());
        assert!(parse_target(&types, Some("offset"), &[], true, "GIZMO").is_err());
    }
}

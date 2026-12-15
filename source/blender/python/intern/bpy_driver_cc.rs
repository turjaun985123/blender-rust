//! Conversion of upstream Blender file `source/blender/python/intern/bpy_driver.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_driver.cc";
pub const ORIGINAL_LINES: u32 = 579;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); RNA driver variable resolution and expression evaluation";

use std::collections::HashMap;
pub const DRIVER_FILENAME: &str = "<bpy driver>";
/// Names imported into the driver dict: builtins, bpy, math (flattened),
/// mathutils.noise as `noise`, bl_math helpers.
pub const BL_MATH_NAMES: &[&str] = &["clamp", "lerp", "smoothstep"];
pub const SECURE_IDS: &[&str] = &[
    "all", "any", "len", "max", "min", "pow", "round", "sum",
    "bool", "float", "int", "clamp", "lerp", "smoothstep",
];
pub const NAMESPACE_KEYS: &[&str] = &["__builtins__", "bpy", "noise", "frame", "self", "depsgraph"];
#[derive(Clone, Debug, Default)]
pub struct DriverNamespace {
    pub created: bool,
    pub frame: f32,
    pub has_self: bool,
    pub has_depsgraph: bool,
    pub secure_ids: Vec<String>,
}
impl DriverNamespace {
    /// `bpy_pydriver_create_dict`: -1 when it already exists.
    pub fn create_dict(&mut self, math_names: &[&str]) -> i32 {
        if self.created { return -1; }
        self.created = true;
        self.frame = f32::MAX; // prev-state sentinel
        self.secure_ids = SECURE_IDS.iter().map(|s| s.to_string()).collect();
        // All math functions join the secure ids (underscore names skipped
        // upstream by the dict walk guard).
        for name in math_names {
            if !name.starts_with('_') { self.secure_ids.push(name.to_string()); }
        }
        0
    }
    pub fn update_frame(&mut self, eval_time: f32) -> bool {
        if self.frame != eval_time { self.frame = eval_time; true } else { false }
    }
    pub fn update_self(&mut self, use_self: bool) {
        self.has_self = use_self;
    }
    pub fn update_depsgraph(&mut self, present: bool) { self.has_depsgraph = present; }
    /// `BPY_driver_exit` / reset: dicts freed, prev-state reset.
    pub fn exit(&mut self) { *self = Self::default(); self.frame = f32::MAX; }
}
pub const FLAG_INVALID: u32 = 1 << 0;
pub const FLAG_RECOMPILE: u32 = 1 << 3;
pub const FLAG_RENAME_VAR: u32 = 1 << 4;
pub const FLAG_PYTHON_BLOCKED: u32 = 1 << 5;
pub const FLAG_USE_SELF: u32 = 1 << 6;
/// Variable value conversion: float/int/bool set curval directly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VarValue { Float(f64), Int(i64), Bool(bool), Other }
pub fn var_curval(value: VarValue, fallback: f32) -> f32 {
    match value {
        VarValue::Float(v) => v as f32,
        VarValue::Int(v) => v as f32,
        VarValue::Bool(v) => if v { 1.0 } else { 0.0 },
        VarValue::Other => fallback,
    }
}
/// `BPY_driver_exec` decision flow over stand-in records. Evaluation is
/// injected; blocked/insecure/empty expressions return 0.
#[derive(Clone, Debug, Default)]
pub struct DriverExec {
    pub expression: String,
    pub flag: u32,
    pub autoexec: bool,
    pub secure_test_passes: bool,
}
pub fn driver_exec(
    driver: &mut DriverExec,
    variables: &HashMap<String, f32>,
    evaluate: impl FnOnce(&str, &HashMap<String, f32>) -> Result<f64, String>,
) -> f32 {
    if driver.expression.is_empty() { return 0.0; }
    if !driver.autoexec && !driver.secure_test_passes {
        driver.flag |= FLAG_PYTHON_BLOCKED;
        return 0.0;
    }
    driver.flag &= !FLAG_PYTHON_BLOCKED;
    match evaluate(&driver.expression, variables) {
        Ok(result) => { driver.flag &= !FLAG_INVALID; result as f32 }
        Err(_) => { driver.flag |= FLAG_INVALID; 0.0 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn namespace_and_exec() {
        let mut ns = DriverNamespace::default();
        assert_eq!(ns.create_dict(&["sin", "_priv"]), 0);
        assert_eq!(ns.create_dict(&[]), -1);
        assert!(ns.secure_ids.iter().any(|s| s == "sin"));
        assert!(!ns.secure_ids.iter().any(|s| s == "_priv"));
        let mut d = DriverExec { expression: "x*2".into(), autoexec: true,
                                 secure_test_passes: false, flag: 0 };
        let vars = HashMap::from([("x".to_string(), 3.0f32)]);
        assert_eq!(driver_exec(&mut d, &vars, |_, v| Ok((v["x"] * 2.0) as f64)), 6.0);
        d.autoexec = false;
        assert_eq!(driver_exec(&mut d, &vars, |_, _| Ok(1.0)), 0.0);
        assert!(d.flag & FLAG_PYTHON_BLOCKED != 0);
    }
}

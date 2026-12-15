//! Conversion of upstream Blender file `source/blender/python/intern/bpy_operator_function.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_operator_function.cc";
pub const ORIGINAL_LINES: u32 = 860;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); WM poll/execute, depsgraph view-layer update, RNA property assignment from kwargs, doc generation from RNA";

use std::collections::BTreeSet;
/// `OP_MAX_TYPENAME` from DNA_windowmanager_types.h.
pub const OP_MAX_TYPENAME: usize = 64;
pub const TYPE_NAME: &str = "BPyOpFunction";
pub const DEFAULT_CONTEXT: &str = "EXEC_DEFAULT";

/// Execution contexts accepted as the first positional argument
/// (`rna_enum_operator_context_items` identifiers).
pub const OPERATOR_CONTEXTS: &[&str] = &[
    "INVOKE_DEFAULT", "INVOKE_REGION_WIN", "INVOKE_REGION_CHANNELS",
    "INVOKE_REGION_PREVIEW", "INVOKE_AREA", "INVOKE_SCREEN",
    "EXEC_DEFAULT", "EXEC_REGION_WIN", "EXEC_REGION_CHANNELS",
    "EXEC_REGION_PREVIEW", "EXEC_AREA", "EXEC_SCREEN",
];
/// Operator return flags returned to Python as a set of strings.
pub const OPERATOR_RETURN_FLAGS: &[&str] = &[
    "RUNNING_MODAL", "CANCELLED", "FINISHED", "PASS_THROUGH", "INTERFACE",
];

/// A callable operator: only its Blender id-name (e.g. `OBJECT_OT_select_all`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BPyOpFunction { pub idname: String }

/// One positional argument as Python would deliver it.
#[derive(Clone, Debug, PartialEq)]
pub enum PosArg { Str(String), Bool(bool), Int(i64), Other(String) }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpError {
    Value(String), Attribute(String), Type(String), Runtime(String), Key(String),
}
impl OpError {
    pub fn message(&self) -> &str {
        match self { Self::Value(s)|Self::Attribute(s)|Self::Type(s)|Self::Runtime(s)|Self::Key(s) => s }
    }
}

/// `bpy_op_parse_args`: optional context string, then optional undo bool/int.
/// The string must precede the boolean; at most those two arguments.
pub fn parse_args(args: &[PosArg], allow_undo: bool) -> Result<(String, bool), OpError> {
    let mut context = DEFAULT_CONTEXT.to_owned();
    let mut undo = false;
    let mut is_exec = false;
    let mut is_undo_set = false;
    for arg in args {
        match arg {
            PosArg::Str(s) if !is_exec => {
                if is_undo_set {
                    return Err(OpError::Value("string arg must come before the boolean".into()));
                }
                context = s.clone(); is_exec = true;
            }
            PosArg::Bool(b) if allow_undo && !is_undo_set => { undo = *b; is_undo_set = true; }
            PosArg::Int(i) if allow_undo && !is_undo_set => { undo = *i != 0; is_undo_set = true; }
            _ => return Err(OpError::Value("1-2 args execution context is supported".into())),
        }
    }
    Ok((context, undo))
}

/// `WM_operator_py_idname`: `OBJECT_OT_select_all` -> `object.select_all`.
pub fn opname_as_py(opname: &str) -> String {
    match opname.split_once("_OT_") {
        Some((module, func)) => format!("{}.{}", module.to_ascii_lowercase(), func),
        None => opname.to_ascii_lowercase(),
    }
}

pub fn validate_context(opname: &str, context: &str, what: &str) -> Result<(), OpError> {
    if OPERATOR_CONTEXTS.contains(&context) { return Ok(()); }
    Err(OpError::Type(format!(
        "Calling operator \"bpy.ops.{}.{}\" error, expected a string enum in ({})",
        opname_as_py(opname), what, OPERATOR_CONTEXTS.join(", "))))
}

/// Stand-in operator registry + context for poll/call.
#[derive(Clone, Debug, Default)]
pub struct OperatorRegistry {
    pub known: BTreeSet<String>,
    pub poll_ok: BTreeSet<String>,
    pub bl_options: std::collections::BTreeMap<String, BTreeSet<String>>,
    pub has_context: bool,
}
impl OperatorRegistry {
    fn require(&self, opname: &str, verb: &str) -> Result<(), OpError> {
        if !self.has_context {
            return Err(OpError::Runtime(format!("Context is None, cannot {verb} any operators")));
        }
        if !self.known.contains(opname) {
            return Err(OpError::Attribute(format!(
                "{} operator \"bpy.ops.{}\" error, could not be found",
                if verb == "poll" { "Polling" } else { "Calling" }, opname_as_py(opname))));
        }
        Ok(())
    }
}

impl BPyOpFunction {
    /// `bpy_op_fn_poll_impl`.
    pub fn poll(&self, reg: &OperatorRegistry, args: &[PosArg]) -> Result<bool, OpError> {
        let (context, _) = parse_args(args, false)?;
        reg.require(&self.idname, "poll")?;
        validate_context(&self.idname, &context, "poll")?;
        Ok(reg.poll_ok.contains(&self.idname))
    }
    /// Call: keyword keys must be strings (tp_call does not enforce it),
    /// positional args parsed, executor returns return-flag names.
    /// View-layer updates before/after (after only on FINISHED with the
    /// window manager unchanged) are reported via `updates` count.
    pub fn call(&self, reg: &OperatorRegistry, args: &[PosArg],
                kwargs: &[(PosArg, String)],
                exec: impl FnOnce(&str, bool, &[(String, String)]) -> Result<BTreeSet<String>, OpError>,
                wm_unchanged: bool, updates: &mut u32) -> Result<BTreeSet<String>, OpError> {
        if !reg.has_context {
            return Err(OpError::Runtime("Context is None, cannot call an operator".into()));
        }
        let mut kw: Vec<(String, String)> = Vec::new();
        for (k, v) in kwargs {
            match k { PosArg::Str(s) => kw.push((s.clone(), v.clone())),
                      _ => return Err(OpError::Type("keywords must be strings".into())) }
        }
        let (context, undo) = parse_args(args, true)?;
        reg.require(&self.idname, "call")?;
        validate_context(&self.idname, &context, "")?;
        *updates += 1; // pre-call view-layer update
        let result = exec(&context, undo, &kw)?;
        if result.contains("FINISHED") && wm_unchanged { *updates += 1; }
        Ok(result)
    }
    /// `bpy_op_fn_str`: `bpy.ops.<module>.<func>()` style via as-string impl.
    pub fn as_string(&self, reg: &OperatorRegistry, kwargs: &[(String, String)],
                     render: impl FnOnce(&str, &[(String, String)], bool, bool) -> String)
                     -> Result<String, OpError> {
        if !reg.has_context {
            return Err(OpError::Runtime(
                "Context is None, cannot get the string representation of this object.".into()));
        }
        if !reg.known.contains(&self.idname) {
            return Err(OpError::Attribute(format!(
                "_bpy.ops.as_string: operator \"{:.200}\" could not be found", self.idname)));
        }
        Ok(render(&self.idname, kwargs, true, true))
    }
    pub fn get_rna_type(&self, reg: &OperatorRegistry) -> Result<String, OpError> {
        if reg.known.contains(&self.idname) { Ok(self.idname.clone()) }
        else { Err(OpError::Key(format!("get_rna_type(\"{}\") not found", self.idname))) }
    }
    pub fn bl_options(&self, reg: &OperatorRegistry) -> BTreeSet<String> {
        reg.bl_options.get(&self.idname).cloned().unwrap_or_default()
    }
    pub fn idname(&self) -> &str { &self.idname }
    pub fn idname_py(&self) -> String { opname_as_py(&self.idname) }
    /// `bpy_op_fn_repr` shape: `<built-in function bpy.ops.object.select_all>`.
    pub fn repr(&self) -> String { format!("<built-in function bpy.ops.{}>", self.idname_py()) }
}

/// Module-level `get_rna_type(value)`: value must be a string id-name.
pub fn pyop_getrna_type(reg: &OperatorRegistry, value: &PosArg) -> Result<String, OpError> {
    match value {
        PosArg::Str(s) => BPyOpFunction { idname: s.clone() }.get_rna_type(reg),
        _ => Err(OpError::Type("expected a string".into())),
    }
}

/// `pyop_create_function(module, operator)`: upper-cases the module, joins
/// with `_OT_`, rejecting names that would overflow OP_MAX_TYPENAME
/// (module + 4 + operator + NUL must fit).
pub fn pyop_create_function(module: &str, operator: &str) -> Result<BPyOpFunction, OpError> {
    if module.len() + 4 + operator.len() + 1 > OP_MAX_TYPENAME {
        return Err(OpError::Value(format!("Operator name too long: {module}.{operator}")));
    }
    Ok(BPyOpFunction { idname: format!("{}_OT_{}", module.to_ascii_uppercase(), operator) })
}

/// Method/getset tables of the type, upstream order.
pub const METHODS: &[&str] = &["poll", "get_rna_type", "idname", "idname_py"];
pub const GETSETTERS: &[&str] = &["bl_options", "__doc__"];
pub const POLL_DOC: &str = ".. method:: poll(context='EXEC_DEFAULT', /)\n\nTest if the operator can be executed in the current context.\n";
pub const CALL_DOC: &str = "BPyOpFunction(context='EXEC_DEFAULT', undo=False, **kwargs)\n\n   Execute the operator with the given parameters.\n";

/// `BPyOpFunction_InitTypes`: 0 on success, -1 on failure (type-ready step).
pub fn init_types(type_ready: impl FnOnce() -> bool) -> i32 { if type_ready() { 0 } else { -1 } }

#[cfg(test)]
mod tests {
    use super::*;
    fn reg() -> OperatorRegistry {
        let mut r = OperatorRegistry { has_context: true, ..Default::default() };
        r.known.insert("OBJECT_OT_select_all".into());
        r.poll_ok.insert("OBJECT_OT_select_all".into()); r
    }
    #[test] fn create_and_names() {
        let f = pyop_create_function("object", "select_all").unwrap();
        assert_eq!(f.idname(), "OBJECT_OT_select_all");
        assert_eq!(f.idname_py(), "object.select_all");
        assert!(pyop_create_function(&"x".repeat(60), "y").is_err());
    }
    #[test] fn parse_arg_rules() {
        assert_eq!(parse_args(&[], true).unwrap(), ("EXEC_DEFAULT".into(), false));
        assert_eq!(parse_args(&[PosArg::Str("INVOKE_DEFAULT".into()), PosArg::Bool(true)], true).unwrap().1, true);
        assert!(parse_args(&[PosArg::Bool(true), PosArg::Str("EXEC_DEFAULT".into())], true).is_err());
        assert!(parse_args(&[PosArg::Bool(true)], false).is_err()); // poll: no undo
    }
    #[test] fn poll_and_call() {
        let f = pyop_create_function("object", "select_all").unwrap();
        assert!(f.poll(&reg(), &[]).unwrap());
        assert!(f.poll(&reg(), &[PosArg::Str("NOPE".into())]).is_err());
        let mut updates = 0;
        let r = f.call(&reg(), &[], &[(PosArg::Str("action".into()), "SELECT".into())],
                       |_, _, _| Ok(BTreeSet::from(["FINISHED".to_string()])), true, &mut updates).unwrap();
        assert!(r.contains("FINISHED")); assert_eq!(updates, 2);
    }
}

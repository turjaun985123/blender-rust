//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/symbol_template.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_template.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub const ERR_SYMBOL: &str = "ERROR_SYMBOL";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringPair {
    pub str: String,
    pub str_debug: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: &'static str,
    pub message: String,
}
impl Diagnostic {
    pub fn new(kind: &'static str, message: String) -> Self {
        Self { kind, message }
    }
}

/// Result with optional diagnostic (value is the error symbol on failure).
#[derive(Clone, Debug)]
pub struct DiagResult<T> {
    pub value: T,
    pub err: Option<Diagnostic>,
}

/// Template declaration stand-in.
#[derive(Clone, Debug, Default)]
pub struct TemplateDecl {
    pub is_class: bool,
    pub identifier: String,
    pub arguments: Vec<String>,
    pub function_arg_types: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SymbolTemplate<T: Clone> {
    pub decl: TemplateDecl,
    pub instances: HashMap<String, T>,
    pub temp_arg_index_in_fn_arg: Vec<i32>,
    /// Error instance returned on failed lookup.
    pub error_instance: T,
}
impl<T: Clone> SymbolTemplate<T> {
    pub fn new(decl: TemplateDecl, error_instance: T) -> Self {
        let mut template = Self {
            decl,
            instances: HashMap::new(),
            temp_arg_index_in_fn_arg: Vec::new(),
            error_instance,
        };
        template.compute_adl_indices();
        template
    }
    pub fn is_adl_possible(&self) -> bool {
        !self.temp_arg_index_in_fn_arg.is_empty()
    }
    fn compute_adl_indices(&mut self) {
        if self.decl.is_class || self.decl.arguments.is_empty() {
            return;
        }
        let mut indices = Vec::new();
        for tmp_arg in &self.decl.arguments {
            if let Some(id) = self.decl.function_arg_types.iter()
                .position(|t| t == tmp_arg) {
                indices.push(id as i32);
            }
        }
        if indices.len() != self.decl.arguments.len() {
            indices.clear();
        }
        self.temp_arg_index_in_fn_arg = indices;
    }

    /// Look up an instantiation by mangled argument string.
    /// Returns (instance, full debug id, diagnostic).
    pub fn lookup_inst(&self, mangled: &StringPair,
                       mangle_err: Option<Diagnostic>)
                       -> (T, String, Option<Diagnostic>) {
        let full_id = format!("{}<{}>", self.decl.identifier,
                              mangled.str_debug.get(2..).unwrap_or(""));
        let found = self.instances.get(&mangled.str);
        let mut err = mangle_err;
        if found.is_none() && err.is_none() {
            err = Some(Diagnostic::new(
                "TemplateMissingInstantiation", full_id.clone()));
        }
        match (found, err) {
            (Some(inst), None) => (inst.clone(), full_id, None),
            (_, err) => (self.error_instance.clone(), full_id, err),
        }
    }

    /// Argument-dependent lookup for function templates.
    pub fn lookup_adl(&self, arg_types: &[String])
                      -> DiagResult<T> {
        if self.decl.is_class {
            return DiagResult {
                value: self.error_instance.clone(),
                err: Some(Diagnostic::new(
                    "CompilerErrorADLOnTypesNotAllowed", String::new())),
            };
        }
        if !self.is_adl_possible() {
            return DiagResult {
                value: self.error_instance.clone(),
                err: Some(Diagnostic::new(
                    "TemplateMissingExplicitArguments", String::new())),
            };
        }
        let mangled = mangle_identifier_adl(self, arg_types);
        match self.instances.get(&mangled.str) {
            Some(inst) => DiagResult { value: inst.clone(), err: None },
            None => DiagResult {
                value: self.error_instance.clone(),
                err: Some(Diagnostic::new(
                    "TemplateMissingInstantiation",
                    format!("{}<{}>'", self.decl.identifier,
                            mangled.str_debug.get(2..).unwrap_or("")))),
            },
        }
    }
}

/// Mangle from function argument types via the ADL index map; missing
/// arguments mangle as the error symbol.
pub fn mangle_identifier_adl<T: Clone>(
    template: &SymbolTemplate<T>, arg_types: &[String],
) -> StringPair {
    let mut result = StringPair::default();
    for i in &template.temp_arg_index_in_fn_arg {
        let ty = arg_types.get(*i as usize)
            .map(|s| s.as_str()).unwrap_or(ERR_SYMBOL);
        result.str += &format!("T{ty}");
        result.str_debug += &format!(", {ty}");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_and_adl() {
        let decl = TemplateDecl {
            is_class: false,
            identifier: "foo".into(),
            arguments: vec!["T".into()],
            function_arg_types: vec!["T".into()],
        };
        let mut template = SymbolTemplate::new(decl, "ERROR_SYMBOL".to_string());
        template.instances.insert("Tfloat".into(), "foo<float>".into());
        let mangled = StringPair {
            str: "Tfloat".into(), str_debug: ", float".into(),
        };
        let (inst, full_id, err) = template.lookup_inst(&mangled, None);
        assert_eq!(inst, "foo<float>");
        assert_eq!(full_id, "foo<float>");
        assert!(err.is_none());
        let res = template.lookup_adl(&["float".to_string()]);
        assert_eq!(res.value, "foo<float>");
        let res = template.lookup_adl(&["int".to_string()]);
        assert_eq!(res.value, "ERROR_SYMBOL");
        assert_eq!(res.err.unwrap().kind, "TemplateMissingInstantiation");
    }
}

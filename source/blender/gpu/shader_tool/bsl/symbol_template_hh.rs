//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/symbol_template.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_template.hh";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Template declaration stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TemplateDecl {
    pub is_class: bool,
    pub identifier: String,
    /// Template parameter names in order.
    pub arguments: Vec<String>,
    /// For functions: parameter type identifiers in order.
    pub function_arg_types: Vec<String>,
}
impl TemplateDecl {
    pub fn id(&self) -> &str { &self.identifier }
}

/// Templated symbol storage: definition plus instances by mangled name.
/// `T` is the instance payload (class/function symbol stand-in).
#[derive(Clone, Debug)]
pub struct SymbolTemplate<T> {
    pub decl: TemplateDecl,
    pub instances: HashMap<String, T>,
    /// For argument-dependent lookup: template argument -> function
    /// argument index.
    pub temp_arg_index_in_fn_arg: Vec<i32>,
}
impl<T> SymbolTemplate<T> {
    pub fn new(decl: TemplateDecl) -> Self {
        let mut template = Self {
            decl,
            instances: HashMap::new(),
            temp_arg_index_in_fn_arg: Vec::new(),
        };
        template.compute_adl_indices();
        template
    }
    pub fn is_adl_possible(&self) -> bool {
        !self.temp_arg_index_in_fn_arg.is_empty()
    }
    pub fn id(&self) -> &str { self.decl.id() }

    /// Map each template argument to the function argument whose type it
    /// names; ADL is impossible unless every argument maps.
    fn compute_adl_indices(&mut self) {
        if self.decl.is_class {
            return;
        }
        if self.decl.arguments.is_empty() {
            return;
        }
        let mut indices = Vec::new();
        for tmp_arg in &self.decl.arguments {
            let mut arg_id = -1i32;
            for (id, arg_type) in self.decl.function_arg_types.iter().enumerate() {
                if tmp_arg == arg_type {
                    arg_id = id as i32;
                    break;
                }
            }
            if arg_id != -1 {
                indices.push(arg_id);
            }
        }
        if indices.len() != self.decl.arguments.len() {
            indices.clear(); // ADL not possible.
        }
        self.temp_arg_index_in_fn_arg = indices;
    }
}

pub type SymbolClassTemplate<T> = SymbolTemplate<T>;
pub type SymbolFunctionTemplate<T> = SymbolTemplate<T>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adl_indices() {
        let decl = TemplateDecl {
            is_class: false,
            identifier: "foo".into(),
            arguments: vec!["T".into()],
            function_arg_types: vec!["int".into(), "T".into()],
        };
        let template = SymbolTemplate::<()>::new(decl);
        assert_eq!(template.temp_arg_index_in_fn_arg, [1]);
        assert!(template.is_adl_possible());
        let decl = TemplateDecl {
            is_class: true,
            identifier: "Bar".into(),
            arguments: vec!["T".into()],
            function_arg_types: vec![],
        };
        assert!(!SymbolTemplate::<()>::new(decl).is_adl_possible());
    }
}

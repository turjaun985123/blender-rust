//! Private declarations of the shader dependency builder, including the printf format record.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_dependency_private.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";


use std::collections::HashSet;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltinBits(pub u64);
impl BuiltinBits {
    pub fn union(self, other: BuiltinBits) -> BuiltinBits { BuiltinBits(self.0 | other.0) }
    pub fn is_empty(&self) -> bool { self.0 == 0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgumentType { None, Str, Uint, Int, Float }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintfBlock { pub arg_type: ArgumentType, pub fmt: String }
impl Default for PrintfBlock {
    fn default() -> Self { Self { arg_type: ArgumentType::None, fmt: String::new() } }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintfFormat {
    pub format_blocks: Vec<PrintfBlock>,
    pub format_str: String,
}
impl PrintfFormat {
    pub fn argument_count(&self) -> usize {
        self.format_blocks.iter().filter(|b| b.arg_type != ArgumentType::None).count()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedVariable { pub ty: String, pub name: String }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeneratedSource { pub name: String, pub source: String }

/// The private interface surface, as a trait a dependency builder fulfils.
pub trait ShaderDependency {
    fn init(&mut self);
    fn exit(&mut self);
    fn get_builtins(&self, source_name: &str) -> BuiltinBits;
    fn get_shared_variables(&self, source_name: &str) -> &[SharedVariable];
    fn has_printf(&self) -> bool;
    fn force_gpu_print_injection(&self) -> bool;
    fn get_printf_format(&self, format_hash: u32) -> Option<&PrintfFormat>;
    fn get_resolved_source(&self, source_name: &str,
                           generated: &[GeneratedSource],
                           shader_name: &str) -> Vec<String>;
    fn get_source(&self, source_name: &str) -> Option<&str>;
    fn get_filename_from_source_string(&self, source: &str) -> Option<&str>;
}
/// Resolve generated sources first: a generated entry shadows a baked one
/// of the same name, which is how runtime-generated code is injected.
pub fn resolve_with_generated(baked: &[String], generated: &[GeneratedSource],
                              wanted: &str) -> Vec<String> {
    let generated_names: HashSet<&str> = generated.iter().map(|g| g.name.as_str()).collect();
    let mut out: Vec<String> = baked.iter()
        .filter(|n| !generated_names.contains(n.as_str())).cloned().collect();
    if generated_names.contains(wanted) && !out.iter().any(|n| n == wanted) {
        out.push(wanted.to_string());
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn printf_argument_count() {
        let f = PrintfFormat { format_str: "%d %s".into(), format_blocks: vec![
            PrintfBlock { arg_type: ArgumentType::Int, fmt: "%d".into() },
            PrintfBlock { arg_type: ArgumentType::None, fmt: " ".into() },
            PrintfBlock { arg_type: ArgumentType::Str, fmt: "%s".into() },
        ] };
        assert_eq!(f.argument_count(), 2);
    }
    #[test] fn generated_shadows_baked() {
        let baked = vec!["a".to_string(), "b".to_string()];
        let generated = vec![GeneratedSource { name: "b".into(), source: "x".into() }];
        assert_eq!(resolve_with_generated(&baked, &generated, "b"), vec!["a", "b"]);
    }
}


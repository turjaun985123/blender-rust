//! Declaration surface for the generator utilities: one function that
//! writes sorted, namespace-grouped struct forward declarations.
//! The implementation is duplicated locally so this file is self-contained.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/makesrna_utils.hh";
pub const ORIGINAL_LINES: usize = 20;
pub const STATUS: &str = "written";

/// Function-pointer shape of the declared utility.
pub type WriteStructForwardDeclarationsFn = fn(&mut String, Vec<&str>);

fn split_name(full_name: &str) -> (&str, &str) {
    match full_name.rfind("::") {
        Some(pos) => (&full_name[..pos], &full_name[pos + 2..]),
        None => ("", full_name),
    }
}

/// Write forward declarations for `structs` into `stream`, unscoped
/// structs first and namespaced ones grouped in namespace blocks.
pub fn rna_write_struct_forward_declarations(stream: &mut String, mut structs: Vec<&str>) {
    structs.sort_by(|a, b| {
        let (a_ns, a_name) = split_name(a);
        let (b_ns, b_name) = split_name(b);
        a_ns.cmp(b_ns).then_with(|| {
            a_name
                .bytes()
                .map(|c| c.to_ascii_lowercase())
                .cmp(b_name.bytes().map(|c| c.to_ascii_lowercase()))
        })
    });
    let mut last_namespace = "";
    for full_name in structs {
        let (namespace, name) = split_name(full_name);
        if namespace != last_namespace && !last_namespace.is_empty() {
            stream.push_str(&format!("}}; // namespace {last_namespace}\n"));
        }
        if namespace != last_namespace && !namespace.is_empty() {
            stream.push_str(&format!("namespace {namespace} {{\n"));
        }
        stream.push_str(&format!("struct {name};\n"));
        last_namespace = namespace;
    }
    if !last_namespace.is_empty() {
        stream.push_str(&format!("}}; // namespace {last_namespace}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declared_function_behaves() {
        let f: WriteStructForwardDeclarationsFn = rna_write_struct_forward_declarations;
        let mut out = String::new();
        f(&mut out, vec!["blender::Vector", "Scene"]);
        assert_eq!(
            out,
            "struct Scene;\nnamespace blender {\nstruct Vector;\n}; // namespace blender\n"
        );
    }
}

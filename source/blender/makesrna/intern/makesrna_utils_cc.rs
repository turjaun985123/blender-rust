//! Forward-declaration writer used by the generator: sorts struct names
//! (unscoped first, then by namespace, case-insensitive within a group)
//! and emits grouped `struct X;` lines with namespace wrappers.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/makesrna_utils.cc";
pub const ORIGINAL_LINES: usize = 68;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructSplitName<'a> {
    pub namespace_name: &'a str,
    pub struct_name: &'a str,
}

/// Split at the last `::`; no separator means an unscoped struct.
pub fn rna_split_namespace_struct_name(full_name: &str) -> StructSplitName<'_> {
    match full_name.rfind("::") {
        Some(pos) => StructSplitName {
            namespace_name: &full_name[..pos],
            struct_name: &full_name[pos + 2..],
        },
        None => StructSplitName { namespace_name: "", struct_name: full_name },
    }
}

fn ascii_case_insensitive_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes()
        .map(|c| c.to_ascii_lowercase())
        .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

/// Sort in place with the upstream ordering: namespace ascending (empty
/// namespace first, keeping unscoped structs ahead of namespaced ones),
/// then struct name case-insensitively. The sort is stable.
pub fn rna_sort_struct_names(structs: &mut Vec<&str>) {
    structs.sort_by(|a, b| {
        let a_split = rna_split_namespace_struct_name(a);
        let b_split = rna_split_namespace_struct_name(b);
        a_split
            .namespace_name
            .cmp(b_split.namespace_name)
            .then_with(|| ascii_case_insensitive_cmp(a_split.struct_name, b_split.struct_name))
    });
}

/// Render forward declarations into `stream`.
pub fn rna_write_struct_forward_declarations(stream: &mut String, mut structs: Vec<&str>) {
    rna_sort_struct_names(&mut structs);
    let mut last_namespace = "";
    for full_name in structs {
        let split = rna_split_namespace_struct_name(full_name);
        if split.namespace_name != last_namespace && !last_namespace.is_empty() {
            stream.push_str(&format!("}}; // namespace {last_namespace}\n"));
        }
        if split.namespace_name != last_namespace && !split.namespace_name.is_empty() {
            stream.push_str(&format!("namespace {} {{\n", split.namespace_name));
        }
        stream.push_str(&format!("struct {};\n", split.struct_name));
        last_namespace = split.namespace_name;
    }
    if !last_namespace.is_empty() {
        stream.push_str(&format!("}}; // namespace {last_namespace}\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_names() {
        assert_eq!(rna_split_namespace_struct_name("Object").namespace_name, "");
        let split = rna_split_namespace_struct_name("blender::ui::Layout");
        assert_eq!(split.namespace_name, "blender::ui");
        assert_eq!(split.struct_name, "Layout");
    }
    #[test]
    fn empty_and_unscoped() {
        let mut out = String::new();
        rna_write_struct_forward_declarations(&mut out, vec![]);
        assert_eq!(out, "");
        rna_write_struct_forward_declarations(&mut out, vec!["Scene", "bAddon", "Addons"]);
        assert_eq!(out, "struct Addons;\nstruct bAddon;\nstruct Scene;\n");
    }
    #[test]
    fn namespaced_groups() {
        let mut out = String::new();
        rna_write_struct_forward_declarations(
            &mut out,
            vec!["blender::Vector", "Object", "blender::Map", "blender::ui::Layout"],
        );
        assert_eq!(
            out,
            "struct Object;\nnamespace blender {\nstruct Map;\nstruct Vector;\n}; // namespace blender\nnamespace blender::ui {\nstruct Layout;\n}; // namespace blender::ui\n"
        );
    }
}

//! Port of the generator utility tests: empty, unscoped and scoped
//! struct forward-declaration sets with their exact expected output.
//! The utility under test is duplicated locally (self-contained file).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/makesrna_test.cc";
pub const ORIGINAL_LINES: usize = 95;
pub const STATUS: &str = "written";

fn split_name(full_name: &str) -> (&str, &str) {
    match full_name.rfind("::") {
        Some(pos) => (&full_name[..pos], &full_name[pos + 2..]),
        None => ("", full_name),
    }
}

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
    fn forward_struct_declarations_empty_set() {
        let mut stream = String::new();
        rna_write_struct_forward_declarations(&mut stream, vec![]);
        assert_eq!(stream, "");
    }

    #[test]
    fn forward_struct_declarations_unscoped_struct_set() {
        let test_structs = vec![
            "bContext2", "PointerRNA2", "BContext", "POINTERRNA1", "pointerrna3",
            "Object", "Scene", "Addons", "bAddon",
        ];
        let mut stream = String::new();
        rna_write_struct_forward_declarations(&mut stream, test_structs);
        let expected = concat!(
            "struct Addons;\n",
            "struct bAddon;\n",
            "struct BContext;\n",
            "struct bContext2;\n",
            "struct Object;\n",
            "struct POINTERRNA1;\n",
            "struct PointerRNA2;\n",
            "struct pointerrna3;\n",
            "struct Scene;\n",
        );
        assert_eq!(stream, expected);
    }

    #[test]
    fn forward_struct_declarations_scoped_struct_set() {
        let test_structs = vec![
            "bContext2", "PointerRNA2", "BContext", "POINTERRNA1", "pointerrna3",
            "Object", "blender::UI::FooStruct", "Scene", "Addons", "bAddon",
            "blender::Vector", "blender::Map", "blender::ui::Layout", "blender::ui::PieLayout",
        ];
        let mut stream = String::new();
        rna_write_struct_forward_declarations(&mut stream, test_structs);
        let expected = concat!(
            "struct Addons;\n",
            "struct bAddon;\n",
            "struct BContext;\n",
            "struct bContext2;\n",
            "struct Object;\n",
            "struct POINTERRNA1;\n",
            "struct PointerRNA2;\n",
            "struct pointerrna3;\n",
            "struct Scene;\n",
            "namespace blender {\n",
            "struct Map;\n",
            "struct Vector;\n",
            "}; // namespace blender\n",
            "namespace blender::UI {\n",
            "struct FooStruct;\n",
            "}; // namespace blender::UI\n",
            "namespace blender::ui {\n",
            "struct Layout;\n",
            "struct PieLayout;\n",
            "}; // namespace blender::ui\n",
        );
        assert_eq!(stream, expected);
    }
}

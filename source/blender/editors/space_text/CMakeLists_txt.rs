//! Build definition for the text editor library.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_space_text";
pub const SOURCES: &[&str] = &[
    "space_text.cc", "text_autocomplete.cc", "text_draw.cc", "text_format.cc",
    "text_format_glsl.cc", "text_format_osl.cc", "text_format_pov.cc",
    "text_format_pov_ini.cc", "text_format_py.cc", "text_header.cc",
    "text_ops.cc", "text_undo.cc", "text_format.hh", "text_intern.hh",
];
pub const INCLUDE_DIRS: &[&str] = &["../include", "../../makesrna"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const LIBRARIES: &[&str] = &[
    "bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader",
    "bf::blentranslation", "bf::dna", "bf::gpu", "bf::intern::guardedalloc",
    "bf::nodes", "bf::render", "bf::windowmanager",
];
/// Conditional additions: (option, define, extra include dir).
pub const CONDITIONALS: &[(&str, &str, Option<&str>)] = &[
    ("WITH_INPUT_IME", "WITH_INPUT_IME", None),
    ("WITH_PYTHON", "WITH_PYTHON", Some("../../python")),
];

/// Effective include dirs/defines for a feature set.
pub fn effective_config(
    with_input_ime: bool, with_python: bool,
) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut inc: Vec<&str> = INCLUDE_DIRS.to_vec();
    let mut defs = Vec::new();
    for (option, define, extra_inc) in CONDITIONALS {
        let enabled = match *option {
            "WITH_INPUT_IME" => with_input_ime,
            "WITH_PYTHON" => with_python,
            _ => false,
        };
        if enabled {
            defs.push(*define);
            if let Some(dir) = extra_inc { inc.push(dir); }
        }
    }
    (inc, defs)
}

pub fn cmake_fragment() -> String {
    let mut out = String::from("set(INC\n");
    for dir in INCLUDE_DIRS { out.push_str(&format!("  {dir}\n")); }
    out.push_str(")\n\nset(SRC\n");
    for src in SOURCES { out.push_str(&format!("  {src}\n")); }
    out.push_str(")\n\nset(LIB\n");
    for lib in LIBRARIES { out.push_str(&format!("  PRIVATE {lib}\n")); }
    out.push_str(")\n\n");
    for (option, define, extra_inc) in CONDITIONALS {
        out.push_str(&format!("if({option})\n  add_definitions(-D{define})\n"));
        if let Some(dir) = extra_inc {
            out.push_str(&format!("  list(APPEND INC {dir})\n"));
        }
        out.push_str("endif()\n\n");
    }
    out.push_str(&format!(
        "blender_add_lib({LIBRARY_NAME} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\n"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sources_and_conditionals() {
        assert_eq!(SOURCES.len(), 14);
        assert!(SOURCES.contains(&"text_format_glsl.cc"));
        let (inc, defs) = effective_config(true, true);
        assert!(inc.contains(&"../../python"));
        assert_eq!(defs, vec!["WITH_INPUT_IME", "WITH_PYTHON"]);
        let (inc2, defs2) = effective_config(false, false);
        assert_eq!(inc2.len(), 2);
        assert!(defs2.is_empty());
        assert!(cmake_fragment().contains("bf_editor_space_text"));
    }
}

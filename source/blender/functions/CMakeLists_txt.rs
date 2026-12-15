// Rust mirror of the build description for the functions module.
// Upstream this file only lists sources, headers, include directories and
// link dependencies; the port keeps that data as typed constants plus
// lookup helpers.

pub const ORIGINAL_PATH: &str = "source/blender/functions/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_functions";
pub const LIBRARY_ALIAS: &str = "bf::functions";
pub const TEST_SUITE_NAME: &str = "function";
pub const INCLUDE_DIRS: &[&str] = &["."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

pub const SOURCES: &[&str] = &[
    "intern/field.cc", "intern/field_evaluation.cc", "intern/lazy_function.cc",
    "intern/lazy_function_execute.cc", "intern/lazy_function_graph.cc",
    "intern/lazy_function_graph_executor.cc",
    "intern/lazy_function_graph_executor_generic.hh", "intern/multi_function.cc",
    "intern/multi_function_builder.cc", "intern/multi_function_common.cc",
    "intern/multi_function_params.cc", "intern/multi_function_procedure.cc",
    "intern/multi_function_procedure_builder.cc",
    "intern/multi_function_procedure_executor.cc",
    "intern/multi_function_procedure_optimization.cc",
    "intern/multi_function_registry.cc", "intern/user_data.cc",
];

pub const HEADERS: &[&str] = &[
    "FN_field.hh", "FN_field_evaluation.hh", "FN_init.hh", "FN_lazy_function.hh",
    "FN_lazy_function_execute.hh", "FN_lazy_function_graph.hh",
    "FN_lazy_function_graph_executor.hh", "FN_lazy_function_graph_executor_generic.hh",
    "FN_multi_function.hh", "FN_multi_function_builder.hh",
    "FN_multi_function_context.hh", "FN_multi_function_data_type.hh",
    "FN_multi_function_param_type.hh", "FN_multi_function_params.hh",
    "FN_multi_function_procedure.hh", "FN_multi_function_procedure_builder.hh",
    "FN_multi_function_procedure_executor.hh",
    "FN_multi_function_procedure_optimization.hh", "FN_multi_function_registry.hh",
    "FN_multi_function_signature.hh", "FN_user_data.hh",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkVisibility { Private, Public }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dependency { pub visibility: LinkVisibility, pub target: &'static str }

const fn private(target: &'static str) -> Dependency {
    Dependency { visibility: LinkVisibility::Private, target }
}
const fn public(target: &'static str) -> Dependency {
    Dependency { visibility: LinkVisibility::Public, target }
}

pub const LIBRARIES: &[Dependency] = &[
    private("bf::blenlib"), private("bf::dna"),
    private("bf::intern::guardedalloc"), private("bf::intern::clog"),
    public("bf::intern::profile"), private("bf::extern::xxhash"),
];

pub const TEST_SOURCES: &[&str] = &[
    "tests/FN_field_test.cc", "tests/FN_lazy_function_test.cc",
    "tests/FN_multi_function_procedure_test.cc", "tests/FN_multi_function_test.cc",
    "tests/FN_multi_function_test_common.hh",
];

pub const TEST_LIBRARIES: &[Dependency] = &[public("bf_functions"), private("bf::blenkernel")];

pub fn all_library_files() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().chain(HEADERS.iter()).copied()
}
pub fn is_source(path: &str) -> bool { SOURCES.contains(&path) }
pub fn is_header(path: &str) -> bool { HEADERS.contains(&path) }
pub fn dependencies(visibility: LinkVisibility) -> impl Iterator<Item = &'static str> {
    LIBRARIES.iter().filter(move |d| d.visibility == visibility).map(|d| d.target)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_lookups() {
        assert_eq!(SOURCES.len(), 17);
        // Upstream SRC lists 21 FN_*.hh headers (FN_field.hh through
        // FN_user_data.hh); the earlier 20/37 counts miscounted them.
        assert_eq!(HEADERS.len(), 21);
        assert_eq!(LIBRARIES.len(), 6);
        assert_eq!(TEST_SOURCES.len(), 5);
        assert_eq!(all_library_files().count(), 38);
        assert!(is_source("intern/field.cc"));
        assert!(is_header("FN_field.hh"));
        assert!(!is_source("FN_field.hh"));
        assert_eq!(dependencies(LinkVisibility::Public).collect::<Vec<_>>(),
                   vec!["bf::intern::profile"]);
    }
}

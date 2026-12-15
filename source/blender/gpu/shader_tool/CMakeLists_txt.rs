//! Rust mirror of `source/blender/gpu/shader_tool/CMakeLists.txt`.
//! Build description as data: include dirs, sources, executable and
//! test-suite definitions, with the two option gates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";

/// `INC`: include directories (`.` is the shader_tool dir itself).
pub const INCLUDE_DIRS: &[&str] = &[".", "bsl", "lexit"];

pub const SOURCES: &[&str] = &[
    "ast.cc",
    "attribute.cc",
    "enum.cc",
    "flow_control.cc",
    "function.cc",
    "grammar.cc",
    "intermediate.cc",
    "metadata.cc",
    "namespace.cc",
    "preprocessor.cc",
    "processor.cc",
    "resource_table.cc",
    "string.cc",
    "struct.cc",
    "template.cc",
    "union.cc",
    "ast.hh",
    "enums.hh",
    "expression.hh",
    "intermediate.hh",
    "metadata.hh",
    "pratt_parser.hh",
    "preprocessor.hh",
    "processor.hh",
    "scope.hh",
    "time_it.hh",
    "token.hh",
    "token_stream.hh",
    "utils.hh",
    "bsl/codegen.cc",
    "bsl/constructor.cc",
    "bsl/grammar.cc",
    "bsl/operator.cc",
    "bsl/resource.cc",
    "bsl/symbol.cc",
    "bsl/symbol_class.cc",
    "bsl/symbol_function.cc",
    "bsl/symbol_scope.cc",
    "bsl/symbol_table.cc",
    "bsl/symbol_template.cc",
    "bsl/symbol_variable.cc",
    "bsl/type_checker.cc",
    "bsl/constexpr.hh",
    "bsl/diagnostic.hh",
    "bsl/resource.hh",
    "bsl/source_location.hh",
    "bsl/symbol_class.hh",
    "bsl/symbol_function.hh",
    "bsl/symbol_scope.hh",
    "bsl/symbol_table.hh",
    "bsl/symbol_template.hh",
    "bsl/symbol_variable.hh",
    "bsl/type_checker.hh",
    "lexit/lexit.cc",
    "lexit/identifier.hh",
    "lexit/lexit.hh",
    "lexit/simd.hh",
    "lexit/tables.hh",
    "lexit/types.hh",
    "lexit/vector.hh",
];

pub const TEST_SOURCES: &[&str] = &[
    "tests/expression_test.cc",
    "tests/flow_control_test.cc",
    "tests/function_test.cc",
    "tests/grammar_test.cc",
    "tests/metadata_test.cc",
    "tests/namespace_test.cc",
    "tests/parser_test.cc",
    "tests/resource_table_test.cc",
    "tests/shader_tool_testing.hh",
    "tests/struct_test.cc",
    "tests/syntax_test.cc",
    "tests/templates_test.cc",
];

pub const EXECUTABLE_NAME: &str = "shader_tool";
pub const EXECUTABLE_MAIN: &str = "shader_tool.cc";
/// Definition added under `WITH_GPU_SHADER_ASSERT`.
pub const SHADER_ASSERT_DEFINE: &str = "WITH_GPU_SHADER_ASSERT";

/// Options the CMake file branches on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_gpu_shader_assert: bool,
    pub with_gtests: bool,
}

/// One build target the file declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub name: &'static str,
    pub kind: TargetKind,
    pub sources: Vec<&'static str>,
    pub include_dirs: &'static [&'static str],
    pub definitions: Vec<&'static str>,
    /// `optimize_debug_target` applies to the executable.
    pub optimize_debug: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind { Executable, TestSuiteExecutable }

impl BuildOptions {
    /// Targets declared for these options, mirroring the CMake logic:
    /// always the `shader_tool` executable (`shader_tool.cc` + SRC),
    /// plus the gtest suite (TEST_SRC + SRC) under `WITH_GTESTS`.
    pub fn targets(&self) -> Vec<Target> {
        let definitions = if self.with_gpu_shader_assert {
            vec![SHADER_ASSERT_DEFINE]
        } else { Vec::new() };
        let mut exe_sources = vec![EXECUTABLE_MAIN];
        exe_sources.extend_from_slice(SOURCES);
        let mut targets = vec![Target {
            name: EXECUTABLE_NAME,
            kind: TargetKind::Executable,
            sources: exe_sources,
            include_dirs: INCLUDE_DIRS,
            definitions,
            optimize_debug: true,
        }];
        if self.with_gtests {
            let mut test_sources: Vec<&'static str> = TEST_SOURCES.to_vec();
            test_sources.extend_from_slice(SOURCES);
            targets.push(Target {
                name: EXECUTABLE_NAME,
                kind: TargetKind::TestSuiteExecutable,
                sources: test_sources,
                include_dirs: INCLUDE_DIRS,
                definitions: Vec::new(),
                optimize_debug: false,
            });
        }
        targets
    }
    pub fn source_count(&self) -> usize { SOURCES.len() }
    pub fn test_source_count(&self) -> usize {
        if self.with_gtests { TEST_SOURCES.len() } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_build_is_executable_only() {
        let targets = BuildOptions::default().targets();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].sources[0], "shader_tool.cc");
        assert_eq!(targets[0].sources.len(), 1 + SOURCES.len());
        assert!(targets[0].definitions.is_empty());
        assert!(targets[0].optimize_debug);
    }
    #[test]
    fn options_gate_define_and_tests() {
        let opts = BuildOptions { with_gpu_shader_assert: true, with_gtests: true };
        let targets = opts.targets();
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].definitions, vec!["WITH_GPU_SHADER_ASSERT"]);
        assert_eq!(targets[1].kind, TargetKind::TestSuiteExecutable);
        assert_eq!(targets[1].sources.len(), TEST_SOURCES.len() + SOURCES.len());
        assert!(SOURCES.contains(&"ast.cc"));
        assert!(SOURCES.contains(&"lexit/lexit.cc"));
        assert_eq!(INCLUDE_DIRS, &[".", "bsl", "lexit"]);
    }
}

//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/tests/metadata_test.cc`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! The `Include` metadata test: includes inside disabled `#if 0` and
//! `#if !defined(GPU_SHADER)` blocks are not dependencies; the surviving
//! dependencies serialize into the metadata function. The processor and
//! metadata serializer are local stand-ins (`shader_tool_testing.hh`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/metadata_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: Include case mirrored with local processor/metadata stand-ins; shader_tool_testing harness is outside this file";

pub const INPUT: &str = "\n#include \"a.hh\"\n#include \"b.glsl\"\n#if 0\n#  include \"c.hh\"\n#else\n#  include \"d.hh\"\n#endif\n#if !defined(GPU_SHADER)\n#  include \"e.hh\"\n#endif\n";

pub const EXPECT_SERIALIZED: &str = "static void test(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {\n  source.add_dependency(\"a.hh\");\n  source.add_dependency(\"b.glsl\");\n  source.add_dependency(\"d.hh\");\n  UNUSED_VARS(source, g_functions, g_formats);\n}\n";

/// Metadata stand-in with dependency serialization.
#[derive(Debug, Default, Clone)]
pub struct Metadata {
    pub dependencies: Vec<String>,
}

impl Metadata {
    pub fn serialize(&self, function_name: &str) -> String {
        let mut out = format!(
            "static void {function_name}(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {{\n"
        );
        for dep in &self.dependencies {
            out.push_str(&format!("  source.add_dependency(\"{dep}\");\n"));
        }
        out.push_str("  UNUSED_VARS(source, g_functions, g_formats);\n}\n");
        out
    }
}

/// `process_test_string` stand-in: collect active `#include` dependencies,
/// honouring `#if 0`/`#else`/`#endif` and `#if !defined(GPU_SHADER)`
/// disabled scopes. Returns (output, metadata, error).
pub fn process_test_string(input: &str) -> (String, Metadata, String) {
    let mut metadata = Metadata::default();
    let mut output = String::new();
    // Stack of (parent_active, branch_taken, active).
    let mut stack: Vec<(bool, bool, bool)> = Vec::new();
    let active = |stack: &Vec<(bool, bool, bool)>| stack.last().map(|f| f.2).unwrap_or(true);
    for line in input.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed == "#if 0" || trimmed == "#if !defined(GPU_SHADER)" {
            let parent = active(&stack);
            stack.push((parent, false, false));
            continue;
        }
        if trimmed.starts_with("#if") {
            let parent = active(&stack);
            stack.push((parent, parent, parent));
            continue;
        }
        if trimmed.starts_with("#else") {
            if let Some(frame) = stack.last_mut() {
                frame.2 = frame.0 && !frame.1;
                frame.1 = true;
            }
            continue;
        }
        if trimmed.starts_with("#endif") {
            stack.pop();
            continue;
        }
        if active(&stack) {
            output.push_str(line);
            let directive = trimmed.trim_start_matches('#').trim_start();
            if let Some(rest) = directive.strip_prefix("include") {
                let rest = rest.trim_start();
                if let Some(quoted) = rest.strip_prefix('"') {
                    if let Some(end) = quoted.find('"') {
                        metadata.dependencies.push(quoted[..end].to_string());
                    }
                }
            }
        }
    }
    (output, metadata, String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn include() {
        let (_output, metadata, error) = process_test_string(INPUT);
        assert_eq!(metadata.serialize("test"), EXPECT_SERIALIZED);
        assert_eq!(error, "");
        assert_eq!(
            metadata.dependencies,
            vec!["a.hh".to_string(), "b.glsl".to_string(), "d.hh".to_string()]
        );
    }
}

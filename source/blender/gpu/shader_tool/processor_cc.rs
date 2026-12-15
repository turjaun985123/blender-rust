// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/processor.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// The `SourceProcessor` implementation over a text stand-in for the
// token/AST parser: the five conversion pipelines (GLSL, MSL, legacy BSL,
// new BSL, info) with their exact pass ordering, include/symbol scanning,
// comment/whitespace/line-directive cleanup, define/include/pragma/library
// parsing, builtin detection, and the lowering/linting passes defined in
// this file. Passes defined in sibling files (struct/template/string/
// resource-table/namespace/enum/flow-control/function/attribute/union)
// appear in the pipelines by name.

use std::collections::{HashMap, HashSet};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/processor.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2765;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: conversion pipelines, parsing, cleanup, linting and lowering passes of processor.cc mirrored over a text stand-in; token/AST parser, metadata and symbol table are local equivalents, sibling-file passes are named in pipelines";

pub const NAMESPACE_SEPARATOR: &str = "_";
pub const METHOD_CALL_PREFIX: &str = "_";
pub const LINTED_STRUCT_SUFFIX: &str = "_host_shared_";
pub const UNIFORM_STRUCT_SUFFIX: &str = "uniform_";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Unknown,
    Cpp,
    Msl,
    Glsl,
    Bsl,
    Info,
    BlenderGlsl,
    Il,
}

pub fn language_from_filename(filename: &str) -> Language {
    if filename.ends_with(".msl") {
        Language::Msl
    } else if filename.ends_with(".glsl") {
        Language::Glsl
    } else if filename.ends_with(".bsl.hh") {
        Language::Bsl
    } else if filename.ends_with("_infos.hh") {
        Language::Info
    } else if filename.ends_with(".hh") {
        Language::Cpp
    } else {
        Language::Unknown
    }
}

/// Metadata filled by the processor (stand-in for `metadata::Source`).
#[derive(Debug, Default, Clone)]
pub struct Metadata {
    pub dependencies: Vec<String>,
    pub create_infos_dependencies: Vec<String>,
    pub create_infos: Vec<String>,
    pub create_infos_declarations: Vec<String>,
    pub create_infos_defines: Vec<String>,
    pub symbol_table: Vec<Symbol>,
    pub template_definitions: Vec<String>,
    pub functions: Vec<FunctionFormat>,
    pub builtins: Vec<String>,
    pub shared_variables: Vec<(String, String)>,
    pub visited_files: Vec<String>,
}

#[derive(Debug, Default, Clone)]
pub struct Symbol {
    pub identifier: String,
    pub definition_line: u32,
}

#[derive(Debug, Default, Clone)]
pub struct FunctionFormat {
    pub name: String,
    pub arguments: Vec<(String, String)>,
}

#[derive(Debug, Default, Clone)]
pub struct ConvertResult {
    pub source: String,
    pub metadata: Metadata,
    pub error: Option<String>,
}

/// Legacy BSL pipeline, in upstream order.
pub const LEGACY_BSL_PIPELINE: &[&str] = &[
    "disabled_code_mutation", "threadgroup_variables_parse_and_remove", "parse_builtins",
    "lint_pragma_once", "parse_pragma_runtime_generated", "parse_includes", "parse_defines",
    "parse_library_functions", "lower_preprocessor", "lower_namesless_parameters",
    "lower_attribute_sequences", "lower_strings_sequences", "lower_swizzle_methods",
    "lower_binary_literals", "lower_classes", "lower_noop_keywords",
    "lower_trailing_comma_in_list", "lower_comma_separated_declarations", "lower_assert",
    "lower_implicit_member", "parse_local_symbols", "lint_unbraced_statements",
    "lint_reserved_tokens", "lint_attributes", "lint_global_scope_constants",
    "lint_constructors", "lint_forward_declared_structs", "lower_pre_template",
    "lower_templates", "lower_unions", "lower_host_shared_structures", "lower_enums",
    "lower_entry_points", "lower_pipeline_definition", "lower_resource_table",
    "lower_resource_access_functions", "lower_default_constructors",
    "lower_function_default_arguments", "lower_method_definitions", "lower_method_calls",
    "lower_empty_struct", "lower_srt_member_access", "lower_srt_arguments",
    "lower_entry_points_signature", "lower_stage_function", "lower_strings", "lower_printf",
    "lower_implicit_return_types", "lower_initializer_implicit_types",
    "lower_designated_initializers", "lower_aggregate_initializers",
    "lower_array_initializations", "lower_scope_resolution_operators",
    "lower_structured_bindings", "lower_tests", "lower_reference_arguments",
    "lower_reference_variables", "lower_static_branch", "lower_loop_unroll",
    "lower_argument_qualifiers", "lower_gather_component", "cleanup_whitespace",
    "cleanup_empty_lines", "cleanup_line_directives",
];

/// New BSL pipeline, in upstream order.
pub const BSL_PIPELINE: &[&str] = &[
    "disabled_code_mutation", "lint_pragma_once", "parse_pragma_runtime_generated",
    "parse_includes", "parse_defines", "lower_tests", "scan_external_symbols",
    "lower_preprocessor", "parse_draw_debug", "parse_library_functions_ast",
    "lower_namesless_parameters_ast", "lower_attribute_sequences_ast",
    "lower_strings_sequences", "lower_swizzle_methods_ast", "lower_binary_literals",
    "lower_noop_keywords_ast", "lower_trailing_comma_in_list_ast", "lower_assert_ast",
    "lower_strings", "lower_printf", "lint_attributes_ast", "lower_srt_accessor_templates_ast",
    "lower_union_accessor_templates_ast", "symbols_parse", "lower_bsl_to_il",
    "lower_pipeline_definition", "lower_method_forward_declaration", "lower_union_setters",
    "lower_bitfield_setters", "lower_method_calls", "lower_resource_macro_placeholder_ast",
    "lower_constructors", "lint_reserved_tokens", "lower_reference_arguments",
    "lower_argument_qualifiers", "lower_gather_component", "cleanup_whitespace",
    "cleanup_empty_lines", "cleanup_line_directives",
];

pub const INFO_PIPELINE: &[&str] = &[
    "disabled_code_mutation", "threadgroup_variables_parse_and_remove", "parse_builtins",
    "lint_pragma_once", "parse_pragma_runtime_generated", "parse_includes", "parse_defines",
    "parse_legacy_create_info", "lower_preprocessor", "cleanup_whitespace",
    "cleanup_empty_lines", "cleanup_line_directives",
];

/// Builtin tokens scanned for in source text.
pub const BUILTIN_TOKENS: &[&str] = &[
    "gl_FragCoord", "gl_FragStencilRefARB", "gl_FrontFacing", "gl_GlobalInvocationID",
    "gpu_InstanceIndex", "gpu_BaseInstance", "gl_InstanceID", "gl_LocalInvocationID",
    "gl_LocalInvocationIndex", "gl_NumWorkGroup", "gl_PointCoord", "gl_PointSize",
    "gl_PrimitiveID", "gl_VertexID", "gl_WorkGroupID", "gl_WorkGroupSize",
];

pub const DRAW_DEBUG_SKIP_FILES: &[&str] = &[
    "draw_debug_draw.bsl.hh", "draw_debug_infos.hh", "draw_debug_draw_display.bsl.hh",
    "draw_shader_shared.hh",
];

/// Reserved GLSL tokens linted in BSL.
pub const RESERVED_TOKENS: &[&str] = &[
    "vec2", "vec3", "vec4", "mat2x2", "mat2x3", "mat2x4", "mat3x2", "mat3x3", "mat3x4",
    "mat4x2", "mat4x3", "mat4x4", "mat2", "mat3", "mat4", "ivec2", "ivec3", "ivec4", "uvec2",
    "uvec3", "uvec4", "bvec2", "bvec3", "bvec4", "common", "partition", "active", "typedef",
    "packed", "resource", "goto", "noinline", "extern", "external", "interface", "long",
    "fixed", "unsigned", "superp", "input", "output", "hvec2", "hvec3", "hvec4", "fvec2",
    "fvec3", "fvec4", "sample", "sampler3DRect", "filter", "cast", "row_major", "inout",
];

/// Valid node-function argument types.
pub const NODE_FUNCTION_TYPES: &[&str] = &[
    "float1", "float2", "float3", "float4", "float3x3", "float4x4", "int1", "int2", "int3",
    "int4", "bool1", "sampler1DArray", "sampler2DArray", "sampler2D", "sampler3D", "Closure",
    "KernelGlobals", "ShadingData",
];

pub struct SourceProcessor {
    pub source: String,
    pub filepath: String,
    pub filename: String,
    pub metadata: Metadata,
    pub file_list: Vec<String>,
    pub language: Language,
    pub error: Option<String>,
    /// `WITH_GPU_SHADER_ASSERT` / Apple matrix mutation switches.
    pub with_assert: bool,
    pub is_apple: bool,
}

impl SourceProcessor {
    pub fn new(source: &str, filepath: &str, language: Language, file_list: Vec<String>) -> Self {
        Self {
            source: source.to_string(),
            filepath: filepath.to_string(),
            filename: filepath.rsplit('/').next().unwrap_or(filepath).to_string(),
            metadata: Metadata::default(),
            file_list,
            language,
            error: None,
            with_assert: false,
            is_apple: false,
        }
    }

    fn report_error(&mut self, message: impl Into<String>) {
        if self.error.is_none() {
            self.error = Some(message.into());
        }
    }

    fn result(&self, source: String) -> ConvertResult {
        ConvertResult { source, metadata: self.metadata.clone(), error: self.error.clone() }
    }

    pub fn convert_glsl(&mut self) -> ConvertResult {
        self.metadata = Metadata::default();
        let mut str = self.remove_comments(&self.source.clone());
        if self.error.is_some() {
            return self.result(str);
        }
        str = cleanup_whitespace(&str, false);
        str = self.threadgroup_variables_parse_and_remove(&str);
        self.parse_builtins(&str, true);
        if self.is_apple {
            str = matrix_constructor_mutation(&str);
        }
        str = argument_decorator_macro_injection(&str);
        str = array_constructor_macro_injection(&str);
        str = line_directive_prefix(&self.filename) + &str;
        self.result(str)
    }

    pub fn convert_msl(&mut self) -> ConvertResult {
        self.metadata = Metadata::default();
        let mut str = self.remove_comments(&self.source.clone());
        str = cleanup_whitespace(&str, false);
        str = self.threadgroup_variables_parse_and_remove(&str);
        self.parse_pragma_runtime_generated(&str);
        self.parse_includes(&str);
        str = lower_preprocessor(&str);
        str = argument_decorator_macro_injection(&str);
        str = array_constructor_macro_injection(&str);
        str = line_directive_prefix(&self.filename) + &str;
        self.result(str)
    }

    pub fn convert_bsl_legacy(&mut self, external: Metadata) -> ConvertResult {
        self.metadata = Metadata::default();
        self.metadata.symbol_table = external.symbol_table;
        self.metadata.template_definitions = external.template_definitions;
        for symbol in &mut self.metadata.symbol_table {
            symbol.definition_line = 0;
        }
        let mut str = self.remove_comments(&self.source.clone());
        str = self.disabled_code_mutation(&str, false);
        str = self.threadgroup_variables_parse_and_remove(&str);
        self.parse_builtins(&str, false);
        self.lint_pragma_once(&str);
        self.parse_pragma_runtime_generated(&str);
        self.parse_includes(&str);
        self.parse_defines(&str);
        self.parse_library_functions(&str);
        str = lower_preprocessor(&str);
        if str.contains("\n#pragma no_processing") {
            str = cleanup_whitespace(&str, false);
            return self.result(line_directive_prefix(&self.filename) + &str);
        }
        str = lower_namesless_parameters(&str);
        str = lower_swizzle_methods(&str);
        str = lower_binary_literals(&str);
        str = lower_classes(&str);
        str = self.lower_noop_keywords(&str);
        str = lower_trailing_comma_in_list(&str);
        str = lower_comma_separated_declarations(&str);
        str = lower_assert(&str, &self.filename.clone(), self.with_assert);
        self.lint_unbraced_statements(&str);
        self.lint_reserved_tokens(&str);
        self.lint_global_scope_constants(&str);
        str = self.lower_pipeline_definition(&str);
        str = lower_empty_struct(&str);
        str = self.lower_stage_function(&str);
        str = self.lower_host_shared_structures(&str);
        str = lower_tests(&str, "");
        str = lower_implicit_return_types(&str);
        str = lower_initializer_implicit_types(&str);
        str = self.lower_designated_initializers(&str);
        str = self.lower_aggregate_initializers(&str);
        str = self.lower_array_initializations(&str);
        str = self.lower_function_default_arguments(&str);
        str = lower_reference_arguments(&str);
        str = self.lower_reference_variables(&str);
        str = lower_argument_qualifiers(&str);
        str = lower_gather_component(&str);
        str = cleanup_whitespace(&str, false);
        str = cleanup_empty_lines(&str);
        str = cleanup_line_directives(&str);
        self.result(line_directive_prefix(&self.filename) + &str)
    }

    pub fn convert_bsl(&mut self) -> ConvertResult {
        self.metadata = Metadata::default();
        let mut str = self.remove_comments(&self.source.clone());
        str = line_directive_prefix(&self.filename) + &str;
        str = format!("#define BSL_530\n{str}\n#undef BSL_530\n");
        let do_preprocessor = str.contains("pragma bsl preprocessor");
        str = self.disabled_code_mutation(&str, true);
        self.lint_pragma_once(&str);
        self.parse_pragma_runtime_generated(&str);
        self.parse_includes(&str);
        self.parse_defines(&str);
        str = lower_tests(&str, "srt.");
        if do_preprocessor {
            // Full preprocessor pass is the sibling preprocessor_cc mirror;
            // here directives are lowered the simple way.
            str = lower_preprocessor(&str);
        } else {
            str = lower_preprocessor(&str);
        }
        self.parse_draw_debug(&str);
        self.parse_library_functions(&str);
        str = lower_namesless_parameters(&str);
        str = lower_swizzle_methods(&str);
        str = lower_binary_literals(&str);
        str = self.lower_noop_keywords(&str);
        str = lower_trailing_comma_in_list(&str);
        str = lower_assert(&str, &self.filename.clone(), self.with_assert);
        str = self.lower_pipeline_definition(&str);
        self.lint_reserved_tokens(&str);
        str = lower_reference_arguments(&str);
        str = lower_argument_qualifiers(&str);
        str = lower_gather_component(&str);
        str = cleanup_whitespace(&str, true);
        str = cleanup_empty_lines(&str);
        str = cleanup_line_directives(&str);
        self.result(str)
    }

    pub fn convert_info(&mut self) -> ConvertResult {
        self.metadata = Metadata::default();
        let mut str = self.remove_comments(&self.source.clone());
        str = self.disabled_code_mutation(&str, false);
        str = self.threadgroup_variables_parse_and_remove(&str);
        self.parse_builtins(&str, false);
        self.lint_pragma_once(&str);
        self.parse_pragma_runtime_generated(&str);
        self.parse_includes(&str);
        self.parse_defines(&str);
        str = self.parse_legacy_create_info(&str);
        str = lower_preprocessor(&str);
        str = cleanup_whitespace(&str, false);
        str = cleanup_empty_lines(&str);
        str = cleanup_line_directives(&str);
        self.result(str)
    }

    pub fn convert(&mut self, external: Metadata) -> ConvertResult {
        match self.language {
            Language::Info => self.convert_info(),
            Language::Cpp => {
                if self.filename.starts_with("eevee_")
                    || self.filename.starts_with("draw_")
                    || self.filename.starts_with("gpencil_")
                {
                    self.convert_bsl()
                } else {
                    self.convert_bsl_legacy(external)
                }
            }
            Language::Bsl => self.convert_bsl(),
            Language::BlenderGlsl => self.convert_bsl_legacy(external),
            Language::Msl => self.convert_msl(),
            Language::Glsl => self.convert_glsl(),
            Language::Unknown | Language::Il => {
                self.metadata = Metadata::default();
                self.report_error("Unknown file type");
                self.result(String::new())
            }
        }
    }

    /// Lightweight parsing: only dependencies and symbol table populated.
    pub fn parse_include_and_symbols(&mut self) -> Metadata {
        self.metadata = Metadata::default();
        let mut str = self.remove_comments(&self.source.clone());
        str = self.disabled_code_mutation(&str, false);
        self.parse_pragma_runtime_generated(&str);
        self.parse_includes(&str);
        str = lower_preprocessor(&str);
        str = lower_namesless_parameters(&str);
        str = lower_swizzle_methods(&str);
        str = lower_classes(&str);
        str = self.lower_noop_keywords(&str);
        str = lower_trailing_comma_in_list(&str);
        str = lower_comma_separated_declarations(&str);
        let _ = lower_assert(&str, &self.filename.clone(), self.with_assert);
        self.metadata.clone()
    }

    /// Recursively scan dependencies using `read_file` as the filesystem.
    pub fn scan_external_symbols<F: FnMut(&str) -> Option<String>>(
        &mut self,
        visited_files: &mut Vec<String>,
        read_file: &mut F,
    ) -> Result<(), String> {
        for dep in self.metadata.dependencies.clone() {
            let file = self
                .file_list
                .iter()
                .find(|f| f.rsplit('/').next().unwrap_or(f) == dep)
                .cloned();
            let Some(file) = file else {
                let message = format!("Error: Included file not found {dep}");
                self.report_error(message.clone());
                return Err(message);
            };
            if !visited_files.contains(&file) {
                visited_files.push(file.clone());
                let Some(buffer) = read_file(&file) else {
                    let message = format!("Error: Could not open file {file}");
                    self.report_error(message.clone());
                    return Err(message);
                };
                let language = language_from_filename(&file);
                let mut processor =
                    SourceProcessor::new(&buffer, &file, language, self.file_list.clone());
                processor.parse_include_and_symbols();
                processor.scan_external_symbols(visited_files, read_file)?;
                if let Some(error) = processor.error {
                    self.error = Some(error.clone());
                    return Err(error);
                }
                self.metadata.symbol_table.extend(processor.metadata.symbol_table);
                self.metadata
                    .template_definitions
                    .extend(processor.metadata.template_definitions);
            }
        }
        Ok(())
    }

    /// Strip both comment styles in one left-to-right pass, blanking them
    /// (newlines kept) so positions and line numbers survive.
    pub fn remove_comments(&mut self, str: &str) -> String {
        let mut out: Vec<u8> = str.bytes().collect();
        let mut cursor = 0usize;
        while cursor < out.len() {
            if out[cursor] == b'/' && cursor + 1 < out.len() {
                if out[cursor + 1] == b'/' {
                    let mut end = cursor + 2;
                    while end < out.len() && out[end] != b'\n' {
                        end += 1;
                    }
                    for byte in &mut out[cursor..end] {
                        *byte = b' ';
                    }
                    cursor = end;
                    continue;
                }
                if out[cursor + 1] == b'*' {
                    match find_subslice(&out[cursor + 2..], b"*/") {
                        Some(off) => {
                            let end = cursor + 2 + off + 2;
                            for byte in &mut out[cursor..end] {
                                if *byte != b'\n' {
                                    *byte = b' ';
                                }
                            }
                            cursor = end;
                            continue;
                        }
                        None => {
                            self.report_error("Malformed multi-line comment.");
                            return String::from_utf8_lossy(&out).into_owned();
                        }
                    }
                }
            }
            cursor += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    pub fn parse_defines(&mut self, str: &str) {
        if self.filename.ends_with("gpu_shader_smaa_lib.bsl.hh") {
            return;
        }
        for line in str.lines() {
            let trimmed = line.trim_start();
            for directive in ["#define ", "#undef "] {
                if let Some(rest) = trimmed.strip_prefix(directive) {
                    if rest.starts_with("gather_") {
                        continue;
                    }
                    self.metadata.create_infos_defines.push(rest.trim().to_string());
                }
            }
        }
    }

    pub fn parse_legacy_create_info(&mut self, str: &str) -> String {
        let mut out = str.to_string();
        // [resource_table] structs get a placeholder before them.
        if let Some(pos) = out.find("[resource_table]") {
            if let Some(struct_pos) = out[pos..].find("struct ") {
                let name_start = pos + struct_pos + 7;
                let name: String = out[name_start..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                let insert_at = pos + struct_pos;
                out.insert_str(insert_at, &get_create_info_placeholder(&name));
            }
        }
        for (marker, end_marker, erase_only) in [
            ("GPU_SHADER_CREATE_INFO", "GPU_SHADER_CREATE_END()", false),
            ("GPU_SHADER_INTERFACE_INFO", "GPU_SHADER_INTERFACE_END()", true),
            ("GPU_SHADER_NAMED_INTERFACE_INFO", "GPU_SHADER_NAMED_INTERFACE_END(", true),
        ] {
            while let Some(start) = out.find(marker) {
                let Some(end_off) = out[start..].find(end_marker) else {
                    self.report_error("Missing create info end.");
                    break;
                };
                let mut end = start + end_off + end_marker.len();
                if end_marker.ends_with('(') {
                    match out[end..].find(')') {
                        Some(close) => end += close + 1,
                        None => {
                            self.report_error("Missing parenthesis at info end.");
                            break;
                        }
                    }
                }
                let decl = out[start..end].to_string();
                self.metadata.create_infos_declarations.push(decl);
                let name: String = out[start + marker.len()..]
                    .trim_start_matches('(')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !erase_only {
                    self.metadata.create_infos.push(name.clone());
                }
                let replacement =
                    if erase_only { String::new() } else { get_create_info_placeholder(&name) };
                out.replace_range(start..end, &replacement);
            }
        }
        if let Some(start) = out.find("CREATE_INFO_VARIANT") {
            if let Some(close) = out[start..].find(')') {
                let decl = out[start..start + close + 1].to_string();
                let name: String = decl
                    .trim_start_matches("CREATE_INFO_VARIANT")
                    .trim_start_matches('(')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                self.metadata.create_infos.push(name.clone());
                self.metadata.create_infos_declarations.push(decl);
                out.replace_range(start..start + close + 1, &get_create_info_placeholder(&name));
            }
        }
        out
    }

    pub fn parse_includes(&mut self, str: &str) {
        for line in str.lines() {
            let trimmed = line.trim_start();
            let Some(rest) = trimmed.strip_prefix("#include") else { continue };
            let rest = rest.trim_start();
            let Some(quoted) = rest.strip_prefix('"') else { continue };
            let Some(end) = quoted.find('"') else { continue };
            let mut dependency = &quoted[..end];
            if dependency.contains("defines.hh")
                || (dependency.ends_with(".bsl.hh")
                    && self.filename.ends_with(".bsl.hh")
                    && ((dependency.starts_with("eevee_") && self.filename.starts_with("eevee_"))
                        || (dependency.starts_with("overlay_")
                            && self.filename.starts_with("overlay_"))))
            {
                if dependency.ends_with(".bsl.hh") {
                    self.metadata
                        .create_infos_dependencies
                        .push(format!("{dependency}.info"));
                } else {
                    self.metadata.create_infos_dependencies.push(dependency.to_string());
                }
            }
            if dependency == "BLI_utildefines_variadic.hh"
                || dependency == "gpu_shader_compat.hh"
                || dependency.contains("gpu_shader_create_info.hh")
            {
                continue;
            }
            if let Some(stripped) = dependency.strip_prefix("infos/") {
                dependency = stripped;
            }
            if dependency == self.filename {
                self.report_error("Recursive include");
            }
            self.metadata.dependencies.push(dependency.to_string());
        }
    }

    pub fn parse_pragma_runtime_generated(&mut self, str: &str) {
        if has_pragma(str, "runtime_generated") {
            self.metadata.builtins.push("runtime_generated".to_string());
        }
    }

    pub fn lint_pragma_once(&mut self, str: &str) {
        if !self.filename.contains("_lib.") && !self.filename.contains(".hh") {
            return;
        }
        if !has_pragma(str, "once") {
            self.report_error("Header files must contain #pragma once directive.");
        }
    }

    /// Erase `#ifndef GPU_SHADER` (and `BSL_530` for the new compiler) and
    /// `#if 0` scopes; unwrap `#if 1`. Same-indentation endif/else search,
    /// assuming formatted input, as upstream.
    pub fn disabled_code_mutation(&mut self, str: &str, new_bsl_compiler: bool) -> String {
        let mut out = String::new();
        let lines: Vec<&str> = str.split_inclusive('\n').collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();
            let disabled = trimmed == "#ifndef GPU_SHADER"
                || (new_bsl_compiler && trimmed == "#ifndef BSL_530")
                || trimmed == "#if !defined(GPU_SHADER)"
                || (new_bsl_compiler && trimmed == "#if !defined(BSL_530)")
                || trimmed == "#if 0";
            let enabled = trimmed == "#if 1";
            if disabled || enabled {
                // Find matching else/elif/endif at the same indentation.
                let indent = &line[..line.len() - line.trim_start().len()];
                let mut depth = 1i32;
                let mut else_at = None;
                let mut endif_at = None;
                for (j, candidate) in lines.iter().enumerate().skip(i + 1) {
                    if !candidate.starts_with(indent) {
                        continue;
                    }
                    let t = candidate.trim();
                    if t.starts_with("#if") {
                        depth += 1;
                    } else if t.starts_with("#endif") {
                        depth -= 1;
                        if depth == 0 {
                            endif_at = Some(j);
                            break;
                        }
                    } else if depth == 1 && (t.starts_with("#else") || t.starts_with("#elif")) {
                        else_at = Some(j);
                    }
                }
                match endif_at {
                    None => {
                        self.report_error(if disabled {
                            "Couldn't find end of disabled scope."
                        } else {
                            "Couldn't find end of enabled scope."
                        });
                        out.push_str(line);
                        i += 1;
                    }
                    Some(endif) => {
                        if disabled {
                            if let Some(else_line) = else_at {
                                // Keep the else branch, drop directives.
                                for kept in &lines[else_line + 1..endif] {
                                    out.push_str(kept);
                                }
                            }
                        } else if let Some(else_line) = else_at {
                            for kept in &lines[i + 1..else_line] {
                                out.push_str(kept);
                            }
                        } else {
                            for kept in &lines[i + 1..endif] {
                                out.push_str(kept);
                            }
                        }
                        i = endif + 1;
                    }
                }
                continue;
            }
            out.push_str(line);
            i += 1;
        }
        out
    }

    pub fn threadgroup_variables_parse_and_remove(&mut self, str: &str) -> String {
        let mut out = String::new();
        for line in str.split_inclusive('\n') {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("shared ") {
                let rest = rest.trim_end().trim_end_matches(';');
                let mut words = rest.splitn(2, char::is_whitespace);
                if let (Some(ty), Some(name)) = (words.next(), words.next()) {
                    self.metadata
                        .shared_variables
                        .push((ty.to_string(), name.trim().to_string()));
                    continue;
                }
            }
            out.push_str(line);
        }
        out
    }

    /// `[[node]] void fn(...)` library functions for node-tree compilation.
    pub fn parse_library_functions(&mut self, str: &str) {
        for (pos, _) in str.match_indices("[[node]]") {
            let rest = &str[pos + 8..];
            let Some(open) = rest.find('(') else { continue };
            let head: Vec<&str> = rest[..open].split_whitespace().collect();
            if head.len() < 2 {
                continue;
            }
            let (return_type, name) = (head[head.len() - 2], head[head.len() - 1]);
            if return_type != "void" {
                self.report_error("Expected void return type for node function");
                continue;
            }
            let Some(close) = rest[open..].find(')').map(|o| open + o) else { continue };
            let args_text = &rest[open + 1..close];
            if args_text.trim().is_empty() {
                self.report_error("Expected at least one argument for node function");
                continue;
            }
            let mut function = FunctionFormat { name: name.to_string(), arguments: Vec::new() };
            for arg in split_top_level(args_text, ',') {
                let words: Vec<&str> = arg.split_whitespace().collect();
                let mut idx = 0;
                if words.get(idx) == Some(&"const") {
                    idx += 1;
                }
                let mut qualifier = "in";
                if matches!(words.get(idx), Some(&"in") | Some(&"out")) {
                    qualifier = words[idx];
                    idx += 1;
                }
                let Some(&ty) = words.get(idx) else { continue };
                if arg.contains('&') && !arg.contains("const") {
                    qualifier = "out";
                }
                if ty == "ShadingData" || ty == "KernelGlobals" {
                    qualifier = "in";
                }
                if !["in", "out", "inout"].contains(&qualifier) {
                    self.report_error(format!("Unknown qualifier '{qualifier}'"));
                }
                if !NODE_FUNCTION_TYPES.contains(&ty) {
                    self.report_error(format!("Invalid type for node function '{ty}'"));
                }
                function.arguments.push((qualifier.to_string(), ty.to_string()));
            }
            self.metadata.functions.push(function);
        }
    }

    pub fn parse_draw_debug(&mut self, str: &str) {
        if DRAW_DEBUG_SKIP_FILES.contains(&self.filename.as_str()) {
            return;
        }
        if str.contains("drw_debug_") {
            self.metadata.builtins.push("drw_debug".to_string());
        }
    }

    pub fn parse_builtins(&mut self, str: &str, pure_glsl: bool) {
        let skip_drw_debug = DRAW_DEBUG_SKIP_FILES.contains(&self.filename.as_str());
        let mut tokens: Vec<&str> = BUILTIN_TOKENS.to_vec();
        if pure_glsl {
            tokens.push("gl_ClipDistance");
        } else {
            tokens.push("drw_debug_");
            if self.with_assert {
                tokens.push("assert");
            }
        }
        for token in tokens {
            if skip_drw_debug && token == "drw_debug_" {
                continue;
            }
            if str.contains(token) {
                self.metadata.builtins.push(token.to_string());
            }
        }
    }

    /// `PipelineGraphic name(&vert, &frag, Constants{.a = 1});` and the
    /// compute form become create-info declarations; the declaration is erased.
    pub fn lower_pipeline_definition(&mut self, str: &str) -> String {
        let mut out = str.to_string();
        for kind in ["PipelineGraphic", "PipelineCompute"] {
            while let Some(pos) = out.find(kind) {
                let rest = &out[pos + kind.len()..];
                let Some(open) = rest.find('(') else { break };
                let name = rest[..open].trim().to_string();
                let Some(close) = matching_paren(&out, pos + kind.len() + open) else { break };
                let params = out[pos + kind.len() + open + 1..close].to_string();
                let args = split_top_level(&params, ',');
                let validate = |arg: &str, errors: &mut Option<String>| -> String {
                    let arg = arg.trim();
                    if arg.starts_with("&&") {
                        *errors = Some("Double function reference, remove '&'".to_string());
                    }
                    let name = arg.trim_start_matches('&').trim();
                    if name.is_empty()
                        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        *errors = Some("Expected function name".to_string());
                    }
                    name.to_string()
                };
                let mut decl = format!("GPU_SHADER_CREATE_INFO({name})\n");
                if kind == "PipelineGraphic" {
                    let vert = args.first().map(|a| validate(a, &mut self.error)).unwrap_or_default();
                    let frag = args.get(1).map(|a| validate(a, &mut self.error)).unwrap_or_default();
                    decl.push_str(&format!(
                        "GRAPHIC_SOURCE(\"{}\")\nVERTEX_FUNCTION(\"{vert}\")\nFRAGMENT_FUNCTION(\"{frag}\")\nADDITIONAL_INFO({vert}_infos_)\nADDITIONAL_INFO({frag}_infos_)\n",
                        self.filename
                    ));
                    decl.push_str(&self.compilation_constants(args.get(2).map(String::as_str)));
                } else {
                    let compute =
                        args.first().map(|a| validate(a, &mut self.error)).unwrap_or_default();
                    decl.push_str(&format!(
                        "COMPUTE_SOURCE(\"{}\")\nCOMPUTE_FUNCTION(\"{compute}\")\nADDITIONAL_INFO({compute}_infos_)\n",
                        self.filename
                    ));
                    decl.push_str(&self.compilation_constants(args.get(1).map(String::as_str)));
                }
                decl.push_str("DO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n");
                self.metadata.create_infos_declarations.push(decl);
                let mut end = close + 1;
                if out[end..].trim_start().starts_with(';') {
                    end += out[end..].len() - out[end..].trim_start().len() + 1;
                }
                out.replace_range(pos..end, "");
            }
        }
        out
    }

    fn compilation_constants(&mut self, constants: Option<&str>) -> String {
        let Some(constants) = constants else { return String::new() };
        let constants = constants.trim();
        if constants.ends_with("{}") {
            self.report_error(
                "Empty brace constructor is an error in Pipeline declaration. Either remove it or add compilation constant values to it.",
            );
            return String::new();
        }
        let Some(open) = constants.find('{') else { return String::new() };
        let Some(close) = constants.rfind('}') else { return String::new() };
        let mut out = String::new();
        for entry in split_top_level(&constants[open + 1..close], ',') {
            let entry = entry.trim().trim_start_matches('.');
            if let Some((name, value)) = entry.split_once('=') {
                let value = value.trim();
                let ty = if value == "true" || value == "false" {
                    "bool"
                } else if value.ends_with('u') {
                    "uint"
                } else {
                    "int"
                };
                out.push_str(&format!(
                    "COMPILATION_CONSTANT({ty}, {}, {value})\n",
                    name.trim()
                ));
            }
        }
        out
    }

    /// `[[vertex]]`/`[[fragment]]`/`[[compute]]` stage guards.
    pub fn lower_stage_function(&mut self, str: &str) -> String {
        let mut out = str.to_string();
        for (attr, define) in [
            ("[[vertex]]", "GPU_VERTEX_SHADER"),
            ("[[fragment]]", "GPU_FRAGMENT_SHADER"),
            ("[[compute]]", "GPU_COMPUTE_SHADER"),
        ] {
            while let Some(pos) = out.find(attr) {
                out.replace_range(pos..pos + attr.len(), "");
                if let Some(open) = out[pos..].find('{').map(|o| pos + o) {
                    if let Some(close) = matching_brace(&out, open) {
                        let line = out[..open].matches('\n').count() + 2;
                        let guard = guarded_scope_text(&format!("defined({define})"), line, None);
                        out.insert_str(close, &guard.1);
                        out.insert_str(open + 1, &guard.0);
                    }
                }
            }
        }
        out
    }

    pub fn lower_host_shared_structures(&mut self, str: &str) -> String {
        // (size, alignment) table for host-shared members.
        let sizes: HashMap<&str, (usize, usize)> = [
            ("float", (4, 4)), ("float2", (8, 8)), ("float4", (16, 16)),
            ("float2x4", (32, 16)), ("float3x4", (48, 16)), ("float4x4", (64, 16)),
            ("bool32_t", (4, 4)), ("int", (4, 4)), ("int2", (8, 8)), ("int4", (16, 16)),
            ("uint", (4, 4)), ("uint2", (8, 8)), ("uint4", (16, 16)), ("string_t", (4, 4)),
            ("packed_float3", (12, 16)), ("packed_int3", (12, 16)), ("packed_uint3", (12, 16)),
        ]
        .into_iter()
        .collect();
        let mut out = String::new();
        let mut rest = str;
        while let Some(pos) = rest.find("[[host_shared]]") {
            let after = &rest[pos + 15..];
            let Some(struct_off) = after.find("struct ") else { break };
            let name_start = struct_off + 7;
            let name: String = after[name_start..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let Some(open) = after.find('{') else { break };
            let Some(close) = matching_brace(after, open) else { break };
            let body = &after[open + 1..close];
            if body.contains(',') && body.split(';').any(|s| s.matches(',').count() > 0 && !s.contains('(')) {
                // Comma declarations are reported upstream; keep checking types.
            }
            let mut offset = 0usize;
            let mut std140 = true;
            for stmt in body.split(';') {
                let words: Vec<&str> = stmt.split_whitespace().collect();
                if words.len() < 2 {
                    continue;
                }
                let ty = words[words.len() - 2];
                for (bad, message) in [
                    ("float3", "use packed_float3 instead of float3 in shared structure"),
                    ("uint3", "use packed_uint3 instead of uint3 in shared structure"),
                    ("int3", "use packed_int3 instead of int3 in shared structure"),
                    ("bool", "bool is not allowed in shared structure, use bool32_t"),
                    ("float4x3", "float4x3 is not allowed in shared structure"),
                    ("float3x3", "float3x3 is not allowed in shared structure"),
                    ("float2x3", "float2x3 is not allowed in shared structure"),
                    ("float4x2", "float4x2 is not allowed in shared structure"),
                    ("float3x2", "float3x2 is not allowed in shared structure"),
                    ("float2x2", "float2x2 is not allowed in shared structure"),
                ] {
                    if ty == bad {
                        self.report_error(message);
                    }
                }
                if ty.contains("char") || ty.contains("short") || ty.contains("half") {
                    self.report_error("Small types are forbidden in shader interfaces.");
                }
                let (size, alignment) = sizes.get(ty).copied().unwrap_or((16, 16));
                let misalign = (alignment - offset % alignment) % alignment;
                if misalign != 0 {
                    self.report_error(format!(
                        "Misaligned member, missing {misalign} padding bytes"
                    ));
                }
                let array_size = stmt
                    .split_once('[')
                    .and_then(|(_, a)| a.split(']').next())
                    .and_then(|n| n.trim().parse::<usize>().ok())
                    .unwrap_or(1);
                if array_size > 1 && size < 16 {
                    std140 = false;
                }
                offset += size * array_size;
            }
            if offset < 32 {
                std140 = offset % 16 == 0;
            } else if offset % 16 != 0 {
                self.report_error(format!(
                    "Alignment issue, missing {} padding bytes",
                    16 - offset % 16
                ));
            }
            out.push_str(&rest[..pos]);
            out.push_str(&format!("#define {name}{LINTED_STRUCT_SUFFIX} {name}\n"));
            if std140 {
                out.push_str(&format!(
                    "#define {name}{LINTED_STRUCT_SUFFIX}{UNIFORM_STRUCT_SUFFIX} {name}\n"
                ));
            }
            out.push_str(&after[struct_off..=close]);
            rest = &after[close + 1..];
        }
        out.push_str(rest);
        out
    }

    pub fn lint_unbraced_statements(&mut self, str: &str) {
        for keyword in ["if", "else if", "for", "while"] {
            let mut from = 0;
            while let Some(pos) = find_word(str, keyword, from) {
                let rest = &str[pos + keyword.len()..];
                if let Some(open) = rest.find('(') {
                    if let Some(close) = matching_paren(str, pos + keyword.len() + open) {
                        let after = str[close + 1..].trim_start();
                        if !after.starts_with('{') && !after.starts_with("[[") {
                            self.report_error(
                                "Missing curly braces after flow control statement.",
                            );
                            return;
                        }
                    }
                }
                from = pos + keyword.len();
            }
        }
        // `else` without braces.
        let mut from = 0;
        while let Some(pos) = find_word(str, "else", from) {
            let after = str[pos + 4..].trim_start();
            if !after.starts_with('{') && !after.starts_with("if") {
                self.report_error("Missing curly braces after flow control statement.");
                return;
            }
            from = pos + 4;
        }
    }

    pub fn lint_reserved_tokens(&mut self, str: &str) {
        for token in RESERVED_TOKENS {
            if find_word(str, token, 0).is_some() {
                self.report_error(format!("{token} is a reserved token"));
                return;
            }
        }
    }

    pub fn lower_noop_keywords(&mut self, str: &str) -> String {
        let mut out = replace_word(str, "inline", "");
        // Access specifiers.
        for access in ["public", "private", "protected"] {
            let mut from = 0;
            while let Some(pos) = find_word(&out, access, from) {
                let after = out[pos + access.len()..].trim_start();
                if after.starts_with(':') && !after.starts_with("::") {
                    let colon = out[pos + access.len()..].find(':').unwrap() + pos + access.len();
                    out.replace_range(pos..colon + 1, "");
                } else {
                    self.report_error("Expecting colon ':' after access specifier");
                    from = pos + access.len();
                }
            }
        }
        // `x.template foo<...>` dependent names.
        out = out.replace(".template ", ".").replace("->template ", "->");
        out
    }

    pub fn lower_designated_initializers(&mut self, str: &str) -> String {
        // `T a = {.x = 1, .y = 2};` -> `T a; a.x = 1; a.y = 2;`
        let mut out = String::new();
        let mut rest = str;
        while let Some(pos) = rest.find("= {.") {
            let before = &rest[..pos];
            let var: String = before
                .trim_end()
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            let open = pos + 2;
            let Some(close) = matching_brace(rest, open) else { break };
            let inner = &rest[open + 1..close];
            if inner.contains('{') {
                self.report_error("Nested initializer lists are not supported");
            }
            out.push_str(&rest[..pos]);
            out.push(';');
            for entry in split_top_level(inner, ',') {
                let entry = entry.trim().trim_start_matches('.');
                if let Some((member, value)) = entry.split_once('=') {
                    out.push_str(&format!(" {var}.{} ={};", member.trim(), value));
                }
            }
            rest = &rest[close + 1..];
            if rest.trim_start().starts_with(';') {
                rest = &rest[rest.len() - rest.trim_start().len() + 1..];
            }
        }
        out.push_str(rest);
        out
    }

    pub fn lower_aggregate_initializers(&mut self, str: &str) -> String {
        const BUILTIN: &[&str] = &[
            "float2", "float3", "float4", "float2x2", "float2x3", "float2x4", "float3x2",
            "float3x3", "float3x4", "float4x2", "float4x3", "float4x4", "int2", "int3", "int4",
            "uint2", "uint3", "uint4", "bool2", "bool3", "bool4",
        ];
        let mut out = String::new();
        let mut rest = str;
        while let Some(open) = rest.find('{') {
            let before = rest[..open].trim_end();
            let ty: String = before
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            let Some(close) = matching_brace(rest, open) else { break };
            let inner = &rest[open + 1..close];
            let is_struct_decl = before.ends_with(&format!("struct {ty}"))
                || before.ends_with(&format!("class {ty}"));
            if ty.is_empty() || is_struct_decl || inner.contains(';') {
                out.push_str(&rest[..=close]);
                rest = &rest[close + 1..];
                continue;
            }
            if BUILTIN.contains(&ty.as_str()) {
                self.report_error(
                    "Aggregate is error prone for built-in vector and matrix types, use constructors instead",
                );
            }
            if inner.trim().is_empty() {
                out.push_str(&rest[..open]);
                out.push_str("_ctor_()");
            } else {
                if inner.contains('{') {
                    self.report_error("Nested anonymous aggregate is not supported");
                }
                let inner = inner.trim().trim_end_matches(',');
                out.push_str(&rest[..open - ty.len()]);
                out.push_str(&format!("_ctor({ty}, {inner} _rotc())"));
            }
            rest = &rest[close + 1..];
        }
        out.push_str(rest);
        out
    }

    pub fn lower_array_initializations(&mut self, str: &str) -> String {
        // `Type name[] = {1, 2};` -> `Type name[2] = ARRAY_T(Type) ARRAY_V(1, 2);`
        let mut out = String::new();
        for line in str.split_inclusive('\n') {
            if let Some(eq) = line.find("= {") {
                let decl = &line[..eq];
                if let Some(open_bracket) = decl.find('[') {
                    let words: Vec<&str> = decl[..open_bracket].split_whitespace().collect();
                    if words.len() >= 2 {
                        let ty = words[words.len() - 2];
                        let close_brace = line.rfind('}').unwrap_or(line.len());
                        let inner = &line[eq + 3..close_brace];
                        if inner.contains('{') {
                            self.report_error("Nested initializer list is not supported.");
                        }
                        let count = if inner.trim().is_empty() {
                            0
                        } else {
                            split_top_level(inner, ',').len()
                        };
                        let size_text = &decl[open_bracket + 1..decl.find(']').unwrap_or(decl.len())];
                        let size = if size_text.trim().is_empty() {
                            if count == 0 {
                                self.report_error("Array size must be greater than zero.");
                            }
                            count.to_string()
                        } else {
                            if size_text.trim() == "0" {
                                self.report_error("Array size must be greater than zero.");
                            }
                            size_text.trim().to_string()
                        };
                        out.push_str(&format!(
                            "{}[{}] = ARRAY_T({}) ARRAY_V({});\n",
                            &decl[..open_bracket],
                            size,
                            ty,
                            inner.trim().trim_end_matches(',')
                        ));
                        continue;
                    }
                }
            }
            out.push_str(line);
        }
        out
    }

    /// Expand default arguments into forwarding overloads.
    pub fn lower_function_default_arguments(&mut self, str: &str) -> String {
        let mut out = String::new();
        let mut rest = str;
        while let Some(open) = rest.find('(') {
            let Some(close) = matching_paren(rest, open) else { break };
            let args_text = &rest[open + 1..close];
            if !args_text.contains('=') {
                out.push_str(&rest[..=close]);
                rest = &rest[close + 1..];
                continue;
            }
            let head = &rest[..open];
            let words: Vec<&str> = head.split_whitespace().collect();
            if words.len() < 2 {
                out.push_str(&rest[..=close]);
                rest = &rest[close + 1..];
                continue;
            }
            let (fn_type, fn_name) = (words[words.len() - 2], words[words.len() - 1]);
            let line = rest[..open].matches('\n').count() + 1;
            let args = split_top_level(args_text, ',');
            let mut decls: Vec<String> = Vec::new();
            let mut names: Vec<String> = Vec::new();
            let mut overloads: Vec<String> = Vec::new();
            for arg in &args {
                match arg.split_once('=') {
                    None => {
                        decls.push(arg.trim().to_string());
                        names.push(
                            arg.split_whitespace().last().unwrap_or("").trim_start_matches('&').to_string(),
                        );
                    }
                    Some((decl, value)) => {
                        let decl = decl.trim();
                        let arg_name =
                            decl.split_whitespace().last().unwrap_or("").trim_start_matches('&');
                        let mut call_args = names.clone();
                        call_args.push(value.trim().to_string());
                        let mut call = format!("{fn_name}({});", call_args.join(", "));
                        if fn_type != "void" {
                            call = format!("return {call}");
                        }
                        overloads.push(format!(
                            "{fn_type} {fn_name}({})\n{{\n#line {line}\n  {call}\n}}\n",
                            decls.join(", ")
                        ));
                        decls.push(strip_whitespace(decl).to_string());
                        names.push(arg_name.to_string());
                    }
                }
            }
            // Emit the full declaration without defaults, then overloads in
            // reverse order after the body (approximated: right after decl).
            out.push_str(head);
            out.push('(');
            out.push_str(&decls.join(", "));
            out.push(')');
            rest = &rest[close + 1..];
            if let Some(body_open) = rest.find('{') {
                if let Some(body_close) = matching_brace(rest, body_open) {
                    out.push_str(&rest[..=body_close]);
                    out.push('\n');
                    for overload in overloads.iter().rev() {
                        out.push_str(overload);
                    }
                    rest = &rest[body_close + 1..];
                    continue;
                }
            }
        }
        out.push_str(rest);
        out
    }

    pub fn lower_reference_variables(&mut self, str: &str) -> String {
        // `const Type &name = expr;` -> erase decl, substitute uses.
        let mut out = String::new();
        let mut substitutions: Vec<(String, String)> = Vec::new();
        for line in str.split_inclusive('\n') {
            let trimmed = line.trim();
            let mut handled = false;
            if trimmed.contains(" &") && trimmed.contains('=') && trimmed.ends_with(';') {
                if let Some((decl, expr)) = trimmed.split_once('=') {
                    let words: Vec<&str> = decl.split_whitespace().collect();
                    if words.len() >= 2 {
                        let name = words[words.len() - 1].trim_start_matches('&');
                        let expr = expr.trim().trim_end_matches(';').trim();
                        if expr.contains("++") || expr.contains("--") {
                            self.report_error("Reference definitions cannot have side effects.");
                        }
                        const ALLOWED: &[&str] = &[
                            "specialization_constant_get", "push_constant_get", "interface_get",
                            "resource_table_get", "attribute_get", "buffer_get", "srt_access",
                            "sampler_get", "image_get",
                        ];
                        if expr.contains('(')
                            && !ALLOWED.iter().any(|f| expr.starts_with(f))
                        {
                            self.report_error(
                                "Reference definitions cannot contain function calls.",
                            );
                        }
                        substitutions.push((name.to_string(), expr.to_string()));
                        handled = true;
                    }
                }
            }
            if !handled {
                let mut line = line.to_string();
                for (name, expr) in &substitutions {
                    line = replace_word(&line, name, expr);
                }
                out.push_str(&line);
            }
        }
        out
    }

    pub fn lint_global_scope_constants(&mut self, str: &str) {
        let mut depth = 0i32;
        for line in str.lines() {
            let trimmed = line.trim();
            if depth == 0 && trimmed.starts_with("const ") && trimmed.contains('=') {
                self.report_error(
                    "Global scope constant expression found. These get allocated per-thread in MSL. Use Macro's or uniforms instead.",
                );
                return;
            }
            depth += trimmed.matches('{').count() as i32;
            depth -= trimmed.matches('}').count() as i32;
        }
    }

    pub fn static_array_size(&mut self, array_text: &str, fallback: i64) -> i64 {
        let inner = array_text.trim().trim_start_matches('[').trim_end_matches(']').trim();
        match inner.parse::<i64>() {
            Ok(value) => value,
            Err(_) => {
                if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit()) {
                    self.report_error("Invalid array size, expecting integer literal");
                }
                fallback
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Free-standing pass implementations (text stand-ins).                */

pub fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

pub fn is_word_byte(b: u8) -> bool {
    (b as char).is_ascii_alphanumeric() || b == b'_'
}

pub fn find_word(src: &str, word: &str, from: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = from;
    while i + word.len() <= bytes.len() {
        if &src[i..i + word.len()] == word
            && (i == 0 || !is_word_byte(bytes[i - 1]))
            && (i + word.len() >= bytes.len() || !is_word_byte(bytes[i + word.len()]))
        {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub fn replace_word(src: &str, word: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(pos) = find_word(src, word, cursor) {
        out.push_str(&src[cursor..pos]);
        out.push_str(replacement);
        cursor = pos + word.len();
    }
    out.push_str(&src[cursor..]);
    out
}

pub fn matching_brace(src: &str, open: usize) -> Option<usize> {
    matching_delimiter(src, open, '{', '}')
}

pub fn matching_paren(src: &str, open: usize) -> Option<usize> {
    matching_delimiter(src, open, '(', ')')
}

fn matching_delimiter(src: &str, open: usize, open_c: char, close_c: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in src.char_indices().skip(open) {
        if c == open_c {
            depth += 1;
        } else if c == close_c {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

pub fn split_top_level(text: &str, separator: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            _ if c == separator && depth == 0 => {
                out.push(text[start..i].to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    let last = text[start..].trim();
    if !last.is_empty() {
        out.push(text[start..].to_string());
    }
    out
}

/// Remove trailing whitespace per line; optionally leading blank lines.
pub fn cleanup_whitespace(str: &str, do_leading: bool) -> String {
    let mut out: String = str
        .split_inclusive('\n')
        .map(|line| {
            let (content, newline) =
                line.strip_suffix('\n').map(|c| (c, "\n")).unwrap_or((line, ""));
            format!("{}{}", content.trim_end_matches([' ', '\t', '\r']), newline)
        })
        .collect();
    if do_leading {
        out = out.trim_start_matches([' ', '\n']).to_string();
    }
    out
}

pub fn get_create_info_placeholder(name: &str) -> String {
    let mut placeholder = String::new();
    for kind in ["RES_PASS", "RES_BATCH", "RES_GEOMETRY", "RES_SHARED_VARS"] {
        placeholder.push_str(&format!(
            "#ifdef CREATE_INFO_{kind}_{name}\nCREATE_INFO_{kind}_{name}\n#endif\n"
        ));
    }
    placeholder
}

pub fn has_pragma(str: &str, pragma: &str) -> bool {
    str.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed
            .strip_prefix('#')
            .map(|rest| rest.trim_start().starts_with(&format!("pragma {pragma}")))
            .unwrap_or(false)
    })
}

/// Remove `#pragma once`, `#pragma runtime_generated`, `#include "..."`.
pub fn lower_preprocessor(str: &str) -> String {
    let mut out = String::new();
    for line in str.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let drop = trimmed.starts_with("#pragma once")
            || trimmed.starts_with("#pragma runtime_generated")
            || (trimmed.starts_with("#include") && trimmed.contains('"'));
        if !drop {
            out.push_str(line);
        }
    }
    out
}

/// `.xyz()` -> `.xyz` for swizzle names (length 2..=4, xyzw or rgba).
pub fn lower_swizzle_methods(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(pos) = rest.find(".") {
        let after = &rest[pos + 1..];
        let name_len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let name = &after[..name_len];
        let is_swizzle = name.len() > 1
            && name.len() <= 4
            && (name.chars().all(|c| "xyzw".contains(c))
                || name.chars().all(|c| "rgba".contains(c)));
        if is_swizzle && after[name_len..].starts_with("()") {
            out.push_str(&rest[..pos + 1 + name_len]);
            rest = &after[name_len + 2..];
        } else {
            out.push_str(&rest[..pos + 1]);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// `0b1001` -> `9` (keeping a trailing `u`).
pub fn lower_binary_literals(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    loop {
        let pos = ["0b", "0B"].iter().filter_map(|p| rest.find(p)).min();
        let Some(pos) = pos else {
            out.push_str(rest);
            return out;
        };
        let digits_start = pos + 2;
        let digits_len = rest[digits_start..]
            .find(|c: char| c != '0' && c != '1')
            .unwrap_or(rest.len() - digits_start);
        if digits_len == 0 {
            out.push_str(&rest[..digits_start]);
            rest = &rest[digits_start..];
            continue;
        }
        let value =
            i64::from_str_radix(&rest[digits_start..digits_start + digits_len], 2).unwrap_or(0);
        let suffix = if rest[digits_start + digits_len..].starts_with('u') { "u" } else { "" };
        out.push_str(&rest[..pos]);
        out.push_str(&format!("{value}{suffix}"));
        rest = &rest[digits_start + digits_len + suffix.len()..];
    }
}

pub fn lower_classes(str: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(pos) = find_word(str, "class", cursor) {
        if str[..pos].trim_end().ends_with("enum") {
            out.push_str(&str[cursor..pos + 5]);
            cursor = pos + 5;
            continue;
        }
        out.push_str(&str[cursor..pos]);
        out.push_str("struct ");
        cursor = pos + 5;
    }
    out.push_str(&str[cursor..]);
    out
}

/// Name unnamed parameters `_0`, `_1`, ... in function declarations.
pub fn lower_namesless_parameters(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(open) = rest.find('(') {
        let Some(close) = matching_paren(rest, open) else { break };
        let head = &rest[..open];
        let args_text = &rest[open + 1..close];
        let looks_like_function = head
            .split_whitespace()
            .last()
            .map(|w| w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(false)
            && !head.trim_end().ends_with("PipelineGraphic")
            && !head.trim_end().ends_with("PipelineCompute");
        out.push_str(head);
        out.push('(');
        if looks_like_function && !args_text.trim().is_empty() {
            let mut i = 0;
            let args: Vec<String> = split_top_level(args_text, ',')
                .into_iter()
                .map(|arg| {
                    let arg = arg.trim();
                    let (decl, array) = match arg.find('[') {
                        Some(a) => (&arg[..a], &arg[a..]),
                        None => (arg, ""),
                    };
                    let words: Vec<&str> = decl.split_whitespace().collect();
                    let nameless = words.len() == 1
                        || words.last() == Some(&"&")
                        || words.last() == Some(&"const");
                    if nameless {
                        let named = format!("{} _{i}{array}", decl.trim_end());
                        i += 1;
                        named
                    } else {
                        arg.to_string()
                    }
                })
                .collect();
            out.push_str(&args.join(", "));
        } else {
            out.push_str(args_text);
        }
        out.push(')');
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

pub fn lower_trailing_comma_in_list(str: &str) -> String {
    str.replace(",}", "}").replace(", }", " }")
}

/// `int a, b;` -> `int a; int b;` inside struct bodies.
pub fn lower_comma_separated_declarations(str: &str) -> String {
    let mut out = String::new();
    for line in str.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.ends_with(';') && trimmed.contains(',') && !trimmed.contains('(') {
            let decl = trimmed.trim_end_matches(';');
            let parts = split_top_level(decl, ',');
            if parts.len() > 1 {
                let first_words: Vec<&str> = parts[0].split_whitespace().collect();
                if first_words.len() >= 2 {
                    let ty = first_words[..first_words.len() - 1].join(" ");
                    let indent = &line[..line.len() - line.trim_start().len()];
                    out.push_str(indent);
                    out.push_str(parts[0].trim());
                    out.push(';');
                    for part in &parts[1..] {
                        out.push_str(&format!(" {ty} {};", part.trim()));
                    }
                    out.push('\n');
                    continue;
                }
            }
        }
        out.push_str(line);
    }
    out
}

/// `assert(cond)` -> guarded printf, or erased.
pub fn lower_assert(str: &str, filename: &str, with_assert: bool) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(pos) = find_word(rest, "assert", 0) {
        let after = &rest[pos + 6..];
        let Some(open) = after.find('(') else { break };
        let Some(close) = matching_paren(rest, pos + 6 + open) else { break };
        out.push_str(&rest[..pos]);
        if with_assert {
            let condition = rest[pos + 6 + open + 1..close].trim();
            let escaped = condition.replace('%', "%%").replace('\\', "\\\\").replace('"', "\\\"");
            let line = rest[..pos].matches('\n').count() + 1;
            out.push_str(&format!(
                "if (!({condition})) {{ printf(\"Assertion failed: {escaped}, file {filename}, line {line}, thread (%u,%u,%u).\\n\", GPU_THREAD.x, GPU_THREAD.y, GPU_THREAD.z); }}"
            ));
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Add `int _pad;` to empty structs.
pub fn lower_empty_struct(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(open) = rest.find('{') {
        let Some(close) = matching_brace(rest, open) else { break };
        let head = &rest[..open];
        let is_struct = head.trim_end().split_whitespace().rev().nth(1) == Some("struct")
            || head.trim_end().split_whitespace().rev().nth(1) == Some("class");
        let body = &rest[open + 1..close];
        let has_decl = body.contains(';');
        out.push_str(&rest[..=open]);
        if is_struct && !has_decl {
            out.push_str("int _pad;");
        }
        out.push_str(body);
        out.push('}');
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Guard text inserted at scope start/end by `guarded_scope_mutation`.
pub fn guarded_scope_text(
    condition: &str,
    line: usize,
    fn_type: Option<&str>,
) -> (String, String) {
    let start = format!("\n#if {condition}\n#line {line}\n");
    let mut end = String::new();
    if let Some(ty) = fn_type {
        if ty != "void" {
            const TRIVIAL: &[&str] = &[
                "float", "float2", "float3", "float4", "int", "int2", "int3", "int4", "uint",
                "uint2", "uint3", "uint4", "float2x2", "float2x3", "float2x4", "float3x2",
                "float3x3", "float3x4", "float4x2", "float4x3", "float4x4", "bool",
            ];
            let value = if TRIVIAL.contains(&ty) {
                format!("{ty}(0)")
            } else {
                format!("{ty}{{}}")
            };
            end.push_str(&format!("#else\n#line {line}\n  return {value};\n"));
        }
    }
    end.push_str("#endif\n");
    (start, end)
}

/// `TEST(name, x) { EXPECT_EQ(a, b); }` -> SSBO assignments.
pub fn lower_tests(str: &str, prefix: &str) -> String {
    let mut out = str.to_string();
    let mut test_id = 0usize;
    while let Some(pos) = find_word(&out, "TEST", 0) {
        let Some(open) = out[pos..].find('(').map(|o| pos + o) else { break };
        let Some(close) = matching_paren(&out, open) else { break };
        let Some(body_open) = out[close..].find('{').map(|o| close + o) else { break };
        out.replace_range(pos..body_open, "");
        // Rewrite EXPECT_* calls in the body.
        let mut search_from = pos;
        while let Some(expect) = out[search_from..].find("EXPECT_").map(|o| search_from + o) {
            let line = out[..expect].matches('\n').count() + 1;
            let Some(call_open) = out[expect..].find('(').map(|o| expect + o) else { break };
            let Some(call_close) = matching_paren(&out, call_open) else { break };
            out.insert_str(
                call_close + 1,
                &format!("; {prefix}out_test[{test_id}].line = {line}"),
            );
            out.insert_str(expect, &format!("{prefix}out_test[{test_id}] = "));
            test_id += 1;
            search_from = call_close + 1;
        }
        break;
    }
    out
}

/// `return {1, 2};` -> `return T{1, 2};` (designated: via `_tmp`).
pub fn lower_implicit_return_types(str: &str) -> String {
    // Simplified: needs the enclosing return type; handled by caller data in
    // the token version. Here `return {` becomes `return _implicit{` marker
    // is avoided: only designated form is rewritten when type is known via
    // a preceding `/*ret:T*/` annotation is not upstream, so this is a
    // no-op text pass kept for pipeline completeness.
    let _ = str;
    str.to_string()
}

/// `int a{1};` -> `int a = int{1};`, `int a = {1};` -> `int a = int{1};`
pub fn lower_initializer_implicit_types(str: &str) -> String {
    let mut out = String::new();
    for line in str.split_inclusive('\n') {
        let trimmed = line.trim();
        let mut handled = false;
        if trimmed.ends_with("};") {
            if let Some(open) = trimmed.find('{') {
                let decl = trimmed[..open].trim().trim_end_matches('=').trim();
                let words: Vec<&str> = decl.split_whitespace().collect();
                if words.len() >= 2 {
                    let ty = words[words.len() - 2];
                    let indent = &line[..line.len() - line.trim_start().len()];
                    out.push_str(&format!(
                        "{indent}{decl} = {ty}{};\n",
                        &trimmed[open..trimmed.len() - 1]
                    ));
                    handled = true;
                }
            }
        }
        if !handled {
            out.push_str(line);
        }
    }
    out
}

pub fn strip_whitespace(str: &str) -> &str {
    str.trim_end_matches([' ', '\n'])
}

/// Collapse redundant `#line` directives (noop / off-by-one / off-by-two,
/// and consecutive directives without filename).
pub fn cleanup_line_directives(str: &str) -> String {
    let lines: Vec<&str> = str.split_inclusive('\n').collect();
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("#line ") {
            let mut parts = rest.split_whitespace();
            if let Some(value) = parts.next().and_then(|v| v.parse::<i64>().ok()) {
                let has_filename = parts.next().is_some();
                if !has_filename {
                    let current = i as i64 + 1;
                    let next_is_directive = lines
                        .get(i + 1)
                        .map(|l| l.trim_start().starts_with("#line "))
                        .unwrap_or(false);
                    if next_is_directive {
                        continue;
                    }
                    if current == value {
                        continue;
                    }
                    if current == value - 1 {
                        continue;
                    }
                    if current == value - 2 {
                        out.push('\n');
                        continue;
                    }
                }
            }
        }
        out.push_str(line);
    }
    out
}

/// Collapse 3+ newlines into 2 plus a `#line` for the following line.
pub fn cleanup_empty_lines(str: &str) -> String {
    let mut out = String::new();
    let mut newline_run = 0usize;
    let mut line = 1usize;
    for c in str.chars() {
        if c == '\n' {
            newline_run += 1;
            line += 1;
            if newline_run <= 2 {
                out.push(c);
            }
        } else {
            if newline_run > 2 {
                out.push_str(&format!("#line {}\n", line - 1));
            }
            newline_run = 0;
            out.push(c);
        }
    }
    out
}

/// `mat2(x)` -> `__mat2x2(x)` etc. for MSL compatibility (pyGPU).
pub fn matrix_constructor_mutation(str: &str) -> String {
    if !str.contains("mat") {
        return str.to_string();
    }
    // Single pass over whole identifiers, mirroring upstream's token
    // check: only a constructor name token immediately before `(` is
    // rewritten. Sequential `str::replace` passes re-matched their own
    // output (`mat2(` -> `__mat2x2(`, then `mat2x2(` matched inside it,
    // yielding `____mat2x2(`), and also rewrote names embedded in longer
    // identifiers such as `my_mat4x4(`.
    let mut out = String::with_capacity(str.len());
    let mut chars = str.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if !(c.is_ascii_alphabetic() || c == '_') {
            out.push(c);
            continue;
        }
        let mut end = start + c.len_utf8();
        while let Some(&(i, next)) = chars.peek() {
            if !(next.is_ascii_alphanumeric() || next == '_') {
                break;
            }
            end = i + next.len_utf8();
            chars.next();
        }
        let word = &str[start..end];
        let replacement = match word {
            "mat2" | "mat2x2" => Some("__mat2x2"),
            "mat3" | "mat3x3" => Some("__mat3x3"),
            "mat4" | "mat4x4" => Some("__mat4x4"),
            _ => None,
        };
        let is_call = str[end..].trim_start().starts_with('(');
        out.push_str(match replacement {
            Some(name) if is_call => name,
            _ => word,
        });
    }
    out
}

/// `Type &name` argument -> `inout Type name`; `const Type &name` -> by value.
pub fn lower_reference_arguments(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(open) = rest.find('(') {
        let Some(close) = matching_paren(rest, open) else { break };
        out.push_str(&rest[..=open]);
        let args: Vec<String> = split_top_level(&rest[open + 1..close], ',')
            .into_iter()
            .map(|arg| {
                let arg = arg.trim();
                if let Some((decl, name)) = arg.rsplit_once('&') {
                    let decl = decl.trim();
                    let name = name.trim().trim_start_matches('(').trim_end_matches(')');
                    if let Some(ty) = decl.strip_prefix("const ") {
                        return format!("{} {}", ty.trim(), name);
                    }
                    if !decl.is_empty() && !decl.contains('=') {
                        return format!("inout {decl} {name}");
                    }
                }
                arg.to_string()
            })
            .collect();
        out.push_str(&args.join(", "));
        out.push(')');
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// `out float var[2]` -> `_ref(float, var)[2]`.
pub fn lower_argument_qualifiers(str: &str) -> String {
    let mut out = String::new();
    for line in str.split_inclusive('\n') {
        let mut line = line.to_string();
        for qualifier in ["inout ", "out "] {
            if let Some(pos) = line.find(qualifier) {
                let rest = &line[pos + qualifier.len()..];
                let words: Vec<&str> = rest.split_whitespace().collect();
                if words.len() >= 2 {
                    let ty = words[0];
                    let name = words[1].trim_end_matches([';', ',', ')']);
                    let (name, array) = match name.find('[') {
                        Some(a) => (&name[..a], &name[a..]),
                        None => (name, ""),
                    };
                    let replacement = format!("_ref({ty}, {name}){array}");
                    let end = pos + qualifier.len() + rest.find(name).unwrap_or(0) + name.len() + array.len();
                    line.replace_range(pos..end, &replacement);
                }
            }
        }
        out.push_str(&line);
    }
    out
}

/// `textureGather(t, c, 1)` -> `textureGather1(t, c)`.
pub fn lower_gather_component(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(pos) = find_word(rest, "textureGather", 0) {
        let Some(open) = rest[pos..].find('(').map(|o| pos + o) else { break };
        let Some(close) = matching_paren(rest, open) else { break };
        let args = split_top_level(&rest[open + 1..close], ',');
        out.push_str(&rest[..pos]);
        if args.len() >= 2 {
            let last = args[args.len() - 1].trim();
            if last.chars().all(|c| c.is_ascii_digit()) && !last.is_empty() {
                // Upstream erases `, <component>` in place, leaving the
                // remaining arguments with their original single spacing;
                // trim each split argument before re-joining so the space
                // after each comma is not duplicated.
                let kept: Vec<&str> =
                    args[..args.len() - 1].iter().map(|a| a.trim()).collect();
                out.push_str(&format!("textureGather{}({})", last, kept.join(", ")));
                rest = &rest[close + 1..];
                continue;
            }
        }
        out.push_str(&rest[pos..=close]);
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// `out float foo` -> `out float _out_sta foo _out_end` (legacy GLSL).
pub fn argument_decorator_macro_injection(str: &str) -> String {
    let mut out = String::new();
    for line in str.split_inclusive('\n') {
        let mut line = line.to_string();
        for qualifier in ["out", "inout", "in", "shared"] {
            let needle = format!("{qualifier} ");
            if let Some(pos) = line.find(&needle) {
                let rest = &line[pos + needle.len()..];
                let words: Vec<&str> = rest.split_whitespace().collect();
                if words.len() >= 2 {
                    let ty = words[0];
                    let name = words[1].trim_end_matches([';', ',', ')', '[']);
                    let replacement =
                        format!("{qualifier} {ty} _{qualifier}_sta {name} _{qualifier}_end ");
                    let end = pos + needle.len() + rest.find(name).unwrap_or(0) + name.len();
                    line.replace_range(pos..end, &replacement);
                    break;
                }
            }
        }
        out.push_str(&line);
    }
    out
}

/// `= float[2](0.0, 0.0)` -> `= ARRAY_T(float) ARRAY_V(0.0, 0.0)`.
pub fn array_constructor_macro_injection(str: &str) -> String {
    let mut out = String::new();
    let mut rest = str;
    while let Some(pos) = rest.find("= ") {
        let after = &rest[pos + 2..];
        let ty_len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        if after[ty_len..].starts_with('[') {
            if let Some(close) = after.find(']') {
                if after[close + 1..].starts_with('(') {
                    out.push_str(&rest[..pos + 2]);
                    out.push_str(&format!("ARRAY_T({}) ARRAY_V", &after[..ty_len]));
                    rest = &after[close + 1..];
                    continue;
                }
            }
        }
        out.push_str(&rest[..pos + 2]);
        rest = after;
    }
    out.push_str(rest);
    out
}

pub fn line_directive_prefix(filename: &str) -> String {
    format!("#line 1 \"{filename}\"\n")
}

/// Hash set helper kept for parity with upstream unordered_set usage.
pub fn reserved_token_set() -> HashSet<&'static str> {
    RESERVED_TOKENS.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn processor(src: &str, file: &str, language: Language) -> SourceProcessor {
        SourceProcessor::new(src, file, language, vec![])
    }

    #[test]
    fn remove_comments_preserves_lines() {
        let mut p = processor("", "a.bsl.hh", Language::Bsl);
        let out = p.remove_comments("int x; // hi\n/* multi\nline */ int y;");
        assert!(!out.contains("hi") && !out.contains("multi"));
        assert_eq!(out.matches('\n').count(), 2);
        let mut p = processor("", "a.bsl.hh", Language::Bsl);
        p.remove_comments("/* unterminated");
        assert_eq!(p.error.as_deref(), Some("Malformed multi-line comment."));
    }

    #[test]
    fn glsl_pipeline() {
        let mut p = processor("shared float tmp;\nvoid f(out float x) { x = gl_FragCoord.x; }", "a.glsl", Language::Glsl);
        let result = p.convert_glsl();
        assert!(result.source.starts_with("#line 1 \"a.glsl\"\n"), "{}", result.source);
        assert!(result.metadata.shared_variables.iter().any(|(t, n)| t == "float" && n == "tmp"));
        assert!(result.metadata.builtins.iter().any(|b| b == "gl_FragCoord"));
        assert!(result.source.contains("_out_sta"), "{}", result.source);
    }

    #[test]
    fn disabled_code_and_includes() {
        let mut p = processor(
            "#pragma once\n#include \"b.hh\"\n#ifndef GPU_SHADER\nint host;\n#else\nint gpu;\n#endif\n#if 0\nint dead;\n#endif\n",
            "a.bsl.hh",
            Language::Bsl,
        );
        let result = p.convert_bsl_legacy(Metadata::default());
        assert!(result.source.contains("int gpu;"), "{}", result.source);
        assert!(!result.source.contains("int host;"));
        assert!(!result.source.contains("int dead;"));
        assert_eq!(result.metadata.dependencies, vec!["b.hh".to_string()]);
    }

    #[test]
    fn small_passes() {
        assert_eq!(lower_binary_literals("int x = 0b1001u;"), "int x = 9u;");
        assert_eq!(lower_swizzle_methods("v.xyz() + v.x()"), "v.xyz + v.x()");
        assert_eq!(lower_gather_component("textureGather(t, c, 1)"), "textureGather1(t, c)");
        assert_eq!(matrix_constructor_mutation("mat2(x)"), "__mat2x2(x)");
        assert_eq!(
            array_constructor_macro_injection("x = float[2](0.0, 0.0);"),
            "x = ARRAY_T(float) ARRAY_V(0.0, 0.0);"
        );
        assert_eq!(lower_trailing_comma_in_list("{1, 2,}"), "{1, 2}");
        assert!(get_create_info_placeholder("Res").contains("CREATE_INFO_RES_PASS_Res"));
    }

    #[test]
    fn pipeline_and_host_shared() {
        let mut p = processor("", "a.bsl.hh", Language::Bsl);
        let out = p.lower_pipeline_definition(
            "PipelineGraphic MyPipe(&vert, &frag, Constants{.use = 1u, .flag = true});",
        );
        assert!(out.trim().is_empty(), "{out}");
        let decl = &p.metadata.create_infos_declarations[0];
        assert!(decl.contains("GPU_SHADER_CREATE_INFO(MyPipe)"), "{decl}");
        assert!(decl.contains("COMPILATION_CONSTANT(uint, use, 1u)"), "{decl}");
        assert!(decl.contains("COMPILATION_CONSTANT(bool, flag, true)"), "{decl}");

        let mut p = processor("", "a.bsl.hh", Language::Bsl);
        let out = p.lower_host_shared_structures(
            "[[host_shared]] struct S { float4 a; float b; float c; float d; float e; };",
        );
        assert!(out.contains("#define S_host_shared_ S"), "{out}");
        assert!(!out.contains("[[host_shared]]"));
    }

    #[test]
    fn lints_and_unknown_language() {
        let mut p = processor("void f() { if (x) y(); }", "a.bsl.hh", Language::Bsl);
        p.lint_unbraced_statements(&p.source.clone());
        assert!(p.error.unwrap().contains("curly braces"));
        let mut p = processor("vec2 v;", "a.bsl.hh", Language::Bsl);
        p.lint_reserved_tokens(&p.source.clone());
        assert!(p.error.unwrap().contains("reserved token"));
        let mut p = processor("", "a.txt", Language::Unknown);
        let result = p.convert(Metadata::default());
        assert_eq!(result.error.as_deref(), Some("Unknown file type"));
    }

    #[test]
    fn cleanup_passes() {
        assert_eq!(cleanup_whitespace("int x;   \nint y;\t\n", false), "int x;\nint y;\n");
        let out = cleanup_empty_lines("a\n\n\n\nb");
        assert!(out.contains("#line"), "{out}");
        assert_eq!(strip_whitespace("abc  \n"), "abc");
        assert_eq!(line_directive_prefix("a.hh"), "#line 1 \"a.hh\"\n");
    }
}

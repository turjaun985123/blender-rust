//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/processor.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Declares `language_from_filename` and the `SourceProcessor` class: its
//! constants, fields, nested `SourceManager`/`Result`, and the full private
//! pass catalogue (cleanup / parsing / linting / lowering / legacy /
//! utilities), modelled as a [`Pass`] enum with categories so the sibling
//! `processor_cc.rs` pipelines can be expressed as data. Metadata, parser
//! and symbol-table types are local stand-ins.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/processor.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 499;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: SourceProcessor declaration, constants, Result/SourceManager and pass catalogue mirrored; metadata/parser/symbol-table types are local stand-ins, pass bodies are in processor_cc.rs and sibling files";

/// Shader source languages (`enums.hh`), values in upstream order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Language {
    Unknown = 0,
    /// Shared header.
    Cpp,
    /// Metal Shading Language.
    Msl,
    /// OpenGL Shading Language.
    Glsl,
    /// Blender Shading Language.
    Bsl,
    /// Legacy create-info files.
    Info,
    /// GLSL plus partial C++ features (templates, references, includes).
    BlenderGlsl,
    /// Output intermediate language.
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

/// Stand-in for `metadata::Source`: the collections the processor fills.
#[derive(Debug, Default, Clone)]
pub struct MetadataSource {
    pub dependencies: Vec<String>,
    pub create_infos_dependencies: Vec<String>,
    pub create_infos: Vec<String>,
    pub create_infos_declarations: Vec<String>,
    pub create_infos_defines: Vec<String>,
    pub symbol_table: Vec<Symbol>,
    pub template_definitions: Vec<TemplateDefinition>,
    pub functions: Vec<FunctionFormat>,
    pub builtins: Vec<String>,
    pub shared_variables: Vec<(String, String)>,
    pub printf_formats: Vec<(u32, String)>,
    pub resource_tables: Vec<String>,
    pub vertex_inputs: Vec<String>,
    pub stage_interfaces: Vec<String>,
    pub fragment_outputs: Vec<String>,
    pub fragment_inputs: Vec<String>,
    pub visited_files: Vec<String>,
}

#[derive(Debug, Default, Clone)]
pub struct Symbol {
    pub identifier: String,
    pub name_space: String,
    pub is_struct: bool,
    pub members: Vec<(String, String)>,
    pub definition_line: u32,
}

#[derive(Debug, Default, Clone)]
pub struct TemplateDefinition {
    pub identifier: String,
    pub name_space: String,
    pub definition: String,
    pub filepath: String,
    pub definition_line: u32,
    pub is_struct: bool,
    pub is_method: bool,
}

#[derive(Debug, Default, Clone)]
pub struct FunctionFormat {
    pub name: String,
    pub arguments: Vec<(String, String)>, // (qualifier, type)
}

/// Stand-in error report (`parser::ErrorHandler::Error`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessorError {
    pub message: String,
    pub full_report: String,
}

impl ProcessorError {
    pub fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        Self { full_report: message.clone(), message }
    }
}

/// Pass categories, mirroring the header's section comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassCategory {
    Convert,
    Cleanup,
    Parsing,
    Linting,
    Lowering,
    LegacyGlsl,
    Utility,
}

/// Every private method declared by `SourceProcessor`, in header order.
/// Sibling files implement several of these (`string.cc`, `struct.cc`,
/// `template.cc`, `resource_table.cc`, ...); the rest live in
/// `processor.cc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pass {
    ConvertBsl,
    ConvertInfo,
    ConvertGlsl,
    ConvertMsl,
    ConvertBslLegacy,
    // Cleanup
    RemoveComments,
    DisabledCodeMutation,
    CleanupWhitespace,
    CleanupLineDirectives,
    CleanupEmptyLines,
    // Parsing
    ParseDefines,
    ParseLocalSymbols,
    ParseLegacyCreateInfo,
    ParseIncludes,
    ParsePragmaRuntimeGenerated,
    ParseLibraryFunctions,
    ParseLibraryFunctionsAst,
    ParseBuiltins,
    ParseDrawDebug,
    ThreadgroupVariablesParseAndRemove,
    ScanExternalSymbols,
    // Linting
    LintUnbracedStatements,
    LintReservedTokens,
    LintAttributes,
    LintAttributesAst,
    LintGlobalScopeConstants,
    LintGlobalScopeConstantsAst,
    LintConstructors,
    LintForwardDeclaredStructs,
    LintPragmaOnce,
    // Lowering
    LowerNoopAttributes,
    LowerNameslessParameters,
    LowerNameslessParametersAst,
    LowerTemplateDependentNames,
    LowerTemplates,
    LowerTemplateCalls,
    LowerTemplateCallsAst,
    LowerTemplateSpecialization,
    LowerLoopUnroll,
    LowerStaticBranch,
    LowerNamespaces,
    LowerBslToIl,
    LowerUsing,
    LowerScopeResolutionOperators,
    LowerPreprocessor,
    LowerPreprocessorAst,
    LowerSwizzleMethods,
    LowerSwizzleMethodsAst,
    LowerBinaryLiterals,
    LowerPrintf,
    LowerAssert,
    LowerAssertAst,
    LowerResourceTable,
    LowerStringsSequences,
    LowerStringsSequencesAst,
    LowerStrings,
    LowerClasses,
    LowerDefaultConstructors,
    LowerImplicitMember,
    LowerMethodDefinitions,
    LowerThisKeyword,
    LowerEmptyStruct,
    LowerMethodCalls,
    LowerConstructors,
    LowerStructuredBindings,
    LowerPipelineDefinition,
    LowerStageFunction,
    LowerSrtArguments,
    LowerResourceAccessFunctions,
    LowerEnums,
    LowerEnumsAst,
    LowerAttributeSequences,
    LowerAttributeSequencesAst,
    LowerHostSharedStructures,
    LowerNoopKeywords,
    LowerNoopKeywordsAst,
    LowerTrailingCommaInList,
    LowerTrailingCommaInListAst,
    LowerCommaSeparatedDeclarations,
    LowerImplicitReturnTypes,
    LowerImplicitReturnTypesAst,
    LowerInitializerImplicitTypes,
    LowerInitializerImplicitTypesAst,
    LowerDesignatedInitializers,
    LowerAggregateInitializers,
    LowerAggregateInitializersAst,
    LowerArrayInitializations,
    LowerFunctionDefaultArguments,
    LowerMethodForwardDeclaration,
    LowerUnions,
    LowerUnionAccessorTemplates,
    LowerUnionAccessorTemplatesAst,
    LowerUnionSetters,
    LowerBitfieldSetters,
    LowerSrtAccessorTemplates,
    LowerSrtAccessorTemplatesAst,
    LowerSrtMemberAccess,
    LowerEntryPoints,
    LowerEntryPointsSignature,
    LowerReferenceVariables,
    LowerReferenceArguments,
    LowerArgumentQualifiers,
    LowerGatherComponent,
    LowerTests,
    LowerResourceMacroPlaceholderAst,
    // Legacy GLSL passes
    ArgumentDecoratorMacroInjection,
    ArrayConstructorMacroInjection,
    MatrixConstructorMutation,
    // Utilities
    StaticArraySize,
    ProcessTemplateStruct,
    ProcessTemplateFunction,
    LowerPreTemplate,
    LowerTemplateInstantiation,
    ParseTemplateDefinition,
    ParseNamespaceSymbols,
    TemplateFullSpecifiedName,
    HasPragma,
    StripWhitespace,
    TemplateArgumentsMangle,
    GetCreateInfoPlaceholder,
    GuardedScopeMutation,
    LineDirectivePrefix,
}

impl Pass {
    pub fn name(self) -> &'static str {
        use Pass::*;
        match self {
            ConvertBsl => "convert_bsl",
            ConvertInfo => "convert_info",
            ConvertGlsl => "convert_glsl",
            ConvertMsl => "convert_msl",
            ConvertBslLegacy => "convert_bsl_legacy",
            RemoveComments => "remove_comments",
            DisabledCodeMutation => "disabled_code_mutation",
            CleanupWhitespace => "cleanup_whitespace",
            CleanupLineDirectives => "cleanup_line_directives",
            CleanupEmptyLines => "cleanup_empty_lines",
            ParseDefines => "parse_defines",
            ParseLocalSymbols => "parse_local_symbols",
            ParseLegacyCreateInfo => "parse_legacy_create_info",
            ParseIncludes => "parse_includes",
            ParsePragmaRuntimeGenerated => "parse_pragma_runtime_generated",
            ParseLibraryFunctions => "parse_library_functions",
            ParseLibraryFunctionsAst => "parse_library_functions_ast",
            ParseBuiltins => "parse_builtins",
            ParseDrawDebug => "parse_draw_debug",
            ThreadgroupVariablesParseAndRemove => "threadgroup_variables_parse_and_remove",
            ScanExternalSymbols => "scan_external_symbols",
            LintUnbracedStatements => "lint_unbraced_statements",
            LintReservedTokens => "lint_reserved_tokens",
            LintAttributes => "lint_attributes",
            LintAttributesAst => "lint_attributes_ast",
            LintGlobalScopeConstants => "lint_global_scope_constants",
            LintGlobalScopeConstantsAst => "lint_global_scope_constants_ast",
            LintConstructors => "lint_constructors",
            LintForwardDeclaredStructs => "lint_forward_declared_structs",
            LintPragmaOnce => "lint_pragma_once",
            LowerNoopAttributes => "lower_noop_attributes",
            LowerNameslessParameters => "lower_namesless_parameters",
            LowerNameslessParametersAst => "lower_namesless_parameters_ast",
            LowerTemplateDependentNames => "lower_template_dependent_names",
            LowerTemplates => "lower_templates",
            LowerTemplateCalls => "lower_template_calls",
            LowerTemplateCallsAst => "lower_template_calls_ast",
            LowerTemplateSpecialization => "lower_template_specialization",
            LowerLoopUnroll => "lower_loop_unroll",
            LowerStaticBranch => "lower_static_branch",
            LowerNamespaces => "lower_namespaces",
            LowerBslToIl => "lower_bsl_to_il",
            LowerUsing => "lower_using",
            LowerScopeResolutionOperators => "lower_scope_resolution_operators",
            LowerPreprocessor => "lower_preprocessor",
            LowerPreprocessorAst => "lower_preprocessor_ast",
            LowerSwizzleMethods => "lower_swizzle_methods",
            LowerSwizzleMethodsAst => "lower_swizzle_methods_ast",
            LowerBinaryLiterals => "lower_binary_literals",
            LowerPrintf => "lower_printf",
            LowerAssert => "lower_assert",
            LowerAssertAst => "lower_assert_ast",
            LowerResourceTable => "lower_resource_table",
            LowerStringsSequences => "lower_strings_sequences",
            LowerStringsSequencesAst => "lower_strings_sequences_ast",
            LowerStrings => "lower_strings",
            LowerClasses => "lower_classes",
            LowerDefaultConstructors => "lower_default_constructors",
            LowerImplicitMember => "lower_implicit_member",
            LowerMethodDefinitions => "lower_method_definitions",
            LowerThisKeyword => "lower_this_keyword",
            LowerEmptyStruct => "lower_empty_struct",
            LowerMethodCalls => "lower_method_calls",
            LowerConstructors => "lower_constructors",
            LowerStructuredBindings => "lower_structured_bindings",
            LowerPipelineDefinition => "lower_pipeline_definition",
            LowerStageFunction => "lower_stage_function",
            LowerSrtArguments => "lower_srt_arguments",
            LowerResourceAccessFunctions => "lower_resource_access_functions",
            LowerEnums => "lower_enums",
            LowerEnumsAst => "lower_enums_ast",
            LowerAttributeSequences => "lower_attribute_sequences",
            LowerAttributeSequencesAst => "lower_attribute_sequences_ast",
            LowerHostSharedStructures => "lower_host_shared_structures",
            LowerNoopKeywords => "lower_noop_keywords",
            LowerNoopKeywordsAst => "lower_noop_keywords_ast",
            LowerTrailingCommaInList => "lower_trailing_comma_in_list",
            LowerTrailingCommaInListAst => "lower_trailing_comma_in_list_ast",
            LowerCommaSeparatedDeclarations => "lower_comma_separated_declarations",
            LowerImplicitReturnTypes => "lower_implicit_return_types",
            LowerImplicitReturnTypesAst => "lower_implicit_return_types_ast",
            LowerInitializerImplicitTypes => "lower_initializer_implicit_types",
            LowerInitializerImplicitTypesAst => "lower_initializer_implicit_types_ast",
            LowerDesignatedInitializers => "lower_designated_initializers",
            LowerAggregateInitializers => "lower_aggregate_initializers",
            LowerAggregateInitializersAst => "lower_aggregate_initializers_ast",
            LowerArrayInitializations => "lower_array_initializations",
            LowerFunctionDefaultArguments => "lower_function_default_arguments",
            LowerMethodForwardDeclaration => "lower_method_forward_declaration",
            LowerUnions => "lower_unions",
            LowerUnionAccessorTemplates => "lower_union_accessor_templates",
            LowerUnionAccessorTemplatesAst => "lower_union_accessor_templates_ast",
            LowerUnionSetters => "lower_union_setters",
            LowerBitfieldSetters => "lower_bitfield_setters",
            LowerSrtAccessorTemplates => "lower_srt_accessor_templates",
            LowerSrtAccessorTemplatesAst => "lower_srt_accessor_templates_ast",
            LowerSrtMemberAccess => "lower_srt_member_access",
            LowerEntryPoints => "lower_entry_points",
            LowerEntryPointsSignature => "lower_entry_points_signature",
            LowerReferenceVariables => "lower_reference_variables",
            LowerReferenceArguments => "lower_reference_arguments",
            LowerArgumentQualifiers => "lower_argument_qualifiers",
            LowerGatherComponent => "lower_gather_component",
            LowerTests => "lower_tests",
            LowerResourceMacroPlaceholderAst => "lower_resource_macro_placeholder_ast",
            ArgumentDecoratorMacroInjection => "argument_decorator_macro_injection",
            ArrayConstructorMacroInjection => "array_constructor_macro_injection",
            MatrixConstructorMutation => "matrix_constructor_mutation",
            StaticArraySize => "static_array_size",
            ProcessTemplateStruct => "process_template_struct",
            ProcessTemplateFunction => "process_template_function",
            LowerPreTemplate => "lower_pre_template",
            LowerTemplateInstantiation => "lower_template_instantiation",
            ParseTemplateDefinition => "parse_template_definition",
            ParseNamespaceSymbols => "parse_namespace_symbols",
            TemplateFullSpecifiedName => "template_full_specified_name",
            HasPragma => "has_pragma",
            StripWhitespace => "strip_whitespace",
            TemplateArgumentsMangle => "template_arguments_mangle",
            GetCreateInfoPlaceholder => "get_create_info_placeholder",
            GuardedScopeMutation => "guarded_scope_mutation",
            LineDirectivePrefix => "line_directive_prefix",
        }
    }

    pub fn category(self) -> PassCategory {
        use Pass::*;
        match self {
            ConvertBsl | ConvertInfo | ConvertGlsl | ConvertMsl | ConvertBslLegacy => {
                PassCategory::Convert
            }
            RemoveComments | DisabledCodeMutation | CleanupWhitespace | CleanupLineDirectives
            | CleanupEmptyLines => PassCategory::Cleanup,
            ParseDefines | ParseLocalSymbols | ParseLegacyCreateInfo | ParseIncludes
            | ParsePragmaRuntimeGenerated | ParseLibraryFunctions | ParseLibraryFunctionsAst
            | ParseBuiltins | ParseDrawDebug | ThreadgroupVariablesParseAndRemove
            | ScanExternalSymbols => PassCategory::Parsing,
            LintUnbracedStatements | LintReservedTokens | LintAttributes | LintAttributesAst
            | LintGlobalScopeConstants | LintGlobalScopeConstantsAst | LintConstructors
            | LintForwardDeclaredStructs | LintPragmaOnce => PassCategory::Linting,
            ArgumentDecoratorMacroInjection | ArrayConstructorMacroInjection
            | MatrixConstructorMutation => PassCategory::LegacyGlsl,
            StaticArraySize | ProcessTemplateStruct | ProcessTemplateFunction | LowerPreTemplate
            | LowerTemplateInstantiation | ParseTemplateDefinition | ParseNamespaceSymbols
            | TemplateFullSpecifiedName | HasPragma | StripWhitespace | TemplateArgumentsMangle
            | GetCreateInfoPlaceholder | GuardedScopeMutation | LineDirectivePrefix => {
                PassCategory::Utility
            }
            _ => PassCategory::Lowering,
        }
    }
}

/// Owns the parsers created for includes; hands out include ids.
#[derive(Debug, Default)]
pub struct SourceManager {
    pub parsers: Vec<String>,
    include_id: i32,
}

impl SourceManager {
    pub fn new_source(&mut self) -> usize {
        self.parsers.push(String::new());
        self.parsers.len() - 1
    }
    /// To be called after all own includes of a file have been processed.
    pub fn include_id_get(&mut self) -> i32 {
        let id = self.include_id;
        self.include_id += 1;
        id
    }
}

/// Shader source preprocessor that mutates shader sources into cross-API
/// source for the GPU backends.
#[derive(Debug, Clone)]
pub struct SourceProcessor {
    pub source: String,
    pub filepath: String,
    pub filename: String,
    pub metadata: MetadataSource,
    /// Files that can be used in include directives.
    pub file_list: Vec<String>,
    pub language: Language,
    pub error: Option<ProcessorError>,
}

impl SourceProcessor {
    /// Cannot use `__` (reserved symbols on some compilers).
    pub const NAMESPACE_SEPARATOR: &'static str = "_";
    /// Prefix for member functions so they do not clash with locals.
    pub const METHOD_CALL_PREFIX: &'static str = "_";
    pub const LINTED_STRUCT_SUFFIX: &'static str = "_host_shared_";
    pub const UNIFORM_STRUCT_SUFFIX: &'static str = "uniform_";

    pub fn new(source: &str, filepath: &str, language: Language, file_list: Vec<String>) -> Self {
        let filename = filepath.rsplit('/').next().unwrap_or(filepath).to_string();
        Self {
            source: source.to_string(),
            filepath: filepath.to_string(),
            filename,
            metadata: MetadataSource::default(),
            file_list,
            language,
            error: None,
        }
    }

    pub fn report_error(&mut self, message: impl Into<String>) {
        if self.error.is_none() {
            self.error = Some(ProcessorError::new(message));
        }
    }

    /// String hashes are output inside GLSL and must fit 32 bits:
    /// fold the 64-bit metadata hash (FNV-1a stand-in) in half.
    pub fn hash_string(s: &str) -> u32 {
        let hash_64 = metadata_hash(s);
        (hash_64 ^ (hash_64 >> 32)) as u32
    }
}

/// Stand-in for `metadata::hash` (FNV-1a 64).
pub fn metadata_hash(s: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in s.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Conversion result: intermediate-language source plus parsed metadata.
#[derive(Debug, Default, Clone)]
pub struct Result {
    pub source: String,
    pub metadata: MetadataSource,
    pub error: Option<ProcessorError>,
}

/// External defines threaded through include scanning.
pub type ExternalDefines = HashMap<String, String>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_detection_order() {
        assert_eq!(language_from_filename("a.msl"), Language::Msl);
        assert_eq!(language_from_filename("a.glsl"), Language::Glsl);
        assert_eq!(language_from_filename("a.bsl.hh"), Language::Bsl);
        assert_eq!(language_from_filename("a_infos.hh"), Language::Info);
        assert_eq!(language_from_filename("a.hh"), Language::Cpp);
        assert_eq!(language_from_filename("a.txt"), Language::Unknown);
    }

    #[test]
    fn processor_fields_and_constants() {
        let p = SourceProcessor::new("src", "gpu/shaders/a.bsl.hh", Language::Bsl, vec![]);
        assert_eq!(p.filename, "a.bsl.hh");
        assert_eq!(SourceProcessor::NAMESPACE_SEPARATOR, "_");
        assert_eq!(SourceProcessor::LINTED_STRUCT_SUFFIX, "_host_shared_");
        assert_eq!(SourceProcessor::UNIFORM_STRUCT_SUFFIX, "uniform_");
    }

    #[test]
    fn pass_catalogue() {
        assert_eq!(Pass::LowerSrtMemberAccess.name(), "lower_srt_member_access");
        assert_eq!(Pass::LintReservedTokens.category(), PassCategory::Linting);
        assert_eq!(Pass::MatrixConstructorMutation.category(), PassCategory::LegacyGlsl);
        assert_eq!(Pass::ParseIncludes.category(), PassCategory::Parsing);
    }

    #[test]
    fn source_manager_ids() {
        let mut manager = SourceManager::default();
        assert_eq!(manager.new_source(), 0);
        assert_eq!(manager.include_id_get(), 0);
        assert_eq!(manager.include_id_get(), 1);
    }

    #[test]
    fn hash_is_stable_and_32_bit() {
        assert_eq!(SourceProcessor::hash_string("abc"), SourceProcessor::hash_string("abc"));
        assert_ne!(SourceProcessor::hash_string("abc"), SourceProcessor::hash_string("abd"));
    }
}

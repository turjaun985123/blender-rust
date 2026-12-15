//! BSL diagnostics: the diagnostic code catalogue with its message
//! templates, a tiny `{}`/`{N}` formatter (std::format is unavailable on
//! the minimum macOS target upstream), error/note plumbing, and the
//! value-or-error result types used across the shader tool. AST nodes and
//! tokens are location stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/diagnostic.hh";
pub const ORIGINAL_LINES: u32 = 902;
pub const STATUS: &str = "written";

/// Minimal formatting: sequential `{}` and positional `{N}` placeholders.
/// Out-of-range or malformed placeholders are left in the output verbatim.
pub mod mini_fmt {
    pub fn format(fmt: &str, args: &[String]) -> String {
        let bytes = fmt.as_bytes();
        let mut result = String::with_capacity(fmt.len() + 16 * args.len());
        let mut auto_idx = 0usize;
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'{' && i + 1 < bytes.len() {
                if bytes[i + 1] == b'}' {
                    if auto_idx < args.len() {
                        result.push_str(&args[auto_idx]);
                        auto_idx += 1;
                    }
                    i += 2;
                    continue;
                }
                if let Some(end) = fmt[i + 1..].find('}') {
                    let num = &fmt[i + 1..i + 1 + end];
                    if !num.is_empty() && num.bytes().all(|c| c.is_ascii_digit()) {
                        if let Ok(idx) = num.parse::<usize>() {
                            if idx < args.len() {
                                result.push_str(&args[idx]);
                                i += end + 2;
                                continue;
                            }
                        }
                    }
                }
            }
            // Push one full UTF-8 char.
            let ch_len = utf8_len(bytes[i]);
            result.push_str(&fmt[i..i + ch_len]);
            i += ch_len;
        }
        result
    }

    fn utf8_len(first: u8) -> usize {
        match first {
            0x00..=0x7F => 1,
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            _ => 4,
        }
    }

    /// Convenience wrapper taking displayable arguments.
    pub fn format_args(fmt: &str, args: &[&dyn std::fmt::Display]) -> String {
        let strings: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        format(fmt, &strings)
    }
}

/// Every diagnostic the BSL front end can raise, in upstream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Diag {
    CompilerErrorADLOnTypesNotAllowed,
    CompilerErrorInvalidFunctionLookup,
    CompilerErrorMemberFuncNoClass,
    CompilerErrorChildScopeNotFound,
    AnonymousUnionNotSupportedAtNamespaceScope,
    ArrayMultidimensionalImplicitSize,
    ArrayMultidimensionalNotSupported,
    ArrayNeedsSizeOrInitializer,
    ArraySizeMustBeGreaterThanZero,
    ArraySizeNotConstantExpression,
    ArraySizeNotConstantForDefaultInitialization,
    ArrayTypeOperand,
    AttributeOnlyEntryPointsCanUseIn,
    AttributeOnlyEntryPointsCanUseOut,
    AttributeNotAllowedInComp,
    AutoTypeMultipleExpressions,
    AutoTypeNestedInitializer,
    AutoTypeCannotBeDeduced,
    BitFieldNotIntegral,
    BitFieldSizeNegative,
    BitFieldSizeTooLarge,
    BitFieldSizeNull,
    BitFieldNotSingleDeclarator,
    CapacityArrayDimensionMismatch,
    CapacityArrayImplicitSize,
    ConditionAttributeDeclaredHere,
    ConditionAttributeMultiple,
    ConditionAttributeNotChecked,
    ConditionAttributeNotOnResource,
    ConditionAttributeUnsupported,
    ConditionAttributeNotConstant,
    CompilationConstantRedefinition,
    CompilationConstantPreviousDecl,
    ConstexprDivisionByZero,
    ConstexprGlobalNonStatic,
    ConstexprIfConditionNotConstexpr,
    ConstexprIntegerOverflow,
    ConstexprMemberNonStatic,
    ConstexprShiftNegative,
    ConstexprShiftTooLarge,
    ConstexprVarMustBeInitializedByConstantExpr,
    ConstexprVarMustBeInitializedByCorrectType,
    ConstexprVarMustBeValidType,
    ConstexprVarMustNotBeArray,
    ResourceTableDeclarationAlreadyOfType,
    EmptyClassNotSupportedInBuffer,
    EntryPointVoidReturn,
    ExpectedArrayMemberInitializer,
    ExpectedColon,
    ExpectedDesignatedInitializer,
    ExpectedEntryPointResourceAttribute,
    ExpectedImageFormat,
    ExpectedNParametersForAttribute,
    ExpectedOneTypename,
    ExpectedParenthesis,
    ExpectedRangeParametersForAttribute,
    ExpectedScalarInitializer,
    ExpectedResourceDefinitionOfType,
    ExpectedResourceOfEitherType,
    ExpectedResourceOfType,
    ExpectedResourceTableInitializer,
    ExpectedResourceConst,
    ExpectedResourceNonConst,
    ExpectedComputeShaderEntryPoint,
    ExpectedFragmentShaderEntryPoint,
    ExpectedVertexShaderEntryPoint,
    ExpectedTypedExpression,
    ExprCannotContainFunctionCalls,
    ExprNotIntegralConstant,
    FieldDesignatorNotFound,
    FieldDesignatorOutOfOrder,
    FunctionCallNotAllowedInReferenceDefinition,
    FunctionOutOfClassDefinition,
    FunctionSwizzleReservedName,
    ImplicitPadding12BytesArrayElement,
    ImplicitPaddingArrayElementStd140,
    ImplicitPaddingAtEndOfStruct,
    ImplicitPaddingBeforeMember,
    InitializerListAnonymous,
    InitializerListArray,
    InitializerListBaseClass,
    InitializerListBitfield,
    InitializerListNoSelfReference,
    InitializerListRequiresExplicitType,
    InitializerListUnion,
    InliningNoDefinition,
    InvalidBinaryOperands,
    InvalidExprTypeChecker,
    InvalidExprTypeCodegen,
    InvalidInlinedFunctionLocation,
    InvalidNumberLiteral,
    InvalidResourceTypeForResourceTableClass,
    InvalidSubscript,
    InvalidUnaryArgumentType,
    InvalidPointerCast,
    InvalidVirtualFunctionCall,
    MissingParameterForCall,
    OperatorAddressOfUnsupported,
    OperatorCalledIsNotFunction,
    OperatorTokenInvalid,
    OperatorInvalidIndirection,
    OperatorInvalidPointer,
    OperatorInvalidTernary,
    OperatorBitfieldInvalid,
    OverloadAmbiguous,
    OverloadNotFound,
    NonConstVariableInExpr,
    NoteDeclarationUnionRequested,
    NoteInDeclarationOfVariable,
    NoteInDesignatedInitializerList,
    NoteInInitializerList,
    NoteInInliningOf,
    NoteInStorageBufferDeclaration,
    NoteInUniformBufferDeclaration,
    NoteInstantiationClassTemplateRequested,
    NoteInstantiationFuncTemplateRequested,
    NotePreviousDefinition,
    ParserTrailingInput,
    PointerMultiIndirection,
    PointerArithmetic,
    PointerDeclIsInitializerList,
    PointerNeedsInitialization,
    PointerMixedVarDecl,
    PointerNotResource,
    InliningRecursive,
    Redefinition,
    RedefinitionFunction,
    RedefinitionOfEntryPointFunction,
    RedefinitionTemplate,
    ReferenceCannotBindNonConstSubscript,
    ReferenceCannotBindSideEffect,
    ReferenceCannotBindTemporary,
    ReferenceMixedVarDecl,
    ReferenceTypeMismatch,
    ReferenceVariableRequiresInitializer,
    ResourceAttributesIncompatibleEntryPoint,
    ResourceAttributesOnlyOnEntryPointArgs,
    ResourceTableConstructorNotAllowed,
    ResourceTableMustBeReference,
    ResourcesNotAllowedInAnonymousStruct,
    ResourceOutOfClassDeclaration,
    ReturnOutsideFunction,
    StaticBranchConstexprIfNotAllowed,
    StaticBranchMissingPrevious,
    StaticBranchRequiredByPrevious,
    StaticDataMemberNotAllowed,
    StructuredBindingNotEnoughNames,
    StructuredBindingTooManyNames,
    StructInitializerExcessElement,
    SubscriptNotInt,
    TemplateInvalidArg,
    TemplateMissingArgument,
    TemplateMissingExplicitArguments,
    TemplateMissingParentClassInstantiation,
    TemplateMissingInstantiation,
    TemplateMissingDefinition,
    TemplateMissingParameters,
    TemplateMissingParametersForType,
    TemplateParameterCountMismatch,
    TemplateParameterNotConstexpr,
    TypeNotAllowedInStorageBuffer,
    TypeNotAllowedInUniformAndStorageBuffer,
    TypeNotAllowedInUniformBufferImplicitPadding,
    TypeNotConvertibleToBool,
    UnionArrayUnsupported,
    UnionMatrixUnsupported,
    UnknownAttribute,
    UnknownClassInstantiation,
    UnknownFunction,
    UnknownIdentifier,
    UnknownMember,
    UnknownTypeName,
    UnknownTypeNameWithArg,
    UnknownVariable,
    UnrolledLoopCommaOperator,
    UnrolledLoopInvalidExpression,
    UnrolledLoopMissingAssignment,
    UnrolledLoopMissingInit,
    UnrolledLoopMultipleVariables,
    UnrolledLoopMustAssignToVar,
    UnrolledLoopNonIntVar,
    UnrolledLoopNotConstexpr,
    UnrolledLoopTooManyIterations,
    UnsupportedSymbolInExpr,
    UnsupportedDecltypeInExpr,
    UnsupportedDefaultedBody,
    UnsupportedDefaultMemberInitializerNotExpression,
    UnsupportedDeletedBody,
    UnsupportedDoubleLiteral,
    UnsupportedPureVirtualFunctionBody,
    UnsupportedDefaultMemberInitializerInUnion,
    UsingNamespaceNotSupported,
}

impl Diag {
    pub const ALL: &[Diag] = &[
        Diag::CompilerErrorADLOnTypesNotAllowed, Diag::CompilerErrorInvalidFunctionLookup,
        Diag::CompilerErrorMemberFuncNoClass, Diag::CompilerErrorChildScopeNotFound,
        Diag::AnonymousUnionNotSupportedAtNamespaceScope,
        Diag::ArrayMultidimensionalImplicitSize, Diag::ArrayMultidimensionalNotSupported,
        Diag::ArrayNeedsSizeOrInitializer, Diag::ArraySizeMustBeGreaterThanZero,
        Diag::ArraySizeNotConstantExpression, Diag::ArraySizeNotConstantForDefaultInitialization,
        Diag::ArrayTypeOperand, Diag::AttributeOnlyEntryPointsCanUseIn,
        Diag::AttributeOnlyEntryPointsCanUseOut, Diag::AttributeNotAllowedInComp,
        Diag::AutoTypeMultipleExpressions, Diag::AutoTypeNestedInitializer,
        Diag::AutoTypeCannotBeDeduced, Diag::BitFieldNotIntegral, Diag::BitFieldSizeNegative,
        Diag::BitFieldSizeTooLarge, Diag::BitFieldSizeNull, Diag::BitFieldNotSingleDeclarator,
        Diag::CapacityArrayDimensionMismatch, Diag::CapacityArrayImplicitSize,
        Diag::ConditionAttributeDeclaredHere, Diag::ConditionAttributeMultiple,
        Diag::ConditionAttributeNotChecked, Diag::ConditionAttributeNotOnResource,
        Diag::ConditionAttributeUnsupported, Diag::ConditionAttributeNotConstant,
        Diag::CompilationConstantRedefinition, Diag::CompilationConstantPreviousDecl,
        Diag::ConstexprDivisionByZero, Diag::ConstexprGlobalNonStatic,
        Diag::ConstexprIfConditionNotConstexpr, Diag::ConstexprIntegerOverflow,
        Diag::ConstexprMemberNonStatic, Diag::ConstexprShiftNegative,
        Diag::ConstexprShiftTooLarge, Diag::ConstexprVarMustBeInitializedByConstantExpr,
        Diag::ConstexprVarMustBeInitializedByCorrectType, Diag::ConstexprVarMustBeValidType,
        Diag::ConstexprVarMustNotBeArray, Diag::ResourceTableDeclarationAlreadyOfType,
        Diag::EmptyClassNotSupportedInBuffer, Diag::EntryPointVoidReturn,
        Diag::ExpectedArrayMemberInitializer, Diag::ExpectedColon,
        Diag::ExpectedDesignatedInitializer, Diag::ExpectedEntryPointResourceAttribute,
        Diag::ExpectedImageFormat, Diag::ExpectedNParametersForAttribute,
        Diag::ExpectedOneTypename, Diag::ExpectedParenthesis,
        Diag::ExpectedRangeParametersForAttribute, Diag::ExpectedScalarInitializer,
        Diag::ExpectedResourceDefinitionOfType, Diag::ExpectedResourceOfEitherType,
        Diag::ExpectedResourceOfType, Diag::ExpectedResourceTableInitializer,
        Diag::ExpectedResourceConst, Diag::ExpectedResourceNonConst,
        Diag::ExpectedComputeShaderEntryPoint, Diag::ExpectedFragmentShaderEntryPoint,
        Diag::ExpectedVertexShaderEntryPoint, Diag::ExpectedTypedExpression,
        Diag::ExprCannotContainFunctionCalls, Diag::ExprNotIntegralConstant,
        Diag::FieldDesignatorNotFound, Diag::FieldDesignatorOutOfOrder,
        Diag::FunctionCallNotAllowedInReferenceDefinition, Diag::FunctionOutOfClassDefinition,
        Diag::FunctionSwizzleReservedName, Diag::ImplicitPadding12BytesArrayElement,
        Diag::ImplicitPaddingArrayElementStd140, Diag::ImplicitPaddingAtEndOfStruct,
        Diag::ImplicitPaddingBeforeMember, Diag::InitializerListAnonymous,
        Diag::InitializerListArray, Diag::InitializerListBaseClass,
        Diag::InitializerListBitfield, Diag::InitializerListNoSelfReference,
        Diag::InitializerListRequiresExplicitType, Diag::InitializerListUnion,
        Diag::InliningNoDefinition, Diag::InvalidBinaryOperands, Diag::InvalidExprTypeChecker,
        Diag::InvalidExprTypeCodegen, Diag::InvalidInlinedFunctionLocation,
        Diag::InvalidNumberLiteral, Diag::InvalidResourceTypeForResourceTableClass,
        Diag::InvalidSubscript, Diag::InvalidUnaryArgumentType, Diag::InvalidPointerCast,
        Diag::InvalidVirtualFunctionCall, Diag::MissingParameterForCall,
        Diag::OperatorAddressOfUnsupported, Diag::OperatorCalledIsNotFunction,
        Diag::OperatorTokenInvalid, Diag::OperatorInvalidIndirection,
        Diag::OperatorInvalidPointer, Diag::OperatorInvalidTernary,
        Diag::OperatorBitfieldInvalid, Diag::OverloadAmbiguous, Diag::OverloadNotFound,
        Diag::NonConstVariableInExpr, Diag::NoteDeclarationUnionRequested,
        Diag::NoteInDeclarationOfVariable, Diag::NoteInDesignatedInitializerList,
        Diag::NoteInInitializerList, Diag::NoteInInliningOf,
        Diag::NoteInStorageBufferDeclaration, Diag::NoteInUniformBufferDeclaration,
        Diag::NoteInstantiationClassTemplateRequested,
        Diag::NoteInstantiationFuncTemplateRequested, Diag::NotePreviousDefinition,
        Diag::ParserTrailingInput, Diag::PointerMultiIndirection, Diag::PointerArithmetic,
        Diag::PointerDeclIsInitializerList, Diag::PointerNeedsInitialization,
        Diag::PointerMixedVarDecl, Diag::PointerNotResource, Diag::InliningRecursive,
        Diag::Redefinition, Diag::RedefinitionFunction, Diag::RedefinitionOfEntryPointFunction,
        Diag::RedefinitionTemplate, Diag::ReferenceCannotBindNonConstSubscript,
        Diag::ReferenceCannotBindSideEffect, Diag::ReferenceCannotBindTemporary,
        Diag::ReferenceMixedVarDecl, Diag::ReferenceTypeMismatch,
        Diag::ReferenceVariableRequiresInitializer,
        Diag::ResourceAttributesIncompatibleEntryPoint,
        Diag::ResourceAttributesOnlyOnEntryPointArgs, Diag::ResourceTableConstructorNotAllowed,
        Diag::ResourceTableMustBeReference, Diag::ResourcesNotAllowedInAnonymousStruct,
        Diag::ResourceOutOfClassDeclaration, Diag::ReturnOutsideFunction,
        Diag::StaticBranchConstexprIfNotAllowed, Diag::StaticBranchMissingPrevious,
        Diag::StaticBranchRequiredByPrevious, Diag::StaticDataMemberNotAllowed,
        Diag::StructuredBindingNotEnoughNames, Diag::StructuredBindingTooManyNames,
        Diag::StructInitializerExcessElement, Diag::SubscriptNotInt, Diag::TemplateInvalidArg,
        Diag::TemplateMissingArgument, Diag::TemplateMissingExplicitArguments,
        Diag::TemplateMissingParentClassInstantiation, Diag::TemplateMissingInstantiation,
        Diag::TemplateMissingDefinition, Diag::TemplateMissingParameters,
        Diag::TemplateMissingParametersForType, Diag::TemplateParameterCountMismatch,
        Diag::TemplateParameterNotConstexpr, Diag::TypeNotAllowedInStorageBuffer,
        Diag::TypeNotAllowedInUniformAndStorageBuffer,
        Diag::TypeNotAllowedInUniformBufferImplicitPadding, Diag::TypeNotConvertibleToBool,
        Diag::UnionArrayUnsupported, Diag::UnionMatrixUnsupported, Diag::UnknownAttribute,
        Diag::UnknownClassInstantiation, Diag::UnknownFunction, Diag::UnknownIdentifier,
        Diag::UnknownMember, Diag::UnknownTypeName, Diag::UnknownTypeNameWithArg,
        Diag::UnknownVariable, Diag::UnrolledLoopCommaOperator,
        Diag::UnrolledLoopInvalidExpression, Diag::UnrolledLoopMissingAssignment,
        Diag::UnrolledLoopMissingInit, Diag::UnrolledLoopMultipleVariables,
        Diag::UnrolledLoopMustAssignToVar, Diag::UnrolledLoopNonIntVar,
        Diag::UnrolledLoopNotConstexpr, Diag::UnrolledLoopTooManyIterations,
        Diag::UnsupportedSymbolInExpr, Diag::UnsupportedDecltypeInExpr,
        Diag::UnsupportedDefaultedBody, Diag::UnsupportedDefaultMemberInitializerNotExpression,
        Diag::UnsupportedDeletedBody, Diag::UnsupportedDoubleLiteral,
        Diag::UnsupportedPureVirtualFunctionBody,
        Diag::UnsupportedDefaultMemberInitializerInUnion, Diag::UsingNamespaceNotSupported
    ];

    /// Message template for this diagnostic (may contain `{}`/`{N}`).
    pub fn message(self) -> &'static str {
        match self {
            Diag::CompilerErrorADLOnTypesNotAllowed => "Cannot use ADL on types",
            Diag::CompilerErrorInvalidFunctionLookup => "Compiler error: invalid function lookup",
            Diag::CompilerErrorMemberFuncNoClass => "Compiler error: member function has no class",
            Diag::CompilerErrorChildScopeNotFound => "Compiler error: non-existing child scope",
            Diag::AnonymousUnionNotSupportedAtNamespaceScope => "Anonymous unions at namespace or global scope are not supported",
            Diag::ArrayMultidimensionalImplicitSize => "Multi-dimensional arrays cannot have implicit size",
            Diag::ArrayMultidimensionalNotSupported => "Multi-dimensional arrays are not supported",
            Diag::ArrayNeedsSizeOrInitializer => "Definition of variable with array type needs an explicit size or an initializer",
            Diag::ArraySizeMustBeGreaterThanZero => "Array size must be greater than zero",
            Diag::ArraySizeNotConstantExpression => "Array size is not a constant expression",
            Diag::ArraySizeNotConstantForDefaultInitialization => "Array of type '{}' with default member initializers needs a constant size",
            Diag::ArrayTypeOperand => "Invalid operand of array type",
            Diag::AttributeOnlyEntryPointsCanUseIn => "Only entry points can use 'in' attribute",
            Diag::AttributeOnlyEntryPointsCanUseOut => "Only entry points can use 'out' attribute",
            Diag::AttributeNotAllowedInComp => "'{}' attribute is only allowed in vertex and fragment shaders",
            Diag::AutoTypeMultipleExpressions => "Initializer for variable '{}' with type 'auto' contains multiple expressions",
            Diag::AutoTypeNestedInitializer => "Cannot deduce type for variable '{}' with type 'auto' from nested initializer list",
            Diag::AutoTypeCannotBeDeduced => "Cannot deduce actual type for variable '{}' with type 'auto'",
            Diag::BitFieldNotIntegral => "Bit-field has non-integral type '{}'",
            Diag::BitFieldSizeNegative => "Width of bit-field ({} bits) is negative",
            Diag::BitFieldSizeTooLarge => "Width of bit-field ({} bits) exceeds the width of its type",
            Diag::BitFieldSizeNull => "Width of bit-field is zero",
            Diag::BitFieldNotSingleDeclarator => "Bitfields must have single declarator",
            Diag::CapacityArrayDimensionMismatch => "Runtime capacity can only be specified for one dimensional array",
            Diag::CapacityArrayImplicitSize => "Runtime capacity requires the array to be sized to its maximum size",
            Diag::ConditionAttributeDeclaredHere => "Unmatched condition declared here",
            Diag::ConditionAttributeMultiple => "Only one condition attribute is allowed",
            Diag::ConditionAttributeNotChecked => "Access to conditional resource '{}' needs to have matching 'static_branch' condition",
            Diag::ConditionAttributeNotOnResource => "Condition attribute is only allowed on resources declaration",
            Diag::ConditionAttributeUnsupported => "Condition attribute is not compatible with resource type '{}'",
            Diag::ConditionAttributeNotConstant => "Condition attribute references '{}' which is neither constexpr nor a compilation constant",
            Diag::CompilationConstantRedefinition => "Redefinition of compilation constant '{}'",
            Diag::CompilationConstantPreviousDecl => "Previous definition is here",
            Diag::ConstexprDivisionByZero => "Division by zero during constexpr evaluation",
            Diag::ConstexprGlobalNonStatic => "Non-static global variable cannot be constexpr; did you intend to make it static?",
            Diag::ConstexprIfConditionNotConstexpr => "Constexpr if condition is not a constant expression",
            Diag::ConstexprIntegerOverflow => "Integer overflow during constexpr evaluation",
            Diag::ConstexprMemberNonStatic => "Non-static data member cannot be constexpr; did you intend to make it static?",
            Diag::ConstexprShiftNegative => "Negative shift count {}",
            Diag::ConstexprShiftTooLarge => "Shift count {} >= width of type 32",
            Diag::ConstexprVarMustBeInitializedByConstantExpr => "Constexpr variable '{}' must be initialized by a constant expression",
            Diag::ConstexprVarMustBeInitializedByCorrectType => "Constexpr variable '{}' must be initialized by a constant expression of type '{}' but got '{}'",
            Diag::ConstexprVarMustBeValidType => "Constexpr variable must be scalar or vector of type 'int', 'uint', 'bool' or 'float'",
            Diag::ConstexprVarMustNotBeArray => "Array variables cannot be constexpr",
            Diag::ResourceTableDeclarationAlreadyOfType => "Declaration is already of type '{}'",
            Diag::EmptyClassNotSupportedInBuffer => "Empty classes are not supported in storage or uniform buffers",
            Diag::EntryPointVoidReturn => "Entry point functions must return 'void'",
            Diag::ExpectedArrayMemberInitializer => "Expected array member initializer but got designated initializer",
            Diag::ExpectedColon => "Expected colon ':'",
            Diag::ExpectedDesignatedInitializer => "Expected designated initializer for compilation constant",
            Diag::ExpectedEntryPointResourceAttribute => "Expected entry point resource attribute but got '{}'",
            Diag::ExpectedImageFormat => "Expected image format",
            Diag::ExpectedNParametersForAttribute => "Expected {} parameter(s) for attribute '{}'",
            Diag::ExpectedOneTypename => "Expecting one typename",
            Diag::ExpectedParenthesis => "Expected closing parenthesis",
            Diag::ExpectedRangeParametersForAttribute => "Expected between 1 and {} parameter(s) for attribute '{}'",
            Diag::ExpectedScalarInitializer => "Excess elements in scalar initializer",
            Diag::ExpectedResourceDefinitionOfType => "Expected resource definition of type '{}' but got '{}'",
            Diag::ExpectedResourceOfEitherType => "Expected resource of type '{}' or '{}' but got '{}'",
            Diag::ExpectedResourceOfType => "Expected resource of type '{}' but got '{}'",
            Diag::ExpectedResourceTableInitializer => "Expected resource table initializer",
            Diag::ExpectedResourceConst => "Input resource must to be declared as const",
            Diag::ExpectedResourceNonConst => "Output resource must to be declared as mutable",
            Diag::ExpectedComputeShaderEntryPoint => "Expected compute shader entry point function",
            Diag::ExpectedFragmentShaderEntryPoint => "Expected fragment shader entry point function",
            Diag::ExpectedVertexShaderEntryPoint => "Expected vertex shader entry point function",
            Diag::ExpectedTypedExpression => "Expected typed expression",
            Diag::ExprCannotContainFunctionCalls => "{} cannot contain function calls",
            Diag::ExprNotIntegralConstant => "Expression is not an integral constant expression",
            Diag::FieldDesignatorNotFound => "Field designator '{}' does not refer to any field in type '{}'",
            Diag::FieldDesignatorOutOfOrder => "Field designator '{}' needs to be specified in declaration order",
            Diag::FunctionCallNotAllowedInReferenceDefinition => "Function calls are not allowed in reference definition",
            Diag::FunctionOutOfClassDefinition => "Out-of-line definition of '{}' does not match any declaration in '{}'",
            Diag::FunctionSwizzleReservedName => "Method identifier '{}' is reserved for swizzle",
            Diag::ImplicitPadding12BytesArrayElement => "Implicit padding of 4 bytes per array element, do not use 12 bytes types in arrays",
            Diag::ImplicitPaddingArrayElementStd140 => "Implicit padding of {} bytes per array element, use a 16 bytes type or use a storage buffer",
            Diag::ImplicitPaddingAtEndOfStruct => "Implicit {} bytes padding at the end of '{}', add manual padding",
            Diag::ImplicitPaddingBeforeMember => "Implicit {} bytes padding before '{}', add manual padding",
            Diag::InitializerListAnonymous => "Initializer list is not supported on '{}' because it contains an anonymous member, use designated initializer list instead",
            Diag::InitializerListArray => "Initializer list is not supported on '{}' because it contains the array member '{}'",
            Diag::InitializerListBaseClass => "Initializer list is not supported on '{}' because it inherits non-empty base class '{}'",
            Diag::InitializerListBitfield => "Initializer list is not supported on '{}' because it contains bitfield '{}'",
            Diag::InitializerListNoSelfReference => "Initializer list cannot call methods or access members",
            Diag::InitializerListRequiresExplicitType => "Initializer list requires explicit type",
            Diag::InitializerListUnion => "Initializer list is not supported on union '{}'",
            Diag::InliningNoDefinition => "Cannot inline function '{}' without a definition",
            Diag::InvalidBinaryOperands => "Invalid operands to binary expression ('{}' {} '{}')",
            Diag::InvalidExprTypeChecker => "Invalid expression in type checker",
            Diag::InvalidExprTypeCodegen => "Invalid expression in codegen",
            Diag::InvalidInlinedFunctionLocation => "Cannot inline function call inside a compound expression",
            Diag::InvalidNumberLiteral => "Unsupported literal",
            Diag::InvalidResourceTypeForResourceTableClass => "Invalid resource of type '{}' for resource table class",
            Diag::InvalidSubscript => "Subscripted value is not an array, pointer, or vector",
            Diag::InvalidUnaryArgumentType => "Invalid argument type '{0}' to unary expression ({0}'{1}')",
            Diag::InvalidPointerCast => "Cannot cast '{}' into '{}'",
            Diag::InvalidVirtualFunctionCall => "Call to virtual function '{}' is not allowed, manually call the final override instead",
            Diag::MissingParameterForCall => "Missing parameter for call to '{}'",
            Diag::OperatorAddressOfUnsupported => "Unary operator address-of '&' is not supported",
            Diag::OperatorCalledIsNotFunction => "Called object type '{}' is not a function",
            Diag::OperatorTokenInvalid => "Invalid operator token '{}'",
            Diag::OperatorInvalidIndirection => "Indirection requires pointer operand ('{}' invalid)",
            Diag::OperatorInvalidPointer => "Member reference type '{}' is not a pointer; did you mean to use '.'?",
            Diag::OperatorInvalidTernary => "Incompatible operand types ('{}' and '{}')",
            Diag::OperatorBitfieldInvalid => "Increment and decrement operators are not supported on bitfield",
            Diag::OverloadAmbiguous => "Call to '{}' is ambiguous for parameters '{}' with candidates: {}",
            Diag::OverloadNotFound => "No matching function for call to '{}' for parameters {} with candidates: {}",
            Diag::NonConstVariableInExpr => "Read of non-const variable is not allowed in a {}",
            Diag::NoteDeclarationUnionRequested => "In declaration of union '{}' requested here",
            Diag::NoteInDeclarationOfVariable => "In declaration of '{}' of type '{}'",
            Diag::NoteInDesignatedInitializerList => "In designated initializer list requested here",
            Diag::NoteInInitializerList => "In initializer list requested here",
            Diag::NoteInInliningOf => "In inlining of function '{}' requested here",
            Diag::NoteInStorageBufferDeclaration => "In this storage buffer declaration",
            Diag::NoteInUniformBufferDeclaration => "In this uniform buffer declaration",
            Diag::NoteInstantiationClassTemplateRequested => "In instantiation of class template specialization '{}' requested here",
            Diag::NoteInstantiationFuncTemplateRequested => "In instantiation of function template specialization '{}' requested here",
            Diag::NotePreviousDefinition => "Previous definition of '{}' is here",
            Diag::ParserTrailingInput => "Trailing input",
            Diag::PointerMultiIndirection => "Multi-indirection pointers are not supported",
            Diag::PointerArithmetic => "Pointer arithmetic is not supported",
            Diag::PointerDeclIsInitializerList => "Pointer initialized using initializer list",
            Diag::PointerNeedsInitialization => "Pointer needs to be initialized",
            Diag::PointerMixedVarDecl => "Variable declaration must declare either no pointer or only pointer",
            Diag::PointerNotResource => "Pointer types are only allowed on 'storage', 'uniform' and 'push_constant' resource declaration",
            Diag::InliningRecursive => "Cannot inline recursive call",
            Diag::Redefinition => "Redefinition of '{}'",
            Diag::RedefinitionFunction => "Redefinition of function '{}'",
            Diag::RedefinitionOfEntryPointFunction => "Redefinition of entry point function '{}'",
            Diag::RedefinitionTemplate => "Redefinition of template '{}'",
            Diag::ReferenceCannotBindNonConstSubscript => "Reference cannot bind to expression of non-const subscript index",
            Diag::ReferenceCannotBindSideEffect => "Reference cannot bind to an expression with side effects",
            Diag::ReferenceCannotBindTemporary => "Reference cannot bind to a temporary",
            Diag::ReferenceMixedVarDecl => "Variable declaration must declare either no reference or only reference",
            Diag::ReferenceTypeMismatch => "Reference to type '{}' cannot bind to a value of unrelated type '{}'",
            Diag::ReferenceVariableRequiresInitializer => "Declaration of reference variable '{}' requires an initializer",
            Diag::ResourceAttributesIncompatibleEntryPoint => "Argument '{}' has type '{}' which is not compatible with '{}' entry point",
            Diag::ResourceAttributesOnlyOnEntryPointArgs => "Resource attributes are only supported on entry point arguments",
            Diag::ResourceTableConstructorNotAllowed => "Calling resource table constructor '{0}' is not allowed; use 'resource_table_get({0})' instead",
            Diag::ResourceTableMustBeReference => "Resource table must be declared as reference",
            Diag::ResourcesNotAllowedInAnonymousStruct => "Resources cannot be declared in an anonymous struct",
            Diag::ResourceOutOfClassDeclaration => "Out of class resource declaration",
            Diag::ReturnOutsideFunction => "Return statement outside of a function",
            Diag::StaticBranchConstexprIfNotAllowed => "'if' statement cannot be 'constexpr' inside a static branch",
            Diag::StaticBranchMissingPrevious => "Statement cannot be tagged as 'static_branch' because previous statement also isn't",
            Diag::StaticBranchRequiredByPrevious => "Statement must be tagged as 'static_branch' because previous statement is",
            Diag::StaticDataMemberNotAllowed => "Static data member '{}' not allowed in {} {}",
            Diag::StructuredBindingNotEnoughNames => "Not enough names in structure binding",
            Diag::StructuredBindingTooManyNames => "Too many names in structure binding",
            Diag::StructInitializerExcessElement => "Excess elements in struct initializer",
            Diag::SubscriptNotInt => "Array subscript is not an integer",
            Diag::TemplateInvalidArg => "Invalid argument for template parameter '{}'",
            Diag::TemplateMissingArgument => "Missing argument for template parameter '{}'",
            Diag::TemplateMissingExplicitArguments => "Missing explicit template arguments",
            Diag::TemplateMissingParentClassInstantiation => "Missing instantiation of parent class for instantiation of '{}'",
            Diag::TemplateMissingInstantiation => "Missing explicit instantiation of template '{}'",
            Diag::TemplateMissingDefinition => "Missing template definition",
            Diag::TemplateMissingParameters => "Missing template parameters",
            Diag::TemplateMissingParametersForType => "Missing template parameters for '{}'",
            Diag::TemplateParameterCountMismatch => "Template parameter count must match declaration argument count",
            Diag::TemplateParameterNotConstexpr => "Non-type template argument is not a constant expression",
            Diag::TypeNotAllowedInStorageBuffer => "Type '{}' is not allowed in storage buffer{}",
            Diag::TypeNotAllowedInUniformAndStorageBuffer => "Type '{}' is not allowed in uniform and storage buffer{}",
            Diag::TypeNotAllowedInUniformBufferImplicitPadding => "Type '{}' is not allowed in uniform buffer because it contains implicit padding",
            Diag::TypeNotConvertibleToBool => "Value of type '{}' is not contextually convertible to 'bool'",
            Diag::UnionArrayUnsupported => "Unsupported array at union base scope; wrap it inside a named struct",
            Diag::UnionMatrixUnsupported => "Unsupported matrix in union",
            Diag::UnknownAttribute => "Unknown attribute '{}'",
            Diag::UnknownClassInstantiation => "Compiler error: Can't find class symbol",
            Diag::UnknownFunction => "Unknown function name '{}'",
            Diag::UnknownIdentifier => "Use of undeclared identifier '{}'",
            Diag::UnknownMember => "Unknown member '{}'",
            Diag::UnknownTypeName => "Unknown type name",
            Diag::UnknownTypeNameWithArg => "Unknown type name '{}'",
            Diag::UnknownVariable => "Unknown variable '{}'",
            Diag::UnrolledLoopCommaOperator => "Comma operator is not allowed in unrolled loop statement",
            Diag::UnrolledLoopInvalidExpression => "Expected '++{0}', '--{0}', '{0}++', '{0}--' or '{0} = expr', '{0} += expr', '{0} -= expr', '{0} /= expr', '{0} *= expr' for unrolled loop expression",
            Diag::UnrolledLoopMissingAssignment => "Loop variable needs to be assigned a value (using assignment) for unrolled loops",
            Diag::UnrolledLoopMissingInit => "Init statement needs to define the loop variable for unrolled loops",
            Diag::UnrolledLoopMultipleVariables => "Multiple variables declared in unrolled loop",
            Diag::UnrolledLoopMustAssignToVar => "Unrolled loop expression must assign to '{}'",
            Diag::UnrolledLoopNonIntVar => "Loop variable needs to be an integer type for unrolled loops",
            Diag::UnrolledLoopNotConstexpr => "Non-constant expression in unrolled loop control",
            Diag::UnrolledLoopTooManyIterations => "Loop unrolling generates too many iterations (over 64)",
            Diag::UnsupportedSymbolInExpr => "Unsupported symbol '{}' inside {}",
            Diag::UnsupportedDecltypeInExpr => "'decltype' is not supported inside expression, use 'using' to create an alias instead",
            Diag::UnsupportedDefaultedBody => "Defaulted body are not supported",
            Diag::UnsupportedDefaultMemberInitializerNotExpression => "Default member initializer must be an expression, not an initializer list",
            Diag::UnsupportedDeletedBody => "Deleted functions are not supported",
            Diag::UnsupportedDoubleLiteral => "Double literals are not supported, add 'f' suffix",
            Diag::UnsupportedPureVirtualFunctionBody => "Pure virtual function with body are not supported",
            Diag::UnsupportedDefaultMemberInitializerInUnion => "Default member initializers are not supported in unions",
            Diag::UsingNamespaceNotSupported => "Using namespace statements are not supported",
        }
    }

    /// Message with arguments substituted.
    pub fn format(self, args: &[String]) -> String {
        mini_fmt::format(self.message(), args)
    }
}

/// Free-function form mirroring the upstream lookup.
pub fn diagnostic_message_get(diag: Diag) -> &'static str {
    diag.message()
}

/// Token stand-in: location text plus token index.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub location: String,
    pub index: i64,
}

impl Token {
    pub fn new(location: impl Into<String>, index: i64) -> Self {
        Self { location: location.into(), index }
    }
}

/// Error anchored at an AST node (node identity is a stand-in id).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AstNodeException {
    pub node: i64,
    pub diag: Diag,
    pub param1: String,
    pub param2: String,
    pub param3: String,
}

impl AstNodeException {
    pub fn new(node: i64, diag: Diag, params: &[&str]) -> Self {
        debug_assert!(node >= 0, "node must be valid");
        let get = |i: usize| params.get(i).map(|s| s.to_string()).unwrap_or_default();
        Self { node, diag, param1: get(0), param2: get(1), param3: get(2) }
    }
    pub fn message(&self) -> String {
        self.diag.format(&[self.param1.clone(), self.param2.clone(), self.param3.clone()])
    }
}

/// Error anchored at a token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenException {
    pub tok: Token,
    pub diag: Diag,
    pub param1: String,
    pub param2: String,
    pub param3: String,
}

impl TokenException {
    pub fn new(tok: Token, diag: Diag, params: &[&str]) -> Self {
        let get = |i: usize| params.get(i).map(|s| s.to_string()).unwrap_or_default();
        Self { tok, diag, param1: get(0), param2: get(1), param3: get(2) }
    }
    pub fn message(&self) -> String {
        self.diag.format(&[self.param1.clone(), self.param2.clone(), self.param3.clone()])
    }
}

/// Sink for reported errors: once an error is recorded, further reports
/// are dropped (upstream `ErrorHandler::err` latch).
#[derive(Clone, Debug, Default)]
pub struct ErrorHandler {
    pub err: Option<Vec<(Token, String)>>,
}

impl ErrorHandler {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn report(&mut self, errors: Vec<(Token, String)>) {
        if self.err.is_none() {
            self.err = Some(errors);
        }
    }
    pub fn reset(&mut self) {
        self.err = None;
    }
    pub fn has_error(&self) -> bool {
        self.err.is_some()
    }
}

/// Reports errors with the active note stack appended (innermost last
/// pushed is reported first, matching the upstream reverse walk).
#[derive(Debug, Default)]
pub struct NodeErrorHandler {
    pub err_handler: ErrorHandler,
    pub note_stack: Vec<(Token, String)>,
}

impl NodeErrorHandler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error(&mut self, tok: Token, msg: String) {
        if self.err_handler.err.is_some() {
            return;
        }
        let mut errors = vec![(tok, msg)];
        for (note_tok, note_msg) in self.note_stack.iter().rev() {
            errors.push((note_tok.clone(), note_msg.clone()));
        }
        self.err_handler.report(errors);
    }

    pub fn error_diag(&mut self, tok: Token, diag: Diag, args: &[String]) {
        let message = diag.format(args);
        self.error(tok, message);
    }

    /// Pipe a pending exception into the handler, if present.
    pub fn error_ast(&mut self, err: &Option<AstNodeException>, node_token: Token) {
        if let Some(e) = err {
            self.error_diag(
                node_token,
                e.diag,
                &[e.param1.clone(), e.param2.clone(), e.param3.clone()],
            );
        }
    }
    pub fn error_token(&mut self, err: &Option<TokenException>) {
        if let Some(e) = err {
            self.error_diag(
                e.tok.clone(),
                e.diag,
                &[e.param1.clone(), e.param2.clone(), e.param3.clone()],
            );
        }
    }

    /// Push a note; the returned guard pops it on drop.
    pub fn note(&mut self, tok: Token, diag: Diag, args: &[String]) -> ScopedNote<'_> {
        let message = diag.format(args);
        self.note_stack.push((tok, message));
        ScopedNote { note_stack: &mut self.note_stack }
    }
}

/// RAII note guard (upstream `NodeErrorHandler::ScopedNote`).
pub struct ScopedNote<'a> {
    note_stack: &'a mut Vec<(Token, String)>,
}

impl Drop for ScopedNote<'_> {
    fn drop(&mut self) {
        self.note_stack.pop();
    }
}

/// Value plus optional deferred error. `unwrap` forwards the error to a
/// handler (or transfers it into another pending slot) and yields the value.
#[derive(Clone, Debug)]
pub struct DiagResult<T, E = AstNodeException> {
    pub value: T,
    pub err: Option<E>,
}

impl<T> DiagResult<T, AstNodeException> {
    pub fn ok(value: T) -> Self {
        Self { value, err: None }
    }
    pub fn unwrap(self, handler: &mut NodeErrorHandler, node_token: Token) -> T {
        handler.error_ast(&self.err, node_token);
        self.value
    }
    /// Transfer the error if the other slot is still empty.
    pub fn unwrap_into(self, other_err: &mut Option<AstNodeException>) -> T {
        if other_err.is_none() {
            *other_err = self.err;
        }
        self.value
    }
}

impl<T> DiagResult<T, TokenException> {
    pub fn unwrap(self, handler: &mut NodeErrorHandler) -> T {
        handler.error_token(&self.err);
        self.value
    }
}

/// Pair form of `DiagResult`.
#[derive(Clone, Debug)]
pub struct DiagResultPair<T, U, E = AstNodeException> {
    pub first: T,
    pub second: U,
    pub err: Option<E>,
}

impl<T, U> DiagResultPair<T, U, AstNodeException> {
    pub fn unwrap(self, handler: &mut NodeErrorHandler, node_token: Token) -> (T, U) {
        handler.error_ast(&self.err, node_token);
        (self.first, self.second)
    }
    pub fn unwrap_into(self, other_err: &mut Option<AstNodeException>) -> (T, U) {
        if other_err.is_none() {
            *other_err = self.err;
        }
        (self.first, self.second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mini_fmt_sequential_and_positional() {
        assert_eq!(mini_fmt::format("a {} b {}", &["x".into(), "y".into()]), "a x b y");
        assert_eq!(mini_fmt::format("{1} {0} {1}", &["a".into(), "b".into()]), "b a b");
        assert_eq!(mini_fmt::format("no placeholders", &[]), "no placeholders");
        // Out-of-range placeholder stays verbatim; missing arg drops `{}`.
        assert_eq!(mini_fmt::format("{5}", &["a".into()]), "{5}");
        assert_eq!(mini_fmt::format("{} {}", &["a".into()]), "a ");
        assert_eq!(mini_fmt::format("{x}", &["a".into()]), "{x}");
    }

    #[test]
    fn catalogue_is_complete() {
        assert_eq!(Diag::ALL.len(), 192);
        for diag in Diag::ALL {
            assert!(!diag.message().is_empty(), "{diag:?}");
        }
        assert_eq!(
            diagnostic_message_get(Diag::UnknownIdentifier),
            "Use of undeclared identifier '{}'"
        );
        assert_eq!(
            Diag::UnknownIdentifier.format(&["foo".into()]),
            "Use of undeclared identifier 'foo'"
        );
    }

    #[test]
    fn handler_latches_first_error_with_notes() {
        let mut handler = NodeErrorHandler::new();
        {
            let note = handler.note(
                Token::new("a.hh:1:1", 0),
                Diag::NotePreviousDefinition,
                &[],
            );
            drop(note);
        }
        assert!(handler.note_stack.is_empty());
        handler
            .note_stack
            .push((Token::new("a.hh:1:1", 0), "note".to_string()));
        handler.error_diag(
            Token::new("a.hh:2:1", 5),
            Diag::Redefinition,
            &["x".into()],
        );
        handler.error(Token::new("a.hh:3:1", 9), "second".into());
        let errors = handler.err_handler.err.as_ref().unwrap();
        assert_eq!(errors.len(), 2);
        assert!(errors[0].1.contains('x'));
        assert_eq!(errors[1].0.location, "a.hh:1:1");
    }

    #[test]
    fn result_unwrap_transfers_error_once() {
        let result = DiagResult {
            value: 42,
            err: Some(AstNodeException::new(1, Diag::UnknownTypeName, &[])),
        };
        let mut slot: Option<AstNodeException> = None;
        assert_eq!(result.unwrap_into(&mut slot), 42);
        assert!(slot.is_some());
        let again = DiagResult {
            value: 1,
            err: Some(AstNodeException::new(2, Diag::UnknownVariable, &["y"])),
        };
        assert_eq!(again.unwrap_into(&mut slot), 1);
        assert_eq!(slot.unwrap().diag, Diag::UnknownTypeName);
    }
}

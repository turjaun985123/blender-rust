//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/symbol_table.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_table.cc";
pub const ORIGINAL_LINES: u32 = 1253;
pub const STATUS: &str = "written-partial: texture/image/ray-query builtin overload enumeration, AST node wiring";

use std::collections::HashMap;

pub const ERR_SYMBOL: &str = "ERROR_SYMBOL";
pub const SUBSCRIPT_OPERATOR_ID: &str = "arr_op_";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringPair {
    pub str: String,
    pub str_debug: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: &'static str,
    pub message: String,
}
fn diag(kind: &'static str, message: String) -> Diagnostic {
    Diagnostic { kind, message }
}

/// Builtin class-id encoding stand-in: base family + component length.
pub mod builtin {
    pub const LEN_MASK: u16 = 0x000F;
    pub const FLAG_NUMERIC: u16 = 1 << 8;
    pub const FLAG_INTEGER: u16 = 1 << 9;
    pub const FLAG_SIGN: u16 = 1 << 10;
    pub const FLAG_FLOAT: u16 = 1 << 11;
    pub const INVALID: u16 = 0;
    pub const fn make(family: u16, len: u16) -> u16 { family | len }
    pub const CHAR: u16 = FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN | 0x10;
    pub const SHORT: u16 = FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN | 0x20;
    pub const INT: u16 = FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN | 0x30;
    pub const UCHAR: u16 = FLAG_NUMERIC | FLAG_INTEGER | 0x40;
    pub const USHORT: u16 = FLAG_NUMERIC | FLAG_INTEGER | 0x50;
    pub const UINT: u16 = FLAG_NUMERIC | FLAG_INTEGER | 0x60;
    pub const HALF: u16 = FLAG_NUMERIC | FLAG_FLOAT | FLAG_SIGN | 0x70;
    pub const FLOAT: u16 = FLAG_NUMERIC | FLAG_FLOAT | FLAG_SIGN | 0x80;
    pub const BOOL: u16 = 0x90;
}

#[derive(Clone, Debug, Default)]
pub struct SymbolClass {
    pub identifier: String,
    pub size: usize,
    pub align: usize,
    pub comp_len: usize,
    pub builtin_class: u16,
    pub is_error: bool,
    pub is_opaque: bool,
    pub is_enum: bool,
    pub is_std140_compatible: bool,
    pub is_std430_compatible: bool,
    pub variables: HashMap<String, String>,
    pub functions: HashMap<String, String>,
    pub has_subscript_operator: bool,
    pub inheritance: Vec<usize>,
}
impl SymbolClass {
    pub fn is_builtin(&self) -> bool { self.builtin_class != builtin::INVALID }
}

#[derive(Clone, Debug, Default)]
pub struct SymbolFunction {
    pub identifier: String,
    pub return_type: usize,
    pub arg_types: Vec<usize>,
    pub is_error: bool,
    pub is_constexpr: bool,
    pub is_builtin: bool,
    pub allow_vector_promotion: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SymbolVariable {
    pub identifier: String,
    pub ty: usize,
    pub is_error: bool,
    pub is_static: bool,
    pub is_constexpr: bool,
    pub is_compilation_const: bool,
    pub value_text: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct MatchRank {
    pub kind: u8,
    pub conversion_index: u8,
}
impl MatchRank {
    pub const NONE: Self = Self { kind: 0, conversion_index: 0 };
    pub const CONVERSION: Self = Self { kind: 1, conversion_index: 0 };
    pub const PROMOTION: Self = Self { kind: 2, conversion_index: 0 };
    pub const EXACT: Self = Self { kind: 3, conversion_index: 0 };
}

#[derive(Clone, Debug)]
pub struct BuiltinFunc {
    pub return_type: usize,
    pub id: String,
    pub arg_types: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct SymbolTable {
    pub classes: Vec<SymbolClass>,
    pub class_by_name: HashMap<String, usize>,
    pub functions: Vec<SymbolFunction>,
    pub variables: Vec<SymbolVariable>,
    pub variable_by_name: HashMap<String, usize>,
    pub image_formats: HashMap<i32, String>,
    pub err_var: Option<usize>,
    pub err_func: Option<usize>,
}

impl SymbolTable {
    pub fn new() -> Self {
        let mut table = Self::default();
        table.register_builtins();
        table
    }
    pub fn lookup_class(&self, name: &str) -> usize {
        self.class_by_name.get(name).copied()
            .unwrap_or_else(|| self.class_by_name[ERR_SYMBOL])
    }
    pub fn class(&self, index: usize) -> &SymbolClass { &self.classes[index] }
    fn err_cls(&self) -> usize { self.lookup_class(ERR_SYMBOL) }

    fn add_class(&mut self, id: &str, size: usize, align: usize,
                 builtin_class: u16) -> usize {
        if let Some(existing) = self.class_by_name.get(id) {
            return *existing;
        }
        let index = self.classes.len();
        self.classes.push(SymbolClass {
            identifier: id.to_string(),
            size,
            align,
            comp_len: 1,
            builtin_class,
            is_error: id == ERR_SYMBOL,
            is_std140_compatible: align == 4,
            is_std430_compatible: align == 4,
            ..Default::default()
        });
        self.class_by_name.insert(id.to_string(), index);
        index
    }

    pub fn register_builtins(&mut self) {
        use builtin::*;
        let basic: &[(&str, usize, usize, u16)] = &[
            (ERR_SYMBOL, 1, 1, INVALID),
            ("char", 1, 1, make(CHAR, 1)), ("short", 2, 2, make(SHORT, 1)),
            ("int", 4, 4, make(INT, 1)), ("uchar", 1, 1, make(UCHAR, 1)),
            ("ushort", 2, 2, make(USHORT, 1)), ("uint", 4, 4, make(UINT, 1)),
            ("half", 2, 2, make(HALF, 1)), ("float", 4, 4, make(FLOAT, 1)),
            ("bool", 1, 1, make(BOOL, 1)), ("bool32_t", 4, 4, make(BOOL, 1)),
            ("string_t", 4, 4, make(UINT, 1)),
            ("TextureWriteFormat", 4, 4, make(INT, 1)),
        ];
        for (id, size, align, cls) in basic {
            self.add_class(id, *size, *align, *cls);
        }
        let special: &[&str] = &[
            ERR_SYMBOL, "void",
            "samplerBuffer", "sampler1D", "sampler2D", "sampler3D",
            "isamplerBuffer", "isampler1D", "isampler2D", "isampler3D",
            "usamplerBuffer", "usampler1D", "usampler2D", "usampler3D",
            "sampler1DArray", "sampler2DArray", "isampler1DArray",
            "isampler2DArray", "usampler1DArray", "usampler2DArray",
            "samplerCube", "isamplerCube", "usamplerCube",
            "samplerCubeArray", "isamplerCubeArray", "usamplerCubeArray",
            "usampler1DAtomic", "usampler2DAtomic", "usampler2DArrayAtomic",
            "usampler3DAtomic", "isampler1DAtomic", "isampler2DAtomic",
            "isampler2DArrayAtomic", "isampler3DAtomic",
            "sampler2DDepth", "sampler2DArrayDepth", "samplerCubeDepth",
            "samplerCubeArrayDepth",
            "image1D", "image2D", "image3D", "iimage1D", "iimage2D",
            "iimage3D", "uimage1D", "uimage2D", "uimage3D",
            "image1DArray", "image2DArray", "iimage1DArray", "iimage2DArray",
            "uimage1DArray", "uimage2DArray", "iimage2DAtomic",
            "iimage3DAtomic", "uimage2DAtomic", "uimage3DAtomic",
            "iimage2DArrayAtomic", "uimage2DArrayAtomic",
            "rayQuery", "accelerationStructure", "ShaderCreateInfo",
        ];
        for id in special {
            let size = if *id == "void" || *id == "ShaderCreateInfo"
                || *id == ERR_SYMBOL { 1 } else { 0 };
            let idx = self.add_class(id, size, 1, INVALID);
            self.classes[idx].is_opaque = true;
        }

        // Vectors and matrices.
        let vectors: &[(&str, &str, usize, usize)] = &[
            ("float2", "float", 2, 8), ("float3", "float", 3, 16),
            ("float4", "float", 4, 16), ("half2", "half", 2, 4),
            ("half3", "half", 3, 8), ("half4", "half", 4, 8),
            ("char2", "char", 2, 2), ("char3", "char", 3, 3),
            ("char4", "char", 4, 4), ("uchar2", "uchar", 2, 2),
            ("uchar3", "uchar", 3, 3), ("uchar4", "uchar", 4, 4),
            ("short2", "short", 2, 4), ("short3", "short", 3, 6),
            ("short4", "short", 4, 8), ("ushort2", "ushort", 2, 4),
            ("ushort3", "ushort", 3, 6), ("ushort4", "ushort", 4, 8),
            ("int2", "int", 2, 8), ("int3", "int", 3, 16),
            ("int4", "int", 4, 16), ("uint2", "uint", 2, 8),
            ("uint3", "uint", 3, 16), ("uint4", "uint", 4, 16),
            ("bool2", "bool", 2, 2), ("bool3", "bool", 3, 3),
            ("bool4", "bool", 4, 4), ("packed_float2", "float", 2, 8),
            ("packed_float3", "float", 3, 16), ("packed_float4", "float", 4, 16),
            ("packed_int2", "int", 2, 8), ("packed_int3", "int", 3, 16),
            ("packed_int4", "int", 4, 16),
        ];
        for (id, base, comp, align) in vectors {
            self.generate_vector(id, base, *comp, *align, true);
        }
        let matrices: &[(&str, &str, usize)] = &[
            ("float2x2", "float2", 2), ("float2x3", "float3", 2),
            ("float2x4", "float4", 2), ("float3x2", "float2", 3),
            ("float3x3", "float3", 3), ("float3x4", "float4", 3),
            ("float4x2", "float2", 4), ("float4x3", "float3", 4),
            ("float4x4", "float4", 4),
        ];
        for (id, base, comp) in matrices {
            self.generate_vector(id, base, *comp, 16, false);
        }
        // Aliases.
        let int_idx = self.lookup_class("int");
        let uint_idx = self.lookup_class("uint");
        self.class_by_name.insert("int32_t".into(), int_idx);
        self.class_by_name.insert("uint32_t".into(), uint_idx);

        // Swizzles (after all vectors exist).
        for (id, base, comp, _) in vectors {
            self.generate_swizzles(id, base, *comp);
        }

        for f in self.generate_all_builtin_functions() {
            self.add_builtin_function(f, false, false);
        }
        for f in self.generate_all_builtin_constexpr_functions() {
            self.add_builtin_function(f, false, true);
        }
        for f in self.generate_all_constructors() {
            self.add_builtin_function(f, true, true);
        }

        self.image_formats = [
            (0, "SNORM_8"), (1, "SNORM_8_8"), (2, "SNORM_8_8_8_8"),
            (3, "SNORM_16"), (4, "SNORM_16_16"), (5, "SNORM_16_16_16_16"),
            (6, "UNORM_8"), (7, "UNORM_8_8"), (8, "UNORM_8_8_8_8"),
            (9, "UNORM_16"), (10, "UNORM_16_16"), (11, "UNORM_16_16_16_16"),
            (12, "SINT_8"), (13, "SINT_8_8"), (14, "SINT_8_8_8_8"),
            (15, "SINT_16"), (16, "SINT_16_16"), (17, "SINT_16_16_16_16"),
            (18, "SINT_32"), (19, "SINT_32_32"), (20, "SINT_32_32_32_32"),
            (21, "UINT_8"), (22, "UINT_8_8"), (23, "UINT_8_8_8_8"),
            (24, "UINT_16"), (25, "UINT_16_16"), (26, "UINT_16_16_16_16"),
            (27, "UINT_32"), (28, "UINT_32_32"), (29, "UINT_32_32_32_32"),
            (30, "SFLOAT_16"), (31, "SFLOAT_16_16"), (32, "SFLOAT_16_16_16_16"),
            (33, "SFLOAT_32"), (34, "SFLOAT_32_32"), (35, "SFLOAT_32_32_32_32"),
            (36, "UNORM_10_10_10_2"), (37, "UINT_10_10_10_2"),
            (38, "UFLOAT_11_11_10"),
        ].iter().map(|(k, v)| (*k, v.to_string())).collect();

        let consts: &[(&str, &str, bool, &str)] = &[
            (ERR_SYMBOL, ERR_SYMBOL, false, "0"),
            ("true", "bool", true, "true"), ("false", "bool", true, "false"),
            ("gl_FragStencilRefARB", "uint", false, "0"),
            ("FLT_MAX", "float", true, "3.4028235e38f"),
            ("FLT_MIN", "float", true, "1.17549435e-38f"),
            ("FLT_EPSILON", "float", true, "1.1920929e-07f"),
            ("SHRT_MAX", "int", true, "32767"),
            ("INT_MAX", "int", true, "2147483647"),
            ("USHRT_MAX", "uint", true, "65535u"),
            ("UINT_MAX", "uint", true, "4294967295u"),
            ("NAN_FLT", "float", true, "uintBitsToFloat(0x7FC00000u)"),
            ("FLT_11_MAX", "float", false, "0"),
            ("FLT_10_MAX", "float", false, "0"),
            ("FLT_11_11_10_MAX", "float3", false, "0"),
            ("GPU_THREAD", "uint3", false, "0"),
            ("M_PI", "float", true, "3.1415927f"),
            ("M_TAU", "float", true, "6.2831855f"),
            ("M_PI_2", "float", true, "1.5707964f"),
            ("M_PI_4", "float", true, "0.7853982f"),
            ("M_SQRT2", "float", true, "1.4142135f"),
            ("M_SQRT1_2", "float", true, "0.70710677f"),
            ("M_SQRT3", "float", true, "1.7320508f"),
            ("M_SQRT1_3", "float", true, "0.57735027f"),
            ("M_1_PI", "float", true, "0.31830987f"),
            ("M_E", "float", true, "2.7182817f"),
            ("M_LOG2E", "float", true, "1.442695f"),
            ("M_LOG10E", "float", true, "0.4342945f"),
            ("M_LN2", "float", true, "0.6931472f"),
            ("M_LN10", "float", true, "2.3025851f"),
        ];
        let ray_consts = [
            "gpu_RayFlagsNone", "gpu_RayFlagsOpaque", "gpu_RayFlagsNoOpaque",
            "gpu_RayFlagsTerminateOnFirstHit", "gpu_RayFlagsSkipClosestHitShader",
            "gpu_RayFlagsCullBackFacingTriangles",
            "gpu_RayFlagsCullFrontFacingTriangles", "gpu_RayFlagsCullOpaque",
            "gpu_RayFlagsCullNoOpaque", "gpu_RayQueryCommittedIntersectionNone",
            "gpu_RayQueryCommittedIntersectionTriangle",
            "gpu_RayQueryCommittedIntersectionGenerated",
            "gpu_RayQueryCandidateIntersectionTriangle",
            "gpu_RayQueryCandidateIntersectionAABB",
        ];
        for name in ray_consts {
            self.add_const(name, "uint", false, "0");
        }
        for (id, ty, is_constexpr, value) in consts {
            self.add_const(id, ty, *is_constexpr, value);
        }
        let formats: Vec<(i32, String)> = self.image_formats.iter()
            .map(|(k, v)| (*k, v.clone())).collect();
        for (value, name) in formats {
            self.add_const(&name, "int", true, &value.to_string());
        }
        self.err_var = self.variable_by_name.get(ERR_SYMBOL).copied();
        self.err_func = self.functions.iter()
            .position(|f| f.identifier == ERR_SYMBOL);
    }

    fn add_const(&mut self, id: &str, ty: &str, is_constexpr: bool,
                 value: &str) {
        let ty_idx = self.lookup_class(ty);
        let index = self.variables.len();
        self.variables.push(SymbolVariable {
            identifier: id.to_string(),
            ty: ty_idx,
            is_error: id == ERR_SYMBOL,
            is_static: is_constexpr,
            is_constexpr,
            is_compilation_const: false,
            value_text: value.to_string(),
        });
        self.variable_by_name.insert(id.to_string(), index);
    }

    fn generate_vector(&mut self, id: &str, base_name: &str, comp: usize,
                       align: usize, do_swizzle: bool) {
        let base_idx = self.lookup_class(base_name);
        let base = self.classes[base_idx].clone();
        let builtin_class = (base.builtin_class & !builtin::LEN_MASK)
            | (comp * base.comp_len) as u16;
        let index = self.add_class(id, comp * base.size, align, builtin_class);
        let cls = &mut self.classes[index];
        cls.comp_len = comp * base.comp_len;
        cls.is_std140_compatible = align >= 8 && id != "float3"
            && base.is_std140_compatible;
        cls.is_std430_compatible = cls.is_std140_compatible;
        cls.has_subscript_operator = true;
        cls.functions.insert(SUBSCRIPT_OPERATOR_ID.into(), base_name.into());
        if do_swizzle {
            for i in 0..comp {
                for set in [["x", "y", "z", "w"], ["r", "g", "b", "a"]] {
                    cls.variables.insert(set[i].into(), base_name.into());
                }
            }
        }
    }

    fn generate_swizzles(&mut self, id: &str, base: &str, comp: usize) {
        let index = self.lookup_class(id);
        for set in [["x", "y", "z", "w"], ["r", "g", "b", "a"]] {
            for len in 2..=4usize {
                let mut combos = vec![String::new()];
                for _ in 0..len {
                    let mut next = Vec::new();
                    for prefix in &combos {
                        for i in 0..comp {
                            next.push(format!("{prefix}{}", set[i]));
                        }
                    }
                    combos = next;
                }
                let return_type = format!("{base}{len}");
                for combo in combos {
                    self.classes[index].variables
                        .insert(combo.clone(), return_type.clone());
                    self.classes[index].functions
                        .insert(combo, return_type.clone());
                }
            }
        }
    }

    fn add_builtin_function(&mut self, f: BuiltinFunc,
                            allow_vector_promotion: bool, is_constexpr: bool) {
        self.functions.push(SymbolFunction {
            is_error: f.id == ERR_SYMBOL,
            identifier: f.id,
            return_type: f.return_type,
            arg_types: f.arg_types,
            is_constexpr,
            is_builtin: true,
            allow_vector_promotion,
        });
    }

    pub fn get_literal_type(&self, lit: &str) -> usize {
        if lit == "true" || lit == "false" {
            return self.lookup_class("bool");
        }
        let s = lit.to_lowercase();
        let is_hex = s.starts_with("0x");
        let has_decimal = s.contains('.');
        let has_exponent = !is_hex && s.contains('e');
        let has_float_suffix = !is_hex && s.ends_with('f');
        if has_decimal || has_exponent || has_float_suffix {
            return self.lookup_class("float");
        }
        if s.ends_with('u') {
            return self.lookup_class("uint");
        }
        self.lookup_class("int")
    }

    pub fn get_conversion_rank(&self, from: usize, to: usize,
                               ctor_conversion: bool) -> MatchRank {
        if from == to {
            return MatchRank::EXACT;
        }
        let from_cls = &self.classes[from];
        let to_cls = &self.classes[to];
        if !from_cls.is_builtin() {
            if !to_cls.is_builtin() && !from_cls.inheritance.is_empty() {
                if let Some(pos) = from_cls.inheritance.iter()
                    .position(|c| *c == to) {
                    return MatchRank { kind: 1,
                                       conversion_index: pos as u8 + 1 };
                }
            }
            return MatchRank::NONE;
        }
        if from_cls.builtin_class == to_cls.builtin_class {
            return if from_cls.is_enum {
                MatchRank::PROMOTION
            } else {
                MatchRank::CONVERSION
            };
        }
        let from_raw = from_cls.builtin_class;
        let to_raw = to_cls.builtin_class;
        let from_len = from_raw & builtin::LEN_MASK;
        let to_len = to_raw & builtin::LEN_MASK;
        let both_numeric = from_raw & builtin::FLAG_NUMERIC != 0
            && to_raw & builtin::FLAG_NUMERIC != 0;
        let promote_mask = builtin::FLAG_INTEGER | builtin::FLAG_SIGN;
        let is_promotion = from_raw & promote_mask == to_raw & promote_mask;
        if from_len == to_len {
            if from_len == 1 && (both_numeric || ctor_conversion) {
                return if is_promotion {
                    MatchRank::PROMOTION
                } else {
                    MatchRank::CONVERSION
                };
            }
            if ctor_conversion {
                return MatchRank::CONVERSION;
            }
        }
        MatchRank::NONE
    }

    /// Resolve `auto` from an initializer type; nested/multiple
    /// initializer forms are diagnostics.
    pub fn resolve_auto_type(
        &self, identifier: &str, initializer: AutoInitializer,
    ) -> (usize, Option<Diagnostic>) {
        match initializer {
            AutoInitializer::Expr(ty) => (ty, None),
            AutoInitializer::Single(ty) => (ty, None),
            AutoInitializer::Nested => (self.err_cls(), Some(diag(
                "AutoTypeNestedInitializer", identifier.to_string()))),
            AutoInitializer::Multiple => (self.err_cls(), Some(diag(
                "AutoTypeMultipleExpressions", identifier.to_string()))),
            AutoInitializer::None => (self.err_cls(), None),
        }
    }

    /// Mangle template arguments. Each param is a type name (typename
    /// args) or a constexpr int (value args).
    pub fn mangle_identifier(
        &self, args: &[(bool, String)], params: &[TemplateParam],
    ) -> (StringPair, Option<Diagnostic>) {
        let mut result = StringPair::default();
        let mut err = None;
        for (i, (is_typename, arg_type)) in args.iter().enumerate() {
            let Some(param) = params.get(i) else {
                err = Some(diag("TemplateMissingArgument", arg_type.clone()));
                continue;
            };
            if *is_typename {
                match param {
                    TemplateParam::Type(name) => {
                        let ty = self.lookup_class(name);
                        if self.classes[ty].is_error {
                            err = Some(diag("UnknownIdentifier", name.clone()));
                        } else {
                            result.str += &format!("T{}", self.classes[ty].identifier);
                            result.str_debug +=
                                &format!(", {}", self.classes[ty].identifier);
                        }
                    }
                    _ => {
                        err = Some(diag("TemplateInvalidArg", arg_type.clone()));
                    }
                }
            } else {
                match param {
                    TemplateParam::Value(val, is_constexpr) => {
                        if !is_constexpr {
                            err = Some(diag("TemplateParameterNotConstexpr",
                                            String::new()));
                        }
                        if arg_type == "bool" {
                            result.str += if *val != 0 { "Ttrue" } else { "Tfalse" };
                        } else {
                            result.str += &format!("T{}{}",
                                if *val < 0 { "_" } else { "" }, val.abs());
                        }
                        result.str_debug += &format!(", {val}");
                    }
                    _ => {
                        err = Some(diag("TemplateInvalidArg", arg_type.clone()));
                    }
                }
            }
        }
        (result, err)
    }

    /// Constant-expression to string over pre-classified nodes.
    pub fn expr_to_string(
        &self, nodes: &[ExprNode], node_count: &mut i32,
        allow_compilation_constant: bool,
    ) -> (String, Option<Diagnostic>) {
        let expr_type = if allow_compilation_constant {
            "static branch condition"
        } else {
            "constant expression"
        };
        let mut out = String::new();
        for node in nodes {
            match node {
                ExprNode::Variable(name) => {
                    let Some(var) = self.variable_by_name.get(name)
                        .map(|i| &self.variables[*i]) else {
                        return ("0".into(), Some(diag(
                            "UnknownVariable", name.clone())));
                    };
                    if var.is_error {
                        return ("0".into(), Some(diag(
                            "UnknownVariable", name.clone())));
                    }
                    if allow_compilation_constant && var.is_compilation_const {
                        out += &format!("SRT_CONSTANT_{}", var.identifier);
                    } else if !var.is_constexpr {
                        return ("0".into(), Some(diag(
                            "NonConstVariableInExpr", expr_type.into())));
                    } else {
                        out += &var.value_text;
                    }
                    *node_count += 1;
                }
                ExprNode::FuncCall => {
                    return ("0".into(), Some(diag(
                        "ExprCannotContainFunctionCalls", expr_type.into())));
                }
                ExprNode::Sub(inner) => {
                    let (text, err) = self.expr_to_string(
                        inner, node_count, allow_compilation_constant);
                    out += &format!("({text})");
                    *node_count += 1;
                    if err.is_some() {
                        return ("0".into(), err);
                    }
                }
                ExprNode::OpOrNumber(text) => {
                    out += text;
                    out += " "; // Preprocessor operator-spacing workaround.
                    *node_count += 1;
                }
                ExprNode::Unsupported(text) => {
                    return ("0".into(), Some(diag(
                        "UnsupportedSymbolInExpr",
                        format!("{text} in {expr_type}"))));
                }
            }
        }
        (out, None)
    }

    fn types(&self, names: &[&str]) -> Vec<usize> {
        names.iter().map(|n| self.lookup_class(n)).collect()
    }

    pub fn generate_all_builtin_functions(&self) -> Vec<BuiltinFunc> {
        let mut functions = vec![BuiltinFunc {
            return_type: self.err_cls(), id: ERR_SYMBOL.into(), arg_types: vec![],
        }];
        let (uint, str_, void, bool_) = (self.lookup_class("uint"),
            self.lookup_class("string_t"), self.lookup_class("void"),
            self.lookup_class("bool"));
        let push = |functions: &mut Vec<BuiltinFunc>, ret: usize,
                    id: &str, args: Vec<usize>| {
            functions.push(BuiltinFunc {
                return_type: ret, id: id.into(), arg_types: args,
            });
        };
        push(&mut functions, uint, "print_data", vec![uint, str_]);
        push(&mut functions, uint, "print_start", vec![uint]);
        push(&mut functions, void, "static_assert", vec![bool_]);
        for ty in self.types(&["float", "int", "uint"]) {
            push(&mut functions, bool_, "in_range_inclusive", vec![ty, ty, ty]);
            push(&mut functions, bool_, "in_range_exclusive", vec![ty, ty, ty]);
        }
        for name in ["simd_broadcast_first", "simd_min", "simd_max", "simd_or"] {
            push(&mut functions, uint, name, vec![uint]);
        }
        let f = self.types(&["float", "float2", "float3", "float4"]);
        let i = self.types(&["int", "int2", "int3", "int4"]);
        let u = self.types(&["uint", "uint2", "uint3", "uint4"]);
        let b = self.types(&["bool", "bool2", "bool3", "bool4"]);
        let add_unary = |functions: &mut Vec<BuiltinFunc>, name: &str,
                         types: &[usize]| {
            for t in types {
                functions.push(BuiltinFunc {
                    return_type: *t, id: name.into(), arg_types: vec![*t],
                });
            }
        };
        let add_binary = |functions: &mut Vec<BuiltinFunc>, name: &str,
                          types: &[usize]| {
            for t in types {
                functions.push(BuiltinFunc {
                    return_type: *t, id: name.into(), arg_types: vec![*t, *t],
                });
            }
        };
        let add_ternary = |functions: &mut Vec<BuiltinFunc>, name: &str,
                           types: &[usize]| {
            for t in types {
                functions.push(BuiltinFunc {
                    return_type: *t, id: name.into(),
                    arg_types: vec![*t, *t, *t],
                });
            }
        };
        for name in ["radians", "degrees", "sin", "cos", "tan", "asin",
                     "acos", "atan", "sinh", "cosh", "tanh", "asinh",
                     "acosh", "atanh", "sinf", "cosf", "tanf", "atanf",
                     "exp", "log", "sqrt", "inversesqrt", "expf", "sqrtf",
                     "floor", "trunc", "round", "ceil", "fract",
                     "saturate", "floorf", "ceilf"] {
            add_unary(&mut functions, name, &f);
        }
        add_binary(&mut functions, "atan", &f);
        add_binary(&mut functions, "pow", &f);
        for idx in 0..4 {
            push(&mut functions, b[idx], "isnan", vec![f[idx]]);
            push(&mut functions, b[idx], "isinf", vec![f[idx]]);
        }
        add_unary(&mut functions, "abs", &f);
        add_unary(&mut functions, "abs", &i);
        add_unary(&mut functions, "sign", &f);
        add_unary(&mut functions, "sign", &i);
        add_binary(&mut functions, "mod", &f);
        add_binary(&mut functions, "modf", &f);
        for types in [&f, &i, &u] {
            add_binary(&mut functions, "min", types);
            add_binary(&mut functions, "max", types);
            add_ternary(&mut functions, "clamp", types);
            // Vector-scalar variants.
            for idx in 1..4 {
                for name in ["min", "max"] {
                    push(&mut functions, types[idx], name,
                         vec![types[idx], types[0]]);
                }
                push(&mut functions, types[idx], "clamp",
                     vec![types[idx], types[0], types[0]]);
            }
        }
        add_ternary(&mut functions, "mix", &f);
        for idx in 0..4 {
            push(&mut functions, f[idx], "mix", vec![f[idx], f[idx], b[idx]]);
            push(&mut functions, f[idx], "select", vec![f[idx], f[idx], b[idx]]);
            if idx > 0 {
                push(&mut functions, f[idx], "mix",
                     vec![f[idx], f[idx], f[0]]);
            }
        }
        add_binary(&mut functions, "step", &f);
        add_ternary(&mut functions, "smoothstep", &f);
        add_ternary(&mut functions, "fma", &f);
        // Matrix conversion + packing.
        for (ret, arg, name) in [
            ("float2x2", "float3x3", "to_float2x2"),
            ("float2x2", "float4x4", "to_float2x2"),
            ("float3x3", "float4x4", "to_float3x3"),
            ("float3x3", "float2x2", "to_float3x3"),
            ("float4x4", "float2x2", "to_float4x4"),
            ("float4x4", "float3x3", "to_float4x4"),
            ("float3x3", "float3x4", "to_float3x3"),
            ("uint", "float2", "packUnorm2x16"),
            ("uint", "float2", "packSnorm2x16"),
            ("uint", "float4", "packUnorm4x8"),
            ("uint", "float4", "packSnorm4x8"),
            ("uint", "float2", "packHalf2x16"),
            ("uint", "float4", "packSnorm3x10_1x2"),
            ("float2", "uint", "unpackUnorm2x16"),
            ("float2", "uint", "unpackSnorm2x16"),
            ("float4", "uint", "unpackUnorm4x8"),
            ("float4", "uint", "unpackSnorm4x8"),
            ("float2", "uint", "unpackHalf2x16"),
            ("float4", "uint", "unpackSnorm3x10_1x2"),
        ] {
            push(&mut functions, self.lookup_class(ret), name,
                 vec![self.lookup_class(arg)]);
        }
        for idx in 1..4 {
            push(&mut functions, f[0], "length", vec![f[idx]]);
            push(&mut functions, f[0], "distance", vec![f[idx], f[idx]]);
            push(&mut functions, f[0], "dot", vec![f[idx], f[idx]]);
            push(&mut functions, f[idx], "normalize", vec![f[idx]]);
            push(&mut functions, f[idx], "faceforward",
                 vec![f[idx], f[idx], f[idx]]);
            push(&mut functions, f[idx], "reflect", vec![f[idx], f[idx]]);
            push(&mut functions, f[idx], "refract",
                 vec![f[idx], f[idx], f[0]]);
            push(&mut functions, bool_, "any", vec![b[idx]]);
            push(&mut functions, bool_, "all", vec![b[idx]]);
            push(&mut functions, b[idx], "not", vec![b[idx]]);
        }
        push(&mut functions, f[3], "cross", vec![f[3], f[3]]);
        let all_mats = self.types(&["float2x2", "float2x3", "float2x4",
            "float3x2", "float3x3", "float3x4", "float4x2", "float4x3",
            "float4x4"]);
        for m in &all_mats {
            push(&mut functions, *m, "transpose", vec![*m]);
        }
        for m in self.types(&["float2x2", "float3x3", "float4x4"]) {
            push(&mut functions, f[0], "determinant", vec![m]);
            push(&mut functions, m, "inverse", vec![m]);
        }
        add_unary(&mut functions, "bitfieldReverse", &i);
        add_unary(&mut functions, "bitfieldReverse", &u);
        for idx in 0..4 {
            for input in [u[idx], i[idx]] {
                for name in ["bitCount", "findLSB", "findMSB"] {
                    push(&mut functions, i[idx], name, vec![input]);
                }
            }
            for types in [&i, &u] {
                push(&mut functions, types[idx], "bitfieldExtract",
                     vec![types[idx], i[0], i[0]]);
                push(&mut functions, types[idx], "bitfieldInsert",
                     vec![types[idx], types[idx], i[0], i[0]]);
            }
        }
        for name in ["atomicAdd", "atomicMin", "atomicMax", "atomicAnd",
                     "atomicOr", "atomicXor", "atomicExchange"] {
            push(&mut functions, i[0], name, vec![i[0], i[0]]);
            push(&mut functions, u[0], name, vec![u[0], u[0]]);
        }
        push(&mut functions, i[0], "atomicCompSwap", vec![i[0], i[0], i[0]]);
        push(&mut functions, u[0], "atomicCompSwap", vec![u[0], u[0], u[0]]);
        for name in ["gpu_dfdx", "gpu_dfdy", "gpu_fwidth"] {
            add_unary(&mut functions, name, &f);
        }
        for name in ["gpu_discard_fragment", "barrier", "memoryBarrier"] {
            push(&mut functions, void, name, vec![]);
        }
        push(&mut functions, void, "assert", vec![bool_]);
        functions
    }

    pub fn generate_all_builtin_constexpr_functions(&self) -> Vec<BuiltinFunc> {
        let mut functions = Vec::new();
        let f = self.types(&["float", "float2", "float3", "float4"]);
        let i = self.types(&["int", "int2", "int3", "int4"]);
        let u = self.types(&["uint", "uint2", "uint3", "uint4"]);
        let b = self.types(&["bool", "bool2", "bool3", "bool4"]);
        for op in ["lessThan", "lessThanEqual", "greaterThan",
                   "greaterThanEqual", "equal", "notEqual"] {
            for idx in 1..4 {
                for types in [&f, &i, &u] {
                    functions.push(BuiltinFunc {
                        return_type: b[idx], id: op.into(),
                        arg_types: vec![types[idx], types[idx]],
                    });
                }
            }
        }
        for idx in 0..4 {
            for (ret, arg, name) in [
                (i[idx], f[idx], "floatBitsToInt"),
                (u[idx], f[idx], "floatBitsToUint"),
                (f[idx], i[idx], "intBitsToFloat"),
                (f[idx], u[idx], "uintBitsToFloat"),
            ] {
                functions.push(BuiltinFunc {
                    return_type: ret, id: name.into(), arg_types: vec![arg],
                });
            }
        }
        functions
    }

    /// Constructors for builtin scalar/vector/matrix types (full
    /// generation lives in constructor.cc; representative set here).
    pub fn generate_all_constructors(&self) -> Vec<BuiltinFunc> {
        let mut functions = Vec::new();
        for name in ["float", "int", "uint", "bool", "float2", "float3",
                     "float4", "int2", "int3", "int4", "uint2", "uint3",
                     "uint4", "bool2", "bool3", "bool4", "float2x2",
                     "float3x3", "float4x4"] {
            let ty = self.lookup_class(name);
            functions.push(BuiltinFunc {
                return_type: ty, id: name.into(), arg_types: vec![ty],
            });
        }
        functions
    }
}

#[derive(Clone, Copy, Debug)]
pub enum AutoInitializer {
    Expr(usize),
    Single(usize),
    Nested,
    Multiple,
    None,
}
#[derive(Clone, Debug)]
pub enum TemplateParam {
    Type(String),
    Value(i32, bool),
}
#[derive(Clone, Debug)]
pub enum ExprNode {
    Variable(String),
    FuncCall,
    Sub(Vec<ExprNode>),
    OpOrNumber(String),
    Unsupported(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtins_registered() {
        let table = SymbolTable::new();
        assert!(table.class(table.lookup_class("float4")).comp_len == 4);
        assert!(table.class(table.lookup_class("float3x3")).comp_len == 9);
        assert!(table.class(table.lookup_class("float2")).variables
            .contains_key("xy"));
        assert_eq!(table.image_formats[&38], "UFLOAT_11_11_10");
        assert_eq!(table.class(table.get_literal_type("1.0f")).identifier,
                   "float");
        assert_eq!(table.class(table.get_literal_type("1u")).identifier,
                   "uint");
        assert_eq!(table.class(table.get_literal_type("0x10")).identifier,
                   "int");
        let int = table.lookup_class("int");
        let float = table.lookup_class("float");
        assert_eq!(table.get_conversion_rank(int, int, false),
                   MatchRank::EXACT);
        assert_eq!(table.get_conversion_rank(int, float, false),
                   MatchRank::CONVERSION);
        let (mangled, err) = table.mangle_identifier(
            &[(true, "typename".into()), (false, "int".into())],
            &[TemplateParam::Type("float".into()),
              TemplateParam::Value(-3, true)]);
        assert!(err.is_none());
        assert_eq!(mangled.str, "TfloatT_3");
        assert!(table.functions.iter().any(|f| f.identifier == "sin"));
        assert!(table.functions.iter().any(|f| f.identifier == "lessThan"
            && f.is_constexpr));
    }
}

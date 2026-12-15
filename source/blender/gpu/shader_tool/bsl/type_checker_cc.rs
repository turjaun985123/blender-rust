//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/type_checker.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Pratt parser + symbol tables become a typed expression tree and
//! identifier tables; operator/constexpr semantics are mirrored.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/type_checker.cc";
pub const ORIGINAL_LINES: u32 = 906;
pub const STATUS: &str = "written-partial: AST/symbol/operator-table wiring (stand-ins)";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: &'static str,
    pub message: String,
}
fn diag(kind: &'static str, message: String) -> Diagnostic {
    Diagnostic { kind, message }
}

/// Constexpr value: component bit patterns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConstexprValue {
    pub values: Vec<u32>,
}
impl ConstexprValue {
    pub fn scalar(v: u32) -> Self { Self { values: vec![v] } }
    pub fn get(&self, i: usize) -> u32 {
        self.values.get(i).copied().unwrap_or(0)
    }
    pub fn as_int(&self, i: usize) -> i32 { self.get(i) as i32 }
    pub fn as_uint(&self, i: usize) -> u32 { self.get(i) }
    pub fn as_float(&self, i: usize) -> f32 { f32::from_bits(self.get(i)) }
    pub fn as_bool(&self, i: usize) -> bool { self.get(i) != 0 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExprFlag(pub u8);
impl ExprFlag {
    pub const NONE: Self = Self(0);
    pub const IS_CONSTANT: Self = Self(1);
    pub const IS_CONSTEXPR: Self = Self(2);
    pub fn contains(&self, o: Self) -> bool { self.0 & o.0 != 0 }
}
impl std::ops::BitOr for ExprFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for ExprFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

#[derive(Clone, Debug)]
pub struct ExpressionResult {
    pub ty: String,
    pub value: ConstexprValue,
    pub array_dim: u8,
    pub flags: ExprFlag,
    pub is_temporary: bool,
    pub is_ptr: bool,
}
impl ExpressionResult {
    pub fn from_class(ty: &str) -> Self {
        Self {
            ty: ty.to_string(),
            value: ConstexprValue::scalar(0),
            array_dim: 0,
            flags: ExprFlag::NONE,
            is_temporary: true,
            is_ptr: false,
        }
    }
    pub fn constexpr(ty: &str, value: ConstexprValue,
                     is_temporary: bool) -> Self {
        Self {
            ty: ty.to_string(),
            value,
            array_dim: 0,
            flags: ExprFlag::IS_CONSTEXPR | ExprFlag::IS_CONSTANT,
            is_temporary,
            is_ptr: false,
        }
    }
    pub fn is_constexpr(&self) -> bool {
        self.flags.contains(ExprFlag::IS_CONSTEXPR)
    }
    pub fn is_constant(&self) -> bool {
        self.flags.contains(ExprFlag::IS_CONSTANT)
    }
    pub fn is_error(&self) -> bool { self.ty == "ERROR_SYMBOL" }
}

/// Type facts: component length and base family.
pub fn type_info(ty: &str) -> Option<(&'static str, usize)> {
    match ty {
        "float" => Some(("float", 1)),
        "int" => Some(("int", 1)),
        "uint" => Some(("uint", 1)),
        "bool" | "bool32_t" => Some(("bool", 1)),
        "string_t" => Some(("string_t", 1)),
        _ => {
            let (base, digits) = ty.split_at(ty.len().saturating_sub(1));
            let len: usize = digits.parse().ok()?;
            if !(2..=4).contains(&len) {
                return None;
            }
            let base = match base {
                "float" => "float", "int" => "int", "uint" => "uint",
                "bool" => "bool", _ => return None,
            };
            Some((base, len))
        }
    }
}
pub fn is_numeric(ty: &str) -> bool {
    matches!(type_info(ty), Some(("float" | "int" | "uint", _)))
}
pub fn make_type(base: &str, len: usize) -> String {
    if len == 1 { base.to_string() } else { format!("{base}{len}") }
}

#[derive(Clone, Debug)]
pub struct VariableInfo {
    pub ty: String,
    pub value: ConstexprValue,
    pub array_dimensions: i8,
    pub is_constexpr: bool,
    pub is_const: bool,
    pub is_ptr: bool,
}
#[derive(Clone, Debug)]
pub struct FunctionInfo {
    pub return_type: String,
    pub is_constexpr: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TypeChecker {
    pub variables: HashMap<String, VariableInfo>,
    pub functions: HashMap<String, FunctionInfo>,
    /// "class.member" -> type.
    pub members: HashMap<String, String>,
    /// "class.method" -> function.
    pub methods: HashMap<String, FunctionInfo>,
    pub classes: Vec<String>,
    pub is_reference: bool,
}

/// Expression tree stand-in for parser AST nodes.
#[derive(Clone, Debug)]
pub enum Expr {
    Variable(String),
    Constructor(String, Vec<Expr>),
    Call(String, Vec<Expr>),
    Number(String),
    StrLit,
    Paren(Box<Expr>),
    Member(Box<Expr>, String, bool),
    MemberCall(Box<Expr>, String, Vec<Expr>),
    CallValue(Box<Expr>, Vec<Expr>),
    Subscript(Box<Expr>, Box<Expr>),
    Prefix(&'static str, Box<Expr>),
    Suffix(&'static str, Box<Expr>),
    Comma(Box<Expr>, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Invalid,
}

impl TypeChecker {
    pub fn expr_type_analysis(&mut self, expr: &Expr)
                              -> (ExpressionResult, Option<Diagnostic>) {
        let mut err = None;
        let result = self.eval(expr, &mut err);
        (result, err)
    }
    fn error(&self, err: &mut Option<Diagnostic>, kind: &'static str,
             message: String) -> ExpressionResult {
        if err.is_none() {
            *err = Some(diag(kind, message));
        }
        ExpressionResult::from_class("ERROR_SYMBOL")
    }
    fn eval_args(&mut self, args: &[Expr], err: &mut Option<Diagnostic>)
                 -> Vec<ExpressionResult> {
        args.iter().map(|a| self.eval(a, err)).collect()
    }

    fn eval(&mut self, expr: &Expr, err: &mut Option<Diagnostic>)
            -> ExpressionResult {
        match expr {
            Expr::Invalid => self.error(err, "InvalidExprTypeChecker",
                                        String::new()),
            Expr::Variable(name) => match self.variables.get(name) {
                Some(var) => {
                    let mut flags = ExprFlag::NONE;
                    if var.is_constexpr {
                        flags = flags | ExprFlag::IS_CONSTEXPR;
                    }
                    if var.is_const {
                        flags = flags | ExprFlag::IS_CONSTANT;
                    }
                    ExpressionResult {
                        ty: var.ty.clone(),
                        value: var.value.clone(),
                        array_dim: var.array_dimensions as u8,
                        flags,
                        is_temporary: false,
                        is_ptr: var.is_ptr,
                    }
                }
                None => self.error(err, "UnknownVariable", name.clone()),
            },
            Expr::Number(lit) => self.eval_number(lit, err),
            Expr::StrLit => ExpressionResult::from_class("string_t"),
            Expr::Paren(inner) => self.eval(inner, err),
            Expr::Constructor(name, args) => {
                let _ = self.eval_args(args, err);
                if self.classes.iter().any(|c| c == name)
                    || type_info(name).is_some() {
                    ExpressionResult::from_class(name)
                } else {
                    self.error(err, "UnknownIdentifier", name.clone())
                }
            }
            Expr::Call(name, args) => self.eval_call(name, args, err),
            Expr::Member(base, member, deref) => {
                let base_res = self.eval(base, err);
                if *deref && !base_res.is_ptr {
                    return self.error(err, "OperatorInvalidPointer",
                                      String::new());
                }
                let key = format!("{}.{}", base_res.ty, member);
                if let Some(ty) = self.members.get(&key) {
                    return ExpressionResult::from_class(ty);
                }
                if let Some((base_ty, len)) = type_info(&base_res.ty) {
                    let xyzw = member.chars().all(|c| "xyzw".contains(c));
                    let rgba = member.chars().all(|c| "rgba".contains(c));
                    if len > 1 && !member.is_empty() && member.len() <= 4
                        && (xyzw || rgba) {
                        return ExpressionResult::from_class(
                            &make_type(base_ty, member.len()));
                    }
                }
                self.error(err, "UnknownMember", member.clone())
            }
            Expr::MemberCall(base, method, args) => {
                let base_res = self.eval(base, err);
                if method == "decltype" {
                    return self.error(err, "UnsupportedDecltypeInExpr",
                                      String::new());
                }
                if self.is_reference {
                    return self.error(
                        err, "FunctionCallNotAllowedInReferenceDefinition",
                        method.clone());
                }
                let _ = self.eval_args(args, err);
                let key = format!("{}.{}", base_res.ty, method);
                if let Some(func) = self.methods.get(&key) {
                    return ExpressionResult::from_class(&func.return_type);
                }
                if let Some((base_ty, len)) = type_info(&base_res.ty) {
                    if len > 1 && !method.is_empty() && method.len() <= 4
                        && method.chars().all(|c| "xyzwrgba".contains(c)) {
                        return ExpressionResult::from_class(
                            &make_type(base_ty, method.len()));
                    }
                }
                self.error(err, "UnknownMember", method.clone())
            }
            Expr::CallValue(base, args) => {
                let _ = self.eval(base, err);
                let _ = self.eval_args(args, err);
                if self.is_reference {
                    return self.error(
                        err, "FunctionCallNotAllowedInReferenceDefinition",
                        String::new());
                }
                self.error(err, "OperatorCalledIsNotFunction", String::new())
            }
            Expr::Subscript(base, index) => {
                let mut base_res = self.eval(base, err);
                let index_res = self.eval(index, err);
                let index_ok = matches!(index_res.ty.as_str(), "int" | "uint");
                if base_res.array_dim > 0 || base_res.is_ptr {
                    if !index_ok {
                        return self.error(err, "SubscriptNotInt",
                                          String::new());
                    }
                    if self.is_reference && !index_res.is_constant() {
                        return self.error(
                            err, "ReferenceCannotBindNonConstSubscript",
                            String::new());
                    }
                    if base_res.array_dim > 0 {
                        base_res.array_dim -= 1;
                    }
                    base_res.is_ptr = false;
                    base_res
                } else if let Some((base_ty, len)) = type_info(&base_res.ty) {
                    if len > 1 {
                        if !index_ok {
                            return self.error(err, "SubscriptNotInt",
                                              String::new());
                        }
                        return ExpressionResult::from_class(base_ty);
                    }
                    self.error(err, "InvalidSubscript", String::new())
                } else {
                    self.error(err, "InvalidSubscript", String::new())
                }
            }
            Expr::Prefix(op, inner) => self.eval_prefix(op, inner, err),
            Expr::Suffix(op, inner) => {
                let res = self.eval(inner, err);
                if res.array_dim > 0 || res.is_ptr {
                    return self.error(err, "ArrayTypeOperand", String::new());
                }
                if self.is_reference && (*op == "++" || *op == "--") {
                    return self.error(err, "ReferenceCannotBindSideEffect",
                                      String::new());
                }
                if !is_numeric(&res.ty) {
                    return self.error(err, "InvalidUnaryArgumentType",
                                      String::new());
                }
                if res.is_constexpr() && (*op == "++" || *op == "--") {
                    return ExpressionResult::constexpr(
                        &res.ty, res.value.clone(), true);
                }
                res
            }
            Expr::Comma(_, rhs) => self.eval(rhs, err),
            Expr::Binary(op, lhs, rhs) => {
                let left = self.eval(lhs, err);
                let right = self.eval(rhs, err);
                self.eval_binary(op, left, right, err)
            }
            Expr::Ternary(cond, then, els) => {
                let cond_res = self.eval(cond, err);
                if cond_res.ty != "bool" && cond_res.ty != "bool32_t" {
                    return self.error(err, "TypeNotConvertibleToBool",
                                      String::new());
                }
                let then_res = self.eval(then, err);
                let else_res = self.eval(els, err);
                if then_res.ty != else_res.ty {
                    return self.error(err, "OperatorInvalidTernary",
                                      String::new());
                }
                if cond_res.is_constexpr() {
                    let mut chosen = if cond_res.value.as_bool(0) {
                        then_res
                    } else {
                        else_res
                    };
                    chosen.is_temporary = true;
                    chosen
                } else {
                    let mut res = ExpressionResult::from_class(&then_res.ty);
                    if cond_res.is_constant() && then_res.is_constant()
                        && else_res.is_constant() {
                        res.flags = ExprFlag::IS_CONSTANT;
                    }
                    res
                }
            }
        }
    }

    fn eval_number(&self, lit: &str, err: &mut Option<Diagnostic>)
                   -> ExpressionResult {
        if lit == "true" || lit == "false" {
            return ExpressionResult::constexpr(
                "bool", ConstexprValue::scalar((lit == "true") as u32), false);
        }
        let lower = lit.to_lowercase();
        let is_hex = lower.starts_with("0x");
        let is_float = lower.contains('.')
            || (!is_hex && lower.contains('e'))
            || (!is_hex && lower.ends_with('f'));
        if is_float {
            let text = lit.trim_end_matches(['f', 'F']);
            match text.parse::<f32>() {
                Ok(v) => ExpressionResult::constexpr(
                    "float", ConstexprValue::scalar(v.to_bits()), false),
                Err(_) => self.error(err, "InvalidNumberLiteral", lit.into()),
            }
        } else if lower.ends_with('u') {
            let text = lit.trim_end_matches(['u', 'U']);
            let parsed = if is_hex {
                u32::from_str_radix(&text[2..], 16)
            } else {
                text.parse::<u32>()
            };
            match parsed {
                Ok(v) => ExpressionResult::constexpr(
                    "uint", ConstexprValue::scalar(v), false),
                Err(_) => self.error(err, "InvalidNumberLiteral", lit.into()),
            }
        } else {
            let parsed = if is_hex {
                i64::from_str_radix(&lit[2..], 16).map(|v| v as i32)
            } else {
                lit.parse::<i32>()
            };
            match parsed {
                Ok(v) => ExpressionResult::constexpr(
                    "int", ConstexprValue::scalar(v as u32), false),
                Err(_) => self.error(err, "InvalidNumberLiteral", lit.into()),
            }
        }
    }

    fn eval_call(&mut self, name: &str, args: &[Expr],
                 err: &mut Option<Diagnostic>) -> ExpressionResult {
        if name == "decltype" {
            return self.error(err, "UnsupportedDecltypeInExpr", String::new());
        }
        if matches!(name, "resource_table_get" | "interface_get"
                    | "sampler_get" | "buffer_get") {
            let params: Vec<String> = args.iter().map(|a| match a {
                Expr::Variable(v) => v.clone(),
                _ => String::new(),
            }).collect();
            if name == "resource_table_get" {
                if params.len() == 1 && !params[0].is_empty() {
                    return ExpressionResult::from_class(&params[0]);
                }
                return self.error(err, "ExpectedOneTypename", name.into());
            }
            if params.len() == 2 && !params[0].is_empty()
                && !params[1].is_empty() {
                let key = format!("{}.{}", params[0], params[1]);
                if let Some(ty) = self.members.get(&key) {
                    return ExpressionResult::from_class(ty);
                }
                return self.error(err, "UnknownVariable", params[1].clone());
            }
            return self.error(err, "ExpectedOneTypename", name.into());
        }
        if self.is_reference {
            return self.error(
                err, "FunctionCallNotAllowedInReferenceDefinition",
                name.into());
        }
        let arg_results = self.eval_args(args, err);
        let Some(func) = self.functions.get(name).cloned() else {
            return self.error(err, "UnknownFunction", name.into());
        };
        if func.is_constexpr {
            if let Some(res) = self.eval_constexpr_call(name, &arg_results) {
                return res;
            }
        }
        ExpressionResult::from_class(&func.return_type)
    }

    fn eval_constexpr_call(&self, name: &str, args: &[ExpressionResult])
                           -> Option<ExpressionResult> {
        if args.iter().any(|a| !a.is_constexpr() || a.array_dim > 0) {
            return None;
        }
        if let Some((base, len)) = type_info(name) {
            if !(1..=4).contains(&args.len()) {
                return None;
            }
            let mut values = Vec::new();
            if args.len() == 1 {
                let (arg_base, arg_len) =
                    type_info(&args[0].ty).unwrap_or(("int", 1));
                for i in 0..len {
                    let src = if arg_len == 1 { 0 } else { i.min(arg_len - 1) };
                    values.push(convert_component(
                        &args[0].value, src, arg_base, base));
                }
            } else if args.len() == len {
                for arg in args {
                    let (arg_base, _) =
                        type_info(&arg.ty).unwrap_or(("int", 1));
                    values.push(convert_component(&arg.value, 0, arg_base, base));
                }
            } else {
                return None;
            }
            return Some(ExpressionResult::constexpr(
                name, ConstexprValue { values }, true));
        }
        let bitcast = match name {
            "floatBitsToUint" => Some("uint"),
            "floatBitsToInt" => Some("int"),
            "uintBitsToFloat" | "intBitsToFloat" => Some("float"),
            _ => None,
        };
        if let Some(base) = bitcast {
            if args.len() == 1 {
                let (_, len) = type_info(&args[0].ty).unwrap_or(("int", 1));
                return Some(ExpressionResult::constexpr(
                    &make_type(base, len), args[0].value.clone(), true));
            }
            return None;
        }
        if matches!(name, "lessThan" | "lessThanEqual" | "greaterThan"
                    | "greaterThanEqual" | "equal" | "notEqual")
            && args.len() == 2 {
            let (base_a, len_a) = type_info(&args[0].ty)?;
            let (_, len_b) = type_info(&args[1].ty)?;
            if len_a != len_b || len_a <= 1 {
                return None;
            }
            let mut values = Vec::new();
            for i in 0..len_a {
                let result = match base_a {
                    "float" => cmp_op(name, args[0].value.as_float(i) as f64,
                                      args[1].value.as_float(i) as f64),
                    "uint" => cmp_op(name, args[0].value.as_uint(i) as f64,
                                     args[1].value.as_uint(i) as f64),
                    _ => cmp_op(name, args[0].value.as_int(i) as f64,
                                args[1].value.as_int(i) as f64),
                };
                values.push(result as u32);
            }
            return Some(ExpressionResult::constexpr(
                &make_type("bool", len_a), ConstexprValue { values }, true));
        }
        None
    }

    fn eval_prefix(&mut self, op: &str, inner: &Expr,
                   err: &mut Option<Diagnostic>) -> ExpressionResult {
        let mut res = self.eval(inner, err);
        match op {
            "&" => self.error(err, "OperatorAddressOfUnsupported",
                              String::new()),
            "*" => {
                if res.array_dim > 0 {
                    res.array_dim -= 1;
                    res
                } else if res.is_ptr {
                    res.is_ptr = false;
                    res
                } else {
                    self.error(err, "InvalidIndirection", String::new())
                }
            }
            _ => {
                if res.array_dim > 0 || res.is_ptr {
                    return self.error(err, "ArrayTypeOperand", String::new());
                }
                if self.is_reference && (op == "++" || op == "--") {
                    return self.error(err, "ReferenceCannotBindSideEffect",
                                      String::new());
                }
                let (base, len) = type_info(&res.ty).unwrap_or(("int", 1));
                let valid = match op {
                    "!" => base == "bool",
                    "~" => base == "int" || base == "uint",
                    _ => is_numeric(&res.ty),
                };
                if !valid {
                    return self.error(err, "InvalidUnaryArgumentType",
                                      String::new());
                }
                if res.is_constexpr() {
                    let mut values = Vec::new();
                    for i in 0..len {
                        values.push(match (op, base) {
                            ("++", "float") =>
                                (res.value.as_float(i) + 1.0).to_bits(),
                            ("--", "float") =>
                                (res.value.as_float(i) - 1.0).to_bits(),
                            ("++", _) => res.value.get(i).wrapping_add(1),
                            ("--", _) => res.value.get(i).wrapping_sub(1),
                            ("+", _) => res.value.get(i),
                            ("-", "float") =>
                                (-res.value.as_float(i)).to_bits(),
                            ("-", _) => (res.value.get(i) as i32)
                                .wrapping_neg() as u32,
                            ("!", _) => (!res.value.as_bool(i)) as u32,
                            ("~", _) => !res.value.get(i),
                            _ => res.value.get(i),
                        });
                    }
                    return ExpressionResult::constexpr(
                        &res.ty, ConstexprValue { values }, true);
                }
                res.is_temporary = true;
                res
            }
        }
    }

    fn eval_binary(&self, op: &str, left: ExpressionResult,
                   right: ExpressionResult, err: &mut Option<Diagnostic>)
                   -> ExpressionResult {
        if left.array_dim > 0 || right.array_dim > 0
            || left.is_ptr || right.is_ptr {
            return self.error(err, "ArrayTypeOperand", String::new());
        }
        let (base_a, len_a) = type_info(&left.ty).unwrap_or(("invalid", 0));
        let (base_b, len_b) = type_info(&right.ty).unwrap_or(("invalid", 0));
        let comparison = matches!(op, "<" | "<=" | ">" | ">=" | "==" | "!=");
        let logical = matches!(op, "&&" | "||");
        let bitwise = matches!(op, "&" | "^" | "|" | "<<" | ">>");
        let valid = if logical {
            base_a == "bool" && base_b == "bool" && len_a == 1 && len_b == 1
        } else if comparison || bitwise {
            let fam = |b: &str| if bitwise {
                matches!(b, "int" | "uint")
            } else {
                matches!(b, "float" | "int" | "uint")
            };
            fam(base_a) && fam(base_b)
                && (len_a == len_b || len_a == 1 || len_b == 1)
        } else {
            is_numeric(&left.ty) && is_numeric(&right.ty)
                && (len_a == len_b || len_a == 1 || len_b == 1)
        };
        if !valid {
            return self.error(err, "InvalidBinaryOperands", String::new());
        }
        let out_len = len_a.max(len_b);
        let out_base = if comparison || logical { "bool" } else { base_a };
        let out_ty = make_type(out_base, out_len);
        if !(left.is_constexpr() && right.is_constexpr()) {
            let mut res = ExpressionResult::from_class(&out_ty);
            res.flags = left.flags & right.flags;
            return res;
        }
        let mut values = Vec::new();
        for i in 0..out_len {
            let ia = if len_a == 1 { 0 } else { i };
            let ib = if len_b == 1 { 0 } else { i };
            if matches!(op, "/" | "%") {
                let zero = if base_b == "float" {
                    right.value.as_float(ib) == 0.0
                } else {
                    right.value.get(ib) == 0
                };
                if zero {
                    return self.error(err, "ConstexprDivisionByZero",
                                      String::new());
                }
                if base_a == "int" && left.value.as_int(ia) == i32::MIN
                    && right.value.as_int(ib) == -1 {
                    return self.error(err, "ConstexprIntegerOverflow",
                                      String::new());
                }
            }
            if matches!(op, "<<" | ">>") {
                let shift = right.value.as_int(ib);
                if shift < 0 {
                    return self.error(err, "ConstexprShiftNegative",
                                      String::new());
                }
                if shift >= 32 {
                    return self.error(err, "ConstexprShiftTooLarge",
                                      String::new());
                }
            }
            values.push(eval_binary_component(op, base_a,
                                              &left.value, ia,
                                              &right.value, ib));
        }
        ExpressionResult::constexpr(&out_ty, ConstexprValue { values }, true)
    }
}

fn cmp_op(name: &str, a: f64, b: f64) -> bool {
    match name {
        "lessThan" => a < b,
        "lessThanEqual" => a <= b,
        "greaterThan" => a > b,
        "greaterThanEqual" => a >= b,
        "equal" => a == b,
        _ => a != b,
    }
}

fn convert_component(value: &ConstexprValue, i: usize, from: &str,
                     to: &str) -> u32 {
    match (from, to) {
        ("float", "int") => value.as_float(i) as i32 as u32,
        ("float", "uint") => value.as_float(i) as u32,
        ("float", "bool") => (value.as_float(i) != 0.0) as u32,
        ("int", "float") => (value.as_int(i) as f32).to_bits(),
        ("uint", "float") => (value.as_uint(i) as f32).to_bits(),
        ("int", "bool") | ("uint", "bool") => (value.get(i) != 0) as u32,
        ("bool", "float") => (value.as_bool(i) as u32 as f32).to_bits(),
        _ => value.get(i),
    }
}

fn eval_binary_component(op: &str, base: &str, a: &ConstexprValue, ia: usize,
                         b: &ConstexprValue, ib: usize) -> u32 {
    if base == "float" && !matches!(op, "&" | "^" | "|" | "<<" | ">>"
                                    | "&&" | "||") {
        let (x, y) = (a.as_float(ia), b.as_float(ib));
        return match op {
            "*" => (x * y).to_bits(), "/" => (x / y).to_bits(),
            "%" => (x % y).to_bits(), "+" => (x + y).to_bits(),
            "-" => (x - y).to_bits(),
            "<" => (x < y) as u32, "<=" => (x <= y) as u32,
            ">" => (x > y) as u32, ">=" => (x >= y) as u32,
            "==" => (x == y) as u32, "!=" => (x != y) as u32,
            _ => 0,
        };
    }
    if base == "bool" {
        let (x, y) = (a.as_bool(ia), b.as_bool(ib));
        return match op {
            "&&" => (x && y) as u32, "||" => (x || y) as u32,
            "==" => (x == y) as u32, "!=" => (x != y) as u32,
            _ => 0,
        };
    }
    let (x, y) = (a.as_int(ia), b.as_int(ib));
    let (ux, uy) = (a.as_uint(ia), b.as_uint(ib));
    match op {
        "*" => x.wrapping_mul(y) as u32,
        "/" => if base == "uint" { ux / uy } else { (x / y) as u32 },
        "%" => if base == "uint" { ux % uy } else { (x % y) as u32 },
        "<<" => ux.wrapping_shl(uy),
        ">>" => if base == "uint" { ux.wrapping_shr(uy) }
                else { x.wrapping_shr(uy) as u32 },
        "+" => x.wrapping_add(y) as u32,
        "-" => x.wrapping_sub(y) as u32,
        "<" => (if base == "uint" { ux < uy } else { x < y }) as u32,
        "<=" => (if base == "uint" { ux <= uy } else { x <= y }) as u32,
        ">" => (if base == "uint" { ux > uy } else { x > y }) as u32,
        ">=" => (if base == "uint" { ux >= uy } else { x >= y }) as u32,
        "==" => (ux == uy) as u32,
        "!=" => (ux != uy) as u32,
        "&" => ux & uy,
        "^" => ux ^ uy,
        "|" => ux | uy,
        _ => 0,
    }
}

/// Pratt error -> diagnostic mapping.
pub fn pratt_error_diagnostic(kind: &str) -> &'static str {
    match kind {
        "ExpectedParenthesis" => "ParserExpectedParenthesis",
        "ExpectedColon" => "ParserExpectedColon",
        "InvalidOperator" => "ParserInvalidOperatorToken",
        _ => "ParserInvalidExpression",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constexpr_binary() {
        let mut checker = TypeChecker::default();
        let expr = Expr::Binary("+", Box::new(Expr::Number("2".into())),
                                Box::new(Expr::Number("3".into())));
        let (res, err) = checker.expr_type_analysis(&expr);
        assert!(err.is_none());
        assert_eq!(res.ty, "int");
        assert_eq!(res.value.as_int(0), 5);
        let expr = Expr::Binary("/", Box::new(Expr::Number("1".into())),
                                Box::new(Expr::Number("0".into())));
        let (_, err) = checker.expr_type_analysis(&expr);
        assert_eq!(err.unwrap().kind, "ConstexprDivisionByZero");
        let expr = Expr::Call("decltype".into(), vec![]);
        let (_, err) = checker.expr_type_analysis(&expr);
        assert_eq!(err.unwrap().kind, "UnsupportedDecltypeInExpr");
    }
}

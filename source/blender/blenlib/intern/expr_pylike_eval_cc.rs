//! Rust port of upstream Blender file `source/blender/blenlib/intern/expr_pylike_eval.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Evaluator for a Python-expression subset over f64: literals, pi/True/
//! False, + - * /, comparisons (chained), and/or/not, ternary if/else,
//! min/max and math builtins. Compiled to a stack-machine opcode list with
//! constant folding. Omission: FP exception flags (fenv) are approximated
//! by inspecting operation inputs/results.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/expr_pylike_eval.cc";
pub const ORIGINAL_LINES: u32 = 1072;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalStatus {
    Success,
    Invalid,
    FatalError,
    MathError,
    DivByZero,
}

type UnaryFn = fn(f64) -> f64;
type BinaryFn = fn(f64, f64) -> f64;
type TernaryFn = fn(f64, f64, f64) -> f64;

#[derive(Clone, Copy, Debug)]
enum Op {
    Const(f64),
    Func1(UnaryFn),
    Func2(BinaryFn),
    Func3(TernaryFn),
    Parameter(usize),
    Min(usize),
    Max(usize),
    Jmp(i32),
    JmpElse(i32),
    JmpOr(i32),
    JmpAnd(i32),
    CmpChain(BinaryFn, i32),
}
impl Op {
    fn jump_offset_mut(&mut self) -> Option<&mut i32> {
        match self {
            Op::Jmp(o) | Op::JmpElse(o) | Op::JmpOr(o) | Op::JmpAnd(o)
            | Op::CmpChain(_, o) => Some(o),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ExprPyLikeParsed {
    ops: Vec<Op>,
    max_stack: usize,
}
impl ExprPyLikeParsed {
    pub fn is_valid(&self) -> bool { !self.ops.is_empty() }
    pub fn is_constant(&self) -> bool {
        self.ops.len() == 1 && matches!(self.ops[0], Op::Const(_))
    }
    pub fn is_using_param(&self, index: usize) -> bool {
        self.ops.iter().any(|op| matches!(op, Op::Parameter(i) if *i == index))
    }
    pub fn eval(&self, param_values: &[f64]) -> (EvalStatus, f64) {
        if !self.is_valid() {
            return (EvalStatus::Invalid, 0.0);
        }
        if self.max_stack == 0 || self.max_stack > 1000 {
            return (EvalStatus::FatalError, 0.0);
        }
        let mut stack: Vec<f64> = Vec::with_capacity(self.max_stack);
        let mut flags = (false, false); // (invalid, div_by_zero)
        let mut check = |inputs: &[f64], result: f64, flags: &mut (bool, bool)| {
            if result.is_nan() && inputs.iter().all(|v| !v.is_nan()) {
                flags.0 = true;
            }
            if result.is_infinite() && inputs.iter().all(|v| v.is_finite()) {
                flags.1 = true;
            }
        };
        let mut pc: i64 = 0;
        while pc >= 0 && (pc as usize) < self.ops.len() {
            let op = self.ops[pc as usize];
            match op {
                Op::Const(v) => {
                    if stack.len() >= self.max_stack {
                        return (EvalStatus::FatalError, 0.0);
                    }
                    stack.push(v);
                }
                Op::Parameter(i) => {
                    if stack.len() >= self.max_stack || i >= param_values.len() {
                        return (EvalStatus::FatalError, 0.0);
                    }
                    stack.push(param_values[i]);
                }
                Op::Func1(f) => {
                    let Some(a) = stack.last_mut() else {
                        return (EvalStatus::FatalError, 0.0);
                    };
                    let input = *a;
                    *a = f(input);
                    check(&[input], *a, &mut flags);
                }
                Op::Func2(f) => {
                    if stack.len() < 2 { return (EvalStatus::FatalError, 0.0); }
                    let b = stack.pop().unwrap();
                    let a = *stack.last().unwrap();
                    let r = f(a, b);
                    check(&[a, b], r, &mut flags);
                    *stack.last_mut().unwrap() = r;
                }
                Op::Func3(f) => {
                    if stack.len() < 3 { return (EvalStatus::FatalError, 0.0); }
                    let c = stack.pop().unwrap();
                    let b = stack.pop().unwrap();
                    let a = *stack.last().unwrap();
                    let r = f(a, b, c);
                    check(&[a, b, c], r, &mut flags);
                    *stack.last_mut().unwrap() = r;
                }
                Op::Min(count) | Op::Max(count) => {
                    if stack.len() < count { return (EvalStatus::FatalError, 0.0); }
                    let is_min = matches!(op, Op::Min(_));
                    for _ in 1..count {
                        let b = stack.pop().unwrap();
                        let a = stack.last_mut().unwrap();
                        *a = if is_min { a.min(b) } else { a.max(b) };
                    }
                }
                Op::Jmp(offset) => pc += offset as i64,
                Op::JmpElse(offset) => {
                    let Some(v) = stack.pop() else {
                        return (EvalStatus::FatalError, 0.0);
                    };
                    if v == 0.0 { pc += offset as i64; }
                }
                Op::JmpOr(offset) | Op::JmpAnd(offset) => {
                    let Some(&v) = stack.last() else {
                        return (EvalStatus::FatalError, 0.0);
                    };
                    let jump = if matches!(op, Op::JmpOr(_)) { v != 0.0 } else { v == 0.0 };
                    if jump {
                        pc += offset as i64;
                    } else {
                        stack.pop();
                    }
                }
                Op::CmpChain(f, offset) => {
                    if stack.len() < 2 { return (EvalStatus::FatalError, 0.0); }
                    let b = stack.pop().unwrap();
                    let a = stack.last_mut().unwrap();
                    if f(*a, b) == 0.0 {
                        *a = 0.0;
                        pc += offset as i64;
                    } else {
                        *a = b;
                    }
                }
            }
            pc += 1;
        }
        if stack.len() != 1 || pc as usize != self.ops.len() {
            return (EvalStatus::FatalError, 0.0);
        }
        let result = stack[0];
        if flags.0 {
            (EvalStatus::MathError, result)
        } else if flags.1 {
            (EvalStatus::DivByZero, result)
        } else {
            (EvalStatus::Success, result)
        }
    }
}

// Built-in operations.
fn op_negate(a: f64) -> f64 { -a }
fn op_mul(a: f64, b: f64) -> f64 { a * b }
fn op_div(a: f64, b: f64) -> f64 { a / b }
fn op_add(a: f64, b: f64) -> f64 { a + b }
fn op_sub(a: f64, b: f64) -> f64 { a - b }
fn op_radians(a: f64) -> f64 { a * std::f64::consts::PI / 180.0 }
fn op_degrees(a: f64) -> f64 { a * 180.0 / std::f64::consts::PI }
fn op_log2(a: f64, b: f64) -> f64 { a.ln() / b.ln() }
fn op_lerp(a: f64, b: f64, x: f64) -> f64 { a * (1.0 - x) + b * x }
fn op_clamp(a: f64) -> f64 { a.clamp(0.0, 1.0) }
fn op_clamp3(a: f64, lo: f64, hi: f64) -> f64 { a.clamp(lo, hi) }
fn op_smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn op_not(a: f64) -> f64 { if a != 0.0 { 0.0 } else { 1.0 } }
fn op_eq(a: f64, b: f64) -> f64 { (a == b) as i32 as f64 }
fn op_ne(a: f64, b: f64) -> f64 { (a != b) as i32 as f64 }
fn op_lt(a: f64, b: f64) -> f64 { (a < b) as i32 as f64 }
fn op_le(a: f64, b: f64) -> f64 { (a <= b) as i32 as f64 }
fn op_gt(a: f64, b: f64) -> f64 { (a > b) as i32 as f64 }
fn op_ge(a: f64, b: f64) -> f64 { (a >= b) as i32 as f64 }

const BUILTIN_CONSTS: &[(&str, f64)] = &[
    ("pi", std::f64::consts::PI),
    ("True", 1.0),
    ("False", 0.0),
];

#[derive(Clone, Copy)]
enum BuiltinFn {
    F1(UnaryFn),
    F2(BinaryFn),
    F3(TernaryFn),
}
impl BuiltinFn {
    fn arg_count(&self) -> usize {
        match self { Self::F1(_) => 1, Self::F2(_) => 2, Self::F3(_) => 3 }
    }
}
const BUILTIN_OPS: &[(&str, BuiltinFn)] = &[
    ("radians", BuiltinFn::F1(op_radians)),
    ("degrees", BuiltinFn::F1(op_degrees)),
    ("abs", BuiltinFn::F1(f64::abs)),
    ("fabs", BuiltinFn::F1(f64::abs)),
    ("floor", BuiltinFn::F1(f64::floor)),
    ("ceil", BuiltinFn::F1(f64::ceil)),
    ("trunc", BuiltinFn::F1(f64::trunc)),
    ("round", BuiltinFn::F1(f64::round)),
    ("int", BuiltinFn::F1(f64::trunc)),
    ("sin", BuiltinFn::F1(f64::sin)),
    ("cos", BuiltinFn::F1(f64::cos)),
    ("tan", BuiltinFn::F1(f64::tan)),
    ("asin", BuiltinFn::F1(f64::asin)),
    ("acos", BuiltinFn::F1(f64::acos)),
    ("atan", BuiltinFn::F1(f64::atan)),
    ("atan2", BuiltinFn::F2(f64::atan2)),
    ("exp", BuiltinFn::F1(f64::exp)),
    ("log", BuiltinFn::F1(f64::ln)),
    ("log", BuiltinFn::F2(op_log2)),
    ("sqrt", BuiltinFn::F1(f64::sqrt)),
    ("pow", BuiltinFn::F2(f64::powf)),
    ("fmod", BuiltinFn::F2(|a, b| a % b)),
    ("lerp", BuiltinFn::F3(op_lerp)),
    ("clamp", BuiltinFn::F1(op_clamp)),
    ("clamp", BuiltinFn::F3(op_clamp3)),
    ("smoothstep", BuiltinFn::F3(op_smoothstep)),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    End,
    Number(f64),
    Ident,
    And,
    Or,
    Not,
    If,
    Else,
    Eq,
    Ne,
    Ge,
    Le,
    Char(u8),
}

struct Parser<'a> {
    param_names: &'a [&'a str],
    input: &'a [u8],
    pos: usize,
    token: Token,
    token_text: String,
    ops: Vec<Op>,
    last_jmp: usize,
    stack_ptr: i64,
    max_stack: i64,
}
impl<'a> Parser<'a> {
    fn add_op(&mut self, op: Op, stack_delta: i64) {
        self.stack_ptr = (self.stack_ptr + stack_delta).max(0);
        self.max_stack = self.max_stack.max(self.stack_ptr);
        self.ops.push(op);
    }
    fn add_jump(&mut self, op: Op) -> usize {
        self.add_op(op, -1);
        self.last_jmp = self.ops.len();
        self.last_jmp
    }
    fn set_jump(&mut self, jump: usize) {
        self.last_jmp = self.ops.len();
        let offset = (self.ops.len() - jump) as i32;
        if let Some(slot) = self.ops[jump - 1].jump_offset_mut() {
            *slot = offset;
        }
    }
    /// Add a function call, constant-folding when the arguments are
    /// constants since the last jump barrier and no FP error occurs.
    fn add_func(&mut self, func: BuiltinFn) -> bool {
        let jmp_gap = self.ops.len() - self.last_jmp;
        let consts = |ops: &[Op], n: usize| -> Option<Vec<f64>> {
            if jmp_gap < n { return None; }
            let mut values = Vec::new();
            for op in &ops[ops.len() - n..] {
                match op {
                    Op::Const(v) => values.push(*v),
                    _ => return None,
                }
            }
            Some(values)
        };
        let foldable = |result: f64, inputs: &[f64]| {
            !(result.is_nan() && inputs.iter().all(|v| !v.is_nan()))
                && !(result.is_infinite() && inputs.iter().all(|v| v.is_finite()))
        };
        match func {
            BuiltinFn::F1(f) => {
                if let Some(v) = consts(&self.ops, 1) {
                    let result = f(v[0]);
                    if foldable(result, &v) {
                        *self.ops.last_mut().unwrap() = Op::Const(result);
                        return true;
                    }
                }
                self.add_op(Op::Func1(f), 0);
            }
            BuiltinFn::F2(f) => {
                if let Some(v) = consts(&self.ops, 2) {
                    let result = f(v[0], v[1]);
                    if foldable(result, &v) {
                        let n = self.ops.len();
                        self.ops[n - 2] = Op::Const(result);
                        self.ops.truncate(n - 1);
                        self.stack_ptr -= 1;
                        return true;
                    }
                }
                self.add_op(Op::Func2(f), -1);
            }
            BuiltinFn::F3(f) => {
                if let Some(v) = consts(&self.ops, 3) {
                    let result = f(v[0], v[1], v[2]);
                    if foldable(result, &v) {
                        let n = self.ops.len();
                        self.ops[n - 3] = Op::Const(result);
                        self.ops.truncate(n - 2);
                        self.stack_ptr -= 2;
                        return true;
                    }
                }
                self.add_op(Op::Func3(f), -2);
            }
        }
        true
    }
    fn next_token(&mut self) -> bool {
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= self.input.len() {
            self.token = Token::End;
            return true;
        }
        let c = self.input[self.pos];
        let next = self.input.get(self.pos + 1).copied();
        // Numbers.
        if c.is_ascii_digit() || (c == b'.' && next.is_some_and(|n| n.is_ascii_digit())) {
            let start = self.pos;
            let mut is_float = false;
            while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
            if self.input.get(self.pos) == Some(&b'.') {
                is_float = true;
                self.pos += 1;
                while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
            }
            if matches!(self.input.get(self.pos), Some(b'e' | b'E')) {
                is_float = true;
                self.pos += 1;
                if matches!(self.input.get(self.pos), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                if !self.input.get(self.pos).is_some_and(|n| n.is_ascii_digit()) {
                    return false;
                }
                while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
            }
            let text = std::str::from_utf8(&self.input[start..self.pos]).unwrap();
            // Forbid C-style octal constants.
            if !is_float && text.starts_with('0') && text[1..].chars().any(|d| d != '0') {
                return false;
            }
            return match text.parse::<f64>() {
                Ok(v) => {
                    self.token = Token::Number(v);
                    true
                }
                Err(_) => false,
            };
        }
        // Two-character comparison tokens.
        if next == Some(b'=') && b"!=><".contains(&c) {
            self.token = match c {
                b'!' => Token::Ne,
                b'=' => Token::Eq,
                b'>' => Token::Ge,
                _ => Token::Le,
            };
            self.pos += 2;
            return true;
        }
        if b"~`!@#$%^&*+-=/\\?:;<>(){}[]|.,\"'".contains(&c) {
            self.token = Token::Char(c);
            self.pos += 1;
            return true;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = self.pos;
            while self.pos < self.input.len()
                && (self.input[self.pos].is_ascii_alphanumeric() || self.input[self.pos] == b'_')
            {
                self.pos += 1;
            }
            self.token_text =
                std::str::from_utf8(&self.input[start..self.pos]).unwrap().to_string();
            self.token = match self.token_text.as_str() {
                "and" => Token::And,
                "or" => Token::Or,
                "not" => Token::Not,
                "if" => Token::If,
                "else" => Token::Else,
                _ => Token::Ident,
            };
            return true;
        }
        false
    }
    fn parse_function_args(&mut self) -> Option<usize> {
        if !self.next_token() || self.token != Token::Char(b'(') || !self.next_token() {
            return None;
        }
        let mut arg_count = 0;
        loop {
            if !self.parse_expr() {
                return None;
            }
            arg_count += 1;
            match self.token {
                Token::Char(b',') => {
                    if !self.next_token() { return None; }
                }
                Token::Char(b')') => {
                    if !self.next_token() { return None; }
                    return Some(arg_count);
                }
                _ => return None,
            }
        }
    }
    fn parse_unary(&mut self) -> bool {
        match self.token {
            Token::Char(b'+') => self.next_token() && self.parse_unary(),
            Token::Char(b'-') => {
                if !(self.next_token() && self.parse_unary()) {
                    return false;
                }
                self.add_func(BuiltinFn::F1(op_negate))
            }
            Token::Char(b'(') => {
                self.next_token() && self.parse_expr()
                    && self.token == Token::Char(b')') && self.next_token()
            }
            Token::Number(v) => {
                self.add_op(Op::Const(v), 1);
                self.next_token()
            }
            Token::Ident => {
                let name = self.token_text.clone();
                // Parameters, reverse order: last duplicate wins.
                for (i, param) in self.param_names.iter().enumerate().rev() {
                    if *param == name {
                        self.add_op(Op::Parameter(i), 1);
                        return self.next_token();
                    }
                }
                for (const_name, value) in BUILTIN_CONSTS {
                    if *const_name == name {
                        self.add_op(Op::Const(*value), 1);
                        return self.next_token();
                    }
                }
                if let Some((_, func)) = BUILTIN_OPS.iter().find(|(n, _)| *n == name) {
                    let first = *func;
                    let Some(args) = self.parse_function_args() else {
                        return false;
                    };
                    let func = if args == first.arg_count() {
                        first
                    } else {
                        match BUILTIN_OPS.iter()
                            .find(|(n, f)| *n == name && f.arg_count() == args)
                        {
                            Some((_, f)) => *f,
                            None => return false,
                        }
                    };
                    return self.add_func(func);
                }
                if name == "min" || name == "max" {
                    let Some(count) = self.parse_function_args() else {
                        return false;
                    };
                    if count == 0 {
                        return false;
                    }
                    let op = if name == "min" { Op::Min(count) } else { Op::Max(count) };
                    self.add_op(op, 1 - count as i64);
                    return true;
                }
                false
            }
            _ => false,
        }
    }
    fn parse_mul(&mut self) -> bool {
        if !self.parse_unary() {
            return false;
        }
        loop {
            let func = match self.token {
                Token::Char(b'*') => op_mul as BinaryFn,
                Token::Char(b'/') => op_div as BinaryFn,
                _ => return true,
            };
            if !(self.next_token() && self.parse_unary()) {
                return false;
            }
            self.add_func(BuiltinFn::F2(func));
        }
    }
    fn parse_add(&mut self) -> bool {
        if !self.parse_mul() {
            return false;
        }
        loop {
            let func = match self.token {
                Token::Char(b'+') => op_add as BinaryFn,
                Token::Char(b'-') => op_sub as BinaryFn,
                _ => return true,
            };
            if !(self.next_token() && self.parse_mul()) {
                return false;
            }
            self.add_func(BuiltinFn::F2(func));
        }
    }
    fn cmp_func(&self) -> Option<BinaryFn> {
        match self.token {
            Token::Eq => Some(op_eq),
            Token::Ne => Some(op_ne),
            Token::Char(b'>') => Some(op_gt),
            Token::Ge => Some(op_ge),
            Token::Char(b'<') => Some(op_lt),
            Token::Le => Some(op_le),
            _ => None,
        }
    }
    fn parse_cmp_chain(&mut self, cur: BinaryFn) -> bool {
        match self.cmp_func() {
            Some(next) => {
                self.add_op(Op::CmpChain(cur, 0), -1);
                let jump = self.ops.len();
                self.last_jmp = jump;
                if !(self.next_token() && self.parse_add()) {
                    return false;
                }
                if !self.parse_cmp_chain(next) {
                    return false;
                }
                self.set_jump(jump);
                true
            }
            None => self.add_func(BuiltinFn::F2(cur)),
        }
    }
    fn parse_cmp(&mut self) -> bool {
        if !self.parse_add() {
            return false;
        }
        match self.cmp_func() {
            Some(func) => {
                self.next_token() && self.parse_add() && self.parse_cmp_chain(func)
            }
            None => true,
        }
    }
    fn parse_not(&mut self) -> bool {
        if self.token == Token::Not {
            if !(self.next_token() && self.parse_not()) {
                return false;
            }
            return self.add_func(BuiltinFn::F1(op_not));
        }
        self.parse_cmp()
    }
    fn parse_and(&mut self) -> bool {
        if !self.parse_not() {
            return false;
        }
        if self.token == Token::And {
            let jump = self.add_jump(Op::JmpAnd(0));
            if !(self.next_token() && self.parse_and()) {
                return false;
            }
            self.set_jump(jump);
        }
        true
    }
    fn parse_or(&mut self) -> bool {
        if !self.parse_and() {
            return false;
        }
        if self.token == Token::Or {
            let jump = self.add_jump(Op::JmpOr(0));
            if !(self.next_token() && self.parse_or()) {
                return false;
            }
            self.set_jump(jump);
        }
        true
    }
    fn parse_expr(&mut self) -> bool {
        let prev_last_jmp = self.last_jmp;
        let start = self.ops.len();
        self.last_jmp = start;
        if !self.parse_or() {
            return false;
        }
        if self.token == Token::If {
            // Stash the body, parse condition, then else-branch.
            let body: Vec<Op> = self.ops.drain(start..).collect();
            self.last_jmp = start;
            self.stack_ptr -= 1;
            if !self.next_token() || !self.parse_or()
                || self.token != Token::Else || !self.next_token()
            {
                return false;
            }
            let jmp_else = self.add_jump(Op::JmpElse(0));
            self.ops.extend(body);
            self.stack_ptr += 1;
            let jmp_end = self.add_jump(Op::Jmp(0));
            self.set_jump(jmp_else);
            if !self.parse_expr() {
                return false;
            }
            self.set_jump(jmp_end);
        } else if self.last_jmp == start {
            self.last_jmp = prev_last_jmp;
        }
        true
    }
}

/// Parse an expression; on failure returns an invalid (empty) object so
/// the failure can be cached, as upstream.
pub fn parse(expression: &str, param_names: &[&str]) -> ExprPyLikeParsed {
    let mut parser = Parser {
        param_names,
        input: expression.as_bytes(),
        pos: 0,
        token: Token::End,
        token_text: String::new(),
        ops: Vec::new(),
        last_jmp: 0,
        stack_ptr: 0,
        max_stack: 0,
    };
    if parser.next_token() && parser.parse_expr() && parser.token == Token::End {
        debug_assert_eq!(parser.stack_ptr, 1);
        ExprPyLikeParsed { ops: parser.ops, max_stack: parser.max_stack as usize }
    } else {
        ExprPyLikeParsed::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eval(expr: &str, params: &[&str], values: &[f64]) -> (EvalStatus, f64) {
        parse(expr, params).eval(values)
    }
    #[test]
    fn arithmetic_and_builtins() {
        assert_eq!(eval("1 + 2 * 3", &[], &[]), (EvalStatus::Success, 7.0));
        assert_eq!(eval("(1 + 2) * 3", &[], &[]).1, 9.0);
        assert_eq!(eval("-x + max(1, 5, 3)", &["x"], &[2.0]).1, 3.0);
        assert!((eval("sin(pi / 2)", &[], &[]).1 - 1.0).abs() < 1e-12);
        assert_eq!(eval("clamp(2)", &[], &[]).1, 1.0);
        assert_eq!(eval("clamp(5, 0, 3)", &[], &[]).1, 3.0);
        assert_eq!(eval("log(8, 2)", &[], &[]).1, 3.0);
        assert!(parse("1 + 2", &[]).is_constant());
        assert!(parse("x + 1", &["x"]).is_using_param(0));
    }
    #[test]
    fn logic_ternary_chain() {
        assert_eq!(eval("1 < 2 < 3", &[], &[]).1, 1.0);
        assert_eq!(eval("1 < 2 > 3", &[], &[]).1, 0.0);
        assert_eq!(eval("10 if x > 5 else 20", &["x"], &[3.0]).1, 20.0);
        assert_eq!(eval("10 if x > 5 else 20", &["x"], &[9.0]).1, 10.0);
        assert_eq!(eval("0 and 1/0", &[], &[]), (EvalStatus::Success, 0.0));
        assert_eq!(eval("1 or 1/0", &[], &[]), (EvalStatus::Success, 1.0));
        assert_eq!(eval("not False", &[], &[]).1, 1.0);
    }
    #[test]
    fn errors() {
        assert_eq!(eval("1/0", &[], &[]).0, EvalStatus::DivByZero);
        assert_eq!(eval("sqrt(-1)", &[], &[]).0, EvalStatus::MathError);
        assert!(!parse("1 +", &[]).is_valid());
        assert!(!parse("unknown_name", &[]).is_valid());
        assert!(!parse("0123", &[]).is_valid());
        assert_eq!(eval("x", &["x"], &[]).0, EvalStatus::FatalError);
    }
}

//! Rust port of upstream Blender file `source/blender/blenlib/BLI_expr_pylike_eval.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_expr_pylike_eval.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 61;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Python-like expression parsing/evaluation for driver expressions:
//! parse once with named parameters, evaluate many times.
//!
//! Supported: numbers, parameters, `+ - * / // % **`, unary `+ - not`,
//! comparisons, `and`/`or`, ternary `a if cond else b`, parentheses,
//! constants `pi`/`e`/`tau`/`True`/`False`, and common math functions
//! (sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, sqrt,
//! exp, log, log10, abs/fabs, floor, ceil, round, min, max, clamp,
//! radians, degrees, pow, fmod).
//!
//! Omission: the full upstream grammar (in `intern/expr_pylike_eval.cc`,
//! not in this batch) — e.g. attribute access, indexing, and the exact
//! error-status mapping for every failure mode — is not covered.

use std::collections::HashMap;

/// Evaluation status (`eExprPyLike_EvalStatus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ExprPyLikeEvalStatus {
    #[default]
    Success = 0,
    DivByZero = 1,
    MathError = 2,
    Invalid = 3,
    FatalError = 4,
}
pub const EXPR_PYLIKE_SUCCESS: ExprPyLikeEvalStatus = ExprPyLikeEvalStatus::Success;
pub const EXPR_PYLIKE_DIV_BY_ZERO: ExprPyLikeEvalStatus = ExprPyLikeEvalStatus::DivByZero;
pub const EXPR_PYLIKE_MATH_ERROR: ExprPyLikeEvalStatus = ExprPyLikeEvalStatus::MathError;
pub const EXPR_PYLIKE_INVALID: ExprPyLikeEvalStatus = ExprPyLikeEvalStatus::Invalid;
pub const EXPR_PYLIKE_FATAL_ERROR: ExprPyLikeEvalStatus = ExprPyLikeEvalStatus::FatalError;

#[derive(Clone, Debug)]
enum Expr {
    Const(f64),
    Param(usize),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

impl Expr {
    fn is_constant(&self) -> bool {
        match self {
            Expr::Const(_) => true,
            Expr::Param(_) => false,
            Expr::Neg(e) | Expr::Not(e) => e.is_constant(),
            Expr::Binary(_, a, b) => a.is_constant() && b.is_constant(),
            Expr::Ternary(a, b, c) => a.is_constant() && b.is_constant() && c.is_constant(),
            Expr::Call(_, args) => args.iter().all(|a| a.is_constant()),
        }
    }
    fn uses_param(&self, index: usize) -> bool {
        match self {
            Expr::Const(_) => false,
            Expr::Param(i) => *i == index,
            Expr::Neg(e) | Expr::Not(e) => e.uses_param(index),
            Expr::Binary(_, a, b) => a.uses_param(index) || b.uses_param(index),
            Expr::Ternary(a, b, c) => {
                a.uses_param(index) || b.uses_param(index) || c.uses_param(index)
            }
            Expr::Call(_, args) => args.iter().any(|a| a.uses_param(index)),
        }
    }
    fn eval(&self, params: &[f64], status: &mut ExprPyLikeEvalStatus) -> f64 {
        match self {
            Expr::Const(v) => *v,
            Expr::Param(i) => params.get(*i).copied().unwrap_or(0.0),
            Expr::Neg(e) => -e.eval(params, status),
            Expr::Not(e) => {
                if e.eval(params, status) == 0.0 { 1.0 } else { 0.0 }
            }
            Expr::Ternary(cond, then, els) => {
                if cond.eval(params, status) != 0.0 {
                    then.eval(params, status)
                } else {
                    els.eval(params, status)
                }
            }
            Expr::Binary(op, a, b) => {
                // Short-circuit logic like Python.
                match op {
                    Op::And => {
                        let va = a.eval(params, status);
                        if va == 0.0 { 0.0 } else { b.eval(params, status) }
                    }
                    Op::Or => {
                        let va = a.eval(params, status);
                        if va != 0.0 { va } else { b.eval(params, status) }
                    }
                    _ => {
                        let va = a.eval(params, status);
                        let vb = b.eval(params, status);
                        eval_binary(*op, va, vb, status)
                    }
                }
            }
            Expr::Call(name, args) => {
                let values: Vec<f64> = args.iter().map(|a| a.eval(params, status)).collect();
                eval_call(name, &values, status)
            }
        }
    }
}

fn eval_binary(op: Op, a: f64, b: f64, status: &mut ExprPyLikeEvalStatus) -> f64 {
    let result = match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => {
            if b == 0.0 {
                *status = ExprPyLikeEvalStatus::DivByZero;
            }
            a / b
        }
        Op::FloorDiv => {
            if b == 0.0 {
                *status = ExprPyLikeEvalStatus::DivByZero;
                f64::NAN
            } else {
                (a / b).floor()
            }
        }
        Op::Mod => {
            if b == 0.0 {
                *status = ExprPyLikeEvalStatus::DivByZero;
                f64::NAN
            } else {
                // Python-style modulo (sign of divisor).
                a - b * (a / b).floor()
            }
        }
        Op::Pow => a.powf(b),
        Op::Lt => (a < b) as i32 as f64,
        Op::Le => (a <= b) as i32 as f64,
        Op::Gt => (a > b) as i32 as f64,
        Op::Ge => (a >= b) as i32 as f64,
        Op::Eq => (a == b) as i32 as f64,
        Op::Ne => (a != b) as i32 as f64,
        Op::And | Op::Or => unreachable!(),
    };
    if result.is_nan() && !a.is_nan() && !b.is_nan()
        && *status == ExprPyLikeEvalStatus::Success
    {
        *status = ExprPyLikeEvalStatus::MathError;
    }
    result
}

fn eval_call(name: &str, args: &[f64], status: &mut ExprPyLikeEvalStatus) -> f64 {
    let a = args.first().copied().unwrap_or(0.0);
    let b = args.get(1).copied().unwrap_or(0.0);
    let result = match name {
        "sin" => a.sin(),
        "cos" => a.cos(),
        "tan" => a.tan(),
        "asin" => a.asin(),
        "acos" => a.acos(),
        "atan" => a.atan(),
        "atan2" => a.atan2(b),
        "sinh" => a.sinh(),
        "cosh" => a.cosh(),
        "tanh" => a.tanh(),
        "sqrt" => a.sqrt(),
        "exp" => a.exp(),
        "log" => {
            if args.len() > 1 { a.log(b) } else { a.ln() }
        }
        "log10" => a.log10(),
        "abs" | "fabs" => a.abs(),
        "floor" => a.floor(),
        "ceil" => a.ceil(),
        "round" => a.round(),
        "min" => args.iter().copied().fold(f64::INFINITY, f64::min),
        "max" => args.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        "clamp" => {
            let hi = args.get(2).copied().unwrap_or(1.0);
            a.clamp(b, hi)
        }
        "radians" => a.to_radians(),
        "degrees" => a.to_degrees(),
        "pow" => a.powf(b),
        "fmod" => a % b,
        _ => {
            *status = ExprPyLikeEvalStatus::Invalid;
            0.0
        }
    };
    if result.is_nan() && *status == ExprPyLikeEvalStatus::Success {
        *status = ExprPyLikeEvalStatus::MathError;
    }
    result
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    params: &'a HashMap<String, usize>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn skip_ws(&mut self) {
        while self.peek().map(|c| c.is_whitespace()).unwrap_or(false) {
            self.pos += 1;
        }
    }
    fn eat(&mut self, s: &str) -> bool {
        self.skip_ws();
        let rest: String = self.chars[self.pos..].iter().collect();
        if rest.starts_with(s) {
            // Word operators need a non-identifier boundary.
            let after = rest[s.len()..].chars().next();
            if s.chars().last().map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false)
                && after.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false)
            {
                return false;
            }
            self.pos += s.chars().count();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), ()> {
        if self.eat(s) { Ok(()) } else { Err(()) }
    }
    fn parse_expr(&mut self) -> Result<Expr, ()> {
        // Ternary: or_expr ["if" or_expr "else" expr]
        let then = self.parse_or()?;
        if self.eat("if") {
            let cond = self.parse_or()?;
            self.expect("else")?;
            let els = self.parse_expr()?;
            Ok(Expr::Ternary(Box::new(cond), Box::new(then), Box::new(els)))
        } else {
            Ok(then)
        }
    }
    fn parse_or(&mut self) -> Result<Expr, ()> {
        let mut lhs = self.parse_and()?;
        while self.eat("or") {
            let rhs = self.parse_and()?;
            lhs = Expr::Binary(Op::Or, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn parse_and(&mut self) -> Result<Expr, ()> {
        let mut lhs = self.parse_not()?;
        while self.eat("and") {
            let rhs = self.parse_not()?;
            lhs = Expr::Binary(Op::And, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn parse_not(&mut self) -> Result<Expr, ()> {
        if self.eat("not") {
            Ok(Expr::Not(Box::new(self.parse_not()?)))
        } else {
            self.parse_comparison()
        }
    }
    fn parse_comparison(&mut self) -> Result<Expr, ()> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = if self.eat("<=") {
                Op::Le
            } else if self.eat(">=") {
                Op::Ge
            } else if self.eat("==") {
                Op::Eq
            } else if self.eat("!=") {
                Op::Ne
            } else if self.eat("<") {
                Op::Lt
            } else if self.eat(">") {
                Op::Gt
            } else {
                break;
            };
            let rhs = self.parse_add()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn parse_add(&mut self) -> Result<Expr, ()> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = if self.eat("+") {
                Op::Add
            } else if self.eat("-") {
                Op::Sub
            } else {
                break;
            };
            let rhs = self.parse_mul()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn parse_mul(&mut self) -> Result<Expr, ()> {
        let mut lhs = self.parse_unary()?;
        loop {
            self.skip_ws();
            if self.chars[self.pos..].starts_with(&['*', '*']) {
                break; // power binds tighter, handled in parse_power
            }
            let op = if self.eat("//") {
                Op::FloorDiv
            } else if self.eat("*") {
                Op::Mul
            } else if self.eat("/") {
                Op::Div
            } else if self.eat("%") {
                Op::Mod
            } else {
                break;
            };
            let rhs = self.parse_unary()?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn peek_is(&self, c: char) -> bool {
        self.peek() == Some(c)
    }
    fn parse_unary(&mut self) -> Result<Expr, ()> {
        if self.eat("-") {
            Ok(Expr::Neg(Box::new(self.parse_unary()?)))
        } else if self.eat("+") {
            self.parse_unary()
        } else {
            self.parse_power()
        }
    }
    fn parse_power(&mut self) -> Result<Expr, ()> {
        let base = self.parse_atom()?;
        if self.eat("**") {
            // Right-associative; exponent may be unary.
            let exp = self.parse_unary()?;
            Ok(Expr::Binary(Op::Pow, Box::new(base), Box::new(exp)))
        } else {
            Ok(base)
        }
    }
    fn parse_atom(&mut self) -> Result<Expr, ()> {
        self.skip_ws();
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let e = self.parse_expr()?;
                self.expect(")")?;
                Ok(e)
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.parse_number(),
            Some(c) if c.is_alphabetic() || c == '_' => self.parse_name(),
            _ => Err(()),
        }
    }
    fn parse_number(&mut self) -> Result<Expr, ()> {
        let start = self.pos;
        while self.peek().map(|c| c.is_ascii_digit() || c == '.').unwrap_or(false) {
            self.pos += 1;
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.pos += 1;
            }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().map(Expr::Const).map_err(|_| ())
    }
    fn parse_name(&mut self) -> Result<Expr, ()> {
        let start = self.pos;
        while self
            .peek()
            .map(|c| c.is_alphanumeric() || c == '_')
            .unwrap_or(false)
        {
            self.pos += 1;
        }
        let name: String = self.chars[start..self.pos].iter().collect();
        if self.eat("(") {
            let mut args = Vec::new();
            if !self.peek_is(')') {
                loop {
                    args.push(self.parse_expr()?);
                    if !self.eat(",") {
                        break;
                    }
                }
            }
            self.expect(")")?;
            return Ok(Expr::Call(name, args));
        }
        match name.as_str() {
            "pi" => Ok(Expr::Const(std::f64::consts::PI)),
            "e" => Ok(Expr::Const(std::f64::consts::E)),
            "tau" => Ok(Expr::Const(std::f64::consts::TAU)),
            "True" => Ok(Expr::Const(1.0)),
            "False" => Ok(Expr::Const(0.0)),
            _ => match self.params.get(&name) {
                Some(&i) => Ok(Expr::Param(i)),
                None => Err(()),
            },
        }
    }
}

/// Parsed expression (`ExprPyLike_Parsed`); invalid parses are kept with
/// `is_valid() == false`, as upstream returns non-null on failure.
pub struct ExprPyLikeParsed {
    expr: Option<Expr>,
    param_names: Vec<String>,
}

impl ExprPyLikeParsed {
    pub fn is_valid(&self) -> bool {
        self.expr.is_some()
    }
    pub fn is_constant(&self) -> bool {
        self.expr.as_ref().map(|e| e.is_constant()).unwrap_or(false)
    }
    pub fn is_using_param(&self, index: usize) -> bool {
        self.expr.as_ref().map(|e| e.uses_param(index)).unwrap_or(false)
    }
    /// Evaluate with parameter values in parse-time order.
    pub fn eval(&self, param_values: &[f64]) -> (ExprPyLikeEvalStatus, f64) {
        match &self.expr {
            None => (ExprPyLikeEvalStatus::Invalid, 0.0),
            Some(expr) => {
                let mut status = ExprPyLikeEvalStatus::Success;
                let result = expr.eval(param_values, &mut status);
                (status, result)
            }
        }
    }
}

/// Compile an expression (`BLI_expr_pylike_parse`).
pub fn bli_expr_pylike_parse(expression: &str, param_names: &[&str]) -> ExprPyLikeParsed {
    let params: HashMap<String, usize> = param_names
        .iter()
        .enumerate()
        .map(|(i, n)| (n.to_string(), i))
        .collect();
    let mut parser = Parser { chars: expression.chars().collect(), pos: 0, params: &params };
    let expr = parser.parse_expr().ok().filter(|_| {
        parser.skip_ws();
        parser.pos == parser.chars.len()
    });
    ExprPyLikeParsed {
        expr,
        param_names: param_names.iter().map(|s| s.to_string()).collect(),
    }
}

pub fn bli_expr_pylike_is_valid(expr: &ExprPyLikeParsed) -> bool {
    expr.is_valid()
}
pub fn bli_expr_pylike_is_constant(expr: &ExprPyLikeParsed) -> bool {
    expr.is_constant()
}
pub fn bli_expr_pylike_is_using_param(expr: &ExprPyLikeParsed, index: usize) -> bool {
    expr.is_using_param(index)
}
pub fn bli_expr_pylike_eval(
    expr: &ExprPyLikeParsed,
    param_values: &[f64],
) -> (ExprPyLikeEvalStatus, f64) {
    expr.eval(param_values)
}
/// `BLI_expr_pylike_free` (null is ok upstream; `None` here).
pub fn bli_expr_pylike_free(expr: Option<ExprPyLikeParsed>) {
    drop(expr);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eval(src: &str, params: &[&str], values: &[f64]) -> (ExprPyLikeEvalStatus, f64) {
        let parsed = bli_expr_pylike_parse(src, params);
        assert!(bli_expr_pylike_is_valid(&parsed), "parse failed: {src}");
        bli_expr_pylike_eval(&parsed, values)
    }
    #[test]
    fn arithmetic_and_params() {
        assert_eq!(eval("1 + 2 * 3", &[], &[]).1, 7.0);
        assert_eq!(eval("(1 + 2) * 3", &[], &[]).1, 9.0);
        assert_eq!(eval("2 ** 3 ** 2", &[], &[]).1, 512.0);
        assert_eq!(eval("-7 // 2", &[], &[]).1, -4.0);
        assert_eq!(eval("-7 % 2", &[], &[]).1, 1.0);
        let parsed = bli_expr_pylike_parse("frame * 0.5 + sin(x)", &["frame", "x"]);
        assert!(!bli_expr_pylike_is_constant(&parsed));
        assert!(bli_expr_pylike_is_using_param(&parsed, 0));
        assert_eq!(bli_expr_pylike_eval(&parsed, &[10.0, 0.0]).1, 5.0);
        bli_expr_pylike_free(Some(parsed));
        bli_expr_pylike_free(None);
    }
    #[test]
    fn logic_ternary_and_errors() {
        assert_eq!(eval("1 if x > 0 else 2", &["x"], &[-1.0]).1, 2.0);
        assert_eq!(eval("not (1 < 2) or True", &[], &[]).1, 1.0);
        assert_eq!(eval("clamp(5, 0, 3)", &[], &[]).1, 3.0);
        let (status, _) = eval("1 / 0", &[], &[]);
        assert_eq!(status, EXPR_PYLIKE_DIV_BY_ZERO);
        let (status, _) = eval("sqrt(-1)", &[], &[]);
        assert_eq!(status, EXPR_PYLIKE_MATH_ERROR);
        let invalid = bli_expr_pylike_parse("1 +", &[]);
        assert!(!bli_expr_pylike_is_valid(&invalid));
        assert_eq!(bli_expr_pylike_eval(&invalid, &[]).0, EXPR_PYLIKE_INVALID);
        assert!(bli_expr_pylike_is_constant(&bli_expr_pylike_parse("pi * 2", &[])));
    }
}

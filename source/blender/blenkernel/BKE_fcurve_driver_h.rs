//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_fcurve_driver.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Drivers: expression-driven F-Curves with variables referencing
/// object transforms, single properties, rotation differences and
/// distance. Includes a small expression evaluator (arithmetic,
/// functions, conditionals) standing in for the Python driver namespace.
/// Omission: Python evaluation and depsgraph target resolution.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_fcurve_driver.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 193;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverVarType {
    SingleProp, TransformChannel, RotationDifference, Distance, ContextProperty,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverTarget {
    pub object: Option<u64>,
    pub bone_name: String,
    pub rna_path: String,
    pub transform_channel: i16,
    pub transform_space: i16,
    pub rotation_mode: i16,
}
impl Default for DriverTarget {
    fn default() -> Self {
        Self { object: None, bone_name: String::new(), rna_path: String::new(),
               transform_channel: 0, transform_space: 0, rotation_mode: 0 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverVar {
    pub name: String,
    pub var_type: DriverVarType,
    pub targets: Vec<DriverTarget>,
    pub value: f32,
}
impl DriverVar {
    pub fn new(name: &str, var_type: DriverVarType) -> Self {
        let target_count = match var_type {
            DriverVarType::RotationDifference | DriverVarType::Distance => 2,
            _ => 1,
        };
        Self { name: name.into(), var_type,
               targets: vec![DriverTarget::default(); target_count], value: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverType { Expression, Average, Sum, Minimum, Maximum, Scripted }
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelDriver {
    pub driver_type: DriverType,
    pub expression: String,
    pub variables: Vec<DriverVar>,
    pub use_self: bool,
    pub invalid: bool,
}
impl ChannelDriver {
    pub fn new() -> Self {
        Self { driver_type: DriverType::Average, expression: String::new(),
               variables: Vec::new(), use_self: false, invalid: false }
    }
    pub fn add_new_variable(&mut self, var_type: DriverVarType) -> &mut DriverVar {
        let name = self.unique_variable_name("var");
        self.variables.push(DriverVar::new(&name, var_type));
        self.variables.last_mut().unwrap()
    }
    pub fn unique_variable_name(&self, desired: &str) -> String {
        if !self.variables.iter().any(|v| v.name == desired) { return desired.into(); }
        for i in 1.. { let cand = format!("{desired}_{i}");
            if !self.variables.iter().any(|v| v.name == cand) { return cand; } }
        unreachable!()
    }
    pub fn variable_name_validate(name: &str) -> bool {
        !name.is_empty()
            && name.chars().next().map_or(false, |c| c.is_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_alphanumeric() || c == '_')
    }
    pub fn free_variable(&mut self, index: usize) -> bool {
        if index < self.variables.len() { self.variables.remove(index); true } else { false }
    }
    pub fn change_variable_type(&mut self, index: usize, var_type: DriverVarType) -> bool {
        match self.variables.get_mut(index) {
            Some(var) => {
                let name = var.name.clone();
                *var = DriverVar::new(&name, var_type);
                true
            }
            None => false,
        }
    }
    pub fn has_simple_expression(&self) -> bool {
        // Simple: a single variable name, optionally negated/scaled.
        let expr = self.expression.trim();
        self.variables.iter().any(|v| expr == v.name)
    }
    pub fn expression_depends_on_time(&self) -> bool {
        self.expression.split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == "frame")
    }
    pub fn invalidate_expression(&mut self) { self.invalid = true; }
    /// Evaluate with current variable values (and `frame`).
    pub fn evaluate(&mut self, frame: f32) -> f32 {
        let values: Vec<f32> = self.variables.iter().map(|v| v.value).collect();
        let result = match self.driver_type {
            DriverType::Average => {
                if values.is_empty() { 0.0 }
                else { values.iter().sum::<f32>() / values.len() as f32 }
            }
            DriverType::Sum => values.iter().sum(),
            DriverType::Minimum => values.iter().copied().fold(f32::INFINITY, f32::min),
            DriverType::Maximum => values.iter().copied().fold(f32::NEG_INFINITY, f32::max),
            DriverType::Expression | DriverType::Scripted => {
                let mut vars: HashMap<String, f64> = self.variables.iter()
                    .map(|v| (v.name.clone(), v.value as f64)).collect();
                vars.insert("frame".into(), frame as f64);
                match evaluate_expression(&self.expression, &vars) {
                    Ok(value) => { self.invalid = false; value as f32 }
                    Err(_) => { self.invalid = true; 0.0 }
                }
            }
        };
        if result.is_finite() { result } else { 0.0 }
    }
}
impl Default for ChannelDriver { fn default() -> Self { Self::new() } }

/// Rotation channels from a target matrix (Euler XYZ extraction).
pub fn driver_target_matrix_to_rot_channels(matrix: [[f32; 4]; 4]) -> [f32; 3] {
    let sy = (-matrix[2][0]).clamp(-1.0, 1.0);
    let y = sy.asin();
    if y.cos().abs() > 1e-6 {
        [matrix[2][1].atan2(matrix[2][2]), y, matrix[1][0].atan2(matrix[0][0])]
    } else {
        [(-matrix[1][2]).atan2(matrix[1][1]), y, 0.0]
    }
}
pub fn distance_between(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt()
}

/// Recursive-descent expression evaluator: + - * / % **, comparisons,
/// ternary `a if cond else b`, and common math functions.
pub fn evaluate_expression(expr: &str, vars: &HashMap<String, f64>) -> Result<f64, String> {
    let tokens = tokenize(expr)?;
    let mut parser = Parser { tokens, pos: 0, vars };
    let value = parser.parse_ternary()?;
    if parser.pos != parser.tokens.len() {
        return Err("trailing tokens".into());
    }
    Ok(value)
}
#[derive(Clone, Debug, PartialEq)]
enum Token { Number(f64), Name(String), Op(String), LParen, RParen, Comma }
fn tokenize(expr: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_digit() || (c == '.' && chars.get(i+1).map_or(false, |n| n.is_ascii_digit())) {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') { i += 1; }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Number(text.parse().map_err(|_| "bad number")?));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') { i += 1; }
            tokens.push(Token::Name(chars[start..i].iter().collect()));
            continue;
        }
        match c {
            '(' => { tokens.push(Token::LParen); i += 1; }
            ')' => { tokens.push(Token::RParen); i += 1; }
            ',' => { tokens.push(Token::Comma); i += 1; }
            '*' if chars.get(i+1) == Some(&'*') => {
                tokens.push(Token::Op("**".into())); i += 2;
            }
            '<' | '>' | '=' | '!' if chars.get(i+1) == Some(&'=') => {
                tokens.push(Token::Op(format!("{c}="))); i += 2;
            }
            '+' | '-' | '*' | '/' | '%' | '<' | '>' => {
                tokens.push(Token::Op(c.to_string())); i += 1;
            }
            _ => return Err(format!("unexpected character {c}")),
        }
    }
    Ok(tokens)
}
struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    vars: &'a HashMap<String, f64>,
}
impl Parser<'_> {
    fn peek(&self) -> Option<&Token> { self.tokens.get(self.pos) }
    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() { self.pos += 1; }
        token
    }
    fn eat_op(&mut self, op: &str) -> bool {
        if self.peek() == Some(&Token::Op(op.into())) { self.pos += 1; true } else { false }
    }
    fn parse_ternary(&mut self) -> Result<f64, String> {
        let value = self.parse_comparison()?;
        if self.peek() == Some(&Token::Name("if".into())) {
            self.pos += 1;
            let condition = self.parse_comparison()?;
            if self.next() != Some(Token::Name("else".into())) {
                return Err("expected else".into());
            }
            let alternative = self.parse_ternary()?;
            return Ok(if condition != 0.0 { value } else { alternative });
        }
        Ok(value)
    }
    fn parse_comparison(&mut self) -> Result<f64, String> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.peek() {
                Some(Token::Op(op)) if ["<", ">", "<=", ">=", "==", "!="].contains(&op.as_str()) => {
                    let op = op.clone();
                    self.pos += 1;
                    op
                }
                _ => break,
            };
            let right = self.parse_additive()?;
            left = if match op.as_str() {
                "<" => left < right, ">" => left > right,
                "<=" => left <= right, ">=" => left >= right,
                "==" => left == right, _ => left != right,
            } { 1.0 } else { 0.0 };
        }
        Ok(left)
    }
    fn parse_additive(&mut self) -> Result<f64, String> {
        let mut left = self.parse_multiplicative()?;
        loop {
            if self.eat_op("+") { left += self.parse_multiplicative()?; }
            else if self.eat_op("-") { left -= self.parse_multiplicative()?; }
            else { break; }
        }
        Ok(left)
    }
    fn parse_multiplicative(&mut self) -> Result<f64, String> {
        let mut left = self.parse_power()?;
        loop {
            if self.eat_op("*") { left *= self.parse_power()?; }
            else if self.eat_op("/") { left /= self.parse_power()?; }
            else if self.eat_op("%") { left %= self.parse_power()?; }
            else { break; }
        }
        Ok(left)
    }
    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_unary()?;
        if self.eat_op("**") {
            Ok(base.powf(self.parse_power()?))
        } else { Ok(base) }
    }
    fn parse_unary(&mut self) -> Result<f64, String> {
        if self.eat_op("-") { return Ok(-self.parse_unary()?); }
        if self.eat_op("+") { return self.parse_unary(); }
        self.parse_atom()
    }
    fn parse_atom(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::LParen) => {
                let value = self.parse_ternary()?;
                if self.next() != Some(Token::RParen) {
                    return Err("expected )".into());
                }
                Ok(value)
            }
            Some(Token::Name(name)) => {
                if self.peek() == Some(&Token::LParen) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if self.peek() != Some(&Token::RParen) {
                        loop {
                            args.push(self.parse_ternary()?);
                            if self.peek() == Some(&Token::Comma) { self.pos += 1; }
                            else { break; }
                        }
                    }
                    if self.next() != Some(Token::RParen) {
                        return Err("expected )".into());
                    }
                    return apply_function(&name, &args);
                }
                match name.as_str() {
                    "pi" => Ok(std::f64::consts::PI),
                    "e" => Ok(std::f64::consts::E),
                    _ => self.vars.get(&name).copied()
                        .ok_or_else(|| format!("unknown variable {name}")),
                }
            }
            other => Err(format!("unexpected token {other:?}")),
        }
    }
}
fn apply_function(name: &str, args: &[f64]) -> Result<f64, String> {
    let a = |i: usize| args.get(i).copied().ok_or("missing argument");
    Ok(match name {
        "sin" => a(0)?.sin(), "cos" => a(0)?.cos(), "tan" => a(0)?.tan(),
        "asin" => a(0)?.asin(), "acos" => a(0)?.acos(), "atan" => a(0)?.atan(),
        "atan2" => a(0)?.atan2(a(1)?),
        "sqrt" => a(0)?.sqrt(), "abs" => a(0)?.abs(),
        "floor" => a(0)?.floor(), "ceil" => a(0)?.ceil(),
        "min" => args.iter().copied().fold(f64::INFINITY, f64::min),
        "max" => args.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        "clamp" => a(0)?.clamp(a(1)?, a(2)?),
        "radians" => a(0)?.to_radians(), "degrees" => a(0)?.to_degrees(),
        _ => return Err(format!("unknown function {name}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drivers() {
        let mut driver = ChannelDriver::new();
        driver.driver_type = DriverType::Expression;
        driver.add_new_variable(DriverVarType::TransformChannel).value = 3.0;
        driver.expression = "var * 2 + sin(frame)".into();
        assert!(driver.expression_depends_on_time());
        assert!((driver.evaluate(0.0) - 6.0).abs() < 1e-5);
        driver.expression = "1 if var > 2 else 0".into();
        assert_eq!(driver.evaluate(0.0), 1.0);
        driver.driver_type = DriverType::Average;
        assert_eq!(driver.evaluate(0.0), 3.0);
        assert!(ChannelDriver::variable_name_validate("var_1"));
        assert!(!ChannelDriver::variable_name_validate("1var"));
    }
}

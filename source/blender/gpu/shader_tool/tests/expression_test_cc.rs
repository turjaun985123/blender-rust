// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/tests/expression_test.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// The `ExpressionParser` test: a local integer-expression evaluator
// stand-in (the parser under test lives in `expression.hh`) plus every
// upstream case, grouped as upstream, asserted in `#[cfg(test)]`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/expression_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: all ExpressionParser cases mirrored with a local evaluator stand-in; expression.hh parser itself is outside this file";

/// Sentinel returned on evaluation error, as upstream.
pub const ERROR_SENTINEL: i64 = 9_999_999;

/// Evaluate an integer expression; `ERROR_SENTINEL` on failure.
pub fn test_expression(expr: &str) -> i64 {
    eval(expr).unwrap_or(ERROR_SENTINEL)
}

/// All upstream cases: (expression, expected).
pub const CASES: &[(&str, i64)] = &[
    // Basic arithmetic
    ("1+2+3", 6), ("1*2+3", 5), ("1+2*3", 7), ("10-3-2", 5), ("10-(3-2)", 9), ("20/5/2", 2),
    // Parenthesis
    ("(1+2)*3", 9), ("((2+3)*4)", 20),
    // Unary operators
    ("-1+2", 1), ("~0", -1), ("!0", 1), ("!5", 0),
    // Bitwise operators
    ("1|2", 3), ("3&1", 1), ("1^3", 2), ("1 << 3", 8), ("8 >> 2", 2),
    // Bitwise vs arithmetic precedence
    ("1 + 2 << 2", 12), ("1 << 2 + 1", 8),
    // Comparison operators
    ("1 < 2", 1), ("2 <= 2", 1), ("3 > 5", 0), ("3 != 4", 1), ("3 == 3", 1),
    // Logical operators
    ("1 && 1", 1), ("1 && 0", 0), ("0 || 1", 1), ("0 || 0", 0), ("0 || 0 || 1", 1),
    // Logical precedence
    ("0 || 1 && 0", 0), ("(0 || 1) && 0", 0),
    // Ternary operator
    ("1 ? 2 : 3", 2), ("0 ? 2 : 3", 3), ("1 ? 0 ? 2 : 3 : 4", 3), ("0 ? 1 : 2 ? 3 : 4", 3),
    // Mixed complex expressions
    ("(1+2*3) == 7 && (4|1) == 5", 1), ("!((3<1) == 0)", 0), ("!0 && !0", 1),
    ("!1 && !0", 0), ("!!1 && !0", 1),
    // Deep ternary nesting
    ("1 ? 10 + 5 : 20", 15), ("0 ? 1 : 0 ? 2 : 3", 3), ("1 ? (0 ? 1 : 2) : 3", 2),
    ("10 + (1 ? 5 : 0) * 2", 20),
    // Unary chains
    ("! ~ -1", 1), ("-5 * -2", 10),
    // Precedence boundary tests
    ("1 == 1 | 2", 3), ("1 + 2 < 4", 1), ("1 | 2 && 0", 0),
    // Complex boolean logic
    ("!((1 + 2 == 3) && (4 * 5 <= 20) || (0 ? 1 : 0))", 0),
    // The kitchen sink
    ("(10 - 2 * 3 == 4) ? 50 : 100 + !0", 50),
];

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(i64),
    Op(&'static str),
}

fn lex(expr: &str) -> Result<Vec<Tok>, String> {
    let bytes = expr.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            toks.push(Tok::Num(expr[start..i].parse().map_err(|_| "bad number")?));
        } else {
            let two = &expr[i..(i + 2).min(expr.len())];
            let op = match two {
                "<<" => Some("<<"),
                ">>" => Some(">>"),
                "<=" => Some("<="),
                ">=" => Some(">="),
                "==" => Some("=="),
                "!=" => Some("!="),
                "&&" => Some("&&"),
                "||" => Some("||"),
                _ => None,
            };
            if let Some(op) = op {
                toks.push(Tok::Op(op));
                i += 2;
            } else {
                let op = match c {
                    '+' => "+", '-' => "-", '*' => "*", '/' => "/", '%' => "%",
                    '(' => "(", ')' => ")", '?' => "?", ':' => ":", '!' => "!",
                    '~' => "~", '<' => "<", '>' => ">", '&' => "&", '|' => "|",
                    '^' => "^",
                    _ => return Err(format!("unexpected {c}")),
                };
                toks.push(Tok::Op(op));
                i += 1;
            }
        }
    }
    Ok(toks)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn eat(&mut self, op: &str) -> bool {
        if self.peek() == Some(&Tok::Op(match op {
            "+" => "+", "-" => "-", "*" => "*", "/" => "/", "%" => "%", "(" => "(",
            ")" => ")", "?" => "?", ":" => ":", "!" => "!", "~" => "~", "<" => "<",
            ">" => ">", "&" => "&", "|" => "|", "^" => "^", "<<" => "<<", ">>" => ">>",
            "<=" => "<=", ">=" => ">=", "==" => "==", "!=" => "!=", "&&" => "&&",
            "||" => "||", _ => return false,
        })) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn ternary(&mut self) -> Result<i64, String> {
        let cond = self.logical_or()?;
        if self.eat("?") {
            let then = self.ternary()?;
            if !self.eat(":") {
                return Err("expected :".into());
            }
            let otherwise = self.ternary()?;
            Ok(if cond != 0 { then } else { otherwise })
        } else {
            Ok(cond)
        }
    }
    fn logical_or(&mut self) -> Result<i64, String> {
        let mut v = self.logical_and()?;
        while self.eat("||") {
            // Evaluate the RHS unconditionally: `||` would short-circuit
            // and leave its tokens unconsumed when `v` is already true.
            let rhs = self.logical_and()?;
            v = ((v != 0) || (rhs != 0)) as i64;
        }
        Ok(v)
    }
    fn logical_and(&mut self) -> Result<i64, String> {
        let mut v = self.bit_or()?;
        while self.eat("&&") {
            // Same as above: `&&` would skip parsing the RHS when `v` is 0.
            let rhs = self.bit_or()?;
            v = ((v != 0) && (rhs != 0)) as i64;
        }
        Ok(v)
    }
    fn bit_or(&mut self) -> Result<i64, String> {
        let mut v = self.bit_xor()?;
        while self.eat("|") {
            v |= self.bit_xor()?;
        }
        Ok(v)
    }
    fn bit_xor(&mut self) -> Result<i64, String> {
        let mut v = self.bit_and()?;
        while self.eat("^") {
            v ^= self.bit_and()?;
        }
        Ok(v)
    }
    fn bit_and(&mut self) -> Result<i64, String> {
        let mut v = self.equality()?;
        while self.eat("&") {
            v &= self.equality()?;
        }
        Ok(v)
    }
    fn equality(&mut self) -> Result<i64, String> {
        let mut v = self.relational()?;
        loop {
            if self.eat("==") {
                v = (v == self.relational()?) as i64;
            } else if self.eat("!=") {
                v = (v != self.relational()?) as i64;
            } else {
                return Ok(v);
            }
        }
    }
    fn relational(&mut self) -> Result<i64, String> {
        let mut v = self.shift()?;
        loop {
            if self.eat("<=") {
                v = (v <= self.shift()?) as i64;
            } else if self.eat(">=") {
                v = (v >= self.shift()?) as i64;
            } else if self.eat("<") {
                v = (v < self.shift()?) as i64;
            } else if self.eat(">") {
                v = (v > self.shift()?) as i64;
            } else {
                return Ok(v);
            }
        }
    }
    fn shift(&mut self) -> Result<i64, String> {
        let mut v = self.additive()?;
        loop {
            if self.eat("<<") {
                v <<= self.additive()?;
            } else if self.eat(">>") {
                v >>= self.additive()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn additive(&mut self) -> Result<i64, String> {
        let mut v = self.multiplicative()?;
        loop {
            if self.eat("+") {
                v += self.multiplicative()?;
            } else if self.eat("-") {
                v -= self.multiplicative()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn multiplicative(&mut self) -> Result<i64, String> {
        let mut v = self.unary()?;
        loop {
            if self.eat("*") {
                v *= self.unary()?;
            } else if self.eat("/") {
                let r = self.unary()?;
                if r == 0 {
                    return Err("division by zero".into());
                }
                v /= r;
            } else if self.eat("%") {
                let r = self.unary()?;
                if r == 0 {
                    return Err("division by zero".into());
                }
                v %= r;
            } else {
                return Ok(v);
            }
        }
    }
    fn unary(&mut self) -> Result<i64, String> {
        if self.eat("!") {
            Ok((self.unary()? == 0) as i64)
        } else if self.eat("~") {
            Ok(!self.unary()?)
        } else if self.eat("-") {
            Ok(-self.unary()?)
        } else if self.eat("+") {
            self.unary()
        } else {
            self.primary()
        }
    }
    fn primary(&mut self) -> Result<i64, String> {
        match self.toks.get(self.pos).cloned() {
            Some(Tok::Num(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(Tok::Op("(")) => {
                self.pos += 1;
                let v = self.ternary()?;
                if !self.eat(")") {
                    return Err("expected )".into());
                }
                Ok(v)
            }
            other => Err(format!("unexpected {other:?}")),
        }
    }
}

pub fn eval(expr: &str) -> Result<i64, String> {
    let mut parser = Parser { toks: lex(expr)?, pos: 0 };
    let value = parser.ternary()?;
    if parser.pos != parser.toks.len() {
        return Err("trailing tokens".into());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expression_parser() {
        for (expr, expected) in CASES {
            assert_eq!(test_expression(expr), *expected, "expression: {expr}");
        }
        assert_eq!(CASES.len(), 51);
    }

    #[test]
    fn error_sentinel() {
        assert_eq!(test_expression("1/0"), ERROR_SENTINEL);
        assert_eq!(test_expression("1 +"), ERROR_SENTINEL);
    }
}

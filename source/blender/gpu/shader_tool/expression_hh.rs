//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/expression.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Simple integer logic expression via a Pratt parser, for preprocessor
//! directives: unknown identifiers evaluate to 0.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/expression.hh";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written";

/// Token stand-in: kind code (lexit ASCII codes) plus source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token { pub ty: u8, pub text: String }
impl Token {
    pub fn new(ty: u8, text: impl Into<String>) -> Self {
        Self { ty, text: text.into() }
    }
    pub fn invalid() -> Self { Self::new(0, "") }
}

pub mod tok {
    pub const INVALID: u8 = 0;
    pub const WORD: u8 = b'A'; pub const NUMBER: u8 = b'1';
    pub const STRING: u8 = b'"'; pub const PLUS: u8 = b'+';
    pub const MINUS: u8 = b'-'; pub const NOT: u8 = b'!';
    pub const BITWISE_NOT: u8 = b'~'; pub const PAR_OPEN: u8 = b'(';
    pub const PAR_CLOSE: u8 = b')'; pub const MULTIPLY: u8 = b'*';
    pub const DIVIDE: u8 = b'/'; pub const MODULO: u8 = b'%';
    pub const L_SHIFT: u8 = b'w'; pub const R_SHIFT: u8 = b'W';
    pub const L_THAN: u8 = b'<'; pub const L_EQUAL: u8 = b'L';
    pub const G_THAN: u8 = b'>'; pub const G_EQUAL: u8 = b'G';
    pub const EQUAL: u8 = b'E'; pub const NOT_EQUAL: u8 = b'e';
    pub const AND: u8 = b'&'; pub const XOR: u8 = b'^';
    pub const OR: u8 = b'|'; pub const LOGICAL_AND: u8 = b'a';
    pub const LOGICAL_OR: u8 = b'g'; pub const QUESTION: u8 = b'?';
    pub const COLON: u8 = b':'; pub const COMMA: u8 = b',';
    pub const DOT: u8 = b'.'; pub const SQUARE_OPEN: u8 = b'[';
    pub const INCREMENT: u8 = b'P'; pub const DECREMENT: u8 = b'D';
    pub const DEREF: u8 = b'R';
}

/// Lexer configuration marker: like the full lexer but angle brackets are
/// multi-tokens so operators using them can be identified. Tokenization
/// itself lives in the lexit mirror; here tokens arrive pre-lexed.
pub struct ExpressionLexer;
impl ExpressionLexer {
    pub const MERGE_COMPLEX_LITERALS: bool = true;
    pub const IDENTIFY_KEYWORDS: bool = true;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalError(pub String);
impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for EvalError {}
fn err(msg: &str) -> EvalError { EvalError(msg.to_string()) }

/// Left binding power (C/C++), mirroring the Pratt base.
pub fn left_binding_power(ty: u8) -> i32 {
    use tok::*;
    match ty {
        INCREMENT | DECREMENT | SQUARE_OPEN | DOT | DEREF => 130,
        MULTIPLY | DIVIDE | MODULO => 110,
        PLUS | MINUS => 100,
        L_SHIFT | R_SHIFT => 90,
        L_THAN | L_EQUAL | G_THAN | G_EQUAL => 80,
        EQUAL | NOT_EQUAL => 70,
        AND => 60, XOR => 50, OR => 40,
        LOGICAL_AND => 30, LOGICAL_OR => 20, QUESTION => 10,
        COMMA => 2,
        COLON | PAR_OPEN | PAR_CLOSE | NOT | BITWISE_NOT => 0,
        INVALID => -1,
        _ => -1,
    }
}

pub struct ExpressionParser {
    tokens: Vec<Token>,
}
impl ExpressionParser {
    pub fn new(tokens: Vec<Token>) -> Self { Self { tokens } }

    /// Evaluate from the first token to the end of the stream.
    pub fn eval(&self) -> Result<i64, EvalError> {
        assert!(!self.tokens.is_empty());
        let mut ctx = EvalContext { tokens: &self.tokens, pos: 0 };
        let v = ctx.expr(0)?;
        if ctx.peek() != tok::INVALID {
            return Err(err("Trailing input"));
        }
        Ok(v)
    }
}

struct EvalContext<'a> { tokens: &'a [Token], pos: usize }
impl EvalContext<'_> {
    fn peek(&self) -> u8 {
        self.tokens.get(self.pos).map_or(tok::INVALID, |t| t.ty)
    }
    fn consume(&mut self) -> Token {
        let t = self.tokens.get(self.pos).cloned().unwrap_or_else(Token::invalid);
        self.pos += 1;
        t
    }

    fn expr(&mut self, right: i32) -> Result<i64, EvalError> {
        let first = self.consume();
        let mut left = self.nud(&first)?;
        while self.peek() != tok::INVALID && left_binding_power(self.peek()) > right {
            let t = self.consume();
            left = self.led(left, &t)?;
        }
        Ok(left)
    }

    fn nud(&mut self, t: &Token) -> Result<i64, EvalError> {
        use tok::*;
        match t.ty {
            WORD => Ok(0), // Undefined identifier evaluates to 0.
            NUMBER => parse_number(&t.text),
            STRING => Err(err("Invalid expression: strings not supported")),
            PLUS | MINUS | NOT | BITWISE_NOT => self.prefix(t, 120),
            PAR_OPEN => {
                let v = self.expr(0)?;
                if self.consume().ty != PAR_CLOSE {
                    return Err(err("Expected ')'"));
                }
                Ok(v)
            }
            _ => Err(err("Invalid expression")),
        }
    }

    fn led(&mut self, left: i64, t: &Token) -> Result<i64, EvalError> {
        use tok::*;
        match t.ty {
            DEREF | DOT => Err(err("Invalid operator: member access not supported")),
            SQUARE_OPEN => Err(err("Invalid operator: subscript not supported")),
            PAR_OPEN => Err(err("Invalid expression: function call not supported")),
            INCREMENT | DECREMENT => Err(err("Invalid operator: suffix not supported")),
            COMMA => Err(err("Invalid operator: comma not supported")),
            QUESTION => {
                let tval = self.expr(0)?;
                if self.consume().ty != COLON {
                    return Err(err("Expected ':'"));
                }
                let fval = self.expr(left_binding_power(QUESTION) - 1)?;
                Ok(if left != 0 { tval } else { fval })
            }
            _ => {
                let p = left_binding_power(t.ty);
                if p < 0 { return Err(err("Invalid operator")); }
                self.binary(left, t, p)
            }
        }
    }

    fn prefix(&mut self, t: &Token, p: i32) -> Result<i64, EvalError> {
        use tok::*;
        match t.ty {
            PLUS => Ok(self.expr(p)?),
            MINUS => Ok(-self.expr(p)?),
            NOT => {
                let v = self.expr(p)?;
                // '!' is a multi-token and can contain many unary '!'.
                Ok(if t.text.len() % 2 == 1 { (v == 0) as i64 } else { (v != 0) as i64 })
            }
            BITWISE_NOT => Ok(!self.expr(p)?),
            _ => Err(err("Invalid prefix operator")),
        }
    }

    fn binary(&mut self, left: i64, t: &Token, p: i32) -> Result<i64, EvalError> {
        use tok::*;
        let right = self.expr(p)?;
        Ok(match t.ty {
            MULTIPLY => left.wrapping_mul(right),
            DIVIDE => {
                if right == 0 { return Err(err("Division by zero")); }
                left.wrapping_div(right)
            }
            MODULO => {
                if right == 0 { return Err(err("Modulo by zero")); }
                left.wrapping_rem(right)
            }
            PLUS => left.wrapping_add(right),
            MINUS => left.wrapping_sub(right),
            L_SHIFT => left.wrapping_shl(right as u32),
            R_SHIFT => left.wrapping_shr(right as u32),
            L_THAN => (left < right) as i64,
            L_EQUAL => (left <= right) as i64,
            G_THAN => (left > right) as i64,
            G_EQUAL => (left >= right) as i64,
            EQUAL => (left == right) as i64,
            NOT_EQUAL => (left != right) as i64,
            AND => left & right,
            XOR => left ^ right,
            OR => left | right,
            // No short-circuit: right already evaluated.
            LOGICAL_AND => ((left != 0) && (right != 0)) as i64,
            LOGICAL_OR => ((left != 0) || (right != 0)) as i64,
            _ => return Err(err("Invalid operator")),
        })
    }
}

/// `stoull(..., base 0)` semantics: 0x hex, leading 0 octal, else decimal.
pub fn parse_number(text: &str) -> Result<i64, EvalError> {
    let s = text.trim_end_matches(['u', 'U', 'l', 'L']);
    let (digits, radix) = if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        (hex, 16)
    } else if s.len() > 1 && s.starts_with('0') {
        (&s[1..], 8)
    } else {
        (s, 10)
    };
    u64::from_str_radix(digits, radix)
        .map(|v| v as i64)
        .map_err(|_| err("Invalid number literal"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(ty: u8, text: &str) -> Token { Token::new(ty, text) }
    #[test]
    fn evaluates() {
        // 1 + 2 * 3 == 7, unknown ident == 0, ternary, hex.
        let p = ExpressionParser::new(vec![
            t(tok::NUMBER, "1"), t(tok::PLUS, "+"),
            t(tok::NUMBER, "2"), t(tok::MULTIPLY, "*"), t(tok::NUMBER, "3"),
        ]);
        assert_eq!(p.eval(), Ok(7));
        let p = ExpressionParser::new(vec![t(tok::WORD, "UNDEFINED")]);
        assert_eq!(p.eval(), Ok(0));
        let p = ExpressionParser::new(vec![
            t(tok::NUMBER, "0x10"), t(tok::G_THAN, ">"), t(tok::NUMBER, "8"),
            t(tok::QUESTION, "?"), t(tok::NUMBER, "5"),
            t(tok::COLON, ":"), t(tok::NUMBER, "6"),
        ]);
        assert_eq!(p.eval(), Ok(5));
        let p = ExpressionParser::new(vec![
            t(tok::NUMBER, "1"), t(tok::DIVIDE, "/"), t(tok::NUMBER, "0"),
        ]);
        assert!(p.eval().is_err());
    }
}

//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/pratt_parser.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! The CRTP base becomes a trait; token kinds are their ASCII codes.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/pratt_parser.hh";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written";

pub mod tok {
    pub const INVALID: u8 = 0;
    pub const WORD: u8 = b'A'; pub const NUMBER: u8 = b'1';
    pub const STRING: u8 = b'"'; pub const THIS: u8 = b'T';
    pub const STAR: u8 = b'*'; pub const INCREMENT: u8 = b'P';
    pub const DECREMENT: u8 = b'D'; pub const PLUS: u8 = b'+';
    pub const MINUS: u8 = b'-'; pub const NOT: u8 = b'!';
    pub const BITWISE_NOT: u8 = b'~'; pub const AMPERSAND: u8 = b'&';
    pub const PAR_OPEN: u8 = b'('; pub const PAR_CLOSE: u8 = b')';
    pub const DEREF: u8 = b'R'; pub const DOT: u8 = b'.';
    pub const SQUARE_OPEN: u8 = b'['; pub const DIVIDE: u8 = b'/';
    pub const MODULO: u8 = b'%'; pub const L_SHIFT: u8 = b'w';
    pub const R_SHIFT: u8 = b'W'; pub const L_THAN: u8 = b'<';
    pub const L_EQUAL: u8 = b'L'; pub const G_THAN: u8 = b'>';
    pub const G_EQUAL: u8 = b'G'; pub const EQUAL: u8 = b'E';
    pub const NOT_EQUAL: u8 = b'e'; pub const XOR: u8 = b'^';
    pub const OR: u8 = b'|'; pub const LOGICAL_AND: u8 = b'a';
    pub const LOGICAL_OR: u8 = b'g'; pub const COMMA: u8 = b',';
    pub const ASSIGN: u8 = b'='; pub const ASSIGN_ADD: u8 = b'0';
    pub const ASSIGN_SUB: u8 = b'2'; pub const ASSIGN_MUL: u8 = b'3';
    pub const ASSIGN_DIV: u8 = b'4'; pub const ASSIGN_L_SHIFT: u8 = b'5';
    pub const ASSIGN_R_SHIFT: u8 = b'6'; pub const QUESTION: u8 = b'?';
    pub const COLON: u8 = b':';
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorType {
    ExpectedParenthesis,
    ExpectedColon,
    InvalidOperator,
    InvalidExpression,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BindingPower(pub i32);
impl BindingPower {
    /// Unary operators have the highest precedence.
    pub const PREFIX: Self = Self(120);
    /// Parenthesis evaluates everything until the closing parenthesis.
    pub const PARENTHESIS: Self = Self(0);
}
impl From<i32> for BindingPower {
    fn from(power: i32) -> Self { Self(power) }
}

/// Implementor interface (the original's CRTP contract). `Node` is the
/// token/node type; results flow through `Result`.
pub trait PrattParser {
    type Result;
    type Node: Clone;
    fn identifier(&mut self, t: &Self::Node) -> Self::Result;
    fn number_literal(&mut self, t: &Self::Node) -> Self::Result;
    fn string_literal(&mut self, t: &Self::Node) -> Self::Result;
    fn prefix(&mut self, t: &Self::Node, p: BindingPower) -> Self::Result;
    /// Must parse the closing token.
    fn parenthesis(&mut self, t: &Self::Node, p: BindingPower) -> Self::Result;
    fn member(&mut self, left: Self::Result, t: &Self::Node) -> Self::Result;
    /// Must parse the closing token.
    fn subscript(&mut self, left: Self::Result, t: &Self::Node) -> Self::Result;
    fn function_call(&mut self, left: Self::Result, t: &Self::Node) -> Self::Result;
    fn suffix(&mut self, left: Self::Result, t: &Self::Node) -> Self::Result;
    fn binary(&mut self, left: Self::Result, t: &Self::Node, p: BindingPower) -> Self::Result;
    fn comma(&mut self, left: Self::Result, t: &Self::Node, p: BindingPower) -> Self::Result;
    fn ternary(&mut self, left: Self::Result, t: &Self::Node,
               p_first: BindingPower, p_second: BindingPower) -> Self::Result;
    fn error(&mut self, err: ErrorType, ty: u8) -> Self::Result;
    fn peek(&self) -> u8;
    fn consume(&mut self) -> Self::Node;
    fn to_type(&self, t: &Self::Node) -> u8;

    fn expr(&mut self, right: BindingPower) -> Self::Result {
        let first = self.consume();
        let mut left = self.nud(&first);
        while self.peek() != tok::INVALID
            && self.left_binding_power(self.peek()) > right.0 {
            let t = self.consume();
            left = self.led(left, &t);
        }
        left
    }

    /// Null denotation: how a token evaluates without left context.
    fn nud(&mut self, t: &Self::Node) -> Self::Result {
        use tok::*;
        match self.to_type(t) {
            THIS | WORD => self.identifier(t),
            NUMBER => self.number_literal(t),
            STRING => self.string_literal(t),
            STAR | INCREMENT | DECREMENT | PLUS | MINUS | NOT
            | BITWISE_NOT | AMPERSAND => self.prefix(t, BindingPower::PREFIX),
            PAR_OPEN => self.parenthesis(t, BindingPower::PARENTHESIS),
            ty => self.error(ErrorType::InvalidExpression, ty),
        }
    }

    /// Left denotation: how a token evaluates with a left operand.
    fn led(&mut self, left: Self::Result, t: &Self::Node) -> Self::Result {
        use tok::*;
        let ty = self.to_type(t);
        match ty {
            DEREF | DOT => self.member(left, t),
            SQUARE_OPEN => self.subscript(left, t),
            PAR_OPEN => self.function_call(left, t),
            INCREMENT | DECREMENT => self.suffix(left, t),
            STAR | DIVIDE | MODULO | PLUS | MINUS | L_SHIFT | R_SHIFT
            | L_THAN | L_EQUAL | G_THAN | G_EQUAL | EQUAL | NOT_EQUAL
            | AMPERSAND | XOR | OR | LOGICAL_AND | LOGICAL_OR => {
                let p = self.left_binding_power(ty);
                self.binary(left, t, BindingPower(p))
            }
            COMMA => {
                let p = self.left_binding_power(ty);
                self.comma(left, t, BindingPower(p))
            }
            ASSIGN | ASSIGN_ADD | ASSIGN_SUB | ASSIGN_MUL | ASSIGN_DIV
            | ASSIGN_L_SHIFT | ASSIGN_R_SHIFT => {
                // Subtract 1 to enforce right-associativity.
                let p = self.left_binding_power(ty) - 1;
                self.binary(left, t, BindingPower(p))
            }
            QUESTION => {
                // Middle expression stops at ':' (precedence 0); second
                // uses Question-1 for right-associativity.
                let p = self.left_binding_power(QUESTION) - 1;
                self.ternary(left, t, BindingPower(0), BindingPower(p))
            }
            _ => self.error(ErrorType::InvalidOperator, ty),
        }
    }

    /// C/C++ binding power.
    fn left_binding_power(&mut self, ty: u8) -> i32 {
        use tok::*;
        match ty {
            INCREMENT | DECREMENT | SQUARE_OPEN | DOT | DEREF => 130,
            STAR | DIVIDE | MODULO => 110,
            PLUS | MINUS => 100,
            L_SHIFT | R_SHIFT => 90,
            L_THAN | L_EQUAL | G_THAN | G_EQUAL => 80,
            EQUAL | NOT_EQUAL => 70,
            AMPERSAND => 60,
            XOR => 50,
            OR => 40,
            LOGICAL_AND => 30,
            LOGICAL_OR => 20,
            QUESTION => 10,
            ASSIGN | ASSIGN_ADD | ASSIGN_SUB | ASSIGN_MUL | ASSIGN_DIV
            | ASSIGN_L_SHIFT | ASSIGN_R_SHIFT => 5,
            COMMA => 2,
            COLON | PAR_OPEN | PAR_CLOSE => 0,
            NOT | BITWISE_NOT => 0, // Prefix operators don't bind left.
            INVALID => -1,
            _ => {
                self.error(ErrorType::InvalidOperator, ty);
                -1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Dummy;
    impl PrattParser for Dummy {
        type Result = i32;
        type Node = u8;
        fn identifier(&mut self, _t: &u8) -> i32 { 0 }
        fn number_literal(&mut self, _t: &u8) -> i32 { 0 }
        fn string_literal(&mut self, _t: &u8) -> i32 { 0 }
        fn prefix(&mut self, _t: &u8, _p: BindingPower) -> i32 { 0 }
        fn parenthesis(&mut self, _t: &u8, _p: BindingPower) -> i32 { 0 }
        fn member(&mut self, l: i32, _t: &u8) -> i32 { l }
        fn subscript(&mut self, l: i32, _t: &u8) -> i32 { l }
        fn function_call(&mut self, l: i32, _t: &u8) -> i32 { l }
        fn suffix(&mut self, l: i32, _t: &u8) -> i32 { l }
        fn binary(&mut self, l: i32, _t: &u8, _p: BindingPower) -> i32 { l }
        fn comma(&mut self, l: i32, _t: &u8, _p: BindingPower) -> i32 { l }
        fn ternary(&mut self, l: i32, _t: &u8, _a: BindingPower, _b: BindingPower) -> i32 { l }
        fn error(&mut self, _e: ErrorType, _t: u8) -> i32 { -1 }
        fn peek(&self) -> u8 { tok::INVALID }
        fn consume(&mut self) -> u8 { tok::INVALID }
        fn to_type(&self, t: &u8) -> u8 { *t }
    }
    #[test]
    fn binding_powers() {
        let mut d = Dummy;
        assert_eq!(d.left_binding_power(tok::STAR), 110);
        assert_eq!(d.left_binding_power(tok::PLUS), 100);
        assert_eq!(d.left_binding_power(tok::ASSIGN), 5);
        assert_eq!(d.left_binding_power(tok::INVALID), -1);
        assert_eq!(BindingPower::PREFIX.0, 120);
    }
}

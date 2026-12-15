//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/types.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/types.hh";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";

/// Class of each ASCII character. The tokenizer groups runs sharing a
/// class; `Separator` never groups. Values allow fast masking and
/// casting to a printable `TokenType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CharClass {
    None = 0,              // Decays into a single-char token.
    Separator = 1 << 1,    // Decays into a single char of the token.
    MultiTok = 1 << 2,     // Decays into the first char of the token.
    WhiteSpace = 1 << 3,
    Alpha = b'A',          // Decays into Word; can start an identifier.
    Numeric = b'1',        // Decays into Number; can continue one.
}
impl CharClass {
    /// Classes that merge characters together (bitmask).
    pub const CAN_MERGE: u8 = (Self::Alpha as u8) | (Self::Numeric as u8)
        | (Self::MultiTok as u8) | (Self::WhiteSpace as u8);
    /// Classes above this cast to `TokenType` instead of using the char.
    pub const CLASS_TO_TYPE_THRESHOLD: u8 = (Self::Numeric as u8) - 1;
    pub fn from_byte(b: u8) -> Self {
        match b {
            x if x == Self::Separator as u8 => Self::Separator,
            x if x == Self::MultiTok as u8 => Self::MultiTok,
            x if x == Self::WhiteSpace as u8 => Self::WhiteSpace,
            b'A' => Self::Alpha, b'1' => Self::Numeric, _ => Self::None,
        }
    }
}

/// Token kind stored as a printable ASCII char for string storage and
/// easy debugging/testing. Keyword/operator kinds reuse letter codes;
/// `EndOfFile` shares the `Invalid` value 0, as in the original.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TokenType {
    #[default]
    Invalid = 0,
    Word = b'A',
    Number = b'1',
    NewLine = b'\n',
    Space = b' ',
    Dot = b'.',
    Hash = b'#',
    Ampersand = b'&',
    DoubleQuote = b'"',
    SingleQuote = b'\'',
    ParOpen = b'(',
    ParClose = b')',
    BracketOpen = b'{',
    BracketClose = b'}',
    SquareOpen = b'[',
    SquareClose = b']',
    AngleOpen = b'<',
    AngleClose = b'>',
    Assign = b'=',
    SemiColon = b';',
    Question = b'?',
    Not = b'!',
    Colon = b':',
    Comma = b',',
    Star = b'*',
    Plus = b'+',
    Minus = b'-',
    Divide = b'/',
    Tilde = b'~',
    Caret = b'^',
    Pipe = b'|',
    Percent = b'%',
    Backslash = b'\\',
    LogicalAnd = b'a',
    Break = b'b',
    Typename = b'B',
    Const = b'c',
    Constexpr = b'C',
    Do = b'd',
    Decrement = b'D',
    NotEqual = b'e',
    Equal = b'E',
    For = b'f',
    While = b'F',
    LogicalOr = b'g',
    GEqual = b'G',
    Switch = b'h',
    Case = b'H',
    If = b'i',
    Else = b'I',
    Elif = b'j',
    Endif = b'J',
    Ifdef = b'k',
    Ifndef = b'K',
    Inline = b'l',
    LEqual = b'L',
    Static = b'm',
    Enum = b'M',
    Namespace = b'n',
    Define = b'N',
    Union = b'o',
    Continue = b'O',
    Line = b'p',
    Increment = b'P',
    Pragma = b'q',
    DoubleHash = b'Q',
    Return = b'r',
    Deref = b'R',
    Struct = b's',
    Class = b'S',
    Template = b't',
    This = b'T',
    Using = b'u',
    Undef = b'U',
    Private = b'v',
    Public = b'V',
    LShift = b'w',
    RShift = b'W',
    Protected = b'x',
    Delete = b'X',
    Default = b'y',
    TemplateOpen = b'Y',
    TemplateClose = b'z',
    Comment = b'Z',
    AssignAdd = b'0',
    AssignSub = b'2',
    AssignMul = b'3',
    AssignDiv = b'4',
    AssignLShift = b'5',
    AssignRShift = b'6',
}
impl TokenType {
    pub const END_OF_FILE: Self = Self::Invalid;
    pub const MULTIPLY: Self = Self::Star;
    pub const AND: Self = Self::Ampersand;
    pub const OR: Self = Self::Pipe;
    pub const XOR: Self = Self::Caret;
    pub const G_THAN: Self = Self::AngleClose;
    pub const L_THAN: Self = Self::AngleOpen;
    pub const BITWISE_NOT: Self = Self::Tilde;
    pub const MODULO: Self = Self::Percent;
    pub const STRING: Self = Self::DoubleQuote;
    pub const SLASH: Self = Self::Divide;
    pub fn as_char(self) -> char { self as u8 as char }
    pub fn from_byte(b: u8) -> Self {
        match b { b'A'=>Self::Word, b'1'=>Self::Number, b'\n'=>Self::NewLine, b' '=>Self::Space, b'.'=>Self::Dot, b'#'=>Self::Hash, b'&'=>Self::Ampersand, b'"'=>Self::DoubleQuote, b'\''=>Self::SingleQuote, b'('=>Self::ParOpen, b')'=>Self::ParClose, b'{'=>Self::BracketOpen, b'}'=>Self::BracketClose, b'['=>Self::SquareOpen, b']'=>Self::SquareClose, b'<'=>Self::AngleOpen, b'>'=>Self::AngleClose, b'='=>Self::Assign, b';'=>Self::SemiColon, b'?'=>Self::Question, b'!'=>Self::Not, b':'=>Self::Colon, b','=>Self::Comma, b'*'=>Self::Star, b'+'=>Self::Plus, b'-'=>Self::Minus, b'/'=>Self::Divide, b'~'=>Self::Tilde, b'^'=>Self::Caret, b'|'=>Self::Pipe, b'%'=>Self::Percent, b'\\'=>Self::Backslash, b'a'=>Self::LogicalAnd, b'b'=>Self::Break, b'B'=>Self::Typename, b'c'=>Self::Const, b'C'=>Self::Constexpr, b'd'=>Self::Do, b'D'=>Self::Decrement, b'e'=>Self::NotEqual, b'E'=>Self::Equal, b'f'=>Self::For, b'F'=>Self::While, b'g'=>Self::LogicalOr, b'G'=>Self::GEqual, b'h'=>Self::Switch, b'H'=>Self::Case, b'i'=>Self::If, b'I'=>Self::Else, b'j'=>Self::Elif, b'J'=>Self::Endif, b'k'=>Self::Ifdef, b'K'=>Self::Ifndef, b'l'=>Self::Inline, b'L'=>Self::LEqual, b'm'=>Self::Static, b'M'=>Self::Enum, b'n'=>Self::Namespace, b'N'=>Self::Define, b'o'=>Self::Union, b'O'=>Self::Continue, b'p'=>Self::Line, b'P'=>Self::Increment, b'q'=>Self::Pragma, b'Q'=>Self::DoubleHash, b'r'=>Self::Return, b'R'=>Self::Deref, b's'=>Self::Struct, b'S'=>Self::Class, b't'=>Self::Template, b'T'=>Self::This, b'u'=>Self::Using, b'U'=>Self::Undef, b'v'=>Self::Private, b'V'=>Self::Public, b'w'=>Self::LShift, b'W'=>Self::RShift, b'x'=>Self::Protected, b'X'=>Self::Delete, b'y'=>Self::Default, b'Y'=>Self::TemplateOpen, b'z'=>Self::TemplateClose, b'Z'=>Self::Comment, b'0'=>Self::AssignAdd, b'2'=>Self::AssignSub, b'3'=>Self::AssignMul, b'4'=>Self::AssignDiv, b'5'=>Self::AssignLShift, b'6'=>Self::AssignRShift, _ => Self::Invalid }
    }
}

/// Unique identifier of a word token.
pub type TokenAtom = u16;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codes_and_aliases() {
        assert_eq!(TokenType::Word as u8, CharClass::Alpha as u8);
        assert_eq!(TokenType::Number as u8, CharClass::Numeric as u8);
        assert_eq!(TokenType::MULTIPLY, TokenType::Star);
        assert_eq!(TokenType::from_byte(b'M'), TokenType::Enum);
        assert_eq!(TokenType::from_byte(b'6'), TokenType::AssignRShift);
        assert_eq!(CharClass::CLASS_TO_TYPE_THRESHOLD, b'0');
    }
}

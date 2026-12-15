//! BSL operator typing for builtin classes: which operators each builtin
//! type supports and the result type, including matrix dimension rules and
//! scalar/vector promotion. Also the builtin type registry helpers
//! (`to_class`, `make_type`, `generate_builtin_types`) over class-id and
//! identifier stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/operator.cc";
pub const ORIGINAL_LINES: u32 = 579;
pub const STATUS: &str = "written";

/// Token kinds relevant to operator typing (stand-in for the lexer enum).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenType {
    #[default]
    Invalid,
    Plus,
    Minus,
    Multiply,
    Divide,
    Increment,
    Decrement,
    Modulo,
    And,
    Or,
    Xor,
    BitwiseNot,
    LShift,
    RShift,
    Equal,
    NotEqual,
    LThan,
    GThan,
    LEqual,
    GEqual,
    Not,
    LogicalAnd,
    LogicalOr,
    Assign,
    AssignAdd,
    AssignSub,
    AssignMul,
    AssignDiv,
    AssignLShift,
    AssignRShift,
}

/// Operator category/constraint bitfield (16 bits).
pub mod operator_type {
    /// Operand constraints (bits 11..13).
    pub const OP_NUMERIC: u16 = 0b0000_1000_0000_0000;
    pub const OP_INTEGER: u16 = 0b0001_0000_0000_0000;
    pub const OP_BOOL: u16 = 0b0010_0000_0000_0000;
    /// Operator categories (bits 0..5).
    pub const OP_ARITHMETIC: u16 = 0b0000_0000_0000_0001;
    pub const OP_BITWISE: u16 = 0b0000_0000_0000_0010;
    pub const OP_SHIFT: u16 = 0b0000_0000_0000_0100;
    pub const OP_EQUALITY: u16 = 0b0000_0000_0000_1000;
    pub const OP_RELATIONAL: u16 = 0b0000_0000_0001_0000;
    pub const OP_LOGICAL: u16 = 0b0000_0000_0010_0000;
    pub const OP_ASSIGN: u16 = 0b0000_0000_0100_0000;
    pub const OP_INVALID: u16 = 0b1111_1111_1111_1111;
}
use operator_type::*;

pub fn to_operator_type(tok: TokenType) -> u16 {
    use TokenType::*;
    match tok {
        Plus | Minus | Multiply | Divide => OP_NUMERIC | OP_ARITHMETIC,
        Increment | Decrement => OP_NUMERIC,
        Modulo => OP_INTEGER | OP_ARITHMETIC,
        And | Or | Xor => OP_INTEGER | OP_BITWISE,
        BitwiseNot => OP_INTEGER,
        LShift | RShift => OP_INTEGER | OP_SHIFT,
        Equal | NotEqual => OP_EQUALITY,
        LThan | GThan | LEqual | GEqual => OP_NUMERIC | OP_RELATIONAL,
        Not => OP_BOOL,
        LogicalAnd | LogicalOr => OP_BOOL | OP_LOGICAL,
        Assign | AssignAdd | AssignSub | AssignMul | AssignDiv | AssignLShift
        | AssignRShift => OP_ASSIGN,
        Invalid => OP_INVALID,
    }
}

/// Binary operator applied by a compound assignment (`a /= b` -> `a / b`).
pub fn compound_assignment_operator(tok: TokenType) -> TokenType {
    use TokenType::*;
    match tok {
        AssignAdd => Plus,
        AssignSub => Minus,
        AssignMul => Multiply,
        AssignDiv => Divide,
        AssignLShift => LShift,
        AssignRShift => RShift,
        _ => Invalid,
    }
}

/// Builtin class encoding (mirrors `symbol_class.hh`).
pub mod builtin {
    pub const RANK_SHIFT: u16 = 3;
    pub const MATRIX_SHIFT: u16 = 9;
    pub const LEN_MASK: u16 = 0b0000_0000_0000_0111;
    pub const RANK_MASK: u16 = 0b0000_0000_0111_1000;
    pub const FLAG_NUMERIC: u16 = 0b0000_0000_1000_0000;
    pub const FLAG_INTEGER: u16 = 0b0000_0001_0000_0000;
    pub const MATRIX_MASK: u16 = 0b0000_1110_0000_0000;
    pub const FLAG_SIGN: u16 = 0b0001_0000_0000_0000;
    pub const BASE_MASK: u16 = FLAG_NUMERIC | FLAG_INTEGER | MATRIX_MASK | FLAG_SIGN | RANK_MASK;
    pub const CLASS_BOOL: u16 = 0 << RANK_SHIFT;
    pub const CLASS_CHAR: u16 = (1 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN;
    pub const CLASS_UCHAR: u16 = (2 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER;
    pub const CLASS_SHORT: u16 = (3 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN;
    pub const CLASS_USHORT: u16 = (4 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER;
    pub const CLASS_INT: u16 = (5 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN;
    pub const CLASS_UINT: u16 = (6 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER;
    pub const CLASS_HALF: u16 = (7 << RANK_SHIFT) | FLAG_NUMERIC;
    pub const CLASS_FLOAT: u16 = (8 << RANK_SHIFT) | FLAG_NUMERIC;
    pub const CLASS_MAT: u16 = 9 << RANK_SHIFT;

    /// Concrete builtin type id; `Invalid` is the error type.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct ClassId(pub u16);

    impl ClassId {
        pub const INVALID: ClassId = ClassId(0xFFFF);
        pub const BOOL: ClassId = ClassId(CLASS_BOOL | 1);
        pub const FLOAT: ClassId = ClassId(CLASS_FLOAT | 1);

        pub fn from_bits(bits: u16) -> ClassId {
            // A valid encoding has length 1..4 and a known base.
            let len = bits & LEN_MASK;
            if !(1..=4).contains(&len) {
                return Self::INVALID;
            }
            match bits & BASE_MASK {
                CLASS_BOOL | CLASS_CHAR | CLASS_UCHAR | CLASS_SHORT | CLASS_USHORT
                | CLASS_INT | CLASS_UINT | CLASS_HALF | CLASS_FLOAT => ClassId(bits),
                base if base & MATRIX_MASK != 0 && base & RANK_MASK == CLASS_MAT => {
                    ClassId(bits)
                }
                _ => Self::INVALID,
            }
        }
        pub fn bits(self) -> u16 {
            self.0
        }
        pub fn is_invalid(self) -> bool {
            self == Self::INVALID
        }
    }

    /// Scalar/vector class id for a base encoding and length.
    pub const fn class_id(base: u16, len: u16) -> ClassId {
        ClassId(base | len)
    }
    /// Matrix class id: `floatCxR` = C columns of R rows.
    pub const fn matrix_id(cols: u16, rows: u16) -> ClassId {
        ClassId(CLASS_MAT | (cols << MATRIX_SHIFT) | rows)
    }
}
use builtin::*;

/// Matrices support only a subset of operators, with dimension rules.
/// A `floatCxR` has C columns of R rows.
fn matrix_binary_operator_return_type(l: u16, op: TokenType, r: u16) -> ClassId {
    let l_is_matrix = l & MATRIX_MASK != 0;
    let r_is_matrix = r & MATRIX_MASK != 0;
    let l_col = (l & MATRIX_MASK) >> MATRIX_SHIFT;
    let l_row = l & LEN_MASK;
    let r_col = (r & MATRIX_MASK) >> MATRIX_SHIFT;
    let r_row = r & LEN_MASK;
    let scalar = ClassId::FLOAT.bits();

    // No division or comparison: Metal matrix types lack these operators.
    match op {
        TokenType::Plus | TokenType::Minus => {
            // Component-wise: both operands must have the exact same type.
            if l == r {
                ClassId(l)
            } else {
                ClassId::INVALID
            }
        }
        TokenType::Multiply => {
            if l_is_matrix && r_is_matrix {
                // Left columns must match right rows.
                if l_col == r_row {
                    matrix_id(r_col, l_row)
                } else {
                    ClassId::INVALID
                }
            } else if l_is_matrix {
                if r == (CLASS_FLOAT | l_col) {
                    class_id(CLASS_FLOAT, l_row)
                } else if r == scalar {
                    ClassId(l)
                } else {
                    ClassId::INVALID
                }
            } else if l == (CLASS_FLOAT | r_row) {
                class_id(CLASS_FLOAT, r_col)
            } else if l == scalar {
                ClassId(r)
            } else {
                ClassId::INVALID
            }
        }
        _ => ClassId::INVALID,
    }
}

pub fn binary_operator_return_type(lhs: ClassId, op: TokenType, rhs: ClassId) -> ClassId {
    if lhs.is_invalid() || rhs.is_invalid() {
        return ClassId::INVALID;
    }
    let (l, r) = (lhs.bits(), rhs.bits());
    let o = to_operator_type(op);

    if o == OP_ASSIGN {
        // A matrix compound assignment must be a valid matrix operation
        // keeping the left type (`m /= 2.0f` is invalid: no matrix division).
        if op != TokenType::Assign && (l | r) & MATRIX_MASK != 0 {
            let result =
                matrix_binary_operator_return_type(l, compound_assignment_operator(op), r);
            return if result == lhs { result } else { ClassId::INVALID };
        }
        return lhs;
    }

    if (l | r) & MATRIX_MASK != 0 {
        return matrix_binary_operator_return_type(l, op, r);
    }

    // Logical operators: scalar bool only.
    if o & OP_LOGICAL != 0 {
        return if l == ClassId::BOOL.bits() && r == ClassId::BOOL.bits() {
            ClassId::BOOL
        } else {
            ClassId::INVALID
        };
    }

    // Scalar base category constraints.
    if o & OP_NUMERIC != 0 && (l & FLAG_NUMERIC == 0 || r & FLAG_NUMERIC == 0) {
        return ClassId::INVALID;
    }
    if o & OP_INTEGER != 0 && (l & FLAG_INTEGER == 0 || r & FLAG_INTEGER == 0) {
        return ClassId::INVALID;
    }

    let l_len = l & LEN_MASK;
    let r_len = r & LEN_MASK;
    debug_assert!(l_len != 0 && r_len != 0);

    // Shifts: RHS must be scalar or match LHS length; result is LHS type.
    if o & OP_SHIFT != 0 {
        return if r_len == 1 || r_len == l_len { lhs } else { ClassId::INVALID };
    }

    // Equality: scalars of matching integer-ness only. (Signedness mismatch
    // is still tolerated upstream, pending a codebase-wide patch.)
    if o & OP_EQUALITY != 0 {
        if (l & FLAG_INTEGER) != (r & FLAG_INTEGER) {
            return ClassId::INVALID;
        }
        return if l_len == 1 && r_len == 1 { ClassId::BOOL } else { ClassId::INVALID };
    }

    // Relational: scalar numerics only.
    if o & OP_RELATIONAL != 0 {
        return if l_len == 1 && r_len == 1 { ClassId::BOOL } else { ClassId::INVALID };
    }

    // Vector dimension promotion (scalar-vector / vector-scalar).
    let target_len = if l_len == r_len {
        l_len
    } else if l_len == 1 {
        r_len
    } else if r_len == 1 {
        l_len
    } else {
        return ClassId::INVALID;
    };

    // Base type promotion: higher rank base wins.
    let promoted_base = if (l & RANK_MASK) > (r & RANK_MASK) {
        l & BASE_MASK
    } else {
        r & BASE_MASK
    };
    ClassId(promoted_base | target_len)
}

pub fn unary_prefix_operator_return_type(op: TokenType, rhs: ClassId) -> ClassId {
    let r = rhs.bits();
    let o = to_operator_type(op);
    if rhs.is_invalid() {
        return ClassId::INVALID;
    }
    // Matrix negation keeps the matrix type.
    if r & CLASS_MAT != 0 && op == TokenType::Minus {
        return rhs;
    }
    if o & OP_BOOL != 0 {
        return if r == ClassId::BOOL.bits() { ClassId::BOOL } else { ClassId::INVALID };
    }
    if o & OP_NUMERIC != 0 && r & FLAG_NUMERIC == 0 {
        return ClassId::INVALID;
    }
    if o & OP_INTEGER != 0 && r & FLAG_INTEGER == 0 {
        return ClassId::INVALID;
    }
    rhs
}

pub fn unary_suffix_operator_return_type(lhs: ClassId, op: TokenType) -> ClassId {
    let l = lhs.bits();
    let o = to_operator_type(op);
    if lhs.is_invalid() {
        return ClassId::INVALID;
    }
    if o & OP_NUMERIC != 0 && l & FLAG_NUMERIC == 0 {
        return ClassId::INVALID;
    }
    lhs
}

/// Builtin class identifier for a class id (`err` for the error class).
pub fn to_class(id: ClassId) -> &'static str {
    let bits = id.bits();
    if id.is_invalid() {
        return "err";
    }
    if bits & MATRIX_MASK != 0 {
        let cols = (bits & MATRIX_MASK) >> MATRIX_SHIFT;
        let rows = bits & LEN_MASK;
        return match (cols, rows) {
            (2, 2) => "float2x2",
            (2, 3) => "float2x3",
            (2, 4) => "float2x4",
            (3, 2) => "float3x2",
            (3, 3) => "float3x3",
            (3, 4) => "float3x4",
            (4, 2) => "float4x2",
            (4, 3) => "float4x3",
            (4, 4) => "float4x4",
            _ => "err",
        };
    }
    let len = bits & LEN_MASK;
    let base = match bits & BASE_MASK {
        CLASS_BOOL => "bool",
        CLASS_CHAR => "char",
        CLASS_UCHAR => "uchar",
        CLASS_SHORT => "short",
        CLASS_USHORT => "ushort",
        CLASS_INT => "int",
        CLASS_UINT => "uint",
        CLASS_HALF => "half",
        CLASS_FLOAT => "float",
        _ => return "err",
    };
    match (base, len) {
        ("bool", 1) => "bool",
        ("bool", 2) => "bool2",
        ("bool", 3) => "bool3",
        ("bool", 4) => "bool4",
        ("char", 1) => "char",
        ("char", 2) => "char2",
        ("char", 3) => "char3",
        ("char", 4) => "char4",
        ("uchar", 1) => "uchar",
        ("uchar", 2) => "uchar2",
        ("uchar", 3) => "uchar3",
        ("uchar", 4) => "uchar4",
        ("short", 1) => "short",
        ("short", 2) => "short2",
        ("short", 3) => "short3",
        ("short", 4) => "short4",
        ("ushort", 1) => "ushort",
        ("ushort", 2) => "ushort2",
        ("ushort", 3) => "ushort3",
        ("ushort", 4) => "ushort4",
        ("int", 1) => "int",
        ("int", 2) => "int2",
        ("int", 3) => "int3",
        ("int", 4) => "int4",
        ("uint", 1) => "uint",
        ("uint", 2) => "uint2",
        ("uint", 3) => "uint3",
        ("uint", 4) => "uint4",
        ("half", 1) => "half",
        ("half", 2) => "half2",
        ("half", 3) => "half3",
        ("half", 4) => "half4",
        ("float", 1) => "float",
        ("float", 2) => "float2",
        ("float", 3) => "float3",
        ("float", 4) => "float4",
        _ => "err",
    }
}

/// Vector/matrix type built from a base class identifier: size 1 is the
/// scalar itself; a float-vector base yields a matrix. `err` when invalid.
pub fn make_type(base: &str, size: i32) -> &'static str {
    if size == 1 {
        // Leak-free stand-in: only known identifiers round-trip.
        return match base {
            "bool" => "bool",
            "char" => "char",
            "uchar" => "uchar",
            "short" => "short",
            "ushort" => "ushort",
            "int" => "int",
            "uint" => "uint",
            "half" => "half",
            "float" => "float",
            "float2" => "float2",
            "float3" => "float3",
            "float4" => "float4",
            _ => "err",
        };
    }
    match (base, size) {
        ("float", 2) => "float2",
        ("float", 3) => "float3",
        ("float", 4) => "float4",
        ("int", 2) => "int2",
        ("int", 3) => "int3",
        ("int", 4) => "int4",
        ("uint", 2) => "uint2",
        ("uint", 3) => "uint3",
        ("uint", 4) => "uint4",
        ("bool", 2) => "bool2",
        ("bool", 3) => "bool3",
        ("bool", 4) => "bool4",
        ("half", 2) => "half2",
        ("half", 3) => "half3",
        ("half", 4) => "half4",
        ("char", 2) => "char2",
        ("char", 3) => "char3",
        ("char", 4) => "char4",
        ("uchar", 2) => "uchar2",
        ("uchar", 3) => "uchar3",
        ("uchar", 4) => "uchar4",
        ("short", 2) => "short2",
        ("short", 3) => "short3",
        ("short", 4) => "short4",
        ("ushort", 2) => "ushort2",
        ("ushort", 3) => "ushort3",
        ("ushort", 4) => "ushort4",
        ("float2", 2) => "float2x2",
        ("float2", 3) => "float3x2",
        ("float2", 4) => "float4x2",
        ("float3", 2) => "float2x3",
        ("float3", 3) => "float3x3",
        ("float3", 4) => "float4x3",
        ("float4", 2) => "float2x4",
        ("float4", 3) => "float3x4",
        ("float4", 4) => "float4x4",
        _ => "err",
    }
}

/// All scalar and vector builtin types as (type, scalar base) pairs,
/// grouped by length then by the upstream base order.
pub fn generate_builtin_types() -> Vec<(&'static str, &'static str)> {
    let bases = ["bool", "char", "short", "int", "uchar", "ushort", "uint", "half", "float"];
    let mut types = Vec::with_capacity(36);
    for len in 1..=4 {
        for base in bases {
            types.push((make_type(base, len), base));
        }
    }
    types
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(base: u16, len: u16) -> ClassId {
        class_id(base, len)
    }

    #[test]
    fn operator_bitfield_constants() {
        assert_eq!(OP_NUMERIC, 0x0800);
        assert_eq!(OP_INTEGER, 0x1000);
        assert_eq!(OP_BOOL, 0x2000);
        assert_eq!(OP_ARITHMETIC, 0x0001);
        assert_eq!(OP_ASSIGN, 0x0040);
        assert_eq!(OP_INVALID, 0xFFFF);
        assert_eq!(to_operator_type(TokenType::Plus), OP_NUMERIC | OP_ARITHMETIC);
        assert_eq!(to_operator_type(TokenType::AssignDiv), OP_ASSIGN);
        assert_eq!(compound_assignment_operator(TokenType::AssignDiv), TokenType::Divide);
        assert_eq!(compound_assignment_operator(TokenType::Plus), TokenType::Invalid);
    }

    #[test]
    fn scalar_vector_promotion() {
        let f = id(CLASS_FLOAT, 1);
        let f3 = id(CLASS_FLOAT, 3);
        assert_eq!(binary_operator_return_type(f, TokenType::Plus, f3), f3);
        assert_eq!(binary_operator_return_type(f3, TokenType::Multiply, f), f3);
        // Mismatched vector lengths are invalid.
        assert_eq!(
            binary_operator_return_type(f3, TokenType::Plus, id(CLASS_FLOAT, 2)),
            ClassId::INVALID
        );
        // Higher rank base wins: int + float -> float.
        assert_eq!(
            binary_operator_return_type(id(CLASS_INT, 1), TokenType::Plus, f),
            f
        );
        // Bool is not numeric; float is not integer.
        assert_eq!(
            binary_operator_return_type(ClassId::BOOL, TokenType::Plus, f),
            ClassId::INVALID
        );
        assert_eq!(
            binary_operator_return_type(f, TokenType::Modulo, f),
            ClassId::INVALID
        );
    }

    #[test]
    fn comparison_logical_shift_rules() {
        let i = id(CLASS_INT, 1);
        assert_eq!(binary_operator_return_type(i, TokenType::LThan, i), ClassId::BOOL);
        assert_eq!(
            binary_operator_return_type(id(CLASS_INT, 2), TokenType::Equal, id(CLASS_INT, 2)),
            ClassId::INVALID
        );
        assert_eq!(
            binary_operator_return_type(i, TokenType::Equal, id(CLASS_FLOAT, 1)),
            ClassId::INVALID
        );
        assert_eq!(
            binary_operator_return_type(ClassId::BOOL, TokenType::LogicalAnd, ClassId::BOOL),
            ClassId::BOOL
        );
        assert_eq!(
            binary_operator_return_type(i, TokenType::LogicalAnd, i),
            ClassId::INVALID
        );
        let i3 = id(CLASS_INT, 3);
        assert_eq!(binary_operator_return_type(i3, TokenType::LShift, i), i3);
        assert_eq!(
            binary_operator_return_type(i3, TokenType::LShift, id(CLASS_INT, 2)),
            ClassId::INVALID
        );
    }

    #[test]
    fn matrix_rules() {
        let m33 = matrix_id(3, 3);
        let m23 = matrix_id(2, 3);
        let f = ClassId::FLOAT;
        assert_eq!(binary_operator_return_type(m33, TokenType::Plus, m33), m33);
        assert_eq!(binary_operator_return_type(m33, TokenType::Plus, m23), ClassId::INVALID);
        // float3x3 * float3 -> float3; float3 * float3x3 -> float3.
        assert_eq!(
            binary_operator_return_type(m33, TokenType::Multiply, id(CLASS_FLOAT, 3)),
            id(CLASS_FLOAT, 3)
        );
        assert_eq!(
            binary_operator_return_type(id(CLASS_FLOAT, 3), TokenType::Multiply, m33),
            id(CLASS_FLOAT, 3)
        );
        // Matrix * matrix: left cols must match right rows.
        assert_eq!(
            binary_operator_return_type(matrix_id(2, 3), TokenType::Multiply, matrix_id(4, 2)),
            matrix_id(4, 3)
        );
        assert_eq!(binary_operator_return_type(m33, TokenType::Divide, f), ClassId::INVALID);
        assert_eq!(binary_operator_return_type(m33, TokenType::AssignMul, f), m33);
        assert_eq!(binary_operator_return_type(m33, TokenType::AssignDiv, f), ClassId::INVALID);
        assert_eq!(unary_prefix_operator_return_type(TokenType::Minus, m33), m33);
    }

    #[test]
    fn unary_and_registry() {
        assert_eq!(
            unary_prefix_operator_return_type(TokenType::Not, ClassId::BOOL),
            ClassId::BOOL
        );
        assert_eq!(
            unary_prefix_operator_return_type(TokenType::BitwiseNot, ClassId::FLOAT),
            ClassId::INVALID
        );
        assert_eq!(
            unary_suffix_operator_return_type(id(CLASS_INT, 1), TokenType::Increment),
            id(CLASS_INT, 1)
        );
        assert_eq!(to_class(id(CLASS_FLOAT, 3)), "float3");
        assert_eq!(to_class(matrix_id(3, 4)), "float3x4");
        assert_eq!(to_class(ClassId::INVALID), "err");
        assert_eq!(make_type("float", 1), "float");
        assert_eq!(make_type("float3", 2), "float2x3");
        assert_eq!(make_type("int", 7), "err");
        let types = generate_builtin_types();
        assert_eq!(types.len(), 36);
        assert_eq!(types[0], ("bool", "bool"));
        assert_eq!(types[35], ("float4", "float"));
    }
}

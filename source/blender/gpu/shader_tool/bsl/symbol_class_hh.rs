//! BSL class symbols and the builtin type encoding. A builtin class id packs
//! component length, promotion rank, numeric/integer/sign flags and matrix
//! column count into 16 bits; user classes carry layout and inheritance
//! metadata. Scope/template links are identifier stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_class.hh";
pub const ORIGINAL_LINES: u32 = 210;
pub const STATUS: &str = "written";

pub mod builtin {
    /// Bitfield layout of a builtin class id (16 bits).
    pub mod class_flag {
        pub const RANK_SHIFT: u16 = 3;
        pub const MATRIX_SHIFT: u16 = 9;
        /// Bits 0..2: component length (1..4).
        pub const LEN_MASK: u16 = 0b0000_0000_0000_0111;
        /// Bits 3..6: type promotion rank.
        pub const RANK_MASK: u16 = 0b0000_0000_0111_1000;
        /// Bit 7: numeric flag.
        pub const FLAG_NUMERIC: u16 = 0b0000_0000_1000_0000;
        /// Bit 8: integer flag.
        pub const FLAG_INTEGER: u16 = 0b0000_0001_0000_0000;
        /// Bits 9..11: matrix column length (2..4).
        pub const MATRIX_MASK: u16 = 0b0000_1110_0000_0000;
        /// Bit 12: signedness bit.
        pub const FLAG_SIGN: u16 = 0b0001_0000_0000_0000;
        pub const BASE_MASK: u16 =
            FLAG_NUMERIC | FLAG_INTEGER | MATRIX_MASK | FLAG_SIGN | RANK_MASK;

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
    }
    use class_flag::*;

    /// Concrete builtin type identifiers, encoded per `class_flag`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #[repr(u16)]
    pub enum ClassId {
        Bool = CLASS_BOOL | 1,
        Bool2 = CLASS_BOOL | 2,
        Bool3 = CLASS_BOOL | 3,
        Bool4 = CLASS_BOOL | 4,
        Char = CLASS_CHAR | 1,
        Char2 = CLASS_CHAR | 2,
        Char3 = CLASS_CHAR | 3,
        Char4 = CLASS_CHAR | 4,
        Float = CLASS_FLOAT | 1,
        Float2 = CLASS_FLOAT | 2,
        Float3 = CLASS_FLOAT | 3,
        Float4 = CLASS_FLOAT | 4,
        Half = CLASS_HALF | 1,
        Half2 = CLASS_HALF | 2,
        Half3 = CLASS_HALF | 3,
        Half4 = CLASS_HALF | 4,
        Int = CLASS_INT | 1,
        Int2 = CLASS_INT | 2,
        Int3 = CLASS_INT | 3,
        Int4 = CLASS_INT | 4,
        Short = CLASS_SHORT | 1,
        Short2 = CLASS_SHORT | 2,
        Short3 = CLASS_SHORT | 3,
        Short4 = CLASS_SHORT | 4,
        Uchar = CLASS_UCHAR | 1,
        Uchar2 = CLASS_UCHAR | 2,
        Uchar3 = CLASS_UCHAR | 3,
        Uchar4 = CLASS_UCHAR | 4,
        Uint = CLASS_UINT | 1,
        Uint2 = CLASS_UINT | 2,
        Uint3 = CLASS_UINT | 3,
        Uint4 = CLASS_UINT | 4,
        Ushort = CLASS_USHORT | 1,
        Ushort2 = CLASS_USHORT | 2,
        Ushort3 = CLASS_USHORT | 3,
        Ushort4 = CLASS_USHORT | 4,
        Float2x2 = CLASS_MAT | (2 << MATRIX_SHIFT) | 2,
        Float2x3 = CLASS_MAT | (2 << MATRIX_SHIFT) | 3,
        Float2x4 = CLASS_MAT | (2 << MATRIX_SHIFT) | 4,
        Float3x2 = CLASS_MAT | (3 << MATRIX_SHIFT) | 2,
        Float3x3 = CLASS_MAT | (3 << MATRIX_SHIFT) | 3,
        Float3x4 = CLASS_MAT | (3 << MATRIX_SHIFT) | 4,
        Float4x2 = CLASS_MAT | (4 << MATRIX_SHIFT) | 2,
        Float4x3 = CLASS_MAT | (4 << MATRIX_SHIFT) | 3,
        Float4x4 = CLASS_MAT | (4 << MATRIX_SHIFT) | 4,
        /// One past the last valid encoding upstream; kept distinct here.
        Invalid = 0xFFFF,
    }

    impl ClassId {
        pub const ALL_VALID: &[ClassId] = &[
            Self::Bool, Self::Bool2, Self::Bool3, Self::Bool4,
            Self::Char, Self::Char2, Self::Char3, Self::Char4,
            Self::Float, Self::Float2, Self::Float3, Self::Float4,
            Self::Half, Self::Half2, Self::Half3, Self::Half4,
            Self::Int, Self::Int2, Self::Int3, Self::Int4,
            Self::Short, Self::Short2, Self::Short3, Self::Short4,
            Self::Uchar, Self::Uchar2, Self::Uchar3, Self::Uchar4,
            Self::Uint, Self::Uint2, Self::Uint3, Self::Uint4,
            Self::Ushort, Self::Ushort2, Self::Ushort3, Self::Ushort4,
            Self::Float2x2, Self::Float2x3, Self::Float2x4,
            Self::Float3x2, Self::Float3x3, Self::Float3x4,
            Self::Float4x2, Self::Float4x3, Self::Float4x4,
        ];

        pub fn bits(self) -> u16 {
            self as u16
        }
        pub fn from_bits(bits: u16) -> ClassId {
            Self::ALL_VALID.iter().copied().find(|id| id.bits() == bits).unwrap_or(Self::Invalid)
        }
        pub fn comp_len(self) -> u16 {
            self.bits() & LEN_MASK
        }
        pub fn rank(self) -> u16 {
            (self.bits() & RANK_MASK) >> RANK_SHIFT
        }
        pub fn is_numeric(self) -> bool {
            self.bits() & FLAG_NUMERIC != 0
        }
        pub fn is_integer(self) -> bool {
            self.bits() & FLAG_INTEGER != 0
        }
        pub fn is_signed(self) -> bool {
            self.bits() & FLAG_SIGN != 0
        }
        pub fn is_matrix(self) -> bool {
            self != Self::Invalid && self.bits() & MATRIX_MASK != 0
        }
        /// Matrix column count (0 for non-matrices).
        pub fn matrix_cols(self) -> u16 {
            (self.bits() & MATRIX_MASK) >> MATRIX_SHIFT
        }
        /// Same base type with a different component length.
        pub fn with_len(self, len: u16) -> ClassId {
            if self == Self::Invalid || !(1..=4).contains(&len) {
                return Self::Invalid;
            }
            Self::from_bits((self.bits() & !LEN_MASK) | len)
        }
        pub fn base_bits(self) -> u16 {
            self.bits() & BASE_MASK
        }
    }

    impl Default for ClassId {
        fn default() -> Self {
            Self::Invalid
        }
    }
}

use builtin::ClassId;

/// Resource-table kind stand-in (values mirror `resource.hh`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ResourceTableType {
    #[default]
    None = 0,
    VertexIn,
    VertexOut,
    FragmentOut,
    FragmentIn,
    ResourceTable,
    EntryPoint,
}

/// Flattened member of a class: leaf type, access path, absolute offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberNode {
    pub type_id: String,
    pub path: String,
    pub absolute_offset: i32,
}

/// Container for a class symbol and its metadata. The upstream type derives
/// from `SymbolScope`; scope identity is flattened into fields here.
#[derive(Clone, Debug)]
pub struct SymbolClass {
    pub identifier: String,
    pub original: String,
    pub parent_scope: String,
    pub srt_type: ResourceTableType,
    /// (qualified id as written, resolved base class identifier) pairs.
    pub base_classes: Vec<(String, String)>,
    pub has_template_data: bool,
    pub has_operator_subscript: bool,
    /// -1 when not computed yet.
    pub size: i32,
    /// -1 when not computed yet.
    pub align: i32,
    pub builtin_class: ClassId,
    /// For builtin types, number of components.
    pub comp_len: i8,
    pub is_anonymous: bool,
    pub is_union: bool,
    pub is_enum: bool,
    pub is_std140_compatible: bool,
    pub is_std430_compatible: bool,
    pub is_error: bool,
    /// e.g. image/sampler/string-like opaque types.
    pub is_opaque: bool,
    pub is_crtp: bool,
    pub is_default_initialized: bool,
}

impl Default for SymbolClass {
    fn default() -> Self {
        Self {
            identifier: String::new(),
            original: String::new(),
            parent_scope: String::new(),
            srt_type: ResourceTableType::None,
            base_classes: Vec::new(),
            has_template_data: false,
            has_operator_subscript: false,
            size: -1,
            align: -1,
            builtin_class: ClassId::Invalid,
            comp_len: 0,
            is_anonymous: false,
            is_union: false,
            is_enum: false,
            is_std140_compatible: false,
            is_std430_compatible: false,
            is_error: false,
            is_opaque: false,
            is_crtp: false,
            is_default_initialized: false,
        }
    }
}

impl SymbolClass {
    /// User class from a declaration stand-in. An absent identifier makes the
    /// class anonymous, named `a<count>` after the parent's class count.
    pub fn from_decl(
        parent_scope: &str,
        parent_class_count: usize,
        identifier: Option<&str>,
        suffix: &str,
        is_union: bool,
        is_enum: bool,
    ) -> Self {
        let (name, anonymous) = match identifier {
            Some(id) => (format!("{id}{suffix}"), false),
            None => (format!("a{parent_class_count}"), true),
        };
        Self {
            original: identifier.unwrap_or_default().to_string(),
            identifier: name,
            parent_scope: parent_scope.to_string(),
            is_anonymous: anonymous,
            is_union,
            is_enum,
            ..Self::default()
        }
    }

    /// Builtin class with known size/alignment.
    pub fn builtin(
        parent_scope: &str,
        builtin_id: &str,
        size_in_bytes: i32,
        align_in_bytes: i32,
        builtin_class: ClassId,
    ) -> Self {
        Self {
            identifier: builtin_id.to_string(),
            original: builtin_id.to_string(),
            parent_scope: parent_scope.to_string(),
            size: size_in_bytes,
            align: align_in_bytes,
            builtin_class,
            comp_len: builtin_class.comp_len() as i8,
            ..Self::default()
        }
    }

    pub fn has_inheritance(&self) -> bool {
        !self.base_classes.is_empty()
    }
    pub fn is_srt(&self) -> bool {
        self.srt_type != ResourceTableType::None
    }
    pub fn is_builtin(&self) -> bool {
        self.builtin_class != ClassId::Invalid
    }
    pub fn is_matrix(&self) -> bool {
        self.is_builtin() && self.builtin_class.is_matrix()
    }
}

#[cfg(test)]
mod tests {
    use super::builtin::{class_flag::*, ClassId};
    use super::*;

    #[test]
    fn flag_layout_constants() {
        assert_eq!(LEN_MASK, 0x0007);
        assert_eq!(RANK_MASK, 0x0078);
        assert_eq!(FLAG_NUMERIC, 0x0080);
        assert_eq!(FLAG_INTEGER, 0x0100);
        assert_eq!(MATRIX_MASK, 0x0E00);
        assert_eq!(FLAG_SIGN, 0x1000);
        assert_eq!(CLASS_BOOL, 0);
        assert_eq!(CLASS_FLOAT, (8 << 3) | FLAG_NUMERIC);
        assert_eq!(CLASS_MAT, 9 << 3);
    }

    #[test]
    fn class_id_decoding() {
        assert_eq!(ClassId::Bool.bits(), 1);
        assert_eq!(ClassId::Float3.comp_len(), 3);
        assert_eq!(ClassId::Float3.rank(), 8);
        assert!(ClassId::Int.is_numeric() && ClassId::Int.is_integer() && ClassId::Int.is_signed());
        assert!(ClassId::Uint.is_integer() && !ClassId::Uint.is_signed());
        assert!(!ClassId::Bool.is_numeric());
        assert!(ClassId::Float3x4.is_matrix());
        assert_eq!(ClassId::Float3x4.matrix_cols(), 3);
        assert_eq!(ClassId::Float3x4.comp_len(), 4);
        assert_eq!(ClassId::from_bits(ClassId::Half2.bits()), ClassId::Half2);
        assert_eq!(ClassId::from_bits(0x1234), ClassId::Invalid);
        assert_eq!(ClassId::Float.with_len(4), ClassId::Float4);
        assert_eq!(ClassId::ALL_VALID.len(), 45);
    }

    #[test]
    fn symbol_class_constructors() {
        let anon = SymbolClass::from_decl("root", 3, None, "", true, false);
        assert_eq!(anon.identifier, "a3");
        assert!(anon.is_anonymous && anon.is_union);
        assert_eq!(anon.size, -1);
        let named = SymbolClass::from_decl("root", 0, Some("Foo"), "_inst", false, false);
        assert_eq!(named.identifier, "Foo_inst");
        let b = SymbolClass::builtin("root", "float3", 12, 16, ClassId::Float3);
        assert!(b.is_builtin() && !b.is_matrix() && !b.is_srt() && !b.has_inheritance());
        assert_eq!(b.comp_len, 3);
    }
}

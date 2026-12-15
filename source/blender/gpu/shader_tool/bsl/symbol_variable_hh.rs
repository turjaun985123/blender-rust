//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/symbol_variable.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_variable.hh";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";

/// Source location stand-in (token index + line).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceLocation {
    pub token_index: i32,
    pub line: u32,
}

/// Constexpr value stand-in: component bit patterns + component kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConstexprValue {
    pub values: Vec<u32>,
    pub comp_type: CompType,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompType {
    #[default]
    Int,
    Bool,
    Uint,
    Float,
}
impl ConstexprValue {
    pub fn error(v: i32) -> Self {
        Self { values: vec![v as u32], comp_type: CompType::Int }
    }
    pub fn comp_as_int(&self, i: usize) -> i32 {
        self.values.get(i).copied().unwrap_or(0) as i32
    }
}
pub type ConstexprError = ConstexprValue;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResourceType {
    #[default]
    None,
    UniformBuffer,
    StorageBuffer,
    Sampler,
    Image,
    PushConstant,
    Shared,
}

/// Base of all named code entities.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Symbol {
    /// Mangled identifier (e.g. `A_i` for `i` in `struct A`).
    pub identifier: String,
    /// Unresolved identifier.
    pub original: String,
    pub loc: SourceLocation,
    /// Parent scope index; -1 for none.
    pub parent: i32,
}
impl Symbol {
    pub fn new(identifier: String, original: String,
               loc: SourceLocation, parent: i32) -> Self {
        Self { identifier, original, loc, parent }
    }
}

/// Variable declarations, parameters, or enum values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolVariable {
    pub symbol: Symbol,
    /// Type class identifier (reference in the original).
    pub ty: String,
    pub type_size: i32,
    pub type_align: i32,
    /// Local reference substitution expression (source text stand-in).
    pub reference_value: String,
    /// Runtime array capacity expression.
    pub capacity_value: String,
    /// Resource condition attribute expression.
    pub condition: String,
    /// Member default initializer expression.
    pub default_value: String,
    pub value: ConstexprValue,
    pub res_type: ResourceType,
    pub array_dimensions: i8,
    /// Element count; 0 if not array, -1 if not known at compile time.
    pub array_elements: i32,
    /// Byte offset from scope start, alignment included.
    pub offset: i32,
    /// Bitfield offset/length in bits; 0 otherwise.
    pub bit_offset: i32,
    pub bit_length: i32,
    pub is_bitfield: bool,
    pub is_static: bool,
    pub is_error: bool,
    pub is_constexpr: bool,
    pub is_macro: bool,
    pub is_const: bool,
    pub is_compilation_const: bool,
    pub is_ptr: bool,
    pub is_this: bool,
    /// Parent class identifier, empty in global space.
    pub parent_class_name: String,
}
impl Default for SymbolVariable {
    fn default() -> Self {
        Self {
            symbol: Symbol::default(),
            ty: String::new(),
            type_size: 0,
            type_align: 1,
            reference_value: String::new(),
            capacity_value: String::new(),
            condition: String::new(),
            default_value: String::new(),
            value: ConstexprValue::error(0),
            res_type: ResourceType::None,
            array_dimensions: 0,
            array_elements: 0,
            offset: 0,
            bit_offset: 0,
            bit_length: 0,
            is_bitfield: false,
            is_static: false,
            is_error: false,
            is_constexpr: false,
            is_macro: false,
            is_const: false,
            is_compilation_const: false,
            is_ptr: false,
            is_this: false,
            parent_class_name: String::new(),
        }
    }
}
impl SymbolVariable {
    /// Enum-value constructor: static, named by the enumerator.
    pub fn from_enum_value(parent: i32, ty: &str, name: &str,
                           loc: SourceLocation) -> Self {
        Self {
            symbol: Symbol::new(name.to_string(), name.to_string(), loc, parent),
            ty: ty.to_string(),
            is_static: true,
            ..Default::default()
        }
    }
    /// Token constructor (builtins, swizzles).
    pub fn from_token(parent: i32, ty: &str, name: &str,
                      loc: SourceLocation) -> Self {
        Self {
            symbol: Symbol::new(name.to_string(), name.to_string(), loc, parent),
            ty: ty.to_string(),
            ..Default::default()
        }
    }
    pub fn identifier(&self) -> &str { &self.symbol.identifier }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructors() {
        let v = SymbolVariable::from_enum_value(
            0, "uint", "ENUM_1", SourceLocation::default());
        assert!(v.is_static);
        assert_eq!(v.identifier(), "ENUM_1");
        let v = SymbolVariable::default();
        assert_eq!(v.array_elements, 0);
        assert_eq!(v.value, ConstexprValue::error(0));
    }
}

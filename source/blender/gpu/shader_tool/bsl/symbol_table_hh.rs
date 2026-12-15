//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/symbol_table.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Arenas become index-based `Vec` allocators; cached builtin class
//! pointers become indices into the class arena.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_table.hh";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written";

use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StringPair {
    pub str: String,
    pub str_debug: String,
}

/// Arena allocator: stable indices, like the original's deque arena.
#[derive(Clone, Debug, Default)]
pub struct Allocator<T> {
    arena: Vec<T>,
}
impl<T> Allocator<T> {
    pub fn new() -> Self { Self { arena: Vec::new() } }
    pub fn alloc(&mut self, value: T) -> usize {
        self.arena.push(value);
        self.arena.len() - 1
    }
    pub fn get(&self, index: usize) -> &T { &self.arena[index] }
    pub fn get_mut(&mut self, index: usize) -> &mut T {
        &mut self.arena[index]
    }
    pub fn len(&self) -> usize { self.arena.len() }
    pub fn is_empty(&self) -> bool { self.arena.is_empty() }
    pub fn iter(&self) -> impl Iterator<Item = &T> { self.arena.iter() }
}

#[derive(Clone, Debug, Default)]
pub struct SymbolVariable {
    pub identifier: String,
    pub ty: usize,
    pub is_error: bool,
    pub is_constexpr: bool,
    pub is_compilation_const: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SymbolFunction {
    pub identifier: String,
    pub return_type: usize,
    pub arg_types: Vec<usize>,
    pub is_error: bool,
    pub is_constexpr: bool,
    pub is_builtin: bool,
    pub allow_vector_promotion: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SymbolClass {
    pub identifier: String,
    pub original: String,
    pub size: usize,
    pub align: usize,
    pub comp_len: usize,
    pub builtin_class: u16,
    pub is_error: bool,
    pub is_opaque: bool,
    pub is_enum: bool,
    pub is_std140_compatible: bool,
    pub is_std430_compatible: bool,
    pub variables: HashMap<String, usize>,
    pub functions: HashMap<String, usize>,
    pub operator_subscript: Option<usize>,
    pub has_template_data: bool,
    pub inheritance: Vec<usize>,
}
impl SymbolClass {
    pub fn is_builtin(&self) -> bool { self.builtin_class != 0 }
    pub fn has_inheritance(&self) -> bool { !self.inheritance.is_empty() }
    /// 1-based conversion index through inheritance, 0 if none.
    pub fn get_conversion_index(&self, to: usize) -> i32 {
        self.inheritance.iter().position(|c| *c == to)
            .map(|p| p as i32 + 1).unwrap_or(0)
    }
}
#[derive(Clone, Debug, Default)]
pub struct SymbolScope {
    pub classes: HashMap<String, usize>,
    pub variables: HashMap<String, usize>,
    pub functions: HashMap<String, Vec<usize>>,
    pub scopes: HashMap<String, usize>,
    pub parent: i32,
}
#[derive(Clone, Debug, Default)]
pub struct SymbolTemplate {
    pub identifier: String,
    pub instances: HashMap<String, usize>,
    pub temp_arg_index_in_fn_arg: Vec<i32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct MatchRank {
    pub kind: u8,
    pub conversion_index: u8,
}
impl MatchRank {
    pub const NONE: Self = Self { kind: 0, conversion_index: 0 };
    pub const CONVERSION: Self = Self { kind: 1, conversion_index: 0 };
    pub const PROMOTION: Self = Self { kind: 2, conversion_index: 0 };
    pub const EXACT: Self = Self { kind: 3, conversion_index: 0 };
    pub fn conversion(index: u8) -> Self {
        Self { kind: 1, conversion_index: index }
    }
}

/// Cached builtin class indices (the original's raw pointers).
#[derive(Clone, Copy, Debug, Default)]
pub struct BuiltinClasses {
    pub err: usize,
    pub char_: usize, pub short: usize, pub int: usize,
    pub uchar: usize, pub ushort: usize, pub uint: usize,
    pub half: usize, pub float: usize, pub void: usize, pub str_: usize,
    pub bool_: usize, pub bool32: usize,
    pub char2: usize, pub short2: usize, pub int2: usize,
    pub uchar2: usize, pub ushort2: usize, pub uint2: usize, pub half2: usize,
    pub char3: usize, pub short3: usize, pub int3: usize,
    pub uchar3: usize, pub ushort3: usize, pub uint3: usize, pub half3: usize,
    pub char4: usize, pub short4: usize, pub int4: usize,
    pub uchar4: usize, pub ushort4: usize, pub uint4: usize, pub half4: usize,
    pub float2: usize, pub float3: usize, pub float4: usize,
    pub packed_float2: usize, pub packed_float3: usize, pub packed_float4: usize,
    pub bool2: usize, pub bool3: usize, pub bool4: usize,
    pub float2x2: usize, pub float3x3: usize, pub float4x4: usize,
    pub float2x3: usize, pub float2x4: usize, pub float3x2: usize,
    pub float3x4: usize, pub float4x2: usize, pub float4x3: usize,
}

#[derive(Clone, Debug, Default)]
pub struct SymbolTable {
    pub var_arena: Allocator<SymbolVariable>,
    pub fun_arena: Allocator<SymbolFunction>,
    pub cls_arena: Allocator<SymbolClass>,
    pub scp_arena: Allocator<SymbolScope>,
    pub tmp_cls_arena: Allocator<SymbolTemplate>,
    pub tmp_fun_arena: Allocator<SymbolTemplate>,
    pub err_var: Option<usize>,
    pub err_func: Option<usize>,
    pub cls: BuiltinClasses,
    pub image_formats: HashMap<i32, String>,
    /// Root scope index.
    pub root: usize,
}
impl SymbolTable {
    pub const ERR_SYMBOL: &'static str = "ERROR_SYMBOL";
    pub const SUBSCRIPT_OPERATOR_ID: &'static str = "arr_op_";

    pub fn lookup_class(&self, name: &str) -> usize {
        self.scp_arena.get(self.root).classes
            .get(name).copied().unwrap_or(self.cls.err)
    }
    pub fn class(&self, index: usize) -> &SymbolClass {
        self.cls_arena.get(index)
    }
}

/// Private generation records.
#[derive(Clone, Copy, Debug)]
pub struct BuiltinType {
    pub ty: usize,
    pub base: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct BuiltinOp {
    pub left: usize,
    pub op: u8,
    pub right: usize,
    pub result: usize,
}
#[derive(Clone, Debug)]
pub struct BuiltinFunc {
    pub return_type: usize,
    pub id: String,
    pub arg_types: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arena_and_ranks() {
        let mut arena: Allocator<i32> = Allocator::new();
        assert_eq!(arena.alloc(7), 0);
        assert_eq!(*arena.get(0), 7);
        assert!(MatchRank::EXACT > MatchRank::PROMOTION);
        assert!(MatchRank::PROMOTION > MatchRank::CONVERSION);
        assert_eq!(SymbolTable::ERR_SYMBOL, "ERROR_SYMBOL");
        assert_eq!(SymbolTable::SUBSCRIPT_OPERATOR_ID, "arr_op_");
    }
}

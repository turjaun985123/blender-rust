//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/bsl/type_checker.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/type_checker.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExprFlag(pub u8);
impl ExprFlag {
    pub const NONE: Self = Self(0);
    pub const IS_CONSTANT: Self = Self(1 << 0);
    pub const IS_CONSTEXPR: Self = Self(1 << 1);
    pub fn contains(&self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl std::ops::BitOr for ExprFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for ExprFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

/// Constexpr value stand-in (component bit patterns).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConstexprValue {
    pub values: Vec<u32>,
}
impl ConstexprValue {
    pub fn error(v: i32) -> Self { Self { values: vec![v as u32] } }
    pub fn comp_as_int(&self, i: usize) -> i32 {
        self.values.get(i).copied().unwrap_or(0) as i32
    }
}

/// Variable stand-in for the converting constructor.
#[derive(Clone, Debug, Default)]
pub struct SymbolVariable {
    pub ty: String,
    pub value: ConstexprValue,
    pub array_dimensions: i8,
    pub is_constexpr: bool,
    pub is_const: bool,
    pub is_ptr: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpressionResult {
    /// Result type class identifier.
    pub ty: String,
    /// Value if constexpr.
    pub value: ConstexprValue,
    /// Array dimension of the current temporary.
    pub array_dim: u8,
    pub flags: ExprFlag,
    pub is_temporary: bool,
    pub is_ptr: bool,
}
impl ExpressionResult {
    pub fn from_variable(var: &SymbolVariable) -> Self {
        let mut flags = ExprFlag::NONE;
        if var.is_constexpr { flags = flags | ExprFlag::IS_CONSTEXPR; }
        if var.is_const { flags = flags | ExprFlag::IS_CONSTANT; }
        Self {
            ty: var.ty.clone(),
            value: var.value.clone(),
            array_dim: var.array_dimensions as u8,
            flags,
            is_temporary: false,
            is_ptr: var.is_ptr,
        }
    }
    pub fn from_class(ty: &str, flags: ExprFlag) -> Self {
        Self {
            ty: ty.to_string(),
            value: ConstexprValue::error(0),
            array_dim: 0,
            flags,
            is_temporary: true,
            is_ptr: false,
        }
    }
    pub fn constexpr(ty: &str, value: ConstexprValue, is_temporary: bool) -> Self {
        Self {
            ty: ty.to_string(),
            value,
            array_dim: 0,
            flags: ExprFlag::IS_CONSTEXPR | ExprFlag::IS_CONSTANT,
            is_temporary,
            is_ptr: false,
        }
    }
    pub fn is_constexpr(&self) -> bool {
        self.flags.contains(ExprFlag::IS_CONSTEXPR)
    }
    pub fn is_constant(&self) -> bool {
        self.flags.contains(ExprFlag::IS_CONSTANT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags() {
        let var = SymbolVariable {
            ty: "float".into(),
            is_constexpr: true,
            is_const: true,
            ..Default::default()
        };
        let res = ExpressionResult::from_variable(&var);
        assert!(res.is_constexpr() && res.is_constant());
        assert!(!res.is_temporary);
        let res = ExpressionResult::from_class("int", ExprFlag::NONE);
        assert!(res.is_temporary && !res.is_constexpr());
    }
}

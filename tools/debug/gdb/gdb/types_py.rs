//! Stub `gdb.types` module for type checking: basic-type/field/enum helpers.
//!
//! Converted from upstream Blender `tools/debug/gdb/gdb/types.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/debug/gdb/gdb/types.py";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";


use std::collections::BTreeMap;

/// Minimal type snapshot the helpers operate on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeInfo {
    pub name: Option<String>,
    pub code: String,
    /// Field name -> enum value (for enum types).
    pub fields: Vec<(Option<String>, i64)>,
    /// Underlying basic type name after stripping typedefs/qualifiers.
    pub basic_type: Option<String>,
}

/// `get_basic_type`: strip typedefs and qualifiers to the basic type.
pub fn get_basic_type(ty: &TypeInfo) -> TypeInfo {
    TypeInfo {
        name: ty.basic_type.clone().or_else(|| ty.name.clone()),
        code: ty.code.clone(),
        fields: ty.fields.clone(),
        basic_type: ty.basic_type.clone(),
    }
}

/// `has_field`: whether the (struct/union) type has any fields.
pub fn has_field(ty: &TypeInfo) -> bool {
    !ty.fields.is_empty()
}

/// `make_enum_dict`: enumerator name -> value.
pub fn make_enum_dict(enum_type: &TypeInfo) -> BTreeMap<String, i64> {
    enum_type
        .fields
        .iter()
        .filter_map(|(name, value)| name.clone().map(|n| (n, *value)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers() {
        let ty = TypeInfo {
            name: Some("MyEnum".into()),
            code: "TYPE_CODE_ENUM".into(),
            fields: vec![(Some("A".into()), 0), (Some("B".into()), 2), (None, 3)],
            basic_type: Some("int".into()),
        };
        assert_eq!(get_basic_type(&ty).name.as_deref(), Some("int"));
        assert!(has_field(&ty));
        assert_eq!(make_enum_dict(&ty).len(), 2);
    }
}

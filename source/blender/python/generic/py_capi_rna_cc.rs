//! Python/RNA utilities: enum conversion not part of the `bpy_rna` API.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/py_capi_rna.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumPropertyItem { pub identifier: String, pub value: i32 }
impl EnumPropertyItem {
    pub fn new(identifier: &str, value: i32) -> Self {
        Self { identifier: identifier.to_string(), value }
    }
}

/// All identifiers as one comma-separated, quoted string for error
/// messages. Category items (empty identifier) are skipped, including a
/// leading one.
pub fn enum_repr(items: &[EnumPropertyItem]) -> String {
    items.iter().filter(|i| !i.identifier.is_empty())
        .map(|i| format!("'{}'", i.identifier))
        .collect::<Vec<_>>().join(", ")
}
/// `RNA_enum_value_from_id` with a `ValueError` on failure.
pub fn enum_value_from_id(items: &[EnumPropertyItem], identifier: &str,
                          error_prefix: &str) -> Result<i32, String> {
    items.iter().find(|i| i.identifier == identifier).map(|i| i.value)
        .ok_or_else(|| format!("{error_prefix}: '{:.200}' not found in ({})",
                               identifier, enum_repr(items)))
}
/// A set member as modelled here: string or a non-string type name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetMember { Str(String), Other(String) }
fn member_id<'a>(m: &'a SetMember, error_prefix: &str) -> Result<&'a str, String> {
    match m {
        SetMember::Str(s) => Ok(s),
        SetMember::Other(t) =>
            Err(format!("{error_prefix:.200} expected a string, not {t:.200}")),
    }
}
/// Map a set of identifiers to a bitmap. `type_convert_sign` remaps
/// signed values to the unsigned range for 1- and 2-byte types, so the
/// full range of a signed char/short is usable.
pub fn enum_bitmap_from_set(items: &[EnumPropertyItem], value: &[SetMember],
                            type_size: i32, type_convert_sign: bool,
                            bitmap_size: usize, error_prefix: &str)
    -> Result<Vec<bool>, String>
{
    let mut bitmap = vec![false; bitmap_size];
    for member in value {
        let ret = enum_value_from_id(items, member_id(member, error_prefix)?,
                                     error_prefix)?;
        let index = if type_convert_sign {
            match type_size {
                2 => (ret as i16) as u16 as usize,
                1 => (ret as i8) as u8 as usize,
                _ => panic!("type_convert_sign with unsupported type size"),
            }
        } else { ret as usize };
        assert!(index < bitmap_size);
        bitmap[index] = true;
    }
    Ok(bitmap)
}
/// OR together the values of a set of identifiers. Caller must have
/// checked the value really is a set.
pub fn enum_bitfield_from_set(items: &[EnumPropertyItem], value: &[SetMember],
                              error_prefix: &str) -> Result<i32, String> {
    let mut flag = 0;
    for member in value {
        flag |= enum_value_from_id(items, member_id(member, error_prefix)?,
                                   error_prefix)?;
    }
    Ok(flag)
}
/// Identifiers whose bits are present in `value`. Multi-bit items match
/// only when all their bits are set (RNA bitflag identifier rules).
pub fn enum_bitfield_as_set(items: &[EnumPropertyItem], value: i32) -> Vec<String> {
    items.iter()
        .filter(|i| !i.identifier.is_empty() && i.value != 0
                     && (value & i.value) == i.value)
        .map(|i| i.identifier.clone()).collect()
}
/// Parse state for the `O&` helpers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EnumPropertyParse {
    pub value_orig: Option<String>,
    pub value: i32,
    pub is_set: bool,
}
/// `O&` converter: a single enum identifier string. Returns 1/0 upstream.
pub fn enum_value_parse_string(items: &[EnumPropertyItem],
                               input: &SetMember,
                               parse: &mut EnumPropertyParse) -> Result<(), String> {
    let identifier = match input {
        SetMember::Str(s) => s,
        SetMember::Other(t) =>
            return Err(format!("expected a string enum, not {t:.200}")),
    };
    parse.value = enum_value_from_id(items, identifier, "enum identifier")?;
    parse.value_orig = Some(identifier.clone());
    parse.is_set = true;
    Ok(())
}
/// `O&` converter: a set of enum identifier strings.
pub fn enum_bitfield_parse_set(items: &[EnumPropertyItem],
                               input: Option<&[SetMember]>, type_name: &str,
                               parse: &mut EnumPropertyParse) -> Result<(), String> {
    let set = input.ok_or_else(|| format!("expected a set, not {type_name:.200}"))?;
    parse.value = enum_bitfield_from_set(items, set, "enum identifier set")?;
    parse.value_orig = Some(format!("{set:?}"));
    parse.is_set = true;
    Ok(())
}
#[cfg(test)]
mod tests { use super::*;
    fn items() -> Vec<EnumPropertyItem> {
        vec![EnumPropertyItem::new("", 0), EnumPropertyItem::new("A", 1),
             EnumPropertyItem::new("B", 2), EnumPropertyItem::new("C", -1)]
    }
    #[test] fn repr_and_lookup() {
        assert_eq!(enum_repr(&items()), "'A', 'B', 'C'");
        assert_eq!(enum_value_from_id(&items(), "B", "x"), Ok(2));
        assert_eq!(enum_value_from_id(&items(), "Z", "x").unwrap_err(),
                   "x: 'Z' not found in ('A', 'B', 'C')");
    }
    #[test] fn bitmap_and_bitfield() {
        let set = [SetMember::Str("A".into()), SetMember::Str("C".into())];
        let bm = enum_bitmap_from_set(&items(), &set, 1, true, 256, "x").unwrap();
        assert!(bm[1] && bm[255] && !bm[2]);
        assert_eq!(enum_bitfield_from_set(&items()[..3], &set[..1], "x"), Ok(1));
        assert_eq!(enum_bitfield_as_set(&items()[..3], 3), vec!["A", "B"]);
        let bad = [SetMember::Other("int".into())];
        assert!(enum_bitfield_from_set(&items(), &bad, "x").is_err());
    }
    #[test] fn parse_helpers() {
        let mut p = EnumPropertyParse::default();
        enum_value_parse_string(&items(), &SetMember::Str("B".into()), &mut p).unwrap();
        assert!(p.is_set && p.value == 2);
        assert!(enum_value_parse_string(&items(),
            &SetMember::Other("int".into()), &mut p).is_err());
        let mut q = EnumPropertyParse::default();
        assert!(enum_bitfield_parse_set(&items(), None, "list", &mut q).is_err());
    }
}

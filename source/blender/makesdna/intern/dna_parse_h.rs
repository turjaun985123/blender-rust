//! Rust port of upstream `source/blender/makesdna/intern/dna_parse.h`.
//!
//! Declarations for the DNA header parser used by the `makesdna` tool:
//! the parsed-struct/enum records plus the three entry points. The
//! implementations live in the `dna_parse.cc` port; this file is
//! self-contained, so the entry points are expressed as a trait that an
//! implementation (or a test double) can provide.

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/dna_parse.h";
pub const ORIGINAL_LINES: usize = 57;
pub const STATUS: &str = "written";

/// One member of a parsed DNA struct.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedMember {
    /// Single-identifier type name, e.g. `int`, `float`, `Material`.
    pub type_name: String,
    /// Canonical full member name, e.g. `*var`, `arr[4]`, `(*func)()`.
    pub member_name: String,
    /// Member name as written in the C++ source, before renames.
    pub alias_member_name: String,
    /// Required alignment in bytes; 0 means no override.
    pub alignment: i32,
}

impl ParsedMember {
    pub fn new(type_name: impl Into<String>, member_name: impl Into<String>) -> Self {
        Self {
            type_name: type_name.into(),
            member_name: member_name.into(),
            alias_member_name: String::new(),
            alignment: 0,
        }
    }
}

/// One parsed DNA struct definition.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedStruct {
    /// Struct type name (rewritten to the blend-file name by renames).
    pub type_name: String,
    /// Struct name as written in the C++ source, before renames.
    pub alias_type_name: String,
    pub members: Vec<ParsedMember>,
}

impl ParsedStruct {
    pub fn new(type_name: impl Into<String>) -> Self {
        Self {
            type_name: type_name.into(),
            alias_type_name: String::new(),
            members: Vec::new(),
        }
    }
}

/// One parsed DNA enum declaration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedEnum {
    pub type_name: String,
    /// Underlying integer type, e.g. `int8_t`; empty when not declared.
    pub underlying_type: String,
}

impl ParsedEnum {
    pub fn new(type_name: impl Into<String>, underlying_type: impl Into<String>) -> Self {
        Self {
            type_name: type_name.into(),
            underlying_type: underlying_type.into(),
        }
    }
}

/// The three free functions declared by the header.
///
/// Upstream signatures (for reference):
/// - `default_dna_header_filenames() -> Span<const char *>`
/// - `parse_dna_headers(base_directory, &mut structs, &mut enums, include_files) -> bool`
/// - `substitute_cpp_types(&mut structs, enums, for_rna) -> bool`
pub trait DnaParseApi {
    /// List of all DNA header filenames.
    fn default_dna_header_filenames(&self) -> &'static [&'static str];

    /// Extract structs, their members, and enums from DNA headers.
    /// `base_directory` is prepended verbatim to each include filename.
    /// Returns false on the first unreadable or unparseable header.
    fn parse_dna_headers(
        &self,
        base_directory: &str,
        structs: &mut Vec<ParsedStruct>,
        enums: &mut Vec<ParsedEnum>,
        include_files: &[&str],
    ) -> bool;

    /// Convert C++ types to plain C types understood by DNA.
    /// Returns false when a member uses an enum without an explicit
    /// underlying type.
    fn substitute_cpp_types(
        &self,
        structs: &mut [ParsedStruct],
        enums: &[ParsedEnum],
        for_rna: bool,
    ) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_defaults_match_upstream() {
        let member = ParsedMember::default();
        assert_eq!(member.type_name, "");
        assert_eq!(member.member_name, "");
        assert_eq!(member.alias_member_name, "");
        // Upstream default member initializer: `int alignment = 0`.
        assert_eq!(member.alignment, 0);
    }

    #[test]
    fn constructors_leave_alias_and_alignment_unset() {
        let member = ParsedMember::new("float", "co[3]");
        assert_eq!(member.type_name, "float");
        assert_eq!(member.member_name, "co[3]");
        assert!(member.alias_member_name.is_empty());
        assert_eq!(member.alignment, 0);

        let parsed = ParsedStruct::new("Mesh");
        assert_eq!(parsed.type_name, "Mesh");
        assert!(parsed.alias_type_name.is_empty());
        assert!(parsed.members.is_empty());

        let parsed_enum = ParsedEnum::new("TestEnum8", "int8_t");
        assert_eq!(parsed_enum.type_name, "TestEnum8");
        assert_eq!(parsed_enum.underlying_type, "int8_t");
    }
}

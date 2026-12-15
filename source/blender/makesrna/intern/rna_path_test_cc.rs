//! Tests for parsed RNA paths and path-rename key generation.
//!
//! The parser under test is duplicated locally so this file is
//! self-contained; the cases cover members, indices, keys, multi-item
//! paths, equality, ordering and rename/infix generation.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_path_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 267;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------------
// Port of the upstream gtest suite for parsed RNA paths and path-rename
// key generation. The parser under test is duplicated locally (the
// conversion is self-contained per file); the test cases mirror the
// upstream ones, including the sorting table.
// ---------------------------------------------------------------------------

use std::cmp::Ordering;

/// Parsed path items (`blender::rna_path::Item`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PathItem {
    Member(String),
    LookupIndex(i64),
    LookupKey(String),
}

impl PathItem {
    fn variant_index(&self) -> usize {
        match self {
            PathItem::Member(_) => 0,
            PathItem::LookupIndex(_) => 1,
            PathItem::LookupKey(_) => 2,
        }
    }
}

pub fn str_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

pub fn str_unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn path_token(path: &str) -> Option<(String, &str)> {
    let end = path.find(['.', '[']).unwrap_or(path.len());
    if end == 0 {
        return None;
    }
    let rest = &path[end..];
    Some((path[..end].to_string(), rest.strip_prefix('.').unwrap_or(rest)))
}

fn path_token_in_brackets(path: &str) -> Option<(String, bool, &str)> {
    let rest = path.strip_prefix('[')?;
    if let Some(quoted) = rest.strip_prefix('"') {
        let bytes = quoted.as_bytes();
        let mut i = 0;
        let mut end = None;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'"' => {
                    end = Some(i);
                    break;
                }
                _ => i += 1,
            }
        }
        let end = end?;
        let after = quoted[end + 1..].strip_prefix(']')?;
        Some((str_unescape(&quoted[..end]), true, after.strip_prefix('.').unwrap_or(after)))
    } else {
        let end = rest.find(']')?;
        if end == 0 {
            return None;
        }
        let after = &rest[end + 1..];
        Some((rest[..end].to_string(), false, after.strip_prefix('.').unwrap_or(after)))
    }
}

/// A parsed RNA path (`ParsedRNAPath`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedRnaPath {
    pub items: Vec<PathItem>,
}

impl ParsedRnaPath {
    pub fn from_string(path: &str) -> Option<ParsedRnaPath> {
        if path.is_empty() {
            return None;
        }
        let mut items = Vec::new();
        let mut current = path;
        while !current.is_empty() {
            if current.starts_with('[') {
                let (token, quoted, rest) = path_token_in_brackets(current)?;
                if quoted {
                    items.push(PathItem::LookupKey(token));
                } else {
                    let index: i64 = token.parse().ok()?;
                    if index == 0 && token != "0" {
                        return None;
                    }
                    items.push(PathItem::LookupIndex(index));
                }
                current = rest;
            } else {
                let (token, rest) = path_token(current)?;
                items.push(PathItem::Member(token));
                current = rest;
            }
        }
        Some(ParsedRnaPath { items })
    }

    pub fn to_string(&self) -> String {
        let mut result = String::new();
        for item in &self.items {
            match item {
                PathItem::Member(name) => {
                    if !result.is_empty() {
                        result.push('.');
                    }
                    result.push_str(name);
                }
                PathItem::LookupIndex(index) => result.push_str(&format!("[{index}]")),
                PathItem::LookupKey(key) => {
                    result.push_str(&format!("[\"{}\"]", str_escape(key)))
                }
            }
        }
        result
    }
}

impl Ord for ParsedRnaPath {
    fn cmp(&self, other: &Self) -> Ordering {
        for (left, right) in self.items.iter().zip(other.items.iter()) {
            if left == right {
                continue;
            }
            if left.variant_index() != right.variant_index() {
                return left.variant_index().cmp(&right.variant_index());
            }
            return match (left, right) {
                (PathItem::Member(a), PathItem::Member(b)) => a.cmp(b),
                (PathItem::LookupIndex(a), PathItem::LookupIndex(b)) => a.cmp(b),
                (PathItem::LookupKey(a), PathItem::LookupKey(b)) => a.cmp(b),
                _ => Ordering::Equal,
            };
        }
        self.items.len().cmp(&other.items.len())
    }
}

impl PartialOrd for ParsedRnaPath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `RNA_path_name_to_infix`.
pub fn path_name_to_infix(name: &str) -> String {
    format!("[\"{}\"]", str_escape(name))
}

/// `RNA_path_number_to_infix`.
pub fn path_number_to_infix(number: i32) -> String {
    format!("[{number}]")
}

/// `RNA_generate_keys_for_path_rename`.
pub fn generate_keys_for_path_rename(
    old_infix: &str,
    new_infix: &str,
    old_subscript: i32,
    new_subscript: i32,
    infix_is_name: bool,
) -> (String, String) {
    if !old_infix.is_empty() && !new_infix.is_empty() {
        if infix_is_name {
            (path_name_to_infix(old_infix), path_name_to_infix(new_infix))
        } else {
            (old_infix.to_string(), new_infix.to_string())
        }
    } else {
        (path_number_to_infix(old_subscript), path_number_to_infix(new_subscript))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expect_member_item(item: &PathItem, expected: &str) {
        assert_eq!(item, &PathItem::Member(expected.to_string()));
    }
    fn expect_lookup_index_item(item: &PathItem, expected: i64) {
        assert_eq!(item, &PathItem::LookupIndex(expected));
    }
    fn expect_lookup_key_item(item: &PathItem, expected: &str) {
        assert_eq!(item, &PathItem::LookupKey(expected.to_string()));
    }
    fn parse(path: &str) -> ParsedRnaPath {
        ParsedRnaPath::from_string(path).unwrap()
    }

    #[test]
    fn parse_empty() {
        assert!(ParsedRnaPath::from_string("").is_none());
    }

    #[test]
    fn parse_just_member() {
        let path = parse("foo");
        assert_eq!(path.to_string(), "foo");
        assert_eq!(path.items.len(), 1);
        expect_member_item(&path.items[0], "foo");
    }

    #[test]
    fn parse_just_index() {
        let path = parse("[42]");
        assert_eq!(path.to_string(), "[42]");
        assert_eq!(path.items.len(), 1);
        expect_lookup_index_item(&path.items[0], 42);
    }

    #[test]
    fn parse_just_key() {
        let path = parse("[\"foo\"]");
        assert_eq!(path.to_string(), "[\"foo\"]");
        assert_eq!(path.items.len(), 1);
        expect_lookup_key_item(&path.items[0], "foo");
    }

    #[test]
    fn parse_multi() {
        let path = parse("foo[42].bar.bar2[\"b\\\"az\"]");
        assert_eq!(path.to_string(), "foo[42].bar.bar2[\"b\\\"az\"]");
        assert_eq!(path.items.len(), 5);
        expect_member_item(&path.items[0], "foo");
        expect_lookup_index_item(&path.items[1], 42);
        expect_member_item(&path.items[2], "bar");
        expect_member_item(&path.items[3], "bar2");
        expect_lookup_key_item(&path.items[4], "b\"az");
    }

    #[test]
    fn operator_eq_ne() {
        let empty = ParsedRnaPath::default();
        let p_b_bone = parse("pose.bones[\"bone\"]");
        let p_b_bone_2 = parse("pose.bones[\"bone\"]");
        let p_b_bone_loc_0 = parse("pose.bones[\"bone\"].location[0]");
        assert_eq!(empty, ParsedRnaPath::default());
        assert_eq!(p_b_bone, p_b_bone);
        assert_eq!(p_b_bone, p_b_bone_2);
        assert_ne!(p_b_bone, p_b_bone_loc_0);
    }

    #[test]
    fn operator_lt() {
        let empty = ParsedRnaPath::default();
        let location = parse("location");
        let rotation_euler = parse("rotation_euler");
        let p_b_bone = parse("pose.bones[\"bone\"]");
        let p_b_bone_loc_0 = parse("pose.bones[\"bone\"].location[0]");
        let p_b_root_loc_0 = parse("pose.bones[\"root\"].location[0]");
        let p_b_root_loc_1 = parse("pose.bones[\"root\"].location[1]");
        let p_b_root_mod_0 = parse("pose.bones[\"root\"].modifiers[0].influence");
        let p_b_root_mod_1 = parse("pose.bones[\"root\"].modifiers[1].influence");
        assert!(!(empty < empty));
        assert!(empty < p_b_bone);
        assert!(empty < p_b_root_mod_1);
        assert!(p_b_bone < p_b_bone_loc_0);
        assert!(location < rotation_euler);
        assert!(p_b_bone_loc_0 < p_b_root_loc_0);
        assert!(p_b_root_loc_0 < p_b_root_loc_1);
        assert!(p_b_root_mod_0 < p_b_root_mod_1);

        // Properties of the same struct sort together.
        let mut parsed_paths = vec![
            parse("bones[\"Zirconium\"].modifiers[0].influence"),
            parse("location"),
            parse("bones[\"Calcium\"].location"),
            parse("zbuffer"),
            parse("bones[\"Calcium\"]"),
            parse("bones[\"Zirconium\"]"),
            parse("constraints[\"LockDown\"]"),
            parse("bones[\"Zirconium\"].rotation"),
            parse("bones[\"Zirconium\"].location"),
            parse("bones[\"Calcium\"].modifiers[0].influence"),
            parse("bones[\"Calcium\"].modifiers[1].influence"),
        ];
        let expected_paths = vec![
            parse("bones[\"Calcium\"]"),
            parse("bones[\"Calcium\"].location"),
            parse("bones[\"Calcium\"].modifiers[0].influence"),
            parse("bones[\"Calcium\"].modifiers[1].influence"),
            parse("bones[\"Zirconium\"]"),
            parse("bones[\"Zirconium\"].location"),
            parse("bones[\"Zirconium\"].modifiers[0].influence"),
            parse("bones[\"Zirconium\"].rotation"),
            parse("constraints[\"LockDown\"]"),
            parse("location"),
            parse("zbuffer"),
        ];
        parsed_paths.sort();
        assert_eq!(parsed_paths.len(), expected_paths.len());
        for (actual, expected) in parsed_paths.iter().zip(expected_paths.iter()) {
            assert_eq!(actual.to_string(), expected.to_string());
        }
    }

    #[test]
    fn generate_keys_for_path_rename_cases() {
        // Simple infix replacement; subscripts ignored.
        assert_eq!(
            generate_keys_for_path_rename("old_name", "new_name", 1, 2, false),
            ("old_name".to_string(), "new_name".to_string())
        );
        // Simple name replacement; subscripts ignored.
        assert_eq!(
            generate_keys_for_path_rename("old_name", "new_name", 1, 2, true),
            ("[\"old_name\"]".to_string(), "[\"new_name\"]".to_string())
        );
        // Escaped name replacement.
        assert_eq!(
            generate_keys_for_path_rename("bone \"jaw\"", "\"jaw\" bone", 1, 2, true),
            ("[\"bone \\\"jaw\\\"\"]".to_string(), "[\"\\\"jaw\\\" bone\"]".to_string())
        );
        // Subscript replacement, not a name.
        assert_eq!(
            generate_keys_for_path_rename("", "", 327, 47, false),
            ("[327]".to_string(), "[47]".to_string())
        );
        // Subscript replacement, negative.
        assert_eq!(
            generate_keys_for_path_rename("", "", -1, 2, false),
            ("[-1]".to_string(), "[2]".to_string())
        );
        // Subscript replacement, marked as name.
        assert_eq!(
            generate_keys_for_path_rename("", "", 327, 47, true),
            ("[327]".to_string(), "[47]".to_string())
        );
    }

    #[test]
    fn path_name_to_infix_cases() {
        assert_eq!(path_name_to_infix("simple"), "[\"simple\"]");
        assert_eq!(path_name_to_infix("\"quotes\""), "[\"\\\"quotes\\\"\"]");
    }

    #[test]
    fn path_number_to_infix_cases() {
        assert_eq!(path_number_to_infix(1), "[1]");
        assert_eq!(path_number_to_infix(-1), "[-1]");
    }
}

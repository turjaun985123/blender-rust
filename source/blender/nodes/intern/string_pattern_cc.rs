//! Rust port of `source/blender/nodes/intern/string_pattern.cc`: exact / single-wildcard string patterns.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/string_pattern.cc";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StringPatternMode { Exact = 0, Wildcard = 1 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32, pub identifier: &'static str, pub icon: i32,
    pub name: &'static str, pub description: &'static str,
}
pub const STRING_PATTERN_MODE_ITEMS: &[EnumPropertyItem] = &[
    EnumPropertyItem { value: 0, identifier: "EXACT", icon: 0, name: "Exact",
        description: "Remove the one attribute with the given name" },
    EnumPropertyItem { value: 1, identifier: "WILDCARD", icon: 0, name: "Wildcard",
        description: "Remove all attributes that match the pattern which is allowed to contain a single wildcard (*)" },
];

#[derive(Clone, Debug, PartialEq, Eq)]
enum PatternVariant {
    Exact(String),
    Wildcard { prefix: String, suffix: String },
}

/// A string predicate: either an exact name or a prefix/suffix pair split by
/// the single allowed `*`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringPattern { full_pattern: String, variant: PatternVariant }

impl StringPattern {
    /// Build from a mode and pattern text; on failure returns the error message
    /// upstream stores in its out-parameter.
    pub fn from_str(mode: StringPatternMode, pattern: &str) -> Result<Self, String> {
        match mode {
            StringPatternMode::Exact => Ok(Self {
                full_pattern: pattern.to_string(),
                variant: PatternVariant::Exact(pattern.to_string()) }),
            StringPatternMode::Wildcard => {
                let wildcard_count = pattern.bytes().filter(|b| *b == b'*').count();
                if wildcard_count == 0 {
                    return Ok(Self { full_pattern: pattern.to_string(),
                        variant: PatternVariant::Exact(pattern.to_string()) });
                }
                if wildcard_count >= 2 {
                    return Err("Only one * is supported in the pattern".to_string());
                }
                let index = pattern.find('*').expect("one wildcard checked above");
                Ok(Self { full_pattern: pattern.to_string(),
                    variant: PatternVariant::Wildcard {
                        prefix: pattern[..index].to_string(),
                        suffix: pattern[index + 1..].to_string() } })
            }
        }
    }
    pub fn match_query(&self, query: &str) -> bool {
        match &self.variant {
            PatternVariant::Exact(p) => p == query,
            PatternVariant::Wildcard { prefix, suffix } =>
                query.starts_with(prefix.as_str()) && query.ends_with(suffix.as_str()),
        }
    }
    pub fn exact_pattern(&self) -> Option<&str> {
        match &self.variant { PatternVariant::Exact(p) => Some(p), _ => None }
    }
    pub fn full_pattern(&self) -> &str { &self.full_pattern }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_and_wildcard() {
        let p = StringPattern::from_str(StringPatternMode::Wildcard, "col_*_x").unwrap();
        assert!(p.match_query("col_a_x"));
        assert!(!p.match_query("col_a_y"));
        assert_eq!(p.exact_pattern(), None);
        let e = StringPattern::from_str(StringPatternMode::Wildcard, "plain").unwrap();
        assert_eq!(e.exact_pattern(), Some("plain"));
        assert!(StringPattern::from_str(StringPatternMode::Wildcard, "a*b*c").is_err());
        let x = StringPattern::from_str(StringPatternMode::Exact, "a*b").unwrap();
        assert!(x.match_query("a*b"));
    }
}

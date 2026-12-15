//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_anonymous_attribute_id.hh` (commit 7d892b4e).
//! Anonymous attribute name detection (`.a_` prefix) and its filter.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_anonymous_attribute_id.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

/// Result of an attribute filter (duplicated from BKE_attribute_filter.hh
/// so this file is self-contained).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeFilterResult { Process, AllowSkip }

/// Attribute filter interface (duplicated minimal form).
pub trait AttributeFilter {
    fn filter(&self, name: &str) -> AttributeFilterResult;
}

/// True when `name` has the `.a_` prefix marking an anonymous attribute:
/// internally used, never exposed to the user. Generate such names with
/// `hash_to_anonymous_attribute_name`.
pub fn attribute_name_is_anonymous(name: &str) -> bool {
    name.starts_with(".a_")
}

/// Filter that processes every attribute except anonymous ones, which
/// may be skipped.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessAllAttributeExceptAnonymous;

impl AttributeFilter for ProcessAllAttributeExceptAnonymous {
    fn filter(&self, name: &str) -> AttributeFilterResult {
        if attribute_name_is_anonymous(name) {
            AttributeFilterResult::AllowSkip
        } else {
            AttributeFilterResult::Process
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anonymous_prefix() {
        assert!(attribute_name_is_anonymous(".a_0123abcd"));
        assert!(!attribute_name_is_anonymous("position"));
        assert!(!attribute_name_is_anonymous(".a"));
        let f = ProcessAllAttributeExceptAnonymous;
        assert_eq!(f.filter(".a_x"), AttributeFilterResult::AllowSkip);
        assert_eq!(f.filter("uv"), AttributeFilterResult::Process);
    }
}

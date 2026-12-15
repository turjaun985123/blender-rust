//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_filter.hh` (commit 7d892b4e).
//! Attribute filter interface: process or allow skipping by name.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_filter.hh";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Whether an attribute should be processed by an algorithm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeFilterResult {
    /// The algorithm is allowed to skip processing the attribute.
    AllowSkip,
    /// The attribute should be processed/propagated if at all possible.
    Process,
}
/// Filter deciding per attribute name. Default: process everything.
pub trait AttributeFilter {
    fn filter(&self, _name: &str) -> AttributeFilterResult { AttributeFilterResult::Process }
    /// Utility simplifying the skip check.
    fn allow_skip(&self, name: &str) -> bool {
        self.filter(name) == AttributeFilterResult::AllowSkip
    }
}
/// The default filter: processes all attributes.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultAttributeFilter;
impl AttributeFilter for DefaultAttributeFilter {}
pub fn default_filter() -> DefaultAttributeFilter { DefaultAttributeFilter }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_processes_all() {
        assert_eq!(default_filter().filter("anything"), AttributeFilterResult::Process);
        assert!(!default_filter().allow_skip(".a_x"));
    }
}

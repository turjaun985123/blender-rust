//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_filters.hh` (commit 7d892b4e).
//! Attribute filters built from closures and skip sets.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_filters.hh";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written";

use std::collections::HashSet;
/// Filter result (duplicated from BKE_attribute_filter.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeFilterResult { AllowSkip, Process }
/// Filter interface (duplicated minimal form).
pub trait AttributeFilter {
    fn filter(&self, name: &str) -> AttributeFilterResult;
    fn allow_skip(&self, name: &str) -> bool { self.filter(name) == AttributeFilterResult::AllowSkip }
}
/// Filter wrapping a closure `Fn(&str) -> AttributeFilterResult`.
#[derive(Clone, Copy, Debug)]
pub struct AttributeFilterFromFunc<F: Fn(&str) -> AttributeFilterResult> { pub func: F }
impl<F: Fn(&str) -> AttributeFilterResult> AttributeFilterFromFunc<F> {
    pub fn new(func: F) -> Self { Self { func } }
}
impl<F: Fn(&str) -> AttributeFilterResult> AttributeFilter for AttributeFilterFromFunc<F> {
    fn filter(&self, name: &str) -> AttributeFilterResult { (self.func)(name) }
}
/// Wrap `filter`, additionally skipping names in `skip` (slice form).
pub fn attribute_filter_with_skip_ref<'a, F: AttributeFilter>(
    filter: &'a F, skip: &'a [&'a str],
) -> AttributeFilterFromFunc<impl Fn(&str) -> AttributeFilterResult + 'a> {
    AttributeFilterFromFunc::new(move |name| {
        if skip.contains(&name) { AttributeFilterResult::AllowSkip } else { filter.filter(name) }
    })
}
/// Wrap `filter`, additionally skipping names in `skip` (set form).
pub fn attribute_filter_with_skip_set<'a, F: AttributeFilter>(
    filter: &'a F, skip: &'a HashSet<String>,
) -> AttributeFilterFromFunc<impl Fn(&str) -> AttributeFilterResult + 'a> {
    AttributeFilterFromFunc::new(move |name| {
        if skip.contains(name) { AttributeFilterResult::AllowSkip } else { filter.filter(name) }
    })
}
/// Filter that processes everything except `skip` (slice form).
pub fn attribute_filter_from_skip_ref<'a>(
    skip: &'a [&'a str],
) -> AttributeFilterFromFunc<impl Fn(&str) -> AttributeFilterResult + 'a> {
    AttributeFilterFromFunc::new(move |name| {
        if skip.contains(&name) { AttributeFilterResult::AllowSkip } else { AttributeFilterResult::Process }
    })
}
/// Filter that processes everything except `skip` (set form).
pub fn attribute_filter_from_skip_set<'a>(
    skip: &'a HashSet<String>,
) -> AttributeFilterFromFunc<impl Fn(&str) -> AttributeFilterResult + 'a> {
    AttributeFilterFromFunc::new(move |name| {
        if skip.contains(name) { AttributeFilterResult::AllowSkip } else { AttributeFilterResult::Process }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skip_filters() {
        let f = attribute_filter_from_skip_ref(&["uv"]);
        assert!(f.allow_skip("uv"));
        assert!(!f.allow_skip("position"));
        let set: HashSet<String> = ["id".to_string()].into_iter().collect();
        let g = attribute_filter_with_skip_set(&f, &set);
        assert!(g.allow_skip("id") && g.allow_skip("uv") && !g.allow_skip("x"));
    }
}

//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_text_suggestions.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Autocomplete suggestion list for the text editor.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_text_suggestions.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";


#[derive(Clone, Debug, Default)]
pub struct SuggItem { pub kind: i8, pub name: String }
#[derive(Clone, Debug, Default)]
pub struct SuggList {
    pub items: Vec<SuggItem>, pub first_match: Option<usize>,
    pub last_match: Option<usize>, pub selected: Option<usize>, pub top: i32,
}
impl SuggList {
    pub fn add(&mut self, name: &str, kind: i8) {
        self.items.push(SuggItem { kind, name: name.into() });
    }
    pub fn clear(&mut self) { *self = Self::default(); }
    /// Mark items starting with `prefix` as the match range, select first.
    pub fn prefix(&mut self, prefix: &str) {
        let matches: Vec<usize> = self.items.iter().enumerate()
            .filter(|(_, i)| i.name.starts_with(prefix)).map(|(i, _)| i).collect();
        self.first_match = matches.first().copied();
        self.last_match = matches.last().copied();
        self.selected = self.first_match;
    }
    pub fn first(&self) -> Option<&SuggItem> { self.first_match.map(|i| &self.items[i]) }
    pub fn last(&self) -> Option<&SuggItem> { self.last_match.map(|i| &self.items[i]) }
    pub fn select(&mut self, index: usize) {
        if index < self.items.len() { self.selected = Some(index); }
    }
    pub fn selected_item(&self) -> Option<&SuggItem> { self.selected.map(|i| &self.items[i]) }
    pub fn select_next(&mut self) {
        if let (Some(sel), Some(last)) = (self.selected, self.last_match) {
            let mut next = sel + 1;
            while next <= last && self.items[next].name.is_empty() { next += 1; }
            if next <= last { self.selected = Some(next); }
        }
    }
}
#[derive(Default)]
pub struct TextTools { pub active_text: Option<String>, pub suggestions: SuggList }
impl TextTools {
    pub fn set_active(&mut self, text_name: &str) { self.active_text = Some(text_name.into()); }
    pub fn clear_active(&mut self) { self.active_text = None; }
    pub fn is_active(&self, text_name: &str) -> bool {
        self.active_text.as_deref() == Some(text_name)
    }
    pub fn free(&mut self) { *self = Self::default(); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn prefix_matching() {
        let mut s = SuggList::default();
        s.add("bpy.ops", 0); s.add("bpy.data", 0); s.add("math", 0);
        s.prefix("bpy.");
        assert_eq!(s.first().unwrap().name, "bpy.ops");
        assert_eq!(s.last().unwrap().name, "bpy.data");
        assert_eq!(s.selected_item().unwrap().name, "bpy.ops");
    }
}

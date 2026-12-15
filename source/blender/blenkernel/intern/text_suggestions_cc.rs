//! Text-editor autocomplete suggestions: a case-insensitively sorted
//! list of names with a prefix-match window and a selected entry.
//! The original keeps this in file-static globals tied to one active
//! Text block; here it is an owned struct with the same semantics.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/text_suggestions.cc";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuggItem {
    pub name: String,
    /// Caller-defined category tag (original `char type`).
    pub kind: u8,
}

/// Case-insensitive compare of `a` against the first `len` bytes of
/// `b`, mirroring BLI_strncasecmp(name, item, len) usage where the
/// length is the new name's length: an existing longer name with the
/// new name as prefix compares equal, so the new item goes after it.
fn strncasecmp(a: &str, b: &str, len: usize) -> std::cmp::Ordering {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    for i in 0..len {
        let ca = a_bytes.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        let cb = b_bytes.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        match ca.cmp(&cb) {
            std::cmp::Ordering::Equal => {
                if ca == 0 {
                    break;
                }
            }
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

#[derive(Clone, Debug, Default)]
pub struct TextTools {
    /// Identity of the active Text block (original stores a pointer).
    active_text: Option<usize>,
    items: Vec<SuggItem>,
    first_match: Option<usize>,
    last_match: Option<usize>,
    selected: Option<usize>,
    top: i32,
    documentation: Option<String>,
}

impl TextTools {
    pub fn new() -> Self {
        Self::default()
    }

    fn free_suggest(&mut self) {
        self.items.clear();
        self.first_match = None;
        self.last_match = None;
        self.selected = None;
        self.top = 0;
    }
    fn free_docs(&mut self) {
        self.documentation = None;
    }
    pub fn free_texttools(&mut self) {
        self.free_suggest();
        self.free_docs();
    }

    pub fn text_set_active(&mut self, text_id: usize) {
        if self.active_text == Some(text_id) {
            return;
        }
        self.text_clear();
        self.active_text = Some(text_id);
    }
    pub fn text_clear(&mut self) {
        self.free_texttools();
        self.active_text = None;
    }
    pub fn text_is_active(&self, text_id: usize) -> bool {
        self.active_text == Some(text_id)
    }

    pub fn set_documentation(&mut self, docs: Option<String>) {
        self.documentation = docs;
    }
    pub fn documentation(&self) -> Option<&str> {
        self.documentation.as_deref()
    }

    /// Insert keeping case-insensitive sorted order. The original scans
    /// from the tail and inserts after the last item that does not
    /// compare greater than the new name (prefix-equal counts as
    /// "after"), which this reproduces.
    pub fn suggest_add(&mut self, name: &str, kind: u8) {
        let len = name.len();
        let mut insert_at = 0;
        let mut found = false;
        for i in (0..self.items.len()).rev() {
            if strncasecmp(name, &self.items[i].name, len) != std::cmp::Ordering::Less {
                insert_at = i + 1;
                found = true;
                break;
            }
        }
        if !found {
            insert_at = 0;
        }
        self.items.insert(
            insert_at,
            SuggItem {
                name: name.to_string(),
                kind,
            },
        );
        self.first_match = None;
        self.last_match = None;
        self.selected = None;
        self.top = 0;
    }

    /// Restrict the match window to names starting with `prefix`
    /// (case-insensitive). Empty prefix matches everything.
    pub fn suggest_prefix(&mut self, prefix: &str) {
        if self.items.is_empty() {
            return;
        }
        if prefix.is_empty() {
            self.selected = Some(0);
            self.first_match = Some(0);
            self.last_match = Some(self.items.len() - 1);
            return;
        }
        let mut first: Option<usize> = None;
        let mut last: Option<usize> = None;
        for (i, item) in self.items.iter().enumerate() {
            match strncasecmp(prefix, &item.name, prefix.len()) {
                std::cmp::Ordering::Equal => {
                    if first.is_none() {
                        first = Some(i);
                        self.top = i as i32;
                    }
                }
                std::cmp::Ordering::Less => {
                    if last.is_none() && i > 0 {
                        last = Some(i - 1);
                    }
                    break;
                }
                std::cmp::Ordering::Greater => {}
            }
        }
        match first {
            Some(f) => {
                self.first_match = Some(f);
                self.last_match = Some(last.unwrap_or(self.items.len() - 1));
                self.selected = Some(f);
            }
            None => {
                self.first_match = None;
                self.last_match = None;
                self.selected = None;
                self.top = 0;
            }
        }
    }

    pub fn suggest_clear(&mut self) {
        self.free_suggest();
    }
    pub fn suggest_first(&self) -> Option<&SuggItem> {
        self.first_match.and_then(|i| self.items.get(i))
    }
    pub fn suggest_last(&self) -> Option<&SuggItem> {
        self.last_match.and_then(|i| self.items.get(i))
    }
    pub fn suggest_select(&mut self, index: Option<usize>) {
        self.selected = index.filter(|&i| i < self.items.len());
    }
    pub fn suggest_selected(&self) -> Option<&SuggItem> {
        self.selected.and_then(|i| self.items.get(i))
    }
    pub fn suggest_top(&mut self) -> &mut i32 {
        &mut self.top
    }
    pub fn items(&self) -> &[SuggItem] {
        &self.items
    }
    /// Names inside the current match window, in order.
    pub fn matches(&self) -> Vec<&str> {
        match (self.first_match, self.last_match) {
            (Some(f), Some(l)) if f <= l && l < self.items.len() => {
                self.items[f..=l].iter().map(|i| i.name.as_str()).collect()
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn filled() -> TextTools {
        let mut t = TextTools::new();
        for n in ["banana", "Apple", "apricot", "berry", "avocado"] {
            t.suggest_add(n, b'f');
        }
        t
    }
    #[test]
    fn sorted_case_insensitive() {
        let t = filled();
        let names: Vec<&str> = t.items().iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["Apple", "apricot", "avocado", "banana", "berry"]);
    }
    #[test]
    fn prefix_window() {
        let mut t = filled();
        t.suggest_prefix("ap");
        assert_eq!(t.matches(), ["Apple", "apricot"]);
        assert_eq!(t.suggest_selected().unwrap().name, "Apple");
        assert_eq!(*t.suggest_top(), 0);
        t.suggest_prefix("b");
        assert_eq!(t.matches(), ["banana", "berry"]);
        assert_eq!(*t.suggest_top(), 3);
        t.suggest_prefix("zzz");
        assert!(t.matches().is_empty());
        assert!(t.suggest_selected().is_none());
        t.suggest_prefix("");
        assert_eq!(t.matches().len(), 5);
    }
    #[test]
    fn active_text_switch_clears() {
        let mut t = filled();
        t.text_set_active(1);
        assert!(t.text_is_active(1));
        assert!(t.items().is_empty());
        t.suggest_add("x", 0);
        t.text_set_active(1);
        assert_eq!(t.items().len(), 1);
        t.text_clear();
        assert!(!t.text_is_active(1));
        assert!(t.items().is_empty());
    }
}

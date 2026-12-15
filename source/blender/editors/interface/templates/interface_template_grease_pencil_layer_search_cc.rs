//! Grease-pencil layer search items: dummy create/clear entries and
//! fuzzy-ordered layer names.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_grease_pencil_layer_search.cc";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: StringSearch scoring internals";

pub const ICON_NONE: i32 = 0;
pub const ICON_X: i32 = 2;
pub const BUT_HAS_SEP_CHAR: i64 = 1 << 3;

#[derive(Clone, Debug, PartialEq)]
pub struct SearchEntry {
    pub text: String,
    /// Index into layer names, or None for dummy create/clear entry.
    pub layer_index: Option<usize>,
    pub icon: i32,
    pub but_flag: i64,
}
#[derive(Clone, Debug)]
pub struct SearchItems {
    pub maxitem: usize,
    pub entries: Vec<SearchEntry>,
    pub more: bool,
}
impl Default for SearchItems {
    fn default() -> Self {
        Self {
            maxitem: 10,
            entries: Vec::new(),
            more: false,
        }
    }
}
impl SearchItems {
    pub fn add(&mut self, entry: SearchEntry) -> bool {
        if self.entries.len() >= self.maxitem {
            self.more = true;
            return false;
        }
        self.entries.push(entry);
        true
    }
}

/// Fuzzy subsequence score (StringSearch stand-in); empty query
/// matches all with 0, preserving order after stable sort.
pub fn string_search_score(name: &str, query: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let name_l = name.to_lowercase();
    let query_l = query.to_lowercase();
    if name_l == query_l {
        return Some(10_000);
    }
    if name_l.starts_with(&query_l) {
        return Some(5_000 - name.len() as i32);
    }
    if let Some(pos) = name_l.find(&query_l) {
        return Some(2_500 - pos as i32 * 10 - name.len() as i32);
    }
    let mut score = 0i32;
    let mut qchars = query_l.chars().peekable();
    let mut prev_matched = false;
    for c in name_l.chars() {
        if qchars.peek() == Some(&c) {
            qchars.next();
            score += if prev_matched { 15 } else { 10 };
            prev_matched = true;
        } else {
            prev_matched = false;
            score -= 1;
        }
    }
    if qchars.peek().is_none() {
        Some(score)
    } else {
        None
    }
}

/// `grease_pencil_layer_search_add_items`. Returns the dummy name
/// when a create/clear entry was added. `layer_names` may contain
/// None holes (skipped for the contained check, as upstream).
pub fn grease_pencil_layer_search_add_items(
    text: &str,
    layer_names: &[Option<String>],
    search_items: &mut SearchItems,
    is_first: bool,
) -> Option<String> {
    let mut dummy_name = None;
    if !text.is_empty() {
        let contained = layer_names
            .iter()
            .any(|name| name.as_deref() == Some(text));
        if !contained {
            dummy_name = Some(text.to_string());
            search_items.add(SearchEntry {
                text: text.to_string(),
                layer_index: None,
                icon: ICON_NONE,
                but_flag: 0,
            });
        }
    }
    if text.is_empty() && !is_first {
        dummy_name = Some(String::new());
        search_items.add(SearchEntry {
            text: String::new(),
            layer_index: None,
            icon: ICON_X,
            but_flag: 0,
        });
    }
    // No filtering on first open, but keep search ordering.
    let query = if is_first { "" } else { text };
    let mut scored: Vec<(i32, usize)> = layer_names
        .iter()
        .enumerate()
        .filter_map(|(i, name)| {
            name.as_ref()
                .and_then(|n| string_search_score(n, query).map(|s| (s, i)))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, i) in scored {
        let entry = SearchEntry {
            text: layer_names[i].clone().unwrap_or_default(),
            layer_index: Some(i),
            icon: ICON_NONE,
            but_flag: BUT_HAS_SEP_CHAR,
        };
        if !search_items.add(entry) {
            break;
        }
    }
    dummy_name
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names() -> Vec<Option<String>> {
        vec![
            Some("Lines".into()),
            None,
            Some("Fills".into()),
            Some("Sketch".into()),
        ]
    }
    #[test]
    fn first_open_lists_all() {
        let mut items = SearchItems::default();
        grease_pencil_layer_search_add_items("", &names(), &mut items, true);
        assert_eq!(items.entries.len(), 3);
        assert_eq!(items.entries[0].text, "Lines");
    }
    #[test]
    fn new_name_gets_dummy_entry() {
        let mut items = SearchItems::default();
        let dummy = grease_pencil_layer_search_add_items("Ink", &names(), &mut items, false);
        assert_eq!(dummy.as_deref(), Some("Ink"));
        assert_eq!(items.entries[0].layer_index, None);
    }
    #[test]
    fn clear_entry_and_exact_match() {
        let mut items = SearchItems::default();
        grease_pencil_layer_search_add_items("", &names(), &mut items, false);
        assert_eq!(items.entries[0].icon, ICON_X);
        let mut items = SearchItems::default();
        let dummy = grease_pencil_layer_search_add_items("Fills", &names(), &mut items, false);
        assert!(dummy.is_none());
        assert_eq!(items.entries[0].text, "Fills");
    }
    #[test]
    fn bounded_window() {
        let mut items = SearchItems {
            maxitem: 2,
            ..Default::default()
        };
        grease_pencil_layer_search_add_items("", &names(), &mut items, true);
        assert_eq!(items.entries.len(), 2);
        assert!(items.more);
    }
}

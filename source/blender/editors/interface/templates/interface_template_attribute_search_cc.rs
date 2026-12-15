//! Attribute search items: domain/type labelling, dummy create/clear
//! entries, procedural-access filtering and fuzzy ordering.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_attribute_search.cc";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: RNA enum name lookup, StringSearch scoring internals";

pub const ICON_NONE: i32 = 0;
pub const ICON_ADD: i32 = 1;
pub const ICON_X: i32 = 2;
pub const BUT_HAS_SEP_CHAR: i64 = 1 << 3;
pub const UI_SEP_CHAR: char = '\u{1f}';
pub const UI_MENU_ARROW_SEP: &str = " \u{25b6} ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
    Curve,
    Instance,
    Layer,
}
pub fn attribute_domain_string(domain: AttrDomain) -> &'static str {
    match domain {
        AttrDomain::Point => "Point",
        AttrDomain::Edge => "Edge",
        AttrDomain::Face => "Face",
        AttrDomain::Corner => "Face Corner",
        AttrDomain::Curve => "Spline",
        AttrDomain::Instance => "Instance",
        AttrDomain::Layer => "Layer",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDataType {
    Float,
    Int,
    Bool,
    FloatVector,
    FloatColor,
    ByteColor,
    String,
    Int8,
    Int16,
    Int32_2D,
    Float2,
    Quaternion,
    Float4x4,
}
pub fn attribute_data_type_string(ty: AttrDataType) -> &'static str {
    match ty {
        AttrDataType::Float => "Float",
        AttrDataType::Int => "Integer",
        AttrDataType::Bool => "Boolean",
        AttrDataType::FloatVector => "Vector",
        AttrDataType::FloatColor => "Color",
        AttrDataType::ByteColor => "Byte Color",
        AttrDataType::String => "String",
        AttrDataType::Int8 => "8-bit Integer",
        AttrDataType::Int16 => "16-bit Integer",
        AttrDataType::Int32_2D => "2D Integer Vector",
        AttrDataType::Float2 => "2D Vector",
        AttrDataType::Quaternion => "Quaternion",
        AttrDataType::Float4x4 => "4x4 Matrix",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeometryAttributeInfo {
    pub name: String,
    pub domain: Option<AttrDomain>,
    pub data_type: Option<AttrDataType>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchEntry {
    pub text: String,
    /// Index into infos, or None for the dummy create/clear entry.
    pub info_index: Option<usize>,
    pub icon: i32,
    pub but_flag: i64,
}

/// Bounded search-item sink mirroring SearchItems add semantics.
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

/// Procedural attributes (dot-prefixed) are not user-accessible.
pub fn allow_procedural_attribute_access(name: &str) -> bool {
    !name.starts_with('.')
}

/// Fuzzy subsequence score: None if `query` is not a subsequence of
/// `name` (case-insensitive); higher is better. Empty query matches
/// everything with score 0, preserving input order after stable sort.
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
    // Subsequence match with bonus for consecutive runs.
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

pub fn attribute_search_item_text(item: &GeometryAttributeInfo) -> String {
    format!(
        "{}{}{}{}{}",
        attribute_domain_string(item.domain.unwrap_or(AttrDomain::Point)),
        UI_MENU_ARROW_SEP,
        item.name,
        UI_SEP_CHAR,
        attribute_data_type_string(item.data_type.unwrap_or(AttrDataType::Float))
    )
}

/// `attribute_search_add_items`. Returns the dummy name (the typed
/// string) when a create/clear entry was added.
pub fn attribute_search_add_items(
    text: &str,
    can_create_attribute: bool,
    infos: &[GeometryAttributeInfo],
    search_items: &mut SearchItems,
    is_first: bool,
) -> Option<String> {
    let mut dummy_name = None;
    if !text.is_empty() {
        if !infos.iter().any(|i| i.name == text) {
            dummy_name = Some(text.to_string());
            search_items.add(SearchEntry {
                text: text.to_string(),
                info_index: None,
                icon: if can_create_attribute { ICON_ADD } else { ICON_NONE },
                but_flag: 0,
            });
        }
    }
    if text.is_empty() && !is_first {
        dummy_name = Some(String::new());
        search_items.add(SearchEntry {
            text: String::new(),
            info_index: None,
            icon: ICON_X,
            but_flag: 0,
        });
    }
    // No filtering on first open, but keep search ordering.
    let query = if is_first { "" } else { text };
    let mut scored: Vec<(i32, usize)> = infos
        .iter()
        .enumerate()
        .filter(|(_, item)| allow_procedural_attribute_access(&item.name))
        .filter_map(|(i, item)| string_search_score(&item.name, query).map(|s| (s, i)))
        .collect();
    // Stable descending sort by score.
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, i) in scored {
        let entry = SearchEntry {
            text: attribute_search_item_text(&infos[i]),
            info_index: Some(i),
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
    fn infos() -> Vec<GeometryAttributeInfo> {
        vec![
            GeometryAttributeInfo {
                name: "position".into(),
                domain: Some(AttrDomain::Point),
                data_type: Some(AttrDataType::FloatVector),
            },
            GeometryAttributeInfo {
                name: ".hidden".into(),
                domain: Some(AttrDomain::Point),
                data_type: Some(AttrDataType::Float),
            },
            GeometryAttributeInfo {
                name: "color".into(),
                domain: Some(AttrDomain::Corner),
                data_type: Some(AttrDataType::FloatColor),
            },
        ]
    }
    #[test]
    fn first_open_lists_all_accessible() {
        let mut items = SearchItems::default();
        attribute_search_add_items("", true, &infos(), &mut items, true);
        assert_eq!(items.entries.len(), 2);
        assert!(items.entries[0].text.contains("position"));
        assert_eq!(items.entries[0].but_flag, BUT_HAS_SEP_CHAR);
    }
    #[test]
    fn create_entry_for_new_name() {
        let mut items = SearchItems::default();
        let dummy = attribute_search_add_items("weight", true, &infos(), &mut items, false);
        assert_eq!(dummy.as_deref(), Some("weight"));
        assert_eq!(items.entries[0].icon, ICON_ADD);
    }
    #[test]
    fn clear_entry_when_empty_not_first() {
        let mut items = SearchItems::default();
        attribute_search_add_items("", true, &infos(), &mut items, false);
        assert_eq!(items.entries[0].icon, ICON_X);
        assert_eq!(items.entries[0].text, "");
    }
    #[test]
    fn exact_match_no_dummy_and_ranked_first() {
        let mut items = SearchItems::default();
        let dummy = attribute_search_add_items("color", true, &infos(), &mut items, false);
        assert!(dummy.is_none());
        assert_eq!(items.entries[0].info_index, Some(2));
    }
}

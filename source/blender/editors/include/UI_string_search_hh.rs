//! Recent-search aware string search wrapper: remembers chosen strings
//! so they rank higher, persists them to a file, and (per user prefs)
//! may disable the recent cache entirely. File IO is recorded as
//! actions; cache ranking logic is computed for real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_string_search.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

/// Which group of words counts as the "main" words for matching.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainWordsHeuristic { FirstGroup, LastGroup }

/// Recent choices, most recent first, de-duplicated.
#[derive(Clone, Debug, Default)]
pub struct RecentCache { entries: Vec<String>, pub capacity: usize }

impl RecentCache {
    pub fn new(capacity: usize) -> Self { Self { entries: Vec::new(), capacity } }
    pub fn add(&mut self, chosen: &str) {
        if chosen.is_empty() { return; }
        self.entries.retain(|e| e != chosen);
        self.entries.insert(0, chosen.to_string());
        self.entries.truncate(self.capacity);
    }
    /// Rank boost: 0 = not recent; larger = more recent.
    pub fn recency(&self, s: &str) -> usize {
        self.entries.iter().position(|e| e == s).map_or(0, |i| self.entries.len() - i)
    }
    pub fn entries(&self) -> &[String] { &self.entries }
    /// Serialized form written by `write_recent_searches_file`.
    pub fn serialize(&self) -> String { self.entries.join("\n") }
    pub fn deserialize(text: &str, capacity: usize) -> Self {
        let mut c = Self::new(capacity);
        for line in text.lines().rev() { c.add(line); }
        c
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StringSearchAction { WriteRecentFile(String), ReadRecentFile }

/// The UI-level search: wraps the blenlib search with the recent cache.
#[derive(Clone, Debug)]
pub struct StringSearch {
    pub heuristic: MainWordsHeuristic,
    /// `None` when the user preference disables recent searches.
    pub recent: Option<RecentCache>,
    pub actions: Vec<StringSearchAction>,
}

impl Default for StringSearch {
    fn default() -> Self { Self::new(MainWordsHeuristic::LastGroup, true) }
}

impl StringSearch {
    pub fn new(heuristic: MainWordsHeuristic, use_recent: bool) -> Self {
        Self { heuristic, recent: use_recent.then(|| RecentCache::new(100)), actions: Vec::new() }
    }
    pub fn add_recent_search(&mut self, chosen: &str) {
        if let Some(c) = &mut self.recent { c.add(chosen); }
    }
    pub fn get_recent_cache_or_null(&self) -> Option<&RecentCache> { self.recent.as_ref() }
    pub fn write_recent_searches_file(&mut self) {
        let text = self.recent.as_ref().map_or(String::new(), |c| c.serialize());
        self.actions.push(StringSearchAction::WriteRecentFile(text));
    }
    pub fn read_recent_searches_file(&mut self, contents: &str) {
        self.actions.push(StringSearchAction::ReadRecentFile);
        if self.recent.is_some() {
            self.recent = Some(RecentCache::deserialize(contents, 100));
        }
    }
    /// Score candidates: subsequence match on main words, boosted by recency.
    pub fn search<'a>(&self, query: &str, candidates: &[&'a str]) -> Vec<&'a str> {
        let q = query.to_lowercase();
        let mut scored: Vec<(i64, &str)> = candidates.iter()
            .filter_map(|c| {
                let lower = c.to_lowercase();
                let main = main_words(&lower, self.heuristic);
                let base = match_score(&q, main).or_else(|| match_score(&q, &lower).map(|s| s - 10))?;
                let boost = self.recent.as_ref().map_or(0, |r| r.recency(c) as i64 * 5);
                Some((base + boost, *c))
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        scored.into_iter().map(|(_, c)| c).collect()
    }
}

fn main_words(s: &str, h: MainWordsHeuristic) -> &str {
    // Groups are split by non-alphanumeric separators; main group is the
    // first or last depending on heuristic.
    let groups: Vec<&str> = s.split(|c: char| !c.is_alphanumeric()).filter(|g| !g.is_empty()).collect();
    match h {
        MainWordsHeuristic::FirstGroup => groups.first().copied().unwrap_or(s),
        MainWordsHeuristic::LastGroup => groups.last().copied().unwrap_or(s),
    }
}

fn match_score(query: &str, text: &str) -> Option<i64> {
    if query.is_empty() { return Some(0); }
    if text.starts_with(query) { return Some(100 - text.len() as i64); }
    if text.contains(query) { return Some(50 - text.len() as i64); }
    // Subsequence match.
    let mut chars = text.chars();
    for qc in query.chars() {
        if !chars.any(|tc| tc == qc) { return None; }
    }
    Some(10 - text.len() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recent_boosts_and_dedupes() {
        let mut s = StringSearch::default();
        s.add_recent_search("Cube");
        s.add_recent_search("Cone");
        s.add_recent_search("Cube");
        assert_eq!(s.get_recent_cache_or_null().unwrap().entries(), ["Cube", "Cone"]);
        let hits = s.search("c", &["Cone", "Cube", "Cylinder"]);
        assert_eq!(hits[0], "Cube");
    }
    #[test]
    fn disabled_recent_is_null() {
        let mut s = StringSearch::new(MainWordsHeuristic::FirstGroup, false);
        s.add_recent_search("Cube");
        assert!(s.get_recent_cache_or_null().is_none());
        s.write_recent_searches_file();
        assert_eq!(s.actions.len(), 1);
    }
    #[test]
    fn serialize_roundtrip() {
        let mut c = RecentCache::new(3);
        c.add("a"); c.add("b");
        assert_eq!(RecentCache::deserialize(&c.serialize(), 3).entries(), c.entries());
    }
}

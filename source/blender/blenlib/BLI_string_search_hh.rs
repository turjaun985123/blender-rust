//! Rust port of upstream Blender file `source/blender/blenlib/BLI_string_search.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_string_search.hh";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

//! Fuzzy string search declarations (`blender::string_search`):
//! `SearchItem`, `RecentCache`, `MainWordsHeuristic`, `StringSearch`
//! and the free helpers. Scoring implementation lives in
//! `intern/string_search.cc`; this header port provides the types
//! plus a working add/query built on the same word extraction and
//! prefix/initials/fuzzy scoring shape.

use std::collections::HashMap;

/// One searchable entry (`SearchItem`).
#[derive(Clone, Debug)]
pub struct SearchItem<T> {
    pub user_data: T,
    pub normalized_words: Vec<String>,
    pub word_group_ids: Vec<i32>,
    pub main_group_id: i32,
    pub main_group_length: i32,
    pub total_length: i32,
    pub weight: f32,
    pub recent_time: i32,
    pub is_deprecated: bool,
}

/// Logical timestamps of previously chosen items (`RecentCache`).
#[derive(Clone, Debug, Default)]
pub struct RecentCache {
    pub logical_time_by_str: HashMap<String, i32>,
}

/// Which word group is the highlighted/main one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainWordsHeuristic {
    FirstGroup,
    LastGroup,
    All,
}

/// Split on space/`-`/`_/`/` and the menu arrow `▸` (group
/// separator), ASCII-lowercased (`extract_normalized_words`).
pub fn extract_normalized_words(s: &str) -> (Vec<String>, Vec<i32>) {
    let mut words = Vec::new();
    let mut groups = Vec::new();
    let mut group = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        if matches!(c, ' ' | '-' | '_' | '/' | '\u{25b8}') {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
                groups.push(group);
            }
            if c == '\u{25b8}' {
                group += 1;
            }
        } else {
            cur.push(c.to_ascii_lowercase());
        }
    }
    if !cur.is_empty() {
        words.push(cur);
        groups.push(group);
    }
    (words, groups)
}

/// Damerau-Levenshtein distance over code points
/// (`damerau_levenshtein_distance`).
pub fn damerau_levenshtein_distance(a: &str, b: &str) -> i32 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (na, nb) = (a.len(), b.len());
    let mut v0 = vec![0i32; nb + 1];
    let mut v1: Vec<i32> = (0..=nb as i32).collect();
    let mut v2 = vec![0i32; nb + 1];
    for i in 0..na {
        v2[0] = i as i32 + 1;
        for j in 0..nb {
            let mut cost = (v1[j + 1] + 1)
                .min(v2[j] + 1)
                .min(v1[j] + i32::from(a[i] != b[j]));
            if i > 0 && j > 0 && a[i] == b[j - 1] && a[i - 1] == b[j] {
                cost = cost.min(v0[j - 1] + 1);
            }
            v2[j + 1] = cost;
        }
        std::mem::swap(&mut v0, &mut v1);
        std::mem::swap(&mut v1, &mut v2);
    }
    v1[nb]
}

/// Fuzzy match error count, -1 for no reasonable match
/// (`get_fuzzy_match_errors`).
pub fn get_fuzzy_match_errors(query: &str, full: &str) -> i32 {
    if full.contains(query) {
        return 0;
    }
    let q: Vec<char> = query.chars().collect();
    let f: Vec<char> = full.chars().collect();
    if q.len() <= 1 {
        return -1;
    }
    let max_errors = (q.len() / 8 + 1) as i32;
    if q.len() as i32 - f.len() as i32 > max_errors {
        return -1;
    }
    let window = (q.len() + max_errors as usize).min(f.len());
    let extra = window.saturating_sub(q.len()) as i32;
    let max_dist = max_errors + extra;
    for start in 0..=f.len().saturating_sub(window) {
        if f[start] != q[0] && f[start] != q[1] {
            continue;
        }
        let w: String = f[start..start + window].iter().collect();
        let d = damerau_levenshtein_distance(query, &w);
        if d <= max_dist {
            return d;
        }
    }
    -1
}

/// Search container (`StringSearch<T>` over `StringSearchBase`).
pub struct StringSearch<T> {
    items: Vec<SearchItem<T>>,
    recent_cache: Option<RecentCache>,
    main_words_heuristic: MainWordsHeuristic,
}

impl<T> StringSearch<T> {
    pub fn new(recent_cache: Option<RecentCache>, heuristic: MainWordsHeuristic) -> Self {
        Self { items: Vec::new(), recent_cache, main_words_heuristic: heuristic }
    }
    /// `add(str, user_data, weight)`.
    pub fn add(&mut self, s: &str, user_data: T, weight: f32) {
        let (words, mut groups) = extract_normalized_words(s);
        let main_group_id = match self.main_words_heuristic {
            MainWordsHeuristic::FirstGroup => 0,
            MainWordsHeuristic::LastGroup => groups.last().copied().unwrap_or(0),
            MainWordsHeuristic::All => {
                groups.fill(0);
                0
            }
        };
        let main_group_length = words
            .iter()
            .zip(&groups)
            .filter(|(_, g)| **g == main_group_id)
            .map(|(w, _)| w.len() as i32)
            .sum();
        let recent_time = self
            .recent_cache
            .as_ref()
            .and_then(|c| c.logical_time_by_str.get(s).copied())
            .unwrap_or(-1);
        self.items.push(SearchItem {
            user_data,
            normalized_words: words,
            word_group_ids: groups,
            main_group_id,
            main_group_length,
            total_length: s.len() as i32,
            weight,
            recent_time,
            is_deprecated: s.contains("eprecated"),
        });
    }
    fn score(&self, query_words: &[String], item: &SearchItem<T>) -> Option<f32> {
        let mut used = vec![false; item.normalized_words.len()];
        let mut score = if item.is_deprecated { 500.0 } else { 1000.0 };
        for qw in query_words {
            // Prefix match.
            if let Some(i) = item
                .normalized_words
                .iter()
                .enumerate()
                .find(|(i, w)| !used[*i] && w.starts_with(qw.as_str()))
                .map(|(i, _)| i)
            {
                score += if item.word_group_ids[i] == item.main_group_id { 10.0 } else { 9.0 };
                used[i] = true;
                continue;
            }
            // Word-initials match.
            if let Some(matched) = match_initials(qw, item, &used) {
                let all_main = matched
                    .iter()
                    .all(|&i| item.word_group_ids[i] == item.main_group_id);
                score += if all_main { 4.0 } else { 3.0 };
                for i in matched {
                    used[i] = true;
                }
                continue;
            }
            // Fuzzy match.
            let mut found = None;
            for (i, w) in item.normalized_words.iter().enumerate() {
                if used[i] {
                    continue;
                }
                let e = get_fuzzy_match_errors(qw, w);
                if e >= 0 {
                    found = Some((i, e));
                    break;
                }
            }
            match found {
                Some((i, e)) => {
                    score += 3.0 - e as f32;
                    used[i] = true;
                }
                None => return None,
            }
        }
        Some(score)
    }
    /// `query(query)`: matching user data, best first.
    pub fn query(&self, query: &str) -> Vec<&T> {
        let (query_words, _) = extract_normalized_words(query);
        let mut scored: Vec<(f32, usize)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| self.score(&query_words, item).map(|s| (s, i)))
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        // Best-score group: shorter main group, then weight, then recency.
        if let Some(&(best, _)) = scored.first() {
            let n_best = scored.iter().take_while(|(s, _)| *s == best).count();
            if !query.is_empty() {
                scored[..n_best].sort_by(|a, b| {
                    let (ia, ib) = (&self.items[a.1], &self.items[b.1]);
                    ia.main_group_length
                        .cmp(&ib.main_group_length)
                        .then(ia.total_length.cmp(&ib.total_length))
                });
                scored[..n_best]
                    .sort_by(|a, b| self.items[b.1].weight.partial_cmp(&self.items[a.1].weight).unwrap());
            }
            if query.len() <= 1 {
                scored[..n_best]
                    .sort_by(|a, b| self.items[b.1].recent_time.cmp(&self.items[a.1].recent_time));
            }
        }
        scored.into_iter().map(|(_, i)| &self.items[i].user_data).collect()
    }
}

fn match_initials<T>(query: &str, item: &SearchItem<T>, used: &[bool]) -> Option<Vec<usize>> {
    let mut matched = Vec::new();
    let mut word_index = 0usize;
    let mut char_index = 0usize;
    for qc in query.chars() {
        loop {
            if word_index >= item.normalized_words.len() {
                return None;
            }
            if used[word_index] {
                word_index += 1;
                char_index = 0;
                continue;
            }
            let word: Vec<char> = item.normalized_words[word_index].chars().collect();
            if char_index < word.len() && word[char_index] == qc {
                matched.push(word_index);
                char_index += 1;
                break;
            }
            word_index += 1;
            char_index = 0;
        }
    }
    Some(matched)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_orders_matches() {
        let mut s = StringSearch::new(None, MainWordsHeuristic::FirstGroup);
        s.add("Mark Sharp", 1, 0.0);
        s.add("Select Boundary Loop", 2, 0.0);
        s.add("Deprecated Thing", 3, 0.0);
        assert_eq!(s.query("mark"), vec![&1]);
        assert_eq!(s.query("seboulo"), vec![&2]);
        assert_eq!(damerau_levenshtein_distance("ab", "ba"), 1);
        assert_eq!(get_fuzzy_match_errors("mrk", "mark"), 1);
    }
}

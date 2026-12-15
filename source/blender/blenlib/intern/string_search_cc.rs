// Rust port of upstream Blender file `source/blender/blenlib/intern/string_search.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/string_search.cc";
pub const ORIGINAL_LINES: u32 = 612;
pub const STATUS: &str = "written";

// Fuzzy search scoring (`blender::string_search`): normalized word
// extraction (menu-arrow `▸` separates groups), prefix /
// word-initials / fuzzy matching per query word, deprecated-item
// penalty, order penalty, and best-group length/weight/recency
// tie-breaking. Parallel scoring upstream is sequential here.

use std::collections::HashMap;

pub const UI_MENU_ARROW_SEP: &str = "\u{25b8}";
pub const UI_MENU_ARROW_SEP_UNICODE: u32 = 0x25B8;

const UNUSED_WORD: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainWordsHeuristic {
    FirstGroup,
    LastGroup,
    All,
}

#[derive(Clone, Debug, Default)]
pub struct RecentCache {
    pub logical_time_by_str: HashMap<String, i32>,
}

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

fn count_utf8_code_points(s: &str) -> i32 {
    s.chars().count() as i32
}

/// `damerau_levenshtein_distance` over code points, three rows.
pub fn damerau_levenshtein_distance(a: &str, b: &str) -> i32 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (size_a, size_b) = (a.len(), b.len());
    let mut v0 = vec![0i32; size_b + 1];
    let mut v1: Vec<i32> = (0..=size_b as i32).collect();
    let mut v2 = vec![0i32; size_b + 1];
    for i in 0..size_a {
        v2[0] = i as i32 + 1;
        for j in 0..size_b {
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
    v1[size_b]
}

/// `get_fuzzy_match_errors`: -1 = no reasonable match.
pub fn get_fuzzy_match_errors(query: &str, full: &str) -> i32 {
    if full.contains(query) {
        return 0;
    }
    let query_size = count_utf8_code_points(query);
    let full_size = count_utf8_code_points(full);
    if query_size == 1 {
        return -1;
    }
    let max_errors = if query_size <= 1 { 0 } else { query_size / 8 + 1 };
    if query_size - full_size > max_errors {
        return -1;
    }
    let q: Vec<char> = query.chars().collect();
    let f: Vec<char> = full.chars().collect();
    if q.len() < 2 || f.is_empty() {
        return -1;
    }
    let window_size = (query_size + max_errors).min(full_size) as usize;
    let extra_chars = window_size as i32 - query_size;
    let max_acceptable = max_errors + extra_chars.max(0);
    let mut start = 0usize;
    loop {
        let window: String = f[start..start + window_size].iter().collect();
        let mut distance = 0;
        if f[start] == q[0] || f[start] == q[1] {
            distance = damerau_levenshtein_distance(query, &window);
            if distance <= max_acceptable {
                return distance;
            }
        }
        if start + window_size >= f.len() {
            return -1;
        }
        let offset = (distance / 2).max(1) as usize;
        start = (start + offset).min(f.len() - window_size);
    }
}

struct InitialsMatch {
    matched_word_indices: Vec<usize>,
}
impl InitialsMatch {
    fn count_main_group_matches<T>(&self, item: &SearchItem<T>) -> usize {
        self.matched_word_indices
            .iter()
            .filter(|&&i| item.word_group_ids[i] == item.main_group_id)
            .count()
    }
    fn better_than<T>(&self, other: &Self, item: &SearchItem<T>) -> bool {
        self.count_main_group_matches(item) > other.count_main_group_matches(item)
    }
}

/// `match_word_initials`: "msfv" matches "Mark Sharp from Vertices";
/// words may be skipped, order matters; retries from later words
/// for a better main-group match.
fn match_word_initials<T>(
    query: &str,
    item: &SearchItem<T>,
    word_match_map: &[i32],
    start: usize,
) -> Option<InitialsMatch> {
    let words = &item.normalized_words;
    if start >= words.len() {
        return None;
    }
    let mut matched = Vec::new();
    let mut word_index = start;
    let mut char_index = 0usize;
    let mut first_found: i32 = -1;
    for query_char in query.chars() {
        loop {
            if word_index >= words.len() {
                if first_found >= 0 {
                    return match_word_initials(
                        query,
                        item,
                        word_match_map,
                        first_found as usize + 1,
                    );
                }
                return None;
            }
            if word_match_map[word_index] != UNUSED_WORD {
                word_index += 1;
                debug_assert_eq!(char_index, 0);
                continue;
            }
            let word: Vec<char> = words[word_index].chars().collect();
            if char_index < word.len() {
                let c = word[char_index];
                char_index += 1;
                if query_char == c {
                    matched.push(word_index);
                    if first_found == -1 {
                        first_found = word_index as i32;
                    }
                    break;
                }
            }
            word_index += 1;
            char_index = 0;
        }
    }
    let result = InitialsMatch { matched_word_indices: matched };
    if first_found >= 0 {
        if let Some(sub) =
            match_word_initials(query, item, word_match_map, first_found as usize + 1)
        {
            if sub.better_than(&result, item) {
                return Some(sub);
            }
        }
    }
    Some(result)
}

/// `get_best_word_index_that_startswith`.
fn get_best_word_index_that_startswith<T>(
    query: &str,
    item: &SearchItem<T>,
    word_match_map: &[i32],
    remaining_query_words: &[String],
) -> i32 {
    // If another query word contains this one, pick the shortest
    // match so the longer word can still match later.
    let use_shortest = remaining_query_words.iter().any(|w| w.starts_with(query));
    let mut best_size = i32::MAX;
    let mut best_index = -1i32;
    let mut best_in_main = false;
    for (i, word) in item.normalized_words.iter().enumerate() {
        if word_match_map[i] != UNUSED_WORD || !word.starts_with(query) {
            continue;
        }
        let in_main = item.word_group_ids[i] == item.main_group_id;
        let found_new_best = if use_shortest {
            (word.len() as i32) < best_size
        } else {
            !best_in_main
        };
        if found_new_best {
            best_index = i as i32;
            best_size = word.len() as i32;
            best_in_main = in_main;
        }
    }
    best_index
}

/// `get_word_index_that_fuzzy_matches`.
fn get_word_index_that_fuzzy_matches<T>(
    query: &str,
    item: &SearchItem<T>,
    word_match_map: &[i32],
) -> Option<(usize, i32)> {
    for (i, word) in item.normalized_words.iter().enumerate() {
        if word_match_map[i] != UNUSED_WORD {
            continue;
        }
        let errors = get_fuzzy_match_errors(query, word);
        if errors >= 0 {
            return Some((i, errors));
        }
    }
    None
}

/// `score_query_against_words`: None = no match.
fn score_query_against_words<T>(
    query_words: &[String],
    item: &SearchItem<T>,
) -> Option<f32> {
    let mut word_match_map = vec![UNUSED_WORD; item.normalized_words.len()];
    let mut total = if item.is_deprecated { 500.0 } else { 1000.0 };
    for (query_word_index, query_word) in query_words.iter().enumerate() {
        let word_index = get_best_word_index_that_startswith(
            query_word,
            item,
            &word_match_map,
            &query_words[query_word_index + 1..],
        );
        if word_index >= 0 {
            let i = word_index as usize;
            total += if item.word_group_ids[i] == item.main_group_id {
                10.0
            } else {
                9.0
            };
            word_match_map[i] = query_word_index as i32;
            continue;
        }
        if let Some(m) = match_word_initials(query_word, item, &word_match_map, 0) {
            let all_main =
                m.count_main_group_matches(item) == m.matched_word_indices.len();
            total += if all_main { 4.0 } else { 3.0 };
            for i in m.matched_word_indices {
                word_match_map[i] = query_word_index as i32;
            }
            continue;
        }
        match get_word_index_that_fuzzy_matches(query_word, item, &word_match_map) {
            Some((i, errors)) => {
                total += 3.0 - errors as f32;
                word_match_map[i] = query_word_index as i32;
            }
            None => return None,
        }
    }
    // Penalty when matched words are out of query order.
    let match_indices: Vec<i32> = word_match_map
        .iter()
        .copied()
        .filter(|&i| i != UNUSED_WORD)
        .collect();
    for pair in match_indices.windows(2) {
        if pair[0] > pair[1] {
            total -= 1.0;
        }
    }
    Some(total)
}

/// `extract_normalized_words`: split on space/`-`/`_/`/`/`▸`,
/// ASCII-lowercase; `▸` also starts a new group.
pub fn extract_normalized_words(s: &str) -> (Vec<String>, Vec<i32>) {
    let mut words = Vec::new();
    let mut groups = Vec::new();
    let mut group_id = 0i32;
    let mut current = String::new();
    for c in s.chars() {
        if matches!(c, ' ' | '-' | '_' | '/' | '\u{25b8}') {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
                groups.push(group_id);
            }
            if c == '\u{25b8}' {
                group_id += 1;
            }
        } else {
            current.push(c.to_ascii_lowercase());
        }
    }
    if !current.is_empty() {
        words.push(current);
        groups.push(group_id);
    }
    (words, groups)
}

/// Search container (`StringSearchBase` + `StringSearch<T>`).
pub struct StringSearch<T> {
    items: Vec<SearchItem<T>>,
    recent_cache: Option<RecentCache>,
    main_words_heuristic: MainWordsHeuristic,
}
impl<T> StringSearch<T> {
    pub fn new(recent_cache: Option<RecentCache>, heuristic: MainWordsHeuristic) -> Self {
        Self { items: Vec::new(), recent_cache, main_words_heuristic: heuristic }
    }
    /// `StringSearchBase::add_impl`.
    pub fn add(&mut self, s: &str, user_data: T, weight: f32) {
        let (words, mut word_group_ids) = extract_normalized_words(s);
        let recent_time = self
            .recent_cache
            .as_ref()
            .and_then(|c| c.logical_time_by_str.get(s).copied())
            .unwrap_or(-1);
        let mut main_group_id = 0;
        if !word_group_ids.is_empty() {
            match self.main_words_heuristic {
                MainWordsHeuristic::FirstGroup => main_group_id = 0,
                MainWordsHeuristic::LastGroup => {
                    main_group_id = *word_group_ids.last().unwrap()
                }
                MainWordsHeuristic::All => {
                    main_group_id = 0;
                    word_group_ids.fill(0);
                }
            }
        }
        let main_group_length = words
            .iter()
            .zip(&word_group_ids)
            .filter(|(_, g)| **g == main_group_id)
            .map(|(w, _)| w.len() as i32)
            .sum();
        self.items.push(SearchItem {
            user_data,
            normalized_words: words,
            word_group_ids,
            main_group_id,
            main_group_length,
            total_length: s.len() as i32,
            weight,
            recent_time,
            // Not checking "D" avoids case problems upstream.
            is_deprecated: s.contains("eprecated"),
        });
    }
    /// `StringSearchBase::query_impl`.
    pub fn query(&self, query: &str) -> Vec<&T> {
        let (query_words, _) = extract_normalized_words(query);
        let mut by_score: Vec<(f32, usize)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                score_query_against_words(&query_words, item).map(|s| (s, i))
            })
            .collect();
        // Score descending; insertion order within a score.
        by_score.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        if let Some(&(best, _)) = by_score.first() {
            let n_best = by_score.iter().take_while(|(s, _)| *s == best).count();
            if !query.is_empty() {
                by_score[..n_best].sort_by(|a, b| {
                    let (ia, ib) = (&self.items[a.1], &self.items[b.1]);
                    ia.main_group_length
                        .cmp(&ib.main_group_length)
                        .then(ia.total_length.cmp(&ib.total_length))
                });
                // Stable: weight descending.
                by_score[..n_best].sort_by(|a, b| {
                    self.items[b.1]
                        .weight
                        .partial_cmp(&self.items[a.1].weight)
                        .unwrap()
                });
            }
            if query.len() <= 1 {
                by_score[..n_best].sort_by(|a, b| {
                    self.items[b.1].recent_time.cmp(&self.items[a.1].recent_time)
                });
            }
        }
        by_score.into_iter().map(|(_, i)| &self.items[i].user_data).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoring_and_order() {
        let mut s = StringSearch::new(None, MainWordsHeuristic::LastGroup);
        s.add("Mesh ▸ Mark Sharp", 1, 0.0);
        s.add("Select Boundary Loop", 2, 0.0);
        s.add("Deprecated Mark", 3, 0.0);
        assert_eq!(s.query("mark"), vec![&1, &3]);
        assert_eq!(s.query("seboulo"), vec![&2]);
        assert_eq!(s.query("xyzqq"), Vec::<&i32>::new());
        // Upstream's three-row algorithm is the restricted (optimal string
        // alignment) variant: a substring may be edited only once, so
        // "ca" -> "abc" costs 3 there, not the true Damerau-Levenshtein 2
        // (transpose then insert into the transposed substring). The port
        // already matched upstream; the expectation was wrong.
        assert_eq!(damerau_levenshtein_distance("ca", "abc"), 3);
        assert_eq!(get_fuzzy_match_errors("mark", "mark"), 0);
        assert_eq!(get_fuzzy_match_errors("m", "x"), -1);
        let (words, groups) = extract_normalized_words("A-B ▸ C/D");
        assert_eq!(words, vec!["a", "b", "c", "d"]);
        assert_eq!(groups, vec![0, 0, 1, 1]);
    }
}

//! Recent-search cache persistence for UI string search
//! (`blender::ui::string_search` upstream).
//!
//! A logical clock stamps every chosen search string; the cache maps
//! string -> logical time so search results can boost recently chosen
//! items. The cache is persisted as one string per line, oldest first,
//! in the user config directory, and reloaded on startup (rebuilding
//! the clock from line order). A user preference can disable the whole
//! mechanism: reads/writes become no-ops and no cache is handed out.
//!
//! Upstream the storage is a process-global singleton and the file
//! path comes from the app-dir service; here the storage is an owned
//! value and the config directory is passed in, with the same file
//! format and ordering rules.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_string_search.cc";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// File name inside the user config directory
/// (`BLENDER_RECENT_SEARCHES_FILE` upstream).
pub const RECENT_SEARCHES_FILE: &str = "recent-searches.txt";

/// The recent-search cache handed to string search: chosen string ->
/// logical time of its most recent selection. Larger is more recent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecentCache {
    pub logical_time_by_str: HashMap<String, i32>,
}

impl RecentCache {
    pub fn is_empty(&self) -> bool {
        self.logical_time_by_str.is_empty()
    }

    pub fn len(&self) -> usize {
        self.logical_time_by_str.len()
    }

    /// Logical time a string was last chosen at, if ever.
    pub fn logical_time(&self, chosen: &str) -> Option<i32> {
        self.logical_time_by_str.get(chosen).copied()
    }

    /// Strings ordered oldest -> most recent (the on-disk order).
    /// Ties cannot occur from the clock, but sort by string as a
    /// deterministic fallback.
    pub fn ordered_oldest_first(&self) -> Vec<&str> {
        let mut values: Vec<(i32, &str)> = self
            .logical_time_by_str
            .iter()
            .map(|(text, time)| (*time, text.as_str()))
            .collect();
        values.sort();
        values.into_iter().map(|(_, text)| text).collect()
    }

    /// Strings ordered most recent first, for display/boosting.
    pub fn ordered_most_recent_first(&self) -> Vec<&str> {
        let mut ordered = self.ordered_oldest_first();
        ordered.reverse();
        ordered
    }
}

/// Storage plus its logical clock (`RecentCacheStorage` upstream).
/// The clock increments on every selection, keeping track of the
/// order of recent searches even across re-selections of one string.
#[derive(Debug, Clone, Default)]
pub struct RecentCacheStorage {
    pub logical_clock: i32,
    pub cache: RecentCache,
    /// `USER_FLAG_RECENT_SEARCHES_DISABLE`: when set, nothing is
    /// recorded, read, written, or handed out.
    pub disabled: bool,
}

impl RecentCacheStorage {
    pub fn new(disabled: bool) -> Self {
        Self {
            logical_clock: 0,
            cache: RecentCache::default(),
            disabled,
        }
    }

    /// `add_recent_search`: stamp the chosen string with the current
    /// clock value (overwriting any earlier stamp), then tick.
    /// Upstream asserts the feature is enabled at this point; here a
    /// disabled storage simply records nothing.
    pub fn add_recent_search(&mut self, chosen_str: &str) {
        if self.disabled {
            return;
        }
        self.cache
            .logical_time_by_str
            .insert(chosen_str.to_string(), self.logical_clock);
        self.logical_clock += 1;
    }

    /// `get_recent_cache_or_null`: `None` when disabled.
    pub fn cache_or_null(&self) -> Option<&RecentCache> {
        if self.disabled {
            None
        } else {
            Some(&self.cache)
        }
    }

    /// Serialize to the on-disk format: one string per line, oldest
    /// first, each line newline-terminated (including the last).
    pub fn serialize(&self) -> String {
        let mut out = String::new();
        for text in self.cache.ordered_oldest_first() {
            out.push_str(text);
            out.push('\n');
        }
        out
    }

    /// Replace the cache from on-disk content: the clock restarts at
    /// zero and each line is stamped in file order, so a duplicated
    /// line keeps its last (most recent) position. A final line
    /// without a trailing newline still counts, as with `getline`.
    pub fn deserialize(&mut self, content: &str) {
        self.logical_clock = 0;
        self.cache.logical_time_by_str.clear();
        if content.is_empty() {
            return;
        }
        let mut lines: Vec<&str> = content.split('\n').collect();
        // A trailing newline terminates the last line; it does not
        // start an extra empty entry.
        if content.ends_with('\n') {
            lines.pop();
        }
        for line in lines {
            // Tolerate CRLF files written elsewhere.
            let line = line.strip_suffix('\r').unwrap_or(line);
            self.cache
                .logical_time_by_str
                .insert(line.to_string(), self.logical_clock);
            self.logical_clock += 1;
        }
    }
}

/// `get_recent_searches_file_path`: config dir joined with the file
/// name; `None` when there is no user config directory.
pub fn recent_searches_file_path(user_config_dir: Option<&Path>) -> Option<PathBuf> {
    user_config_dir.map(|dir| dir.join(RECENT_SEARCHES_FILE))
}

/// `write_recent_searches_file`. No-op when disabled or when there is
/// no config directory. An empty cache does not create a new file,
/// but does truncate an existing one (so cleared history stays
/// cleared). Returns whether a file was written.
pub fn write_recent_searches_file(
    storage: &RecentCacheStorage,
    user_config_dir: Option<&Path>,
) -> std::io::Result<bool> {
    if storage.disabled {
        return Ok(false);
    }
    let Some(path) = recent_searches_file_path(user_config_dir) else {
        return Ok(false);
    };
    if storage.cache.is_empty() && !path.exists() {
        return Ok(false);
    }
    std::fs::write(&path, storage.serialize())?;
    Ok(true)
}

/// `read_recent_searches_file`. No-op when disabled or when there is
/// no config directory. A missing/unreadable file leaves an empty
/// cache with the clock reset, matching the upstream stream that
/// simply yields no lines. Returns whether a file was read.
pub fn read_recent_searches_file(
    storage: &mut RecentCacheStorage,
    user_config_dir: Option<&Path>,
) -> bool {
    if storage.disabled {
        return false;
    }
    let Some(path) = recent_searches_file_path(user_config_dir) else {
        return false;
    };
    match std::fs::read_to_string(&path) {
        Ok(content) => {
            storage.deserialize(&content);
            true
        }
        Err(_) => {
            storage.logical_clock = 0;
            storage.cache.logical_time_by_str.clear();
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storage_with(items: &[&str]) -> RecentCacheStorage {
        let mut storage = RecentCacheStorage::new(false);
        for item in items {
            storage.add_recent_search(item);
        }
        storage
    }

    #[test]
    fn clock_stamps_in_selection_order() {
        let storage = storage_with(&["cube", "sphere", "cone"]);
        assert_eq!(storage.logical_clock, 3);
        assert_eq!(storage.cache.logical_time("cube"), Some(0));
        assert_eq!(storage.cache.logical_time("cone"), Some(2));
        assert_eq!(storage.cache.logical_time("torus"), None);
        assert_eq!(
            storage.cache.ordered_most_recent_first(),
            vec!["cone", "sphere", "cube"]
        );
    }

    #[test]
    fn reselection_moves_string_to_most_recent() {
        let mut storage = storage_with(&["cube", "sphere", "cone"]);
        storage.add_recent_search("cube");
        assert_eq!(storage.cache.len(), 3);
        assert_eq!(storage.cache.logical_time("cube"), Some(3));
        assert_eq!(
            storage.cache.ordered_oldest_first(),
            vec!["sphere", "cone", "cube"]
        );
        assert_eq!(storage.serialize(), "sphere\ncone\ncube\n");
    }

    #[test]
    fn disabled_storage_records_and_hands_out_nothing() {
        let mut storage = RecentCacheStorage::new(true);
        storage.add_recent_search("cube");
        assert!(storage.cache.is_empty());
        assert_eq!(storage.logical_clock, 0);
        assert!(storage.cache_or_null().is_none());
        let enabled = storage_with(&["cube"]);
        assert!(enabled.cache_or_null().is_some());
    }

    #[test]
    fn serialize_deserialize_round_trip() {
        let storage = storage_with(&["alpha", "beta", "gamma"]);
        let mut restored = RecentCacheStorage::new(false);
        restored.deserialize(&storage.serialize());
        assert_eq!(restored.cache, storage.cache);
        assert_eq!(restored.logical_clock, 3);
        // New selections continue after the restored clock.
        restored.add_recent_search("delta");
        assert_eq!(restored.cache.logical_time("delta"), Some(3));
    }

    #[test]
    fn deserialize_handles_duplicates_and_missing_final_newline() {
        let mut storage = RecentCacheStorage::new(false);
        storage.deserialize("a\nb\na");
        assert_eq!(storage.cache.len(), 2);
        assert_eq!(storage.cache.logical_time("a"), Some(2));
        assert_eq!(storage.cache.logical_time("b"), Some(1));
        assert_eq!(storage.logical_clock, 3);
        storage.deserialize("");
        assert!(storage.cache.is_empty());
        assert_eq!(storage.logical_clock, 0);
    }

    #[test]
    fn file_path_joins_config_dir() {
        assert_eq!(
            recent_searches_file_path(Some(Path::new("/cfg"))),
            Some(PathBuf::from("/cfg/recent-searches.txt"))
        );
        assert_eq!(recent_searches_file_path(None), None);
    }

    #[test]
    fn write_then_read_through_a_temp_dir() {
        let dir = std::env::temp_dir().join(format!(
            "blender-rust-recent-searches-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // Empty cache must not create the file.
        let empty = RecentCacheStorage::new(false);
        assert!(!write_recent_searches_file(&empty, Some(&dir)).unwrap());
        assert!(!dir.join(RECENT_SEARCHES_FILE).exists());

        let storage = storage_with(&["one", "two"]);
        assert!(write_recent_searches_file(&storage, Some(&dir)).unwrap());
        let mut restored = RecentCacheStorage::new(false);
        assert!(read_recent_searches_file(&mut restored, Some(&dir)));
        assert_eq!(restored.cache, storage.cache);

        // Clearing truncates the existing file instead of leaving it.
        assert!(write_recent_searches_file(&empty, Some(&dir)).unwrap());
        assert_eq!(
            std::fs::read_to_string(dir.join(RECENT_SEARCHES_FILE)).unwrap(),
            ""
        );

        // Disabled: neither direction touches the file.
        let mut disabled = RecentCacheStorage::new(true);
        assert!(!write_recent_searches_file(&disabled, Some(&dir)).unwrap());
        assert!(!read_recent_searches_file(&mut disabled, Some(&dir)));
        // No config directory: no-ops.
        assert!(!write_recent_searches_file(&storage, None).unwrap());
        assert!(!read_recent_searches_file(&mut restored, None));

        let _ = std::fs::remove_dir_all(&dir);
    }
}

//! Rust equivalent of Blender `folder_history.cc`: back/forward folder
//! navigation history, kept separately per browse mode (files/assets).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/folder_history.cc";
pub const ORIGINAL_LINES: u32 = 203;
pub const STATUS: &str = "written";

/// Browse modes (DNA eFileBrowse_Mode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum FileBrowseMode {
    Files = 0,
    Assets = 1,
}

/// One history stack: `folders` is the back-list (last = most recent
/// previous folder), `next` the forward-list cleared by fresh navigation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderHistory {
    pub folders: Vec<String>,
    pub next: Vec<String>,
}

impl FolderHistory {
    /// Push a folder onto the back-list. Consecutive duplicates are
    /// collapsed, as in the original.
    pub fn pushdir(&mut self, dir: &str) {
        if self.folders.last().map(String::as_str) != Some(dir) {
            self.folders.push(dir.to_string());
        }
    }
    /// Pop the most recent back folder, if any.
    pub fn popdir(&mut self) -> Option<String> {
        self.folders.pop()
    }
    pub fn peeklastdir(&self) -> Option<&str> {
        self.folders.last().map(String::as_str)
    }
    /// Clear the forward list; returns true if anything was cleared.
    pub fn clear_next(&mut self) -> bool {
        let had = !self.next.is_empty();
        self.next.clear();
        had
    }
    pub fn free(&mut self) {
        self.folders.clear();
        self.next.clear();
    }
    pub fn duplicate(&self) -> Self {
        self.clone()
    }
    /// Navigate from `current` to `target` as a fresh user action:
    /// current goes on the back-list, forward history is discarded.
    pub fn navigate(&mut self, current: &str, target: &str) {
        if current != target {
            self.pushdir(current);
            self.clear_next();
        }
    }
    /// Go back: current moves to the forward list, previous folder returns.
    pub fn go_previous(&mut self, current: &str) -> Option<String> {
        let prev = self.popdir()?;
        self.next.push(current.to_string());
        Some(prev)
    }
    /// Go forward again after `go_previous`.
    pub fn go_next(&mut self, current: &str) -> Option<String> {
        let next = self.next.pop()?;
        self.pushdir(current);
        Some(next)
    }
}

/// Per-space histories, one per browse mode.
#[derive(Clone, Debug, Default)]
pub struct SpaceFileHistories {
    pub files: Option<FolderHistory>,
    pub assets: Option<FolderHistory>,
    pub active_mode: FileBrowseMode,
}

impl Default for FileBrowseMode {
    fn default() -> Self {
        Self::Files
    }
}

impl SpaceFileHistories {
    pub fn find(&self, mode: FileBrowseMode) -> Option<&FolderHistory> {
        match mode {
            FileBrowseMode::Files => self.files.as_ref(),
            FileBrowseMode::Assets => self.assets.as_ref(),
        }
    }
    /// Ensure a history exists for the active browse mode and return it.
    pub fn ensure_for_active_browse_mode(&mut self) -> &mut FolderHistory {
        match self.active_mode {
            FileBrowseMode::Files => self.files.get_or_insert_with(FolderHistory::default),
            FileBrowseMode::Assets => self.assets.get_or_insert_with(FolderHistory::default),
        }
    }
    pub fn list_free(&mut self) {
        self.files = None;
        self.assets = None;
    }
    pub fn list_duplicate(&self) -> Self {
        self.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn back_and_forward() {
        let mut h = FolderHistory::default();
        h.navigate("/a", "/b");
        h.navigate("/b", "/c");
        assert_eq!(h.peeklastdir(), Some("/b"));
        assert_eq!(h.go_previous("/c").as_deref(), Some("/b"));
        assert_eq!(h.go_previous("/b").as_deref(), Some("/a"));
        assert_eq!(h.go_previous("/a"), None);
        assert_eq!(h.go_next("/a").as_deref(), Some("/b"));
    }
    #[test]
    fn fresh_navigation_clears_forward() {
        let mut h = FolderHistory::default();
        h.navigate("/a", "/b");
        h.go_previous("/b");
        assert!(!h.next.is_empty());
        h.navigate("/a", "/z");
        assert!(h.next.is_empty());
    }
    #[test]
    fn duplicates_collapsed_and_modes_separate() {
        let mut s = SpaceFileHistories::default();
        s.ensure_for_active_browse_mode().pushdir("/a");
        s.ensure_for_active_browse_mode().pushdir("/a");
        assert_eq!(s.files.as_ref().unwrap().folders.len(), 1);
        s.active_mode = FileBrowseMode::Assets;
        s.ensure_for_active_browse_mode().pushdir("/lib");
        assert_eq!(s.find(FileBrowseMode::Assets).unwrap().peeklastdir(), Some("/lib"));
        s.list_free();
        assert!(s.files.is_none() && s.assets.is_none());
    }
}

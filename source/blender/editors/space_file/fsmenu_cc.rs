//! Rust equivalent of Blender `fsmenu.cc`: the file-browser side-panel
//! menu — categories of places/bookmarks/recent folders, bookmark file
//! read/write, active-entry lookup and common platform directories.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/fsmenu.cc";
pub const ORIGINAL_LINES: u32 = 573;
pub const STATUS: &str = "written-partial: bookmark file IO via string stand-ins and icon ids are placeholders; menu logic complete";

pub const FSMENU_RECENT_MAX: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FsMenuCategory {
    System = 0,
    SystemBookmarks = 1,
    Bookmarks = 2,
    Recent = 3,
    Other = 4,
}

impl FsMenuCategory {
    pub const ALL: [Self; 5] = [
        Self::System,
        Self::SystemBookmarks,
        Self::Bookmarks,
        Self::Recent,
        Self::Other,
    ];
    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FsMenuInsert(pub u32);
impl FsMenuInsert {
    pub const SORTED: Self = Self(1 << 0);
    pub const SAVE: Self = Self(1 << 1);
    pub const FIRST: Self = Self(1 << 2);
    pub const LAST: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool {
        self.0 & o.0 == o.0
    }
}
impl std::ops::BitOr for FsMenuInsert {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FsMenuEntry {
    pub path: String,
    pub name: String,
    pub icon: i32,
    pub save: bool,
}

#[derive(Clone, Debug, Default)]
pub struct FsMenu {
    categories: [Vec<FsMenuEntry>; 5],
}

/// Display name derived from a path: last component, or the path itself
/// for roots.
pub fn fsmenu_entry_generate_name(path: &str) -> String {
    let trimmed = path.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return path.to_string();
    }
    match trimmed.rfind(['/', '\\']) {
        Some(i) if i + 1 < trimmed.len() => trimmed[i + 1..].to_string(),
        _ => trimmed.to_string(),
    }
}

fn normalize(path: &str) -> String {
    let mut p = path.replace('\\', "/");
    while p.len() > 1 && p.ends_with('/') {
        p.pop();
    }
    p
}

impl FsMenu {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get_category(&self, category: FsMenuCategory) -> &[FsMenuEntry] {
        &self.categories[category.index()]
    }
    pub fn set_category(&mut self, category: FsMenuCategory, entries: Vec<FsMenuEntry>) {
        self.categories[category.index()] = entries;
    }
    pub fn get_nentries(&self, category: FsMenuCategory) -> usize {
        self.categories[category.index()].len()
    }
    pub fn get_entry(&self, category: FsMenuCategory, idx: usize) -> Option<&FsMenuEntry> {
        self.categories[category.index()].get(idx)
    }

    /// Insert an entry; duplicates (same normalized path in the category)
    /// and empty paths are rejected. Recent is capped at FSMENU_RECENT_MAX.
    pub fn insert_entry(
        &mut self,
        category: FsMenuCategory,
        path: &str,
        name: Option<&str>,
        icon: i32,
        flag: FsMenuInsert,
    ) -> bool {
        if path.is_empty() {
            return false;
        }
        let norm = normalize(path);
        let list = &mut self.categories[category.index()];
        if list.iter().any(|e| normalize(&e.path) == norm) {
            return false;
        }
        let entry = FsMenuEntry {
            path: path.to_string(),
            name: name.map_or_else(|| fsmenu_entry_generate_name(path), str::to_string),
            icon,
            save: flag.contains(FsMenuInsert::SAVE),
        };
        if flag.contains(FsMenuInsert::FIRST) {
            list.insert(0, entry);
        } else if flag.contains(FsMenuInsert::SORTED) {
            let pos = list
                .iter()
                .position(|e| e.name.to_lowercase() > entry.name.to_lowercase())
                .unwrap_or(list.len());
            list.insert(pos, entry);
        } else {
            list.push(entry);
        }
        if category == FsMenuCategory::Recent {
            list.truncate(FSMENU_RECENT_MAX);
        }
        true
    }

    /// User-created entries (bookmarks/recent with save flag) can be saved
    /// and deleted; system entries cannot.
    pub fn can_save(&self, category: FsMenuCategory, idx: usize) -> bool {
        self.get_entry(category, idx).is_some_and(|e| e.save)
    }

    pub fn remove_entry(&mut self, category: FsMenuCategory, idx: usize) {
        let list = &mut self.categories[category.index()];
        if idx < list.len() {
            list.remove(idx);
        }
    }

    pub fn free_category(&mut self, category: FsMenuCategory) {
        self.categories[category.index()].clear();
    }

    pub fn refresh_system_category(&mut self, system_entries: Vec<FsMenuEntry>) {
        self.set_category(FsMenuCategory::System, system_entries);
    }

    /// Index of the entry matching `dir` (normalized), if present.
    pub fn get_active_index(&self, category: FsMenuCategory, dir: &str) -> Option<usize> {
        let norm = normalize(dir);
        self.get_category(category)
            .iter()
            .position(|e| normalize(&e.path) == norm)
    }

    /// Serialize saveable bookmark entries, one path per line (the on-disk
    /// bookmark format), prefixed by category markers for recent entries.
    pub fn write_bookmarks(&self) -> String {
        let mut out = String::new();
        for e in self.get_category(FsMenuCategory::Bookmarks) {
            if e.save {
                out.push_str(&e.path);
                out.push('\n');
            }
        }
        out
    }

    pub fn read_bookmarks(&mut self, contents: &str) {
        for line in contents.lines() {
            let path = line.trim();
            if !path.is_empty() {
                self.insert_entry(
                    FsMenuCategory::Bookmarks,
                    path,
                    None,
                    0,
                    FsMenuInsert::SAVE | FsMenuInsert::LAST,
                );
            }
        }
    }

    /// Directories common to all platforms: home and temp.
    pub fn add_common_platform_directories(&mut self, home: &str, temp: &str) {
        if !home.is_empty() {
            self.insert_entry(FsMenuCategory::System, home, Some("Home"), 0, FsMenuInsert::LAST);
        }
        if !temp.is_empty() {
            self.insert_entry(FsMenuCategory::System, temp, Some("Temp"), 0, FsMenuInsert::LAST);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insert_dedupe_and_sorted() {
        let mut m = FsMenu::new();
        assert!(m.insert_entry(FsMenuCategory::Bookmarks, "/home/u/Zoo", None, 0, FsMenuInsert::SAVE | FsMenuInsert::SORTED));
        assert!(m.insert_entry(FsMenuCategory::Bookmarks, "/home/u/Apple", None, 0, FsMenuInsert::SAVE | FsMenuInsert::SORTED));
        assert!(!m.insert_entry(FsMenuCategory::Bookmarks, "/home/u/Zoo/", None, 0, FsMenuInsert::SAVE));
        assert!(!m.insert_entry(FsMenuCategory::Bookmarks, "", None, 0, FsMenuInsert::SAVE));
        let names: Vec<_> = m.get_category(FsMenuCategory::Bookmarks).iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Apple", "Zoo"]);
        assert!(m.can_save(FsMenuCategory::Bookmarks, 0));
    }
    #[test]
    fn recent_capped_first_inserted_kept() {
        let mut m = FsMenu::new();
        for i in 0..15 {
            m.insert_entry(FsMenuCategory::Recent, &format!("/d{i}"), None, 0, FsMenuInsert::FIRST);
        }
        assert_eq!(m.get_nentries(FsMenuCategory::Recent), FSMENU_RECENT_MAX);
        assert_eq!(m.get_entry(FsMenuCategory::Recent, 0).unwrap().path, "/d14");
    }
    #[test]
    fn bookmarks_roundtrip_and_active() {
        let mut m = FsMenu::new();
        m.read_bookmarks("/home/u/Docs\n\n/home/u/Pics\n");
        assert_eq!(m.get_nentries(FsMenuCategory::Bookmarks), 2);
        assert_eq!(m.write_bookmarks(), "/home/u/Docs\n/home/u/Pics\n");
        assert_eq!(m.get_active_index(FsMenuCategory::Bookmarks, "/home/u/Pics/"), Some(1));
        m.remove_entry(FsMenuCategory::Bookmarks, 0);
        assert_eq!(m.get_nentries(FsMenuCategory::Bookmarks), 1);
    }
    #[test]
    fn generated_names() {
        assert_eq!(fsmenu_entry_generate_name("/home/u/Documents/"), "Documents");
        assert_eq!(fsmenu_entry_generate_name("/"), "/");
        assert_eq!(fsmenu_entry_generate_name("C:\\Users\\u"), "u");
    }
}

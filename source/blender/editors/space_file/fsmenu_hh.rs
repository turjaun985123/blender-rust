//! Rust equivalent of Blender `fsmenu.hh`: declarations for the file-browser
//! side-panel menu (system places, bookmarks, recent files).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/fsmenu.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

pub const FSMENU_RECENT_MAX: usize = 10;
/// Stand-in for the generated current-file icon id.
pub const FSMENU_CURRENT_FILE_ICON: i32 = -1;

/// Menu categories in display order (verified against ED_fileselect.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FsMenuCategory {
    System = 0,
    SystemBookmarks = 1,
    Bookmarks = 2,
    Recent = 3,
    /// Internal: known paths used to match icons/names, not displayed.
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
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Insertion flags (verified against ED_fileselect.hh).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FsMenuInsert(pub u32);

impl FsMenuInsert {
    pub const SORTED: Self = Self(1 << 0);
    pub const SAVE: Self = Self(1 << 1);
    pub const FIRST: Self = Self(1 << 2);
    pub const LAST: Self = Self(1 << 3);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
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
    pub categories: [Vec<FsMenuEntry>; 5],
}

/// Interface implemented by `fsmenu.cc` and the per-platform system files.
pub trait FsMenuOps {
    fn insert_entry(
        &mut self,
        category: FsMenuCategory,
        path: &str,
        name: Option<&str>,
        icon: i32,
        flag: FsMenuInsert,
    ) -> bool;
    fn can_save(&self, category: FsMenuCategory, idx: usize) -> bool;
    fn remove_entry(&mut self, category: FsMenuCategory, idx: usize);
    fn write_file(&self, filepath: &str) -> bool;
    fn read_bookmarks(&mut self, filepath: &str);
    fn read_system(&mut self, read_bookmarks: bool);
    fn refresh_system_category(&mut self);
    fn get_active_index(&self, category: FsMenuCategory, dir: &str) -> Option<usize>;
    fn add_common_platform_directories(&mut self, home: &str, temp: &str);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn categories_and_flags() {
        assert_eq!(FsMenuCategory::Recent.index(), 3);
        let f = FsMenuInsert::SORTED | FsMenuInsert::SAVE;
        assert!(f.contains(FsMenuInsert::SAVE));
        assert!(!f.contains(FsMenuInsert::FIRST));
        assert_eq!(FSMENU_RECENT_MAX, 10);
    }
}

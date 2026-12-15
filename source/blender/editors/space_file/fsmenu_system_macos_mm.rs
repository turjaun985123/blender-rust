//! Rust equivalent of Blender `fsmenu_system_macos.mm`: macOS system
//! places for the file-browser menu (home folders, Fonts/Applications,
//! mounted volumes with local/removable/network icons).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/fsmenu_system_macos.mm";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str = "written-partial: NSFileManager volume enumeration omitted; entries built from supplied volume data";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FsMenuCategory {
    System = 0,
    SystemBookmarks = 1,
    Bookmarks = 2,
    Recent = 3,
    Other = 4,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FsMenuInsert(pub u32);
impl FsMenuInsert {
    pub const SORTED: Self = Self(1 << 0);
    pub const SAVE: Self = Self(1 << 1);
    pub const FIRST: Self = Self(1 << 2);
    pub const LAST: Self = Self(1 << 3);
}

/// Icon stand-ins (real ids come from the generated icon set).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Home,
    Desktop,
    Documents,
    Import,
    Movie,
    Sound,
    Image,
    Font,
    Folder,
    DiskDrive,
    NetworkDrive,
    ExternalDrive,
    UsbDrive,
    Disc,
    Internet,
    Community,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsMenuEntry {
    pub path: String,
    pub name: Option<String>,
    pub icon: Icon,
}

#[derive(Clone, Debug, Default)]
pub struct FsMenu {
    pub categories: [Vec<FsMenuEntry>; 5],
}

impl FsMenu {
    pub fn insert_entry(
        &mut self,
        category: FsMenuCategory,
        path: &str,
        name: Option<&str>,
        icon: Icon,
        flag: FsMenuInsert,
    ) -> bool {
        if path.is_empty() {
            return false;
        }
        let list = &mut self.categories[category as usize];
        if list.iter().any(|e| e.path.trim_end_matches('/') == path.trim_end_matches('/')) {
            return false;
        }
        let entry = FsMenuEntry {
            path: path.to_string(),
            name: name.map(str::to_string),
            icon,
        };
        if flag.0 & FsMenuInsert::FIRST.0 != 0 {
            list.insert(0, entry);
        } else if flag.0 & FsMenuInsert::SORTED.0 != 0 {
            let pos = list.iter().position(|e| e.path > entry.path).unwrap_or(list.len());
            list.insert(pos, entry);
        } else {
            list.push(entry);
        }
        true
    }
    pub fn category(&self, category: FsMenuCategory) -> &[FsMenuEntry] {
        &self.categories[category as usize]
    }
}

/// Insert a home-relative entry; `default_path` contains one `%s` for home.
pub fn fsmenu_macos_insert_entry(
    fsmenu: &mut FsMenu,
    name: Option<&str>,
    default_path: &str,
    icon: Icon,
    home: &str,
    category: FsMenuCategory,
    flag: FsMenuInsert,
) {
    let path = default_path.replacen("%s", home, 1);
    fsmenu.insert_entry(category, &path, name, icon, flag);
}

/// A mounted volume as NSFileManager would report it.
#[derive(Clone, Debug)]
pub struct MountedVolume {
    pub path: String,
    pub name: String,
    pub is_local: bool,
    pub is_removable: bool,
    pub is_hidden: bool,
}

pub fn volume_icon(volume: &MountedVolume) -> Icon {
    if !volume.is_local {
        Icon::NetworkDrive
    } else if volume.is_removable {
        Icon::ExternalDrive
    } else {
        Icon::DiskDrive
    }
}

/// Populate system/other categories. Home folders go to `Other` (used for
/// icon/name matching); volumes go to `System`.
pub fn fsmenu_read_system(
    fsmenu: &mut FsMenu,
    home: Option<&str>,
    volumes: &[MountedVolume],
    read_bookmarks: bool,
) {
    fsmenu.insert_entry(FsMenuCategory::Other, "/Library/Fonts/", Some("Fonts"), Icon::Font, FsMenuInsert::LAST);
    fsmenu.insert_entry(FsMenuCategory::Other, "/Applications/", Some("Applications"), Icon::Folder, FsMenuInsert::LAST);
    if let Some(home) = home {
        let items: [(Option<&str>, &str, Icon); 8] = [
            (None, "%s/", Icon::Home),
            (Some("Desktop"), "%s/Desktop/", Icon::Desktop),
            (Some("Documents"), "%s/Documents/", Icon::Documents),
            (Some("Downloads"), "%s/Downloads/", Icon::Import),
            (Some("Movies"), "%s/Movies/", Icon::Movie),
            (Some("Music"), "%s/Music/", Icon::Sound),
            (Some("Pictures"), "%s/Pictures/", Icon::Image),
            (Some("Fonts"), "%s/Library/Fonts/", Icon::Font),
        ];
        for (name, path, icon) in items {
            fsmenu_macos_insert_entry(fsmenu, name, path, icon, home, FsMenuCategory::Other, FsMenuInsert::LAST);
        }
        if read_bookmarks {
            fsmenu.insert_entry(FsMenuCategory::SystemBookmarks, home, Some("Home"), Icon::Home, FsMenuInsert::LAST);
        }
    }
    for volume in volumes.iter().filter(|v| !v.is_hidden) {
        fsmenu.insert_entry(
            FsMenuCategory::System,
            &volume.path,
            Some(&volume.name),
            volume_icon(volume),
            FsMenuInsert::LAST,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn home_folders_and_volumes() {
        let mut m = FsMenu::default();
        let vols = vec![
            MountedVolume { path: "/".into(), name: "Macintosh HD".into(), is_local: true, is_removable: false, is_hidden: false },
            MountedVolume { path: "/Volumes/USB".into(), name: "USB".into(), is_local: true, is_removable: true, is_hidden: false },
            MountedVolume { path: "/Volumes/Share".into(), name: "Share".into(), is_local: false, is_removable: false, is_hidden: false },
            MountedVolume { path: "/Volumes/Hidden".into(), name: "H".into(), is_local: true, is_removable: false, is_hidden: true },
        ];
        fsmenu_read_system(&mut m, Some("/Users/u"), &vols, true);
        let other = m.category(FsMenuCategory::Other);
        assert!(other.iter().any(|e| e.path == "/Users/u/Documents/" && e.icon == Icon::Documents));
        assert!(other.iter().any(|e| e.path == "/Applications/"));
        let system = m.category(FsMenuCategory::System);
        assert_eq!(system.len(), 3);
        assert_eq!(system[1].icon, Icon::ExternalDrive);
        assert_eq!(system[2].icon, Icon::NetworkDrive);
        assert_eq!(m.category(FsMenuCategory::SystemBookmarks).len(), 1);
    }
}

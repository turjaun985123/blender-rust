//! Rust equivalent of Blender `fsmenu_system_unix.cc`: Unix system places
//! from XDG user dirs, mount points and GVfs network locations.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/fsmenu_system_unix.cc";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: getmntent/GVfs enumeration omitted; XDG parsing and entry logic over supplied data";

use std::collections::HashMap;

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

/// Parse `user-dirs.dirs` contents: `XDG_DESKTOP_DIR="$HOME/Desktop"` lines.
/// `$HOME` prefixes expand against `home`; invalid lines are skipped.
pub fn fsmenu_xdg_user_dirs_parse(contents: &str, home: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in contents.lines() {
        let line = line.trim();
        if !line.starts_with("XDG_") {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().trim_matches('"');
        if value.is_empty() {
            continue;
        }
        let expanded = if let Some(rest) = value.strip_prefix("$HOME") {
            format!("{home}{rest}")
        } else if value.starts_with('/') {
            value.to_string()
        } else {
            continue;
        };
        map.insert(key.trim().to_string(), expanded);
    }
    map
}

/// Insert one XDG place, falling back to `home/default_path`.
pub fn fsmenu_xdg_insert_entry(
    xdg_map: &HashMap<String, String>,
    fsmenu: &mut FsMenu,
    key: &str,
    default_path: &str,
    name: &str,
    icon: Icon,
    home: &str,
) {
    let path = xdg_map
        .get(key)
        .cloned()
        .unwrap_or_else(|| format!("{}/{}", home.trim_end_matches('/'), default_path));
    fsmenu.insert_entry(FsMenuCategory::SystemBookmarks, &path, Some(name), icon, FsMenuInsert::LAST);
}

pub const XDG_ITEMS: [(&str, &str, &str, Icon); 6] = [
    ("XDG_DESKTOP_DIR", "Desktop", "Desktop", Icon::Desktop),
    ("XDG_DOCUMENTS_DIR", "Documents", "Documents", Icon::Documents),
    ("XDG_DOWNLOAD_DIR", "Downloads", "Downloads", Icon::Import),
    ("XDG_VIDEOS_DIR", "Videos", "Videos", Icon::Movie),
    ("XDG_PICTURES_DIR", "Pictures", "Pictures", Icon::Image),
    ("XDG_MUSIC_DIR", "Music", "Music", Icon::Sound),
];

/// Populate the menu: Home + XDG places as system bookmarks, mount points
/// and network locations (sorted) as system entries, root always present.
pub fn fsmenu_read_system(
    fsmenu: &mut FsMenu,
    home: Option<&str>,
    user_dirs_contents: Option<&str>,
    mount_dirs: &[String],
    network_locations: &[(String, String)],
    read_bookmarks: bool,
) {
    if read_bookmarks {
        if let Some(home) = home {
            fsmenu.insert_entry(FsMenuCategory::SystemBookmarks, home, Some("Home"), Icon::Home, FsMenuInsert::LAST);
            let map = user_dirs_contents
                .map(|c| fsmenu_xdg_user_dirs_parse(c, home))
                .unwrap_or_default();
            for (key, default_path, name, icon) in XDG_ITEMS {
                fsmenu_xdg_insert_entry(&map, fsmenu, key, default_path, name, icon, home);
            }
        }
    }
    for mnt in mount_dirs {
        fsmenu.insert_entry(FsMenuCategory::System, mnt, None, Icon::DiskDrive, FsMenuInsert::SORTED);
    }
    for (path, label) in network_locations {
        fsmenu.insert_entry(FsMenuCategory::System, path, Some(label), Icon::NetworkDrive, FsMenuInsert::SORTED);
    }
    fsmenu.insert_entry(FsMenuCategory::System, "/", None, Icon::DiskDrive, FsMenuInsert::SORTED);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xdg_parse_expands_home_and_skips_junk() {
        let map = fsmenu_xdg_user_dirs_parse(
            "# comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOWNLOAD_DIR=\"/data/dl\"\nBAD=1\nXDG_MUSIC_DIR=\"relative\"\n",
            "/home/u",
        );
        assert_eq!(map["XDG_DESKTOP_DIR"], "/home/u/Desktop");
        assert_eq!(map["XDG_DOWNLOAD_DIR"], "/data/dl");
        assert!(!map.contains_key("XDG_MUSIC_DIR"));
    }
    #[test]
    fn read_system_populates() {
        let mut m = FsMenu::default();
        fsmenu_read_system(
            &mut m,
            Some("/home/u"),
            Some("XDG_DOCUMENTS_DIR=\"$HOME/Docs\"\n"),
            &["/media/usb".to_string()],
            &[("/run/user/1000/gvfs/smb".into(), "Share".into())],
            true,
        );
        let bookmarks = m.category(FsMenuCategory::SystemBookmarks);
        assert_eq!(bookmarks.len(), 7);
        assert!(bookmarks.iter().any(|e| e.path == "/home/u/Docs"));
        assert!(bookmarks.iter().any(|e| e.path == "/home/u/Desktop"));
        let system = m.category(FsMenuCategory::System);
        assert!(system.iter().any(|e| e.path == "/"));
        assert!(system.iter().any(|e| e.icon == Icon::NetworkDrive));
    }
}

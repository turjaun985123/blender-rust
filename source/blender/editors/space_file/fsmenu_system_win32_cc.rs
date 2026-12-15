//! Rust equivalent of Blender `fsmenu_system_win32.cc`: Windows system
//! places from known folders, drive letters and Quick Access.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/fsmenu_system_win32.cc";
pub const ORIGINAL_LINES: u32 = 336;
pub const STATUS: &str = "written-partial: shell known-folder/Quick Access COM queries omitted; drive classification and entry logic over supplied data";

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

/// Known-folder identifiers used by the menu (subset of FOLDERID_*).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KnownFolder {
    Profile,
    Desktop,
    Documents,
    Downloads,
    Music,
    Pictures,
    Videos,
    Fonts,
    SkyDrive,
    UserProfiles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveKind {
    Fixed,
    Removable,
    CdRom,
    Network,
    RamDisk,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct DriveInfo {
    pub letter: char,
    pub kind: DriveKind,
    pub label: String,
    pub is_usb_hotplug: bool,
    pub is_cloud: bool,
}

pub fn external_drive_icon(drive: &DriveInfo) -> Icon {
    if drive.kind == DriveKind::Removable && drive.is_usb_hotplug {
        Icon::UsbDrive
    } else {
        Icon::ExternalDrive
    }
}

pub fn drive_icon(drive: &DriveInfo) -> Icon {
    match drive.kind {
        DriveKind::CdRom => Icon::Disc,
        DriveKind::Removable => external_drive_icon(drive),
        DriveKind::Network => {
            if drive.is_cloud { Icon::Internet } else { Icon::NetworkDrive }
        }
        _ => {
            if drive.is_cloud { Icon::Internet } else { Icon::DiskDrive }
        }
    }
}

pub fn add_windows_folder(
    fsmenu: &mut FsMenu,
    category: FsMenuCategory,
    path: Option<&str>,
    name: Option<&str>,
    icon: Icon,
    flag: FsMenuInsert,
) {
    if let Some(path) = path {
        if !path.is_empty() {
            fsmenu.insert_entry(category, path, name, icon, flag);
        }
    }
}

/// Quick Access items are added last so known folders win duplicates and
/// keep their icons.
pub fn add_windows_quick_access(fsmenu: &mut FsMenu, items: &[String]) {
    for item in items {
        fsmenu.insert_entry(FsMenuCategory::SystemBookmarks, item, None, Icon::Folder, FsMenuInsert::LAST);
    }
}

/// Populate the menu from resolved known-folder paths, drives and
/// Quick Access entries.
pub fn fsmenu_read_system(
    fsmenu: &mut FsMenu,
    known_folders: &dyn Fn(KnownFolder) -> Option<String>,
    drives: &[DriveInfo],
    quick_access: &[String],
    read_bookmarks: bool,
) {
    let places: [(KnownFolder, Option<&str>, Icon); 9] = [
        (KnownFolder::Profile, None, Icon::Home),
        (KnownFolder::Desktop, Some("Desktop"), Icon::Desktop),
        (KnownFolder::Documents, Some("Documents"), Icon::Documents),
        (KnownFolder::Downloads, Some("Downloads"), Icon::Import),
        (KnownFolder::Music, Some("Music"), Icon::Sound),
        (KnownFolder::Pictures, Some("Pictures"), Icon::Image),
        (KnownFolder::Videos, Some("Videos"), Icon::Movie),
        (KnownFolder::Fonts, None, Icon::Font),
        (KnownFolder::SkyDrive, None, Icon::Internet),
    ];
    if read_bookmarks {
        for (folder, name, icon) in places {
            let path = known_folders(folder);
            add_windows_folder(fsmenu, FsMenuCategory::SystemBookmarks, path.as_deref(), name, icon, FsMenuInsert::LAST);
        }
    }
    let profiles = known_folders(KnownFolder::UserProfiles);
    add_windows_folder(fsmenu, FsMenuCategory::Other, profiles.as_deref(), None, Icon::Community, FsMenuInsert::LAST);
    for drive in drives {
        let path = format!("{}:\\", drive.letter);
        let name = if drive.label.is_empty() {
            format!("({}:)", drive.letter)
        } else {
            format!("{} ({}:)", drive.label, drive.letter)
        };
        fsmenu.insert_entry(FsMenuCategory::System, &path, Some(&name), drive_icon(drive), FsMenuInsert::LAST);
    }
    if read_bookmarks {
        add_windows_quick_access(fsmenu, quick_access);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drive_icons() {
        let usb = DriveInfo { letter: 'E', kind: DriveKind::Removable, label: String::new(), is_usb_hotplug: true, is_cloud: false };
        assert_eq!(drive_icon(&usb), Icon::UsbDrive);
        let cd = DriveInfo { kind: DriveKind::CdRom, ..usb.clone() };
        assert_eq!(drive_icon(&cd), Icon::Disc);
        let net = DriveInfo { kind: DriveKind::Network, is_cloud: true, ..usb };
        assert_eq!(drive_icon(&net), Icon::Internet);
    }
    #[test]
    fn read_system_populates_without_duplicates() {
        let folders = |f: KnownFolder| match f {
            KnownFolder::Profile => Some("C:\\Users\\u".to_string()),
            KnownFolder::Desktop => Some("C:\\Users\\u\\Desktop".to_string()),
            _ => None,
        };
        let drives = vec![DriveInfo {
            letter: 'C',
            kind: DriveKind::Fixed,
            label: "Windows".into(),
            is_usb_hotplug: false,
            is_cloud: false,
        }];
        let mut m = FsMenu::default();
        fsmenu_read_system(&mut m, &folders, &drives, &["C:\\Users\\u\\Desktop".into()], true);
        // Quick Access duplicate of Desktop is rejected.
        assert_eq!(m.category(FsMenuCategory::SystemBookmarks).len(), 2);
        assert_eq!(m.category(FsMenuCategory::System)[0].path, "C:\\");
    }
}

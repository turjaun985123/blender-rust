//! The "internet access required" banner shown above remote asset
//! libraries when online access is off and no choice was recorded yet,
//! but only while some (offline) assets are actually listed; with an
//! empty list a larger hint box is drawn instead.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/file_banner_remote_assets.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

pub const G_FLAG_INTERNET_ALLOW: u32 = 1 << 10;
pub const USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED: u32 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFile {
    pub global_flags: u32,
    pub extension_flags: u32,
    pub entries_num: i32,
    pub has_asset_params: bool,
    pub asset_library_contains_remote: bool,
}

pub fn file_banner_remote_asset_libraries_poll(sfile: &SpaceFile) -> bool {
    let online_allowed = sfile.global_flags & G_FLAG_INTERNET_ALLOW != 0;
    let choice_made =
        sfile.extension_flags & USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED != 0;
    if online_allowed || choice_made {
        return false;
    }
    if sfile.entries_num < 1 {
        return false;
    }
    if !sfile.has_asset_params {
        return false;
    }
    sfile.asset_library_contains_remote
}

#[derive(Clone, Debug, PartialEq)]
pub enum BannerRow {
    Label { text: &'static str, icon: &'static str },
    RightAlignedOperators(Vec<BannerOperator>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct BannerOperator {
    pub idname: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub props: Vec<(&'static str, BannerProp)>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum BannerProp { Bool(bool), Text(&'static str) }

pub fn file_banner_remote_asset_libraries_layout() -> Vec<BannerRow> {
    vec![
        BannerRow::Label {
            text: "Internet access disabled, only showing assets that are available offline.",
            icon: "ICON_INTERNET_OFFLINE",
        },
        BannerRow::RightAlignedOperators(vec![
            BannerOperator {
                idname: "WM_OT_context_set_boolean",
                label: "Continue Offline",
                icon: "ICON_X",
                props: vec![
                    ("data_path",
                     BannerProp::Text("preferences.extensions.use_online_access_handled")),
                    ("value", BannerProp::Bool(true)),
                ],
            },
            BannerOperator {
                idname: "extensions.userpref_allow_online",
                label: "Allow Online Access",
                icon: "ICON_CHECKMARK",
                props: vec![],
            },
        ]),
    ]
}

pub struct BannerType {
    pub name: &'static str,
    pub poll: fn(&SpaceFile) -> bool,
    pub layout: fn() -> Vec<BannerRow>,
}
pub const REMOTE_LIBRARIES_ONLINE_ACCESS_REQUIRED_BANNER: BannerType = BannerType {
    name: "remote_libraries_online_access_required_banner",
    poll: file_banner_remote_asset_libraries_poll,
    layout: file_banner_remote_asset_libraries_layout,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> SpaceFile {
        SpaceFile { entries_num: 3, has_asset_params: true,
                    asset_library_contains_remote: true, ..Default::default() }
    }
    #[test]
    fn poll_gates() {
        assert!(file_banner_remote_asset_libraries_poll(&base()));
        let mut s = base(); s.global_flags |= G_FLAG_INTERNET_ALLOW;
        assert!(!file_banner_remote_asset_libraries_poll(&s));
        let mut s = base();
        s.extension_flags |= USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED;
        assert!(!file_banner_remote_asset_libraries_poll(&s));
        let mut s = base(); s.entries_num = 0;
        assert!(!file_banner_remote_asset_libraries_poll(&s));
        let mut s = base(); s.has_asset_params = false;
        assert!(!file_banner_remote_asset_libraries_poll(&s));
        let mut s = base(); s.asset_library_contains_remote = false;
        assert!(!file_banner_remote_asset_libraries_poll(&s));
    }
    #[test]
    fn layout_has_two_operators() {
        let rows = file_banner_remote_asset_libraries_layout();
        assert_eq!(rows.len(), 2);
        match &rows[1] {
            BannerRow::RightAlignedOperators(ops) => assert_eq!(ops.len(), 2),
            _ => panic!("expected operator row"),
        }
    }
}

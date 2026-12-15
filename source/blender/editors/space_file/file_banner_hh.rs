//! Banner registry declarations for the file/asset browser.
//! A banner is a poll plus a layout builder; at most the first visible
//! banner is drawn (see the companion implementation file).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_banner.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

/// Stand-in for the file space state a banner poll may inspect.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFile {
    pub entries_num: i32,
    pub has_asset_params: bool,
    pub contains_remote_libraries: bool,
    pub internet_allowed: bool,
    pub online_access_choice_made: bool,
    pub banners_any_visible: bool,
    pub layout_dirty: bool,
}

/// One row of a banner draw plan (UI drawing as data).
#[derive(Clone, Debug, PartialEq)]
pub enum BannerRow {
    Label { text: String, icon: &'static str },
    Operator { idname: &'static str, label: String, icon: &'static str,
               props: Vec<(&'static str, PropValue)>, align_right: bool },
}
#[derive(Clone, Debug, PartialEq)]
pub enum PropValue { Bool(bool), Text(String) }

/// Poll/layout pair, mirroring the upstream function-pointer struct.
pub struct BannerType {
    pub poll: Option<fn(&SpaceFile) -> bool>,
    pub layout: Option<fn(&SpaceFile) -> Vec<BannerRow>>,
}
impl BannerType {
    pub const fn new(poll: fn(&SpaceFile) -> bool,
                     layout: fn(&SpaceFile) -> Vec<BannerRow>) -> Self {
        Self { poll: Some(poll), layout: Some(layout) }
    }
    pub fn is_visible(&self, sfile: &SpaceFile) -> bool {
        self.poll.map_or(false, |p| p(sfile))
    }
}

/// Names of the registered banners, in registration order. The single
/// entry is defined by the remote-assets banner file.
pub const BANNER_TYPE_NAMES: &[&str] = &["remote_libraries_online_access_required_banner"];

#[cfg(test)]
mod tests {
    use super::*;
    fn always(_: &SpaceFile) -> bool { true }
    fn rows(_: &SpaceFile) -> Vec<BannerRow> { vec![] }
    #[test]
    fn pollless_banner_is_hidden() {
        let b = BannerType { poll: None, layout: None };
        assert!(!b.is_visible(&SpaceFile::default()));
        assert!(BannerType::new(always, rows).is_visible(&SpaceFile::default()));
        assert_eq!(BANNER_TYPE_NAMES.len(), 1);
    }
}

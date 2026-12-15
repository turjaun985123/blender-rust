//! Banner visibility bookkeeping: recompute whether any banner shows,
//! dirty the layout on change, and hand the first visible banner to a
//! caller (the draw code).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_banner.cc";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFile {
    pub banners_any_visible: bool,
    pub layout_dirty: bool,
}

pub struct BannerType {
    pub name: &'static str,
    pub poll: Option<fn(&SpaceFile) -> bool>,
}
impl BannerType {
    pub fn is_visible(&self, sfile: &SpaceFile) -> bool {
        self.poll.map_or(false, |p| p(sfile))
    }
}

pub fn file_banners_any_visible(banners: &[BannerType], sfile: &SpaceFile) -> bool {
    banners.iter().any(|b| b.is_visible(sfile))
}

/// Call before updating layout/drawing. Returns whether visibility flipped.
pub fn file_banners_update(banners: &[BannerType], sfile: &mut SpaceFile) -> bool {
    let any_visible = file_banners_any_visible(banners, sfile);
    if sfile.banners_any_visible != any_visible {
        sfile.layout_dirty = true;
        sfile.banners_any_visible = any_visible;
        true
    } else {
        false
    }
}

/// Invoke `f` on the first visible banner, if any. The stored state is
/// expected to agree (upstream asserts this in both directions).
pub fn file_banners_for_first_visible<R>(
    banners: &[BannerType],
    sfile: &SpaceFile,
    f: impl FnOnce(&BannerType) -> R,
) -> Option<R> {
    for banner in banners {
        if banner.is_visible(sfile) {
            debug_assert!(sfile.banners_any_visible);
            return Some(f(banner));
        }
    }
    debug_assert!(!sfile.banners_any_visible);
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn yes(_: &SpaceFile) -> bool { true }
    fn no(_: &SpaceFile) -> bool { false }
    #[test]
    fn update_dirties_only_on_change() {
        let banners = [BannerType { name: "a", poll: Some(no) },
                       BannerType { name: "b", poll: Some(yes) }];
        let mut s = SpaceFile::default();
        assert!(file_banners_update(&banners, &mut s));
        assert!(s.layout_dirty && s.banners_any_visible);
        s.layout_dirty = false;
        assert!(!file_banners_update(&banners, &mut s));
        assert!(!s.layout_dirty);
        assert_eq!(file_banners_for_first_visible(&banners, &s, |b| b.name), Some("b"));
    }
    #[test]
    fn none_visible() {
        let banners = [BannerType { name: "a", poll: None }];
        let s = SpaceFile::default();
        assert!(!file_banners_any_visible(&banners, &s));
        assert_eq!(file_banners_for_first_visible(&banners, &s, |b| b.name), None);
    }
}

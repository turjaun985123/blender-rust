//! Declaration of the compiled-in default theme (`U_theme_default`),
//! defined by `release/datafiles/userdef/userdef_default_theme.c` upstream.
//! Here the theme is a stand-in record of named colour slots.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/BLO_userdef_default.h";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeColor { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
impl ThemeColor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self { Self { r, g, b, a: 255 } }
}

/// Stand-in for DNA `bTheme`: only the slots blenloader consumers need to
/// recognise the default; full DNA layout lives with the DNA conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BTheme {
    pub name: &'static str,
    pub view_3d_back: ThemeColor,
    pub view_3d_grid: ThemeColor,
    pub ui_text: ThemeColor,
    pub ui_back: ThemeColor,
}

/// The default theme. Values are representative stand-ins, not copied data.
pub static U_THEME_DEFAULT: BTheme = BTheme {
    name: "Blender Dark",
    view_3d_back: ThemeColor::rgb(56, 56, 56),
    view_3d_grid: ThemeColor::rgb(74, 74, 74),
    ui_text: ThemeColor::rgb(230, 230, 230),
    ui_back: ThemeColor::rgb(64, 64, 64),
};

pub fn u_theme_default() -> &'static BTheme { &U_THEME_DEFAULT }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_theme_is_opaque() {
        assert_eq!(u_theme_default().ui_text.a, 255);
    }
}

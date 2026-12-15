//! Rust equivalent of upstream `source/blender/imbuf/intern/IMB_colormanagement_intern.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/IMB_colormanagement_intern.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: OCIO config behind OcioConfigProvider trait; role/default-space logic implemented";

//! Internal color-management declarations: init/exit, config reload,
//! colorspace lookup by name/role, default-space assignment.

pub const MAX_COLORSPACE_NAME: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorManagedFileOutput { Image, Video }

/// Color roles (indices as passed to role lookup upstream).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum ColorRole {
    Data = 0, SceneLinear = 1, ColorPicking = 2, TexturePainting = 3,
    DefaultSequencer = 4, DefaultFloat = 5, DefaultByte = 6,
    AcesInterchange = 7,
}
impl ColorRole {
    pub fn ocio_role_name(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::SceneLinear => "scene_linear",
            Self::ColorPicking => "color_picking",
            Self::TexturePainting => "texture_paint",
            Self::DefaultSequencer => "default_sequencer",
            Self::DefaultFloat => "default_float",
            Self::DefaultByte => "default_byte",
            Self::AcesInterchange => "aces_interchange",
        }
    }
    /// Fallback role when the primary is missing from the config.
    pub fn backup(self) -> Option<Self> {
        match self {
            Self::DefaultSequencer | Self::DefaultFloat => Some(Self::SceneLinear),
            Self::DefaultByte => Some(Self::TexturePainting),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ColorSpaceInfo {
    pub name: String,
    pub family: String,
    pub description: String,
    pub interop_id: String,
    pub is_data: bool,
    pub is_scene_linear: bool,
    pub is_srgb: bool,
}

/// OCIO config backend.
pub trait OcioConfigProvider {
    fn color_space(&self, name_or_role: &str) -> Option<ColorSpaceInfo>;
    fn color_space_by_interop_id(&self, interop_id: &str) -> Option<ColorSpaceInfo>;
    fn reload(&mut self) -> bool;
}

/// Resolve a role to a colorspace name: role, then backup role, then
/// "default" (upstream resolution order).
pub fn colormanage_role_colorspace_name<P: OcioConfigProvider>(
        provider: &P, role: ColorRole) -> Option<String> {
    if let Some(cs) = provider.color_space(role.ocio_role_name()) {
        return Some(cs.name);
    }
    if let Some(backup) = role.backup() {
        if let Some(cs) = provider.color_space(backup.ocio_role_name()) {
            return Some(cs.name);
        }
    }
    provider.color_space("default").map(|cs| cs.name)
}

/// Buffer color-space assignment state (byte/float spaces of an ImBuf).
#[derive(Clone, Debug, Default)]
pub struct ImBufColorSpaces {
    pub byte_colorspace: Option<String>,
    pub float_colorspace: Option<String>,
}
/// Assign default spaces: byte = default-byte role, float = scene-linear.
pub fn colormanage_imbuf_set_default_spaces<P: OcioConfigProvider>(
        provider: &P, spaces: &mut ImBufColorSpaces) {
    spaces.byte_colorspace =
        colormanage_role_colorspace_name(provider, ColorRole::DefaultByte);
    spaces.float_colorspace =
        colormanage_role_colorspace_name(provider, ColorRole::SceneLinear);
}
/// Truncate a colorspace name to fit MAX_COLORSPACE_NAME with terminator.
pub fn truncate_colorspace_name(name: &str) -> String {
    name.chars().take(MAX_COLORSPACE_NAME - 1).collect()
}

#[derive(Clone, Debug, Default)]
pub struct StartupEnv {
    pub blender_ocio: Option<String>,
    pub ocio: Option<String>,
}
pub fn colormanage_environment_setup_for_test(
        env: &mut StartupEnv, blender_ocio: Option<String>, ocio: Option<String>) {
    env.blender_ocio = blender_ocio;
    env.ocio = ocio;
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl OcioConfigProvider for Fake {
        fn color_space(&self, name: &str) -> Option<ColorSpaceInfo> {
            match name {
                "scene_linear" => Some(ColorSpaceInfo {
                    name: "Linear Rec.709".into(), is_scene_linear: true,
                    ..Default::default() }),
                "texture_paint" => Some(ColorSpaceInfo {
                    name: "sRGB".into(), is_srgb: true, ..Default::default() }),
                _ => None,
            }
        }
        fn color_space_by_interop_id(&self, _id: &str) -> Option<ColorSpaceInfo> { None }
        fn reload(&mut self) -> bool { true }
    }
    #[test] fn role_fallback() {
        // default_byte missing -> texture_paint backup.
        assert_eq!(colormanage_role_colorspace_name(&Fake, ColorRole::DefaultByte)
                   .as_deref(), Some("sRGB"));
        let mut spaces = ImBufColorSpaces::default();
        colormanage_imbuf_set_default_spaces(&Fake, &mut spaces);
        assert_eq!(spaces.float_colorspace.as_deref(), Some("Linear Rec.709"));
    }
}

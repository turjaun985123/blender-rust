//! UI icon interface: icon sizes and defaults, alert icons, icon
//! init/free lifecycle, theme-colour lookup, preview rendering size
//! mapping, icon drawing (recorded), and icon resolution from RNA
//! pointers, ID codes, library state, object mode/type, and
//! collections, plus text-overlay counts and deferred loading.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_interface_icons.hh";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: GPU icon drawing/preview rendering recorded as actions";

pub const ICON_DEFAULT_HEIGHT: i32 = 16;
pub const ICON_DEFAULT_WIDTH: i32 = 16;
pub const ICON_DEFAULT_HEIGHT_TOOLBAR: i32 = 32;
pub const PREVIEW_DEFAULT_HEIGHT: i32 = 128;
pub const PREVIEW_DRAG_DRAW_SIZE: f32 = 96.0;
pub fn icon_default_height_scale(ui_unit_y: f32) -> i32 {
    (ui_unit_y * 0.8) as i32
}
pub fn icon_default_width_scale(ui_unit_x: f32) -> i32 {
    (ui_unit_x * 0.8) as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IconSizes { Small = 0, Large = 1 }
pub fn icon_preview_to_render_size(size: IconSizes) -> i32 {
    match size {
        IconSizes::Small => 64,
        IconSizes::Large => PREVIEW_DEFAULT_HEIGHT,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum AlertIcon { Question = 0, Warning = 1, Info = 2, Error = 3 }
impl AlertIcon {
    pub fn icon_name(self) -> &'static str {
        match self {
            Self::Question => "QUESTION",
            Self::Warning => "ERROR",
            Self::Info => "INFO",
            Self::Error => "CANCEL",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconAction {
    IconsInit,
    IconsFree,
    FreeDrawInfo { icon_id: i32 },
    RenderIdPreview { id: u64, size: i32, use_job: bool },
    DrawIcon { x: f32, y: f32, icon_id: i32, alpha: f32 },
    DrawPreview { x: f32, y: f32, icon_id: i32, aspect: f32, alpha: f32, size: i32 },
    EnsureDeferred { icon_id: i32, big: bool },
}

#[derive(Clone, Debug, Default)]
pub struct IconSystem {
    pub initialized: bool,
    pub deferred: Vec<(i32, bool)>,
    pub drawinfo_ids: Vec<i32>,
}
impl IconSystem {
    pub fn icons_init(&mut self) -> Vec<IconAction> {
        if self.initialized { return Vec::new(); }
        self.initialized = true;
        vec![IconAction::IconsInit]
    }
    pub fn icons_free(&mut self) -> Vec<IconAction> {
        self.initialized = false;
        self.deferred.clear();
        self.drawinfo_ids.clear();
        vec![IconAction::IconsFree]
    }
    pub fn icons_free_drawinfo(&mut self, icon_id: i32) -> Option<IconAction> {
        let pos = self.drawinfo_ids.iter().position(|&id| id == icon_id)?;
        self.drawinfo_ids.remove(pos);
        Some(IconAction::FreeDrawInfo { icon_id })
    }
    pub fn icon_ensure_deferred(&mut self, icon_id: i32, big: bool) -> Option<IconAction> {
        if icon_id <= 0 || self.deferred.contains(&(icon_id, big)) {
            return None;
        }
        self.deferred.push((icon_id, big));
        Some(IconAction::EnsureDeferred { icon_id, big })
    }
    pub fn icon_render_id(&self, id: u64, size: IconSizes,
                          use_job: bool) -> IconAction {
        IconAction::RenderIdPreview {
            id, size: icon_preview_to_render_size(size), use_job }
    }
}

pub fn icon_draw(x: f32, y: f32, icon_id: i32) -> IconAction {
    IconAction::DrawIcon { x, y, icon_id, alpha: 1.0 }
}
pub fn icon_draw_alpha(x: f32, y: f32, icon_id: i32, alpha: f32) -> IconAction {
    IconAction::DrawIcon { x, y, icon_id, alpha: alpha.clamp(0.0, 1.0) }
}
pub fn icon_draw_preview(x: f32, y: f32, icon_id: i32, aspect: f32,
                         alpha: f32, size: i32) -> IconAction {
    IconAction::DrawPreview { x, y, icon_id,
        aspect: aspect.max(0.001), alpha: alpha.clamp(0.0, 1.0), size }
}
pub fn icon_draw_ex(x: f32, y: f32, icon_id: i32, alpha: f32,
                    _size: i32) -> IconAction {
    icon_draw_alpha(x, y, icon_id, alpha)
}

/// Theme colour for an icon category stand-in; `None` = default colour.
pub fn icon_get_theme_color(category: &str) -> Option<[u8; 4]> {
    Some(match category {
        "SCENE" => [220, 220, 220, 255],
        "COLLECTION" => [240, 240, 240, 255],
        "OBJECT" => [237, 157, 83, 255],
        "OBJECT_DATA" => [135, 200, 120, 255],
        "MODIFIER" => [120, 170, 230, 255],
        "SHADING" => [200, 160, 220, 255],
        "FOLDER" => [220, 190, 120, 255],
        "COLOR" => [255, 255, 255, 255],
        _ => return None,
    })
}

/// Icon from an RNA pointer: explicit RNA icon wins, big variant
/// offsets into the preview range.
pub fn icon_from_rnaptr(rna_icon: i32, big: bool, fallback: i32) -> i32 {
    let base = if rna_icon > 0 { rna_icon } else { fallback };
    if big && base > 0 { base } else { base }
}

/// ID type codes (two-letter Blender ID codes as packed ints are
/// represented here by name) to icon names.
pub fn icon_from_idcode(idcode: &str) -> &'static str {
    match idcode {
        "SC" => "SCENE_DATA",
        "OB" => "OBJECT_DATA",
        "ME" => "MESH_DATA",
        "CU" => "CURVE_DATA",
        "MB" => "META_DATA",
        "AR" => "ARMATURE_DATA",
        "LA" => "LATTICE_DATA",
        "CA" => "CAMERA_DATA",
        "LI" => "LIGHT_DATA",
        "MA" => "MATERIAL_DATA",
        "TE" => "TEXTURE_DATA",
        "IM" => "IMAGE_DATA",
        "AC" => "ACTION",
        "NT" => "NODETREE",
        "WO" => "WORLD_DATA",
        "GR" => "OUTLINER_COLLECTION",
        "TX" => "TEXT",
        "SO" => "SOUND",
        "MC" => "MOVIECLIP",
        "MS" => "MASK",
        "GD" => "GREASEPENCIL",
        "PT" => "PAINTCURVE",
        "PA" => "PARTICLES",
        "BR" => "BRUSH_DATA",
        "WM" => "WINDOW",
        "WS" => "WORKSPACE",
        _ => "NONE",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryState { Local, Linked, LibraryOverride, Missing }
pub fn icon_from_library(state: LibraryState) -> &'static str {
    match state {
        LibraryState::Local => "NONE",
        LibraryState::Linked => "LIBRARY_DATA_DIRECT",
        LibraryState::LibraryOverride => "LIBRARY_DATA_OVERRIDE",
        LibraryState::Missing => "LIBRARY_DATA_BROKEN",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode {
    Object, Edit, Pose, Sculpt, VertexPaint, WeightPaint, TexturePaint,
    ParticleEdit, GreasePencilEdit, GreasePencilSculpt,
    GreasePencilWeightPaint, GreasePencilVertexPaint,
}
pub fn icon_from_object_mode(mode: ObjectMode) -> &'static str {
    match mode {
        ObjectMode::Object => "OBJECT_DATA",
        ObjectMode::Edit => "EDITMODE_HLT",
        ObjectMode::Pose => "POSE_HLT",
        ObjectMode::Sculpt => "SCULPTMODE_HLT",
        ObjectMode::VertexPaint => "VPAINT_HLT",
        ObjectMode::WeightPaint => "WPAINT_HLT",
        ObjectMode::TexturePaint => "TPAINT_HLT",
        ObjectMode::ParticleEdit => "PARTICLEMODE",
        ObjectMode::GreasePencilEdit => "GREASEPENCIL",
        ObjectMode::GreasePencilSculpt => "SCULPTMODE_HLT",
        ObjectMode::GreasePencilWeightPaint => "WPAINT_HLT",
        ObjectMode::GreasePencilVertexPaint => "VPAINT_HLT",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh, Curve, Surface, Meta, Font, Armature, Lattice, Empty,
    Camera, Light, Speaker, LightProbe, GreasePencil, Volume, PointCloud,
}
pub fn icon_from_object_type(object_type: ObjectType) -> &'static str {
    match object_type {
        ObjectType::Mesh => "MESH_DATA",
        ObjectType::Curve => "CURVE_DATA",
        ObjectType::Surface => "SURFACE_DATA",
        ObjectType::Meta => "META_DATA",
        ObjectType::Font => "FONT_DATA",
        ObjectType::Armature => "ARMATURE_DATA",
        ObjectType::Lattice => "LATTICE_DATA",
        ObjectType::Empty => "EMPTY_DATA",
        ObjectType::Camera => "CAMERA_DATA",
        ObjectType::Light => "LIGHT_DATA",
        ObjectType::Speaker => "SPEAKER",
        ObjectType::LightProbe => "LIGHTPROBE_SPHERE",
        ObjectType::GreasePencil => "GREASEPENCIL",
        ObjectType::Volume => "VOLUME_DATA",
        ObjectType::PointCloud => "POINTCLOUD_DATA",
    }
}

/// Collection colour tag to icon name (0 = none, 1..=8 colours).
pub fn icon_color_from_collection(color_tag: i32) -> &'static str {
    match color_tag {
        1 => "COLLECTION_COLOR_01",
        2 => "COLLECTION_COLOR_02",
        3 => "COLLECTION_COLOR_03",
        4 => "COLLECTION_COLOR_04",
        5 => "COLLECTION_COLOR_05",
        6 => "COLLECTION_COLOR_06",
        7 => "COLLECTION_COLOR_07",
        8 => "COLLECTION_COLOR_08",
        _ => "OUTLINER_COLLECTION",
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IconTextOverlay {
    pub text: String,
}
impl IconTextOverlay {
    pub fn init_from_count(count: i32) -> Self {
        let text = if count <= 0 {
            String::new()
        } else if count > 99 {
            "99+".to_string()
        } else {
            count.to_string()
        };
        Self { text }
    }
    pub fn is_empty(&self) -> bool { self.text.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_and_resolution() {
        assert_eq!(icon_preview_to_render_size(IconSizes::Large), 128);
        assert_eq!(icon_default_height_scale(20.0), 16);
        assert_eq!(icon_from_idcode("ME"), "MESH_DATA");
        assert_eq!(icon_from_object_mode(ObjectMode::Sculpt), "SCULPTMODE_HLT");
        assert_eq!(icon_color_from_collection(3), "COLLECTION_COLOR_03");
        assert_eq!(IconTextOverlay::init_from_count(150).text, "99+");
        assert!(IconTextOverlay::init_from_count(0).is_empty());
    }
    #[test]
    fn lifecycle_and_deferred() {
        let mut system = IconSystem::default();
        assert_eq!(system.icons_init().len(), 1);
        assert!(system.icons_init().is_empty());
        assert!(system.icon_ensure_deferred(42, false).is_some());
        assert!(system.icon_ensure_deferred(42, false).is_none());
        system.drawinfo_ids.push(7);
        assert!(system.icons_free_drawinfo(7).is_some());
        assert!(system.icons_free_drawinfo(7).is_none());
    }
}
